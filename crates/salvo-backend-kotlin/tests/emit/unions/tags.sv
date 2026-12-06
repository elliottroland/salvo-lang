// [tag-ir] [tag-erasure] [tag-unit] A tag is its payload at run time: two
// tags over one payload type are two arms (the wrapper is the position), and
// a payload-less tag is the empty class of its name.

//--- two_tags_over_one_type_are_two_arms
type Verdict<T> = Good T | Bad T

//~ emits: fun show(r: salvo.Union2<Int, Int>): String
fn show(r: Good Int | Bad Int) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn main() -> None {
    let _a = show(Good 3)
}

//--- nested_tags_erase_to_the_payload
type Verdict<T> = Good T | Bad T
type Nested = Good (Bad Int) | Bad (Good Int)

//~ emits: fun which(r: salvo.Union2<Int, Int>): String
fn which(r: Nested) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

//--- literal_payloads_under_two_tags_stay_two_arms
type Verdict<T> = Good T | Bad T
type Lits = Good "a" | Bad "b"

//~ emits: fun lit(r: salvo.Union2<String, String>)
fn lit(r: Lits) -> None {}

//--- a_payload_less_tag_is_a_class

//~ emits: class Timeout
//~ emits: fun pick(n: Int): salvo.Union2<Timeout, Int>
fn pick(n: Int) -> Timeout | Int {
    if n == 0 { return Timeout }
    return n
}

type TimeoutOrInt = Timeout | Int
