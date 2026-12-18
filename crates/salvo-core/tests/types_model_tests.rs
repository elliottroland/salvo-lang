//! [union-model] The type model of named and free unions: `Ty::Subset` and
//! `Ty::Free` beside the anonymous set. Hand-built types for equality,
//! hashing, arms, substitution, display and the recursion through a payload,
//! and one program checked over std's cached rows whose declared unions are
//! whole-ceiling subsets.

use std::collections::HashMap;
use std::sync::Arc;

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
    Arc::new(UnionInfo { key: "Number".to_string(), params: Vec::new(), arms: vec![arm("Int", int(), true), arm("Long", long(), true), arm("Double", Ty::named("Double"), true)], none_arm: false, row: None })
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
        none_arm: false,
        row: None,
    })
}

fn result_of(t: Ty, e: Ty, arms: &[usize]) -> Ty {
    Ty::subset(Ceiling::new(result_info(), vec![t, e]), ArmSet::of(arms.to_vec()))
}

/// `type Expr = Num Int | Add (Expr, Expr)`: a payload that names the union.
fn expr_info() -> Arc<UnionInfo> {
    let me = Ty::named("Expr");
    Arc::new(UnionInfo { key: "Expr".to_string(), params: Vec::new(), arms: vec![arm("Num", int(), false), arm("Add", Ty::Tuple(vec![me.clone(), me]), false)], none_arm: false, row: None })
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
    assert_ne!(number(&[0, 1, 2]), Ty::anon_union(vec![int(), long(), Ty::named("Double")]));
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
    assert_eq!(&*whole.view_ty(), &Ty::anon_union(vec![int(), long(), Ty::named("Double")]));
    // The view is computed once and shared by clones.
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
    assert_eq!(&*only_ok.view_ty(), &Ty::tagged("Ok", int()));
    // [union-unwrap] It prints its ceiling, reads as its payload by value, and has the arm's
    // claims and shape.
    assert_eq!(only_ok.to_string(), "Result.Ok Int");
    assert!(only_ok.is_one_arm_subset());
    assert_eq!(only_ok.untag(), &int());
    assert_eq!(only_ok.shape(), &int());
    assert_ne!(only_ok, result_of(int(), Ty::named("Str"), &[1]));
    assert_eq!(number(&[1]).to_string(), "Number.Long");
    assert_eq!(number(&[1]).shape(), &long());
    assert!(!number(&[1, 2]).is_one_arm_subset());
}

#[test]
fn display_names_the_ceiling_and_qualifies_the_first_arm_of_a_proper_subset() {
    assert_eq!(number(&[0, 1, 2]).to_string(), "Number");
    assert_eq!(number(&[0, 1]).to_string(), "Number.(Int | Long)");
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
    assert_ne!(one, Ty::anon_union(vec![b, a]));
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
    // [union-recursive] A recursive position unfolds one level, into the whole union.
    assert_eq!(arms[1], Ty::tagged("Add", Ty::Tuple(vec![expr.clone(), expr.clone()])));
    assert_eq!(expr.to_string(), "Expr");
    assert_eq!(expr, Ty::subset(Ceiling::new(expr_info(), Vec::new()), ArmSet::all(2)));
    // A list of the union is a type of its own, equal to another built apart.
    let list = |e: &Ty| Ty::Named { name: "List".to_string(), roots: Vec::new(), args: vec![e.clone()] };
    assert_eq!(list(&expr), list(&Ty::subset(Ceiling::new(expr_info(), Vec::new()), ArmSet::all(2))));
}

#[test]
fn a_union_joins_a_subset_as_the_arms_it_holds() {
    // [option-arms] A join with `None` is `Option` of the rest, which reads as the flat optional.
    let u = Ty::union_of(vec![number(&[0, 1]), Ty::none()]);
    assert_eq!(u, Ty::optional(number(&[0, 1])));
    assert_eq!(&*u.view_ty(), &Ty::anon_union(vec![int(), long(), Ty::none()]));
    assert_eq!(u.to_string(), "Number.(Int | Long)?");
    // An `Option` among the arms gives its payload: no `Option` of an `Option`.
    assert_eq!(Ty::union_of(vec![Ty::optional(int()), Ty::none()]), Ty::optional(int()));
    assert_eq!(Ty::union_of(vec![Ty::optional(int()), Ty::optional(long())]), Ty::optional(Ty::anon_union(vec![int(), long()])));
    // Sets of one ceiling join as one set of it, its positions kept.
    assert_eq!(Ty::union_of(vec![number(&[1]), number(&[1])]), number(&[1]));
    assert_eq!(Ty::union_of(vec![number(&[0]), number(&[2]), Ty::Never]), number(&[0, 2]));
    assert_eq!(Ty::union_of(vec![number(&[0]), long()]), Ty::anon_union(vec![int(), long()]));
}

