// [op-equality] [op-optional-operand] std's `eq` over two optionals: `None`
// equals only `None`, and two present values compare by their type's own
// `eq`, so `==` takes a `Str?` or an `Int?` on either side without narrowing
// (user decision 2026-11-14). Where both operands are certainly present the
// type's own `eq` is the more specific overload and is what runs.
//
// Compile-and-run data ([test-run-data]).

//--- comparing_with_a_possibly_absent_string
fn word(s: Str, at: Int, n: Int) -> proj(s) Str? {
    return s.substr(at, at + n)
}

fn main() [use] -> None {
    use StdConsole()
    let text = "a false start"
    let maybe_str = word(text, 2, 5)
    let gone = word(text, 20, 5)
    println("${"false" == maybe_str} ${"true" == maybe_str} ${"false" == gone}")
    println("${maybe_str == "false"} ${maybe_str != "false"} ${gone != "false"}")
    println("${gone == None} ${maybe_str == None} ${maybe_str != None}")
    println("${maybe_str == word(text, 2, 5)} ${gone == word(text, 30, 1)}")
}
//= stdout
//= true false false
//= true false true
//= true false true
//= true true

//--- comparing_two_optional_ints
fn main() [use] -> None {
    use StdConsole()
    let a: Int? = 3
    let b: Int? = 3
    let c: Int? = 4
    let none: Int? = None
    let other: Int? = None
    println("${a == b} ${a == c} ${a != c} ${a == none} ${none == a}")
    println("${none == other} ${none != other} ${none == None} ${a == 3} ${none == 3}")
    // Two certainly present values take `Int`'s own `eq`.
    println("${1 == 2} ${2 == 2}")
}
//= stdout
//= true false true false false
//= true false true true false
//= false true

//--- optionals_of_a_type_of_your_own
// The `eq` inside is the struct's own, found where `==` is written.
struct Point {
    x: Int,
    y: Int
}

fn eq(a: Point, b: Point) [] -> Bool => a, b {
    return a.x == b.x && a.y == b.y
}

fn find(at: Int) [] -> Point? {
    if at < 0 {
        return None
    }
    return Point { x: at, y: at }
}

fn main() [use] -> None {
    use StdConsole()
    println("${find(1) == find(1)} ${find(1) == find(2)} ${find(-1) == find(-2)} ${find(-1) == find(1)}")
}
//= stdout
//= true false true false
