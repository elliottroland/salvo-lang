// [union-generic] In an `over` branch the value is the arm (`Verdict.Good`), and `f(x:
// Verdict.Good)` is the more specific candidate beside `f(x: Int)`. Anywhere else a name narrowed
// to one arm is a view of its payload and ranks as the payload, and an arm written as a type is
// the union's [union-narrow-view]; a binding names the payload.

//--- an_over_branch_takes_the_arm_overload
type Verdict = Good Int | Bad Str

fn f(x: Verdict.Good) [] -> Int { return 1 }
fn f(x: Verdict.Bad) [] -> Int { return 2 }
fn f(x: Int) [] -> Str { return "int" }
fn f(x: Str) [] -> Str { return "str" }

fn calls(v: Verdict) [] -> Int => !v {
    let n = f(v) over *
    //~ type[Int]
    type?(n)
    return n
}

//--- a_binding_is_the_payload_and_the_narrowed_name_the_arm
type Verdict = Good Int | Bad Str

fn f(x: Verdict.Good) [] -> Int { return 1 }
fn f(x: Int) [] -> Str { return "int" }

fn calls(v: Verdict) [] -> Str => !v {
    return when v {
        is Good x { f(x) }
        is Bad _ { "bad" }
    }
}

fn arm(v: Verdict) [] -> Int => !v {
    if v is Good {
        let _payload: Str = f(v)
        return f(v :: Verdict.Good)
    }
    return 0
}

fn dots(v: Verdict) [] -> Int => !v {
    if v is Good {
        let _payload: Str = v.f()
        let _pinned = (v :: Verdict.Good).f()
        return 0
    }
    return 0
}

//--- a_one_arm_subset_beside_its_payload
type Text = Plain Str | Full NonEmpty Str

fn show(s: Str) [] -> Str { return "str" }
fn show(t: Text.Plain) [] -> Int { return 2 }

fn calls(p: Text.Plain) [] -> Int => !p {
    // `p` is written `Text.Plain`: the union's function ranks first.
    let _arm: Int = show(p)
    let _payload: Str = show(p :: -Plain)
    return show(p :: Text.Plain)
}

//--- a_plain_value_takes_the_overload_that_needs_no_lift
type Verdict = Good Int | Bad Str

fn f(x: Verdict.Good) [] -> Int { return 1 }
fn f(x: Int) [] -> Str { return "int" }

fn calls(n: Int) [] -> Str {
    return f(n)
}
