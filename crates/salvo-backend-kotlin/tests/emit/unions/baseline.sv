// Pins of the emitted text for the union conversions of ROADMAP 0cf, taken
// before the declared-tags work: each annotation is what is emitted now (the
// re-wrap and the claim arm are corrected).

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
    //~ emits: val _x: salvo.Union3<Int, Int, String> = y.let { when (it) { is salvo.Union2.U1<*, *> -> salvo.Union3.U2<Int, Int, String>(it.value as Int); is salvo.Union2.U2<*, *> -> salvo.Union3.U3<Int, Int, String>(it.value as String); else -> throw IllegalStateException("salvo: unreachable union arm") } }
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
