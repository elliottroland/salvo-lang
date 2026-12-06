// [union-generic] A function taking the arm itself outranks one taking its payload: in an
// `over` branch the value is the arm (`Verdict.Good`), and `f(x: Verdict.Good)` is the
// more specific candidate beside `f(x: Int)`. The same rule ranks a call on any one-arm subset.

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

//--- a_narrowed_value_takes_the_arm_overload
type Verdict = Good Int | Bad Str

fn f(x: Verdict.Good) [] -> Int { return 1 }
fn f(x: Int) [] -> Str { return "int" }

fn calls(v: Verdict) [] -> Int => !v {
    return when v {
        is Good x { f(x) }
        is Bad _ { 0 }
    }
}

//--- a_one_arm_subset_beside_its_payload
type Text = Plain Str | Full NonEmpty Str

fn show(s: Str) [] -> Str { return "str" }
fn show(t: Text.Plain) [] -> Int { return 2 }

fn calls(p: Text.Plain) [] -> Int => !p {
    return show(p)
}

//--- a_plain_value_takes_the_overload_that_needs_no_lift
type Verdict = Good Int | Bad Str

fn f(x: Verdict.Good) [] -> Int { return 1 }
fn f(x: Int) [] -> Str { return "int" }

fn calls(n: Int) [] -> Str {
    return f(n)
}
