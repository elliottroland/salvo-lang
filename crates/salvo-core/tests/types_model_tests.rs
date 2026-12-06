//! [union-model] The type model of named and free unions: `Ty::Subset` and
//! `Ty::Free` beside the legacy `Ty::Union`. Hand-built types for equality,
//! hashing, arms, substitution, display and the recursion through a payload,
//! and one program checked over std's cached rows with the debug switch
//! `SALVO_NU_SUBSET_ALL=1` on (the switch is read once per process, so it is
//! set before any test builds std).

use std::collections::HashMap;
use std::sync::{Arc, Once};

use salvo_core::types::{ArmDecl, ArmSet, Ceiling, Ty, UnionInfo};

fn int() -> Ty {
    Ty::named("Int")
}

fn long() -> Ty {
    Ty::named("Long")
}

fn arm(tag: &str, payload: Ty, auto_tagged: bool) -> ArmDecl {
    ArmDecl { tag: tag.to_string(), payload, marked: false, auto_tagged, home: "main".to_string() }
}

/// `type Number = Int | Long | Double`, auto-tagged.
fn number_info() -> Arc<UnionInfo> {
    Arc::new(UnionInfo { key: "Number".to_string(), params: Vec::new(), arms: vec![arm("Int", int(), true), arm("Long", long(), true), arm("Double", Ty::named("Double"), true)] })
}

fn number(arms: &[usize]) -> Ty {
    Ty::subset(Ceiling::new(number_info(), Vec::new()), ArmSet::of(arms.to_vec()))
}

/// `type Result<T, E> = Ok T | Err E`.
fn result_info() -> Arc<UnionInfo> {
    Arc::new(UnionInfo {
        key: "Result".to_string(),
        params: vec!["T".to_string(), "E".to_string()],
        arms: vec![arm("Ok", Ty::Var("T".to_string()), false), arm("Err", Ty::Var("E".to_string()), false)],
    })
}

fn result_of(t: Ty, e: Ty, arms: &[usize]) -> Ty {
    Ty::subset(Ceiling::new(result_info(), vec![t, e]), ArmSet::of(arms.to_vec()))
}

/// `type Expr = Num Int | Add (Expr, Expr)`: a payload that names the union.
fn expr_info() -> Arc<UnionInfo> {
    let me = Ty::named("Expr");
    Arc::new(UnionInfo { key: "Expr".to_string(), params: Vec::new(), arms: vec![arm("Num", int(), false), arm("Add", Ty::Tuple(vec![me.clone(), me]), false)] })
}

fn hash_of(t: &Ty) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

#[test]
fn equality_is_by_ceiling_key_arguments_and_arms() {
    // Two records built apart (a declaration collected twice) are one ceiling.
    let (a, b) = (number(&[0, 1]), number(&[1, 0]));
    assert_eq!(a, b);
    assert_eq!(hash_of(&a), hash_of(&b));
    assert_ne!(a, number(&[0, 2]));
    assert_ne!(a, number(&[0, 1, 2]));
    // The arguments are part of the ceiling.
    assert_eq!(result_of(int(), Ty::named("Str"), &[0, 1]), result_of(int(), Ty::named("Str"), &[0, 1]));
    assert_ne!(result_of(int(), Ty::named("Str"), &[0, 1]), result_of(long(), Ty::named("Str"), &[0, 1]));
    // A named union is not the structural union of its arms: they meet by arm type, not by `==`.
    assert_ne!(number(&[0, 1, 2]), Ty::Union(vec![int(), long(), Ty::named("Double")]));
    // A map keyed by a subset finds it again through an equal one.
    let mut by: HashMap<Ty, &str> = HashMap::new();
    by.insert(number(&[0, 1]), "x");
    assert_eq!(by.get(&number(&[1, 0])), Some(&"x"));
}

#[test]
fn a_subset_reads_as_its_arms_in_declared_order() {
    let whole = number(&[0, 1, 2]);
    assert_eq!(whole.arms(), &[int(), long(), Ty::named("Double")]);
    assert_eq!(number(&[2, 0]).arms(), &[int(), Ty::named("Double")]);
    assert!(whole.is_union_like());
    assert_eq!(whole.union_arms().map(<[Ty]>::len), Some(3));
    assert_eq!(whole.value_arms().len(), 3);
    assert!(whole.is_wrapper_union());
    assert_eq!(whole.union_view(), &Ty::Union(vec![int(), long(), Ty::named("Double")]));
    // The view is computed once and shared by clones.
    assert!(std::ptr::eq(whole.union_view(), whole.clone().union_view()));
}

