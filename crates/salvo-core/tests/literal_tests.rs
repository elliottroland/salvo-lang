//! [type-literal] [type-union-arm-identity] [type-literal-qualified] The
//! runtime tables a backend reads for unions of literals: the value tests `is`
//! lowers to and the arm a wrap goes into. The diagnostics are test data,
//! `tests/check/literals/` (TESTS.md T1); these read the checker's tables,
//! which annotations cannot.

use salvo_core::ConvertStep;
use salvo_syntax::ast::TypeLit;

/// `src` checked over the real std, asserting it reports no error, with
/// only the rows of its own file kept (std's are seeded into every check).
fn checked(src: &str) -> salvo_core::Checked {
    let out = salvo_testkit::front::check_main(src);
    let errors = out.errors();
    assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let mut c = out.checked;
    c.tests.retain(|k, _| k.file() >= user);
    c.converts.retain(|k, _| k.file() >= user);
    c
}

const CLASS: &str = "type Class = \"STANDARD\" | \"GLACIER\" | Other Str\n";

#[test]
fn the_backend_tables_are_the_runtime_arms() {
    // `is "A"` on an open union is a value test on a plain string (no
    // wrapper); in a mixed union the two `Str` literals share runtime arm 0.
    let src = format!(
        "{CLASS}struct P {{ n: Int }}
type Mixed = \"name\" | 3 | \"other\" | P
fn f(c: Class) [] -> Bool => c {{
    return c is \"GLACIER\"
}}
fn g() [] -> Mixed {{
    return \"other\"
}}
"
    );
    let out = checked(&src);
    let test = out
        .tests
        .values()
        .filter_map(|t| t.arms())
        .find(|t| !t.values.is_empty())
        .expect("a literal test");
    assert_eq!(test.size, 1);
    assert_eq!(test.values, vec![(0, false, vec![TypeLit::Str("GLACIER".into())])]);
    let wrap = out
        .converts
        .values()
        .flat_map(|c| &c.steps)
        .find_map(|c| match c {
            ConvertStep::WrapUnion { target, arm } => Some((target.clone(), *arm)),
            _ => None,
        })
        .expect("a wrap into the mixed union");
    assert_eq!(wrap.1, 0, "\"other\" shares the first Str arm");
    // The target stays the declaration, so a value is built as its instance; its run-time arms are the collapsed ones.
    assert_eq!(wrap.0.to_string(), "Mixed");
    assert_eq!(salvo_core::literal::collapse_ty(&wrap.0).to_string(), "Str | Int | P");
}

// ===== [type-literal-qualified] qualified literals =====

const SHORT: &str = "export provenance qualifier Short for Str\ntype Port = \"port\"\n\
type Field = Short Port | Short \"verbose\" | \"host\"\n";

/// [type-literal-qualified] `is Short` on a union of qualified literals is a
/// value test against the literals that carry `Short`, on the one runtime
/// arm they all collapsed into (no wrapper); a `when` over the arms is
/// exhaustive as over any; and the bare literal wraps into nothing.
#[test]
fn a_qualified_literal_test_is_a_value_comparison() {
    let src = format!(
        "{SHORT}fn f(x: Field) [] -> Bool => x {{\n    return x is Short\n}}\n\
         fn g(x: Field) [] -> Int => x {{\n    when x {{\n        is Short {{ return 1 }}\n        is \"host\" {{ return 2 }}\n    }}\n}}\n\
         fn h() [] -> Field {{\n    return \"host\"\n}}\n"
    );
    let out = checked(&src);
    let want = vec![(0, false, vec![TypeLit::Str("port".into()), TypeLit::Str("verbose".into())])];
    assert!(
        out.tests.values().filter_map(|t| t.arms()).any(|t| t.size == 1 && t.values == want),
        "{:?}",
        out.tests.values().filter_map(|t| t.arms()).map(|t| (t.size, t.values.clone())).collect::<Vec<_>>()
    );
    assert!(
        out.tests.values().filter_map(|t| t.arms()).any(|t| t.size == 1 && t.values == vec![(0, false, vec![TypeLit::Str("host".into())])]),
        "the `when`'s `is \"host\"` arm is a value test too"
    );
    assert!(
        !out.converts.values().flat_map(|c| &c.steps).any(|c| matches!(c, ConvertStep::WrapUnion { .. })),
        "a union that collapsed to `Str` has no arm to wrap into: {:?}",
        out.converts.values().collect::<Vec<_>>()
    );
}

/// [lit-subset] A set of only literals is a subset of the ceiling made for its base type: a
/// written set, a declared one, one with an open arm, one with `None`, and one whose literals
/// have two bases. Each reads (and prints) as its literals in the order written.
#[test]
fn a_set_of_literals_is_a_subset_of_its_bases_ceiling() {
    let src = "type Level = \"low\" | \"high\"
type Open = \"a\" | \"b\" | Other Str
fn written(x: \"b\" | \"a\") [] -> \"b\" | \"a\" => !x { return x }
fn declared(x: Level) [] -> Level => !x { return x }
fn open(x: Open) [] -> Open => !x { return x }
fn maybe(x: (\"a\" | \"b\")?) [] -> (\"a\" | \"b\")? => !x { return x }
fn bases(x: \"a\" | 1) [] -> \"a\" | 1 => !x { return x }
";
    let out = checked(src);
    let mut seen: Vec<String> = out
        .expr_ty
        .values()
        .filter_map(|t| {
            let set = t.option_payload().filter(|_| t.is_bare_option()).unwrap_or(t);
            set.is_lit_set().then(|| t.to_string())
        })
        .collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen, vec!["\"a\" | \"b\" | Other Str", "\"a\" | 1", "\"b\" | \"a\"", "\"low\" | \"high\"", "(\"a\" | \"b\")?"]);
    let no_union = out.expr_ty.values().all(|t| !matches!(t, salvo_core::types::Ty::Union(_)) || !salvo_core::types::Ty::is_literal_list(t.union_arms().unwrap_or(&[])));
    assert!(no_union, "a set of literals is never a structural union");
}
