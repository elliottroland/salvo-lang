//! Parser integration tests: the standard library and a corpus of docs/language/
//! examples must parse without errors, with AST snapshots for regressions.

mod common;

use std::path::{Path, PathBuf};

/// The module as written [syntax-lowered], which must parse without errors:
/// what the parser's snapshots record. What a construct lowers to is the
/// lowering tests' (`snapshot_iter_fn_expansion`, `common::lowered`).
fn parse_clean(path: &Path) -> salvo_syntax::ast::Module {
    let source = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let (module, diagnostics) = salvo_syntax::parse_module(&source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(
        errors.is_empty(),
        "parse errors in {}:\n{}",
        path.display(),
        errors
            .iter()
            .map(|d| d.render(&path.display().to_string(), &source))
            .collect::<Vec<_>>()
            .join("\n")
    );
    module
}

fn corpus(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/corpus")
        .join(name)
}

fn std_core(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../lib/std/core")
        .join(name)
}

// --- Standard library ---

#[test]
fn std_parses_without_errors() {
    let std_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib");
    let mut count = 0;
    let mut stack = vec![std_dir];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "sv") {
                parse_clean(&path);
                count += 1;
            }
        }
    }
    assert!(count >= 9, "expected at least 9 std files, found {count}");
}

// --- Std snapshots ---

#[test]
fn snapshot_std_basic() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("basic.sv")));
}

#[test]
fn snapshot_std_string() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("string.sv")));
}

/// [type-bytes] The byte buffer's surface: an `intrinsic type` that opts into
/// `Mut`, its two constructors, and the one pass declared over it.
#[test]
fn snapshot_std_bytes() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("bytes.sv")));
}

#[test]
fn snapshot_std_result() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("result.sv")));
}

#[test]
fn snapshot_std_list() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("list.sv")));
}

#[test]
fn snapshot_std_console() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("console.sv")));
}

/// [implicit-group] [iter-protocol] The `fns` group `for` and every
/// combinator read: with `compare.sv` one of the two places std declares
/// groups, and — with `seq.sv` — the two places a fn signature carries
/// `?Group<...>`.
#[test]
fn snapshot_std_iterator() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("iterator.sv")));
}

/// [cmp-groups] The three capability groups and the canonical implementations
/// for the intrinsic types: `fns` declarations beside `intrinsic fn`
/// overloads of one name, which is the shape the whole ordering round is built
/// on.
#[test]
fn snapshot_std_compare() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("compare.sv")));
}

#[test]
fn snapshot_std_seq() {
    insta::assert_debug_snapshot!(parse_clean(&std_core("seq.sv")));
}

// --- docs/language/ example corpus ---

/// Each `tests/corpus/<name>.sv` (examples as `docs/language/` writes them)
/// parses without errors, and its tree is the snapshot
/// `snapshot_corpus_<name>`: among them [type-query] [type-assert]
/// `type?(place)` and `type!(place: T)` (`type_queries.sv`), [proj-query]
/// [proj-assert] `proj?(place)` and `proj!(place: roots)`
/// (`proj_queries.sv`), and
/// [type-union-body] a named union's body (`named_unions.sv`), and [union-struct-arm] an arm that declares
/// its own fields (`struct_arms.sv`).
#[test]
fn every_corpus_file_parses_to_its_snapshot() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".sv").map(str::to_string))
        .collect();
    names.sort();
    assert!(names.len() >= 8, "found only {names:?}");
    for name in names {
        insta::assert_debug_snapshot!(format!("snapshot_corpus_{name}"), parse_clean(&corpus(&format!("{name}.sv"))));
    }
}

// --- Tuple indexing [expr-tuple-index] ---

/// Parses one expression statement out of a function body, as the parser
/// wrote it: before the sugar [syntax-lowered] and `?:` are lowered
/// [when-lowered].
fn parse_expr_stmt(src: &str) -> salvo_syntax::ast::Expr {
    parse_expr_stmt_with(src, salvo_syntax::parse_module)
}

/// [`parse_expr_stmt`], with its sugar lowered [syntax-lowered] (and `?:`).
fn parse_expr_stmt_lowered(src: &str) -> salvo_syntax::ast::Expr {
    parse_expr_stmt_with(src, common::lowered)
}

fn parse_expr_stmt_with(src: &str, parse: fn(&str) -> (salvo_syntax::ast::Module, Vec<salvo_syntax::Diagnostic>)) -> salvo_syntax::ast::Expr {
    let source = format!("fn f() -> None {{\n    let x = {src}\n}}\n");
    let (module, diagnostics) = parse(&source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "parse errors in `{src}`: {errors:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn");
    };
    let Some(salvo_syntax::ast::Stmt::Let { value, .. }) = f.body.as_ref().unwrap().stmts.first()
    else {
        panic!("expected a let");
    };
    value.clone()
}

/// [expr-tuple-index] `t.0` is a tuple-element projection, not a field.
#[test]
fn tuple_index_parses_as_a_projection() {
    let expr = parse_expr_stmt("t.0");
    match expr {
        salvo_syntax::ast::Expr::TupleIndex { base, index, .. } => {
            assert_eq!(index, 0);
            assert!(matches!(*base, salvo_syntax::ast::Expr::Ident(_)));
        }
        other => panic!("expected a tuple index, got {other:?}"),
    }
}

/// [expr-tuple-index] The lexer must not read `0.1` as a fraction here:
/// `t.0.1` is *two* indices. (Numbers own their decimal point everywhere
/// else, so this is the one place the rule is suspended.)
#[test]
fn nested_tuple_index_is_two_projections() {
    let expr = parse_expr_stmt("t.0.1");
    let salvo_syntax::ast::Expr::TupleIndex { base, index, .. } = expr else {
        panic!("expected a tuple index");
    };
    assert_eq!(index, 1, "outermost index");
    match *base {
        salvo_syntax::ast::Expr::TupleIndex { index, .. } => assert_eq!(index, 0),
        other => panic!("expected a nested tuple index, got {other:?}"),
    }
}

/// [expr-tuple-index] Float literals keep their decimal point everywhere a
/// tuple index cannot appear.
#[test]
fn floats_still_lex_as_floats() {
    let expr = parse_expr_stmt("1.5");
    assert!(
        matches!(expr, salvo_syntax::ast::Expr::Float { value, .. } if value == 1.5),
        "expected a float literal, got {expr:?}"
    );
}

/// [expr-tuple-index] A tuple element can be the receiver of a dot-call,
/// so the index must not swallow the following `.name`.
#[test]
fn tuple_index_can_be_a_dot_call_receiver() {
    let expr = parse_expr_stmt("t.1.size()");
    let salvo_syntax::ast::Expr::Call { callee, .. } = expr else {
        panic!("expected a call, got {expr:?}");
    };
    let salvo_syntax::ast::Expr::Field { base, field, .. } = *callee else {
        panic!("expected a field callee");
    };
    assert_eq!(field.name, "size");
    assert!(matches!(
        *base,
        salvo_syntax::ast::Expr::TupleIndex { index: 1, .. }
    ));
}

// --- Parse errors ---
//
// [test-data] What the parser refuses is checker data, one program per
// error: `salvo-core/tests/check/syntax/`. This file keeps the AST the
// parser builds, and what can only be said of it in Rust.

// --- `with`: implicits filled together [implicit-with] ---

/// [implicit-with] `=> eq with hash` on a function and on a `fns` group, and
/// a **chain** (`a with b with c`), which is one entry naming the rest
/// (user decision 2026-09-26).
#[test]
fn with_entries_relate_implicit_parameters() {
    use salvo_syntax::ast::{DeductionKind, DeductionTarget, Item};
    let source = "fns Hashed<T> => eq with hash {\n    \
                  fn hash(value: T) -> Long\n    \
                  fn eq(a: T, b: T) -> Bool\n\
                  }\n\n\
                  fn f<T>(?a: (T) -> Bool, ?b: (T) -> Bool, ?c: (T) -> Bool) -> None \
                  => a with b with c {\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let Item::Fns(group) = &module.items[0] else { panic!("params") };
    assert_eq!(group.deductions.len(), 1, "one entry");
    let DeductionTarget::Param { name, .. } = &group.deductions[0].target else {
        panic!("param target")
    };
    assert_eq!(name.name, "eq");
    let DeductionKind::With { others } = &group.deductions[0].kind else { panic!("with") };
    assert_eq!(others.len(), 1);
    assert_eq!(others[0].name, "hash");

    // A chain is one entry naming every later member.
    let Item::Fn(f) = &module.items[1] else { panic!("fn") };
    let clause = f.deductions.as_ref().expect("clause");
    let chain = clause
        .iter()
        .find_map(|d| match &d.kind {
            DeductionKind::With { others } => Some(others),
            _ => None,
        })
        .expect("a with entry");
    assert_eq!(
        chain.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
        vec!["b", "c"]
    );
}

// --- `canbe` opt-ins [qual-canbe-optin] ---

// [qual-canbe-optin] [struct-mut] [type-canbe-mut] `canbe` opts declarations
// into an auto-qualifier; `with` at those sites is a rename error that
// still parses the declaration.
#[test]
fn canbe_opts_declarations_into_auto_qualifiers() {
    let source = "struct Person canbe Mut {\n    name: Str\n}\n\ntype IntList canbe Mut = List<Int>\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let quals: Vec<&str> = module
        .items
        .iter()
        .flat_map(|item| match item {
            salvo_syntax::ast::Item::Struct(s) => s.auto_qualifiers.as_slice(),
            salvo_syntax::ast::Item::Type(t) => t.auto_qualifiers.as_slice(),
            _ => &[],
        })
        .map(|q| q.name.name.as_str())
        .collect();
    assert_eq!(quals, vec!["Mut", "Mut"]);
}

// [group-obligation] `: Group<Args>` on a struct — obligations before the
// `canbe` clause, comma-separated, with type arguments; `Self` in a `fns`
// group member parses as an ordinary type name [group-self].
#[test]
fn a_struct_declares_obligations_before_canbe() {
    let source = "struct Lines : Linear, Next<Str> canbe Mut {\n    name: Str\n}\n\n\
                  fns Next<It, T> {\n    fn next(it: Mut It) -> T? => it: Mut\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Struct(s) = &module.items[0] else {
        panic!("expected a struct item");
    };
    let names: Vec<&str> = s
        .obligations
        .iter()
        .map(|o| o.group.name.name.as_str())
        .collect();
    assert_eq!(names, vec!["Linear", "Next"]);
    assert!(s.obligations[0].group.args.is_empty());
    assert_eq!(s.obligations[1].group.args.len(), 1);
    // [obligation-by] Neither entry wrote `by`.
    assert!(s.obligations.iter().all(|o| o.by.is_none()));
    let quals: Vec<&str> = s.auto_qualifiers.iter().map(|q| q.name.name.as_str()).collect();
    assert_eq!(quals, vec!["Mut"]);
    // The group member's `Self` is a plain named type to the parser.
    let salvo_syntax::ast::Item::Fns(g) = &module.items[1] else {
        panic!("expected a params item");
    };
    assert_eq!(g.fns.len(), 1);
}

// [group-obligation] The clause is optional in both halves: obligations
// without `canbe`, and neither.
#[test]
fn obligations_parse_without_canbe() {
    let source = "struct Counter : Next<self, Int> {\n    start: Int\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Struct(s) = &module.items[0] else {
        panic!("expected a struct item");
    };
    assert_eq!(s.obligations.len(), 1);
    assert!(s.auto_qualifiers.is_empty());
}

// [qual-canbe-optin] [linear-generics] Per-type-parameter opt-in on fns.
#[test]
fn canbe_opts_a_type_parameter_in() {
    let source = "fn hold<T canbe linear>(value: T) -> T {\n    return value\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    assert_eq!(f.generic_canbe.len(), 1);
    assert_eq!(f.generic_canbe[0].0.name, "T");
    assert_eq!(f.generic_canbe[0].1.name.name, "linear");
}

// [generic-canbe-mut] `T !canbe Mut` is kept apart from the opt-ins, on a
// fn, a struct and a type-named fn alike, and prints back as written.
#[test]
fn not_canbe_mut_parses_on_a_type_parameter() {
    let source = "struct Keys<K !canbe Mut, V canbe linear> {\n    m: Map<K, V>\n}\n\nfn keyed<T !canbe Mut>(xs: List<T>) -> Int => xs {\n    return 0\n}\n\nfn Box<T !canbe Mut>() -> Box<T> {\n    return Box<T> {}\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let salvo_syntax::ast::Item::Struct(s) = &module.items[0] else {
        panic!("expected a struct item");
    };
    assert_eq!(s.generic_not_canbe.len(), 1);
    assert_eq!(s.generic_not_canbe[0].0.name, "K");
    assert_eq!(s.generic_not_canbe[0].1.name.name, "Mut");
    assert_eq!(s.generic_canbe.len(), 1);
    for item in &module.items[1..] {
        let salvo_syntax::ast::Item::Fn(f) = item else {
            panic!("expected a fn item");
        };
        assert_eq!(f.generic_not_canbe.len(), 1, "{}", f.name.name);
        assert!(f.generic_canbe.is_empty());
    }
    let printed = salvo_syntax::fmt::format(source).expect("formats");
    assert!(printed.contains("struct Keys<K !canbe Mut, V canbe linear>"), "{printed}");
    assert!(printed.contains("fn keyed<T !canbe Mut>("), "{printed}");
    assert!(printed.contains("fn Box<T !canbe Mut>("), "{printed}");
}

// [generic-canbe-mut] An effect's and a handler's type parameters take
// `!canbe Mut` (and still no `canbe`), and `salvo fmt` keeps it.
#[test]
fn not_canbe_mut_parses_on_effects_and_handlers() {
    let source = "effect Registry<T !canbe Mut> {\n    fn all() -> Set<T>\n}\n\nhandler Mem<T !canbe Mut>(seed: Set<T>) for Registry<T> {\n    fn all() -> Set<T> {\n        return copy(seed)\n    }\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let salvo_syntax::ast::Item::Effect(e) = &module.items[0] else {
        panic!("expected an effect item");
    };
    assert_eq!(e.generic_not_canbe.len(), 1);
    assert_eq!(e.generic_not_canbe[0].0.name, "T");
    let salvo_syntax::ast::Item::Handler(h) = &module.items[1] else {
        panic!("expected a handler item");
    };
    assert_eq!(h.generic_not_canbe.len(), 1);
    let printed = salvo_syntax::fmt::format(source).expect("formats");
    assert!(printed.contains("effect Registry<T !canbe Mut> {"), "{printed}");
    assert!(printed.contains("handler Mem<T !canbe Mut>(seed: Set<T>) for Registry<T> {"), "{printed}");
    for refused in ["effect E<T canbe linear> {\n}\n", "handler H<T canbe linear> for E<T> {\n}\n"] {
        let (_, diagnostics) = salvo_syntax::parse_module(refused);
        assert!(diagnostics.iter().any(|d| d.id == Some("linear-generics:canbe-type-param-unsupported")), "{refused}: {diagnostics:?}");
    }
    let (_, diagnostics) = salvo_syntax::parse_module("effect E<T !canbe linear> {\n}\n");
    assert!(diagnostics.iter().any(|d| d.id == Some("generic-canbe-mut:not-mut")), "{diagnostics:?}");
}

// [generic-canbe-mut] Only `Mut` follows `!canbe`.
#[test]
fn not_canbe_takes_only_mut() {
    let (_, diagnostics) = salvo_syntax::parse_module("fn f<T !canbe linear>(x: T) -> None => x {}\n");
    assert!(diagnostics.iter().any(|d| d.id == Some("generic-canbe-mut:not-mut")), "{diagnostics:?}");
}

// [qual-canbe-optin] [linear-generics] The clause is fn-only for now.
#[test]
fn canbe_linear_parses_on_a_struct_type_parameter() {
    // [linear-generics] The conditional-container declaration (user
    // decision 2026-09-12) — until then the clause was fn-only.
    let source = "struct Box<T canbe linear> {\n    item: T\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let salvo_syntax::ast::Item::Struct(s) = &module.items[0] else {
        panic!("expected a struct item");
    };
    assert_eq!(s.generic_canbe.len(), 1);
    assert_eq!(s.generic_canbe[0].0.name, "T");
    assert_eq!(s.generic_canbe[0].1.name.name, "linear");
}

// [stmt-line] Each slip is one error at the second statement's (or
// declaration's, or a terminal `...` body's) first token: the column, which
// the check data's line annotations do not say. What is refused, and that
// every statement is kept, is `salvo-core/tests/check/syntax/statement_lines.sv`.
// A slip after a terminal `...` head names the braces form that keeps the
// body on the line, which no annotation says either: the statement's own
// text where its body is that one statement on the head's line, else the
// generic form (a body going on below, two statements on the line, a body
// or a head over lines, a form past the width).
#[test]
fn a_line_slip_is_reported_at_the_second_statements_first_token() {
    let source = "\
struct A { x: Int } struct B { y: Int }

fn f(c: Bool, v: Int | Str) -> Int {
    let a = 1 let b = 2
    print(a) print(b) print(a)
    if c { return 1 } else { return 2 } a = 3
    if c { return 1 } elif !c { return 2 }
    when v { is Int { return 1 } is Str { return 0 } }
    let g = (x: Int) -> Int { print(x) return x }
    let d = 1; let e = 2
    for x in v ... print(x)
    return a
}

fn h(xs: List<Int>, o: Int?) {
    if o is None ... else { return } print(o)
}

fn i(xs: List<Int>) -> List<Int> {
    return map(xs, (e) -> ...) return e * 2
}

comptime fn j(u: U) [] -> Int => u {
    [if true] ... return 1
}

fn k(xs: List<Int>) {
    for x in xs ... print(x) print(x)
}

fn l(xs: List<Int>) {
    for x in xs ... when x {
        is Int { print(x) }
    }
}

fn m(xs: List<Int>) {
    for x in f(xs,
        xs) ... print(x)
}

fn n(xs: List<Int>) {
    for x in a_function_with_a_long_name_that_goes_on_and_on(xs, xs, xs, xs, xs, xs, xs, xs, xs) ... print(x)
}
";
    let (_module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<String> = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| {
            let (line, col) = salvo_syntax::span::line_col(source, d.span.start);
            format!("{line}:{col} {}", d.id.unwrap_or("?"))
        })
        .collect();
    assert_eq!(
        errors,
        [
            "10:14 stmt-line:semicolon",
            "1:21 stmt-line:same-line",
            "4:15 stmt-line:same-line",
            "5:14 stmt-line:same-line",
            "5:23 stmt-line:same-line",
            "6:41 stmt-line:same-line",
            "9:40 stmt-line:same-line",
            "11:20 stmt-line:after-terminal",
            "16:38 stmt-line:after-terminal",
            "20:32 stmt-line:after-terminal",
            "24:19 stmt-line:after-terminal",
            "28:21 stmt-line:after-terminal",
            "28:30 stmt-line:same-line",
            "32:21 stmt-line:after-terminal",
            "39:17 stmt-line:after-terminal",
            "43:102 stmt-line:after-terminal",
        ]
    );
    let fixes: Vec<&str> = diagnostics
        .iter()
        .filter(|d| d.id == Some("stmt-line:after-terminal"))
        .map(|d| d.message.split_once("write ").map_or("", |(_, fix)| fix))
        .collect();
    let generic = "it in braces, `{ … }`, in place of the `...`";
    assert_eq!(
        fixes,
        [
            generic,
            "`if o is None { print(o) } else { return }`",
            "`return map(xs, (e) -> { return e * 2 })`",
            "`[if true] { return 1 }`",
            generic,
            generic,
            generic,
            generic,
        ]
    );
}

// --- Names: casing and dot-names [name-casing] [name-dot] ---

fn errors_of(source: &str) -> Vec<String> {
    let (_module, diagnostics) = salvo_syntax::parse_module(source);
    diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.message.clone())
        .collect()
}

/// [diag-id] The ids of the errors `source` parses with, in order.
fn ids_of(source: &str) -> Vec<&'static str> {
    let (_module, diagnostics) = salvo_syntax::parse_module(source);
    diagnostics
        .iter()
        .filter(|d| d.is_error())
        .filter_map(|d| d.id)
        .collect()
}

