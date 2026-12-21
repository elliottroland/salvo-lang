//! [ir-dump] The IR of every example's user module, as a golden snapshot:
//! the checker's own regression test, independent of either backend.

use std::path::Path;

use salvo_core::Program;

fn example_program(dir: &Path) -> Program {
    // [lsp-warm-std] Over the process's warm std cache (TESTS.md T3).
    salvo_testkit::front::expect_clean(salvo_testkit::front::project("kt", dir))
}

#[test]
fn example_ir_is_stable() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut dirs: Vec<_> = std::fs::read_dir(&examples)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        // Examples with dependencies need the CLI's loader; the CLI's IR dump covers them.
        .filter(|p| p.join("salvo.toml").exists() && !std::fs::read_to_string(p.join("salvo.toml")).unwrap_or_default().contains("[dependencies]"))
        .collect();
    dirs.sort();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let program = example_program(&dir);
        let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(errors.is_empty(), "{name}: {errors:?}");
        insta::assert_snapshot!(format!("ir_{name}"), text);
    }
}

/// [dump-rows] The checker's facts about one example's bodies — every
/// expression's type, the declaration each call resolved to, coercions and
/// moves — as `salvo dump --phase type-check --rows` prints them.
#[test]
fn example_facts_are_stable() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/iteration");
    let program = example_program(&dir);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    assert!(!checked.errors.iter().any(|d| d.is_error()));
    let text = salvo_core::facts::dump(&program, &symbols, &checked, &|f| !program.files[f].is_std);
    assert!(text.contains("-> std/core/list/size"), "{text}");
    insta::assert_snapshot!("facts_iteration", text);
}

