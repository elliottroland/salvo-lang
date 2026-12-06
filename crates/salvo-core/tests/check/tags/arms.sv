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
    let g: Good Int = Good 3
    let b: Bad Str = Bad "x"
    let _t: Good Int = g
    let _u: Bad Str = b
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
type Verdict<T> = Good T

fn join(c: Bool) [] -> Int {
    //~ error[type-union:tag-payload-conflict]
    let _v = if c { Good 1 } else { Good "a" }
    return 1
}

//--- a_tag_over_a_tag
type Verdict<T> = Good T | Bad T

fn nested(x: Good (Good Int)) [] -> Good Int => !x {
    //~ error[fn-syntax:return-mismatch]
    return x
}

fn nested_back(x: Good Int) [] -> Good (Good Int) => !x {
    //~ error[fn-syntax:return-mismatch]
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
type Verdict<T, E> = Good T | Bad E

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
    //~ error[type-widen:explicit]
    let _w = wide(u)
    //~ error[type-widen:explicit]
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
fn optional_arm() [] -> Good (Int | Str)? { return Good 3 }
fn deep() [] -> Good (Bad (Int | Str)) { return Good(Bad 3) }
fn deep_arm(c: Bool) [] -> Good (Bad (Int | Str)) | None {
    if c { return Good(Bad 3) }
    return None
}
fn most_specific(s: NonEmpty Str) [] -> Good (NonEmpty Str | Str) => !s { return Good s }

fn tag_arm_of_an_inner_tag() [] -> Good (Int | Good Int) {
    return Good(Good 3)
}

fn the_inner_tag_is_no_int() [] -> Good Int {
    //~ error[fn-syntax:return-mismatch]
    return Good(Good 3)
}

type AnyIntStrBool = Int | Str | Bool

//--- a_union_of_tags_is_one_payload_per_tag_through_an_alias

type A = Good Int
type B = Good Str

//~ error[type-union:tag-payload-conflict]
fn through_aliases(u: A | B) [] -> Int { return 1 }

//--- a_union_of_tags_built_by_a_call
type Verdict<T> = Good T

fn both<X, Y>(x: X, y: Y) [] -> X | Y => !x, !y { return x }

fn built() [] -> Int {
    //~ error[type-union:tag-payload-conflict]
    let _u = both(Good 1, Good "a")
    return 1
}

//--- a_tag_over_a_union_is_its_union_where_the_payload_is_read
type Verdict<T, E> = Good T | Bad E

fn plain(n: Int) [] -> Int { return n }
fn wide(g: Good (Int | Str | Bool)) [] -> Int { return 1 }
fn rewrap(u: Good (Int | Str) | Bad Int) [] -> Good (Int | Str | Bool) | Bad Int => !u {
    //~ error[union-tag-payload:nested-conversion]
    return u
}

fn arm_wise(g: Good (Bad Int | Good Int)) [] -> Int {
    //~ error[type-union:no-whole]
    return plain(g)
}

fn widening(g: Good (Int | Str)) [] -> Int {
    //~ error[type-widen:explicit]
    let _w = wide(g)
    return wide(g ::)
}

type AnyIntStrBool = Int | Str | Bool
