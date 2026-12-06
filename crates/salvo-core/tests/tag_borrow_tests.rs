//! [tag-claims] The linear and written-type readers see through tags, as the
//! checker's do. A tag over a linear, `Mut` or borrowed payload is
//! `union-tag-payload:not-yet`, so no program shows these yet: they are asserted on
//! the types and the written types a program would give them. Package 6b-4,
//! which removes the refusal, turns each into a check-data case in
//! `tests/check/tags/`.

use std::collections::HashSet;

use salvo_core::types::Ty;
use salvo_core::{deduce, linear, param_mode, Symbols};

fn written(src: &str) -> salvo_syntax::ast::Type {
    salvo_syntax::parse_type(src).unwrap_or_else(|| panic!("{src} does not parse as a type"))
}

#[test]
fn a_tagged_linear_value_owes_its_discharge() {
    let program = salvo_testkit::front::clean_program(
        "kt",
        &[("main.sv", "type Verdict<T> = Good T | Bad T\nlinear struct Handle {\n    id: Int\n}\nfn close(h: Handle) [] -> None => !h { }\n")],
    );
    let symbols = Symbols::collect(&program);
    let own = HashSet::new();
    let handle = Ty::named("Handle§main");
    assert!(linear::ty_own_linear(&symbols, &own, &handle));
    assert!(linear::ty_own_linear(&symbols, &own, &Ty::tagged("Good", handle.clone())));
    assert!(linear::ty_own_linear(&symbols, &own, &Ty::tagged("Good", Ty::tagged("Bad", handle.clone()))));
    assert!(!linear::ty_own_linear(&symbols, &own, &Ty::tagged("Good", Ty::named("Int"))));
    // A union with a tagged linear arm owes, at that arm.
    let union = Ty::Union(vec![Ty::tagged("Good", handle.clone()), Ty::tagged("Bad", Ty::named("Int"))]);
    assert!(linear::ty_own_linear(&symbols, &own, &union));
    assert_eq!(linear::linear_arms(&symbols, &own, &union), Some(vec![0]));
    assert_eq!(linear::linear_type_name(&symbols, &own, &Ty::tagged("Good", handle.clone())).as_deref(), Some("Handle§main"));
    // A tag over a union with a linear arm is that union.
    let inside = Ty::tagged("Good", Ty::Union(vec![handle, Ty::named("Int")]));
    assert!(linear::ty_own_linear(&symbols, &own, &inside));
}

#[test]
fn a_written_tag_group_holds_the_claims_of_its_type() {
    for src in ["Good (Mut List<Int>)", "Good Mut List<Int>", "Good Bad (Mut List<Int>)", "NonEmpty (Mut List<Int>)"] {
        let ty = written(src);
        assert!(param_mode::type_has_mut(&ty), "{src}");
        assert!(deduce::declared_quals(&ty).iter().any(|q| q == "Mut"), "{src}");
    }
    for src in ["Good (List<Int>)", "Good List<Int>", "Good (List<Mut Int>)"] {
        let ty = written(src);
        assert!(!param_mode::type_has_mut(&ty), "{src}");
        assert!(!deduce::declared_quals(&ty).iter().any(|q| q == "Mut"), "{src}");
    }
    // A qualifier written on the group stays the group's.
    assert_eq!(deduce::declared_quals(&written("Good (NonEmpty List<Int>)")), vec!["Good".to_string(), "NonEmpty".to_string()]);
}
