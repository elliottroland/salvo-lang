// [union-tag-param] [union-tag-test] Every spelling of a tag is its union's arm: a nested tag over
// a payload that is the whole union tests the payload's arm at run time, a plain value enters the
// arm it is wanted as, an arm enters the arm of an arm, and nested tags read through level by
// level.

//--- a_nested_tag_tests_the_payload_arm_at_run_time
type Verdict<T> = Good T | Bad T
type IntOrStr = Int | Str

fn g(r: Verdict<Verdict<Int>>) -> Int {
    if r is Good Bad r_good {
        return r_good + 100
    }
    if r is Bad Good r_bad {
        return r_bad + 200
    }
    return 0
}

fn s(r: Verdict<IntOrStr>) -> Str {
    if r is Good Str r_good2 {
        return "good str ${r_good2}"
    }
    return "other"
}

fn main() [use] {
    use StdConsole()
    println(g(Good(Bad(1))))
    println(g(Good(Good(2))))
    println(g(Bad(Good(3))))
    println(g(Bad(Bad(4))))
    println(s(Good("a")))
    println(s(Good(1)))
    println(s(Bad("b")))
}
//= stdout
//= 101
//= 0
//= 203
//= 0
//= good str a
//= other
//= other

//--- a_value_enters_the_arm_it_is_wanted_as
type Verdict<T> = Good T | Bad T

fn inner(v: Good Int) -> Int {
    let Good v_good = v
    return v_good + 1
}

fn outer(v: Good (Good Int)) -> Int {
    let Good v_good2 = v
    let Good n = v_good2
    return n + 2
}

fn main() [use] {
    use StdConsole()
    let a: Good Int = 3
    println(inner(a))
    println(inner(4))
    let b: Good Int = Good(5)
    let c: Good (Good Int) = b
    println(outer(c))
    println(outer(b))
}
//= stdout
//= 4
//= 5
//= 7
//= 7

//--- nested_tags_read_through_level_by_level
type Pair<T> = Left T | Right T

fn deep(x: Left (Left Int)) -> Int {
    let Left x_left = x
    let Left y = x_left
    return y + 10
}

fn deep2(x: Left (Left Int)) -> Int {
    let Left x_left2 = x
    let Left n = x_left2
    return n + 10
}

fn deep3(x: Left Left Int) -> Int {
    let Left x_left3 = x
    let Left n = x_left3
    return n + 1
}

fn main() [use] {
    use StdConsole()
    let v: Left (Left Int) = Left(Left 5)
    println(to_str(deep(v)))
    println(to_str(deep2(v)))
    println(to_str(deep3(v)))
    let w: Left Left Int = Left(Left 7)
    println(to_str(deep2(w)))
}
//= stdout
//= 15
//= 15
//= 6
//= 17
