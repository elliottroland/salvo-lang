// [var-drop-assign] A union variable takes a value of its declaration once the droppable claims on
// its arms' payloads are dropped, in any arm, and reads as the declaration without them.

//--- an_optional_index_takes_a_plain_int
fn text(o: Int?) [] -> Str {
    return when o {
        is Some n { "${n}" }
        is None { "none" }
    }
}

fn main() [use] {
    use StdConsole()
    let xs = List(10, 20, 30)
    let i = index_of(xs, 20)
    if i is Some n {
        i = n + 1
    }
    println(text(i))
    i = None
    println(text(i))
    i = 7
    println(text(i))
}
//= stdout
//= 2
//= none
//= 7

//--- a_tagged_arm_takes_a_payload_without_its_claim
type Verdict = Good (NonEmpty Str) | Bad Int

fn main() [use] {
    use StdConsole()
    let word = "salvo" as! NonEmpty
    let v: Verdict = Good word
    println(when v {
        is Good s { "good ${s}" }
        is Bad n { "bad ${n}" }
    })
    let plain = "plain"
    v = Good plain
    println(when v {
        is Good s { "good ${s}" }
        is Bad n { "bad ${n}" }
    })
    v = Bad 3
    if v is Bad n { println("bad ${n}") }
}
//= stdout
//= good salvo
//= good plain
//= bad 3

//--- a_conversion_between_unions_of_the_same_arms_converts
type Verdict = Good (NonEmpty Str) | Bad Int
type Plain = Good Str | Bad Int

fn show(p: Plain) [] -> Str {
    return when p {
        is Good s { "good ${s}" }
        is Bad n { "bad ${n}" }
    }
}

fn main() [use] {
    use StdConsole()
    let word = "salvo" as! NonEmpty
    let v: Verdict = Good word
    println(show(v ::))
    let w: Verdict = Bad 4
    println(show(w ::))
}
//= stdout
//= good salvo
//= bad 4
