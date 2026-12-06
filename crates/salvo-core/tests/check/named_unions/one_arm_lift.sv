// [union-lift-one-arm] A tag works as a type alias that wraps the value in its arm: a value
// lifts into a one-arm subset whose payload it fits, at an annotated `let`, a return, a field
// and an assignment, and at a call whose parameter names exactly one arm.

//--- a_let
type Text = Plain Str | Full NonEmpty Str

fn f() [] -> Int {
    let s: Text.Plain = "something"
    return size(s)
}

//--- a_return
type Text = Plain Str | Full NonEmpty Str

fn plain() [] -> Text.Plain {
    return "something"
}

//--- a_field
type Text = Plain Str | Full NonEmpty Str
struct Doc { body: Text.Plain }

fn doc() [] -> Doc {
    return Doc { body: "something" }
}

//--- an_assignment
type Text = Plain Str | Full NonEmpty Str

fn f() [] -> Int {
    let s: Text.Plain = "a"
    s = "b"
    return size(s)
}

//--- a_call_argument_needs_no_witness
type Text = Plain Str | Full NonEmpty Str

fn show(t: Text.Plain) [] -> Int { return size(t) }
fn f() [] -> Int { return show("x") }

//--- a_payload_that_does_not_fit_is_refused
type Text = Plain Str | Full NonEmpty Str

fn f() [] -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let _s: Text.Plain = 3
    return 0
}

//--- an_arm_with_a_claim_needs_the_claim
type Text = Plain Str | Full NonEmpty Str

fn f(s: Str) [] -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let _t: Text.Full = s
    return 0
}

//--- a_generic_tag_takes_its_payload_too
type Verdict<T> = Good T | Bad Str

fn f() [] -> Int {
    let g: Verdict.Good Int = 3
    return g
}

//--- a_value_with_the_claim_lifts_into_the_arm_that_asks_for_it
type Text = Plain Str | Full NonEmpty Str

fn full(t: Text.Full) [] -> Int { return size(t) }

fn f(s: NonEmpty Str) [] -> Int {
    let t: Text.Full = s
    return full(s) + size(t)
}

//--- the_exact_overload_still_wins
type Text = Plain Str | Full NonEmpty Str

fn show(s: Str) [] -> Int { return 1 }
fn show(t: Text.Plain) [] -> Int { return 2 }

fn f() [] -> Int {
    return show("x")
}
