//! [proj-opt-slot] [ir-dump] A borrow read at a kept owned position is a
//! `BorrowAs` in the IR, arm by arm — the one-arm case (`X in _` -> `X`)
//! included — so what an arm does is visible, even where a backend ignores it.



const SRC: &str = r#"
struct A canbe Mut { n: Int }
struct B { s: Str }

fn one(a: A) -> Int => a {
    return a.n
}

fn bump(a: Mut A) -> None => a: Mut {
    a.n = a.n + 1
}

fn either(x: A | B) -> Int => x {
    if x is A a {
        return a.n
    }
    return 0
}

fn main() [use] -> None {
    let xs: List<Mut A> = List(Mut A { n: 1 })
    let b = B { s: "b" }
    let n = one(get(xs, 0) ?: unreachable!())
    bump(get(xs, 0) ?: unreachable!())
    let m = either(b)
    let v = if n > 0 { get(xs, 0) ?: unreachable!() } else { b }
    let p = pick(v)
}

type AOrB = A | B
type Lend(l) = Lent (Mut A in l) | Own B

fn pick(x: Lend(?l)) -> Int => x {
    return when x {
        is Lent l { l.n }
        is Own { 0 }
    }
}
"#;

fn dump(src: &str) -> String {
    // [lsp-warm-std] Over the process's warm std cache (TESTS.md T3).
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    text
}

#[test]
fn a_borrow_at_a_kept_position_is_a_borrow_as_arm_by_arm() {
    let ir = dump(SRC);
    assert!(ir.contains("borrow_as[Mut main/A in xs<List<Mut main/A>> -> main/A]("), "{ir}");
    assert!(ir.contains("borrow_as[Mut main/A in xs<List<Mut main/A>> -> Mut main/A]("), "{ir}");
    // A declared union over the root holds a borrow beside an owned value, arm by arm.
    assert!(ir.contains("make_union[Mut main/A in xs | main/B]#0=Lend§main<Mut A in xs, B>.Lent("), "{ir}");
    assert!(ir.contains("make_union[Mut main/A in xs | main/B]#1=Lend§main<Mut A in xs, B>.Own("), "{ir}");
}
