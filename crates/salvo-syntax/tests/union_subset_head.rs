//! [union-subset-spelling] A subset written with its union's arguments and roots
//! (`Result<Int, Str>.Ok`, `Text(xs).Plain`): where it parses, what it keeps, and that it prints back
//! as written.

use salvo_syntax::ast::{Item, Type};

/// The type of the one parameter of `fn f(x: <ty>) {}`.
fn param_type(ty: &str) -> (Type, Vec<&'static str>) {
    let source = format!("fn f(x: {ty}) {{}}\n");
    let (module, diagnostics) = salvo_syntax::parse_module(&source);
    let errors = diagnostics.iter().filter(|d| d.is_error()).map(|d| d.id.unwrap_or("<no id>")).collect();
    let Some(Item::Fn(f)) = module.items.into_iter().next() else { panic!("no fn in {source}") };
    (f.params.into_iter().next().expect("one parameter").ty, errors)
}

fn printed(ty: &str) -> String {
    let (ty, errors) = param_type(ty);
    assert!(errors.is_empty(), "{errors:?}");
    salvo_syntax::print::type_text(&ty)
}

#[test]
fn a_tag_keeps_its_unions_arguments_and_roots() {
    let (ty, errors) = param_type("Result<Int, Str>.Ok");
    assert!(errors.is_empty(), "{errors:?}");
    let Type::Named { qualifiers, base } = ty else { panic!("{ty:?}") };
    assert!(qualifiers.is_empty());
    assert!(base.union_head);
    assert_eq!(base.name.name, "Result.Ok");
    assert_eq!(base.args.len(), 2);

    let (ty, _) = param_type("Text(xs).Plain");
    let Type::Named { base, .. } = ty else { panic!("{ty:?}") };
    assert!(base.union_head);
    assert_eq!((base.name.name.as_str(), base.args.len(), base.value_args.len()), ("Text.Plain", 0, 1));
}

#[test]
fn a_payload_after_the_tag_is_the_payload() {
    let (ty, errors) = param_type("Result<Int, Str>.Ok Int");
    assert!(errors.is_empty(), "{errors:?}");
    let Type::Named { qualifiers, base } = ty else { panic!("{ty:?}") };
    assert_eq!(qualifiers.len(), 1);
    assert!(qualifiers[0].union_head);
    assert_eq!(base.name.name, "Int");
    assert!(!base.union_head);
}

#[test]
fn a_group_gives_every_arm_the_arguments() {
    let (ty, errors) = param_type("Result<Int, Str>.(Ok | Err)");
    assert!(errors.is_empty(), "{errors:?}");
    let Type::Union { arms, qualifier, .. } = ty else { panic!("{ty:?}") };
    assert_eq!(qualifier.map(|q| q.name), Some("Result".to_string()));
    assert_eq!(arms.len(), 2);
    for arm in &arms {
        let Type::Named { base, .. } = arm else { panic!("{arm:?}") };
        assert!(base.union_head);
        assert_eq!(base.args.len(), 2);
    }
}

#[test]
fn a_subset_without_arguments_is_as_before() {
    let (ty, _) = param_type("Number.(Int | Long)");
    let Type::Union { arms, .. } = ty else { panic!("{ty:?}") };
    let Type::Named { base, .. } = &arms[0] else { panic!() };
    assert!(!base.union_head);
}

#[test]
fn it_prints_as_written() {
    for written in [
        "Result<Int, Str>.Ok",
        "Result<Int, Str>.Ok Int",
        "Result<Int, Str>.(Ok | Err)",
        "Result<Int, Str>.(Ok Int | Err Str)",
        "R<Int, Str, Bool>.(Ok | Err)",
        "Text(xs).Plain",
        "List<Result<Int, Str>.Ok>",
    ] {
        assert_eq!(printed(written), written);
    }
}

#[test]
fn the_whole_union_has_no_star_spelling() {
    // [union-arm-reading] `U.*` is gone with the unwrap forms: the union is written by its name.
    let (_, diagnostics) = salvo_syntax::parse_module("fn f(x: Result<Int, Str>.*) {}\n");
    assert!(diagnostics.iter().any(|d| d.is_error()));
}
