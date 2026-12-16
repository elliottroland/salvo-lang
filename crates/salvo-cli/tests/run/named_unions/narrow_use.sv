// [union-narrow] [union-unwrap] `is` narrows a set to a subset of its ceiling; a one-arm
// subset (`Number.Int`) reads as its payload where one is wanted (an operand, a field read, a
// call argument) and is written through where it is narrowed (a step, `=`, `+=`).

//--- a_narrowed_one_arm_subset_is_used_as_its_payload
struct Pt { x: Int, y: Int }
type Shape = Pt | Str | List<Int>
type Number = Int | Long | Double

fn plus_one(n: Number) -> Int {
    if n is Int {
        return n + 1
    }
    return 0
}

fn as_argument(n: Number) -> Int {
    if n is Int {
        return by_value(n) + n
    }
    return 0
}

fn by_value(n: Int) -> Int {
    return n * 10
}

fn use_all(s: Shape) -> Int {
    if s is Pt {
        let m = s
        return s.x + s.y + m.x
    }
    if s is Str {
        let t: Str = s
        return size(s) + size(t) + (if s == "ab" { 100 } else { 0 })
    }
    if s is List<Int> {
        let total = 0
        for e in s {
            total += e
        }
        return total + size(s)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println(plus_one(41))
    println(plus_one(2.5))
    println(as_argument(3))
    println(use_all(Pt { x: 1, y: 2 }))
    println(use_all("ab"))
    println(use_all(List(5, 6, 7)))
    let s: Shape = "q"
    if s is Str {
        println("s=${s} ${s}!")
    }
}
//= stdout
//= 42
//= 0
//= 33
//= 4
//= 104
//= 21
//= s=q q!

//--- a_narrowed_one_arm_subset_is_written_through
type Number = Int | Long | Double

fn show(n: Number) -> Str {
    return when n {
        is Int { "int ${n}" }
        is Long { "long ${n}" }
        is Double { "double ${n}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let x: Number = 3
    if x is Int {
        x += 1
        x++
        println(x + 1)
    }
    println(show(x))
    let w: Number = 10
    if w is Int {
        let old = w++
        let fresh = ++w
        println("${old} ${fresh} ${w}")
    }
    println(show(w))
    let y: Number = 4L
    if y is Int | Long {
        y = 9L
        println(show(y))
    }
    println(show(y))
    let z: Number = 1
    if z is Int {
        z = 2.5
    }
    println(show(z))
    let n: Number = 0
    let i = 0
    while i < 3 {
        if n is Int {
            n += 2
        }
        i++
    }
    println(show(n))
}
//= stdout
//= 6
//= int 5
//= 10 12 12
//= int 12
//= long 9
//= long 9
//= double 2.5
//= int 6

//--- the_else_side_of_a_narrowing_is_the_rest
type Number = Int | Long | Double

fn rest(n: Number) -> Str {
    if n is Int | Long {
        return "small"
    } else {
        let Double n_double = n
        return "wide ${n_double}"
    }
}

fn last(n: Number) -> Double {
    if n is Int | Long {
        return 0.0
    }
    let Double n_double2 = n
    return n_double2 + 0.5
}

fn one_left(n: Number) -> Long {
    if n is Int {
        return 1L
    } elif n is Double {
        return 2L
    } else {
        let Long n_long = n
        return n_long + 100L
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(rest(1))
    println(rest(2L))
    println(rest(2.5))
    println(last(1))
    println(last(2.5))
    println(one_left(1))
    println(one_left(1.5))
    println(one_left(5L))
}
//= stdout
//= small
//= small
//= wide 2.5
//= 0.0
//= 3.0
//= 1
//= 2
//= 105

//--- a_tag_test_narrows_to_the_arm_and_reads_as_its_payload
type Verdict = Good Int | Bad Str | Unsure Bool
type Either<A, B> = Left A | Right B

fn score(v: Verdict) -> Int {
    if v is Good {
        return v + 1
    }
    if v is Verdict.Bad {
        return size(v)
    }
    return 0
}

fn pair(e: Either<Int, Str>) -> Str {
    if e is Left {
        let x: Either.Left Int = e
        return "left ${x + 1}"
    }
    let n: Either.Right Str = e
    return "right ${n}"
}

fn main() [use] -> None {
    use StdConsole()
    println(score(Verdict.Good 4))
    println(score(Verdict.Bad "abc"))
    println(score(Verdict.Unsure true))
    let e: Either<Int, Str> = Either.Left 3
    println(pair(e))
    let f: Either<Int, Str> = Either.Right "r"
    println(pair(f))
}
//= stdout
//= 5
//= 3
//= 0
//= left 4
//= right r

//--- a_check_inside_a_tag_tests_the_union_it_holds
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

fn main() [use] -> None {
    use StdConsole()
    println(f(Verdict.Bad "s"))
    println(f(Verdict.Bad true))
    println(g(Verdict.Bad "s"))
    println(g(Verdict.Bad true))
    println(g(3))
}
//= stdout
//= str
//= bad
//= str
//= bool
//= int

//--- a_narrowed_subset_is_a_value_that_a_closure_and_a_call_take
type Number = Int | Long | Double

fn show(x: Int | Long) -> Str {
    return when x {
        is Int { "int ${x}" }
        is Long { "long ${x}" }
    }
}

fn through(n: Number) -> Str {
    if n is Int | Long {
        let f = () -> show(n)
        return f()
    }
    return "double"
}

fn payload(n: Number) -> Int {
    if n is Int {
        let f = () -> n + 1
        return f()
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println(through(1))
    println(through(2L))
    println(through(2.5))
    println(payload(8))
}
//= stdout
//= int 1
//= long 2
//= double
//= 9

//--- a_narrowed_one_arm_subset_enters_a_wider_set_of_its_union
type Number = Int | Long | Double
type Verdict = Good Int | Bad Str | Unsure Bool

fn whole(n: Number) -> Str {
    return when n {
        is Int { "i" }
        is Long { "l" }
        is Double { "d" }
    }
}

fn il(x: Int | Long) -> Str {
    return when x {
        is Int { "i" }
        is Long { "l" }
    }
}

fn names(v: Good Int | Bad Str) -> Str {
    return when v {
        is Good n { "good ${n}" }
        is Bad s { "bad ${s}" }
    }
}

fn f(n: Number) -> Str {
    if n is Long {
        return "${whole(n)}${il(n)}"
    }
    return "-"
}

fn g(v: Verdict) -> Str {
    if v is Good {
        return names(v)
    }
    return "-"
}

fn main() [use] -> None {
    use StdConsole()
    println(f(3L))
    println(f(3))
    println(g(Verdict.Good 2))
    println(g(Verdict.Unsure true))
}
//= stdout
//= ll
//= -
//= good 2
//= -

//--- a_borrowed_element_narrows_to_a_subset_and_again
type Number = Int | Long | Double

fn kept(u: Number) -> Str => u {
    if u is Long | Double {
        if u is Double { return "d" }
        return "l"
    }
    return "i"
}

fn main() [use] -> None {
    use StdConsole()
    let xs: List<Number> = List<Number>(1, 2L, 2.5)
    for x in xs {
        if x is Long | Double {
            if x is Double { println("D") } else { println("L") }
        } else { println("int") }
    }
    for x in xs {
        println(when x { is Int { "i" } is Long { "l" } is Double { "d" } })
    }
    println(kept(2L))
    println(kept(2.5))
}
//= stdout
//= int
//= L
//= D
//= i
//= l
//= d
//= l
//= d