// [name-dot] [mod-namespace] A namespace's members are declared by their own
// name and kept as one dotted name; a declaration's name takes no dot.
#[test]
fn namespaced_names_parse_in_declarations_and_types() {
    let source = "struct Environment {\n    id: Environment.Id\n}\n\n\
                  namespace Environment {\n    struct Id {\n        value: Str\n    }\n\n    \
                  qualifier Tag for Str\n}\n\n\
                  fn tag(v: Str) -> +Environment.Tag Str {\n    return v\n}\n";
    let (module, diagnostics) = common::lowered(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let names: Vec<&str> = module
        .items
        .iter()
        .filter_map(|item| match item {
            salvo_syntax::ast::Item::Struct(s) => Some(s.name.name.as_str()),
            salvo_syntax::ast::Item::Qualifier(q) => Some(q.name.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        vec!["Environment", "Environment.Id", "Environment.Tag"]
    );
    let (_, diagnostics) = salvo_syntax::parse_module("struct Environment.Id {\n    value: Str\n}\n");
    assert!(diagnostics.iter().any(|d| d.is_error()), "a dotted declaration name is refused");
}

// [name-dot] A dot-name in expression position is a struct literal, while
// a lowercase head stays a field read or dot-call — that is what the
// casing rule buys.
#[test]
fn dot_name_struct_literal_is_not_a_field_read() {
    let source = "fn f() -> None {\n    let a = Environment.Id {value: \"x\"}\n    \
                  let b = a.value\n    let c = a.value.size()\n}\n";
    let (_module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}

// [fn-type-named] A capitalized `fn` name is a type: the fn is named after
// the type it constructs. The canonical key joins qualifiers and base with
// `_`; the type's generics become the fn's.
#[test]
fn type_named_fn_parses() {
    let (module, diagnostics) = salvo_syntax::parse_module(
        "fn Mut List<T>(first: T) -> Mut List<T> => !first {\n    return Mut List(first)\n}\n",
    );
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else { panic!() };
    assert_eq!(f.name.name, "Mut_List", "the head registers under its derived flat key");
    let head = salvo_syntax::ast::TypeCallee::of_type(f.type_name.as_ref().expect("type_name recorded")).unwrap();
    assert_eq!(shape(&head), (vec!["Mut".to_string()], vec!["List".to_string()]));
    assert_eq!(f.generics.len(), 1, "the type's `<T>` is the fn's generic");
    // A call `Mut List(x)` resolves to the same canonical key.
    let (m2, d2) = salvo_syntax::parse_module(
        "fn g() -> None {\n    let x = Mut List(1, 2, 3)\n}\n",
    );
    assert!(!d2.iter().any(|d| d.is_error()), "{d2:?}");
    let salvo_syntax::ast::Item::Fn(g) = &m2.items[0] else { panic!() };
    let Some(salvo_syntax::ast::Stmt::Let { value, .. }) = g.body.as_ref().unwrap().stmts.first() else { panic!() };
    match value {
        salvo_syntax::ast::Expr::Call { callee, type_callee, args, .. } => {
            assert!(matches!(&**callee, salvo_syntax::ast::Expr::Ident(id) if id.name == "Mut_List"), "the callee identifier holds the derived flat key, got {callee:?}");
            assert_eq!(shape(type_callee.as_ref().unwrap()), (vec!["Mut".to_string()], vec!["List".to_string()]));
            assert_eq!(args.len(), 3);
        }
        other => panic!("expected a type-fn call, got {other:?}"),
    }
    // [fn-type-named] A `canbe` opt-in on the type's generics is parsed and
    // becomes the fn's `generic_canbe` (needed for provenance fns like
    // `fn Ok<T canbe linear>`).
    let (m3, d3) = salvo_syntax::parse_module(
        "fn Mut List<T canbe linear>(first: T) -> Mut List<T> => !first {\n    return Mut List(first)\n}\n",
    );
    assert!(!d3.iter().any(|d| d.is_error()), "{d3:?}");
    let salvo_syntax::ast::Item::Fn(f3) = &m3.items[0] else { panic!() };
    assert_eq!(f3.generic_canbe.len(), 1, "the `<T canbe linear>` opt-in is recorded");
}

// [ctor-fn] `constructor fn` is a contextual modifier before `fn`, after
// `export`, `platform` and `intrinsic`; the head is a dotted head, and a word
// `constructor` anywhere else stays an identifier.
#[test]
fn constructor_fn_parses() {
    let source = "export constructor fn List.new<T>(first: T) [] -> List<T> => !first {\n    return List(first)\n}\n\
                  export platform constructor fn List.Mut.new_empty<T>() [] -> Mut List<T>\n\
                  intrinsic constructor fn Set.new<T>() [] -> Set<T>\n\
                  namespace Pool {\n    constructor fn new() [] -> Int {\n        return 1\n    }\n}\n\
                  fn plain() [] -> Int {\n    let constructor = 1\n    return constructor\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let fns: Vec<&salvo_syntax::ast::FnDecl> = module.items.iter().filter_map(|i| match i { salvo_syntax::ast::Item::Fn(f) => Some(f), _ => None }).collect();
    let flags: Vec<(&str, bool, bool, bool, bool)> = fns.iter().map(|f| (f.name.name.as_str(), f.is_constructor, f.exported, f.platform, f.intrinsic)).collect();
    assert_eq!(
        flags,
        vec![
            ("List.new", true, true, false, false),
            ("List.Mut.new_empty", true, true, true, false),
            ("Set.new", true, false, false, true),
            ("plain", false, false, false, false),
        ]
    );
}

// [ctor-fn] A constructor is no comptime fn and lives in no body.
#[test]
fn constructor_fn_refusals() {
    let ids = |source: &str| -> Vec<Option<&'static str>> {
        let (_, diagnostics) = salvo_syntax::parse_module(source);
        diagnostics.iter().filter(|d| d.is_error()).map(|d| d.id).collect()
    };
    assert_eq!(ids("constructor comptime fn Pt.make<T is Struct>(v: T) [] -> Int => v {\n    return 0\n}\n"), vec![Some("ctor-fn:comptime")]);
    assert_eq!(ids("struct Pt {\n    n: Int\n    constructor fn make() [] -> Pt {\n        return Pt { n: 1 }\n    }\n}\n"), vec![Some("ctor-fn:in-body")]);
    assert_eq!(ids("qualifier Q for Int {\n    constructor fn make() [] -> Int {\n        return 1\n    }\n}\n"), vec![Some("ctor-fn:in-body")]);
}

// [ctor-sugar] `Heap<Person>(Person.cmp)` in a type position names a type with
// its slot filled; in an expression position it is the type-call. The two are
// different nodes, as are `Mut List<Int>()` as a call and `Mut List<Int>` as a
// type.
#[test]
fn type_position_and_type_call_stay_apart() {
    use salvo_syntax::ast::{Expr, Stmt, Type};
    let source = "fn f(h: Heap<Person>(Person.cmp) Mut List<Person>) [] -> None {\n    let g = Heap<Person>(Person.cmp)\n    let k = Mut List<Int>()\n    let m: Mut List<Int> = k\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else { panic!() };
    // The parameter: a type, its base `List<Person>` carrying `Heap<Person>(Person.cmp)` as a qualifier.
    let Type::Named { qualifiers, base } = &f.params[0].ty else { panic!("a named type, got {:?}", f.params[0].ty) };
    assert_eq!(base.name.name, "List");
    assert_eq!(qualifiers.iter().map(|q| q.name.name.as_str()).collect::<Vec<_>>(), vec!["Heap", "Mut"]);
    assert!(!qualifiers[0].value_args.is_empty(), "the slot is the qualifier's value argument");
    let stmts = &f.body.as_ref().unwrap().stmts;
    let Stmt::Let { value, .. } = &stmts[0] else { panic!() };
    match value {
        Expr::Call { callee, type_args, args, .. } => {
            assert!(matches!(&**callee, Expr::Ident(id) if id.name == "Heap"));
            assert_eq!((type_args.len(), args.len()), (1, 1));
        }
        other => panic!("an expression `Heap<Person>(Person.cmp)` is a type-call, got {other:?}"),
    }
    let Stmt::Let { value, .. } = &stmts[1] else { panic!() };
    match value {
        Expr::Call { type_callee, type_args, args, .. } => {
            assert_eq!(shape(type_callee.as_ref().unwrap()), (vec!["Mut".to_string()], vec!["List".to_string()]));
            assert_eq!((type_args.len(), args.len()), (1, 0));
        }
        other => panic!("expected a type-call, got {other:?}"),
    }
    let Stmt::Let { ty: Some(Type::Named { base, qualifiers }), .. } = &stmts[2] else { panic!("a typed let") };
    assert_eq!((base.name.name.as_str(), qualifiers.len(), base.args.len()), ("List", 1, 1));
}

// [qual-subject] `provenance qualifier Q for T` parses with the provenance
// subject; a plain declaration defaults to state.
#[test]
fn provenance_qualifiers_parse() {
    let source = "qualifier Validated for Request\n\
                  provenance qualifier Authenticated for Request\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let subjects: Vec<salvo_syntax::ast::QualSubject> = module
        .items
        .iter()
        .filter_map(|item| match item {
            salvo_syntax::ast::Item::Qualifier(q) => Some(q.subject),
            _ => None,
        })
        .collect();
    assert_eq!(
        subjects,
        vec![
            salvo_syntax::ast::QualSubject::State,
            salvo_syntax::ast::QualSubject::Provenance
        ]
    );
}

// ===== Doc comments [doc-comment] =====

/// The docs of every top-level fn and struct (with its fields) in `src`.
fn docs_of(src: &str) -> Vec<(String, Vec<String>)> {
    use salvo_syntax::ast::Item;
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "parse errors: {errors:?}");
    let mut out = Vec::new();
    for item in &module.items {
        match item {
            Item::Fn(f) => out.push((f.name.name.clone(), f.docs.clone())),
            Item::Struct(s) => {
                out.push((s.name.name.clone(), s.docs.clone()));
                for field in &s.fields {
                    out.push((
                        format!("{}.{}", s.name.name, field.name.name),
                        field.docs.clone(),
                    ));
                }
            }
            Item::Qualifier(q) => out.push((q.name.name.clone(), q.docs.clone())),
            Item::Effect(e) => out.push((e.name.name.clone(), e.docs.clone())),
            Item::Handler(h) => out.push((h.name.name.clone(), h.docs.clone())),
            Item::Type(t) => out.push((t.name.name.clone(), t.docs.clone())),
            _ => {}
        }
    }
    out
}

// [doc-comment] A declaration's docs are the run of own-line `//` comments
// directly above it: one blank line ends the run, so an unrelated comment
// earlier in the file stays unrelated. A `//` line inside the run is kept
// (it is a markdown paragraph break, not a separator).
#[test]
fn docs_are_the_comment_block_directly_above() {
    let docs = docs_of(
        "// Unrelated.\n\
         \n\
         // First line.\n\
         //\n\
         // Third line.\n\
         fn documented() -> Int {\n    return 1\n}\n\
         \n\
         // Detached by a blank line.\n\
         \n\
         fn undocumented() -> Int {\n    return 1\n}\n",
    );
    assert_eq!(
        docs,
        vec![
            (
                "documented".to_string(),
                vec![
                    "First line.".to_string(),
                    String::new(),
                    "Third line.".to_string()
                ]
            ),
            ("undocumented".to_string(), Vec::new()),
        ]
    );
}

// [doc-comment] A field that does not open its line has no docs: the run
// above the line documents the struct, not a field written beside it.
#[test]
fn a_field_on_its_structs_line_has_no_docs_of_its_own() {
    let docs = docs_of("// A failed send.\nexport struct Unreachable { to: Int }\n");
    assert_eq!(
        docs,
        vec![
            ("Unreachable".to_string(), vec!["A failed send.".to_string()]),
            ("Unreachable.to".to_string(), Vec::new()),
        ]
    );
}

// [doc-comment] A trailing comment documents nothing: it shares its line
// with code, so it is neither the previous declaration's docs nor the next
// one's.
#[test]
fn trailing_comments_are_not_docs() {
    let docs = docs_of(
        "struct S {\n    \
             a: Int, // the first\n    \
             b: Int\n\
         } // not docs either\n\
         fn f() -> Int {\n    return 1\n}\n",
    );
    assert_eq!(
        docs,
        vec![
            ("S".to_string(), Vec::new()),
            ("S.a".to_string(), Vec::new()),
            ("S.b".to_string(), Vec::new()),
            ("f".to_string(), Vec::new()),
        ]
    );
}

// [doc-struct-fields] Struct docs and field docs are captured separately,
// each from the block above its own declaration.
#[test]
fn struct_and_field_docs_are_separate() {
    let docs = docs_of(
        "// The struct.\n\
         struct S {\n    \
             // The field.\n    \
             a: Int,\n    \
             b: Int\n\
         }\n",
    );
    assert_eq!(
        docs,
        vec![
            ("S".to_string(), vec!["The struct.".to_string()]),
            ("S.a".to_string(), vec!["The field.".to_string()]),
            ("S.b".to_string(), Vec::new()),
        ]
    );
}

// [doc-comment] A backing modifier (`intrinsic`, `provenance`) sits on the
// declaration's own line, so the block above it still counts.
#[test]
fn docs_survive_declaration_modifiers() {
    let docs = docs_of(
        "// An intrinsic fn.\n\
         intrinsic fn e(x: Int) [] -> Int\n\
         \n\
         // A provenance qualifier.\n\
         provenance qualifier P for Int\n\
         \n\
         // An intrinsic type.\n\
         intrinsic type T\n",
    );
    assert_eq!(
        docs,
        vec![
            ("e".to_string(), vec!["An intrinsic fn.".to_string()]),
            ("P".to_string(), vec!["A provenance qualifier.".to_string()]),
            ("T".to_string(), vec!["An intrinsic type.".to_string()]),
        ]
    );
}

// [doc-comment] Indentation inside a comment is kept (markdown nesting
// needs it) but the `//` and one following space are not.
#[test]
fn docs_keep_indentation_after_the_marker() {
    let docs = docs_of(
        "// - one\n\
         //   - nested\n\
         //no space\n\
         fn f() -> Int {\n    return 1\n}\n",
    );
    assert_eq!(
        docs[0].1,
        vec![
            "- one".to_string(),
            "  - nested".to_string(),
            "no space".to_string()
        ]
    );
}

// [elvis-wrap] [elvis-assoc] The forward elvis `?:` may start on a continuation
// line, and is left-associative: a wrapped chain brackets everything before the
// newline on the left, so a `return` right side does not swallow the next `?:`
// (user decision 2026-10-12).
#[test]
fn a_forward_elvis_may_wrap_to_the_next_line() {
    use salvo_syntax::ast::{Expr, Stmt};
    let (module, diagnostics) = salvo_syntax::parse_module(
        "fn f(x: Int?) -> Int {\n    return x\n        ?: 0\n}\n",
    );
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else { panic!() };
    let ret_val = |f: &salvo_syntax::ast::FnDecl| -> Option<Expr> {
        f.body.as_ref().and_then(|b| b.stmts.iter().find_map(|s| match s {
            Stmt::Expr(Expr::Return { value: Some(v), .. }) => Some((**v).clone()),
            _ => None,
        }))
    };
    assert!(matches!(ret_val(f), Some(Expr::Elvis { .. })), "a wrapped `?:` should parse as an Elvis");

    // Left-associative, with a `return` right side bracketed by the newline:
    // `x ?: return 1\n    ?: 2` is `(x ?: return 1) ?: 2` — the outer node is
    // the second `?:`, whose subject is the first elvis.
    let (module2, d2) = salvo_syntax::parse_module(
        "fn g(x: Int | Str | None) -> Int {\n    return x ?: return 1\n        ?: 2\n}\n",
    );
    assert!(!d2.iter().any(|d| d.is_error()), "{d2:?}");
    let salvo_syntax::ast::Item::Fn(g) = &module2.items[0] else { panic!() };
    match ret_val(g) {
        Some(Expr::Elvis { subject, .. }) => {
            assert!(matches!(&*subject, Expr::Elvis { .. }), "subject should be the inner `?:`");
        }
        other => panic!("expected a left-associated elvis chain, got {other:?}"),
    }

    // [elvis-assoc] The chain is left-associative on a *single line* too, and
    // an escape right side does not swallow the next operator:
    // `x ?: return 1 ?: return 2` is `(x ?: return 1) ?: return 2`, not
    // `x ?: (return 1 ?: return 2)`. The outer node is the second `?:`, its
    // subject the first.
    let (module_sl, dsl) = salvo_syntax::parse_module(
        "fn s(x: Int | Str | None) -> Int {\n    return x ?: return 1 ?: return 2\n}\n",
    );
    assert!(!dsl.iter().any(|d| d.is_error()), "{dsl:?}");
    let salvo_syntax::ast::Item::Fn(s) = &module_sl.items[0] else { panic!() };
    match ret_val(s) {
        Some(Expr::Elvis { subject, .. }) => {
            assert!(matches!(&*subject, Expr::Elvis { .. }), "subject should be the first same-line `?:`");
        }
        other => panic!("expected a same-line left-associated chain, got {other:?}"),
    }

    // [expr-wrap] A `.method()` on a continuation line brackets the whole
    // expression so far on its left — the elvis, not the escape right side:
    // `read()\n    ?: return done()\n    .emit()` is
    // `(read() ?: return done()).emit()`. So the return value is a Call whose
    // callee is a Field whose base is the Elvis (not `done().emit()`).
    let (module3, d3) = salvo_syntax::parse_module(
        "fn h(x: Int?) -> Int {\n    return x\n        ?: return 0\n        .plus_one()\n}\n",
    );
    assert!(!d3.iter().any(|d| d.is_error()), "{d3:?}");
    let salvo_syntax::ast::Item::Fn(h) = &module3.items[0] else { panic!() };
    match ret_val(h) {
        Some(Expr::Call { callee, .. }) => match &*callee {
            Expr::Field { base, field, .. } => {
                assert_eq!(field.name, "plus_one");
                assert!(matches!(&**base, Expr::Elvis { .. }), "`.plus_one()` should bracket the elvis, got {base:?}");
            }
            other => panic!("callee should be a field of the elvis, got {other:?}"),
        },
        other => panic!("expected `(elvis).plus_one()`, got {other:?}"),
    }
}

// [effect-prereq] `effect Fs [Streams] { … }`: the prerequisite list is a
// handler-style effect list between the generics and the body.
#[test]
fn an_effect_parses_its_prerequisites() {
    let (module, diagnostics) = salvo_syntax::parse_module(
        "export effect Fs<T> [Streams, Log<T>] {\n    fn open(p: Str) -> Str => p\n}\neffect Bare {\n    fn b() -> Int\n}\n",
    );
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let names = |i: usize| -> Vec<String> {
        let salvo_syntax::ast::Item::Effect(e) = &module.items[i] else { panic!() };
        e.prereqs
            .iter()
            .map(|p| match p {
                salvo_syntax::ast::EffectRef::Effect(r) => r.name.name.clone(),
                other => panic!("{other:?}"),
            })
            .collect()
    };
    assert_eq!(names(0), ["Streams", "Log"]);
    assert!(names(1).is_empty());
}

// ===== Module docs [doc-module] =====

/// The module docs of `src`, and the docs of its first fn (if any).
fn module_docs_of(src: &str) -> (Vec<String>, Vec<String>) {
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "parse errors: {errors:?}");
    let first_fn = module
        .items
        .iter()
        .find_map(|item| match item {
            salvo_syntax::ast::Item::Fn(f) => Some(f.docs.clone()),
            _ => None,
        })
        .unwrap_or_default();
    (module.docs, first_fn)
}

// [doc-module] The first comment run is the module's when a blank line
// follows it — it then documents no declaration. Leading blank lines do not
// matter, and the run keeps its paragraph breaks like any doc block.
#[test]
fn a_leading_comment_followed_by_a_blank_line_documents_the_module() {
    let (module, first_fn) = module_docs_of(
        "\n\
         // The geometry module.\n\
         //\n\
         // Shapes and their areas.\n\
         \n\
         // Doubles [n].\n\
         fn double(n: Int) -> Int {\n    return n * 2\n}\n",
    );
    assert_eq!(
        module,
        vec![
            "The geometry module.".to_string(),
            String::new(),
            "Shapes and their areas.".to_string()
        ]
    );
    assert_eq!(first_fn, vec!["Doubles [n].".to_string()]);
}

// [doc-module] A run sitting directly above the first declaration is that
// declaration's docs [doc-comment], and the module has none — the two are
// never the same block.
#[test]
fn a_leading_comment_directly_above_a_declaration_is_its_docs() {
    let (module, first_fn) = module_docs_of(
        "// Doubles [n].\n\
         fn double(n: Int) -> Int {\n    return n * 2\n}\n",
    );
    assert!(module.is_empty(), "{module:?}");
    assert_eq!(first_fn, vec!["Doubles [n].".to_string()]);
}

// [doc-module] An `import` carries no docs, so a run directly above the
// file's first import is the module's: the header-then-imports layout needs
// no blank line (user decision 2026-09-29, option (b)).
#[test]
fn a_leading_comment_directly_above_the_first_import_documents_the_module() {
    let (module, first_fn) = module_docs_of(
        "// Talks to the clock.\n\
         import std/time/Duration\n\
         import std/time/Instant\n\
         \n\
         fn f(d: Duration) -> Duration {\n    return d\n}\n",
    );
    assert_eq!(module, vec!["Talks to the clock.".to_string()]);
    assert!(first_fn.is_empty(), "{first_fn:?}");
}

// [doc-module] Only the *first* run counts, and a file that opens with code
// has no module docs however many comments follow.
#[test]
fn only_the_first_comment_run_can_document_the_module() {
    let (module, _) = module_docs_of(
        "import std/time/Duration\n\
         \n\
         // Not the module's: code came first.\n\
         \n\
         fn f(d: Duration) -> Duration {\n    return d\n}\n",
    );
    assert!(module.is_empty(), "{module:?}");
    // A file of nothing but a comment documents itself.
    let (module, _) = module_docs_of("// An empty module, for now.\n");
    assert_eq!(module, vec!["An empty module, for now.".to_string()]);
}


// [throw-try] `try` takes a block and is an *expression* — the throw delimiter.
#[test]
fn try_parses_as_a_block_expression() {
    let source = "fn f() {\n    let outcome = try {\n        parse(line)\n    }\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    let body = f.body.as_ref().expect("fn has a body");
    let salvo_syntax::ast::Stmt::Let { value, .. } = &body.stmts[0] else {
        panic!("expected a let statement, got {:?}", body.stmts[0]);
    };
    let salvo_syntax::ast::Expr::Try { body: inner, .. } = value else {
        panic!("expected a try expression, got {value:?}");
    };
    assert_eq!(inner.stmts.len(), 1);
}

// ===== The subject-less `when` [when-condition] =====

// [when-condition] `when {` is the subject-less form — a subject is always
// a plain variable, so the brace decides which grammar applies. Branch
// heads are bare boolean expressions; the `else` closes the chain.
#[test]
fn subjectless_when_parses_a_condition_chain() {
    let expr = parse_expr_stmt("when {\n        n < 0 { \"negative\" }\n        n == 0 { \"zero\" }\n        else { \"positive\" }\n    }");
    let salvo_syntax::ast::Expr::WhenCond {
        branches,
        else_block,
        ..
    } = expr
    else {
        panic!("expected a subject-less when, got {expr:?}");
    };
    assert_eq!(branches.len(), 2);
    assert!(matches!(
        branches[0].0,
        salvo_syntax::ast::Expr::Binary { .. }
    ));
    assert_eq!(else_block.stmts.len(), 1);
}

// [when-condition] A subject still parses as the arm-matching form, so the
// two grammars stay separate.
#[test]
fn a_when_with_a_subject_is_still_the_arm_form() {
    let expr = parse_expr_stmt("when result {\n        is Ok { 1 }\n        is Err { 2 }\n    }");
    assert!(
        matches!(expr, salvo_syntax::ast::Expr::When { .. }),
        "expected the subject form, got {expr:?}"
    );
}

// --- platform handlers [platform-handler] ---

/// [platform-handler] `platform handler HostRawFs for RawFs` parses as a
/// handler carrying the flag: bodyless, and otherwise the same grammar as
/// any handler — the modifier says only who supplies the members.
#[test]
fn platform_handler_parses_with_the_flag() {
    let source = "platform handler HostRawFs for RawFs\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Handler(h) = &module.items[0] else {
        panic!("expected a handler item");
    };
    assert!(h.platform, "expected the platform flag to be set");
    assert!(!h.intrinsic, "`platform` is not `intrinsic`");
    assert_eq!(h.name.name, "HostRawFs");
    assert!(h.fns.is_empty() && h.state.is_empty());
}