/// [ir-linear-check] D4b: the IR dump dumps even a program the IR linear check
/// rejects, with each leak inlined as `!!! module:line:col: …` and the IR
/// still produced (exit 0). The dump is a debugging view; `salvo build` is what
/// fails. Here a dropped `Checked` arm (noticeboard #2) is a genuine leak, so
/// the dump must contain both the fn's IR and the inline marker.
#[test]
fn dump_inlines_a_linear_leak_and_still_produces_the_ir() {
    let src = "\
export linear struct Problem { code: Int }\n\
export fn close(p: Problem) -> None => !p {}\n\
export fn attempt() -> Result<Int, Problem> { return Err(Problem { code: 1 }) }\n\
export fn drops_it() -> Int { return attempt() ?: return 0 }\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    // Dumps rather than erroring (the leak is an IR-reliant check, not a type
    // error): returns `Ok` with the IR text.
    let (text, _errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("dump should succeed despite the leak");
    assert!(text.contains("fn main/drops_it"), "the IR body is dumped:\n{text}");
    assert!(text.contains("!!! main:"), "the leak is inlined with a location:\n{text}");
    assert!(text.contains("still owns a linear value"), "the leak message is inlined:\n{text}");
    // The arm is named by its type, not a bare index.
    assert!(text.contains("the `Problem` arm"), "the leaked arm is named:\n{text}");
    assert!(!text.contains("(arm 1)"), "the leak should not show a bare arm index:\n{text}");
    // The note lands on the line that produced the leak (the bind of the
    // picked value), not in a block after the fn.
    let on_line = text
        .lines()
        .any(|l| l.contains("let __pick") && l.contains("!!! main:"));
    assert!(on_line, "the leak note is on the line that produced it:\n{text}");
}

/// [handler-member-ns] [actor-dispatch] A handler's dispatch names the member
/// it calls by its effect and its name: two effects sharing a send member are
/// two calls, `Counter.bump` and `Logger.bump`.
#[test]
fn a_handler_call_names_the_effect_of_its_member() {
    let src = "\
actor effect Counter { send fn bump(n: Int, out: Reply<Int>) => !out }\n\
actor effect Logger { send fn bump(msg: Str, out: Reply<Int>) => !msg, !out }\n\
handler Both() for Ordered Counter, Logger {\n    mailbox { capacity: 4 }\n    state { sum: Int = 0 }\n\
    send fn Counter.bump(n: Int, out: Reply<Int>) { sum = sum + n\n        out.send(sum) }\n\
    send fn Logger.bump(msg: Str, out: Reply<Int>) { out.send(sum) }\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("the IR dumps");
    assert!(errors.is_empty(), "{errors:?}");
    assert!(text.contains("handler_call Counter.bump("), "{text}");
    assert!(text.contains("handler_call Logger.bump("), "{text}");
    insta::assert_snapshot!("ir_handler_call_names_its_effect", text.lines().filter(|l| l.contains("handler_call") || l.contains("__Cont_Both_") || l.contains("Counter_bump") || l.contains("Logger_bump")).collect::<Vec<_>>().join("\n"));
}

/// [proj-root-slot] [proj-handle] A pick of two positions in one container
/// joins to a position in it (one root throughout keeps `ref`), so the IR
/// types the pick and the write through it as a place in `squad`, as before
/// slots were in the types, its container `squad`'s list (the container its
/// lent arguments are handles into).
#[test]
fn a_pick_of_two_positions_in_one_container_is_a_position() {
    let src = "\
struct Player canbe Mut { name: Str, hp: Int }\n\
fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {\n    return todo!()\n}\n\
fn one(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {\n    let a = get(squad, 0) ?: return\n    let b = get(squad, 1) ?: return\n    let w = pick(a, b, c)\n    w.hp = 3\n}\n";
    let program = salvo_testkit::front::program("kt", &[("main.sv", src)]).program;
    let (text, _errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("the IR dumps");
    let one: String = text.lines().skip_while(|l| !l.contains("fn main/one")).take_while(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n");
    assert!(!one.is_empty(), "the IR of `one` is dumped:\n{text}");
    insta::assert_snapshot!("ir_pick_of_two_positions_in_one_container", one);
}

/// [dump-type-check] One example's typed dump (`salvo dump --phase
/// type-check`), as a golden snapshot: every choice the checker made
/// written out, and what Salvo cannot spell marked.
#[test]
fn example_type_check_dump_is_stable() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/iteration");
    let program = example_program(&dir);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    let text: String = (0..program.files.len())
        .filter(|f| !program.files[*f].is_std)
        .map(|f| format!("// {}\n{}", program.files[f].name, salvo_core::round_trip::dump_file(&program, &symbols, &checked, f, false)))
        .collect();
    insta::assert_snapshot!("type_check_iteration", text);
}

/// [dump-type-check] [round-trip] What each kind of choice reads as in the
/// typed dump: a callee by its full name and inferred type arguments, an
/// implicit by name, an operator as its call (a comparison as `cmp(…) < 0`,
/// `!=` as `!eq(…)`, grouping parentheses kept), an interpolated part as its
/// `to_str`, an unannotated binding's and a lambda's types, a generic
/// struct literal's type arguments; and, marked, a coercion, a narrowing,
/// the calls a `for` names and, with `--expr-types`, every type.
#[test]
fn the_type_check_dump_spells_each_kind_of_choice() {
    let main = "struct Box<T> {\n    v: T\n}\n\n\
                fn least<T>(a: T, b: T, ?cmp: (T, T) -> Int) -> Bool {\n    return cmp(a, b) < 0\n}\n\n\
                fn f(x: Int?, n: Long) -> Int {\n    let b = Box { v: 1 }\n    let k: (Int) -> Int = (a) -> { return a * 2 }\n    let s = (2 + 3) * b.v\n    if x is Int i {\n        let o: Int? = x\n        return k(i) + size(List(o))\n    }\n    for y in range(0, 2) {\n        let z = \"${y + 1}\"\n    }\n    let w = n + 1\n    return s\n}\n\n\
                fn g() -> Bool {\n    return least(1, 2)\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", main)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    let errors: Vec<String> = checked.errors.iter().filter(|d| d.is_error()).map(|d| d.render(&program.files)).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, false);
    for want in [
        "let b: main/Box<Int> = Box<Int> { v: 1 }",
        "return std/core/basic/Int.cmp(cmp(a, b), 0) < 0",
        "= (a: Int) -> Int {\n        return std/core/basic/Int.times(a, 2)\n    }",
        "let s: Int = std/core/basic/Int.times((std/core/basic/Int.plus(2, 3)), b.v)",
        "let o: Int? = x#{narrowed from Int?}#{as Int?}",
        "for y in std/core/range/range(0, 2) #{std/core/range/next}",
        "let z: Str = \"${std/core/basic/Int.to_str(std/core/basic/Int.plus(y, 1))}\"",
        "let w: Long = std/core/basic/Long.plus(n, 1#{as Long})",
        "return main/least<Int>(1, 2, cmp = std/core/basic/Int.cmp)",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    let typed = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, true);
    assert!(typed.contains("return s#{: Int}"), "{typed}");
}

/// [dump-resolve] One example's resolve dump (`salvo dump --phase resolve`),
/// as a golden snapshot: every name with what resolution bound it to.
#[test]
fn example_resolve_dump_is_stable() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/iteration");
    let program = example_program(&dir);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let text: String = (0..program.files.len())
        .filter(|f| !program.files[*f].is_std)
        .map(|f| format!("// {}\n{}", program.files[f].name, salvo_core::names::dump::dump_file(&program, &resolution, &symbols, f, false)))
        .collect();
    insta::assert_snapshot!("resolve_iteration", text);
}

/// [dump-spelling] A bare name several namespaced functions of one module answer lists their
/// full names, the program's own first: `get#{main/A.get, main/B.get, …}`.
#[test]
fn a_bare_name_two_namespaces_answer_lists_both_full_names() {
    let src = "struct A { n: Int }\nstruct B { n: Int }\nfn A.get(a: A) -> Int { return a.n }\nfn B.get(b: B) -> Int { return b.n }\nfn f(a: A) -> Int { return get(a) }\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    assert!(text.contains("get#{main/A.get, main/B.get, "), "{text}");
}

