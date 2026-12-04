// Pins of today's emitted text for the open union-conversion defects of
// ROADMAP 0cf, before the declared-tags work fixes them: each annotation is
// what is emitted now, not what should be.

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
// [ir-coerce] The re-wrap pairs arms by type with the tags erased: the
// `Ok Int` arm finds no arm of `Err Int | Ok Int | Str`.
fn y_of(b: Bool) [] -> Ok Int | Str {
    if b { return ok(1) }
    return "s"
}

fn main() [] -> None {
    let y = y_of(true)
    let _x: Err Int | Ok Int | Str = y
    //~ emits: let mut _x: crate::unions::Union3<i32, i32, String> = (match y.clone() { crate::unions::Union2::U1(__v_) => unreachable!("salvo: unreachable union arm"), crate::unions::Union2::U2(__v_) => crate::unions::Union3::U3(__v_), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
}

//--- a_narrowed_claim_enters_the_plain_arm
// [ir-coerce] A narrowed `NonEmpty Str` enters the `Str` arm (the second)
// of `NonEmpty Str | Str`.
fn main() [] -> None {
    let s = "abc"
    if s is NonEmpty {
        let _u: NonEmpty Str | Str = s
        //~ emits: let mut _u: crate::unions::Union2<String, String> = crate::unions::Union2::U2(s.clone());
    }
}