#[test]
fn a_tagged_arm_reads_as_its_tag_over_the_payload_under_the_arguments() {
    let ok = result_of(int(), Ty::named("Str"), &[0, 1]);
    assert_eq!(ok.arms(), &[Ty::tagged("Ok", int()), Ty::tagged("Err", Ty::named("Str"))]);
    assert_eq!(ok.arms()[0].arm_tag(), Some("Ok"));
    assert_eq!(int().arm_tag(), Some("Int"));
}

#[test]
fn a_one_arm_subset_is_its_payload() {
    let only_ok = result_of(int(), Ty::named("Str"), &[0]);
    assert_eq!(only_ok.arms(), &[Ty::tagged("Ok", int())]);
    assert!(!only_ok.is_union_like());
    assert_eq!(only_ok.union_arms(), None);
    assert_eq!(only_ok.union_view(), &Ty::tagged("Ok", int()));
    assert_eq!(only_ok.to_string(), "Ok Int");
    assert_ne!(only_ok, result_of(int(), Ty::named("Str"), &[1]));
}

#[test]
fn display_names_the_ceiling_and_qualifies_the_first_arm_of_a_proper_subset() {
    assert_eq!(number(&[0, 1, 2]).to_string(), "Number");
    assert_eq!(number(&[0, 1]).to_string(), "Number.Int | Long");
    assert_eq!(result_of(int(), Ty::named("Str"), &[0, 1]).to_string(), "Result<Int, Str>");
    assert_eq!(Ty::free_of(vec![Ty::named("Timeout"), Ty::named("Refused")]).to_string(), "Refused | Timeout");
}

#[test]
fn a_free_union_is_a_sorted_deduplicated_set_of_members() {
    let (a, b) = (Ty::named("Timeout"), Ty::named("Refused"));
    let one = Ty::free_of(vec![a.clone(), b.clone()]);
    let other = Ty::free_of(vec![b.clone(), a.clone(), a.clone()]);
    assert_eq!(one, other);
    assert_eq!(hash_of(&one), hash_of(&other));
    assert_eq!(one.arms(), &[b.clone(), a.clone()]);
    // A free union inside one flattens; one member is that member.
    assert_eq!(Ty::free_of(vec![one.clone(), Ty::named("Closed")]).arms().len(), 3);
    assert_eq!(Ty::free_of(vec![a.clone(), a.clone()]), a);
    assert_ne!(one, Ty::Union(vec![b, a]));
}

#[test]
fn a_substitution_maps_the_arguments_and_keeps_the_ceiling() {
    let generic = result_of(Ty::Var("A".to_string()), Ty::Var("B".to_string()), &[0, 1]);
    let bound = generic.map_set(|t| if matches!(t, Ty::Var(v) if v == "A") { int() } else { Ty::named("Str") }).unwrap();
    assert_eq!(bound, result_of(int(), Ty::named("Str"), &[0, 1]));
    assert_eq!(bound.arms(), &[Ty::tagged("Ok", int()), Ty::tagged("Err", Ty::named("Str"))]);
    assert_eq!(int().map_set(|t| t.clone()), None);
    let free = Ty::free_of(vec![Ty::Var("A".to_string()), Ty::named("Timeout")]);
    assert_eq!(free.map_set(|t| if matches!(t, Ty::Var(_)) { Ty::named("Closed") } else { t.clone() }), Some(Ty::free_of(vec![Ty::named("Closed"), Ty::named("Timeout")])));
    assert_eq!(generic.binders(), Vec::<String>::new());
}

#[test]
fn a_recursive_payload_names_the_union_and_terminates() {
    let expr = Ty::subset(Ceiling::new(expr_info(), Vec::new()), ArmSet::all(2));
    let arms = expr.arms();
    assert_eq!(arms.len(), 2);
    assert_eq!(arms[1], Ty::tagged("Add", Ty::Tuple(vec![Ty::named("Expr"), Ty::named("Expr")])));
    assert_eq!(expr.to_string(), "Expr");
    assert_eq!(expr, Ty::subset(Ceiling::new(expr_info(), Vec::new()), ArmSet::all(2)));
    // A list of the union is a type of its own, equal to another built apart.
    let list = |e: &Ty| Ty::Named { name: "List".to_string(), roots: Vec::new(), args: vec![e.clone()] };
    assert_eq!(list(&expr), list(&Ty::subset(Ceiling::new(expr_info(), Vec::new()), ArmSet::all(2))));
}