/// [dump-resolve] [dump-spelling] What each kind of name reads as in the
/// resolve dump: another module's declaration with its module (an import
/// alias as the declaration's own name), a callee by its selector, a name of
/// several modules as the set, a variable by where its binding is written
/// (an implicit group's member at the spread), std's own names bare, and a
/// name nothing answers as `#{???}`.
#[test]
fn the_resolve_dump_spells_each_kind_of_name() {
    let shapes = "export struct Point {\n    x: Int\n}\n\nexport fn show(p: Point) -> Str {\n    return \"${p.x}\"\n}\n\nexport fn describe(n: Int) -> Str {\n    return \"${n}\"\n}\n";
    let main = "import shapes/Point as P\nimport shapes/show\nimport shapes/describe\n\n\
                fn describe(s: Str) -> Str => !s {\n    return s\n}\n\n\
                fn least<T>(a: T, b: T, ?Ordered<T>) -> Bool {\n    return cmp(a, b) < 0\n}\n\n\
                fn main() [use] {\n    use StdConsole()\n    let p: P = P { x: 1 }\n    println(show(p))\n    println(describe(1))\n    println(main/describe(\"a\"))\n    let n = size(List(1, 2))\n    println(\"${n}\")\n}\n";
    let program = salvo_testkit::front::clean_program("kt", &[("shapes.sv", shapes), ("main.sv", main)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    for want in [
        "let p: shapes/Point = shapes/Point { x: 1 }",
        "println(shapes/show(p#{15:9}))",
        "println(describe#{main/describe, shapes/describe}(1))",
        "println(main/describe(\"a\"))",
        "return cmp#{9:26}(a#{9:13}, b#{9:19}) < 0",
        "let n = size(List(1, 2))",
        "println(\"${n#{19:9}}\")",
        "use StdConsole()",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    // [qual-depend] A value block's place is a variable read and its
    // constant nothing; [effect-available] a member reached only through
    // the body's effect list (an alias of another module) is that effect's;
    // and inside a lambda, whose fn type says what it performs, a name
    // nothing written answers is the type phase's.
    let svc = "export effect Clock {\n    fn now() -> Int\n}\n\nexport effects Time = [Clock]\n";
    let main = "import svc/Time\n\n\
                fn f(xs: List<Int>, i: Idx(xs) Int) [Time] -> Bool {\n    let k = () -> later()\n    return i is InRange(0, 9) && now() > 0\n}\n";
    let program = salvo_testkit::front::program("kt", &[("svc.sv", svc), ("main.sv", main)]).program;
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    for want in [
        "i: Idx(xs#{3:6}) Int",
        "let k = () -> later#{deferred}()",
        "return i#{3:21} is InRange(0, 9) && Clock.now() > 0",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    // A name nothing answers, in a program the checker refuses.
    let broken = salvo_testkit::front::program("kt", &[("main.sv", "fn f() -> Int {\n    let q: Pont = 1\n    return missing(q)\n}\n")]).program;
    let symbols = salvo_core::Symbols::collect(&broken);
    let resolution = salvo_core::resolve(&broken);
    let file = broken.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&broken, &resolution, &symbols, file, false);
    assert!(text.contains("let q: Pont#{???} = 1") && text.contains("return missing#{???}(q#{2:9})"), "{text}");
}

/// A program with a comptime template stamped by a `by` (at a struct with a
/// tuple field, so the stamp makes a comptime call `[to_json(t.[field])]`,
/// which stamps a hidden fn), for the dumps of what the expansion produced.
const STAMPED: &str = "struct Person {
    name: Str
    pair: (Str, Int)
}
fn Person.to_json(t: Person) -> Str by to_json


comptime fn to_json<T is Struct>(t: T) -> Str {
    let json = Mut Str(\"{\")
    [for field in T.fields] {
        json.(string/append)(\"\\\"${field.name}\\\": \")
        [when field.type.kind] {
            is Struct { json.(string/append)([to_json(t.[field])]) }
            is Union { json.(string/append)([site]/to_json(t.[field])) }
            is Tuple { json.(string/append)([to_json(t.[field])]) }
            is FnType { refuse!(\"no functions\") }
            is Opaque { json.(string/append)([site]/to_json(t.[field])) }
        }
        [if !field.last] {
            json.(string/append)(\", \")
        }
    }
    json.(string/append)(\"}\")
    return json
}

comptime fn to_json<T is Tuple>(t: T) -> Str {
    let json = Mut Str(\"[\")
    [for index in T.indices] {
        [when index.type.kind] {
            is Struct { json.(string/append)([to_json(t.[index])]) }
            is Union { json.(string/append)([site]/to_json(t.[index])) }
            is Tuple { json.(string/append)([to_json(t.[index])]) }
            is FnType { refuse!(\"no functions\") }
            is Opaque { json.(string/append)([site]/to_json(t.[index])) }
        }
        [if !index.last] {
            json.(string/append)(\", \")
        }
    }
    json.(string/append)(\"]\")
    return json
}

fn to_json(str: Str) -> Str {
    return \"\\\"${str}\\\"\"
}

fn to_json(num: Int) -> Str {
    return num.to_str()
}

fn main() [use] {
    use StdConsole()
    println(to_json(Person { name: \"Roland\", pair: (\"age\", 36) }))
}
";

/// [dump-resolve] [ast-print] The resolve dump prints the expanded tree: a
/// stamped fn's body, with what each name in it resolved to (the stamp's
/// `[site]/to_json` as `main/to_json`), and the hidden fn a
/// comptime call stamped, each under a comment saying what produced it; the
/// templates are gone.
#[test]
fn the_resolve_dump_shows_what_the_expansion_produced() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", STAMPED)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    for want in [
        "// stamped from comptime fn `to_json` (main.sv:8) at `Person`, for the `by` at main.sv:5\nfn Person.to_json(t: main/Person) -> Str {",
        "json#{8:9}.(string/append)(to_json#{main/to_json, main/Person.to_json}(t#{7:19}.name))",
        "json#{8:9}.(string/append)(main/__salvo_comptime_main_to_json_0_(t#{7:19}.pair))",
        "// hidden fn for a comptime call `[to_json(…)]` at `(Str, Int)`, made stamping the `by` at main.sv:5: stamped from comptime fn `to_json` (main.sv:27)\nfn __salvo_comptime_main_to_json_0_(t: (Str, Int)) -> Str {",
        "json#{33:9}.(string/append)(to_json#{main/to_json, main/Person.to_json}(t#{32:37}.1))",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    assert!(!text.contains("comptime fn to_json<"), "the templates are gone: {text}");
}

/// [dump-type-check] [ast-print] The type-check dump prints the expanded
/// tree too: in a stamped body and a comptime call's hidden fn, each call
/// with the overload it chose (the stamp's `[site]/to_json` as `main/to_json`,
/// the hidden fn by its name), each binding with its inferred type, and the
/// conversions the checker made.
#[test]
fn the_type_check_dump_shows_what_the_expansion_produced() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", STAMPED)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, false);
    for want in [
        "// stamped from comptime fn `to_json` (main.sv:8) at `Person`, for the `by` at main.sv:5\nfn Person.to_json(t: Person) -> Str {\n    let json: Mut Str = Mut Str(\"{\")",
        "json.(string/append)(main/to_json(t.name))",
        "json.(string/append)(main/__salvo_comptime_main_to_json_0_(t.pair))",
        "return json#{as Str}",
        "fn __salvo_comptime_main_to_json_0_(t: (Str, Int)) -> Str {\n    let json: Mut Str = Mut Str(\"[\")",
        "json.(string/append)(main/to_json(t.1))",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    let typed = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, true);
    assert!(typed.contains("main/to_json(t#{: (Str, Int)}.0#{: Str})#{: Str}"), "{typed}");
}

/// A program with each lowered operator [when-lowered]: a pick over a call
/// (bound to a temporary) and over places (matched where they are), a `?.`
/// and a `?>`.
const PICKS: &str = "struct P {
    name: Str?
}

fn f() -> Int? {
    return 1
}

fn g(x: Int?, y: Int?, p: P) -> Int {
    let a = f() ?: 0
    let n = p.name?.size()
    let c = y ?> _ + 1
    let s = p.name ?: \"none\"
    let b = x ?: return 2
    return a + b
}

fn h(t: Int | Str | None) -> Int {
    let _k = t ?: 0
    return 1
}

type IntOrStr = Int | Str
";

/// [dump-resolve] [when-lowered] [ast-print] The resolve dump prints a
/// lowered `?:`, `?.` and `?>` as the `when` it became (user decision
/// 2026-11-09): the temporary the lowering bound, if any, the reads of it
/// where the operator had `_`, and the arm holes unresolved, under a
/// comment naming the operator.
#[test]
fn the_resolve_dump_shows_a_lowered_pick_as_its_when() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", PICKS)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    for want in [
        // [pick-kept-binder] The kept branch reads its generated binder.
        "    let a = when __pick1_ = main/f() {\n        // desugared from `f() ?: 0`\n        is #{kept} __kept1_ {\n            __kept1_#{12:20}\n        }\n        is #{last} {\n            0\n        }\n    }",
        "    let n = when __nav2_ = p#{9:24}.name {\n        // desugared from `p.name?.size()`\n        is #{kept} __kept2_ {\n            __kept2_#{21:20}.size()\n        }\n        is #{last} {\n            __nav2_#{19:18}\n        }\n    }",
        "    let c = when __safe3_ = y#{9:15} {\n        // desugared from `y ?> _ + 1`\n        is #{kept} __kept3_ {\n            __kept3_#{30:20} + 1\n        }\n        is #{last} {\n            __safe3_#{28:18}\n        }\n    }",
        // A place is matched where it is: no temporary.
        "    let s = when p#{9:24}.name {\n        // desugared from `p.name ?: \"none\"`\n        is #{kept} __kept4_ {\n            __kept4_#{39:20}\n        }",
        "    let b = when x#{9:6} {\n        // desugared from `x ?: (return 2)`\n        is #{kept} __kept5_ {\n            __kept5_#{48:20}\n        }\n        is #{last} {\n            return 2\n        }\n    }",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    assert!(!text.lines().any(|l| l.contains("?:") && !l.trim_start().starts_with("//")), "only the comments name the operator:\n{text}");
}

/// [dump-resolve] [syntax-lowered] [ast-print] One use of each piece of
/// sugar the lowering writes out before resolution.
const SUGAR: &str = "qualifier NonNegative for Int {
    fn qualifies(int: Int) -> Bool {
        return int >= 0
    }
}

fn g(x: Int) -> Int {
    let a = x as! NonNegative
    let b = x as? NonNegative
    let n = 1
    n += a
    n **= 2
    let s = \"json\"
    let t = s !is \"text\" && s is \"json\" | \"yaml\"
    let u = s !is \"json\" | \"text\"
    let m = Map(\"a\": 1, s: n)
    return n
}
";

/// [dump-resolve] [syntax-lowered] [ast-print] The resolve dump prints what
/// the sugar lowering wrote, under a comment giving the sugar as it was
/// written.
#[test]
fn the_resolve_dump_names_the_sugar_each_lowering_came_from() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", SUGAR)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    for want in [
        "// desugared from `x as! NonNegative`",
        "// desugared from `x as? NonNegative`",
        "    // desugared from `n += a`\n    n#{",
        "    // desugared from `n **= 2`\n    n#{",
        "#{desugared from `s !is \"text\"`}",
        "#{desugared from `s is \"json\" | \"yaml\"`}",
        "#{desugared from `s !is \"json\" | \"text\"`}",
        "#{desugared from `\"a\": 1`}",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
}

/// [dump-type-check] [when-lowered] [round-trip] The type-check dump prints
/// a lowered `?:`, `?.` and `?>` as the `when` it became, each hole with the
/// arms the checker took for it (`#{kept: Int}`, `#{last: None}`) and
/// the temporary's reads with their narrowing; the round trip still writes
/// the operator, and checks it again to the same choices.
#[test]
fn the_type_check_dump_shows_a_lowered_pick_as_its_when() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", PICKS)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    let errors: Vec<String> = checked.errors.iter().filter(|d| d.is_error()).map(|d| d.render(&program.files)).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let text = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, false);
    for want in [
        "    let a: Int = when __pick1_ = main/f() {\n        // desugared from `f() ?: 0`\n        is #{kept: Option.Some Int} __kept1_ {\n            __kept1_\n        }\n        is #{last: None} {\n            0\n        }\n    }",
        "    let n: Int? = when __nav2_ = p.name {\n        // desugared from `p.name?.size()`\n        is #{kept: Option.Some Str} __kept2_ {\n            __kept2_.(std/core/string/size)()#{as Int?}\n        }\n        is #{last: None} {\n            __nav2_#{narrowed from Str?}\n        }\n    }",
        "    let c: Int? = when __safe3_ = y {\n        // desugared from `y ?> _ + 1`\n        is #{kept: Option.Some Int} __kept3_ {\n            std/core/basic/Int.plus(__kept3_, 1)#{as Int?}\n        }\n        is #{last: None} {\n            __safe3_#{narrowed from Int?}\n        }\n    }",
        "    let s: Str = when p.name {\n        // desugared from `p.name ?: \"none\"`\n        is #{kept: Option.Some Str} __kept4_ {\n            __kept4_\n        }\n        is #{last: None} {\n            \"none\"\n        }\n    }",
        "    let b: Int = when x {\n        // desugared from `x ?: (return 2)`\n        is #{kept: Option.Some Int} __kept5_ {\n            __kept5_\n        }\n        is #{last: None} {\n            return 2\n        }\n    }",
    ] {
        assert!(text.contains(want), "missing `{want}` in:\n{text}");
    }
    let typed = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, true);
    assert!(typed.contains("is #{kept: Option.Some Int} __kept1_ {\n            __kept1_#{: Int}\n        }"), "{typed}");
    // [op-elvis-last] Every arm but the last is kept, `None` the last; the join of the kept arm's
    // `Int | Str` and the `0` is the subset of the one union holding them [union-join].
    assert!(text.contains("    let _k: main/IntOrStr = when t {\n        // desugared from `t ?: 0`\n        is #{kept: Option.Some main/IntOrStr} __kept6_ {\n            __kept6_\n        }\n        is #{last: None} {\n            0#{as main/IntOrStr}\n        }\n    }"), "{text}");
    // The round trip writes the operators, which parse and check back.
    let source = salvo_core::round_trip::write_out(&program, &symbols, &checked, file).text;
    for want in ["let a: Int = main/f() ?: 0", "let n: Int? = p.name?.size()", "y ?> std/core/basic/Int.plus(_, 1)", "p.name ?: \"none\"", "x ?: (return 2)"] {
        assert!(source.contains(want), "missing `{want}` in:\n{source}");
    }
    assert!(!source.contains("#{") && !source.contains("__pick"), "{source}");
    let again = salvo_testkit::front::clean_program("kt", &[("main.sv", source.as_str())]);
    let symbols = salvo_core::Symbols::collect(&again);
    let resolution = salvo_core::resolve(&again);
    let rechecked = salvo_testkit::front::check_with("kt", &again, &resolution, &symbols);
    assert!(!rechecked.errors.iter().any(|d| d.is_error()), "{source}");
}

/// [op-elvis-last] [when-lowered] [ir-switch] In the IR a lowered pick is a
/// switch whose first arm tests every kept arm, by runtime position, and
/// whose last is the `else`: the backends see the checker's arms.
#[test]
fn the_ir_of_a_pick_tests_its_kept_arms_and_elses_the_last() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", PICKS)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(errors.is_empty(), "{errors:?}");
    let h = &text[text.find("fn main/h").expect("h")..];
    let want = "read t {\n    arm#0 (arms [0, 1]) {\n      narrow#2[switch#1.arm#0] __kept6_: Int | Str = t\n      value read __kept6_\n    }\n    arm#1 (else) {\n      value make_union[Int | Str]#0=IntOrStr§main.Int(0)\n    }";
    assert!(h.contains(want), "missing `{want}` in:\n{h}");
}

/// [union-refusal] [call-over] A call by name on a union no function takes whole is
/// refused, and the refusal names `over`: one call per arm (`over *`), or
/// narrowing; several union operands name `over (*, *)`; an operand after
/// one that computes says to bind first.
#[test]
fn a_refused_call_over_a_union_names_over() {
    let src = "struct A { x: Int }\nstruct B { x: Str }\n\nfn A.f(a: A) [] -> Int {\n    return a.x\n}\n\nfn B.f(b: B) [] -> Str {\n    return b.x.copy()\n}\n\n\
               fn two(a: A, b: A) [] -> Int {\n    return 1\n}\n\n\
               fn next() [] -> Int {\n    return 1\n}\n\nfn add(n: Int, a: A) [] -> Int {\n    return n\n}\n\n\
               fn k(u: A | B, v: A | B) [] -> None {\n    let _a = f(u)\n    let _b = two(u, v)\n    let _c = add(next(), u)\n}\n
type AOrB = A | B
";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    let errors: Vec<&str> = checked.errors.iter().filter(|d| d.is_error()).map(|d| d.message.as_str()).collect();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(errors[0].contains("`f(…) over *`") && errors[0].contains("narrow the union"), "{}", errors[0]);
    assert!(errors[1].contains("`two(…) over (*, *)`"), "{}", errors[1]);
    assert!(errors[2].contains("bind it, and the operands before it, to names first, then write `over`"), "{}", errors[2]);
}

/// [union-refusal] [union-derive] An implicit fill over a union no function
/// takes whole is refused, in an interpolation too, and the refusal names the
/// carved form (`println(…) over *`); a union nested in the position's type
/// cannot be carved, and the refusal names the union's own function, declared
/// in its body. `Left Int | Right Int` with only `to_str(Int)` is the second.
#[test]
fn a_refused_fill_over_a_union_names_the_carved_form() {
    let src = "type Pair = Left Int | Right Int\n\nfn read(n: Int) [] -> Pair {\n    if n > 0 {\n        return Left(n)\n    }\n    return Right(n)\n}\n\n\
               fn k(u: Int | Str, xs: List<Str | Int>) [Console] -> None {\n    println(u)\n    println(read(1))\n    println(xs)\n    println(\"${xs}\")\n    println(u) over *\n}\n
type IntOrStr = Int | Str
";
    let out = salvo_testkit::front::check_main(src);
    let messages = out.error_messages();
    let ids: Vec<&str> = out.diagnostics().filter(|d| d.is_error()).filter_map(|d| d.id).collect();
    assert_eq!(ids, ["implicit-fit:no-fill", "implicit-resolve:no-fit", "implicit-recursive:incomplete", "implicit-fit:no-fill"], "{messages:#?}");
    assert!(messages[0].contains("`println(…) over *`"), "{}", messages[0]);
    assert!(messages[1].contains("`println(…) over *`"), "{}", messages[1]);
    assert!(messages[2].contains("in its body") && !messages[2].contains("over *"), "{}", messages[2]);
}

/// [call-over] [ir-switch] In the IR a call carved with `over *` is a branch
/// on each arm, each narrowing the operand to its arm and calling that arm's
/// overload with its payload [union-arm-reading].
#[test]
fn the_ir_of_an_over_call_has_a_branch_per_arm() {
    let src = "struct A { x: Int }\nstruct B { x: Str }\n\nfn A.f(a: A) [] -> Int {\n    return a.x\n}\n\nfn B.f(b: B) [] -> Str {\n    return b.x.copy()\n}\n\n\
               fn k(u: A | B) [] -> Int | Str {\n    return f(u) over *\n}\n
type AOrB = A | B
type IntOrStr = Int | Str
";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(errors.is_empty(), "{errors:?}");
    let k = &text[text.find("fn main/k").expect("k")..];
    for want in ["(read u is arm 0)", "u~1: main/A = u\n", "call main/A.f(read u~1)", "u~2: main/B = u\n", "call main/B.f(read u~2)"] {
        assert!(k.contains(want), "missing `{want}` in:\n{k}");
    }
}

/// The program of [`the_dumps_show_what_was_written`]: parentheses and
/// literal spellings in `f` (its bindings' positions are in the wants
/// below), comments everywhere else.
const WRITTEN: &str = "fn f(a: Bool, b: Bool, x: Int) -> Int {
    let y = ((x))
    let z = (a && b) || a
    if (z) {
        return (y + 1_000) * 2
    }
    let s = \"\\$a \\'q\\' ${(x)}\"
    let c = '\\\"'
    let d = 0.500_5
    let t: (Int | Str)? = None
    return y
}

struct Point {
    x: Int // the x
    y: Int
}

comptime fn names<T is Struct>(t: T) [] -> Str {
    let out = \"\"
    [for field in T.fields] {
        // in the template
        out = \"${out}${field.name}\"
    }
    return out
}

fn names(t: Point) [] -> Str by names

fn show(p: Point) [Console] {
    // a leading comment
    let q = Point { x: 1, y: 2 } // trailing

    println(names(q))
    // closing show
}

type IntOrStr = Int | Str
";

/// [dump-resolve] [dump-type-check] [expr-group] [lit-spelling]
/// [fmt-comments] Both dumps print the program as it was written: with the
/// parentheses and the literal spellings it was written with (the expanded
/// tree keeps them, and the printer writes them), and with its comments,
/// where they were written; the code a comptime fn stamps has none of its
/// template's, and a template the stamping removed takes its comments with
/// it.
#[test]
fn the_dumps_show_what_was_written() {
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", WRITTEN)]);
    let symbols = salvo_core::Symbols::collect(&program);
    let resolution = salvo_core::resolve(&program);
    let file = program.files.iter().position(|f| f.name == "main.sv").unwrap();
    let resolved = salvo_core::names::dump::dump_file(&program, &resolution, &symbols, file, false);
    for want in ["let y = ((x#{1:", "let z = (a#{1:6} && b#{1:15}) || a#{1:6}", "if (z#{3:9}) {", "return (y#{2:9} + 1_000) * 2", "\"\\$a \\'q\\' ${(x#{1:", "let c = '\\\"'", "let d = 0.500_5", "let t: (Int | Str)? = None"] {
        assert!(resolved.contains(want), "resolve dump, spellings: missing `{want}` in:\n{resolved}");
    }
    let checked = salvo_testkit::front::check_with("kt", &program, &resolution, &symbols);
    let errors: Vec<String> = checked.errors.iter().filter(|d| d.is_error()).map(|d| d.render(&program.files)).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let typed = salvo_core::round_trip::dump_file(&program, &symbols, &checked, file, false);
    for want in ["let y: Int = ((x))", "let z: Bool = (a && b) || a", "if (z) {", "std/core/basic/Int.times((std/core/basic/Int.plus(y, 1_000)), 2)", "${std/core/basic/Int.to_str((x))}", "let c: Char = '\\\"'", "let d: Double = 0.500_5"] {
        assert!(typed.contains(want), "type-check dump, spellings: missing `{want}` in:\n{typed}");
    }
    for (name, dump) in [("resolve", &resolved), ("type-check", &typed)] {
        for want in ["    x: Int // the x\n    y: Int\n}", "{\n    // a leading comment\n    let q", "} // trailing\n\n    ", "\n    // closing show\n}"] {
            assert!(dump.contains(want), "{name} dump, comments: missing `{want}` in:\n{dump}");
        }
        assert!(!dump.contains("in the template"), "{name} dump, comments: the template's comment:\n{dump}");
    }
}

/// [loop-do] [ir-loop] [ir-dump] A `do` loop is a `loop` marked `do-while`,
/// with a first-pass flag: the test is skipped on the way in, and a
/// `continue` reaches it. A narrowing the body reads is the checker's, made
/// at the read (`loop#n body`); what the test narrows is not carried into
/// the body.
#[test]
fn a_do_loop_dumps_as_a_flag_loop() {
    let src = "\
fn step(n: Int) -> Int | Str {\n    if n > 2 {\n        return \"done\"\n    }\n    return n\n}\n\n\
fn walk(x: Int | Str) -> Int {\n    let v = x\n    if v !is Int {\n        return 0\n    }\n    let total = 0\n    do {\n        let Int n = v\n        total = total + n\n        if total > 10 {\n            continue\n        }\n        v = step(n + 1)\n    } while v is Int\n    return total\n}\n
type IntOrStr = Int | Str
";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    insta::assert_snapshot!("ir_do_loop", text);
}

/// [ir-retype] [qual-retype] `place ::= L` with a drop or keep list is one
/// re-typing node of the place: its type before and after, the type it
/// reads as (`by drop-mut` where a read converts), and the local later reads go through
/// where a wrapper comes off a narrowed field (`bound`). A written type or
/// the bare form is an assignment of the converted value.
#[test]
fn a_retyping_statement_dumps_as_one_node() {
    let src = "\
struct Person canbe Mut {
    name: Str
}

provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
type Nested = Good (Result<Int, Str>) | Bad Str

struct H {
    result: Good (Result<Int, Str>) | Bad Str
}

fn read(p: Person) -> None => p {}
fn nested() -> Good (Result<Int, Str>) | Bad Str { return bad(\"e\") }

fn main() {
    let p = Mut Person { name: \"a\" }
    p ::= -Mut
    read(p)
    let h = H { result: nested() }
    if h.result is Good {
        h.result ::= -Good
    }
}
";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    insta::assert_snapshot!("ir_retype_statement", text);
}

/// [when-union-head] A head that lists `None` with other arms is one
/// `none or …` test over the arms it lists, values on a literal arm kept
/// (COMPLETED.md "Design record: unions and `over`", section 9, item 1: it was a `None` test alone).
#[test]
fn a_when_head_with_none_tests_its_other_arms_too() {
    let src = "\
type StrOrInt = Str | Int

fn kind(x: Str | None | Int) -> Str {
    return when x {
        is Str | None { \"sn\" }
        is Int { \"i\" }
    }
}

type Level = \"debug\" | \"info\" | Int\n\nfn level(x: Level?) -> Str {
    return when x {
        is None | \"debug\" { \"quiet\" }
        is \"info\" { \"info\" }
        is Int { \"n\" }
    }
}
";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("checks");
    assert!(errors.is_empty(), "{errors:?}");
    assert!(text.contains("(none or arm 0)"), "{text}");
    insta::assert_snapshot!("ir_when_union_head_with_none", text);
}

/// [ir-coerce] [union-arm-entry] Pins of the IR for the union conversions of
/// ROADMAP 0cf, taken before the declared-tags work. A re-wrap across
/// tags carries the core's arm map (`Yes Int` into the `Yes Int` arm); a
/// narrowed `NonEmpty Str` tagged `Proved` enters that arm.
#[test]
fn union_conversions_lower_as_before_the_tags_work() {
    let src = "\
fn rr() -> Result<Int, Int> {\n    return Ok(1)\n}\n\
type Answer = Yes Int | Other Str\ntype Swapped = Other Str | Yes Int\nfn y_of(b: Bool) -> Answer {\n    if b { return 1 }\n    return \"s\"\n}\n\
fn main() -> None {\n    let _r = rr()\n    let y = y_of(true)\n    let _x: Swapped = y\n    let s = \"abc\"\n    if s is NonEmpty {\n        let _u: Text = Proved s\n    }\n}\ntype Text = Proved NonEmpty Str | Unproved Str\n";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("the IR dumps");
    assert!(errors.is_empty(), "{errors:?}");
    for line in [
        "let _x: Str | Int = rewrap[Int | Str -> Str | Int]#[1, 0](!read y)",
        "let _u: Proved Str | Unproved Str = make_union[Proved Str | Unproved Str]#0=Text§main.Proved(read s)",
    ] {
        assert!(text.lines().any(|l| l.trim_start().ends_with(line)), "`{line}` is not in the IR:\n{text}");
    }
}

/// [union-convert] [ir-coerce] A value of one named union rebuilt as another carries the core's
/// arm map, paired by tag (`Fst` enters `Fst` whichever position it has), and, where an arm's payload
/// is a named union of another ceiling, that payload's own rebuild.
#[test]
fn a_rebuild_across_ceilings_carries_the_arm_map_and_the_payload_rebuilds() {
    let src = "type Fst2 = Fst Int | Snd Int
type Snd2 = Snd Int | Fst Int
type PE = InvalidValue Str | Eof Int
type PH = Http Int | InvalidValue Str | Eof Int
type R1 = Ok2 Int | Err2 PE
type R2 = Ok2 Int | Err2 PH

fn swap(a: Fst2) -> Snd2 => !a {
    return a
}

fn deep(r: R1) -> R2 => !r {
    return r
}
";
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", src)]);
    let (text, errors) = salvo_testkit::front::dump_ir("kt", &program, false, None).expect("the IR dumps");
    assert!(errors.is_empty(), "{errors:?}");
    for line in [
        "return rewrap[Fst Int | Snd Int -> Snd Int | Fst Int]#[1, 0](!read a)",
        "#[0, 1]{1: [Str | Int -> Http Int | Str | Eof Int]#[1, 2]}(!read r)",
    ] {
        assert!(text.contains(line), "`{line}` is not in the IR:\n{text}");
    }
}