/// [platform-handler] Constructor parameters are the host class's, so the
/// grammar keeps them: `use HostS3("bucket")` passes them through.
#[test]
fn platform_handler_takes_constructor_parameters() {
    let source = "platform handler HostS3(bucket: Str) for Fs\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Handler(h) = &module.items[0] else {
        panic!("expected a handler item");
    };
    assert!(h.platform);
    assert_eq!(h.params.len(), 1);
    assert_eq!(h.params[0].name.name, "bucket");
}

// --- the thread-safety contract [platform-threadsafe] ---

/// [platform-threadsafe] `threadsafe platform handler H for E` parses as a
/// platform handler carrying the contract flag; without the word the flag is
/// off. `export` precedes it as it precedes every modifier.
#[test]
fn threadsafe_platform_handler_parses_with_the_flag() {
    let source = "threadsafe platform handler HostTcp(port: Int) for Transport\n\
                  export threadsafe platform handler HostUdp for Transport\n\
                  platform handler HostRawFs for RawFs\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let flags: Vec<(bool, bool, bool)> = module
        .items
        .iter()
        .map(|item| match item {
            salvo_syntax::ast::Item::Handler(h) => (h.platform, h.threadsafe, h.exported),
            _ => panic!("expected a handler item"),
        })
        .collect();
    assert_eq!(flags, vec![(true, true, false), (true, true, true), (true, false, false)]);
}

/// [platform-iterable] `iterable` is a claim about a host type, so only
/// `platform type` may follow `iterable platform` (the refusal is checker
/// data, `salvo-core/tests/check/syntax/`); on one it sets the flag, and
/// elsewhere `iterable` is an ordinary name.
#[test]
fn iterable_belongs_on_a_platform_type() {
    let (module, diagnostics) =
        salvo_syntax::parse_module("export iterable platform type Bag canbe Mut : Iter<self, Int>\nfn iterable() -> Int {\n    return 1\n}\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    assert!(module.items.iter().any(|i| matches!(i, salvo_syntax::ast::Item::Type(t) if t.iterable && t.platform && t.exported)));
}

/// [platform-threadsafe] Contextual, like `actor` and `send`: `threadsafe`
/// stays an ordinary identifier everywhere but directly before `platform`.
#[test]
fn threadsafe_is_an_ordinary_identifier_elsewhere() {
    let source = "fn main() -> None {\n    let threadsafe = 1\n    threadsafe(threadsafe)\n}\n\
                  fn threadsafe(n: Int) -> None => n {\n}\n";
    let (_, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}

/// [platform-handler] A plain or `intrinsic` handler is not a platform
/// handler — the flag defaults off, so nothing existing changes meaning.
#[test]
fn a_plain_handler_is_not_a_platform_handler() {
    let source = "handler Loud for Console {\n    \
                  fn print(message: Str) -> None => message {\n    }\n}\n\
                  intrinsic handler StdConsole for Console\n";
    let (module, _diagnostics) = salvo_syntax::parse_module(source);
    for item in &module.items {
        let salvo_syntax::ast::Item::Handler(h) = item else {
            panic!("expected handler items");
        };
        assert!(!h.platform, "`{}` should not be platform", h.name.name);
    }
}

// --- Bodiless declarations are gone [decl-body] ---

/// [platform-fn] [decl-body] A bodiless top-level fn is a `platform fn`: the
/// modifier parses and sets the flag. Without it the missing body is an
/// error naming the modifier, and with it a body is an error (user decision
/// 2026-10-01, ABI D1): checker data, `salvo-core/tests/check/syntax/`.
#[test]
fn platform_fn_parses_with_the_flag() {
    let (module, diagnostics) = salvo_syntax::parse_module("export platform fn chars(s: Str) [] -> Array<Char> => s\n");
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else { panic!("expected a fn") };
    assert!(f.platform && f.exported && f.body.is_none(), "{f:?}");
}

/// [decl-body] An alias `type` and an `intrinsic type` are the two forms
/// that do define something, so neither is a decl-body error.
#[test]
fn alias_and_intrinsic_types_are_not_bodiless_errors() {
    for source in ["type Name = Str\n", "intrinsic type Int\n"] {
        let errors = errors_of(source);
        assert!(errors.is_empty(), "unexpected errors for {source:?}: {errors:?}");
    }
}

// ===== [implicit-param] [implicit-group] [implicit-override] =====

/// `?cmp: (T, T) -> Int` is one implicit parameter; `?Field<T>` spreads a
/// group. [name-casing] decides which from the first token after `?`, so the
/// grammar needs no lookahead: values are lowercase, types uppercase.
#[test]
fn implicit_parameters_and_group_spreads_parse() {
    let source = "fn sort<T>(list: List<T>, ?cmp: (T, T) -> Int, ?Field<T>) -> List<T> {\n\
                      return list\n\
                  }\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    assert_eq!(f.params.len(), 2, "the group spread is not a parameter");
    assert!(!f.params[0].implicit, "`list` is an ordinary parameter");
    assert!(f.params[1].implicit, "`cmp` is implicit");
    assert_eq!(f.implicit_groups.len(), 1);
    assert_eq!(f.implicit_groups[0].name.name, "Field");
}

/// A `fns` group is a named bundle of member signatures, shaped like an
/// effect declaration because it is the same thing.
#[test]
fn a_fns_group_parses() {
    let source = "fns Field<T> {\n    fn add(a: T, b: T) -> T\n    fn zero() -> T\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fns(g) = &module.items[0] else {
        panic!("expected a params item");
    };
    assert_eq!(g.name.name, "Field");
    assert_eq!(g.generics.len(), 1);
    assert_eq!(g.fns.len(), 2);
    assert!(g.fns.iter().all(|f| f.body.is_none()), "members are signatures");
}

/// `name = value` at a call site supplies one implicit parameter. It is
/// recognised by the `=` after an identifier — unambiguous because
/// assignment is a statement in Salvo, never an expression.
#[test]
fn a_named_argument_parses() {
    let source = "fn f() {\n    let x = total(xs, add = times)\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    let salvo_syntax::ast::Stmt::Let { value, .. } = &f.body.as_ref().unwrap().stmts[0] else {
        panic!("expected a let");
    };
    let salvo_syntax::ast::Expr::Call { args, named, .. } = value else {
        panic!("expected a call");
    };
    assert_eq!(args.len(), 1, "`xs` is the only positional argument");
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].name.name, "add");
}

/// [col-pairs] `k: v` arguments at a call site each become a 2-tuple `(k,
/// v)`, filling a `...pairs: Array<(K, V)>` variadic — the sugar behind `Map("a":
/// 1)`. Kept as written by the parser [syntax-lowered].
#[test]
fn key_value_pair_arguments_parse_as_tuples() {
    let source = "fn f() {\n    let m = Mut Map(\"a\": 1, \"b\": 2)\n}\n";
    let (written, _) = salvo_syntax::parse_module(source);
    let salvo_syntax::ast::Item::Fn(f) = &written.items[0] else { panic!() };
    let Some(salvo_syntax::ast::Stmt::Let { value: salvo_syntax::ast::Expr::Call { args, .. }, .. }) = f.body.as_ref().unwrap().stmts.first() else { panic!() };
    assert!(args.iter().all(|a| matches!(a, salvo_syntax::ast::Expr::Sugar(s) if matches!(**s, salvo_syntax::ast::Sugar::Pair { .. }))), "{args:?}");
    let (module, diagnostics) = common::lowered(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    let salvo_syntax::ast::Stmt::Let { value, .. } = &f.body.as_ref().unwrap().stmts[0] else {
        panic!("expected a let");
    };
    let salvo_syntax::ast::Expr::Call { args, named, .. } = value else {
        panic!("expected a call");
    };
    assert!(named.is_empty(), "pairs are positional tuples, not named args");
    assert_eq!(args.len(), 2, "two pair arguments");
    for a in args {
        assert!(
            matches!(a, salvo_syntax::ast::Expr::Tuple { elems, .. } if elems.len() == 2),
            "each pair is a 2-tuple, got {a:?}"
        );
    }
}

/// [deduce-conditional] A `-> subject is Q` response parses as a Bool-
/// returning predicate carrying the conditional claim.
#[test]
fn conditional_response_parses() {
    let source = "fn non_empty<T>(list: List<T>) -> list is NonEmpty => list {\n    return list is NonEmpty\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    let responses = f.response.as_ref().expect("a response clause");
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].subject.name, "list");
    assert_eq!(responses[0].qual.name.name, "NonEmpty");
    assert!(!responses[0].negated);
    // The real return type lowered to Bool.
    assert!(
        matches!(&f.return_type, Some(salvo_syntax::ast::Type::Named { base, .. }) if base.name.name == "Bool"),
        "return type is Bool, got {:?}",
        f.return_type
    );
}

/// [deduce-conditional] `!is` parses negated, and `&&` chains entries.
#[test]
fn conditional_response_negation_and_chain_parse() {
    let source = "fn ok(a: List<Int>, b: Int) -> a !is NonEmpty && b is Small => a, b {\n    return true\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    let responses = f.response.as_ref().expect("a response clause");
    assert_eq!(responses.len(), 2);
    assert!(responses[0].negated && responses[0].subject.name == "a");
    assert!(!responses[1].negated && responses[1].subject.name == "b");
}

/// [qual-refn-match] A refn parses `@place`, a trailing `*`, and a
/// Bool-conditional `-> subject is Q` response.
#[test]
fn refn_at_wildcard_and_response_parse() {
    let source = "qualifier Q<T> for List<T> {\n    \
        fn qualifies(l: List<T>) -> Bool { return true }\n    \
        refn add@core.list(l: Mut List<T>, *) => l: +Q\n    \
        refn empty@core.list(l: List<T>, *) -> l !is Q\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Qualifier(q) = &module.items[0] else {
        panic!("expected a qualifier");
    };
    assert_eq!(q.refns.len(), 2);
    let add = &q.refns[0];
    assert_eq!(add.at.as_ref().map(|i| i.name.as_str()), Some("core.list"));
    assert!(add.wildcard, "trailing * sets wildcard");
    assert_eq!(add.params.len(), 1);
    let empty = &q.refns[1];
    assert!(empty.wildcard);
    let resp = empty.response.as_ref().expect("a response clause");
    assert_eq!(resp.len(), 1);
    assert!(resp[0].negated && resp[0].subject.name == "l" && resp[0].qual.name.name == "Q");
}

// --- Qualifier refinements [qual-refn] ---

/// [qual-refn] A refinement in a qualifier body parses into the qualifier's
/// own `refns` list, carrying its parameters (which pick the overload
/// [qual-refn-match]) and a deduction list of additions and removals.
#[test]
fn a_refinement_parses_in_a_qualifier_body() {
    let source = "qualifier NonEmpty<T> for List<T> {\n    \
                  fn qualifies(list: List<T>) -> Bool {\n        \
                  return true\n    }\n\n    \
                  // Adding an element makes the list non-empty.\n    \
                  refn add(list: Mut List<T>, elem: T) => list: +NonEmpty -Sorted\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let salvo_syntax::ast::Item::Qualifier(q) = &module.items[0] else {
        panic!("expected a qualifier item");
    };
    assert_eq!(q.fns.len(), 1, "the `qualifies` fn is still a fn");
    assert_eq!(q.refns.len(), 1);
    let refn = &q.refns[0];
    assert_eq!(refn.name.name, "add");
    assert_eq!(refn.params.len(), 2);
    assert_eq!(refn.params[0].name.name, "list");
    // [doc-comment] The block above it is its documentation, which hover
    // merges into the refined fn's [qual-refn-docs].
    assert_eq!(
        refn.docs,
        vec!["Adding an element makes the list non-empty.".to_string()]
    );
    assert_eq!(refn.deductions.len(), 1);
    let entry = &refn.deductions[0];
    assert_eq!(entry.param.name, "list");
    assert_eq!(
        entry.add.iter().map(|r| r.name.name.as_str()).collect::<Vec<_>>(),
        vec!["NonEmpty"]
    );
    assert_eq!(
        entry.remove.iter().map(|r| r.name.name.as_str()).collect::<Vec<_>>(),
        vec!["Sorted"]
    );
}

/// [qual-refn-scope] A top-level `refn` is an item of its own, legal in the
/// file that declares what it states: the parser reads it whole and leaves
/// the file's declarations to say whether it is.
#[test]
fn a_top_level_refinement_parses() {
    let source = "refn add<T>(list: Mut List<T>, elem: T) => list: +NonEmpty\n";
    let (module, _) = salvo_syntax::parse_module(source);
    assert!(ids_of(source).is_empty(), "the parser has nothing to refuse");
    let salvo_syntax::ast::Item::Refn(r) = &module.items[0] else {
        panic!("expected a refn item");
    };
    assert_eq!(r.name.name, "add");
}

// ===== [body-member] the refusal of member bodies on types =====

fn body_member_ids(source: &str) -> Vec<(&'static str, String)> {
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "the source parses: {diagnostics:?}");
    salvo_syntax::desugar::body_member_refusals(&module)
        .into_iter()
        .map(|d| (d.id.unwrap_or(""), d.message.clone()))
        .collect()
}

/// [body-member] A `fn` in a struct body, a named union's and a
/// qualifier's is refused, each message naming the dotted form.
#[test]
fn fns_in_type_bodies_are_refused_naming_the_dotted_form() {
    let refused = body_member_ids("struct Json {\n    text: Str\n    fn to_str(json: Json) -> Str {\n        return json.text\n    }\n}\n");
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].0, "body-member:fn");
    assert!(refused[0].1.contains("a struct holds its fields only") && refused[0].1.contains("fn Json.to_str(…)"), "{}", refused[0].1);

    let refused = body_member_ids("struct Dot {}\nstruct Line {}\ntype Mark = Dot | Line {\n    fn see(m: Mark) [] -> None => m {}\n}\n");
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].0, "body-member:fn");
    assert!(refused[0].1.contains("a named union holds its arms and obligations only") && refused[0].1.contains("fn Mark.see(…)"), "{}", refused[0].1);

    let refused = body_member_ids("qualifier Positive for Int {\n    fn qualifies(n: Int) -> Bool {\n        return n > 0\n    }\n    fn half(n: Int) -> Int {\n        return n / 2\n    }\n}\n");
    assert_eq!(refused.len(), 1, "`qualifies` stays");
    assert!(refused[0].1.contains("`qualifies` only") && refused[0].1.contains("fn Positive.half(…)"), "{}", refused[0].1);
}

/// [body-member] A `refn` in a struct, a named union's and an opaque
/// type's body is refused, naming the top-level form.
#[test]
fn refns_in_type_bodies_are_refused_naming_the_top_level_form() {
    let refused = body_member_ids("struct Bag<T> canbe Mut {\n    items: Mut List<T>\n    refn add(bag: Mut Bag<T>, elem: T) => bag: +NonEmpty\n}\n");
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].0, "body-member:refn");
    assert!(refused[0].1.contains("refn add(…)") && refused[0].1.contains("declares `Bag`"), "{}", refused[0].1);

    let refused = body_member_ids("struct Dot {}\nstruct Line {}\ntype Mark = Dot | Line {\n    refn see(m: Mark) => m: +NonEmpty\n}\n");
    assert_eq!(refused.iter().map(|r| r.0).collect::<Vec<_>>(), ["body-member:refn"]);

    let refused = body_member_ids("platform type Cell<T> {\n    refn put(c: Mut Cell<T>, v: T) => c: +NonEmpty\n}\n");
    assert_eq!(refused.len(), 1);
    assert!(refused[0].1.contains("an opaque type has no body"), "{}", refused[0].1);
}

/// [body-member] A body inside a `namespace` block is refused as one at the top is.
#[test]
fn bodies_inside_a_namespace_block_are_refused() {
    let refused = body_member_ids(
        "namespace Shapes {\n    struct Pool {\n        n: Int\n        fn size(p: Pool) -> Int {\n            return p.n\n        }\n    }\n    qualifier Big for Int {\n        fn qualifies(n: Int) -> Bool {\n            return n > 9\n        }\n        fn half(n: Int) -> Int {\n            return n / 2\n        }\n    }\n}\n",
    );
    assert_eq!(refused.iter().map(|r| r.0).collect::<Vec<_>>(), ["body-member:fn", "body-member:fn"]);
}

/// [body-member] Fields, `qualifies`, obligations, effect bodies and
/// handler bodies are not refused, and neither is the top-level form.
#[test]
fn what_a_type_body_may_hold_is_not_refused() {
    let source = "struct Person : Ordered<self> by auto/ {\n    name: Str\n}\n\
        fn Person.older(a: Person, b: Person) [] -> Bool => a, b {\n    return true\n}\n\
        refn add<T>(bag: Mut List<T>, elem: T) => bag: +NonEmpty\n\
        qualifier Positive for Int {\n    fn qualifies(n: Int) -> Bool {\n        return n > 0\n    }\n}\n\
        effect Net {\n    fn send(n: Int) -> Int\n}\n\
        handler Fake() for Net {\n    fn send(n: Int) -> Int {\n        return n\n    }\n}\n\
        namespace Shapes {\n    constructor fn Pool.new(n: Int) -> Int {\n        return n\n    }\n}\n";
    assert_eq!(body_member_ids(source), []);
}

// ===== [fn-overload-at] the scope selector, [fn-rename] the rename =====

/// [fn-overload-at] `f@core.list(x)` parses as a call whose callee names the
/// module, in plain and dot form, and as a *value*.
#[test]
fn a_scope_selector_parses_on_names_and_dot_calls() {
    for source in [
        "fn probe() -> None {\n    let n = size@core.list(xs)\n}\n",
        "fn probe() -> None {\n    let n = xs.size@core.list()\n}\n",
        "fn probe() -> None {\n    let f = describe@main\n}\n",
        "fn probe() -> None {\n    let n = size@a.b.c(xs)\n}\n",
    ] {
        let errors = errors_of(source);
        assert!(errors.is_empty(), "unexpected errors for {source:?}: {errors:?}");
    }
}

/// [effect-at] A *capitalized* name after `@` is an effect selector:
/// `close@Fs(s)` parses as a call whose callee names the effect, in plain
/// and dot form, and with the call's type arguments pinning a generic
/// instance (`next_random@Random<Int>()`).
#[test]
fn an_effect_selector_parses_on_names_and_dot_calls() {
    for source in [
        "fn probe() -> None {\n    let s = close@Fs(h)\n}\n",
        "fn probe() -> None {\n    let s = h.close@Fs()\n}\n",
        "fn probe() -> None {\n    let n = next_random@Random<Int>()\n}\n",
    ] {
        let errors = errors_of(source);
        assert!(errors.is_empty(), "unexpected errors for {source:?}: {errors:?}");
    }
    // The AST shape: an `EffectScoped` callee carrying the effect's name.
    let (module, diagnostics) =
        salvo_syntax::parse_module("fn probe() -> None {\n    let s = close@Fs(h)\n}\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()));
    let printed = format!("{module:?}");
    assert!(
        printed.contains("EffectScoped"),
        "expected an EffectScoped callee: {printed}"
    );
}

/// [fn-rename] `rename fn add2 = add(a: Int, b: Int)`, at module level and as
/// a statement, with type parameters where the overload has them.
#[test]
fn a_rename_parses_at_module_and_statement_level() {
    for source in [
        "rename fn add2 = add(a: Int, b: Int)\n",
        "rename fn list_size = size<T>(list: List<T>)\n",
        "fn probe() -> None {\n    rename fn tag2 = tag(v: Str)\n    let s = tag2(\"x\")\n}\n",
        "fn probe() -> None {\n    for i in xs {\n        rename fn tag2 = tag(v: Int)\n    }\n}\n",
    ] {
        let errors = errors_of(source);
        assert!(errors.is_empty(), "unexpected errors for {source:?}: {errors:?}");
    }
}

/// [iter-fn] The `iter fn` expansion, as the rest of the compiler sees it: the
/// struct its `state` block names, carrying the parameter and the `state`
/// fields, a minter under the `iter fn`'s own name (borrowing the parameter),
/// and the author's body as an ordinary `next` with every field written out.
///
/// Snapshotted rather than asserted piecemeal because the *whole* shape is the
/// contract: this is the only place the generated declarations are visible.
#[test]
fn snapshot_iter_fn_expansion() {
    let source = "\
struct Countdown {
    from: Int
}

iter fn iter(c: Countdown) -> Int {
    state CountdownIter {
        at: Int = c.from
    }
    if at <= 0 {
        return None
    }
    at = at - 1
    return (at + 1)
}
";
    let (module, diagnostics) = common::lowered(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    insta::assert_debug_snapshot!(module);
}

/// [deduce-syntax] The `=>` clause: every entry form, a group scoped to a
/// fn-typed parameter, and a clause continued on the next line. The bracket
/// form after `->` is a plain parse error (no compatibility [decision
/// 2026-09-03]). The opaque lends are the roots on the return type's nested
/// positions (`-> Mut List<T in a>`) [proj-infer], which the parser
/// synthesizes into the clause as a `DeductionTarget::Opaque` entry.
#[test]
fn the_deduction_clause_parses_every_entry_form() {
    use salvo_syntax::ast::{DeductionKind, DeductionTarget, Item, Type};
    let src = "fn f<T, U>(a: List<T>, b: List<U>, c: Mut View, keep: (t: T) -> Bool, d: Q Int, e: Int) -> Mut List<T in a>\n\
               =>[keep] !t\n\
               => !a, b: None, c: Mut, d: -Q, .first: in a, .second: in (a | b), c.items: in b {\n\
               }\n";
    let (module, diags) = salvo_syntax::parse_module(src);
    let errs: Vec<_> = diags.iter().filter(|d| d.is_error()).collect();
    assert!(errs.is_empty(), "{errs:?}");
    let Item::Fn(f) = &module.items[0] else { panic!("expected a fn") };
    let list = f.deductions.as_ref().expect("own clause");
    let kinds: Vec<String> = list
        .iter()
        .map(|d| match (&d.target, &d.kind) {
            (DeductionTarget::Param { name, path }, k) if path.is_empty() => {
                format!("{}:{}", name.name, kind_name(k))
            }
            (DeductionTarget::Param { name, path }, DeductionKind::Proj(srcs)) => format!(
                "{}.{}<-{}",
                name.name,
                path.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join("."),
                srcs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(",")
            ),
            (DeductionTarget::Result { path }, DeductionKind::Proj(srcs)) => format!(
                ".{}<-{}",
                path.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join("."),
                srcs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(",")
            ),
            (DeductionTarget::Opaque, DeductionKind::Proj(srcs)) => format!(
                "<-{}",
                srcs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(",")
            ),
            other => panic!("unexpected entry {other:?}"),
        })
        .collect();
    assert_eq!(
        kinds,
        vec![
            "a:Moved",
            "b:Exhaustive[]",
            "c:Exhaustive[Mut]",
            "d:Remove[Q]",
            ".first<-a",
            ".second<-a,b",
            "c.items<-b",
            "<-a",
        ]
    );
    // The `=>[keep]` group landed on the fn type.
    let keep = f.params.iter().find(|p| p.name.name == "keep").unwrap();
    let Type::Fn { deductions: Some(group), .. } = &keep.ty else { panic!("group") };
    assert_eq!(group.len(), 1);
    assert!(matches!(group[0].kind, DeductionKind::Moved));

    fn kind_name(k: &DeductionKind) -> String {
        match k {
            DeductionKind::KeepAll => "KeepAll".into(),
            DeductionKind::Moved => "Moved".into(),
            DeductionKind::Deferred => "Deferred".into(),
            // [deduce-reapply] A re-applied claim shows its `+`: it is a
            // different statement from one that merely survived.
            DeductionKind::Exhaustive { quals, reapplied } => {
                let mut shown: Vec<String> =
                    quals.iter().map(|r| r.name.name.clone()).collect();
                shown.extend(reapplied.iter().map(|r| format!("+{}", r.name.name)));
                format!("Exhaustive[{}]", shown.join(" "))
            }
            DeductionKind::Remove(q) => {
                format!("Remove[{}]", q.iter().map(|r| r.name.name.as_str()).collect::<Vec<_>>().join(" "))
            }
            DeductionKind::Proj(_) => "proj".into(),
            DeductionKind::Preserve(q) => {
                format!("Preserve[{}]", q.iter().map(|r| r.name.name.as_str()).collect::<Vec<_>>().join(" "))
            }
            // [implicit-with] The fill-together relation.
            DeductionKind::With { others } => format!(
                "With[{}]",
                others.iter().map(|i| i.name.clone()).collect::<Vec<_>>().join(" ")
            ),
        }
    }
}

// [obligation-spelling] The obligation keywords parse in qualifier
// position, carry their lowercase spelling as the qualifier name, and
// `proj` still takes its `[from: …]` bracket.
#[test]
fn obligation_keywords_parse_in_type_positions() {
    let source = "fn f(step: (Str in _)?, g: once (Int) -> Str) \
                  -> Str in step => step, g {\n    return \"x\"\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn item");
    };
    // `once (Int) -> Str`: the keyword qualifies the fn type.
    let salvo_syntax::ast::Type::QualifiedGroup { qualifiers, .. } = &f.params[1].ty else {
        panic!("expected a qualified fn type, got {:?}", f.params[1].ty);
    };
    assert_eq!(qualifiers[0].name.name, "once");
    // The return type is `Str in step`.
    let Some(salvo_syntax::ast::Type::Named { qualifiers, .. }) = &f.return_type else {
        panic!("expected a named return type");
    };
    assert_eq!(qualifiers[0].name.name, "proj");
    assert_eq!(qualifiers[0].from[0].name, "step");
}

