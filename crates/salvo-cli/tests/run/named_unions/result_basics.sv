// [result-type] std's `Result` on both backends: a written `Ok Int | Err Str` is
// `Result<Int, Str>`, a tag applied (`return Ok(n / 2)`) builds the arm of its tag,
// `?:` takes the marked `Err` arm, `is Ok` narrows to the arm, which reads as its payload,
// and the interpolation and `==` read the arms.

//--- result_basics
fn half(n: Int) -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err "odd ${n}"
}

fn quarter(n: Int) -> Result<Int, Str> {
    let h = half(n) ?: return _
    return half(h)
}

fn show(r: Result<Int, Str>) -> Str {
    return when r {
        is Ok r_ok { "ok ${r_ok}" }
        is Err r_err { "err ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(half(4)))
    println(show(half(3)))
    println(show(quarter(8)))
    println(show(quarter(6)))
    let d = half(5) ?: -1
    println("${d}")
    let r = half(10)
    if r is Ok r_ok2 {
        println("narrowed ${r_ok2 + 1}")
    }
    println("${to_str(half(2)) over *} ${to_str(half(7)) over *}")
    println("${half(2) == half(2)} ${half(2) == half(4)}")
}
//= stdout
//= ok 2
//= err odd 3
//= ok 2
//= err odd 3
//= -1
//= narrowed 6
//= 1 odd 7
//= true false

//--- branches_and_passing_on
fn half(n: Int) -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err("odd ${n}")
}

fn passes(n: Int) -> Result<Int, Str> {
    let v = half(n) ?: return Err _
    return Ok(v + 1)
}

fn sign(n: Int?) -> Result<Int, Str> {
    return when n {
        is Int n_int { Ok n_int }
        is None { Err "none" }
    }
}

fn show(r: Result<Int, Str>) -> Str {
    return when r {
        is Ok r_ok { "ok ${r_ok}" }
        is Err r_err { "err ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(passes(4)))
    println(show(passes(5)))
    println(show(sign(3)))
    println(show(sign(None)))
    let picked: Result<Int, Str> = if passes(2) is Ok { Ok 9 } else { Err "x" }
    println(show(picked))
}
//= stdout
//= ok 3
//= err odd 5
//= ok 3
//= err none
//= ok 9

//--- a_bare_value_lifts_into_the_one_arm_that_takes_it
// [union-lift] `return n` for `-> Result<Int, Str>` is `Ok n`, `return "odd"` is `Err "odd"`,
// at a return, an annotated `let`, a field and an assignment alike.
struct Held { r: Result<Int, Str> }

fn half(n: Int) -> Result<Int, Str> {
    if n % 2 == 0 {
        return n / 2
    }
    return "odd"
}

fn show(r: Result<Int, Str>) -> Str {
    return when r {
        is Ok r_ok { "ok ${r_ok}" }
        is Err r_err { "err ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Result<Int, Str> = 7
    let h = Held { r: "none" }
    let s: Result<Int, Str> = "first"
    s = 9
    println("${show(half(4))} ${show(half(3))} ${show(a)} ${show(h.r)} ${show(s)}")
}
//= stdout
//= ok 2 err odd ok 7 err none ok 9
