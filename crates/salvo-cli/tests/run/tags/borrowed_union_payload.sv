// [tag-claims] [when-proj-subject] A tag over a borrowed union (a `for` element or a `get` of a
// `List<Bad (Str | Bool)>`) is tested by the arms of the union, as an untagged borrowed union is.

//--- a_borrowed_union_under_a_tag_is_tested_by_its_arms
type StrOrBool = Str | Bool
type Verdict<T> = Bad T | Int

fn f(vs: List<Bad (Str | Bool)>) [Console] -> Int {
    let n = 0
    for v in vs {
        if v is Str {
            println("str ${v}")
            n = n + 1
        }
        if v is Bool v_bool { println("bool ${v_bool}") }
    }
    return n
}

fn k(v: Bad ((Str | Bool) in ?r)) [Console] -> Int {
    if v is Str { println("k str ${v}") } else { println("k other") }
    return 0
}

fn main() [use] {
    use StdConsole()
    let vs: List<Bad (Str | Bool)> = List(Bad("a" :: StrOrBool), Bad(true :: StrOrBool), Bad("b" :: StrOrBool))
    println(f(vs))
    let w = get(vs, 1) ?: unreachable!()
    k(w)
}
//= stdout
//= str a
//= bool true
//= str b
//= 2
//= k other

//--- a_borrow_of_an_arm_enters_the_arm_that_holds_the_borrow
// [union-ceiling] The same arm spelled through its union: the borrow of the arm read from the
// list is rebuilt as the arm over a borrow of its payload.
type StrOrBool = Str | Bool
type Verdict<T> = Bad T | Int

fn k(v: Verdict<StrOrBool in ?r>.Bad) [Console] -> Int {
    if v is Str { println("k str ${v}") } else { println("k other") }
    return 0
}

fn main() [use] {
    use StdConsole()
    let vs: List<Bad (Str | Bool)> = List(Bad("a" :: StrOrBool), Bad(true :: StrOrBool))
    let w = get(vs, 0) ?: unreachable!()
    k(w)
    let x = get(vs, 1) ?: unreachable!()
    k(x)
}
//= stdout
//= k str a
//= k other

//--- a_borrowed_optional_of_a_tag_over_a_union_is_tested_by_its_arms
// [tag-claims] [option-arms] `get` over a list of `Bad (Str | Bool)` answers an optional whose
// payload is held in its union; the tag and the union's arms are read through it.
type StrOrBool = Str | Bool
type Verdict<T> = Bad T | Int

fn f(vs: List<Bad (Str | Bool)>) [Console] -> None {
    let x = get(vs, 0)
    if x is Bad { println("bad") } else { println("none") }
    when y = get(vs, 1) {
        is None { println("no second") }
        is Bad b { println(if b is Bool { "second bool" } else { "second other" }) }
    }
    let z = get(vs, 5)
    if z is None { println("no sixth") }
}

fn main() [use] {
    use StdConsole()
    let vs: List<Bad (Str | Bool)> = List(Bad("a" :: StrOrBool), Bad(true :: StrOrBool))
    f(vs)
}
//= stdout
//= bad
//= second bool
//= no sixth

//--- a_borrowed_optional_of_a_subset_is_matched_by_its_arms
fn g(vs: List<Number.(Int | Long)>) [Console] -> None {
    when z = get(vs, 0) {
        is None { println("none") }
        is Int z_int { println("int ${z_int}") }
        is Long z_long { println("long ${z_long}") }
    }
}

fn main() [use] {
    use StdConsole()
    let vs: List<Number.(Int | Long)> = List<Number.(Int | Long)>(3, 4L)
    g(vs)
    g(List<Number.(Int | Long)>())
}
//= stdout
//= int 3
//= none
