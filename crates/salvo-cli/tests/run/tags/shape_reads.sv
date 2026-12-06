// [union-unwrap] A reader of a value's shape sees through its tags: a
// subscript, a tuple index or pattern, a struct pattern, a call through a
// tagged fn value, and an operand's numeric class are the payload's.

//--- shape_readers_see_through_tags
type Verdict<T> = Good T | Bad T

struct P {
    name: Str,
    n: Int
}

fn third(g: Good Array<Int>) -> Int {
    return g[2]
}

fn of_array(...xs: Array<Int>) -> Int => !xs {
    return third(Good(xs))
}

fn pair_sum(g: Good (Int, Int)) -> Int {
    let (a, b) = g
    return g.0 + a + b
}

fn deep(g: Good (Bad (Int, Str))) -> Str {
    return g.1
}

fn count(g: Good P) -> Int {
    let { name: _, n } = g
    return n
}

fn widened(g: Good Int, l: Long) -> Long {
    return g + l
}

fn main() [use] -> None {
    use StdConsole()
    println(of_array(10, 20, 30))
    println(pair_sum(Good((1, 2))))
    println(deep(Good(Bad((7, "seven")))))
    println(count(Good(P { name: "p", n: 4 })))
    println(widened(Good(3), 4L))
}
//= stdout
//= 30
//= 4
//= seven
//= 4
//= 7
