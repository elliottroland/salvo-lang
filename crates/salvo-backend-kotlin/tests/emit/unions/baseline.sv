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
    //~ emits: val _x: salvo.Union2<String, Int> = y.let { when (it) { is salvo.Union2.U1<*, *> -> salvo.Union2.U2<String, Int>(it.value as Int); is salvo.Union2.U2<*, *> -> salvo.Union2.U1<String, Int>(it.value as String); else -> throw IllegalStateException("salvo: unreachable union arm") } }
}

//--- a_narrowed_claim_enters_its_own_arm
// [union-arm-entry] A narrowed `NonEmpty Str` is the payload of the arm tagged `Full`
// of `Text`.
type Text = Full NonEmpty Str | Plain Str

fn main() [] -> None {
    let s = "abc"
    if s is NonEmpty {
        let _u: Text = Full s
        //~ emits: val _u: salvo.Union2<String, String> = salvo.Union2.U1<String, String>(s)
    }
}
