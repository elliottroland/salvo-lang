// [result-bridge] Rule 1: a value carrying the `Ok` or `Err` claim (`Ok(x)`, `Err(e)`, the
// type-named `Ok(x)`) enters the arm of std's `Result` with the same tag, as its payload, at
// a return, an annotated `let`, a field, an argument and inside a `Result` of `Result`s.

//--- the_old_constructors_lift_into_result
struct Box { r: Result<Int, Str> }

fn take(r: Result<Int, Str>) [] -> Int { return 1 }

fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err("odd")
}

fn lifts(n: Int) [] -> Int {
    let a: Result<Int, Str> = Ok(n)
    let _b: Result<Int, Str> = Err("x")
    let _c = Box { r: Ok(n) }
    let _d: Result<Result<Int, Str>, Str> = Ok(a)
    let _e: Result<Int, Str> = Ok(n)
    let _f: Result<Int, Str> = Err("e")
    return take(Ok(n)) + take(Err("y")) + (half(n) ?: 0)
}

// [union-lift] A bare value lifts into the one tagged arm whose payload takes it.

//--- a_bare_value_lifts_into_the_one_arm_that_takes_it
fn bare(n: Int) [] -> Result<Int, Str> {
    if n > 0 {
        return n
    }
    return "negative"
}

fn bare_let(n: Int) [] -> Int {
    let r: Result<Int, Str> = n
    return r ?: 0
}

struct Held { r: Result<Int, Str> }

fn bare_field_and_assignment(n: Int) [] -> Int {
    let h = Held { r: n }
    let s: Result<Int, Str> = "first"
    s = n
    return (h.r ?: 0) + (s ?: 0)
}

type Outcome = Done Int | Str

fn beside_an_untagged_arm(n: Int) [] -> Outcome {
    return n
}

//--- two_arms_that_take_the_value_ask_for_the_tag
fn same(n: Int) [] -> Result<Int, Int> {
    //~ error[type-union:ambiguous-arm]
    return n
}

fn tagged(n: Int) [] -> Result<Int, Int> {
    return Ok n
}
