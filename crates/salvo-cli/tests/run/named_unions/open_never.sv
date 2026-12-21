// [type-union-open-never] A tag applied with no expected type, whose union has arguments the payload
// does not fix, is the one-arm subset with `Never` for each of them, and it widens through the
// union conversion on both backends. Rust spells `Never` as `()`: an arm of that payload holds no
// value, and converting the whole union rebuilds it as unreachable.

//--- err_and_ok_widen_into_their_result
fn fail() -> Result<Int, Str> {
    let e = Err "bad"
    return e
}

fn succeed() -> Result<Int, Str> {
    let o = Ok 5
    return o
}

fn main() [use] -> None {
    use StdConsole()
    println(fail() ?: 9)
    println(succeed() ?: 9)
}
//= stdout
//= 9
//= 5

//--- a_user_union_widens
type Either<A, B> = Left A | Right B

fn side(e: Either<Int, Str>) -> Str => e {
    return when e {
        is Left n { "left ${n}" }
        is Right s { "right ${s}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let r = Right "r"
    println(side(r))
    let l = Left 4
    println(side(l))
    let w = Right "z"
    let k: Either<Int, Str> = w
    println(side(k))
}
//= stdout
//= right r
//= left 4
//= right z

//--- a_generic_binds_never_as_the_bottom_of_a_join
fn or_else<T>(r: Result<T, Str>, d: T) -> T => r, !d {
    return when r {
        is Ok v { v }
        is Err _ { d }
    }
}

fn or_first<T>(d: T, r: Result<T, Str>) -> T => !d, r {
    return when r {
        is Ok v { v }
        is Err _ { d }
    }
}

fn count<T>(r: Result<T, Str>) -> Int => r {
    return when r {
        is Ok _ { 1 }
        is Err _ { 0 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(or_else(Err "x", 3))
    println(or_first(4, Err "x"))
    println(or_else(Ok 7, 3))
    println(count(Err "x"))
    println(count(Ok 1))
}
//= stdout
//= 3
//= 4
//= 7
//= 0
//= 1

//--- a_whole_never_result_converts
fn widen(r: Result<Never, Str>) -> Result<Int, Str> => !r {
    return r
}

type Either<A, B> = Left A | Right B

fn widen_either(e: Either<Never, Str>) -> Either<Int, Str> => !e {
    return e
}

fn main() [use] -> None {
    use StdConsole()
    let wide = widen(Err "z")
    println(wide ?: 8)
    let e = widen_either(Right "r")
    println(when e {
        is Left n { "left ${n}" }
        is Right s { "right ${s}" }
    })
}
//= stdout
//= 8
//= right r

//--- a_when_over_the_inferred_one_arm_value
fn main() [use] -> None {
    use StdConsole()
    let e = Err "hello"
    let t = when e {
        is Err { "err" }
    }
    println(t)
    if e is Err m {
        println(m)
    }
}
//= stdout
//= err
//= hello

//--- unwrapping_an_err_traps
fn unwrap<T>(r: Result<T, Str>) -> T => r {
    return when r {
        is Ok v { v }
        is Err _ { unreachable!() }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(unwrap(Ok 2))
    println(unwrap(Err "x"))
}
//= trap unreachable at main:4:20
//= stdout
//= 2

//--- a_generic_that_returns_its_parameter
fn id<T>(x: T) -> T => !x {
    return x
}

fn pick<T>(a: T, b: T, first: Bool) -> T => !a, !b {
    return if first { a } else { b }
}

fn main() [use] -> None {
    use StdConsole()
    let r: Result<Int, Str> = id(Ok 3)
    println(r ?: 0)
    let s: Result<Int, Str> = pick(Ok 1, Err "x", false)
    println(s ?: 7)
    let t: Result<Int, Str> = id(Err "x")
    println(t ?: 5)
}
//= stdout
//= 3
//= 7
//= 5
