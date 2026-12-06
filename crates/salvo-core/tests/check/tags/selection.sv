// [union-tag-test] `is Tag` and a `when` arm select the arms over a tag.

//--- is_selects_an_arm_by_its_tag
type Verdict<T> = Good T | Bad T

fn f(r: Good Int | Bad Int) -> Int {
    if r is Good { return 1 }
    return 2
}

fn g(r: Good Int | Bad Int) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

//--- a_when_over_two_tags_is_exhaustive_by_tag
type Verdict<T> = Good T | Bad T

fn g(r: Good Int | Bad Int) -> Str {
    //~ error[when-exhaustive:missing-arms]
    return when r {
        is Good { "good" }
    }
}

//--- a_nested_check_names_every_tag
type Verdict<T, E> = Good T | Bad E

fn g(r: Good (Bad Int) | Bad (Good Int)) -> Str {
    return when r {
        is Good Bad { "good bad" }
        is Bad Good { "bad good" }
    }
}

//--- a_tag_that_is_not_in_the_union_matches_no_arm
type Verdict<T> = Good T | Bad T | Other2 T

fn g(r: Good Int | Bad Int) -> Int {
    //~ error[is-union:no-arm-matches]
    if r is Other2 { return 1 }
    return 2
}

//--- a_value_of_one_tag_is_never_another
type Verdict<T> = Good T | Bad T

fn g(r: Good Int) -> Int {
    //~ error[is-union:no-arm-matches]
    if r is Bad { return 1 }
    return 2
}

//--- a_unit_tag_value_is_never_another_tag
type Stops = Timeout | Cancelled

fn g() -> Int {
    let t = Timeout
    //~ error[is-union:no-arm-matches]
    if t is Cancelled { return 1 }
    return 2
}

//--- a_check_on_a_lone_tag_over_a_union_is_refused
// A lone tag over a union holds its payload union; testing an arm of it
// inside the tag is not built yet.
type Verdict<T> = Bad T | Int

fn f(r: Bad (Str | Bool)) -> Str {
    //~ error[union-tag-test:payload-union]
    if r is Str { return "str" }
    if r is Bad { return "bad" }
    return "bool"
}

fn g(x: Bad (Str | Bool) | Int) -> Str {
    if x is Int { return "int" }
    //~ error[union-tag-test:payload-union]
    if x is Str { return "str" }
    return "bool"
}

type StrOrBool = Str | Bool

//--- a_check_its_payload_decides_on_a_lone_tag
type Verdict<T> = Good T

fn h(r: Good Int) -> Str {
    if r is Int { return "int" }
    //~ error[is-union:no-arm-matches]
    if r is Str { return "str" }
    //~ error[is-union:no-arm-matches]
    if r is None { return "none" }
    return "x"
}
