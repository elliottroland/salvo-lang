// [union-arm-reading] A reader of a value's shape reads a bound payload: a subscript, a tuple
// index or pattern, a struct pattern and an operand's numeric class are the payload's once
// `let Good p = g` binds it.

//--- shape_readers_read_a_bound_payload
type Verdict<T> = Good T | Bad T

struct P {
    name: Str,
    n: Int
}

fn third(g: Good Array<Int>) -> Int {
    let Good xs = g
    return xs[2]
}

fn of_array(...xs: Array<Int>) -> Int => !xs {
    return third(Good(xs))
}

fn pair_sum(g: Good (Int, Int)) -> Int {
    let Good p = g
    let (a, b) = p
    return p.0 + a + b
}

fn deep(g: Good (Bad (Int, Str))) -> Str {
    let Good b = g
    let Bad t = b
    return copy(t.1)
}

fn count(g: Good P) -> Int {
    let Good p = g
    let { name: _, n } = p
    return n
}

fn widened(g: Good Int, l: Long) -> Long {
    let Good n = g
    return n + l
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
