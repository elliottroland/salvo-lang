// Pins of the emitted text for the union conversions of ROADMAP 0cf, taken
// before the declared-tags work: each annotation is what is emitted now (the
// collapse at a written type, the re-wrap and the claim arm are corrected,
// and a union passed to a non-union argument collapses with `::`).

//--- a_union_into_a_non_union
// [ir-coerce] [union-collapse] `Ok Int | Err Int` collapses into `Int` at an
// annotated `let`, a typed-local assignment and a generic argument written
// with `::` (the payload of either arm).
fn rr() [] -> Ok Int | Err Int {
    return ok(1)
}

fn main() [] -> None {
    let e: Int = rr()
    //~ emits: val e: Int = salvo.main.rr().let { when (it) { is salvo.Union2.U1<*, *> -> (it.value as Int); is salvo.Union2.U2<*, *> -> (it.value as Int); else -> throw IllegalStateException("salvo: unreachable union arm") } }
    let c: Int = 0
    c = rr()
    //~ emits: c = salvo.main.rr().let { when (it) { is salvo.Union2.U1<*, *> -> (it.value as Int); is salvo.Union2.U2<*, *> -> (it.value as Int); else -> throw IllegalStateException("salvo: unreachable union arm") } }
    let b = Mut List<Int>()
    b.add(rr() ::)
    //~ emits: salvo.std.core.list.addPlatform_(b, salvo.main.rr().let { when (it) { is salvo.Union2.U1<*, *> -> (it.value as Int); is salvo.Union2.U2<*, *> -> (it.value as Int); else -> throw IllegalStateException("salvo: unreachable union arm") } })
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
