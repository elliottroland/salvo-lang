// [union-tag-type] [type-union] A tag is a union arm told apart by its tag: two
// tags over one payload type are two arms, one tag over two payload types is
// refused, and a tag over a tag is a different type from the payload's tag.
// Test tags are named apart from std's `Ok` and `Err`.

//--- a_tag_is_an_arm
type Verdict<T, E> = Good T | Bad E

fn outcome(ok: Bool) [] -> Good Int | Bad Str {
    if ok {
        return Good 3
    }
    return Bad "no"
}

fn same_payload(ok: Bool) [] -> Good Int | Bad Int {
    if ok {
        return Good 3
    }
    return Bad 4
}

fn applied() [] -> Int {
    let g: Verdict<Int, Str>.Good Int = Good 3
    let b: Verdict<Int, Str>.Bad Str = Bad "x"
    let _t: Verdict<Int, Str>.Good Int = g
    let _u: Verdict<Int, Str>.Bad Str = b
    return 1
}

//--- one_tag_with_two_payload_types
type Verdict<T> = Good T

//~ error[type-union:tag-payload-conflict]
fn conflict(u: Good Int | Good Str) [] -> Int { return 1 }

// A union's payload is one payload: `Good (Int | Str)` is one arm.
fn one_arm(u: Good (Int | Str) | None) [] -> Int { return 2 }

type IntOrStr = Int | Str

//--- a_join_of_one_tag_over_two_payloads
// [union-join] One tag over two payloads joins as the tag over the payloads'
// join, as the payloads would without it.
type Verdict<T> = Good T
type IntOrStr = Int | Str

fn join(c: Bool) [] -> Int {
    let _v = if c { Good 1 } else { Good "a" }
    //~ type[Good IntOrStr]
    type?(_v)
    return 1
}

fn claims(c: Bool, a: Good NonEmpty List<Int>, b: Good List<Int>) -> Int {
    let g = if c { a } else { b }
    //~ type[Verdict.Good List<Int>]
    type?(g)
    // The join keeps only the claims every path holds.
    //~ error[call-resolve:no-overload]
    return first_of(g)
}

fn first_of(xs: Good NonEmpty List<Int>) -> Int { return 1 }

//--- a_join_of_one_tag_over_payloads_no_union_holds
type Verdict<T> = Good T

fn join(c: Bool) [] -> Int {
    //~ error[union-join:none]
    let _v = if c { Good 1 } else { Good "a" }
    return 1
}

//--- a_tag_over_a_tag
type Verdict<T> = Good T | Bad T

fn nested(x: Good (Good Int)) [] -> Good Int => !x {
    //~ error[fn-syntax:return-mismatch]
    //~ error[union-arm-reading:payload-read]
    return x
}

// A tag over a tag is the union at the payload `Good Int`; the value wraps into it as any payload does.
fn nested_back(x: Good Int) [] -> Good (Good Int) => !x {
    return x
}

fn written_twice(x: Good Good Int) [] -> Good (Good Int) => !x { return x }

fn applied_twice() [] -> Good (Good Int) { return Good(Good 3) }

fn applied_once() [] -> Good Int {
    //~ error[fn-syntax:return-mismatch]
    return Good(Good 3)
}

//--- different_tags_over_tags
type Verdict<T> = Good T | Bad T

fn swap(x: Good (Bad Int)) [] -> Bad (Good Int) => !x {
    //~ error[fn-syntax:return-mismatch]
    return x
}

fn same(x: Good (Bad Int)) [] -> Good (Bad Int) => !x { return x }

//--- a_tag_over_a_union_payload
type Verdict = Good Int | Bad StrOrBool

fn wrapped() [] -> Bad (Str | Bool) {
    return Bad "x"
}

fn wrapped_flag() [] -> Bad (Str | Bool) { return Bad true }

fn not_a_payload_arm() [] -> Bad (Str | Bool) {
    //~ error[fn-syntax:return-mismatch]
    return Bad 3
}

fn into_a_union() [] -> Good Int | Bad (Str | Bool) {
    return Bad "x"
}

type StrOrBool = Str | Bool

//--- two_tags_over_one_payload_through_a_conversion
type Verdicts = Good Int | Bad Int | Str

fn wide(v: Good Int | Bad Int | Str) [] -> Int { return 1 }
fn narrow_back(v: Good Int | Bad Int) [] -> Int { return 2 }
fn reorder(v: Bad Int | Good Int | Str) [] -> Int { return 3 }

fn convert(u: Good Int | Bad Int) [] -> Int {
    // One ceiling, `Verdicts`: the subset widens by itself, in any order.
    let _w = wide(u)
    let _r = reorder(u)
    return wide(u ::) + reorder(u ::) + narrow_back(u)
}

fn lone(g: Good Int, b: Bad Int) [] -> Int {
    return wide(g) + wide(b)
}

//--- a_payload_converts_where_it_enters_another_payload_type
type Verdict<T> = Good T | Bad T | Int

fn widen(g: Good (Int | Str)) [] -> Good (Int | Str | Bool) => !g { return g }
fn reorder(g: Good (Int | Str)) [] -> Good (Str | Int) => !g { return g }
fn optional() [] -> Good (Int?) { return Good 3 }
fn optional_arm() [] -> (Good (Int | Str))? { return Good 3 }
fn deep() [] -> Good (Bad (Int | Str)) { return Good(Bad 3) }
fn deep_arm(c: Bool) [] -> Good (Bad (Int | Str)) | None {
    if c { return Good(Bad 3) }
    return None
}
type Text = Full NonEmpty Str | Plain Str
fn most_specific(s: NonEmpty Str) [] -> Good Text => !s { return Good(Full s) }

fn tag_arm_of_an_inner_tag() [] -> Good (Int | Good Int) {
    return Good(Good 3)
}

fn the_inner_tag_is_no_int() [] -> Good Int {
    //~ error[fn-syntax:return-mismatch]
    return Good(Good 3)
}

type AnyIntStrBool = Int | Str | Bool

//--- two_one_arm_unions_written_together_are_a_free_union
// [union-nominal] A one-arm union is its own type, not its tag: `A | B` is a set of two
// named unions, which no value can be.

type A = Good Int
type B = Good Str

//~ error[union-set:none]
fn through_aliases(u: A | B) [] -> Int { return 1 }

//--- a_tag_over_a_union_is_its_union_where_the_payload_is_read
type Verdict<T, E> = Good T | Bad E

fn plain(n: Int) [] -> Int { return n }
fn wide(g: Verdict<AnyIntStrBool, Int>.Good) [] -> Int { return 1 }
fn rewrap(u: Good (Int | Str) | Bad Int) [] -> Good (Int | Str | Bool) | Bad Int => !u {
    return u
}

fn arm_wise(g: Verdict<Verdict<Int, Int>, Int>.Good) [] -> Int {
    //~ error[type-union:no-whole]
    return plain(g)
}

fn widening(g: Verdict<AnyIntStrBool.(Int | Str), Int>.Good) [] -> Int {
    let _w = wide(g)
    return wide(g ::)
}

type AnyIntStrBool = Int | Str | Bool
