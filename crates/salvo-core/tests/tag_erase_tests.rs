//! [tag-erasure] What a tag becomes where the checker's types meet the IR:
//! a tag is its payload, the wrapper tag stays only where two arms of a
//! union would otherwise be equal, and only the outermost one. The checker's
//! diagnostics are test data (`tests/check/tags/`); these read `erase` and
//! the literal layout directly, since a payload carrying `Mut` or `proj` is
//! refused by the checker until its readers see through tags.

use salvo_core::ir::build::erase;
use salvo_core::{Qual, Ty};

fn int() -> Ty {
    Ty::named("Int")
}

fn tagged(tag: &str, payload: Ty) -> Ty {
    Ty::tagged(tag, payload)
}

fn claim(name: &str) -> Vec<Qual> {
    vec![Qual::plain(name, Vec::new())]
}

#[test]
fn a_lone_tag_is_its_payload() {
    assert_eq!(erase(&tagged("Good", int())), int());
    assert_eq!(erase(&tagged("Good", tagged("Bad", int()))), int());
}

#[test]
fn a_payload_less_tag_is_the_empty_struct_of_its_name() {
    assert_eq!(erase(&tagged("Timeout", Ty::unit_payload())), Ty::named("Timeout"));
    assert_eq!(erase(&tagged("Good", tagged("Timeout", Ty::unit_payload()))), Ty::named("Timeout"));
}

#[test]
fn arms_that_erase_apart_lose_their_tags() {
    let union = Ty::union_of(vec![tagged("Good", int()), tagged("Bad", Ty::named("Str"))]);
    assert_eq!(erase(&union), Ty::anon_union(vec![int(), Ty::named("Str")]));
}

#[test]
fn two_arms_that_erase_alike_keep_their_tags() {
    let union = Ty::union_of(vec![tagged("Good", int()), tagged("Bad", int())]);
    assert_eq!(erase(&union), Ty::anon_union(vec![int().qualify(claim("Good")), int().qualify(claim("Bad"))]));
}

#[test]
fn only_the_outermost_tag_is_kept() {
    let union = Ty::union_of(vec![tagged("Good", tagged("Bad", int())), tagged("Bad", tagged("Good", int()))]);
    assert_eq!(erase(&union), Ty::anon_union(vec![int().qualify(claim("Good")), int().qualify(claim("Bad"))]));
}

#[test]
fn a_plain_arm_beside_two_tagged_arms_stays_plain() {
    let union = Ty::union_of(vec![tagged("Good", int()), tagged("Bad", int()), int()]);
    assert_eq!(erase(&union), Ty::anon_union(vec![int().qualify(claim("Good")), int().qualify(claim("Bad")), int()]));
}

#[test]
fn a_payload_union_stays_one_arm() {
    let payload = Ty::union_of(vec![Ty::named("Str"), Ty::named("Bool")]);
    let union = Ty::union_of(vec![tagged("Bad", payload.clone()), int()]);
    assert_eq!(erase(&union), Ty::anon_union(vec![payload, int()]));
}

#[test]
fn mut_and_proj_stay_flat_inside_the_wrapper() {
    for claim_name in ["Mut", "proj"] {
        let payload = Ty::named("Lines").qualify(claim(claim_name));
        let union = Ty::anon_union(vec![tagged("Good", payload.clone()), tagged("Bad", payload.clone())]);
        let erased = erase(&union);
        let Some(arms) = erased.set_arms() else { panic!("{erased}") };
        for (arm, tag) in arms.iter().zip(["Good", "Bad"]) {
            let Ty::Qualified { quals, base } = arm else { panic!("{arm}") };
            let mut names: Vec<&str> = quals.iter().map(|q| q.name.as_str()).collect();
            names.sort();
            let mut want = vec![claim_name, tag];
            want.sort();
            assert_eq!(names, want, "{arm}");
            assert_eq!(**base, Ty::named("Lines"));
        }
    }
}

#[test]
fn a_tagged_none_is_the_unit_not_the_absent_arm() {
    let union = Ty::anon_union(vec![tagged("Good", Ty::none()), int()]);
    assert_eq!(erase(&union), Ty::anon_union(vec![Ty::none().qualify(claim("Good")), int()]));
}

#[test]
fn literals_under_two_tags_are_two_arms() {
    use salvo_syntax::ast::TypeLit;
    let lit = |s: &str| Ty::Lit(TypeLit::Str(s.to_string()));
    let union = Ty::union_of(vec![tagged("Good", lit("a")), tagged("Bad", lit("b"))]);
    assert_eq!(salvo_core::literal::runtime_size(&union), 2);
    assert_eq!(salvo_core::literal::collapse_ty(&union), Ty::anon_union(vec![tagged("Good", Ty::named("Str")), tagged("Bad", Ty::named("Str"))]));
    assert_eq!(erase(&union), Ty::anon_union(vec![Ty::named("Str").qualify(claim("Good")), Ty::named("Str").qualify(claim("Bad"))]));
}

#[test]
fn literals_under_one_tag_collapse_inside_it() {
    use salvo_syntax::ast::TypeLit;
    let lit = |s: &str| Ty::Lit(TypeLit::Str(s.to_string()));
    let union = Ty::union_of(vec![tagged("Good", Ty::union_of(vec![lit("a"), lit("b")])), int()]);
    assert_eq!(erase(&union), Ty::anon_union(vec![Ty::named("Str"), int()]));
}

#[test]
fn a_claim_written_over_a_tag_does_not_hide_the_tag() {
    let arm = |tag: &str| Ty::Qualified { quals: claim("NonEmpty"), base: Box::new(tagged(tag, Ty::named("Str"))) };
    let union = Ty::anon_union(vec![arm("Good"), arm("Bad")]);
    assert_eq!(erase(&union), Ty::anon_union(vec![Ty::named("Str").qualify(claim("Good")), Ty::named("Str").qualify(claim("Bad"))]));
}