#[test]
fn the_ir_boundary_erases_a_subset_to_its_ceilings_positional_union() {
    use salvo_core::ir::build::erase;
    let whole = Ty::anon_union(vec![int(), long(), Ty::named("Double")]);
    assert_eq!(erase(&number(&[0, 1, 2])), whole);
    // A proper subset keeps the ceiling's positions.
    assert_eq!(erase(&number(&[1, 2])), whole);
    // A one-arm subset is its ceiling's union too [union-arm-reading].
    assert_eq!(erase(&number(&[1])), whole);
    assert_eq!(erase(&number(&[0])), whole);
    assert_eq!(erase(&Ty::free_of(vec![Ty::named("Timeout"), Ty::named("Refused")])), Ty::anon_union(vec![Ty::named("Refused"), Ty::named("Timeout")]));
    let nested = Ty::Tuple(vec![number(&[0, 1, 2]), int()]);
    assert_eq!(erase(&nested), Ty::Tuple(vec![whole, int()]));
}

#[test]
fn a_literal_arm_of_the_ceiling_collapses_in_the_erased_union_of_a_proper_subset() {
    use salvo_core::ir::build::erase;
    use salvo_syntax::ast::TypeLit;
    // `type Mode = "a" | "b" | Int`: the two literals share one runtime arm.
    let lit = |v: &str| Ty::Lit(TypeLit::Str(v.to_string()));
    let info = Arc::new(UnionInfo { key: "Mode".to_string(), params: Vec::new(), arms: vec![arm("a", lit("a"), true), arm("b", lit("b"), true), arm("Int", int(), true)], none_arm: false, row: None });
    let mode = |arms: &[usize]| Ty::subset(Ceiling::new(info.clone(), Vec::new()), ArmSet::of(arms.to_vec()));
    let whole = Ty::anon_union(vec![Ty::named("Str"), int()]);
    assert_eq!(erase(&mode(&[0, 1, 2])), whole);
    // A subset that holds two arms is still the ceiling's union. A one-arm subset of a union
    // with a literal arm is its payload, since a declared position is no runtime one there
    // [union-unwrap] [union-arm-reading].
    assert_eq!(erase(&mode(&[0, 2])), whole);
    assert_eq!(mode(&[2]).tagged_arm(), None);
    assert_eq!(erase(&mode(&[2])), int());
    assert_eq!(salvo_core::literal::collapse_ty(&mode(&[0, 2])), whole);
    assert_eq!(salvo_core::literal::runtime_size(&mode(&[0, 2])), 2);
    assert_eq!(salvo_core::literal::runtime_arm(&mode(&[0, 2]), 1), Some(0));
}

#[test]
fn a_type_is_send_and_sync_for_the_language_servers_cache() {
    fn needs<T: Send + Sync + Clone + 'static>() {}
    needs::<Ty>();
}

const WHOLE: &str = "type Shape = Circle | Square\n\
struct Circle { r: Int }\n\
struct Square { s: Int }\n\
type Verdict<T> = Good T | Bad T\n\
type Stops = Timeout | Cancelled\n\
fn keep(s: Shape) [] -> Shape => !s {\n    return s\n}\n\
fn first(n: Number) [] -> Number => !n {\n    return n\n}\n\
fn judge(v: Verdict<Int>, w: Verdict<Str>, s: Stops) [] -> Int {\n    return 0\n}\n";

