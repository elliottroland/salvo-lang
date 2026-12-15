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
        if v is Bool { println("bool ${v}") }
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
