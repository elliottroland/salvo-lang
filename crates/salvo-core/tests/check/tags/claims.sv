// [tag-claims] [union-unwrap] Claims live inside a tag: a claim written
// outside a tag is the same type as one written inside it, and a tag is
// transparent to every claim reader.

//--- the_two_spellings_are_one_type
type Verdict<T> = Good T | Bad T

fn inside(x: Good NonEmpty List<Int>) [] -> Int {
    type!(x: NonEmpty Good List<Int>)
    type!(x: Good NonEmpty List<Int>)
    return 1
}

fn outside(x: NonEmpty Good List<Int>) [] -> Int {
    type!(x: NonEmpty Good List<Int>)
    type!(x: Good NonEmpty List<Int>)
    return 1
}

fn grouped(x: NonEmpty (Good List<Int>)) [] -> Int {
    type!(x: Good NonEmpty List<Int>)
    return 1
}

fn assignable_both_ways(a: Good NonEmpty List<Int>, b: NonEmpty Good List<Int>) [] -> Int {
    return takes_inside(b) + takes_outside(a)
}

fn takes_inside(x: Good NonEmpty List<Int>) [] -> Int { return 1 }
fn takes_outside(x: NonEmpty Good List<Int>) [] -> Int { return 1 }

fn tags_keep_their_order(x: Good Bad NonEmpty List<Int>) [] -> Int {
    type!(x: Good Bad NonEmpty List<Int>)
    type!(x: NonEmpty Good Bad List<Int>)
    return 1
}

//--- the_spellings_are_not_other_types
type Verdict<T> = Good T | Bad T

fn wants_good(x: Good NonEmpty List<Int>) [] -> Int { return 1 }
fn wants_bad(x: Bad NonEmpty List<Int>) [] -> Int { return 1 }

fn another_tag(x: NonEmpty Good List<Int>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return wants_bad(x)
}

fn tag_order(x: Good Bad List<Int>, y: Bad Good List<Int>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return wants_nested(x) + wants_nested(y)
}

fn wants_nested(x: Good Bad List<Int>) [] -> Int { return 1 }

//--- a_claim_is_not_lost_inside_a_tag
type Verdict<T> = Good T

fn wants_claimed(x: Good NonEmpty List<Int>) [] -> Int { return 1 }

fn claim_missing(x: Good List<Int>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return wants_claimed(x)
}

fn claim_present(x: NonEmpty Good List<Int>) [] -> Int {
    return wants_claimed(x)
}

//--- a_tagged_claimed_value_passes_where_the_payload_is_wanted
type Verdict<T> = Good T

fn wants_claimed(x: NonEmpty List<Int>) [] -> Int { return 1 }
fn wants_plain(x: List<Int>) [] -> Int { return 1 }

fn inside(x: Good NonEmpty List<Int>) [] -> Int {
    return wants_claimed(x) + wants_plain(x)
}

fn outside(x: NonEmpty Good List<Int>) [] -> Int {
    return wants_claimed(x) + wants_plain(x)
}

fn a_claim_is_still_needed(x: Good List<Int>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return wants_claimed(x)
}

//--- a_claim_on_a_grouped_tag_is_the_claim_inside
type Verdict<T> = Good T

fn wants_str(s: NonEmpty Str) [] -> Int { return 1 }
fn wants_list(xs: NonEmpty List<Int>) [] -> Int { return 1 }

fn grouped_str(s: NonEmpty (Good Str)) [] -> Int {
    type!(s: Good NonEmpty Str)
    return wants_str(s)
}

fn grouped_list(xs: NonEmpty (Good List<Int>)) [] -> Int {
    type!(xs: NonEmpty Good List<Int>)
    return wants_list(xs)
}

fn grouped_tags(xs: NonEmpty (Good (Good List<Int>))) [] -> Int {
    type!(xs: Good Good NonEmpty List<Int>)
    return wants_list(xs)
}

//--- a_claim_on_a_tag_is_refused_like_a_claim_on_its_payload
type Verdict<T> = Good T

fn plain(x: Good List<Int>) [] -> Int {
    //~ error[qual-retype:not-carried]
    let _y = x :: NonEmpty
    return 1
}
