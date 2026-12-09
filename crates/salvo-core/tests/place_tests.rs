//! Place-based flow narrowing [flow-place] [flow-place-invalidate].
//!
//! `is` narrows *places* — a variable or a field chain out of one — not
//! just variables, so a checked field reads at its narrowed type. The
//! observable used here is `[interp-no-none]`: interpolating a
//! possibly-`None` value is an error, so an accepted interpolation of
//! `p.surname` is proof the field narrowed, and a rejected one is proof
//! the fact was invalidated.
//!
//! The rest of these cases are test data, `tests/check/places/` (TESTS.md
//! T1). This one stays, over its prelude, until a defect is fixed (ROADMAP
//! §0ar): assigning `None` to a narrowed `Str?` field also reports
//! `var-no-widen:assign-mismatch` ("cannot assign `None` to `Str`"), which
//! [var-no-widen] says it must not; the test below filters it out. The
//! last three tests are about how a join *spells* a claim, the arm order
//! of a join [flow-join], and the roots a type shows [proj-type], which an
//! annotation does not see (it judges a claim by its value, a union
//! whatever its order, and a projection whatever its roots).

use std::path::Path;

use salvo_core::{check_program, resolve, Program, SourceSet, Symbols};

/// [platform-intrinsic-std-only] The intrinsic declarations these sources rely on.
/// `intrinsic` is the compiler's modifier and only std may write it, so this
/// is loaded as a *std* file rather than pasted into the source under test.
/// Module `std.core.prelude`: `std.core.*` is implicitly imported, so the test source
/// sees these names without an `import`.
/// [iter-for] [iter-for-native] What a `for` over an array calls, in the
/// arrays' std home [op-unique-shape]: `for x in xs` is `next(iter(xs))`, which
/// the backends walk natively when these are the calls.
const STD_ARRAY: &str = "export qualifier Emitted<T> for T\nexport struct Finished {}\n\
     export struct ArrayIter<T> canbe Mut {\n    at: Int\n}\n\
     export intrinsic fn iter<T>(array: Array<T>) [] -> Mut ArrayIter<T>(array) => array\n\
     export intrinsic fn next<T>(p: Mut ArrayIter<T>(?l)) [] -> Emitted T | Finished => p: Mut\n";

const STD_PRELUDE: &str = concat!(
    "export intrinsic type Int\nexport intrinsic type Str\nexport intrinsic type Bool\n",
    // [op-equality] [op-order] What the comparison operators call.
    "export intrinsic fn eq(a: Int, b: Int) [] -> Bool => a, b\n",
    "export intrinsic fn eq(a: Bool, b: Bool) [] -> Bool => a, b\n",
    "export intrinsic fn eq(a: Str, b: Str) [] -> Bool => a, b\n",
    "export intrinsic fn cmp(a: Int, b: Int) [] -> Int => a, b\n",
);

/// Parses + resolves + checks one file (no std) and returns the checker's
/// and resolver's error messages.
/// [diag-id] The id of every error `src` reports.
fn errors(src: &str) -> Vec<&'static str> {
    let mut sources = SourceSet::default();
    sources.add(
        "std/core/prelude.sv",
        SourceSet::classify(Path::new("std/core/prelude.sv")).unwrap(),
        STD_PRELUDE.to_string(),
        true,
    );
    sources.add(
        "std/core/array.sv",
        SourceSet::classify(Path::new("std/core/array.sv")).unwrap(),
        STD_ARRAY.to_string(),
        true,
    );
    sources.add(
        "main.sv",
        SourceSet::classify(Path::new("main.sv")).unwrap(),
        src.to_string(),
        false,
    );
    let mut modules = Vec::with_capacity(sources.files.len());
    for file in &sources.files {
        let (ast, diagnostics) = salvo_syntax::parse_module(&file.content);
        let parse_errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(
            parse_errors.is_empty(),
            "parse errors in {}: {parse_errors:?}",
            file.name
        );
        modules.push(ast);
    }
    // [comptime-instantiate] The `by` sites stamp before resolution.
    let _expansion = salvo_core::expand(&sources.files, &mut modules);
    let program = Program {
        files: sources.files,
        modules: Program::share(modules),
        companions: Vec::new(),
        interfaces: None,
    };
    let symbols = Symbols::collect(&program);
    let resolution = resolve(&program);
    let checked = check_program(&program, &resolution, &symbols);
    resolution
        .errors
        .iter()
        .chain(checked.errors.iter())
        .filter(|d| d.is_error())
        .map(|d| d.id.unwrap_or("?"))
        .collect()
}