#[test]
fn a_declared_union_is_its_whole_ceiling_over_the_cached_std() {
    let checked = salvo_testkit::front::check_main(WHOLE);
    assert_eq!(checked.errors(), Vec::<String>::new());
    let sets: Vec<String> = checked.checked.written_types.values().filter(|t| matches!(t, Ty::Subset { .. })).map(|t| t.to_string()).collect();
    for want in ["Shape", "Number", "Verdict<Int>", "Verdict<Str>", "Stops"] {
        assert!(sets.iter().any(|t| t == want), "{want} lowers as a whole-ceiling subset: {sets:?}");
    }
    // The second program reads std's rows from the cache the first one filled.
    let again = salvo_testkit::front::check_main(WHOLE);
    assert_eq!(again.errors(), Vec::<String>::new());
    let (mut a, mut b): (Vec<String>, Vec<String>) = (
        checked.checked.written_types.values().map(|t| t.to_string()).collect(),
        again.checked.written_types.values().map(|t| t.to_string()).collect(),
    );
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

#[test]
fn a_walker_that_rewrites_arms_keeps_the_ceiling_and_its_positions() {
    use salvo_core::ir::build::erase;
    let whole = number(&[0, 1, 2]);
    // A walker with nothing to say leaves the named union itself.
    assert_eq!(whole.rebuild_set(|a| a.clone()), Some(whole.clone()));
    // One that changes an arm keeps the name's arms, tags and positions.
    let long_to_str = |a: &Ty| if *a == long() { Ty::named("Str") } else { a.clone() };
    let rewritten = whole.rebuild_set(long_to_str).unwrap();
    assert!(matches!(&rewritten, Ty::Subset { ceiling, .. } if ceiling.key == "Number"));
    assert_eq!(rewritten.arms(), &[int(), Ty::named("Str"), Ty::named("Double")]);
    assert_ne!(rewritten, whole);
    assert_eq!(rewritten, whole.rebuild_set(long_to_str).unwrap());
    assert_eq!(erase(&rewritten), Ty::anon_union(vec![int(), Ty::named("Str"), Ty::named("Double")]));
    assert_eq!(rewritten.to_string(), "Int | Str | Double");
    // A proper subset keeps the arms it holds, at the ceiling's positions.
    let part = number(&[1, 2]).rebuild_set(long_to_str).unwrap();
    assert_eq!(part.arms(), &[Ty::named("Str"), Ty::named("Double")]);
    assert_eq!(erase(&part), Ty::anon_union(vec![int(), Ty::named("Str"), Ty::named("Double")]));
    // A tag stays a tag, and a later substitution reaches the rewritten payloads.
    let verdict = result_of(Ty::Var("T".to_string()), Ty::named("Str"), &[0, 1]);
    let tagged = verdict.rebuild_set(|a| if let Ty::Tagged { tag, payload } = a { Ty::tagged(tag.clone(), Ty::Tuple(vec![(**payload).clone()])) } else { a.clone() }).unwrap();
    assert_eq!(tagged.arms()[0], Ty::tagged("Ok", Ty::Tuple(vec![Ty::Var("T".to_string())])));
    fn t_is_int(t: &Ty) -> Ty {
        match t {
            Ty::Var(v) if v == "T" => int(),
            Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(t_is_int).collect()),
            other => other.clone(),
        }
    }
    let bound = tagged.map_set(t_is_int).unwrap();
    assert_eq!(bound.arms()[0], Ty::tagged("Ok", Ty::Tuple(vec![int()])));
}

#[test]
fn a_rewritten_ceiling_is_never_another_instantiation_by_accident() {
    // `type Foo<A, B> = X B | Y A`: the arms run against the parameters.
    let info = Arc::new(UnionInfo {
        key: "Foo".to_string(),
        params: vec!["A".to_string(), "B".to_string()],
        arms: vec![arm("X", Ty::Var("B".to_string()), false), arm("Y", Ty::Var("A".to_string()), false)],
        none_arm: false,
        row: None,
    });
    let foo = |a: Ty, b: Ty| Ty::subset(Ceiling::new(info.clone(), vec![a, b]), ArmSet::all(2));
    let marked = |t: Ty| Ty::Tuple(vec![t]);
    // `Foo<(Int), Str>` with the tuple taken off its arms is `X Str | Y Int`: it is
    // `Foo<Int, Str>` again, never `Foo<Str, Int>`.
    let unwrap = |a: &Ty| match a {
        Ty::Tagged { tag, payload } => match payload.as_ref() {
            Ty::Tuple(xs) if xs.len() == 1 => Ty::tagged(tag.clone(), xs[0].clone()),
            _ => a.clone(),
        },
        _ => a.clone(),
    };
    let rewritten = foo(marked(int()), Ty::named("Str")).rebuild_set(unwrap).unwrap();
    assert_eq!(rewritten.arms(), &[Ty::tagged("X", Ty::named("Str")), Ty::tagged("Y", int())]);
    assert_ne!(rewritten, foo(Ty::named("Str"), int()));
    // An arm rewrite no argument explains is a ceiling of its own, equal to
    // no instantiation.
    let odd = foo(int(), Ty::named("Str")).rebuild_set(|a| if let Ty::Tagged { tag, .. } = a { Ty::tagged(tag.clone(), long()) } else { a.clone() }).unwrap();
    assert_eq!(odd.arms(), &[Ty::tagged("X", long()), Ty::tagged("Y", long())]);
    assert_ne!(odd, foo(long(), long()));
    assert_ne!(hash_of(&odd), hash_of(&foo(long(), long())));
    // A rewrite that is a change of arguments is that instantiation.
    let through_args = foo(marked(int()), Ty::named("Str")).rebuild_set(|a| match a {
        Ty::Tuple(xs) if xs.len() == 1 => xs[0].clone(),
        Ty::Tagged { tag, payload } => match payload.as_ref() {
            Ty::Tuple(xs) if xs.len() == 1 => Ty::tagged(tag.clone(), xs[0].clone()),
            _ => a.clone(),
        },
        _ => a.clone(),
    });
    assert_eq!(through_args, Some(foo(int(), Ty::named("Str"))));
}

