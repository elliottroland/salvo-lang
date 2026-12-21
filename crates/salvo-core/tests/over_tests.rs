//! [call-over] [call-over-cells] What the checker records of an `over` call
//! beyond its diagnostics: how many leaves its condition chain has, what each
//! leaf's call reached, and the dump that shows them. The diagnostics are test
//! data, `tests/check/over/` (TESTS.md T1).

const JSON: &str = "struct Num { value: Int }\nstruct Txt { value: Str }\nstruct Nul {}\ntype Json = Num | Txt | Nul\ntype JsonOrStr = Json | Str\n";

/// The leaves of each `over` call in `src`'s own file, in source order, and
/// whether its `else` is the trap.
fn plans(src: &str) -> Vec<(usize, bool)> {
    let out = salvo_testkit::front::check_main(src);
    let errors = out.errors();
    assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let mut rows: Vec<(u32, usize, bool)> =
        out.checked.over_plans.iter().filter(|(k, _)| k.file() == user && k.copy == 0).map(|(k, p)| (k.span.start, p.leaves as usize, p.trap)).collect();
    rows.sort();
    rows.into_iter().map(|(_, n, t)| (n, t)).collect()
}

/// [call-over-cells] The worked examples: each alternative's leaves, the
/// cells already claimed dropped, a partly claimed leaf kept whole.
#[test]
fn worked_examples_make_their_calls() {
    let src = format!(
        "{JSON}
fn Json.f(a: Json, b: Json) [] -> Int {{ return 1 }}
fn Str.f(a: Str, b: Str) [] -> Int {{ return 2 }}
fn Json.g(a: Json, b: Json) [] -> Int {{ return 1 }}
fn g<A, B>(a: A, b: B) [] -> Int {{ return 3 }}
fn Int.pad(s: Int, n: Int) [] -> Str {{ return \"int\" }}
fn Str.pad(s: Str, n: Int) [] -> Str {{ return \"str\" }}
fn one(a: Json | Str, b: Json | Str, v: Int) [] -> Int {{ return f(a, b) over Json | Str else {{ v }} }}
fn two(a: Json | Str, b: Json | Str) [] -> Int {{ return g(a, b) over (Json, Json) | (*, *) }}
fn three(a: Json | Str, b: Json | Str) [] -> Int {{ return g(a, b) over (Json, *) | (*, Json) | (Str, Str) }}
fn four(a: Json | Str, b: Json | Str) [] -> Int {{ return g(a, b) over (*, *) }}
fn five(u: Int | Str) [] -> Str {{ return pad(u, 2) over Int | Str }}
type IntOrStr = Int | Str
"
    );
    assert_eq!(plans(&src), vec![(2, false), (4, true), (4, true), (4, true), (2, true)]);
}

/// [call-over] A named part list makes the calls its alternatives would,
/// written in its place: alone, beside a written alternative (which keeps
/// its place in the claim order), and named by another list.
#[test]
fn part_lists_make_the_calls_written_in_their_place() {
    let src = format!(
        "{JSON}
over Pairs = (Json, *) | (*, Json)
over Every = (*, *)
over Again = Every
fn Json.g(a: Json, b: Json) [] -> Int {{ return 1 }}
fn g<A, B>(a: A, b: B) [] -> Int {{ return 3 }}
fn three(a: Json | Str, b: Json | Str) [] -> Int {{ return g(a, b) over Pairs | (Str, Str) }}
fn four(a: Json | Str, b: Json | Str) [] -> Int {{ return g(a, b) over Again }}
fn two(a: Json | Str, b: Json | Str) [] -> Int {{ return g(a, b) over (Json, Json) | Every }}
"
    );
    assert_eq!(plans(&src), vec![(4, true), (4, true), (4, true)]);
}

/// [call-over-cells] The typed dump prints each leaf: its cell, the function
/// its call reached and its type, then the trap.
#[test]
fn the_dump_prints_the_leaves() {
    let src = format!(
        "{JSON}
fn Json.show(j: Json) [] -> Str {{ return \"json\" }}
fn Str.show(s: Str) [] -> Str {{ return \"str\" }}
fn show<T>(x: T) [] -> Str {{ return \"generic\" }}
fn shown(u: Json | Str) [] -> Str {{ return show(u) over Json | Str }}
"
    );
    let out = salvo_testkit::front::check_main(&src);
    assert!(out.errors().is_empty(), "{:#?}", out.errors());
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let symbols = salvo_core::Symbols::collect(&out.program);
    let dump = salvo_core::round_trip::dump_file(&out.program, &symbols, &out.checked, user, false);
    assert!(dump.contains("#{over: (main/Json) main/Json.show: Str, (Str) main/Str.show: Str, else: unreachable}"), "{dump}");
}

/// [call-over-cells] The IR is the condition chain: one arm test per leaf,
/// each leaf's call, and the trap; no node of its own.
#[test]
fn the_ir_is_the_condition_chain() {
    let src = format!(
        "{JSON}
fn Json.show(j: Json) [] -> Str {{ return \"json\" }}
fn Str.show(s: Str) [] -> Str {{ return \"str\" }}
fn shown(u: Json | Str) [] -> Str {{ return show(u) over Json | Str }}
"
    );
    let program = salvo_testkit::front::clean_program("kt", &[("main.sv", &src)]);
    let (dump, errors) = match salvo_testkit::front::dump_ir("kt", &program, false, None) {
        Ok(out) => out,
        Err(errors) => panic!("{errors:#?}"),
    };
    assert!(errors.is_empty(), "{errors:#?}");
    let shown = &dump[dump.find("fn main/shown").expect("shown")..];
    let shown = &shown[..shown.find("\n}").expect("end")];
    assert_eq!(shown.matches(" is arm").count(), 2, "{shown}");
    assert!(shown.contains("call main/Json.show(") && shown.contains("call main/Str.show("), "{shown}");
    assert!(shown.contains("unreachable"), "{shown}");
}

/// [over-fn-value] The typed dump of `f over P` prints the leaves of the
/// lambda it stands for: what each leaf's call reached, the visible
/// function where the leaf's arguments do not fit an implicit of the
/// enclosing fn, and the implicit (a local, so no function's name) where
/// they do.
#[test]
fn a_carved_function_value_reaches_each_leafs_function() {
    let src = format!(
        "{JSON}
fn Json.show(j: Json) [] -> Str {{ return \"json\" }}
fn Str.show(s: Str) [] -> Str {{ return \"str\" }}
fn show<T>(x: T) [] -> Str {{ return \"generic\" }}
fn Int.text(i: Int) [] -> Str {{ return \"i\" }}
fn Str.text(s: Str) [] -> Str {{ return \"s\" }}
fn apply<T, R>(x: T, g: (v: T) -> R) [] -> R {{ return g(x) }}
fn shown(u: Json | Str) [] -> Str {{ return apply(u, show over Json | Str) }}
fn some(u: Int | Str, ?text: (x: Str) -> Str) [] -> Str {{ return apply(u, text over Int | Str) }}

type IntOrStr = Int | Str
"
    );
    let out = salvo_testkit::front::check_main(&src);
    assert!(out.errors().is_empty(), "{:#?}", out.errors());
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let symbols = salvo_core::Symbols::collect(&out.program);
    let dump = salvo_core::round_trip::dump_file(&out.program, &symbols, &out.checked, user, false);
    assert!(dump.contains("show over Json | Str#{over: (main/Json) main/Json.show: Str, (Str) main/Str.show: Str, else: unreachable}"), "{dump}");
    let some = &dump[dump.find("fn some").expect("some")..];
    assert!(some.contains("#{over: (Int) main/Int.text: Str, (Str): Str, else: unreachable}"), "{some}");
}

/// [over-fn-value] It is not the function passed by name: by name one
/// function is selected for the slot's whole type (here the whole-union
/// `eq`), while each leaf of `eq over …` selects its own.
#[test]
fn a_carved_function_value_is_not_the_function_by_name() {
    let src = format!(
        "{JSON}
fn Json.alike(a: Json, b: Json) [] -> Bool {{ return true }}
fn Str.alike(a: Str, b: Str) [] -> Bool {{ return true }}
fn alike(a: Json | Str, b: Json | Str) [] -> Bool {{ return false }}
fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool {{ return eq(a, b) }}
fn by_name(a: Json | Str, b: Json | Str) [] -> Bool {{ return same(a, b, eq = alike) }}
fn carved(a: Json | Str, b: Json | Str) [] -> Bool {{ return same(a, b, eq = alike over Json | Str else {{ false }}) }}
"
    );
    let out = salvo_testkit::front::check_main(&src);
    assert!(out.errors().is_empty(), "{:#?}", out.errors());
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let symbols = salvo_core::Symbols::collect(&out.program);
    let dump = salvo_core::round_trip::dump_file(&out.program, &symbols, &out.checked, user, false);
    let carved = &dump[dump.find("fn carved").expect("carved")..];
    assert!(carved.contains("#{over: (main/Json, main/Json) main/Json.alike: Bool, (Str, Str) main/Str.alike: Bool}"), "{carved}");
    assert_eq!(out.checked.over_fn_arity.iter().filter(|(k, _)| k.file() == user).map(|(_, n)| *n).collect::<Vec<_>>(), vec![2]);
}