const PRELUDE: &str = r#"

struct Address canbe Mut {
    city: Str? = None
}

struct Person canbe Mut {
    name: Str,
    surname: Str? = None,
    nick: Str? = None,
    tags: Array<Str?>,
    pair: (Str?, Str?),
    address: Mut Address
}

// Opaque observers. Deduction lists are *written*, which is what these
// tests turn on [decl-explicit]: the declared contract is authoritative, so
// the body only has to exist.
fn touch(p: Mut Person) [] -> None => p: Mut {
    p.name = p.name
}

fn read(p: Person) [] -> None => p {}

fn touch_address(a: Mut Address) [] -> None => a: Mut {
    a.city = a.city
}
"#;

fn check(body: &str) -> Vec<&'static str> {
    errors(&format!("{PRELUDE}\nfn probe(p: Mut Person) -> Str => p: Mut {{\n{body}\n}}\n"))
}

fn interp_errors(body: &str) -> Vec<&'static str> {
    check(body)
        .into_iter()
        .filter(|id| *id == "interp-no-none:optional-value")
        .collect()
}

/// [flow-place-invalidate] Assigning to the checked field drops the fact.
#[test]
fn assignment_to_the_place_invalidates() {
    let errs = interp_errors(
        r#"
    if p.surname is Str {
        p.surname = None
        return "${p.surname}"
    }
    return p.name
"#,
    );
    assert_eq!(errs.len(), 1, "expected the read after assignment to fail: {errs:?}");
}

/// [qual-depend-field] [type-query] A join spells a claim as it names its
/// value **after** the branches: the `str` a branch destructured ended with
/// it, so the join is `Idx(a.str)`, whichever spelling each branch read, and
/// a later `str` (another cursor's) is not taken for it. What a `//~ type[T]`
/// annotation cannot see, since it is judged by the value a claim is about,
/// not by its spelling (`tests/check/flow/joins.sv` has the claims).
#[test]
fn a_join_spells_its_claims_where_it_is() {
    let src = "struct Cursor(r) canbe Mut {\n    str: Str in r\n    pos: Idx(str) Int\n}\n\n\
               fn f(a: Cursor(?r), b: Cursor(?r2), c: Bool) [] -> Int => a, b {\n    \
               let p = if c {\n        let { str, pos } = a\n        let _n = size(str)\n        pos\n    } else {\n        a.pos\n    }\n    \
               type?(p)\n    \
               let q = if c {\n        let { str, pos } = a\n        let _n = size(str)\n        pos\n    } else {\n        let { str, pos } = a\n        let _n = size(str)\n        pos\n    }\n    \
               let { str, pos } = b\n    \
               type?(q)\n    \
               let r = pos\n    \
               if c {\n        r = b.pos\n    }\n    \
               type?(r)\n    \
               return p + q + r + size(str)\n}\n\nfn main() {}\n";
    let out = salvo_testkit::front::check_main(src);
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let shown: Vec<&str> = out.diagnostics().filter(|d| d.file == user).map(|d| d.message.as_str()).collect();
    assert_eq!(
        shown,
        [
            "type of `p`: Idx(a.str) Int",
            "type of `q`: Idx(a.str) Int",
            // `str` and `b.str` both name it here: the first path's spelling
            // is kept.
            "type of `r`: Idx(b.str) Int",
        ],
        "{shown:#?}"
    );
}