/// [actor-send-fn] [actor-spawn-effect] The asynchronous surface's
/// declaration forms: `send fn` members of an effect and of a handler, and
/// the `[spawn]` capability in an effect list. Both new words are
/// **contextual** — the test below also declares a *state field* named
/// `send` and an ordinary `fn` named `spawn` to prove nothing was reserved.
#[test]
fn send_members_and_the_spawn_capability_parse() {
    let source = "\
actor effect Counter {
    send fn bump(n: Int)
    send fn report(out: Reply<Int>)
}

handler Counting() for Counter {
    state {
        sum: Int = 0
    }

    send fn bump(n: Int) {
        sum = sum + n
    }

    send fn report(out: Reply<Int>) {
        send(out, sum)
    }
}

fn main() [use, spawn] {
    let c = 0
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");

    let mut send_members = Vec::new();
    let mut plain_members = Vec::new();
    for item in &module.items {
        match item {
            salvo_syntax::ast::Item::Effect(e) => {
                for f in &e.fns {
                    if f.is_send {
                        send_members.push(format!("effect {}.{}", e.name.name, f.name.name));
                    } else {
                        plain_members.push(format!("effect {}.{}", e.name.name, f.name.name));
                    }
                }
            }
            salvo_syntax::ast::Item::Handler(h) => {
                for f in &h.fns {
                    if f.is_send {
                        send_members.push(format!("handler {}.{}", h.name.name, f.name.name));
                    } else {
                        plain_members.push(format!("handler {}.{}", h.name.name, f.name.name));
                    }
                }
                // The state field is still a field, not swallowed by the
                // member loop's new `send` case.
                assert_eq!(h.state.len(), 1, "the handler's state field is lost");
                assert_eq!(h.state[0].name.name, "sum");
            }
            salvo_syntax::ast::Item::Fn(f) if f.name.name == "main" => {
                let effects = f.effects.as_ref().expect("main declares effects");
                assert!(
                    effects
                        .iter()
                        .any(|e| matches!(e, salvo_syntax::ast::EffectRef::Use(_))),
                    "the `use` effect is lost"
                );
                assert!(
                    effects
                        .iter()
                        .any(|e| matches!(e, salvo_syntax::ast::EffectRef::Spawn(_))),
                    "the `spawn` capability is lost"
                );
            }
            _ => {}
        }
    }
    assert_eq!(
        send_members,
        vec![
            "effect Counter.bump",
            "effect Counter.report",
            "handler Counting.bump",
            "handler Counting.report",
        ]
    );
    assert!(
        plain_members.is_empty(),
        "these members lost their `send`: {plain_members:?}"
    );
}

/// [actor-send-fn] Neither new word is reserved: `send` remains usable as a
/// field and a function name, and `spawn` as a function name — which is what
/// makes `r.send(v)` (a reply's discharge) and a user's own `spawn` legal.
#[test]
fn send_and_spawn_are_not_reserved_words() {
    let source = "\
struct Mailer {
    send: Int
}

fn send(to: Int, what: Str) -> Int {
    return to
}

fn spawn(n: Int) -> Int {
    return n
}

fn use_them(m: Mailer) -> Int {
    let a = send(1, \"hi\")
    let b = spawn(2)
    return m.send + a + b
}
";
    let (_module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
}

/// [actor-spawn-expr] [actor-replyto] [actor-waitfor] The asynchronous
/// surface's *expression* forms, in one program that uses every clause:
/// `spawn` with a spawn's `with` clause and an `on` pool (the mailbox is the
/// handler's slot [actor-mailbox]); `replyto` and its gated `replyto!`; and
/// `waitfor`, `main`'s bridge.
#[test]
fn the_asynchronous_expression_forms_parse() {
    use salvo_syntax::ast::{Expr, Item, Stmt};

    let source = "\
actor effect Counter {
    send fn bump(n: Int)
    send fn total(out: Reply<Int>)
    send fn totalled(n: Int)
}

handler Counting() for Counter {
    state {
        sum: Int = 0
    }

    send fn bump(n: Int) {
        sum = sum + n
    }

    send fn total(out: Reply<Int>) {
        out.send(sum)
    }

    send fn totalled(n: Int) {
        total(replyto totalled())
        total(replyto! totalled(1, \"tag\"))
    }
}

fn main() [use, spawn] {
    let counter = spawn Counting() on pool(2)
    let audited = spawn Counting() with counter, Counting() on pool(1)
    use counter
    let sum = waitfor out: Reply<Int> {
        counter.total(out)
    }
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");

    // The two `replyto` forms, inside the handler member that mints them.
    let mut replytos = Vec::new();
    for item in &module.items {
        if let Item::Handler(h) = item {
            for f in &h.fns {
                collect_replyto(f.body.as_ref(), &mut replytos);
            }
        }
    }
    assert_eq!(
        replytos,
        vec![
            ("totalled".to_string(), false, 0),
            ("totalled".to_string(), true, 2),
        ],
        "the `replyto` mints, as (member, gated, captures)"
    );

    // `main`'s three statements: two spawns and the bridge.
    let main = module
        .items
        .iter()
        .find_map(|i| match i {
            Item::Fn(f) if f.name.name == "main" => Some(f),
            _ => None,
        })
        .expect("main is declared");
    let body = main.body.as_ref().expect("main has a body");
    let values: Vec<&Expr> = body
        .stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Let { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(values.len(), 3, "main binds three values");

    // `use addr` is first-pass surface, not sugar: it needs no new syntax —
    // the `use` statement already takes an expression, and a bare name here
    // is an `Eff` rather than a handler construction. Distinguishing them is
    // the checker's job.
    let bound: Vec<&str> = body
        .stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Use { handler, .. } => match handler {
                Expr::Ident(id) => Some(id.name.as_str()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(bound, vec!["counter"], "`use counter` binds the Eff");

    // A spawn with no `use` clause still carries both required clauses.
    match values[0] {
        Expr::Spawn {
            handler,
            with_items,
            pool,
            ..
        } => {
            assert!(
                matches!(handler.as_ref(), Expr::Call { .. }),
                "the handler construction is a call: {handler:?}"
            );
            assert!(with_items.is_empty(), "no `with` clause was written");
            assert!(
                matches!(pool.as_deref(), Some(Expr::Call { .. })),
                "`on pool(2)` is an ordinary call: {pool:?}"
            );
        }
        other => panic!("expected a spawn, got {other:?}"),
    }

    // The `with` clause takes both an `Eff` value and a handler construction.
    match values[1] {
        Expr::Spawn { with_items, .. } => {
            assert_eq!(
                with_items.len(),
                2,
                "two dependencies were supplied: {with_items:?}"
            );
            assert!(
                matches!(&with_items[0], Expr::Ident(id) if id.name == "counter"),
                "the first is an Eff value: {:?}",
                with_items[0]
            );
            assert!(
                matches!(&with_items[1], Expr::Call { .. }),
                "the second is a handler construction: {:?}",
                with_items[1]
            );
        }
        other => panic!("expected a spawn, got {other:?}"),
    }

    match values[2] {
        Expr::WaitFor { binding, ty, .. } => {
            assert_eq!(binding.name, "out");
            // [waitfor-infer] The type is optional; written here.
            let ty = ty.as_ref().expect("a written type");
            assert_eq!(format!("{ty}"), "Reply<Int>");
        }
        other => panic!("expected a waitfor, got {other:?}"),
    }
}

/// Collects every `replyto` in a body as (member, gated, capture count).
fn collect_replyto(
    body: Option<&salvo_syntax::ast::Block>,
    out: &mut Vec<(String, bool, usize)>,
) {
    use salvo_syntax::ast::{Expr, Stmt};
    let Some(body) = body else { return };
    fn walk(expr: &Expr, out: &mut Vec<(String, bool, usize)>) {
        match expr {
            Expr::ReplyTo {
                member,
                captures,
                gated,
                ..
            } => out.push((member.name.clone(), *gated, captures.len())),
            Expr::Call { args, .. } => {
                for a in args {
                    walk(a, out);
                }
            }
            _ => {}
        }
    }
    for stmt in &body.stmts {
        if let Stmt::Expr(e) = stmt {
            walk(e, out);
        }
    }
}

/// [actor-free-send-fn] [task-pool-inherit] The task kernel's two bits of grammar: a
/// top-level `send fn`, and a mint's optional `on POOL` clause. Both words stay
/// **contextual** — `send` is a function and a method name, `on` an ordinary
/// identifier — which is what the last assertion checks.
#[test]
fn a_free_send_fn_and_a_placed_mint_parse() {
    use salvo_syntax::ast::{Expr, Item, Stmt};

    let src = "\
send fn finish(label: Str, out: Reply<Str>, total: Int) => !label, !out, !total {
    out.send(\"${label}=${total}\")
}

fn fetch(out: Reply<Str>) [Counter] -> None => !out {
    total(replyto finish(\"count\", out) on pool(2))
}

fn plain(out: Reply<Str>) [Counter] -> None => !out {
    total(replyto finish(\"count\", out))
}

fn on(n: Int) -> Int {
    let send = n
    return send
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "the kernel's grammar parses: {errors:?}");

    let fns: Vec<(&str, bool)> = module
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Fn(f) => Some((f.name.name.as_str(), f.is_send)),
            _ => None,
        })
        .collect();
    assert_eq!(
        fns,
        vec![("finish", true), ("fetch", false), ("plain", false), ("on", false)],
        "a top-level `send fn` carries the kind on the declaration"
    );

    // The mint's placement: written in `fetch`, omitted in `plain`.
    let mut pools: Vec<bool> = Vec::new();
    for item in &module.items {
        let Item::Fn(f) = item else { continue };
        let Some(body) = &f.body else { continue };
        for stmt in &body.stmts {
            let Stmt::Expr(Expr::Call { args, .. }) = stmt else {
                continue;
            };
            for a in args {
                if let Expr::ReplyTo { pool, .. } = a {
                    pools.push(pool.is_some());
                }
            }
        }
    }
    assert_eq!(
        pools,
        vec![true, false],
        "`on POOL` is optional at a mint: {pools:?}"
    );
}

/// [actor-spawn-expr] [actor-mailbox] [actor-main-pool] The clause words are
/// **contextual**, and both clauses are optional: an omitted `on` parses to no
/// pool expression at all, which means the pool current where the spawn was
/// written (user decision 2026-09-17, FC-4(a) — that is how a spawn names the
/// main pool). The mailbox bound is not a clause either — it is the handler's
/// `mailbox` slot (user decision 2026-09-16), which is why `capacity` is an
/// ordinary word again everywhere except inside that block.
#[test]
fn a_spawn_states_its_pool() {
    let no_pool = "\
fn main() [use, spawn] {
    let h = spawn H()
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(no_pool);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "`on` is optional: {errors:?}");
    let main = module
        .items
        .iter()
        .find_map(|i| match i {
            salvo_syntax::ast::Item::Fn(f) if f.name.name == "main" => Some(f),
            _ => None,
        })
        .expect("main is declared");
    let bound = main
        .body
        .as_ref()
        .and_then(|b| {
            b.stmts.iter().find_map(|s| match s {
                salvo_syntax::ast::Stmt::Let { value, .. } => Some(value),
                _ => None,
            })
        })
        .expect("the spawn is bound to a local");
    match bound {
        salvo_syntax::ast::Expr::Spawn { pool, .. } => assert!(
            pool.is_none(),
            "an omitted `on` carries no pool expression: {pool:?}"
        ),
        other => panic!("expected a spawn, got {other:?}"),
    }

    // `capacity` outside the slot is an ordinary identifier.
    let ordinary = "\
fn main() [use] -> Int {
    let capacity = 8
    return capacity
}
";
    let (_m, diagnostics) = salvo_syntax::parse_module(ordinary);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "`capacity` is not reserved: {errors:?}");
}

/// A spawn's `with` clause is same-line, like its `on` clause: without the
/// guard, a bare spawn followed by a `use` **statement** swallowed the next
/// line as its dependency clause (defect found and closed 2026-09-19 — the
/// pair is the monitor spawn's natural shape [actor-monitor-handler]).
#[test]
fn a_spawn_does_not_swallow_a_use_statement_on_the_next_line() {
    let source = "\
fn main() [use, spawn] {
    let rng = spawn CyclicRandom(1)
    use rng
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "both statements parse: {errors:?}");
    let main = module
        .items
        .iter()
        .find_map(|i| match i {
            salvo_syntax::ast::Item::Fn(f) if f.name.name == "main" => Some(f),
            _ => None,
        })
        .expect("main is declared");
    let stmts = &main.body.as_ref().expect("main has a body").stmts;
    assert_eq!(stmts.len(), 2, "the `use` is its own statement: {stmts:?}");
    match &stmts[0] {
        salvo_syntax::ast::Stmt::Let { value, .. } => match value {
            salvo_syntax::ast::Expr::Spawn { with_items, .. } => {
                assert!(
                    with_items.is_empty(),
                    "the spawn has no clause: {with_items:?}"
                )
            }
            other => panic!("expected a spawn, got {other:?}"),
        },
        other => panic!("expected the let, got {other:?}"),
    }
    assert!(
        matches!(&stmts[1], salvo_syntax::ast::Stmt::Use { .. }),
        "the second statement is the `use`: {:?}",
        stmts[1]
    );

    // The clause itself still parses when written where it belongs.
    let with_clause = "\
fn main() [use, spawn] {
    let child = spawn Child() with rng,
        Printing()
}
";
    let (_m, diagnostics) = salvo_syntax::parse_module(with_clause);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(
        errors.is_empty(),
        "a same-line clause may continue past a comma: {errors:?}"
    );
}

/// [actor-mailbox] The slot itself: a struct literal with its type elided, and
/// `mailbox` contextual — a state field may still be called `mailbox`.
#[test]
fn a_handler_declares_its_mailbox() {
    use salvo_syntax::ast::{Expr, Item};

    let source = "\
actor effect E {
    send fn ping()
}

handler H(room: Int) for E {
    mailbox { capacity: room }
    state {
        seen: Int = 0
    }
    send fn ping() {}
}

handler Odd() for E {
    mailbox { capacity: 1 }
    state {
        mailbox: Int = 3
    }
    send fn ping() {}
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let handlers: Vec<_> = module
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Handler(h) => Some(h),
            _ => None,
        })
        .collect();
    let slot = handlers[0]
        .mailbox
        .as_ref()
        .expect("the slot parsed into the handler");
    match slot {
        Expr::StructLit { ty, fields, .. } => {
            assert!(
                format!("{ty:?}").contains("Mailbox"),
                "the slot's type is elided-but-known: {ty:?}"
            );
            assert_eq!(fields.len(), 1, "one field: {fields:?}");
        }
        other => panic!("the slot is a struct literal, got {other:?}"),
    }
    // A *field* called `mailbox` is still a field: only a brace makes the slot.
    assert!(
        handlers[1].mailbox.is_some() && handlers[1].state.len() == 1,
        "a state field named `mailbox` must survive: {:?}",
        handlers[1].state
    );
}

/// [effect-handler-multi] `for E1, E2, …`: one handler, one face per effect. The
/// list is the whole of the syntax the step adds, and one face keeps parsing
/// exactly as it did.
#[test]
fn a_handler_may_declare_several_effects() {
    use salvo_syntax::ast::Item;

    let source = "\
actor effect Timer {
    send fn after(millis: Int) => !millis
}

actor effect TimerCtl {
    send fn advance(millis: Int) => !millis
}

handler ManualTime() for Timer, TimerCtl {
    mailbox { capacity: 8 }
    send fn after(millis: Int) {}
    send fn advance(millis: Int) {}
}

handler Ticking() for Timer {
    mailbox { capacity: 1 }
    send fn after(millis: Int) {}
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let handlers: Vec<_> = module
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Handler(h) => Some(h),
            _ => None,
        })
        .collect();
    let faces: Vec<String> = handlers[0].of.iter().map(|of| of.to_string()).collect();
    assert_eq!(faces, vec!["Timer", "TimerCtl"], "both faces, in order");
    assert_eq!(handlers[1].of.len(), 1, "one face stays one face");
}

/// None of the three new words is reserved: each is recognised only in the
/// shape its form takes (`spawn` before a *name*, `replyto` before a member
/// name, `waitfor` before `name:`), so ordinary code that uses them as
/// identifiers keeps parsing.
#[test]
fn the_asynchronous_words_are_not_reserved() {
    let source = "\
fn spawn(n: Int) -> Int {
    return n
}

fn replyto(n: Int) -> Int {
    return n
}

fn waitfor(n: Int) -> Int {
    return n
}

fn capacity(n: Int) -> Int {
    return n
}

fn on(n: Int) -> Int {
    return n
}

fn use_them() -> Int {
    let spawn = 1
    let replyto = 2
    let waitfor = 3
    return spawn(spawn) + replyto(replyto) + waitfor(waitfor) + capacity(1) + on(2)
}
";
    let (_module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
}

/// [actor-self-send] `k@self(args)` — the self-send, parsed as one more
/// member of the selector family (`k@E`, `k@module`) rather than as a
/// receiver. `self` is contextual: only special immediately after `@`, so it
/// remains an ordinary name. The *old* `self.k(…)` spelling is a parse error
/// naming the new one: checker data, `salvo-core/tests/check/syntax/`.
#[test]
fn the_self_selector_parses() {
    use salvo_syntax::ast::{Expr, Item, Stmt};

    let source = "\
actor effect Work {
    send fn start(n: Int) => !n
    send fn step(n: Int) => !n
}

handler Working() for Work {
    mailbox { capacity: 1 }

    send fn start(n: Int) {
        step@self(n)
    }

    send fn step(n: Int) {
        let self = n
    }
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");

    let mut selectors = Vec::new();
    for item in &module.items {
        if let Item::Handler(h) = item {
            for f in &h.fns {
                for stmt in f.body.iter().flat_map(|b| &b.stmts) {
                    if let Stmt::Expr(Expr::Call { callee, .. }) = stmt {
                        if let Expr::SelfScoped { name, .. } = callee.as_ref() {
                            selectors.push(name.name.clone());
                        }
                    }
                }
            }
        }
    }
    assert_eq!(selectors, vec!["step"], "the self-selector call is lost");
}

/// [linear-defer] `=> !d, defer out` — the deferral entry (SH-10, user
/// decision 2026-09-19): consumed like `!out`, and the obligation may
/// outlive the frame. Contextual: a parameter named `defer` stays writable
/// as a bare keep.
#[test]
fn a_defer_deduction_parses() {
    let source = "\
handler H() for E {
    mailbox { capacity: 2 }
    send fn after(d: Int, out: Reply<Int>) => !d, defer out {
    }
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "the clause parses: {errors:?}");
    let handler = module
        .items
        .iter()
        .find_map(|i| match i {
            salvo_syntax::ast::Item::Handler(h) => Some(h),
            _ => None,
        })
        .expect("the handler is declared");
    let member = &handler.fns[0];
    let kinds: Vec<String> = member
        .deductions
        .iter()
        .flatten()
        .map(|d| {
            format!(
                "{}:{:?}",
                d.param_name().map(|n| n.name.as_str()).unwrap_or("?"),
                matches!(d.kind, salvo_syntax::ast::DeductionKind::Deferred)
            )
        })
        .collect();
    assert_eq!(
        kinds,
        vec!["d:false".to_string(), "out:true".to_string()],
        "the second entry is the deferral"
    );
}

