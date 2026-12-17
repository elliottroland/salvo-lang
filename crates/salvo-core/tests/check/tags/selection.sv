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

//--- a_when_over_a_union_of_unions_names_every_tag
type Verdict<T> = Good T | Bad T

fn g(r: Verdict<Verdict<Int>>) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

// [union-tag-test] A nested tag over a payload that is the whole union tests the payload's arm
// at run time, as `is Some None` does; the check narrows to that arm's payload.
fn nested(r: Verdict<Verdict<Int>>) -> Int {
    if r is Good Bad r_good {
        //~ type[Verdict.Good Verdict<Int>]
        type?(r)
        return r_good + 1
    }
    //~ type[Verdict<Verdict<Int>>]
    type?(r)
    return 0
}

// A `when` arm does not reach into a tag's payload yet (`is Good Bad`, `is Good Str`): each such
// arm matches no arm of the subject.
fn nested_when(r: Verdict<Verdict<Int>>) -> Str {
    //~ error[when-exhaustive:missing-arms]
    return when r {
        //~ error[when-exhaustive:dead-branch]
        is Good Bad { "good bad" }
        //~ error[when-exhaustive:dead-branch]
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

//--- a_check_on_a_lone_tag_over_a_union_tests_the_payload_union
// A lone tag over a union reads as its payload union: a check of one of its arms is a test of
// that union, the value staying in its tag [union-unwrap].
type StrOrBool = Str | Bool
type Verdict<T> = Bad T | Int

fn f(r: Bad (Str | Bool)) -> Str {
    if r is Str { return "str" }
    if r is Bad { return "bad" }
    return "bool"
}

fn g(x: Bad (Str | Bool) | Int) -> Str {
    if x is Int { return "int" }
    if x is Str { return "str" }
    return "bool"
}

fn h(r: Bad (Str | Bool)) -> Str {
    if r is Str {
        //~ type[Verdict.Bad StrOrBool.Str]
        type?(r)
        return "str"
    }
    //~ type[Verdict.Bad StrOrBool.Bool]
    type?(r)
    return "bool"
}

//--- a_check_the_payload_union_never_passes_is_refused
type StrOrBool = Str | Bool
type Verdict<T> = Bad T | Int

fn f(r: Bad (Str | Bool)) -> Str {
    //~ error[is-union:no-arm-matches]
    if r is Int { return "int" }
    return "other"
}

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
