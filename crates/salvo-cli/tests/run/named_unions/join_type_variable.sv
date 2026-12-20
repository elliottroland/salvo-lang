// [type-union-join] A type variable bound by plain types joins them in the declared union that
// holds them, as an `if` does, and the values are ordinary union values on both backends.

//--- plain_types_through_a_generic
type IntOrStr = Int | Str

struct Pair<T> {
    a: T
    b: T
}

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn show(v: IntOrStr) [use] -> None {
    use StdConsole()
    when v {
        is Int n { println("int ${n}") }
        is Str s { println("str ${s}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(pick(1, "s", true))
    show(pick(1, "s", false))
    show(pick("t", 2, true))
    let p = Pair { a: 3, b: "u" }
    show(p.a)
    show(p.b)
    let l = List(4, "v")
    for x in l {
        show(x)
    }
    let w = if true { 5 } else { "w" }
    show(w)
}
//= stdout
//= int 1
//= str s
//= str t
//= int 3
//= str u
//= int 4
//= str v
//= int 5

//--- rows_through_a_generic
type A = A1 Int
type B = B1 Int
type C = C1 Int

fn ra(c: Bool) -> Result<Int, A> {
    return Err(A1 1)
}

fn rb(c: Bool) -> Result<Int, B> {
    return Err(B1 2)
}

fn rc(c: Bool) -> Result<Int, C> {
    return Err(C1 3)
}

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn show(r: Result<Int, A | B | C>) [use] -> None {
    use StdConsole()
    when r {
        is Ok n { println("ok ${n}") }
        is Err e { println("err") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(pick(ra(true), rb(true), true))
    show(pick(rc(true), pick(ra(true), rb(true), false), false))
    show(if true { ra(true) } else { rc(true) })
}
//= stdout
//= err
//= err
//= err

//--- a_join_ranks_below_a_fit_without_one
type IntOrStr = Int | Str

fn IntOrStr.which<T>(a: T, b: T) -> Str {
    return "same"
}

fn which<A, B>(a: A, b: B) -> Str {
    return "two"
}

fn main() [use] -> None {
    use StdConsole()
    println(which(1, "s"))
}
//= stdout
//= two
