// [union-generic] In an `over` branch the value is the arm (`Verdict.Good`), and `f(x:
// Verdict.Good)` is the more specific candidate beside `f(x: Int)`. Anywhere else a name narrowed
// to one arm and an arm written as a type are the union's [union-narrow-arm]; a binding names
// the payload.

//--- an_over_branch_takes_the_arm_overload
type Verdict = Good Int | Bad Str

fn Verdict.Good.f(x: Verdict.Good) [] -> Int { return 1 }
fn Int.f(x: Int) [] -> Str { return "int" }
fn Str.f(x: Str) [] -> Int { return 2 }

fn calls(v: Verdict) [] -> Int => !v {
    let n = f(v) over *
    //~ type[Int]
    type?(n)
    return n
}

//--- a_binding_is_the_payload_and_the_narrowed_name_the_arm
type Verdict = Good Int | Bad Str

fn Verdict.Good.f(x: Verdict.Good) [] -> Int { return 1 }
fn Int.f(x: Int) [] -> Str { return "int" }

fn calls(v: Verdict) [] -> Str => !v {
    return when v {
        is Good x { f(x) }
        is Bad _ { "bad" }
    }
}

fn arm(v: Verdict) [] -> Int => !v {
    if v is Good {
        let _arm: Int = f(v)
        return f(v)
    }
    return 0
}

fn dots(v: Verdict) [] -> Int => !v {
    if v is Good {
        let _arm: Int = v.f()
        return 0
    }
    return 0
}

//--- a_plain_value_takes_the_overload_that_needs_no_lift
type Verdict = Good Int | Bad Str

fn Verdict.Good.f(x: Verdict.Good) [] -> Int { return 1 }
fn Int.f(x: Int) [] -> Str { return "int" }

fn calls(n: Int) [] -> Str {
    return f(n)
}