/// [waitfor-infer] The type may be **omitted**: `waitfor out { … }` parses, and
/// the binder is still bound (user decision 2026-09-21). A name followed by `{`
/// is the tell — a call of a fn named `waitfor` would open with `(`.
#[test]
fn a_waitfor_without_a_written_type_parses() {
    let (module, diagnostics) = salvo_syntax::parse_module(
        "fn main() [use] {\n    let sum = waitfor out { total(out) }\n}\n",
    );
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected parse errors: {errors:?}");
    let mut found = false;
    for item in &module.items {
        if let salvo_syntax::ast::Item::Fn(f) = item {
            for stmt in &f.body.as_ref().expect("a body").stmts {
                if let salvo_syntax::ast::Stmt::Let {
                    value: salvo_syntax::ast::Expr::WaitFor { binding, ty, .. },
                    ..
                } = stmt
                {
                    assert_eq!(binding.name, "out");
                    assert!(ty.is_none(), "expected an inferred type");
                    found = true;
                }
            }
        }
    }
    assert!(found, "expected a waitfor");
}

// ===== [is-not] `x !is Q` =====

/// Sugar for `!(x is Q)` (user decision 2026-09-22), kept as written
/// [syntax-lowered]: lowered, one `Expr::Is` under a `Not`, so everything
/// downstream — narrowing, `when` heads, the guard rule — reaches it without
/// knowing the spelling exists.
#[test]
fn not_is_parses_as_a_negated_check() {
    assert!(matches!(parse_expr_stmt("value !is Str"), salvo_syntax::ast::Expr::Sugar(_)));
    let expr = parse_expr_stmt_lowered("value !is Str");
    match expr {
        salvo_syntax::ast::Expr::Unary { op, operand, .. } => {
            assert!(matches!(op, salvo_syntax::ast::UnaryOp::Not), "got {op:?}");
            assert!(
                matches!(*operand, salvo_syntax::ast::Expr::Is { .. }),
                "expected an `is` under the `Not`, got {operand:?}"
            );
        }
        other => panic!("expected a negated check, got {other:?}"),
    }
}

/// [assert-fn] `todo!()` / `todo!("why")` parse to `Expr::Todo`, the sibling
/// of `unreachable!()`, with an optional message.
#[test]
fn todo_parses_to_its_own_node() {
    match parse_expr_stmt("todo!()") {
        salvo_syntax::ast::Expr::Todo { message, .. } => assert!(message.is_none()),
        other => panic!("expected Expr::Todo, got {other:?}"),
    }
    match parse_expr_stmt("todo!(\"later\")") {
        salvo_syntax::ast::Expr::Todo { message: Some(_), .. } => {}
        other => panic!("expected Expr::Todo with a message, got {other:?}"),
    }
    // `todo` without the `!(` is still an ordinary identifier.
    assert!(matches!(parse_expr_stmt("todo"), salvo_syntax::ast::Expr::Ident(_)));
}

// ===== [op-compound] `x += e` =====

/// Pure desugar (user decision 2026-09-22): kept as written by the parser
/// [syntax-lowered], it is lowered to an ordinary assignment whose value is the
/// binary operation, so nothing downstream knows the spelling exists.
/// Duplicating the target is safe because a place is an identifier or a field
/// path — there is nothing in one to evaluate twice.
#[test]
fn compound_assignment_desugars_to_assignment() {
    let source = "fn f() -> None {\n    let n = 1\n    n **= 2\n    n += 2\n}\n";
    let (written, _) = salvo_syntax::parse_module(source);
    let salvo_syntax::ast::Item::Fn(f) = &written.items[0] else { panic!("expected a fn") };
    let ops: Vec<_> = f.body.as_ref().unwrap().stmts[1..].iter().map(|s| match s {
        salvo_syntax::ast::Stmt::CompoundAssign { op, .. } => *op,
        other => panic!("as written: {other:?}"),
    }).collect();
    assert_eq!(ops, [salvo_syntax::ast::BinaryOp::Pow, salvo_syntax::ast::BinaryOp::Add]);
    let (module, diagnostics) = common::lowered(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "parse errors: {errors:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else {
        panic!("expected a fn");
    };
    let stmts = &f.body.as_ref().unwrap().stmts;
    match &stmts[2] {
        salvo_syntax::ast::Stmt::Assign { target, value, .. } => {
            assert!(matches!(target, salvo_syntax::ast::Expr::Ident(_)));
            match value {
                salvo_syntax::ast::Expr::Binary { op, lhs, .. } => {
                    assert!(matches!(op, salvo_syntax::ast::BinaryOp::Add), "got {op:?}");
                    assert!(
                        matches!(**lhs, salvo_syntax::ast::Expr::Ident(_)),
                        "the target is read on the left, got {lhs:?}"
                    );
                }
                other => panic!("expected a binary value, got {other:?}"),
            }
        }
        other => panic!("expected an assignment, got {other:?}"),
    }
}

/// `++` keeps its own node: the two forms mean the same thing for `+= 1` in
/// statement position, but `++` is also an *expression* [op-inc-dec], so it could
/// not be desugared the same way.
#[test]
fn the_step_operators_are_untouched() {
    let expr = parse_expr_stmt("i++");
    assert!(
        matches!(expr, salvo_syntax::ast::Expr::IncDec { .. }),
        "got {expr:?}"
    );
}

// ===== [test-decl] tests =====

/// [test-decl] A test is a declaration with a **string-literal** name and a
/// block body, and `test` stays an ordinary identifier elsewhere.
#[test]
fn a_test_declaration_carries_its_name_as_a_string() {
    let (module, diagnostics) = salvo_syntax::parse_module(
        "test \"an empty heap pops nothing\" {\n    expect(true, \"fine\")\n}\n",
    );
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
    match &module.items[..] {
        [salvo_syntax::ast::Item::Test(t)] => {
            assert_eq!(t.name, "an empty heap pops nothing");
            assert_eq!(t.body.stmts.len(), 1);
        }
        other => panic!("expected one test declaration, got {other:?}"),
    }
}

/// [test-kind] `test KIND(ARGS) "name"(PARAMS) { … }`: any name is a kind
/// (looked up where the test is expanded), its arguments are written as named
/// arguments are, the parameters follow the name, and a test with no kind
/// written has none. The parentheses may be left off without arguments.
#[test]
fn a_test_carries_its_kind_arguments_and_parameters() {
    use salvo_syntax::ast::Item;
    let (module, diagnostics) = salvo_syntax::parse_module(
        "test actor \"a\" {\n}\n\ntest actor(seed=-7) \"b\" {\n}\n\ntest \"c\" {\n}\n\ntest property(runs=20, seed=3) \"d\"(xs: List<Int>, i: Idx(xs) Int) {\n}\n",
    );
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let tests: Vec<(Option<String>, Vec<String>, Vec<String>)> = module
        .items
        .iter()
        .map(|i| match i {
            Item::Test(t) => (
                t.kind.as_ref().map(|k| k.name.clone()),
                t.args.iter().map(|(n, _)| n.name.clone()).collect(),
                t.params.iter().map(|p| p.name.name.clone()).collect(),
            ),
            other => panic!("expected a test, got {other:?}"),
        })
        .collect();
    assert_eq!(
        tests,
        vec![
            (Some("actor".to_string()), vec![], vec![]),
            (Some("actor".to_string()), vec!["seed".to_string()], vec![]),
            (None, vec![], vec![]),
            (Some("property".to_string()), vec!["runs".to_string(), "seed".to_string()], vec!["xs".to_string(), "i".to_string()]),
        ]
    );
    // The old `name: value` spelling is gone.
    let (_, diagnostics) = salvo_syntax::parse_module("test actor(seed: 7) \"e\" {\n}\n");
    assert!(diagnostics.iter().any(|d| d.is_error()), "the old spelling is refused");
}

/// [comptime-inline] [test-kind] A head in a call's argument list parses in a
/// comptime fn (as a struct literal of one `InlineFor`), and not outside one.
#[test]
fn a_for_head_in_a_call_s_arguments_needs_a_comptime_fn() {
    let (_, diagnostics) = salvo_syntax::parse_module(
        "comptime fn f(test: Test) -> Verdict {\n    return g([...for p in test.params] { [p] })\n}\n",
    );
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let (_, diagnostics) = salvo_syntax::parse_module("fn f() -> Int {\n    return g([...for p in ps] { p })\n}\n");
    assert!(diagnostics.iter().any(|d| d.is_error()), "outside a comptime fn it is refused");
}