#[test]
fn a_union_joins_a_subset_as_the_arms_it_holds() {
    let u = Ty::union_of(vec![number(&[0, 1]), Ty::none()]);
    assert_eq!(u, Ty::Union(vec![int(), long(), Ty::none()]));
    assert_eq!(Ty::union_of(vec![number(&[1]), number(&[1])]), long());
    assert_eq!(Ty::union_of(vec![number(&[0]), long()]), Ty::Union(vec![int(), long()]));
}

#[test]
fn the_ir_boundary_erases_a_subset_to_its_ceilings_positional_union() {
    use salvo_core::ir::build::erase;
    let whole = Ty::Union(vec![int(), long(), Ty::named("Double")]);
    assert_eq!(erase(&number(&[0, 1, 2])), whole);
    // A proper subset keeps the ceiling's positions.
    assert_eq!(erase(&number(&[1, 2])), whole);
    assert_eq!(erase(&number(&[1])), whole);
    assert_eq!(erase(&Ty::free_of(vec![Ty::named("Timeout"), Ty::named("Refused")])), Ty::Union(vec![Ty::named("Refused"), Ty::named("Timeout")]));
    let nested = Ty::Tuple(vec![number(&[0, 1, 2]), int()]);
    assert_eq!(erase(&nested), Ty::Tuple(vec![whole, int()]));
}

#[test]
fn a_literal_arm_of_the_ceiling_collapses_in_the_erased_union_of_a_proper_subset() {
    use salvo_core::ir::build::erase;
    use salvo_syntax::ast::TypeLit;
    // `type Mode = "a" | "b" | Int`: the two literals share one runtime arm.
    let lit = |v: &str| Ty::Lit(TypeLit::Str(v.to_string()));
    let info = Arc::new(UnionInfo { key: "Mode".to_string(), params: Vec::new(), arms: vec![arm("a", lit("a"), true), arm("b", lit("b"), true), arm("Int", int(), true)] });
    let mode = |arms: &[usize]| Ty::subset(Ceiling::new(info.clone(), Vec::new()), ArmSet::of(arms.to_vec()));
    let whole = Ty::Union(vec![Ty::named("Str"), int()]);
    assert_eq!(erase(&mode(&[0, 1, 2])), whole);
    // A subset that holds only one literal is still the ceiling's union.
    assert_eq!(erase(&mode(&[0])), whole);
    assert_eq!(erase(&mode(&[2])), whole);
    assert_eq!(salvo_core::literal::collapse_ty(&mode(&[2])), whole);
    assert_eq!(salvo_core::literal::runtime_size(&mode(&[2])), 2);
    assert_eq!(salvo_core::literal::runtime_arm(&mode(&[0, 2]), 1), Some(0));
}

#[test]
fn a_type_is_send_and_sync_for_the_language_servers_cache() {
    fn needs<T: Send + Sync + Clone + 'static>() {}
    needs::<Ty>();
}

static SWITCH: Once = Once::new();

/// Turns the debug switch on before the first program of this process is built.
fn switch_on() {
    SWITCH.call_once(|| std::env::set_var("SALVO_NU_SUBSET_ALL", "1"));
}

const SHAPES: &str = "type Shape = Circle | Square\n\
struct Circle { r: Int }\n\
struct Square { s: Int }\n\
fn keep(s: Shape) [] -> Shape => !s {\n    return s\n}\n\
fn first(n: Number) [] -> Number => !n {\n    return n\n}\n";

#[test]
fn with_the_switch_on_declared_unions_are_subsets_that_check_over_the_cached_std() {
    switch_on();
    let checked = salvo_testkit::front::check_main(SHAPES);
    assert_eq!(checked.errors(), Vec::<String>::new());
    let sets: Vec<&Ty> = checked.checked.written_types.values().filter(|t| matches!(t, Ty::Subset { .. })).collect();
    assert!(sets.iter().any(|t| t.to_string() == "Shape"), "Shape lowers as a whole-ceiling subset: {sets:?}");
    assert!(sets.iter().any(|t| t.to_string() == "Number"), "std's Number lowers as one too: {sets:?}");
    // The second program reads std's rows from the cache the first one filled.
    let again = salvo_testkit::front::check_main(SHAPES);
    assert_eq!(again.errors(), Vec::<String>::new());
    let (a, b): (Vec<String>, Vec<String>) = (
        checked.checked.written_types.values().map(|t| t.to_string()).collect(),
        again.checked.written_types.values().map(|t| t.to_string()).collect(),
    );
    let (mut a, mut b) = (a, b);
    a.sort();
    b.sort();
    assert_eq!(a, b);
}
