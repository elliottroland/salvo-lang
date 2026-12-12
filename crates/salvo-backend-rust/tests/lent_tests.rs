//! [rs-lent] The lent form in emitted code: a program's structs, union, optional,
//! generic struct and linear struct, emitted as the backend emits them, with a
//! hand-written module appended that uses `crate::lent` over them the way
//! generic bodies will (lend a positional `Union2<A, B>` as `Union2<&A, &B>`,
//! own it back, lend it mutably and write through; lend an enum union as a
//! borrow of it [rs-union-enum]), compiled by `rustc --test` and run.
//! A second compile checks that a linear struct has no `Own`.
//!
//! Content-cached like every toolchain test: the stamp is keyed by the
//! generated files, the driver and the rustc version.

use std::process::Command;

const PROGRAM: &str = r#"
struct A { xs: List<Int> }
struct B { name: Str }
struct C { n: Int }
struct Box2<T> { value: T }
linear struct Lin { id: Int }

// `AOrB` and `BOrC` are enums; the driver lends a positional `Union2` of its
// own (the runtime's lent forms are the same for every union), the one `pick` builds.
fn keep(xs: Mut List<AOrB>, v: AOrB) -> None => xs: Mut, !v {
    add(xs, v)
}

fn show_bc(v: B | C) -> Int {
    when v {
        is B { return 100 + size(v.name) }
        is C { return v.n }
    }
}

fn show(v: A | B) -> Int {
    when v {
        is A { return size(v.xs) }
        is B { return 100 + size(v.name) }
    }
}

fn first_name(o: B?) -> Str {
    if o is B {
        return o.name
    }
    return "none"
}

fn drop_lin(l: Lin) -> Int => !l {
    return l.id
}

// A union with a claim below an arm's top stays positional: `pick` builds a `Union2`, so the
// program carries the enum the driver lends.
qualifier Okay<T> for T
qualifier Error<T> for T
type Picked = Wrap List<Okay Int> | Error Str

fn ok_of(value: Int) -> +Okay Int => !value {
    return value
}

fn pick() -> Picked {
    let p: Picked = Wrap List(ok_of(1))
    return p
}

fn main() [use] {
    use StdConsole()
    let bx = Box2 { value: A { xs: List(1, 2) } }
    println("${show(bx.value)} ${first_name(None)} ${drop_lin(Lin { id: 3 })}")
    let p = pick()
    if p is Wrap {
        println("picked")
    }
}

type AOrB = A | B
type BOrC = B | C
"#;

/// The generic bodies are written as packages 2 and 3 of the lent form will
/// emit them; the concrete fns are the program's own.
const DRIVER: &str = r#"
#[cfg(test)]
mod __lent_check {
    use crate::lent::{Lent, LentAt, LentMut, LentMutAt, Mut, Own, Ref};
    use crate::unions::Union2;
    use crate::{BOrC, Box2, Lin, A, B, C};

    fn a(n: i32) -> A {
        A { xs: (0..n).collect() }
    }
    fn b(s: &str) -> B {
        B { name: s.to_string() }
    }
    fn assert_copy<X: Copy>() {}
    fn show(v: Union2<&A, &B>) -> i32 {
        match v {
            Union2::U1(a) => a.xs.len() as i32,
            Union2::U2(b) => 100 + b.name.len() as i32,
        }
    }

