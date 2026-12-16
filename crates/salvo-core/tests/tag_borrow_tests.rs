//! [tag-claims] The linear and written-type readers see through tags, as the
//! checker's do: asserted here on the types and written types a program gives
//! them. The programs themselves are check data (`tests/check/tags/borrows.sv`).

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
    let rows = std::collections::HashMap::new();
    let env = salvo_core::DeclEnv::new(&symbols, &rows);
    let own = HashSet::new();
    let handle = Ty::named("Handle§main");
    assert!(linear::ty_own_linear(&env, &own, &handle));
    assert!(linear::ty_own_linear(&env, &own, &Ty::tagged("Good", handle.clone())));
    assert!(linear::ty_own_linear(&env, &own, &Ty::tagged("Good", Ty::tagged("Bad", handle.clone()))));
    assert!(!linear::ty_own_linear(&env, &own, &Ty::tagged("Good", Ty::named("Int"))));
    // A union with a tagged linear arm owes, at that arm.
    let union = Ty::anon_union(vec![Ty::tagged("Good", handle.clone()), Ty::tagged("Bad", Ty::named("Int"))]);
    assert!(linear::ty_own_linear(&env, &own, &union));
    assert_eq!(linear::linear_arms(&env, &own, &union), Some(vec![0]));
    assert_eq!(linear::linear_type_name(&env, &own, &Ty::tagged("Good", handle.clone())).as_deref(), Some("Handle§main"));
    // A tag over a union with a linear arm is that union.
    let inside = Ty::tagged("Good", Ty::anon_union(vec![handle, Ty::named("Int")]));
    assert!(linear::ty_own_linear(&env, &own, &inside));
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
