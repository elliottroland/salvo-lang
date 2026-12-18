// [union-unwrap] A tag is transparent: a tagged value stands where its
// payload is wanted, every tag dropped, operators included; a plain value is
// no tagged one, and a container of tagged values is no container of plain
// ones.

//--- a_tagged_value_passes_as_its_payload
type Verdict<T> = Good T | Bad T

fn plain(n: Int) [] -> Int { return n }

fn passes(g: Good Int, gg: Good (Good Int), gb: Good (Bad Int)) [] -> Int {
    //~ error[union-arm-reading:payload-read]
    //~ error[union-arm-reading:payload-read]
    //~ error[union-arm-reading:payload-read]
    return plain(g) + plain(gg) + plain(gb) + plain(Good 3) + plain(Good(Bad 4))
}

fn call_form() [] -> Int {
    return plain(Good(5)) + plain(Good(Bad(6)))
}

//--- operators_read_the_payload
type Verdict<T> = Good T

fn arithmetic(g: Good Int, gg: Good (Good Int)) [] -> Int {
    return g + 1 + gg * 2 + Good 2 + 3
}

fn compared(g: Good Int) [] -> Bool {
    return g < 5
}

fn precedence() [] -> Int {
    // `Good 2 + 3` is `(Good 2) + 3`: the tag drops at `+`.
    let n: Int = Good 2 + 3
    return n
}

//--- a_plain_value_wraps_into_the_arm_a_tag_is
// [union-tag-param] A bare tag is its union's arm, so a plain payload wraps into it as it does into
// `Verdict<Int>.Good`.
type Verdict<T> = Good T

fn wants(g: Good Int) [] -> Int { return 1 }

fn gives() [] -> Int {
    return wants(3)
}

fn lets() [] -> Int {
    let _g: Good Int = 3
    return 1
}

//--- a_container_of_tagged_values_is_no_container_of_plain_ones
type Verdict<T> = Good T

fn total(xs: List<Int>) [] -> Int { return 1 }

fn lists(xs: List<Good Int>) [] -> Int {
    //~ error[call-resolve:no-overload]
    return total(xs)
}

//--- a_union_of_tags_into_a_plain_parameter_is_arm_wise
type Verdict<T> = Good T | Bad T

fn plain(n: Int) [] -> Int { return n }

fn arms(u: Good Int | Bad Int) [] -> Int {
    //~ error[type-union:no-whole]
    return plain(u)
}

fn collapsed(u: Good Int | Bad Int) [] -> Int {
    //~ error[type-union:no-whole]
    return plain(u ::)
}

//--- a_tagged_value_carries_its_claims_and_arms_to_the_payload
type Verdict<T> = Good T

fn nonempty(xs: NonEmpty List<Int>) [] -> Int { return 1 }
fn plain(xs: List<Int>) [] -> Int { return 2 }
fn either(u: Int | Str) [] -> Int { return 3 }

fn claims() [] -> Int {
    let g = Good(List(1, 2))
    return nonempty(g) + plain(g)
}

fn arms(g: Good (Int | Str)) [] -> Int {
    return either(g)
}

type IntOrStr = Int | Str
