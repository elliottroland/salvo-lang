// [union-lift-nested] Lifting composes through layers: a value of a named union enters the one
// tagged arm whose payload is that union, and a join of tag applications is rebuilt with its
// bare tag lifted into the union its arm holds.

//--- named_union_value_into_a_tagged_arm
type Json = Num Int | Text Str | Null
type JsonError = Empty | UnexpectedEnd

fn show(j: Json) -> Str {
    return when j {
        is Num j_num { "num ${j_num}" }
        is Text j_text { "text ${j_text}" }
        is Null { "null" }
    }
}

fn pass(j: Json) -> Ok Json | Err JsonError
=> !j {
    return j
}

fn read(n: Int) -> Ok Json | Err JsonError {
    if n == 0 {
        return UnexpectedEnd
    }
    let j: Json = Num n
    return j
}

fn main() [use] -> None {
    use StdConsole()
    for n in List(0, 4) {
        let r = read(n)
        println(when r {
            is Ok r_ok { "ok ${show(r_ok)}" }
            is Err { "err" }
        })
    }
    let p = pass(Text "x")
    println(if p is Ok { "ok" } else { "err" })
}
//= stdout
//= err
//= ok num 4
//= ok

//--- a_join_of_tag_applications_lifts_the_bare_tag
type JsonError = Empty | UnexpectedEnd

fn pick(c: Bool) -> Ok Int | Err JsonError {
    return if c { Ok 1 } else { Err Empty }
}

fn main() [use] -> None {
    use StdConsole()
    for c in List(true, false) {
        let r = pick(c)
        println(when r {
            is Ok r_ok { "ok ${r_ok}" }
            is Err r_err { "err ${to_str(r_err) over *}" }
        })
    }
}
//= stdout
//= ok 1
//= err Empty

//--- a_narrowed_subset_lifts_too
type Json = Num Int | Text Str | Null

fn narrow(j: Json) -> Ok Json | Err Str
=> !j {
    if j is Null {
        return j
    }
    return Err "not null"
}

fn main() [use] -> None {
    use StdConsole()
    println(if narrow(Null) is Ok { "ok" } else { "err" })
    println(if narrow(Num 1) is Ok { "ok" } else { "err" })
}
//= stdout
//= ok
//= err

//--- a_tuple_of_narrowed_arms_reads_their_payloads
fn both(a: Result<Int, Str>, b: Result<Int, Str>) -> Result<(Int, Int), Str>
=> !a, !b {
    if a is Ok a_ok {
        if b is Ok b_ok {
            return Ok((a_ok, b_ok))
        }
    }
    return Err "no"
}

fn mk(n: Int) -> Result<Int, Str> {
    if n > 0 {
        return Ok n
    }
    return Err "x"
}

fn main() [use] -> None {
    use StdConsole()
    let r = both(mk(1), mk(2))
    println(if r is Ok r_ok { "ok ${r_ok.0} ${r_ok.1}" } else { "err" })
    let e = both(mk(1), mk(0))
    println(if e is Ok { "ok" } else { "err" })
}
//= stdout
//= ok 1 2
//= err

//--- a_generic_union_and_a_function_result_widen_their_arguments
type Slot<T> = Full T | Vacant

fn show(s: Slot<Number>) -> Str {
    return when s {
        is Full s_full { "full ${to_str(s_full) over *}" }
        is Vacant { "vacant" }
    }
}

fn mk(n: Int) -> Slot<Int> {
    if n > 0 {
        return Full n
    }
    return Vacant
}

fn num() -> Int { return 1 }
fn apply(f: () -> Number) -> Number { return f() }

fn main() [use] -> None {
    use StdConsole()
    println(show(mk(1)))
    println(show(mk(0)))
    let n: Number = apply(num)
    println("${to_str(n) over *}")
    let f: () -> Number = num
    let m: Number = f()
    println("${to_str(m) over *}")
}
//= stdout
//= full 1
//= vacant
//= 1
//= 1

//--- a_narrowed_payload_arm_lifts_whole
type Json = Num Int | Text Str | Null

fn f(j: Json) -> Ok Json | Err Str
=> !j {
    if j is Num {
        return j
    }
    return Err "no"
}

fn main() [use] -> None {
    use StdConsole()
    let r = f(Num 1)
    println(when r {
        is Ok r_ok { if (r_ok) is Num { "ok num" } else { "ok other" } }
        is Err { "err" }
    })
    println(if f(Null) is Ok { "ok" } else { "err" })
}
//= stdout
//= ok num
//= err