/// [flow-join] [type-union-arm-identity] A join of paths that narrowed a
/// union to different arms is the union of those arms **in the declared
/// union's order**, whichever path came first: the guards of an `if` chain,
/// a `when` whose arm leaves, the two sides of an `||`, two branches, and a
/// `do` loop's back edge. What an annotation does not see, since it judges
/// a union whatever its arm order (`tests/check/flow/path_joins.sv` has the
/// joins).
#[test]
fn a_join_keeps_the_declared_arm_order() {
    let src = "fn step(n: Int) [] -> Int | Str | Bool {\n    if n > 1 {\n        return true\n    }\n    return n\n}\n\n\
               fn f(x: Int | Str | Bool, c: Bool) [] -> None {\n    \
               let a = x\n    \
               if a is Bool {\n        let _k = 1\n    } elif a is Int {\n        let _k = 2\n    } else {\n        return\n    }\n    \
               type?(a)\n    \
               let b = x\n    \
               when b {\n        is Bool { let _k = 1 }\n        is Str { let _k = 2 }\n        is Int { return }\n    }\n    \
               type?(b)\n    \
               let d = x\n    \
               if d is Bool || d is Int {\n        type?(d)\n    }\n    \
               let e = x\n    \
               if c {\n        if e !is Bool {\n            return\n        }\n    } else {\n        if e !is Int {\n            return\n        }\n    }\n    \
               type?(e)\n    \
               let g = x\n    \
               if g !is Bool {\n        return\n    }\n    \
               let k = 0\n    \
               do {\n        type?(g)\n        g = step(k)\n        k++\n    } while g is Int\n}\n\nfn main() {}\n
type AnyIntStrBool = Int | Str | Bool
";
    let out = salvo_testkit::front::check_main(src);
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let shown: Vec<&str> = out.diagnostics().filter(|d| d.file == user).map(|d| d.message.as_str()).collect();
    assert_eq!(
        shown,
        [
            "type of `a`: AnyIntStrBool.(Int | Bool)",
            "type of `b`: AnyIntStrBool.(Str | Bool)",
            "type of `d`: AnyIntStrBool.(Int | Bool)",
            "type of `e`: AnyIntStrBool.(Int | Bool)",
            "type of `g`: AnyIntStrBool.(Int | Bool)",
        ],
        "{shown:#?}"
    );
}

/// [proj-root-temp] A projection into a temporary names the temporary, as
/// written (`names()`), a long one with its arguments elided: a spelling no
/// `//~ type[T]` annotation can write, since no program may.
#[test]
fn a_temporary_s_root_is_spelled_as_written() {
    let src = "fn names() -> List<Str> {\n    return List(\"a\", \"b\")\n}\n\n\
               struct Box2 { items: List<Str> }\n\n\
               fn main() [] -> Int {\n    \
               let n = 0\n    \
               when g = get(names(), 0) {\n        is Str {\n            type?(g)\n            n = n + size(g)\n        }\n        is None {}\n    }\n    \
               if get(List(\"a long string\", \"more of it\"), 0) is Str w {\n        type?(w)\n        n = n + size(w)\n    }\n    \
               if get(Box2 { items: names() }.items, 0) is Str u {\n        type?(u)\n        n = n + size(u)\n    }\n    \
               return n\n}\n";
    let out = salvo_testkit::front::check_main(src);
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let shown: Vec<&str> = out.diagnostics().filter(|d| d.file == user).map(|d| d.message.as_str()).collect();
    assert_eq!(
        shown,
        ["type of `g`: Str in names()", "type of `w`: Str in List(…)", "type of `u`: Str in Box2 { items: names() }.items"],
        "{shown:#?}"
    );
}

/// [proj-root-temp] The IR never holds a temporary's root: erasure drops it,
/// so a borrow of a temporary reaches the backends as a projection of no
/// known root.
#[test]
fn the_ir_holds_no_temporary_s_root() {
    let src = "fn names() -> List<Str> {\n    return List(\"a\", \"b\")\n}\n\n\
               fn main() [use] -> None {\n    use StdConsole()\n    \
               println(get(names(), 0) ?: \"-\")\n    \
               when g = get(names(), 1) {\n        is Str { println(g) }\n        is None {}\n    }\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (ir, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    assert!(ir.contains("Str in _"), "{ir}");
    assert!(!ir.contains("in names()"), "{ir}");
}

/// [proj-type] [proj-root-subst] A type names its roots, and `type?` shows
/// them: a written root, the join of two roots (and an optional of one),
/// `in None` as no projection, a call's result in the caller's places
/// (`keep(squad, …)` is in `squad`), a chain collapsed onto its inner real
/// root, and a view struct's roots.
#[test]
fn a_type_shows_its_roots() {
    let src = "struct Player canbe Mut { name: Str, hp: Int }\n\n\
               fn keep<T>(source: List<T in ?r>, k: (T) -> Bool) -> Mut List<T in ?r & source> {\n    return filter(source, k)\n}\n\n\
               fn pick<T>(from: List<T in ?r>, i: Int) -> (T in ?r & from)? {\n    return get(from, i)\n}\n\n\
               fn f(xs: List<Str>, ys: List<Str>, c: Bool, d: Bool) -> None {\n    \
               let a: Str in xs = get(xs, 0) ?: unreachable!()\n    \
               type?(a)\n    \
               let b: Str in ys = get(ys, 0) ?: unreachable!()\n    \
               let w = if c { a } else { b }\n    \
               type?(w)\n    \
               let o = if c { a } elif d { b } else { None }\n    \
               type?(o)\n    \
               let n: Str in None = \"x\"\n    \
               type?(n)\n    \
               let _k = size(w) + size(n)\n    \
               let _p = o\n}\n\n\
               fn g(squad: Mut List<Mut Player>) -> None {\n    \
               let hurt = keep(squad, (x) -> x.hp < 2)\n    \
               type?(hurt)\n    \
               let one = pick(hurt, 0)\n    \
               type?(one)\n    \
               let it = iter(hurt)\n    \
               type?(it)\n    \
               let _p = one\n    \
               let _q = it\n}\n\nfn main() {}\n";
    let out = salvo_testkit::front::check_main(src);
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let shown: Vec<&str> = out.diagnostics().filter(|d| d.file == user).map(|d| d.message.as_str()).collect();
    assert_eq!(
        shown,
        [
            "type of `a`: Str in xs",
            "type of `w`: Str in (xs | ys)",
            "type of `o`: (Str in (xs | ys))?",
            "type of `n`: Str",
            "type of `hurt`: Mut List<Mut Player in squad>",
            // `pick`'s `in hurt` over the element's `in squad`: the
            // chain collapses onto its inner root.
            "type of `one`: (Mut Player in squad)?",
            "type of `it`: Mut ListIter<Mut Player in squad>(hurt)",
        ],
        "{shown:#?}"
    );
}

