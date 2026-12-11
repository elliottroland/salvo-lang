//! [union-variance] Which type arguments let a subset of a union change into a wider subset
//! of its ceiling: hand-built types, so each std type the compiler cannot read
//! is tested by its own name.

use std::sync::Arc;

use salvo_core::types::{is_subtype, ArmDecl, ArmSet, Ceiling, Qual, Ty, UnionInfo};

fn arm(tag: &str, payload: Ty) -> ArmDecl {
    ArmDecl { tag: tag.to_string(), payload, marked: false, auto_tagged: true, home: "main".to_string(), transparent: false }
}

fn number(arms: &[usize]) -> Ty {
    let info = Arc::new(UnionInfo {
        key: "Number".to_string(),
        params: Vec::new(),
        arms: vec![arm("Int", Ty::named("Int")), arm("Long", Ty::named("Long")), arm("Double", Ty::named("Double"))],
        none_arm: false,
    });
    Ty::subset(Ceiling::new(info, Vec::new()), ArmSet::of(arms.to_vec()))
}

fn named(name: &str, args: Vec<Ty>) -> Ty {
    Ty::named_plain(name.to_string(), args)
}

fn mutable(t: Ty) -> Ty {
    Ty::Qualified { quals: vec![Qual::plain("Mut", Vec::new())], base: Box::new(t) }
}

fn narrow() -> Ty {
    number(&[0, 1])
}

fn wide() -> Ty {
    number(&[0, 1, 2])
}

#[test]
fn the_std_types_that_only_read_their_parameter_are_covariant_in_it() {
    for name in ["List", "Deque", "Set", "SortedSet"] {
        assert!(is_subtype(&named(name, vec![narrow()]), &named(name, vec![wide()])), "{name}");
        assert!(!is_subtype(&named(name, vec![wide()]), &named(name, vec![narrow()])), "{name} narrows");
        assert!(!is_subtype(&mutable(named(name, vec![narrow()])), &mutable(named(name, vec![wide()]))), "{name} under Mut");
        assert!(is_subtype(&mutable(named(name, vec![narrow()])), &named(name, vec![wide()])), "{name} read through a Mut");
    }
    for name in ["Map", "SortedMap"] {
        let key = Ty::named("Str");
        assert!(is_subtype(&named(name, vec![key.clone(), narrow()]), &named(name, vec![key.clone(), wide()])), "{name} value");
        assert!(!is_subtype(&named(name, vec![narrow(), key.clone()]), &named(name, vec![wide(), key.clone()])), "{name} key");
        assert!(!is_subtype(&mutable(named(name, vec![key.clone(), narrow()])), &mutable(named(name, vec![key, wide()]))), "{name} value under Mut");
    }
}

#[test]
fn a_keyed_container_with_an_identity_of_its_own_keeps_its_element_invariant() {
    let with_identity = |t: Ty| named("Set", vec![t, Ty::FnName(salvo_core::types::FnId::Binder("hash".to_string()))]);
    assert!(!is_subtype(&with_identity(narrow()), &named("Set", vec![wide()])));
    assert!(!is_subtype(&with_identity(narrow()), &with_identity(wide())));
}

#[test]
fn a_type_the_allow_list_does_not_name_is_invariant() {
    // `Reply`, `Eff` and `Message` take a type or an effect, the rest are written without an argument in std:
    // the point is that no listed name means no covariance, whatever the argument.
    for name in ["Reply", "Eff", "Message", "Addr", "Dyn", "Parker", "HostIn", "HostOut", "NotListed"] {
        assert!(!is_subtype(&named(name, vec![narrow()]), &named(name, vec![wide()])), "{name}");
    }
}

#[test]
fn an_array_is_covariant_by_value_and_invariant_under_mut() {
    let array = |t: Ty| Ty::Array(Box::new(t));
    assert!(is_subtype(&array(narrow()), &array(wide())));
    assert!(!is_subtype(&mutable(array(narrow())), &mutable(array(wide()))));
}

#[test]
fn a_mut_inside_a_type_argument_makes_it_invariant() {
    assert!(!is_subtype(&named("List", vec![mutable(named("Box", vec![narrow()]))]), &named("List", vec![mutable(named("Box", vec![wide()]))])));
}

#[test]
fn an_element_that_would_be_wrapped_is_refused_in_a_container_and_a_tuple() {
    let int = Ty::named("Int");
    assert!(!is_subtype(&named("List", vec![int.clone()]), &named("List", vec![wide()])));
    assert!(!is_subtype(&Ty::Tuple(vec![int.clone(), Ty::named("Str")]), &Ty::Tuple(vec![wide(), Ty::named("Str")])));
    assert!(is_subtype(&Ty::Tuple(vec![narrow(), Ty::named("Str")]), &Ty::Tuple(vec![wide(), Ty::named("Str")])));
    // A one-arm subset is its payload only at the top of a value.
    let one = number(&[0]);
    assert!(is_subtype(&one, &int));
    assert!(!is_subtype(&named("List", vec![one.clone()]), &named("List", vec![int.clone()])));
    assert!(!is_subtype(&named("List", vec![int]), &named("List", vec![one])));
}