    fn dup<'a, T: Own>(x: Ref<'a, T>) -> T {
        T::own(x)
    }
    fn twice<'a, T: Lent>(x: Ref<'a, T>) -> (Ref<'a, T>, Ref<'a, T>) {
        (x, x)
    }
    fn pair<'a, 'i_, T: Own + 'i_, S: Own + 'i_>(
        x: Union2<Ref<'a, T>, Ref<'a, S>>,
        f: &'i_ mut dyn FnMut(Ref<'_, T>) -> i32,
        g: &'i_ mut dyn FnMut(Ref<'_, S>) -> i32,
    ) -> i32 {
        match x {
            Union2::U1(v) => f(v),
            Union2::U2(v) => g(v),
        }
    }
    fn grow<'a, 'i_, T: LentMut + 'i_>(mut v: Mut<'a, T>, f: &'i_ mut dyn FnMut(Mut<'_, T>)) {
        f(T::reborrow(&mut v));
        f(v);
    }
    fn grow_ab(v: Union2<&mut A, &mut B>) {
        match v {
            Union2::U1(a) => a.xs.push(9),
            Union2::U2(b) => b.name.push('!'),
        }
    }

    #[test]
    fn a_union_is_lent_arm_by_arm_and_owned_back() {
        let u: Union2<A, B> = Union2::U2(b("bo"));
        let r: Union2<&A, &B> = u.lend();
        assert_eq!(show(r), 102);
        assert_eq!(<Union2<A, B>>::own(r), u);
        assert_eq!(dup::<Union2<A, B>>(u.lend()), u);
    }

    #[test]
    fn an_enum_union_is_lent_whole_and_owned_back() {
        let u = BOrC::C(C { n: 3 });
        let r: &BOrC = u.lend();
        assert_eq!(crate::show_bc(r), 3);
        assert_eq!(<BOrC>::own(r), u);
        assert_eq!(dup::<BOrC>(u.lend()), u);
        let v = BOrC::B(b("x"));
        let (p, q) = twice::<BOrC>(v.lend());
        assert_eq!(crate::show_bc(p) + crate::show_bc(q), 202);
    }

    #[test]
    fn an_optional_and_a_generic_struct_are_lent() {
        let o: Option<B> = Some(b("ann"));
        assert_eq!(crate::first_name(o.lend()), "ann");
        assert_eq!(crate::first_name(None::<B>.lend()), "none");
        let bx: Box2<Union2<A, B>> = Box2 { value: Union2::U1(a(4)) };
        let r: &Box2<Union2<A, B>> = bx.lend();
        assert_eq!(show(r.value.lend()), 4);
        assert_eq!(dup::<Box2<Union2<A, B>>>(r).value, bx.value);
        let s: String = dup::<String>("x".to_string().lend());
        assert_eq!(s, "x");
    }

    #[test]
    fn a_linear_struct_is_lent_and_never_owned() {
        let l = Lin { id: 2 };
        let (p, q) = twice::<Lin>(l.lend());
        assert_eq!(p.id + q.id, 4);
        assert_eq!(crate::drop_lin(l), 2);
    }

    #[test]
    fn a_kept_union_regroups_by_moving_its_borrows() {
        let (x, y) = (a(2), b("b"));
        let flat = |u: Union2<&A, &B>| pair::<A, B>(u, &mut |v: &A| v.xs.len() as i32, &mut |v: &B| 100 + v.name.len() as i32);
        assert_eq!(flat(Union2::U1(&x)) + flat(Union2::U2(&y)), 2 + 101);
        let nested: Union2<Union2<A, B>, i32> = Union2::U1(Union2::U2(b("xy")));
        let n = pair::<Union2<A, B>, i32>(nested.lend(), &mut |v: Union2<&A, &B>| show(v), &mut |v: i32| v);
        assert_eq!(n, 102);
    }

    #[test]
    fn a_mutable_lend_writes_through() {
        let mut u: Union2<A, B> = Union2::U1(a(1));
        grow::<Union2<A, B>>(u.lend_mut(), &mut |v: Union2<&mut A, &mut B>| grow_ab(v));
        assert_eq!(u, Union2::U1(A { xs: vec![0, 9, 9] }));
        let mut o: Option<B> = Some(b("o"));
        grow::<Option<B>>(o.lend_mut(), &mut |v: Option<&mut B>| v.into_iter().for_each(|b| b.name.push('!')));
        assert_eq!(o, Some(b("o!!")));
        let mut l = Lin { id: 0 };
        grow::<Lin>(l.lend_mut(), &mut |v: &mut Lin| v.id += 1);
        assert_eq!(l.id, 2);
    }

    #[test]
    fn every_lent_form_is_copy() {
        assert_copy::<Ref<'static, A>>();
        assert_copy::<Ref<'static, String>>();
        assert_copy::<Ref<'static, Vec<B>>>();
        assert_copy::<Ref<'static, Option<Union2<A, String>>>>();
        assert_copy::<Ref<'static, Union2<Box2<A>, Lin>>>();
        assert_copy::<Ref<'static, (A, i32)>>();
        assert_copy::<Ref<'static, BOrC>>();
    }
}
"#;

/// Asked of a linear struct, `Own` is rustc's E0277.
const NOT_OWNED: &str = "\nfn __no_own_for_linear(l: &crate::Lin) -> crate::Lin {\n    <crate::Lin as crate::lent::Own>::own(l)\n}\n";

#[test]
fn emitted_types_lend_lend_mutably_and_own() {
    let rustc = salvo_testkit::rustc();
    if !rustc.available {
        return;
    }
    let built = salvo_testkit::front::program("rs", &[("main.sv", PROGRAM)]);
    assert!(built.diagnostics.iter().all(|d| !d.is_error()), "{:?}", built.diagnostics);
    let files = salvo_backend_rust::emit_program_over(&built.program, salvo_testkit::front::std("rs").cache())
        .unwrap_or_else(|e| panic!("codegen errors:\n{}", e.join("\n")));
    let mut parts: Vec<&[u8]> = vec![b"rust-lent-form", rustc.version.as_bytes(), DRIVER.as_bytes(), NOT_OWNED.as_bytes()];
    for f in &files {
        parts.push(f.rel_path.as_os_str().as_encoded_bytes());
        parts.push(f.content.as_bytes());
    }
    let Some(stamp) = salvo_testkit::cached(env!("CARGO_TARGET_TMPDIR"), "rust lent form", &parts) else {
        return;
    };
    let compile = |tag: &str, tail: &str, test: bool| {
        let dir = salvo_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), tag);
        for f in &files {
            let path = dir.join(&f.rel_path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let content = if f.rel_path == std::path::Path::new("main.rs") { format!("{}{tail}", f.content) } else { f.content.clone() };
            std::fs::write(path, content).unwrap();
        }
        let mut cmd = Command::new("rustc");
        cmd.args(["--edition", "2021"]).arg(dir.join("main.rs")).arg("-o").arg(dir.join("program"));
        if test {
            cmd.arg("--test");
        }
        let out = cmd.output().expect("failed to run rustc");
        (dir, out)
    };
    let (dir, out) = compile("lent-form", DRIVER, true);
    assert!(out.status.success(), "rustc rejected the lent-form program:\n{}", String::from_utf8_lossy(&out.stderr));
    let run = Command::new(dir.join("program")).output().expect("failed to run the tests");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success() && stdout.contains("test result: ok. 7 passed"), "{stdout}\n{}", String::from_utf8_lossy(&run.stderr));
    let (_, out) = compile("lent-form-linear", NOT_OWNED, false);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && stderr.contains("E0277") && stderr.contains("Own"), "a linear struct must not be `Own`:\n{stderr}");
    stamp.verified();
}
