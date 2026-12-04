// Pins of the emitted text for the union conversions of ROADMAP 0cf, taken
// before the declared-tags work: each annotation is what is emitted now (the
// collapse is still open; the re-wrap and the claim arm are corrected).

//--- a_union_into_a_non_union_passes_through
// [ir-coerce] Nothing converts `Ok Int | Err Int` at an annotated `let`, a
// typed-local assignment or a generic argument.
fn rr() [] -> Ok Int | Err Int {
    return ok(1)
}

fn main() [] -> None {
    let e: Int = rr()
    //~ emits: let mut e: i32 = crate::rr();
    let c: Int = 0
    c = rr()
    //~ emits: c = crate::rr();
    let b = Mut List<Int>()
    b.add(rr())
    //~ emits: crate::std_core_list::add_platform_::<i32>(&mut b, crate::rr());
    let _n = e + c + b.size()
}

//--- a_rewrap_across_tags
// [ir-coerce] [union-arm-entry] The re-wrap spells the core's arm map: the
// `Ok Int` arm enters the `Ok Int` arm (the second) of `Err Int | Ok Int |
// Str`.
fn y_of(b: Bool) [] -> Ok Int | Str {
    if b { return ok(1) }
    return "s"
}

fn main() [] -> None {
    let y = y_of(true)
    let _x: Err Int | Ok Int | Str = y
    //~ emits: let mut _x: crate::unions::Union3<i32, i32, String> = (match y.clone() { crate::unions::Union2::U1(__v_) => crate::unions::Union3::U2(__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union3::U3(__v_), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
}

//--- a_narrowed_claim_enters_its_own_arm
// [union-arm-entry] A narrowed `NonEmpty Str` enters the `NonEmpty Str` arm
// (the first) of `NonEmpty Str | Str`.
fn main() [] -> None {
    let s = "abc"
    if s is NonEmpty {
        let _u: NonEmpty Str | Str = s
        //~ emits: let mut _u: crate::unions::Union2<String, String> = crate::unions::Union2::U1(s.clone());
    }
}