/// [option-arms] A bare `Option` is the flat optional it reads as, to equality, hashing and the
/// spelling and representation questions alike; a nested one is not its flat view.
#[test]
fn an_option_is_its_flat_optional_to_equality_and_hashing() {
    use std::hash::{Hash, Hasher};
    fn hash(t: &Ty) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        t.hash(&mut h);
        h.finish()
    }
    let opt = Ty::optional(number(&[0, 1]));
    let view = opt.view_ty().into_owned();
    assert_eq!(opt, view);
    assert_eq!(hash(&opt), hash(&view));
    assert!(salvo_core::types::same_but_spelling(&opt, &view));
    assert!(salvo_core::types::no_rebuild(&opt, &view));
    assert!(salvo_core::types::repr_agrees(&opt, &view));
    // `Int??` is two levels of `None`: neither `Int?` nor its flat view.
    let nested = Ty::optional(Ty::optional(int()));
    assert_ne!(nested, Ty::optional(int()));
    assert_ne!(nested, Ty::anon_union(vec![int(), Ty::none()]));
    assert!(nested.nested_option().is_some());
    assert!(Ty::optional(int()).nested_option().is_none());
}

#[test]
fn a_literal_covered_by_an_arm_is_that_arm_narrowed_to_it() {
    // [union-narrow-payload] A path join of `1` and a `Long` on a `Number` is the part
    // `Number.(Int | Long)` with its `Int` arm narrowed to `1`: the literal is kept.
    use salvo_syntax::ast::TypeLit;
    let one = Ty::Lit(TypeLit::Int(1));
    let whole = number(&[0, 1, 2]);
    let part = whole.part_covering(&[one.clone(), long()]).expect("a part covers the literal");
    assert_eq!(part.union_arms().map(|a| a.to_vec()), Some(vec![one.clone(), long()]));
    let Ty::Subset { arms, .. } = &part else { panic!("a subset: {part}") };
    assert_eq!(arms.iter().collect::<Vec<_>>(), vec![0, 1]);
    // Without covering, a literal is no arm of the set.
    assert_eq!(whole.part_holding(&[one, long()]), None);
}

/// [union-model] The checker's anonymous set of arms compares, hashes and prints as those arms in
/// order, and is never a named union's set of the same arms (equal types hash alike, and a set is
/// positioned in its ceiling, which the anonymous set is not).
#[test]
fn an_anonymous_set_is_its_arms_and_no_named_set() {
    let anon = Ty::anon_union(vec![int(), long()]);
    assert!(anon.is_anon_set());
    assert_eq!(anon.union_arms(), Some(&[int(), long()][..]));
    assert_eq!(anon.to_string(), "Int | Long");
    assert_eq!(anon, Ty::anon_union(vec![int(), long()]));
    assert_eq!(hash_of(&anon), hash_of(&Ty::anon_union(vec![int(), long()])));
    assert_ne!(anon, Ty::anon_union(vec![long(), int()]));
    let set = number(&[0, 1]);
    assert_eq!(set.union_arms(), anon.union_arms());
    assert_ne!(anon, set);
    assert_ne!(set, anon);
    // Fewer than two arms are no set.
    assert_eq!(Ty::anon_union(vec![int()]), int());
}

/// [union-model] A walker over a named union keeps its ceiling; one that pairs the arms with
/// something and changes them has no ceiling for them, and is counted as the checker's recovery,
/// which a program with no diagnostic reports as an internal error.
#[test]
fn a_rebuilt_set_keeps_its_ceiling_and_a_paired_rewrite_is_counted() {
    let set = number(&[0, 1]);
    let _ = salvo_core::types::take_recovered();
    let same = set.map_union_arms(|a| a.clone());
    assert_eq!(same, set);
    let paired = set.zip_union_arms(|a, i| if i == 0 { long() } else { a.clone() });
    assert!(paired.is_anon_set(), "{paired:?}");
    assert_eq!(salvo_core::types::take_recovered(), 1);
    assert_eq!(salvo_core::types::take_recovered(), 0);
    let untouched = set.zip_union_arms(|a, _| a.clone());
    assert_eq!(untouched, set);
    assert_eq!(salvo_core::types::take_recovered(), 0);
}
