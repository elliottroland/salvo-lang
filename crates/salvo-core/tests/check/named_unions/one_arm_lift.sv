// [union-lift-one-arm] A tag works as a type alias that wraps the value in its arm: a value
// lifts into a one-arm subset whose payload it fits, at an annotated `let`, a return, a field
// and an assignment, and at a call whose parameter names exactly one arm.

//--- a_let
type Text = Plain Str | Full NonEmpty Str

fn f() [] -> Int {
    let s: Text.Plain = "something"
    //~ error[union-arm-reading:payload-read]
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

//~ error[union-arm-reading:payload-read]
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
    //~ error[union-arm-reading:payload-read]
    return g
}

//--- a_value_with_the_claim_lifts_into_the_arm_that_asks_for_it
type Text = Plain Str | Full NonEmpty Str

//~ error[union-arm-reading:payload-read]
fn full(t: Text.Full) [] -> Int { return size(t) }

fn f(s: NonEmpty Str) [] -> Int {
    let t: Text.Full = s
    //~ error[union-arm-reading:payload-read]
    return full(s) + size(t)
}

//--- the_exact_overload_still_wins
type Text = Plain Str | Full NonEmpty Str

fn Str.show(s: Str) [] -> Int { return 1 }
fn Text.Plain.show(t: Text.Plain) [] -> Int { return 2 }

fn f() [] -> Int {
    return show("x")
}

//--- a_payload_converts_where_a_fn_value_takes_the_arm
// [union-lift-one-arm] The wrap is a conversion, not a subtype: every site that converts takes it.
type Text = Plain Str | Full NonEmpty Str

fn f() [] -> Int {
    //~ error[union-arm-reading:payload-read]
    let g = (x: Text.Plain) -> Int { return size(x) }
    return g("a")
}

//--- a_payload_converts_into_a_tuple_element
type Text = Plain Str | Full NonEmpty Str

fn f() [] -> Int {
    let _t: (Text.Plain, Int) = ("a", 1)
    return 0
}

//--- a_payload_converts_where_a_type_variable_holds_the_arm
type Text = Plain Str | Full NonEmpty Str

fn pick<T>(a: T, b: T) [] -> T => !a { return a }

fn f(t: Text.Plain) [] -> Text.Plain => !t {
    return pick(t, "b")
}

//--- a_payload_converts_into_a_one_arm_member_of_a_union_payload
type Count = Num Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn f() [] -> Outcome<Int, Count> {
    return Fail(5)
}

//--- a_fn_value_answering_one_arm_is_no_fn_answering_its_payload
// [union-arm-reading] A fn whose answer is one arm, given where a fn type answers the payload, reads
// the arm as its payload: refused.
type IS = Int | Str
type Wide = Wrapped IS | Empty
fn g() -> Wide.Wrapped {
    let v: IS = 3
    return Wrapped(v)
}
fn main() [] -> Int {
    //~ error[union-arm-reading:payload-read]
    let k: () -> IS = g
    let _r = k()
    return 0
}
