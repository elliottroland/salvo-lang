//! [union-tag-type] [union-tag-param] The conversions the checker records where a tagged value
//! enters another type of its tag: a tag is its union's arm, so the payload converts as the
//! payload types do and then enters the arm. The diagnostics are test
//! data, `tests/check/tags/` (TESTS.md T1); these read the checker's tables,
//! which annotations cannot.

use salvo_core::ConvertStep;

/// The steps recorded in `src`'s own file, each rendered, in no order.
fn steps(src: &str) -> Vec<String> {
    let out = salvo_testkit::front::check_main(&format!("type Verdict<T> = Good T | Bad T\n{src}"));
    let errors = out.errors();
    assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
    let user = out.program.files.iter().position(|f| !f.is_std).expect("main.sv");
    let mut rendered: Vec<String> = out
        .checked
        .converts
        .iter()
        .filter(|(k, _)| k.file() >= user)
        .flat_map(|(_, c)| c.steps.iter())
        .map(|s| match s {
            ConvertStep::WrapUnion { target, arm } => format!("wrap {target} at {arm}"),
            ConvertStep::WrapOption { target } => format!("option {target}"),
            ConvertStep::Rewrap { from, to, .. } => format!("rewrap {from} to {to}"),
            ConvertStep::WrapArm { to } => format!("arm {to}"),
            ConvertStep::UnwrapArm { from } => format!("unwrap {from}"),
            other => format!("{other:?}"),
        })
        .collect();
    rendered.sort();
    rendered
}

#[test]
fn a_payload_enters_the_inner_union_of_its_tag() {
    assert_eq!(steps("fn f() [] -> Bad (Str | Bool) { return Bad \"x\" }\n\ntype StrOrBool = Str | Bool\n"), vec!["arm Verdict.Bad StrOrBool", "wrap StrOrBool at 0"]);
    assert_eq!(steps("fn f() [] -> Bad (Str | Bool) { return Bad true }\n\ntype StrOrBool = Str | Bool\n"), vec!["arm Verdict.Bad StrOrBool", "wrap StrOrBool at 1"]);
}

#[test]
fn a_payload_enters_an_optional_payload() {
    assert_eq!(steps("fn f() [] -> Good (Int?) { return Good 3 }"), vec!["arm Verdict.Good (Int?)", "option Int?"]);
}

#[test]
fn a_payload_converts_under_nested_tags() {
    assert_eq!(steps("fn f() [] -> Good (Bad (Int | Str)) { return Good(Bad 3) }\n\ntype IntOrStr = Int | Str\n"), vec!["arm Verdict.Bad IntOrStr", "arm Verdict.Good (Verdict.Bad IntOrStr)", "wrap IntOrStr at 0"]);
}

#[test]
fn a_payload_union_widens_inside_its_tag() {
    let got = steps("fn f(g: Good (Int | Str)) [] -> Good (Int | Str | Bool) => !g { return g }

type AnyIntStrBool = Int | Str | Bool
");
    // [union-ceiling] Two sets of one ceiling are one value at run time: the payload is read out
    // and put back into the wider arm, with no conversion of its own.
    assert_eq!(got, vec!["arm Verdict.Good AnyIntStrBool", "unwrap Verdict.Good AnyIntStrBool.(Int | Str)"]);
}

#[test]
fn a_tagged_value_enters_the_arm_of_its_tag_payload_first() {
    assert_eq!(
        steps("fn f() [] -> Good (Int | Str) | Bad Int { return Good 3 }\n\ntype IntOrStr = Int | Str\ntype Mixed = Good IntOrStr | Bad Int\n"),
        vec!["wrap IntOrStr at 0", "wrap Mixed at 0"]
    );
}

#[test]
fn a_tagged_value_enters_the_optional_of_its_tag_payload_first() {
    assert_eq!(
        steps("fn f() [] -> (Good (Int | Str))? { return Good 3 }\n\ntype IntOrStr = Int | Str\n"),
        vec!["arm Verdict.Good IntOrStr", "option Verdict.Good IntOrStr?", "wrap IntOrStr at 0"]
    );
}