/// [test-decl] `test` is contextual: a variable, a parameter and a module may
/// still be called `test`.
#[test]
fn test_stays_an_ordinary_name() {
    let (_module, diagnostics) = salvo_syntax::parse_module(
        "fn f(test: Int) -> Int {\n    let test2 = test\n    return test2\n}\n",
    );
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// [proj-infer] Roots written on a result's nested positions (`-> Mut
/// List<(Int in a, Int in b)>`) synthesize the `DeductionTarget::Opaque`
/// entry, on fn declarations and on fn types; the retired `holds proj(…)` is
/// a plain parse error: checker data, `salvo-core/tests/check/syntax/`.
#[test]
fn nested_roots_are_the_results_lends() {
    use salvo_syntax::ast::{DeductionKind, DeductionTarget, Item, Type};
    // On a fn declaration: sources synthesize into the clause, in order.
    let src = "fn view(a: List<Int>, b: List<Int>) -> Mut List<(Int in a, Int in b)> | None\n=> a, b {\n}\n";
    let (module, diags) = salvo_syntax::parse_module(src);
    assert!(diags.iter().all(|d| !d.is_error()), "{diags:?}");
    let Item::Fn(f) = &module.items[0] else { panic!("expected a fn") };
    let list = f.deductions.as_ref().expect("clause");
    let opaque: Vec<_> = list
        .iter()
        .filter(|d| matches!(d.target, DeductionTarget::Opaque))
        .collect();
    assert_eq!(opaque.len(), 1, "{list:?}");
    let DeductionKind::Proj(srcs) = &opaque[0].kind else { panic!("expected proj sources") };
    assert_eq!(
        srcs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    assert!(
        matches!(f.return_type, Some(Type::Union { .. })),
        "the inner type is the return type: {:?}",
        f.return_type
    );

    // On a fn type: the entry lands in the fn type's own contract list.
    let src = "fn total<T>(c: List<T>, ?pick: (c: List<T>) -> Mut List<T in c>) -> Int => c {\n    return 0\n}\n";
    let (module, diags) = salvo_syntax::parse_module(src);
    assert!(diags.iter().all(|d| !d.is_error()), "{diags:?}");
    let Item::Fn(f) = &module.items[0] else { panic!("expected a fn") };
    let iter = f.params.iter().find(|p| p.name.name == "pick").unwrap();
    let Type::Fn { deductions: Some(group), ret, .. } = &iter.ty else {
        panic!("expected a fn type with a contract: {:?}", iter.ty)
    };
    assert!(group.iter().any(|d| matches!(d.target, DeductionTarget::Opaque)));
    assert!(matches!(**ret, Type::Named { .. }), "inner type is the ret: {ret:?}");
}

/// [deduce-field] The field-granular entries parse: a field-level `Mut`
/// (the call mutates only there) and a field-level `!` (the field is
/// replaced). A field path stating anything else is refused (checker data,
/// `salvo-core/tests/check/syntax/`).
#[test]
fn field_granular_mutation_entries_parse() {
    let src = "\
        fn a(h: Mut Int, n: Int) -> None => h.tags: Mut, n {}\n\
        fn b(h: Mut Int) -> None => !h.tags {}\n\
        fn c(h: Mut Int) -> None => h.tags: Mut, h.more: Mut {}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(module.items.len(), 3);
}

/// [interp-nested-str] A string literal inside `${...}` is part of the
/// fragment, not the end of the enclosing literal. Before this, the
/// interpolation scanner stopped at the inner quote and the file lexed as an
/// unterminated string — which made `?:` with a text fallback unwritable.
#[test]
fn an_interpolation_may_hold_a_string_literal() {
    let errors = errors_of(
        "fn f(name: Str?) -> Str {\n    return \"hello ${name ?: \"unknown\"}\"\n}\n",
    );
    assert!(errors.is_empty(), "got {errors:?}");
}

/// [interp-nested-str] The nested literal may interpolate in turn, and its
/// braces belong to it: the skip recurses rather than counting braces flat.
#[test]
fn a_nested_string_may_interpolate_in_turn() {
    let errors = errors_of(
        "fn f(a: Str, b: Str) -> Str {\n    return \"x ${size(\"${a} and ${b}\")} y\"\n}\n",
    );
    assert!(errors.is_empty(), "got {errors:?}");
}

/// [interp-nested-str] An escaped quote inside the nested literal does not end
/// it, so the scanner honours escapes while skipping.
#[test]
fn a_nested_string_honours_escapes() {
    let errors = errors_of(
        "fn f() -> Str {\n    return \"q ${size(\"a\\\"b\")} z\"\n}\n",
    );
    assert!(errors.is_empty(), "got {errors:?}");
}

// --- the wire opt-out [net-noremote] ---

/// [net-noremote] `noremote` before a `struct` or a `type` sets the flag, with
/// `export`, `linear` and `intrinsic` composing as usual.
#[test]
fn noremote_parses_on_structs_and_types() {
    let source = "noremote struct Canvas { surface: Int }\n\
                  export noremote linear struct InStream { handle: Long }\n\
                  export noremote intrinsic type Pool\n\
                  struct Plain { n: Int }\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(
        !diagnostics.iter().any(|d| d.is_error()),
        "unexpected errors: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
    let flags: Vec<(bool, bool)> = module
        .items
        .iter()
        .map(|item| match item {
            salvo_syntax::ast::Item::Struct(d) => (d.noremote, d.exported),
            salvo_syntax::ast::Item::Type(d) => (d.noremote, d.exported),
            _ => panic!("expected a type declaration"),
        })
        .collect();
    assert_eq!(flags, vec![(true, false), (true, true), (true, true), (false, false)]);
}

/// [effect-claim] Claims parse in three places: an effect-list entry
/// (`[Ordered Resizer]`), a handler's `for` clause per face (`for Ordered
/// Resizer, Stats`), moved off the face's type, and an `eff[…]` entry, as
/// the entry's qualifiers.
#[test]
fn claims_parse_in_effect_lists_of_clauses_and_handles() {
    use salvo_syntax::ast::{EffectRef, Item, Type};
    let source = "\
handler Router(members: List<eff[Ordered ShardKeyOrdered Resizer]>) for Ordered Resizer, Stats {
    send fn resize(name: Str) {}
}

fn thumbnail(name: Str) [Console, Ordered Resizer] -> Str {
    return name
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let Item::Handler(h) = &module.items[0] else { panic!("handler") };
    assert_eq!(h.of.len(), 2);
    let claims: Vec<Vec<&str>> = h.of_claims.iter().map(|c| c.iter().map(|r| r.name.name.as_str()).collect()).collect();
    assert_eq!(claims, vec![vec!["Ordered"], vec![]]);
    assert!(matches!(&h.of[0], Type::Named { qualifiers, base } if qualifiers.is_empty() && base.name.name == "Resizer"));
    let Type::Named { base: list, .. } = &h.params[0].ty else { panic!("list") };
    let Type::Named { base: handle, .. } = &list.args[0] else { panic!("handle") };
    assert!(matches!(&handle.args[0], Type::Named { qualifiers, base } if qualifiers.len() == 2 && base.name.name == "Resizer"));
    let Item::Fn(f) = &module.items[1] else { panic!("fn") };
    let effects = f.effects.as_ref().expect("effect list");
    assert!(matches!(&effects[0], EffectRef::Effect(r) if r.name.name == "Console"));
    assert!(matches!(&effects[1], EffectRef::Claimed { claims, effect } if claims.len() == 1 && effect.name.name == "Resizer"));
    assert_eq!(effects[1].to_string(), "Ordered Resizer");
}

/// [actor-group] `spawn H(args) on POOL in GROUP`: the `in` clause after the
/// placement, an ordinary expression, optional.
#[test]
fn spawn_in_group_parses() {
    use salvo_syntax::ast::{Expr, Item, Stmt};
    let source = "\
fn main() [spawn] {
    let a = spawn Pinging(\"a\") on p in pings
    let b = spawn Pinging(\"b\") in pings
    let c = spawn Pinging(\"c\") on p
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!("fn") };
    let body = f.body.as_ref().unwrap();
    let spawns: Vec<(bool, bool)> = body
        .stmts
        .iter()
        .map(|s| match s {
            Stmt::Let { value: Expr::Spawn { pool, join, .. }, .. } => (pool.is_some(), join.is_some()),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(spawns, vec![(true, true), (false, true), (true, false)]);
}

/// [handler-init] `init { … }` in a handler body is a parameterless send member
/// held apart from `fns`; `self@Face` parses with a generic face. A state
/// field named `init` is still a field. (A second `init` is a parse error:
/// checker data, `salvo-core/tests/check/syntax/`.)
#[test]
fn init_block_and_self_addr_parse() {
    use salvo_syntax::ast::{Expr, Item, Stmt};
    let source = "\
handler H() for Reg<E> {
    state {
        init: Int = 0
    }
    init {
        let me = self@Reg<E>
    }
    send fn go() {}
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let Item::Handler(h) = &module.items[0] else { panic!("handler") };
    assert_eq!(h.state.len(), 1);
    assert_eq!(h.fns.len(), 1);
    let init = h.init.as_ref().expect("init block");
    assert!(init.is_send && init.params.is_empty() && init.name.name == "init");
    let Stmt::Let { value: Expr::SelfAddr { face, .. }, .. } = &init.body.as_ref().unwrap().stmts[0] else {
        panic!("self@Reg<E>")
    };
    assert_eq!(face.name.name, "Reg");
    assert_eq!(face.args.len(), 1);
}

// [type-literal] A literal is a type: strings, integers (negative too), `L`
// longs and booleans, in a union or alone, and after `is`. (A float is
// refused: checker data, `salvo-core/tests/check/syntax/`.)
#[test]
fn literal_types_parse() {
    use salvo_syntax::ast::{Item, Type, TypeLit};
    let (module, diagnostics) =
        salvo_syntax::parse_module("type T = \"A\" | 3 | -1 | 2L | true | Other Str\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Type(decl) = &module.items[0] else { panic!("a type declaration") };
    let Some(Type::Union { arms, .. }) = &decl.alias else { panic!("a union: {:?}", decl.alias) };
    let lits: Vec<&TypeLit> = arms
        .iter()
        .filter_map(|a| match a {
            Type::Literal { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(
        lits,
        vec![
            &TypeLit::Str("A".into()),
            &TypeLit::Int(3),
            &TypeLit::Int(-1),
            &TypeLit::Long(2),
            &TypeLit::Bool(true)
        ]
    );
    assert_eq!(arms.len(), 6);
    assert!(errors_of("fn f(c: Str) [] -> Bool => c { return c is \"A\" }\n").is_empty());
}

// [union-generic] A `...T` union arm parses to `Type::Spread` wrapping its
// inner bare generic; ordinary arms beside it are unchanged.
#[test]
fn union_arm_spread_parses() {
    use salvo_syntax::ast::{Item, Type};
    let (module, diagnostics) =
        salvo_syntax::parse_module("fn f<T, C>(v: ...T | Box<C>) -> None { return None }\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(decl) = &module.items[0] else { panic!("a fn") };
    let Type::Union { arms, .. } = &decl.params[0].ty else {
        panic!("a union param: {:?}", decl.params[0].ty)
    };
    assert_eq!(arms.len(), 2);
    let Type::Spread { inner, .. } = &arms[0] else {
        panic!("the first arm is a spread: {:?}", arms[0])
    };
    assert!(matches!(**inner, Type::Named { .. }), "the spread wraps a bare name");
    assert!(matches!(arms[1], Type::Named { .. }), "the second arm is ordinary");
}

/// [platform-type] The three kinds parse into one declaration with flags: a
/// plain, a `threadsafe` and a `linear` platform type, each `noremote`. (An
/// alias is refused: checker data, `salvo-core/tests/check/syntax/`.)
#[test]
fn platform_types_parse_in_three_kinds() {
    let source = "export platform type Client\nthreadsafe platform type Parker\n\
                  export linear platform type Cursor canbe Mut\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let flags: Vec<_> = module
        .items
        .iter()
        .map(|item| match item {
            salvo_syntax::ast::Item::Type(t) => (t.platform, t.threadsafe, t.linear, t.noremote, t.exported),
            _ => panic!("expected a type item"),
        })
        .collect();
    assert_eq!(
        flags,
        vec![(true, false, false, true, true), (true, true, false, true, false), (true, false, true, true, true)]
    );
}

/// [struct-lit-condition] A struct literal inside a call's parentheses in a
/// `for` head or `if` condition parses as one; bare, it is still the block.
#[test]
fn a_struct_literal_parses_inside_parentheses_in_a_condition() {
    let source = "fn f() {\n    for n in g(P { x: 1 }) {\n    }\n    if h((P { x: 2 })) {\n    }\n}\n";
    let (_, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
}

/// [struct-lit-shorthand] `P { x, y: e }`: a bare field name after a type
/// name is `x: x`; a bare `{ x }` is a block whose value is `x` [expr-block]
/// (checker data, `salvo-core/tests/check/syntax/`).
#[test]
fn a_struct_literal_field_may_be_written_by_its_name_alone() {
    use salvo_syntax::ast::{Expr, Item, Stmt, StructLitFieldKind};
    let (module, diagnostics) = salvo_syntax::parse_module("fn f() {\n    let p = P { x, y: 2 }\n}\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let stmts = &f.body.as_ref().unwrap().stmts;
    let Stmt::Let { value: Expr::StructLit { fields, .. }, .. } = &stmts[0] else { panic!("{:?}", stmts[0]) };
    assert!(matches!(&fields[0].kind, StructLitFieldKind::Named { name, value: Expr::Ident(v) } if name.name == "x" && v.name == "x"));
}

/// [comptime-fields] `type` is a reserved keyword, but a struct may declare
/// a field named `type` (the carve-out `parse_field_decl` makes for
/// `std.core.comptime`'s `Field.type`) — and once declared, it must be
/// constructible as an ordinary struct-literal field label `type: value`,
/// the same `KwType`-before-`:` lookahead `parse_field_decl` already uses.
/// Regression for a parse error found 2026-10-19 via `lib/std/args/parse.sv`'s
/// `Option { name: "x", type: .Str }`.
#[test]
fn a_struct_literal_field_may_be_named_type() {
    use salvo_syntax::ast::{Expr, Item, Stmt, StructLitFieldKind};
    let source = "struct P {\n    type: Int\n}\n\
                  fn f() {\n    let p = P { type: 1 }\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[1] else { panic!() };
    let stmts = &f.body.as_ref().unwrap().stmts;
    let Stmt::Let { value: Expr::StructLit { fields, .. }, .. } = &stmts[0] else { panic!("{:?}", stmts[0]) };
    assert!(
        matches!(&fields[0].kind, StructLitFieldKind::Named { name, .. } if name.name == "type"),
        "{:?}", fields[0]
    );
}

// --- Terminal `...` scopes [expr-terminal-scope] ---

/// [expr-terminal-scope] A trailing `...` where a body `{` would go makes the rest
/// of the enclosing block the construct's body — for `if`, loops, `try` and
/// `waitfor`. The `if` form takes an optional inline braced `else`.
#[test]
fn terminal_scopes_parse_for_every_body_taking_construct() {
    let source = "\
fn f(x: Str?) {\n\
\x20   if x is Str ...\n\
\x20   g(x)\n\
}\n\
fn h(x: Str?) {\n\
\x20   if x is Str ... else {\n\
\x20       done()\n\
\x20   }\n\
\x20   g(x)\n\
}\n\
fn loops(xs: List<Int>) {\n\
\x20   for n in xs ...\n\
\x20   use_it(n)\n\
}\n\
fn whl(i: Int) {\n\
\x20   while i < 3 ...\n\
\x20   step(i)\n\
}\n";
    let errors = errors_of(source);
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
}

/// [expr-terminal-scope] [comptime-inline] A comptime `[for …]` or `[if …]` takes a
/// terminal `...` body; the `[if]` an inline braced `else`, never `else ...`
/// (checker data, `salvo-core/tests/check/syntax/`).
#[test]
fn comptime_for_and_if_take_terminal_scopes() {
    let ok = errors_of(
        "struct P { a: Int }\n\ncomptime fn f(p: P) [] -> Int => p {\n    [for f in P.fields] {\n        [if f.name is \"a\"] ... else {\n            return 1\n        }\n        g()\n    }\n    [for f in P.fields] ...\n    g()\n}\n",
    );
    assert!(ok.is_empty(), "unexpected errors: {ok:?}");
}

// --- [expr-infix] Unified infix precedence, associativity, and cross-line ---
//
// These lock the single precedence-climbing loop (`parse_binary`) that
// replaced the former tier-per-operator cascade (user decision 2026-10-14).

use salvo_syntax::ast::{BinaryOp, Expr, UnaryOp};

/// The `BinaryOp` of an `Expr::Binary`, or panic.
fn bin(e: &Expr) -> (BinaryOp, &Expr, &Expr) {
    match e {
        Expr::Binary { op, lhs, rhs, .. } => (*op, lhs, rhs),
        other => panic!("expected a Binary, got {other:?}"),
    }
}

/// Parse one expression statement from a function body whose source may span
/// several lines (the lines after the first are indented continuation lines).
fn parse_multiline_expr(src: &str) -> Expr {
    parse_expr_stmt(src)
}

/// `a + b * c` is `a + (b * c)` — multiplicative binds tighter than additive.
#[test]
fn additive_looser_than_multiplicative() {
    let e = parse_expr_stmt("a + b * c");
    let (op, _lhs, rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Add);
    assert_eq!(bin(rhs).0, BinaryOp::Mul);
}

/// `a == b && c == d` is `(a == b) && (c == d)` — `&&` looser than `==`.
#[test]
fn and_looser_than_equality() {
    let e = parse_expr_stmt("a == b && c == d");
    let (op, lhs, rhs) = bin(&e);
    assert_eq!(op, BinaryOp::And);
    assert_eq!(bin(lhs).0, BinaryOp::Eq);
    assert_eq!(bin(rhs).0, BinaryOp::Eq);
}

/// `a || b && c` is `a || (b && c)` — `&&` binds tighter than `||`.
#[test]
fn or_looser_than_and() {
    let e = parse_expr_stmt("a || b && c");
    let (op, _lhs, rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Or);
    assert_eq!(bin(rhs).0, BinaryOp::And);
}

/// Left-associativity of a plain binary: `a - b - c` is `(a - b) - c`.
#[test]
fn subtraction_is_left_associative() {
    let e = parse_expr_stmt("a - b - c");
    let (op, lhs, _rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Sub);
    assert_eq!(bin(lhs).0, BinaryOp::Sub);
}

/// [op-pow] `**` binds tighter than `*` and is right-associative: `a * b ** c`
/// is `a * (b ** c)`, `a ** b ** c` is `a ** (b ** c)`, and `a ** b * c` is
/// `(a ** b) * c`.
#[test]
fn power_is_tighter_than_multiplication_and_right_associative() {
    let e = parse_expr_stmt("a * b ** c");
    let (op, _lhs, rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Mul);
    assert_eq!(bin(rhs).0, BinaryOp::Pow);

    let e = parse_expr_stmt("a ** b ** c");
    let (op, lhs, rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Pow);
    assert!(matches!(lhs, Expr::Ident(_)), "the base is `a`: {lhs:?}");
    assert_eq!(bin(rhs).0, BinaryOp::Pow, "the exponent is `b ** c`");

    let e = parse_expr_stmt("a ** b * c");
    let (op, lhs, _rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Mul);
    assert_eq!(bin(lhs).0, BinaryOp::Pow);
}

/// [op-pow] `**` binds tighter than a prefix operator on its left, and its
/// exponent may be one: `-a ** b` is `-(a ** b)`, `2 ** -1` is `2 ** (-1)`,
/// and `f(x).y ** 2` takes the whole postfix chain as the base.
#[test]
fn power_binds_tighter_than_unary_minus() {
    let e = parse_expr_stmt("-a ** b");
    let Expr::Unary { op: UnaryOp::Neg, operand, .. } = &e else {
        panic!("expected a negation, got {e:?}");
    };
    assert_eq!(bin(operand).0, BinaryOp::Pow);

    let e = parse_expr_stmt("2 ** -1");
    let (op, _lhs, rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Pow);
    assert!(matches!(rhs, Expr::Unary { op: UnaryOp::Neg, .. }), "the exponent is `-1`: {rhs:?}");

    let e = parse_expr_stmt("f(x).y ** 2");
    let (op, lhs, _rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Pow);
    assert!(matches!(lhs, Expr::Field { .. }), "the base is `f(x).y`: {lhs:?}");
}

/// [expr-infix] The pick sits between the pipe and `||` (user decision
/// 2026-11-12): `m ?: 0 > 3` is `m ?: (0 > 3)`, `a && b ?: c` is
/// `(a && b) ?: c`, and `a ?: b + 1` is `a ?: (b + 1)`.
#[test]
fn elvis_binds_looser_than_the_logical_operators() {
    let gt = parse_expr_stmt("m ?: 0 > 3");
    let Expr::Elvis { rhs, .. } = &gt else {
        panic!("expected an elvis, got {gt:?}");
    };
    assert_eq!(bin(rhs).0, BinaryOp::Gt, "elvis right side is `0 > 3`");

    let and = parse_expr_stmt("a && b ?: c");
    let Expr::Elvis { subject, .. } = &and else {
        panic!("expected an elvis, got {and:?}");
    };
    assert_eq!(bin(subject).0, BinaryOp::And, "elvis subject is `a && b`");

    let or = parse_expr_stmt("a ?: b || c");
    let Expr::Elvis { rhs, .. } = &or else {
        panic!("expected an elvis, got {or:?}");
    };
    assert_eq!(bin(rhs).0, BinaryOp::Or, "elvis right side is `b || c`");

    let add = parse_expr_stmt("a ?: b + 1");
    let Expr::Elvis { rhs, .. } = &add else {
        panic!("expected an elvis, got {add:?}");
    };
    assert_eq!(bin(rhs).0, BinaryOp::Add, "elvis right side is `b + 1`");
}

/// Elvis is left-associative: `a ?: b ?: c` is `(a ?: b) ?: c`.
#[test]
fn elvis_is_left_associative() {
    let e = parse_expr_stmt("a ?: b ?: c");
    let Expr::Elvis { subject, .. } = &e else {
        panic!("expected an elvis, got {e:?}");
    };
    assert!(
        matches!(**subject, Expr::Elvis { .. }),
        "the subject of the outer elvis is the inner elvis"
    );
}

/// `x !is Str` is `!(x is Str)` — one `Is` under a `Not`.
#[test]
fn is_not_is_sugar_for_not_is() {
    let e = parse_expr_stmt_lowered("x !is Str");
    let Expr::Unary { op, operand, .. } = &e else {
        panic!("expected a Not, got {e:?}");
    };
    assert_eq!(*op, UnaryOp::Not);
    assert!(matches!(**operand, Expr::Is { .. }));
}

/// The forward elvis wraps across lines, bracketing left: `a ?: b\n ?: c` is
/// `(a ?: b) ?: c`.
#[test]
fn forward_elvis_wraps_across_lines() {
    let e = parse_multiline_expr("a ?: b\n        ?: c");
    let Expr::Elvis { subject, .. } = &e else {
        panic!("expected an elvis, got {e:?}");
    };
    assert!(
        matches!(**subject, Expr::Elvis { .. }),
        "the next-line `?:` brackets the whole chain so far on its left"
    );
}

/// Explicit parentheses group across lines (newlines are ignored inside a
/// group): `(a\n + b\n + c)` is one additive chain even though `+` is
/// otherwise same-line only.
#[test]
fn parentheses_group_across_lines() {
    let e = parse_multiline_expr("(a\n        + b\n        + c)");
    let (op, lhs, _rhs) = bin(&e);
    assert_eq!(op, BinaryOp::Add);
    assert_eq!(bin(lhs).0, BinaryOp::Add, "the whole chain is inside the group");
}

// --- [expr-pipe] The pipe operator `|>` ---

/// `a |> f(_)` parses as a `Pipe` with the call as its right side.
#[test]
fn pipe_parses() {
    let e = parse_expr_stmt("a |> f(_)");
    let Expr::Pipe { lhs, rhs, .. } = &e else {
        panic!("expected a Pipe, got {e:?}");
    };
    assert!(matches!(**lhs, Expr::Ident(_)));
    assert!(matches!(**rhs, Expr::Call { .. }));
}

/// `|>` is left-associative: `a |> f(_) |> g(_)` is `(a |> f(_)) |> g(_)`.
#[test]
fn pipe_is_left_associative() {
    let e = parse_expr_stmt("a |> f(_) |> g(_)");
    let Expr::Pipe { lhs, .. } = &e else {
        panic!("expected a Pipe, got {e:?}");
    };
    assert!(
        matches!(**lhs, Expr::Pipe { .. }),
        "the left side of the outer pipe is the inner pipe"
    );
}

/// `|>` is the loosest infix operator: `a + b |> f(_)` is `(a + b) |> f(_)`,
/// and `a |> f(_) ?: g(_)` is `a |> (f(_) ?: g(_))` (elvis binds tighter).
#[test]
fn pipe_is_loosest() {
    let sum = parse_expr_stmt("a + b |> f(_)");
    let Expr::Pipe { lhs, .. } = &sum else {
        panic!("expected a Pipe, got {sum:?}");
    };
    assert!(
        matches!(**lhs, Expr::Binary { op: BinaryOp::Add, .. }),
        "the whole sum is piped"
    );

    let elv = parse_expr_stmt("a |> f(_) ?: g(_)");
    let Expr::Pipe { rhs, .. } = &elv else {
        panic!("expected a Pipe, got {elv:?}");
    };
    assert!(
        matches!(**rhs, Expr::Elvis { .. }),
        "the tighter elvis is part of the pipe's right side"
    );
}

/// `|>` wraps across a continuation line, bracketing left.
#[test]
fn pipe_wraps_across_lines() {
    let e = parse_multiline_expr("a\n        |> f(_)\n        |> g(_)");
    let Expr::Pipe { lhs, .. } = &e else {
        panic!("expected a Pipe, got {e:?}");
    };
    assert!(
        matches!(**lhs, Expr::Pipe { .. }),
        "each next-line `|>` brackets the whole chain so far on its left"
    );
}

/// `|>` is one token distinct from `|` and `||`.
#[test]
fn pipe_token_is_distinct() {
    use salvo_syntax::token::TokenKind;
    let result = salvo_syntax::lexer::lex("a |> b || c");
    let kinds: Vec<_> = result
        .tokens
        .into_iter()
        .map(|t| t.kind)
        .filter(|k| *k != TokenKind::Eof)
        .collect();
    assert_eq!(
        kinds,
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::PipeGt,
            TokenKind::Ident("b".into()),
            TokenKind::PipePipe,
            TokenKind::Ident("c".into()),
        ]
    );
}

// --- [expr-safe-pipe] The null-safe pipe operator `?>` ---

/// `a ?> f(_)` parses as a `SafePipe` with the call as its right side.
#[test]
fn safe_pipe_parses() {
    let e = parse_expr_stmt("a ?> f(_)");
    let Expr::SafePipe { lhs, rhs, .. } = &e else {
        panic!("expected a SafePipe, got {e:?}");
    };
    assert!(matches!(**lhs, Expr::Ident(_)));
    assert!(matches!(**rhs, Expr::Call { .. }));
}

/// `?>` is left-associative, like `|>`: `a ?> f(_) ?> g(_)` nests left.
#[test]
fn safe_pipe_is_left_associative() {
    let e = parse_expr_stmt("a ?> f(_) ?> g(_)");
    let Expr::SafePipe { lhs, .. } = &e else {
        panic!("expected a SafePipe, got {e:?}");
    };
    assert!(
        matches!(**lhs, Expr::SafePipe { .. }),
        "the left side of the outer safe-pipe is the inner safe-pipe"
    );
}

/// `?>` shares the loosest pipe tier with `|>` and mixes with it,
/// left-associatively: `a |> f(_) ?> g(_)` is `(a |> f(_)) ?> g(_)`.
#[test]
fn safe_pipe_mixes_with_pipe() {
    let e = parse_expr_stmt("a |> f(_) ?> g(_)");
    let Expr::SafePipe { lhs, .. } = &e else {
        panic!("expected a SafePipe, got {e:?}");
    };
    assert!(
        matches!(**lhs, Expr::Pipe { .. }),
        "the whole pipe is the safe-pipe's left side"
    );
}

/// `?>` wraps across a continuation line, bracketing left — like `|>`.
#[test]
fn safe_pipe_wraps_across_lines() {
    let e = parse_multiline_expr("a\n        ?> f(_)\n        ?> g(_)");
    let Expr::SafePipe { lhs, .. } = &e else {
        panic!("expected a SafePipe, got {e:?}");
    };
    assert!(
        matches!(**lhs, Expr::SafePipe { .. }),
        "each next-line `?>` brackets the whole chain so far on its left"
    );
}

/// `?>` is spelled `?` then `>` (two glued tokens, like `?.`), not one lexer
/// token: `a ? b > c` is unaffected.
#[test]
fn safe_pipe_is_question_then_gt() {
    use salvo_syntax::token::TokenKind;
    let result = salvo_syntax::lexer::lex("a ?> b");
    let kinds: Vec<_> = result
        .tokens
        .into_iter()
        .map(|t| t.kind)
        .filter(|k| *k != TokenKind::Eof)
        .collect();
    assert_eq!(
        kinds,
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::Question,
            TokenKind::Gt,
            TokenKind::Ident("b".into()),
        ]
    );
}

// --- [expr-replyto-flat] Flattened `replyto` ---

/// A trailing `replyto k(c)` after a call appends the minted continuation as
/// the call's final argument — the same AST as the nested
/// `send(a, replyto k(c))`, once lowered: the parser keeps it as written
/// [syntax-lowered].
#[test]
fn flattened_replyto_equals_nested() {
    assert!(matches!(parse_expr_stmt("send(a) replyto k(c)"), Expr::Sugar(_)));
    let flat = parse_expr_stmt_lowered("send(a) replyto k(c)");
    let nested = parse_expr_stmt_lowered("send(a, replyto k(c))");
    // Compare the call's argument shapes: both are a Call whose last arg is a
    // ReplyTo targeting `k`.
    let args_of = |e: &Expr| -> Vec<Expr> {
        match e {
            Expr::Call { args, .. } => args.clone(),
            other => panic!("expected a Call, got {other:?}"),
        }
    };
    let fa = args_of(&flat);
    let na = args_of(&nested);
    assert_eq!(fa.len(), 2, "flat call has both args");
    assert_eq!(na.len(), 2, "nested call has both args");
    assert!(
        matches!(fa.last(), Some(Expr::ReplyTo { .. })),
        "the flattened reply is the last argument"
    );
    assert!(matches!(na.last(), Some(Expr::ReplyTo { .. })));
    // The captured member name matches.
    let member = |e: &Expr| match e {
        Expr::ReplyTo { member, .. } => member.name.clone(),
        other => panic!("expected ReplyTo, got {other:?}"),
    };
    assert_eq!(member(fa.last().unwrap()), member(na.last().unwrap()));
}

/// A newline-leading `replyto` brackets the call before it (the flattening
/// cross-line rule), and a chain nests: `a(1)\n replyto b(2)\n replyto c(3)`
/// fills `a`'s slot with `replyto b(…)` whose own slot the next line fills.
#[test]
fn flattened_replyto_wraps_and_chains() {
    let e = parse_expr_stmt_lowered("outer(1)\n        replyto mid(2)\n        replyto inner(3)");
    let Expr::Call { args, .. } = &e else {
        panic!("expected a Call, got {e:?}");
    };
    // `outer`'s last arg is `replyto mid(2, replyto inner(3))` — a ReplyTo
    // whose captures end in another ReplyTo.
    let Some(Expr::ReplyTo { member, captures, .. }) = args.last() else {
        panic!("expected a trailing ReplyTo, got {args:?}");
    };
    assert_eq!(member.name, "mid");
    assert!(
        matches!(captures.last(), Some(Expr::ReplyTo { .. })),
        "the inner replyto fills mid's own reply slot"
    );
}

/// `replyto!` (the gated mint) works in the flattened position too.
#[test]
fn flattened_replyto_keeps_the_gate() {
    let e = parse_expr_stmt_lowered("send(a) replyto! k(c)");
    let Expr::Call { args, .. } = &e else {
        panic!("expected a Call, got {e:?}");
    };
    let Some(Expr::ReplyTo { gated, .. }) = args.last() else {
        panic!("expected a trailing ReplyTo");
    };
    assert!(*gated, "replyto! is gated");
}

// --- [handler-state-infer] Handler state blocks and inferred field types ---

/// A handler's state goes in a `state { … }` block; a field may infer its type
/// (`name = value`) or write it (`name: Type = value`).
#[test]
fn handler_state_block_parses_inferred_and_annotated() {
    let source = "\
effect E { fn get() -> Int }
handler H() for E {
    state {
        seen = Mut Map<Str, Int>()
        sum: Int = 0
    }
    fn get() -> Int { return sum }
}
";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    let salvo_syntax::ast::Item::Handler(h) = module.items.iter().find(|i| matches!(i, salvo_syntax::ast::Item::Handler(_))).unwrap() else {
        panic!("handler");
    };
    assert_eq!(h.state.len(), 2);
    assert!(h.state[0].ty.is_none(), "`seen` has an inferred type");
    assert!(h.state[1].ty.is_some(), "`sum` has a written type");
}

/// `iter fn` state accepts both the written and the inferred form (the
/// inferred form's type is checked later, from the minter's initializer).
#[test]
fn iter_fn_state_accepts_written_and_inferred() {
    for src in [
        "iter fn upto(n: Int) -> Int {\n    state Upto {\n        at: Int = 0\n    }\n    if at >= n { return None }\n    at = at + 1\n    return at\n}\n",
        "iter fn upto(n: Int) -> Int {\n    state Upto2 {\n        at = 0\n    }\n    if at >= n { return None }\n    at = at + 1\n    return at\n}\n",
    ] {
        let (_m, diags) = salvo_syntax::parse_module(src);
        assert!(
            !diags.iter().any(|d| d.is_error()),
            "iter-fn state parses (written and inferred): {diags:?}"
        );
    }
}

/// [fn-type-named] A qualified type-fn call's `<…>` are type *arguments*, so
/// any type stands there: a tuple, a nested generic, an optional (fixed
/// 2026-10-20 — the call shared the declaration's generic-*parameter* reader,
/// and `Mut Set<(Int, Str)>()` fell apart into an unresolved `Mut`).
#[test]
fn a_qualified_type_fn_call_takes_any_type_argument() {
    for (call, key) in [
        ("Mut Set<(Int, Str)>()", "Set"),
        ("Mut List<List<Int>>()", "List"),
        ("Mut List<Int?>()", "List"),
        ("Mut Map<Str, (Int, Str)>()", "Map"),
    ] {
        let src = format!("fn main() -> None {{\n    let s = {call}\n}}\n");
        let (module, diagnostics) = salvo_syntax::parse_module(&src);
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(errors.is_empty(), "`{call}`: {errors:?}");
        let salvo_syntax::ast::Item::Fn(main) = &module.items[0] else { panic!("a fn") };
        let Some(salvo_syntax::ast::Stmt::Let { value, .. }) = main.body.as_ref().and_then(|b| b.stmts.first()) else {
            panic!("a let")
        };
        let Expr::Call { type_callee, type_args, .. } = value else { panic!("`{call}` is a call: {value:?}") };
        assert_eq!(shape(type_callee.as_ref().unwrap()), (vec!["Mut".to_string()], vec![key.to_string()]), "`{call}`");
        assert!(!type_args.is_empty(), "`{call}` keeps its type arguments");
    }
}

/// [struct-field-canbe-mut] A field's `canbe Mut` is written after its type, before a
/// default (user decision 2026-10-20). The old prefix spelling `name: canbe
/// Mut T` is a plain parse error, and only `Mut` may follow `canbe`: checker
/// data, `salvo-core/tests/check/syntax/`.
#[test]
fn a_field_canbe_mut_follows_the_type() {
    let src = "struct S canbe Mut {\n    a: List<Int> canbe Mut,\n    b: Map<Str, Int> canbe Mut = Map<Str, Int>()\n    c: Int\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let Some(salvo_syntax::ast::Item::Struct(s)) = module.items.first() else { panic!("a struct") };
    let flags: Vec<(&str, bool, bool)> =
        s.fields.iter().map(|f| (f.name.name.as_str(), f.canbe_mut, f.default.is_some())).collect();
    assert_eq!(flags, [("a", true, false), ("b", true, true), ("c", false, false)]);
}

/// [type-literal-qualified] Qualifiers may stand before a literal type
/// (`Short "port"`), as before any other type; until 2026-10-20 the
/// qualifier run stopped at the literal and only the alias spelling parsed.
#[test]
fn a_qualifier_may_stand_before_a_literal_type() {
    let src = "type F = Short \"port\" | Short Long 3 | \"host\"\n";
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let Some(salvo_syntax::ast::Item::Type(t)) = module.items.first() else { panic!("a type") };
    let Some(salvo_syntax::ast::Type::Union { arms, .. }) = &t.alias else { panic!("a union: {:?}", t.alias) };
    let quals: Vec<usize> = arms
        .iter()
        .map(|a| match a {
            salvo_syntax::ast::Type::QualifiedGroup { qualifiers, base, .. } => {
                assert!(matches!(base.as_ref(), salvo_syntax::ast::Type::Literal { .. }), "{a:?}");
                qualifiers.len()
            }
            salvo_syntax::ast::Type::Literal { .. } => 0,
            other => panic!("unexpected arm {other:?}"),
        })
        .collect();
    assert_eq!(quals, [1, 2, 0]);
}

/// [comptime-inline] [comptime-fields] A binder's type spliced into a type
/// position is bracketed, `[field.type]` (the CLI design record §13 (B), user decision
/// 2026-10-20): in a `let`, a call's and a type's arguments, as an array's
/// element, after a qualifier, and as a struct literal's head. Each is the ref
/// named `field.type` the expansion substitutes, its span covering the
/// brackets.
#[test]
fn a_binder_type_is_spliced_in_brackets() {
    use salvo_syntax::ast::{Expr, Item, Stmt, Type};
    let source = "comptime fn f<T is Struct>(v: T) [] -> Int => v {\n    \
                  [for field in T.fields] {\n        \
                  let a: [field.type] = v.[field]\n        \
                  let b = take<[field.type]>(a)\n        \
                  let c: List<[field.type]?> = List()\n        \
                  let d: Array<Mut [field.type]> = make()\n        \
                  let e = [field.type] { x: 1 }\n    \
                  }\n    \
                  return 0\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let Stmt::Comp(salvo_syntax::ast::CompStmt::For { body, .. }) = &f.body.as_ref().unwrap().stmts[0] else { panic!() };
    let Stmt::Let { ty: Some(Type::Named { base, .. }), .. } = &body.stmts[0] else { panic!("{:?}", body.stmts[0]) };
    assert_eq!(base.name.name, "field.type");
    assert_eq!(&source[base.span.start as usize..base.span.end as usize], "[field.type]");
    let Stmt::Let { value: Expr::Call { type_args, .. }, .. } = &body.stmts[1] else { panic!("{:?}", body.stmts[1]) };
    assert!(matches!(&type_args[0], Type::Named { base, .. } if base.name.name == "field.type"), "{type_args:?}");
    let Stmt::Let { ty: Some(Type::Array { elem, .. }), .. } = &body.stmts[3] else { panic!("{:?}", body.stmts[3]) };
    assert!(matches!(&**elem, Type::Named { qualifiers, base } if qualifiers[0].name.name == "Mut" && base.name.name == "field.type"), "{elem:?}");
    let Stmt::Let { value: Expr::StructLit { ty: Some(Type::Named { base, .. }), .. }, .. } = &body.stmts[4] else { panic!("{:?}", body.stmts[4]) };
    assert_eq!(base.name.name, "field.type");
}

/// [comptime-default] [comptime-docs] `field.default`, `field.docs` and
/// `T.docs` are tested only for being there: `is None` / `!is None` (any
/// other type after one is an error naming the two forms: checker data,
/// `salvo-core/tests/check/syntax/`).
#[test]
fn a_default_test_compares_with_none_only() {
    let ok = "comptime fn f<T is Struct>(v: T) [] -> Int => v {\n    [for field in T.fields] {\n        [if field.default is None] { }\n        [if field.default !is None] { }\n        [if field.docs is None] { }\n    }\n    [if T.docs !is None] { }\n    return 0\n}\n";
    let (_, diags) = salvo_syntax::parse_module(ok);
    assert!(diags.iter().all(|d| !d.is_error()), "{diags:?}");
}

/// [comptime-qualifier] `comptime qualifier Short(c: Char) for Field`, and the
/// qualifiers written before a field's name and before a declaration — on
/// its line or the line above, ahead of `export` — with the doc comment above
/// them kept as the declaration's.
#[test]
fn comptime_qualifiers_parse_where_they_are_written() {
    use salvo_syntax::ast::Item;
    let source = "comptime qualifier Short(c: Char) for Field\n\n\
                  // Serves.\n\
                  Named(\"srv\")\n\
                  export struct Serve {\n    Short('p') Env(\"PORT\") port: Int = 8080,\n    host: Str\n}\n\n\
                  Named(\"rm\") struct Remove {}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Qualifier(q) = &module.items[0] else { panic!() };
    assert!(q.comptime && !q.has_body);
    let Item::Struct(s) = &module.items[1] else { panic!() };
    assert!(s.exported);
    assert_eq!(s.docs, ["Serves."]);
    assert_eq!(s.annotations.iter().map(|a| a.name.name.as_str()).collect::<Vec<_>>(), ["Named"]);
    let names: Vec<&str> = s.fields[0].annotations.iter().map(|a| a.name.name.as_str()).collect();
    assert_eq!(names, ["Short", "Env"]);
    assert_eq!(s.fields[0].annotations[0].value_args.len(), 1);
    assert!(s.fields[1].annotations.is_empty());
    let Item::Struct(r) = &module.items[2] else { panic!() };
    assert_eq!(r.annotations[0].name.name, "Named");
}

/// [comptime-arm] `[arm.type](value)` is a call whose callee is the splice,
/// named once the expansion knows the arm.
#[test]
fn a_spliced_arm_type_is_a_constructor_call() {
    use salvo_syntax::ast::{Expr, Item, Stmt};
    let source = "comptime fn f<T is Union>(v: T) [] -> T => v {\n    [for arm in T.arms] {\n        let x = [arm.type](1)\n    }\n    return v\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let Stmt::Comp(salvo_syntax::ast::CompStmt::For { body, .. }) = &f.body.as_ref().unwrap().stmts[0] else { panic!() };
    let Stmt::Let { value: Expr::Call { callee, args, .. }, .. } = &body.stmts[0] else { panic!("{:?}", body.stmts[0]) };
    assert!(matches!(&**callee, Expr::Ident(id) if id.name == "arm.type"), "{callee:?}");
    assert_eq!(args.len(), 1);
}

/// [comptime-call] `[to_json@demo(t.[field])]` / `[to_json(x)]`: a comptime
/// call, the whole call in the brackets, carried as a call of one identifier
/// named with its brackets, its selector and `()` — which no splice name can
/// be — whose arguments are ordinary.
#[test]
fn a_comptime_call_is_a_bracketed_call() {
    use salvo_syntax::ast::{Expr, Item, Stmt};
    let source = "comptime fn f<T is Struct>(t: T) [] -> Str {\n    [for field in T.fields] {\n        let a = [to_json@std.demo(t.[field])]\n    }\n    let x: Str = [to_json(t)]\n    return x\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let stmts = &f.body.as_ref().unwrap().stmts;
    let Stmt::Comp(salvo_syntax::ast::CompStmt::For { body, .. }) = &stmts[0] else { panic!() };
    let Stmt::Let { value: Expr::Call { callee, args, .. }, .. } = &body.stmts[0] else { panic!("{:?}", body.stmts[0]) };
    assert!(matches!(&**callee, Expr::Ident(id) if id.name == "[to_json@std.demo()]"), "{callee:?}");
    assert!(matches!(&args[..], [Expr::Field { field, .. }] if field.name == "[field]"), "{args:?}");
    let Stmt::Let { value: Expr::Call { callee, .. }, .. } = &stmts[1] else { panic!("{:?}", stmts[1]) };
    assert!(matches!(&**callee, Expr::Ident(id) if id.name == "[to_json()]"), "{callee:?}");
}

/// [comptime-call] Outside a comptime fn the comptime call is comptime
/// syntax, reported.
#[test]
fn a_comptime_call_outside_a_compfn_is_reported() {
    assert_eq!(ids_of("fn g(p: Int) [] -> Str {\n    return [to_json@demo(p)]\n}\n"), vec!["comptime-inline:outside-compfn"]);
    assert_eq!(ids_of("fn g(p: Int) [] -> Str {\n    return [to_json(p)]\n}\n"), vec!["comptime-inline:outside-compfn"]);
}

/// [comptime-call] [comptime-access] A bracketed name and then arguments is a
/// splice call, never a comptime call: `[f](x)` calls the splice `[f]` (the
/// expansion's to resolve, a binder's local or a test's generated fn), and
/// `[f@m](x)`, a name no binder has, is reported with the new spelling.
#[test]
fn a_bracketed_name_then_arguments_stamps_no_template() {
    use salvo_syntax::ast::{Expr, Item, Stmt};
    let (module, diagnostics) = salvo_syntax::parse_module("comptime fn f<T is Struct>(t: T) [] -> Str {\n    return [to_json](t)\n}\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let Stmt::Expr(Expr::Return { value: Some(v), .. }) = &f.body.as_ref().unwrap().stmts[0] else { panic!() };
    let Expr::Call { callee, .. } = &**v else { panic!("{v:?}") };
    assert!(matches!(&**callee, Expr::Ident(id) if id.name == "[to_json]"), "{callee:?}");
    let (_, diagnostics) = salvo_syntax::parse_module("comptime fn f<T is Struct>(t: T) [] -> Str {\n    return [to_json@demo](t)\n}\n");
    let errors: Vec<_> = diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.iter().map(|d| d.id).collect::<Vec<_>>(), vec![Some("comptime-access:not-a-binder")]);
    assert!(errors[0].message.contains("[to_json@demo(…)]"), "{}", errors[0].message);
}

/// [comptime-kind] `[when field.type.kind]` is the kind dispatch over the
/// binder's type (`via_type`); `[when field.kind]` is carried over the binder
/// itself, which has no kind, for the expansion to report.
#[test]
fn a_kind_dispatch_is_over_a_type() {
    use salvo_syntax::ast::{CompStmt, Item, Stmt};
    let arms = "{ is Struct {} is Union {} is Tuple {} is FnType {} is Opaque {} }";
    for (head, via_type) in [("field.type.kind", true), ("field.kind", false)] {
        let source = format!("comptime fn f<T is Struct>(t: T) [] -> Int {{\n    [for field in T.fields] {{\n        [when {head}] {arms}\n    }}\n    return 0\n}}\n");
        let (module, diagnostics) = salvo_syntax::parse_module(&source);
        assert!(diagnostics.iter().all(|d| !d.is_error()), "{head}: {diagnostics:?}");
        let Item::Fn(f) = &module.items[0] else { panic!() };
        let Stmt::Comp(CompStmt::For { body, .. }) = &f.body.as_ref().unwrap().stmts[0] else { panic!() };
        let Stmt::Comp(CompStmt::WhenKind { ty, arms, .. }) = &body.stmts[0] else { panic!("{head}: {:?}", body.stmts[0]) };
        assert_eq!((ty.root.name.as_str(), ty.via_type, arms.len()), ("field", via_type, 5), "{head}");
    }
}

/// [is-union] `s is "json" | "text"` is the disjunction of the tests over the
/// same place (`!is` negates the whole). A binding, or a subject that is not
/// a place, is refused, since the subject is read once per test: checker
/// data, `salvo-core/tests/check/syntax/`.
#[test]
fn a_union_is_is_a_disjunction_of_tests() {
    use salvo_syntax::ast::{BinaryOp, Expr, Item, Stmt, UnaryOp};
    let (module, diagnostics) = common::lowered("fn f(s: Str) {\n    let a = s is \"json\" | \"text\"\n    let b = s !is Int | Str\n}\n");
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let stmts = &f.body.as_ref().unwrap().stmts;
    let Stmt::Let { value: Expr::Binary { op: BinaryOp::Or, lhs, rhs, .. }, .. } = &stmts[0] else { panic!("{:?}", stmts[0]) };
    assert!(matches!(&**lhs, Expr::Is { .. }) && matches!(&**rhs, Expr::Is { .. }));
    let Stmt::Let { value: Expr::Unary { op: UnaryOp::Not, operand, .. }, .. } = &stmts[1] else { panic!("{:?}", stmts[1]) };
    assert!(matches!(&**operand, Expr::Binary { op: BinaryOp::Or, .. }));
}

/// [union-literal-binder] `s is "a" | "b" t` is the disjunction of the tests and the base type's test
/// that binds, and the printer writes the binder after the last test.
#[test]
fn a_literal_binder_follows_the_last_of_several_tests() {
    use salvo_syntax::ast::{BinaryOp, Expr, Item, Stmt};
    let source = "fn f(s: Str) {\n    let a = s is \"a\" | \"b\" t\n}\n";
    let (module, diagnostics) = common::lowered(source);
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let Stmt::Let { value: Expr::Binary { op: BinaryOp::And, lhs, rhs, .. }, .. } = &f.body.as_ref().unwrap().stmts[0] else { panic!() };
    assert!(matches!(&**lhs, Expr::Binary { op: BinaryOp::Or, .. }));
    assert!(matches!(&**rhs, Expr::Is { binding: Some(b), check, .. } if b.name == "t" && check[0].name.name == "Str"));
    let (written, diags) = salvo_syntax::parse_module(source);
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(salvo_syntax::print::print_module(&written).text, source);
}

// [expr-as-qual] [syntax-lowered] `as!` and `as?` are kept as written, and
// lowered before resolution to the constructs they stand for: an `if` around a
// `let` and an `assert!`, or around an `is` test.
#[test]
fn as_bang_and_as_question_are_sugar_for_a_test() {
    use salvo_syntax::ast::{Expr, Item, Stmt, Sugar};
    let source = "fn f() {\n    let a = 36 as! Positive\n    let b = 36 as? Positive\n}\n";
    let (written, diags) = salvo_syntax::parse_module(source);
    assert!(diags.is_empty(), "{diags:?}");
    let Item::Fn(f) = &written.items[0] else { panic!() };
    let traps: Vec<bool> = f.body.as_ref().unwrap().stmts.iter().map(|s| match s {
        Stmt::Let { value: Expr::Sugar(sugar), .. } => match sugar.as_ref() {
            Sugar::AsQual { trap, .. } => *trap,
            other => panic!("{other:?}"),
        },
        other => panic!("as written: {other:?}"),
    }).collect();
    assert_eq!(traps, [true, false]);
    let (module, diags) = common::lowered(source);
    assert!(diags.is_empty(), "{diags:?}");
    let Item::Fn(f) = &module.items[0] else { panic!() };
    let body = f.body.as_ref().unwrap();
    let value = |i: usize| match &body.stmts[i] {
        Stmt::Let { value, .. } => value.clone(),
        other => panic!("{other:?}"),
    };
    let Expr::If { branches, else_block, .. } = value(0) else { panic!("as! is an if") };
    assert!(matches!(branches[0].0, Expr::Bool { value: true, .. }));
    assert!(matches!(branches[0].1.stmts[1], Stmt::Expr(Expr::Assert { .. })));
    assert!(matches!(else_block.unwrap().stmts[0], Stmt::Expr(Expr::Unreachable { .. })));
    let Expr::If { branches, .. } = value(1) else { panic!("as? is an if") };
    assert!(matches!(&branches[0].0, Expr::Is { binding: Some(_), .. }));
    // A name after the qualifier is refused: nothing is named.
    let (_, diags) = salvo_syntax::parse_module("fn f() {\n    let a = 36 as! Positive p\n}\n");
    assert!(diags.iter().any(|d| d.id == Some("expr-as-qual:binding")), "{diags:?}");
}

// [comptime-list-for] A head that fills a list is `[...for`; the plain `[for`
// there is refused naming it, and `{ [for` opens a block of statements.
#[test]
fn a_list_for_head_is_spelled_with_a_spread() {
    let ok = salvo_syntax::parse_module("comptime fn f<T is Struct>(t: T) -> Int {\n    g([...for p in T.fields] { [p] })\n    return T { [...for f in T.fields] { [f]: 1 } }\n}\n");
    assert!(ok.1.is_empty(), "{:?}", ok.1);
    let plain_arg = salvo_syntax::parse_module("comptime fn f<T is Struct>(t: T) -> Int {\n    return g([for p in T.fields] { [p] })\n}\n");
    assert!(plain_arg.1.iter().any(|d| d.id == Some("comptime-list-for:needs-spread")), "{:?}", plain_arg.1);
    let plain_entry = salvo_syntax::parse_module("comptime fn f<T is Struct>(t: T) -> Int {\n    return T { a: 1, [for f in T.fields] { [f]: 1 } }\n}\n");
    assert!(plain_entry.1.iter().any(|d| d.id == Some("comptime-list-for:needs-spread")), "{:?}", plain_entry.1);
    // A statement head after `{` is a block, not a literal.
    let block = salvo_syntax::parse_module("comptime fn f<T is Struct>(t: T) -> Int {\n    let g = () -> { [for p in T.fields] { h() }\n        return 1 }\n    return 0\n}\n");
    assert!(block.1.iter().all(|d| d.id != Some("comptime-list-for:needs-spread")), "{:?}", block.1);
}

// [proj-type] [proj-root-slot] A root that may be one of several places
// names them with `|`: a projection's roots (a slot beside a place too),
// and a struct root, a union of the places' names, beside the struct's
// other roots. A comma between a projection's roots is refused.
#[test]
fn one_of_roots_are_separated_by_a_bar() {
    use salvo_syntax::ast::{Item, Type};
    let src = "fn f<T>(xs: Mut List<T in ?r>, squad: List<T>, t: Str, s: Str) -> T in (?r | squad) {\n    let p: Pair<Int, Int>(t | s, s) = make()\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let Some(Item::Fn(f)) = module.items.first() else { panic!("a fn") };
    let Some(Type::Named { qualifiers, .. }) = &f.return_type else { panic!("a named result") };
    let roots: Vec<&str> = qualifiers[0].from.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(roots, vec![format!("{}r", salvo_syntax::roots::SLOT_PREFIX).as_str(), "squad"]);
    let printed = salvo_syntax::fmt::format(src).expect("formats");
    assert!(printed.contains("-> T in (?r | squad)"), "{printed}");
    assert!(printed.contains("Pair<Int, Int>(t | s, s)"), "{printed}");
    let (_, diagnostics) = salvo_syntax::parse_module("fn f(xs: List<Str>, ys: List<Str>) -> (Str in (xs, ys))? {}\n");
    assert_eq!(diagnostics.iter().map(|d| d.id).collect::<Vec<_>>(), vec![Some("proj-type:roots-comma")]);
    for root in ["t | ?r", "?r | t", "t | None", "t, None | t"] {
        let (_, diagnostics) = salvo_syntax::parse_module(&format!("fn f(t: Str) -> None {{\n    let p: Two({root}) = make()\n}}\n"));
        assert!(diagnostics.iter().any(|d| d.id == Some("proj-root-slot:one-of-not-a-place")), "{root}: {diagnostics:?}");
    }
}

/// [diag-parse-scope] A declaration the parser cannot build is recorded with
/// the text recovery skipped and the names declared there, the last segment
/// of a dotted one; the declarations around it parse as usual.
#[test]
fn a_dropped_declaration_records_its_names() {
    let source = "fn before() {\n}\n\nstruct P {\n    y: = 3,\n}\n\nfn Json.to_str(j: Int -> Str {\n}\n\nfn after() {\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert!(diagnostics.iter().any(|d| d.is_error()));
    let names: Vec<&str> = module.dropped.iter().flat_map(|d| d.names.iter().map(String::as_str)).collect();
    assert_eq!(names, ["P", "to_str"], "{:?}", module.dropped);
    let p = &module.dropped[0];
    assert_eq!(&source[p.span.start as usize..p.span.start as usize + 8], "struct P");
    let kept: Vec<String> = module
        .items
        .iter()
        .filter_map(|i| match i {
            salvo_syntax::ast::Item::Fn(f) => Some(f.name.name.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(kept, ["before", "after"]);
}

/// [diag-parse-scope] A struct that does not parse is skipped to its closing
/// brace: an attached fn after the broken field is not read as a top-level
/// fn, and the brace is no stray item of its own.
#[test]
fn a_dropped_struct_keeps_its_members() {
    let source = "struct P {\n    x: = 1,\n\n    fn get(p: P) -> Int {\n        return p.x\n    }\n}\n\nfn after() {\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(source);
    assert_eq!(diagnostics.iter().filter(|d| d.is_error()).count(), 1, "{diagnostics:?}");
    assert_eq!(module.items.len(), 1);
    assert!(matches!(&module.items[0], salvo_syntax::ast::Item::Fn(f) if f.name.name == "after"));
    assert_eq!(module.dropped.len(), 1);
    assert_eq!(module.dropped[0].names, ["P", "get"]);
    assert!(!module.dropped[0].import);
}

/// [diag-parse-scope] Recovery from a broken declaration ends at the brace
/// closing it, or, with that brace missing, before the next declaration
/// written at the start of a line: an unclosed struct does not swallow the
/// declarations after it, a broken one last in a namespace leaves the
/// namespace's `}` to it, and the next declaration keeps its modifiers.
#[test]
fn recovery_from_a_broken_declaration_ends_at_its_own_close() {
    let fn_names = |module: &salvo_syntax::ast::Module| -> Vec<String> {
        module
            .items
            .iter()
            .filter_map(|i| match i {
                salvo_syntax::ast::Item::Fn(f) => Some(format!("{}{}", if f.exported { "export " } else { "" }, f.name.name)),
                salvo_syntax::ast::Item::Struct(s) => Some(format!("struct {}", s.name.name)),
                _ => None,
            })
            .collect()
    };
    let errors = |d: &[salvo_syntax::Diagnostic]| d.iter().filter(|d| d.is_error()).count();
    let unclosed = "struct P {\n    x: Int,\n\nstruct Q {\n    y: Int\n}\n\nfn typed() {\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(unclosed);
    assert_eq!(errors(&diagnostics), 1, "{diagnostics:?}");
    assert_eq!(fn_names(&module), ["struct Q", "typed"]);
    assert_eq!(module.dropped[0].names, ["P"]);

    let modifiers = "struct P {\n    x: = 1,\n}\nexport fn g() {\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(modifiers);
    assert_eq!(errors(&diagnostics), 1, "{diagnostics:?}");
    assert_eq!(fn_names(&module), ["export g"]);

    let nested = "namespace N {\n    fn a() {\n    }\n\n    struct P {\n        x: = 1,\n    }\n}\n\nfn after() {\n}\n";
    let (module, diagnostics) = salvo_syntax::parse_module(nested);
    assert_eq!(errors(&diagnostics), 1, "{diagnostics:?}");
    assert!(fn_names(&module).contains(&"after".to_string()), "{:?}", fn_names(&module));
}

// --- Named-union syntax [union-decl] [union-row] [literal-qualified] [union-tag-apply] ---

fn type_decl_of(src: &str) -> (salvo_syntax::ast::TypeDecl, Vec<salvo_syntax::Diagnostic>) {
    let (module, diagnostics) = salvo_syntax::parse_module(src);
    let Some(salvo_syntax::ast::Item::Type(t)) = module.items.into_iter().next() else { panic!("expected a type in `{src}`") };
    (t, diagnostics)
}

fn error_diags(diagnostics: &[salvo_syntax::Diagnostic]) -> Vec<&salvo_syntax::Diagnostic> {
    diagnostics.iter().filter(|d| d.is_error()).collect()
}

/// [union-decl] [union-marked-order] An arm after a `?|` is a `Marked` node,
/// on a tag over a type variable (`?| Err E`), a unit tag, and a tag over a row.
#[test]
fn named_union_marked_arms() {
    use salvo_syntax::ast::Type;
    let (t, diagnostics) = type_decl_of("type Result<T, E> = Ok T ?| Err E\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let Some(Type::Union { arms, .. }) = &t.alias else { panic!("{:?}", t.alias) };
    assert!(matches!(&arms[0], Type::Named { .. }));
    let Type::Marked { inner, .. } = &arms[1] else { panic!("{:?}", arms[1]) };
    assert_eq!(inner.to_string(), "Err E");

    let (t, diagnostics) = type_decl_of("type Option<T> = Some T ?| None\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let Some(Type::Union { arms, .. }) = &t.alias else { panic!() };
    assert!(matches!(&arms[1], Type::Marked { inner, .. } if inner.to_string() == "None"));

    let (t, diagnostics) = type_decl_of("type Read<T, ...E> = Ok T ?| End ?| Err ...E\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let Some(Type::Union { arms, .. }) = &t.alias else { panic!() };
    assert_eq!(arms.iter().filter(|a| matches!(a, Type::Marked { .. })).count(), 2);
    let Type::Marked { inner, .. } = &arms[2] else { panic!() };
    let Type::QualifiedGroup { qualifiers, base, .. } = &**inner else { panic!("{inner:?}") };
    assert_eq!(qualifiers[0].name.name, "Err");
    assert!(matches!(&**base, Type::Spread { .. }));
}

/// [union-decl-lines] A `type` declaration's arm list continues on lines that begin with `|` or
/// `?|`; a `|` ending a line, or beginning one anywhere else, is still refused.
#[test]
fn a_declaration_arm_list_continues_on_bar_lines() {
    use salvo_syntax::ast::Type;
    let (t, diagnostics) = type_decl_of("type Result<T, ...E> = Ok T\n    | Err ...E\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let Some(Type::Union { arms, .. }) = &t.alias else { panic!("{:?}", t.alias) };
    assert_eq!(arms.len(), 2);

    let (t, diagnostics) = type_decl_of("type Read<T, ...E> = Ok T\n  ?| End\n  ?| Err ...E\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let Some(Type::Union { arms, .. }) = &t.alias else { panic!("{:?}", t.alias) };
    assert_eq!(arms.iter().filter(|a| matches!(a, Type::Marked { .. })).count(), 2);

    let (_, diagnostics) = type_decl_of("type Trailing = Int |\n    Str\n");
    assert_eq!(error_diags(&diagnostics).len(), 1, "{diagnostics:?}");
    let (module, diagnostics) = salvo_syntax::parse_module("fn f() -> Int\n    | Str {\n    return 1\n}\n");
    assert_eq!(error_diags(&diagnostics).len(), 1, "{diagnostics:?} {}", module.items.len());
}

/// [union-row] A row parameter is the last parameter of a `type`, an `effect`
/// and a `fn`, kept in `generics` too, and is refused elsewhere, after another
/// row and before a parameter.
#[test]
fn named_union_row_params() {
    let (t, diagnostics) = type_decl_of("type Result<T, ...E> = Ok T ?| Err ...E\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    assert_eq!(t.row.as_ref().map(|r| r.name.as_str()), Some("E"));
    assert_eq!(t.generics.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["T", "E"]);

    let (module, diagnostics) = salvo_syntax::parse_module("effect Throw<...M> {\n    fn throw(message: ...M) -> Never => !message\n}\n\nfn f<T, ...E>(x: T) -> T {\n    return x\n}\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let salvo_syntax::ast::Item::Effect(e) = &module.items[0] else { panic!() };
    assert_eq!(e.row.as_ref().map(|r| r.name.as_str()), Some("M"));
    let salvo_syntax::ast::Item::Fn(f) = &module.items[1] else { panic!() };
    assert_eq!(f.row.as_ref().map(|r| r.name.as_str()), Some("E"));
    assert_eq!(f.generics.len(), 2);

    // [union-row] R2: last, and at most one.
    let first = error_diags(&salvo_syntax::parse_module("type R<...E, T> = Ok T\n").1).iter().map(|d| d.id.unwrap_or("").to_string()).collect::<Vec<_>>();
    assert_eq!(first, ["union-row:param-position"]);
    let two = error_diags(&salvo_syntax::parse_module("type R<T, ...E, ...F> = Ok T\n").1).iter().map(|d| d.id.unwrap_or("").to_string()).collect::<Vec<_>>();
    assert_eq!(two, ["union-row:param-position"]);
    // A declaration that takes none.
    let (module, diagnostics) = salvo_syntax::parse_module("struct S<T, ...E> {\n    x: T\n}\n");
    let ids = error_diags(&diagnostics).iter().map(|d| d.id.unwrap_or("").to_string()).collect::<Vec<_>>();
    assert_eq!(ids, ["union-row:param-misplaced"], "{module:?}");
}

/// [union-row] `...E` is a type argument, an arm and the argument list may be
/// empty (`Result<Int>`, `Throw<>`).
#[test]
fn named_union_row_args() {
    use salvo_syntax::ast::Type;
    let ty = salvo_syntax::parse_type("Result<U, ...E>").expect("parses");
    let Type::Named { base, .. } = &ty else { panic!() };
    assert_eq!(base.args.len(), 2);
    assert!(matches!(&base.args[1], Type::Spread { .. }));
    assert_eq!(ty.to_string(), "Result<U, ...E>");

    let ty = salvo_syntax::parse_type("...E | Timeout").expect("parses");
    let Type::Union { arms, .. } = &ty else { panic!() };
    assert!(matches!(&arms[0], Type::Spread { .. }));

    let ty = salvo_syntax::parse_type("Result<Int>").expect("parses");
    let Type::Named { base, .. } = &ty else { panic!() };
    assert_eq!(base.args.len(), 1);

    let (module, diagnostics) = salvo_syntax::parse_module("fn quiet() [Throw<>] -> Result<Int> {\n    return Ok 1\n}\n");
    assert!(error_diags(&diagnostics).is_empty(), "{diagnostics:?}");
    let salvo_syntax::ast::Item::Fn(f) = &module.items[0] else { panic!() };
    let effects = f.effects.as_ref().unwrap();
    let salvo_syntax::ast::EffectRef::Effect(throw) = &effects[0] else { panic!("{:?}", effects[0]) };
    assert_eq!(throw.name.name, "Throw");
    assert!(throw.args.is_empty());
}

/// [literal-qualified] `Method."GET"` is one node as a type and as a value;
/// a spaced dot is not one.
#[test]
fn qualified_literal_type_and_value() {
    use salvo_syntax::ast::{Expr, Type, TypeLit};
    let ty = salvo_syntax::parse_type("Method.\"GET\"").expect("parses");
    let Type::QualifiedLiteral { qualifier, value, .. } = &ty else { panic!("{ty:?}") };
    assert_eq!(qualifier.name, "Method");
    assert_eq!(*value, TypeLit::Str("GET".to_string()));
    let ty = salvo_syntax::parse_type("Method.\"GET\" | \"POST\"").expect("parses");
    let Type::Union { arms, .. } = &ty else { panic!() };
    assert!(matches!(&arms[0], Type::QualifiedLiteral { .. }) && matches!(&arms[1], Type::Literal { .. }));
    let ty = salvo_syntax::parse_type("Code.3").expect("parses");
    assert!(matches!(&ty, Type::QualifiedLiteral { value: TypeLit::Int(3), .. }));

    // A spaced dot is no qualified literal, and a dotted name is as it was.
    assert!(!matches!(salvo_syntax::parse_type("Method . \"GET\""), Some(Type::QualifiedLiteral { .. })));
    assert!(matches!(parse_expr_stmt("Foo.bar"), Expr::Field { .. }), "{:?}", parse_expr_stmt("Foo.bar"));
    assert_eq!(salvo_syntax::parse_type("Throw<>").expect("parses").to_string(), "Throw");
    let Expr::QualifiedLiteral { qualifier, value, .. } = parse_expr_stmt("Method.\"GET\"") else { panic!() };
    assert_eq!((qualifier.name.as_str(), value), ("Method", TypeLit::Str("GET".to_string())));
}

/// [union-tag-apply] `.Ok 3` applies a tag with the dot kept; `.S` and `.S { x: 1 }` stay
/// what they were.
#[test]
fn leading_dot_tag_application() {
    use salvo_syntax::ast::Expr;
    let Expr::Tag { tag, payload, dot, .. } = parse_expr_stmt(".Ok 3") else { panic!() };
    assert!(dot);
    assert_eq!(tag.name, "Ok");
    assert!(matches!(*payload, Expr::Int { value: 3, .. }));
    let Expr::Tag { dot, payload, .. } = parse_expr_stmt("Ok 3") else { panic!() };
    assert!(!dot && matches!(*payload, Expr::Int { .. }));
    let Expr::Tag { tag, payload, dot: true, .. } = parse_expr_stmt(".Ok .Err x") else { panic!() };
    assert_eq!(tag.name, "Ok");
    assert!(matches!(*payload, Expr::Tag { dot: true, .. }));
    assert!(matches!(parse_expr_stmt(".S"), Expr::StructLit { .. }));
    assert!(matches!(parse_expr_stmt(".S { x: 1 }"), Expr::StructLit { .. }));
}

/// [union-tag-apply] `Result.Ok 3` and `Number.Int 3` are a tag qualified with its union, applied
/// to what follows; `Good .Ok 3` (a space before the dot) is `Good` over the leading-dot tag.
#[test]
fn qualified_tag_application() {
    use salvo_syntax::ast::Expr;
    let Expr::Tag { tag, payload, dot, .. } = parse_expr_stmt("Result.Ok 3") else { panic!() };
    assert!(!dot);
    assert_eq!(tag.name, "Result.Ok");
    assert!(matches!(*payload, Expr::Int { value: 3, .. }));
    let Expr::Tag { tag, payload, .. } = parse_expr_stmt("Number.Int x") else { panic!() };
    assert_eq!(tag.name, "Number.Int");
    assert!(matches!(*payload, Expr::Ident(_)));
    let Expr::Tag { tag, payload, dot: false, .. } = parse_expr_stmt("Good .Ok 3") else { panic!() };
    assert_eq!(tag.name, "Good");
    assert!(matches!(*payload, Expr::Tag { dot: true, .. }));
    assert!(!matches!(parse_expr_stmt("Result.Ok - 3"), Expr::Tag { .. }));
}

/// [union-marked-order] `?|` marks an arm of a declaration's union only. Its glue rule
/// is the declaration's own arm list: a `?` touching the `|` after it separates a marked
/// arm, wherever the `?` stands against the arm before it.
#[test]
fn marked_arm_separator() {
    use salvo_syntax::ast::Type;
    let ids = |src: &str| -> Vec<String> { error_diags(&salvo_syntax::parse_module(src).1).iter().map(|d| d.id.unwrap_or("").to_string()).collect() };
    let arms_of = |src: &str| -> Vec<(String, bool)> {
        let (t, diagnostics) = type_decl_of(src);
        assert!(error_diags(&diagnostics).is_empty(), "{src}: {diagnostics:?}");
        let Some(Type::Union { arms, .. }) = &t.alias else { panic!("{src}: {:?}", t.alias) };
        arms.iter().map(|a| match a { Type::Marked { inner, .. } => (inner.to_string(), true), other => (other.to_string(), false) }).collect()
    };
    let arm = |text: &str, marked: bool| (text.to_string(), marked);
    // `Int? | B`: an optional payload, then an unmarked arm.
    assert_eq!(arms_of("type U = A Int? | B\n"), [arm("A Int?", false), arm("B", false)]);
    // `Int?| B`: the `?` touches the bar, so it is the separator.
    assert_eq!(arms_of("type U = A Int?| B\n"), [arm("A Int", false), arm("B", true)]);
    assert_eq!(arms_of("type U = A Int ?| B\n"), [arm("A Int", false), arm("B", true)]);
    assert_eq!(arms_of("type U = A Int ?|B\n"), [arm("A Int", false), arm("B", true)]);
    // An optional payload, then a marked arm.
    assert_eq!(arms_of("type Held = Held Int? ?| Empty\n"), [arm("Held Int?", false), arm("Empty", true)]);
    assert_eq!(arms_of("type U = A Int?? ?| B\n"), [arm("A Int??", false), arm("B", true)]);
    // Several marked arms, and a row arm.
    assert_eq!(arms_of("type R<T, ...E> = Ok T ?| End ?| Err ...E\n").iter().filter(|a| a.1).count(), 2);
    // Multi-line, continued with `|` or `?|`.
    assert_eq!(arms_of("type U = (\n    A Int\n    | B Str\n    ?| C Bool\n    ?| D\n)\n"), [arm("A Int", false), arm("B Str", false), arm("C Bool", true), arm("D", true)]);
    // A generic argument list's comma inside a parenthesised arm list is no tuple's.
    assert_eq!(arms_of("type R = (\n    Ok Map<Str, Int>\n    ?| Err Str\n)\n"), [arm("Ok Map<Str, Int>", false), arm("Err Str", true)]);
    assert_eq!(arms_of("type R = (\n    Ok Map<Str, List<Int>>\n    | Pair (Int, Str)\n    ?| Err Str\n) : Eq<self> by auto/\n"), [arm("Ok Map<Str, List<Int>>", false), arm("Pair ((Int, Str))", false), arm("Err Str", true)]);
    // The glue rule holds in a declaration's arm list only: a nested type reads `?|` as `?` then `|`.
    assert_eq!(arms_of("type U = A List<Int?|Str> ?| B\n"), [arm("A List<Int? | Str>", false), arm("B", true)]);
    assert!(ids("type U = A (Int?|Str)\n").is_empty());
    assert!(ids("type U = A (Int ?| Str)\n").is_empty());
    assert!(ids("fn f(x: Int?|Str) -> Int {\n    return 1\n}\n").is_empty());
    assert!(ids("type R = Ok List<Int?|Str>\n").is_empty());

    // A parenthesised alias that is no arm list reads `?|` as `?` then `|`.
    for src in ["type Cb = (Int?|Str, Int) -> Int\n", "type Tup = (Int?|Str, Int)\n", "type G = (Int?|Str) | Bool\n", "type G = (Int?|Str)?\n", "type T = (Map<Str, Int>?|Str, Int)\n"] {
        let (module, diagnostics) = salvo_syntax::parse_module(src);
        assert!(error_diags(&diagnostics).is_empty(), "{src}: {diagnostics:?}");
        let Some(salvo_syntax::ast::Item::Type(t)) = module.items.into_iter().next() else { panic!() };
        assert!(!format!("{:?}", t.alias).contains("Marked"), "{src} marks an arm");
    }

    // Every `?|` arm comes after all the `|` arms.
    assert_eq!(ids("type U = A Int ?| B | C\n"), ["union-decl:marked-order"]);
    assert_eq!(ids("type U = A ?| B | C ?| D | E\n"), ["union-decl:marked-order", "union-decl:marked-order"]);
    // The first arm is never marked, and a prefix `?` on an arm is a plain parse error.
    for src in ["type U = ?A\n", "type U = ?A Int | B\n", "type U = ?A Int | ?B Str\n", "type U = A | ?B\n", "type U = A | ??B\n", "type U = ?| A\n"] {
        let errors = error_diags(&salvo_syntax::parse_module(src).1).len();
        assert!(errors > 0, "`{src}` parses");
    }
    // A `?` prefix on a type outside a declaration is no marked arm either.
    assert!(salvo_syntax::parse_type("?Err E").is_none());
    assert!(!ids("fn f(x: ?Err Int) -> Int {\n    return 1\n}\n").is_empty());
}

// --- Module paths [path-slash] ---

/// [path-slash] The `/` forms parse to the tree the `@` forms have, so the
/// checker reads one thing.
#[test]
fn a_module_path_parses_to_the_selector_tree() {
    use salvo_syntax::ast::Expr;
    let Expr::Call { callee, .. } = parse_expr_stmt("seq/map(xs, f)") else { panic!("not a call") };
    let Expr::Scoped { base: None, name, module, .. } = *callee else { panic!("not a selector") };
    assert_eq!((name.name.as_str(), module.iter().map(|m| m.name.as_str()).collect::<Vec<_>>()), ("map", vec!["seq"]));
    let Expr::Call { callee, .. } = parse_expr_stmt("xs.(core/list/size)()") else { panic!("not a call") };
    let Expr::Scoped { base: Some(_), name, module, .. } = *callee else { panic!("not a receiver selector") };
    assert_eq!((name.name.as_str(), module.iter().map(|m| m.name.as_str()).collect::<Vec<_>>()), ("size", vec!["core", "list"]));
    let Expr::Scoped { name, module, .. } = parse_expr_stmt("/Person.cmp") else { panic!("not an own name") };
    assert_eq!((name.name.as_str(), module[0].name.as_str()), ("Person.cmp", "/"));
    let Expr::Scoped { name, module, .. } = parse_expr_stmt("shop/Person.cmp") else { panic!("not a path") };
    assert_eq!((name.name.as_str(), module[0].name.as_str()), ("Person.cmp", "shop"));
    assert!(matches!(parse_expr_stmt("a / b"), Expr::Binary { .. }));
}

/// [name-recv-qual] An uppercase head inside `.( … )` is the qualified
/// call; the field tuple is untouched; a lowercase name before an argument
/// list is refused.
#[test]
fn a_parenthesized_receiver_form_is_a_qualified_call() {
    use salvo_syntax::ast::{Expr, Sugar};
    let Expr::Sugar(s) = parse_expr_stmt("h.(Net.close)(1)") else { panic!("not sugar") };
    assert!(matches!(*s, Sugar::RecvCall { .. }));
    let Expr::Call { callee, args, .. } = parse_expr_stmt_lowered("xs.(List.get)(i)") else { panic!("not a call") };
    assert!(matches!(*callee, Expr::Field { .. }));
    assert_eq!(args.len(), 2, "the receiver is the first argument");
    assert!(ids_of("fn f(p: Mut P) -> None {\n    p.(a, b) = (1, 2)\n}\n").is_empty());
    assert_eq!(ids_of("fn f(p: P) -> Int {\n    return p.(f)(3)\n}\n"), ["path-slash:recv-lowercase"]);
    assert_eq!(ids_of("fn f(p: P) -> Int {\n    return p.(Net)()\n}\n"), ["path-slash:recv-no-function"]);
    assert_eq!(ids_of("fn f(p: P) -> Int {\n    return p.(Net.close)\n}\n"), ["path-slash:recv-no-args"]);
}

/// [path-slash] `a /b` is no division and no name; `p.x/n` reads a path
/// after a dot; a trailing `/` names a module where a value stands.
#[test]
fn the_slash_spacing_errors() {
    assert_eq!(ids_of("fn f(a: Int, b: Int) -> Int {\n    return a /b\n}\n"), ["path-slash:space-before-only"]);
    assert_eq!(ids_of("fn f(p: P, n: Int) -> Int {\n    return p.x/n\n}\n"), ["path-slash:after-dot"]);
    assert_eq!(ids_of("fn f() -> Int {\n    return core/list/\n}\n"), ["path-slash:trailing-not-a-name"]);
    assert_eq!(ids_of("fn f() -> Int {\n    return /\n}\n"), ["path-slash:own-no-name"]);
    assert!(ids_of("fn f(a: Int, b: Int) -> Int {\n    return a / b + a/2 + (a)/b + a/(b)\n}\n").is_empty());
}

/// [ctor-sugar] A type-call's callee as names: its qualifiers, then its owner path.
fn shape(c: &salvo_syntax::ast::TypeCallee) -> (Vec<String>, Vec<String>) {
    (c.qualifiers.iter().map(|q| q.name.clone()).collect(), c.owner.iter().map(|o| o.name.clone()).collect())
}

/// [ctor-sugar] The callee of the call a source's one `let` holds, as names.
fn callee_of(call: &str) -> (Vec<String>, Vec<String>, String) {
    let src = format!("fn main() -> None {{\n    let s = {call}\n}}\n");
    let (module, diagnostics) = salvo_syntax::parse_module(&src);
    assert!(!diagnostics.iter().any(|d| d.is_error()), "`{call}`: {diagnostics:?}");
    let salvo_syntax::ast::Item::Fn(main) = &module.items[0] else { panic!("a fn") };
    let Some(salvo_syntax::ast::Stmt::Let { value, .. }) = main.body.as_ref().and_then(|b| b.stmts.first()) else { panic!("a let") };
    let Expr::Call { callee, type_callee, .. } = value else { panic!("`{call}` is a call: {value:?}") };
    let Expr::Ident(id) = callee.as_ref() else { panic!("an ident callee") };
    let (q, o) = shape(type_callee.as_ref().expect("a type-named call has a structured callee"));
    (q, o, id.name.clone())
}

/// [ctor-sugar] The callee is a structure: qualifiers in written order, then the owner as a
/// dotted path; the identifier holds only the derived flat key.
#[test]
fn a_type_call_callee_is_a_structure() {
    let v = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(callee_of("Mut Shapes.Pool(1)"), (v(&["Mut"]), v(&["Shapes", "Pool"]), "Mut_Shapes.Pool".to_string()));
    assert_eq!(callee_of("Shapes.Pool<Int>()"), (v(&[]), v(&["Shapes", "Pool"]), "Shapes.Pool".to_string()));
    assert_eq!(callee_of("Mut NonEmpty List(1)"), (v(&["Mut", "NonEmpty"]), v(&["List"]), "Mut_NonEmpty_List".to_string()));
    // The same flat key, two structures.
    assert_eq!(callee_of("Foo_Bar(1)"), (v(&[]), v(&["Foo_Bar"]), "Foo_Bar".to_string()));
    assert_eq!(callee_of("Foo Bar(1)"), (v(&["Foo"]), v(&["Bar"]), "Foo_Bar".to_string()));
}
