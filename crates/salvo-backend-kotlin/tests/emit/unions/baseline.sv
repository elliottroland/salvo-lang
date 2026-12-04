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
    //~ emits: val e: Int = salvo.main.rr()
    let c: Int = 0
    c = rr()
    //~ emits: c = salvo.main.rr()
    let b = Mut List<Int>()
    b.add(rr())
    //~ emits: salvo.std.core.list.addPlatform_(b, salvo.main.rr())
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
    //~ emits: val _x: salvo.Union3<Int, Int, String> = y.let { when (it) { is salvo.Union2.U2<*, *> -> salvo.Union3.U3<Int, Int, String>(it.value as String); else -> throw IllegalStateException("salvo: unreachable union arm") } }
}

//--- a_narrowed_claim_enters_the_plain_arm
// [ir-coerce] A narrowed `NonEmpty Str` enters the `Str` arm (the second)
// of `NonEmpty Str | Str`.
fn main() [] -> None {
    let s = "abc"
    if s is NonEmpty {
        let _u: NonEmpty Str | Str = s
        //~ emits: val _u: salvo.Union2<String, String> = salvo.Union2.U2<String, String>(s)
    }
}
