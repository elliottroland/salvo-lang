// [tag-ir] [tag-erasure] [tag-unit] A tag is its payload at run time: two
// tags over one payload type are two arms (the wrapper is the position), and
// a payload-less tag is the empty struct of its name.

//--- two_tags_over_one_type_are_two_arms
type Verdict<T> = Good T | Bad T

//~ emits: pub fn show(r: &crate::unions::Union2<i32, i32>) -> String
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

//~ emits: pub fn which(r: &crate::unions::Union2<i32, i32>) -> String
fn which(r: Nested) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

//--- literal_payloads_under_two_tags_stay_two_arms
type Verdict<T> = Good T | Bad T
type Lits = Good "a" | Bad "b"

//~ emits: pub fn lit(mut r: crate::unions::Union2<&str, &str>)
fn lit(r: Lits) -> None {}

//--- a_payload_less_tag_is_a_struct

//~ emits: pub struct Timeout {
//~ emits: pub fn pick(mut n: i32) -> crate::unions::Union2<crate::main::Timeout, i32>
fn pick(n: Int) -> Timeout | Int {
    if n == 0 { return Timeout }
    return n
}

type TimeoutOrInt = Timeout | Int
