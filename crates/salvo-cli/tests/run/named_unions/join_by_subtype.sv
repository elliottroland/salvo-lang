// [type-union-join] Joined arm subsets are ordinary union values on both backends: a generic that
// returns either arm, an `if` over a tag and a value of the union, and a `when` over the join.

//--- a_generic_returns_either_arm
type V = Good Int | Bad Str | Ugly

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn show(r: Result<Int, Str>) [use] -> None {
    use StdConsole()
    when r {
        is Ok n { println("ok ${n}") }
        is Err m { println("err ${m}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(pick(Ok 1, Err "x", true))
    show(pick(Ok 1, Err "x", false))
    let r = if false { Ok 2 } else { Err "y" }
    when r {
        is Ok n { println("ok ${n}") }
        is Err m { println("err ${m}") }
    }
    let g: V.Good = Good 4
    let b: V.Bad = Bad "b"
    let v = pick(g, b, false)
    when v {
        is Good n { println(n) }
        is Bad s { println(s) }
    }
    let t = pick(Good 7, Bad "t", true)
    when t {
        is Good n { println(n) }
        is Bad s { println(s) }
    }
    for x in List(Ok 1, Err "z", Ok 3) {
        show(x)
    }
}
//= stdout
//= ok 1
//= err x
//= err y
//= b
//= 7
//= ok 1
//= err z
//= ok 3

//--- an_if_over_a_tag_and_a_value_of_the_union
import std/throw/

type E = Empty | Bad { pos: Int }

fn inner(s: Str) [Throw<E>] -> Int {
    if s.size() > 3 {
        throw(Bad { pos: s.size() })
    }
    return s.size()
}

fn parse(s: Str) -> Result<Int, E> {
    let r = if s.size() == 0 { Err(Empty) } else { try { inner(s) } }
    return r
}

fn typed(s: Str) -> Result<Int, E> {
    let r: Result<Int, E> = if s.size() == 0 { Err(Empty) } else { try { inner(s) } }
    return r
}

fn report(r: Result<Int, E>) [use] -> None {
    use StdConsole()
    when r {
        is Ok n { println("ok ${n}") }
        is Err Empty { println("empty") }
        is Err Bad b { println("bad at ${b.pos}") }
    }
}

fn main() [use] -> None {
    report(parse(""))
    report(parse("ab"))
    report(parse("abcdef"))
    report(typed(""))
    report(typed("abc"))
    let e = if true { Err(Empty) } else { Err(Bad { pos: 9 }) }
    when e {
        is Err Empty { report(Ok 0) }
        is Err Bad b { report(Ok(b.pos)) }
    }
}
//= stdout
//= empty
//= ok 2
//= bad at 6
//= empty
//= ok 3
//= ok 0

//--- rows_payloads_and_overloads
type E = Empty | Bad { pos: Int }
type A = A1 Int
type B = B1 Int

fn res(s: Str) -> Result<Int, E> {
    return Ok(s.size())
}

fn ra(c: Bool) -> Result<Int, A> {
    return Err(A1 1)
}

fn rb(c: Bool) -> Result<Int, B> {
    return Err(B1 2)
}

fn which<T>(a: T, b: T) -> Str {
    return "generic"
}

fn Result.which(a: Result<Int, Str>, b: Result<Int, Str>) -> Str {
    return "concrete"
}

fn main() [use] -> None {
    use StdConsole()
    let x: Result<Int, E.Empty> = Err(Empty)
    let j = if true { x } else { res("a") }
    when j {
        is Ok n { println(n) }
        is Err Empty { println("empty") }
        is Err Bad b { println(b.pos) }
    }
    let r = if false { ra(true) } else { rb(true) }
    when r {
        is Ok n { println(n) }
        is Err e { println("row") }
    }
    println(which(Ok 1, Err "x"))
}
//= stdout
//= empty
//= row
//= concrete
