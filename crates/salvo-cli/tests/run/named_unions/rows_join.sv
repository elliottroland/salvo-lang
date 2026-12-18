// [union-join-rows] Values of two instances of one union whose rows differ join to the instance
// whose row is the union of the rows; each value is rebuilt into it.
//
// Compile-and-run data ([test-run-data]).

//--- an_if_and_a_when_join_two_rows
struct ParseError { at: Int }
struct IoError { code: Int }

fn parse(n: Int) [] -> Result<Int, ParseError> {
    if n < 0 { return Err ParseError { at: n } }
    return Ok n
}

fn read(n: Int) [] -> Result<Int, IoError> {
    if n > 100 { return Err IoError { code: n } }
    return Ok n
}

fn either(c: Bool, n: Int) [] -> Result<Int, ParseError | IoError> {
    let r = if c { parse(n) } else { read(n) }
    return r
}

fn direct(c: Bool, n: Int) [] -> Result<Int, ParseError | IoError> {
    return if c { parse(n) } else { read(n) }
}

fn show(r: Result<Int, ParseError | IoError>) [] -> Str => r {
    return when r {
        is Ok v { "ok ${v}" }
        is ParseError p { "parse ${p.at}" }
        is IoError e { "io ${e.code}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(either(true, 3)))
    println(show(either(true, -2)))
    println(show(either(false, 500)))
    println(show(direct(false, 7)))
    let k = 2
    let w = when {
        k == 1 { parse(-1) }
        else { read(200) }
    }
    println(show(w))
}
//= stdout
//= ok 3
//= parse -2
//= io 500
//= ok 7
//= io 200

//--- a_leading_row_a_wider_expected_type_and_one_arm_branches
struct A { a: Int }
struct B { b: Int }
struct C { c: Int }
type Bag<...E> = Empty ?| Item ...E

fn first(n: Int) [] -> Bag<A> {
    if n > 0 { return Item(A { a: n }) }
    return Empty
}

fn second(n: Int) [] -> Bag<B> {
    if n > 0 { return Item(B { b: n }) }
    return Empty
}

fn show(b: Bag<A | B | C>) [] -> Str => b {
    return when b {
        is A x { "a ${x.a}" }
        is B y { "b ${y.b}" }
        is C z { "c ${z.c}" }
        is Empty { "empty" }
    }
}

fn three(k: Int) [] -> Bag<A | B | C> {
    let w: Bag<A | B | C> = when {
        k == 0 { first(1) }
        k == 1 { second(2) }
        else { first(0) }
    }
    return w
}

fn oks(c: Bool) [] -> Result<Int, A | B> {
    let x: Result<Int, A>.Ok = Ok 1
    let y: Result<Int, B>.Err = Err B { b: 9 }
    let j = if c { x } else { y }
    return j
}

fn main() [use] -> None {
    use StdConsole()
    println("${show(three(0))} ${show(three(1))} ${show(three(2))}")
    let r = oks(true)
    let s = oks(false)
    println("${r is Ok} ${s is B}")
}
//= stdout
//= a 1 b 2 empty
//= true true