/// [proj-body-roots] A type written in a body without its roots is refused,
/// and the message shows the roots its value has where they are known: the
/// initializer's at a `let`, a constructor's arguments' for its type
/// argument; where nothing says them (`Mut List<Str in _>()`), it says to
/// name the place.
#[test]
fn a_body_type_without_roots_shows_the_roots_to_write() {
    let src = "fn main() [] -> Int {\n    \
               let base = List(1, 2)\n    \
               let ss = List(\"a\")\n    \
               let p: Mut ListIter<Int>? = iter(base)\n    \
               let l = List<Str in _>(get(ss, 0) ?: unreachable!())\n    \
               let e = Mut List<Str in _>()\n    \
               return size(l) + size(e) + (if p is None { 0 } else { 1 })\n}\n";
    let out = salvo_testkit::front::check_main(src);
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let shown: Vec<&str> = out.diagnostics().filter(|d| d.file == user).map(|d| d.message.as_str()).collect();
    assert_eq!(shown.len(), 3, "{shown:#?}");
    assert!(shown[0].contains("write `Mut ListIter<Int>(base)?`"), "{shown:#?}");
    assert!(shown[1].contains("write `Str in ss`"), "{shown:#?}");
    assert!(shown[2].contains("write the place its values are in"), "{shown:#?}");
}

/// [var-no-widen] [var-local-widen] The annotation a refused assignment to
/// an unannotated container of views shows: the read-only widened type,
/// and beside it the writable one where the initializer and the value are
/// each fresh or a named place; a refused value held elsewhere into a
/// writable container shows the read-only type that takes it.
#[test]
fn a_container_refusal_shows_the_widening_annotation() {
    let src = "fn keep(s: Str) -> Bool { return size(s) > 1 }\n\
               fn fresh(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {\n    \
               let out = filter(mine, keep)\n    \
               if pick { out = filter(ws, keep) }\n    \
               return size(out)\n}\n\
               fn named(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {\n    \
               let held = filter(mine, keep)\n    \
               let out = held\n    \
               if pick { out = filter(ws, keep) }\n    \
               return size(out)\n}\n\
               fn pair(mine: List<Str>) -> (Mut List<Str in mine>, Int) {\n    \
               return (filter(mine, keep), 2)\n}\n\
               fn invariant(ws: List<Str>, mine: List<Str>) -> Int {\n    \
               let out: Mut List<Str in (mine | ws)> = pair(mine).0\n    \
               return size(out)\n}\n\nfn main() {}\n";
    let out = salvo_testkit::front::check_main(src);
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let shown: Vec<&str> = out.diagnostics().filter(|d| d.file == user).map(|d| d.message.as_str()).collect();
    assert_eq!(shown.len(), 3, "{shown:#?}");
    assert!(shown[0].contains("`let out: List<Str in (mine | ws)> = …`, or, to write it too, `let out: Mut List<Str in (mine | ws)> = …`"), "{shown:#?}");
    assert!(shown[1].contains("`let out: List<Str in (mine | ws)> = …`, or, to write it too, `let out: Mut List<Str in (mine | ws)> = …`"), "{shown:#?}");
    assert!(shown[2].contains("A read-only type, `List<Str in (mine | ws)>`, takes it"), "{shown:#?}");
}
