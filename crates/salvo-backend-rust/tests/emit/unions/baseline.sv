// Pins of the emitted text for the union conversions of ROADMAP 0cf, taken
// before the declared-tags work: each annotation is what is emitted now (the
// re-wrap and the claim arm are corrected).

//--- a_rewrap_across_tags
// [ir-coerce] [union-arm-entry] The re-wrap spells the core's arm map: the
// `Yes Int` arm enters the `Yes Int` arm (the second) of `Other Str | Yes Int`.
type Answer = Yes Int | Other Str
type Swapped = Other Str | Yes Int

fn y_of(b: Bool) [] -> Answer {
    if b { return 1 }
    return "s"
}

fn main() [] -> None {
    let y = y_of(true)
    let _x: Swapped = y
    //~ emits: let mut _x: crate::unions::Union2<String, i32> = (match y.clone() { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U2(__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U1(__v_), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") });
}

//--- a_narrowed_claim_enters_its_own_arm
// [union-arm-entry] A narrowed `NonEmpty Str` is the payload of the arm tagged `Full`
// of `Text`.
type Text = Full NonEmpty Str | Plain Str

fn main() [] -> None {
    let s = "abc"
    if s is NonEmpty {
        let _u: Text = Full s
        //~ emits: let mut _u: crate::unions::Union2<String, String> = crate::unions::Union2::U1(s.clone());
    }
}
