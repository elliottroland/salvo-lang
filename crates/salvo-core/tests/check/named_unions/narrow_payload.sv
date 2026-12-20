// [union-arm-reading] A name a test narrowed to one arm is that arm, as a parameter written as the
// arm is: it never reads as the arm's payload. The payload is reached through a binder.

//--- a_narrowed_name_is_the_written_arm
type Verdict = Good Int | Bad Str

fn narrowed(v: Verdict) [] -> Int {
    if v is Good {
        //~ type[Verdict.Good Int]
        type?(v)
        return 1
    }
    return 0
}

fn written(v: Verdict.Good) [] -> Int {
    //~ type[Verdict.Good Int]
    type?(v)
    return 1
}

//--- a_narrowed_name_read_as_payload_is_an_error
struct Pt { x: Int }
type Shape = Dot Pt | Line List<Int>

fn takes_pt(p: Pt) [] -> Int {
    return p.x
}

fn takes_int(n: Int) [] -> Int {
    return n
}

type Verdict = Good Int | Bad Str

fn operand(v: Verdict) [] -> Int {
    if v is Good {
        //~ error[union-arm-reading:payload-read]
        return v + 1
    }
    return 0
}

fn field(s: Shape) [] -> Int {
    if s is Dot {
        //~ error[union-arm-reading:payload-read]
        return s.x
    }
    return 0
}

fn call(s: Shape) [] -> Int {
    if s is Dot {
        //~ error[union-arm-reading:payload-read]
        return takes_pt(s)
    }
    return 0
}

fn call_scalar(v: Verdict) [] -> Int {
    if v is Good {
        //~ error[union-arm-reading:payload-read]
        return takes_int(v)
    }
    return 0
}

fn subject(s: Shape) [] -> Int {
    if s is Line {
        //~ error[union-arm-reading:payload-read]
        for n in s {
            return n
        }
    }
    return 0
}

fn text(v: Verdict) [] -> Str {
    if v is Bad {
        //~ error[union-arm-reading:payload-read]
        return "${v}"
    }
    return ""
}

fn through_a_binder(v: Verdict, s: Shape) [] -> Int {
    if s is Dot p {
        if v is Good n {
            return takes_pt(p) + takes_int(n)
        }
    }
    return 0
}

fn written(v: Verdict.Good) [] -> Int {
    //~ error[union-arm-reading:payload-read]
    return v + 1
}

//--- the_whole_arm_collapse_targets_are_refused
type Verdict = Good Int | Bad Str

fn good() [] -> Verdict.Good {
    return Good 1
}

fn a_payload_target() [] -> Int {
    //~ error[union-arm-reading:payload-read]
    let a: Int = good()
    return a
}

fn a_payload_param(n: Int) [] -> Int {
    return n
}

fn passed() [] -> Int {
    //~ error[union-arm-reading:payload-read]
    return a_payload_param(good())
}

fn a_fn_value() [] -> Int {
    let g: () -> Verdict.Good = good
    //~ error[var-let-infer:annotation-mismatch]
    let k: () -> Int = g
    return k()
}

//--- an_unwrap_form_is_refused
type Verdict = Good Int | Bad Str

fn drop_a_tag(v: Verdict.Good) [] -> Int {
    //~ error[qual-retype:tag-not-claim]
    let _n = v :: -Good
    return 0
}

//--- ranking_is_the_unions_first
type Verdict = Good Int | Bad Str

fn Verdict.Good.pick(x: Verdict.Good) [] -> Str {
    return "arm"
}

fn Int.pick(x: Int) [] -> Int {
    return 1
}

fn ranked(v: Verdict) [] -> Str {
    if v is Good {
        return pick(v)
    }
    return ""
}

//--- when_over_a_one_arm_subset
type Verdict = Good Int | Bad Str

fn on_a_parameter(v: Verdict.Good) [] -> Int {
    return when v {
        is Good g { g }
    }
}

fn after_a_test(v: Verdict) [] -> Int {
    if v is Good {
        return when v {
            is Good g { g }
        }
    }
    return 0
}

fn the_binder_of_a_test(v: Verdict) [] -> Int {
    if v is Good g {
        return g
    }
    return 0
}

//--- prefix_chain_narrows_to_the_outer_arm
type Verdict<T> = Good T | Bad T
type Wide = Good Verdict<Int> | Other Str

fn chain(r: Verdict<Verdict<Int>>) [] -> Int {
    if r is Good Bad b {
        //~ type[Verdict.Good Verdict<Int>]
        type?(r)
        //~ type[Int]
        type?(b)
        return b + 1
    }
    return 0
}

// [when-own-arm] A type head reaches into the payload, as an `is` test does; two of the payload's
// arms hold an `Int`, so a binder has no one type (one diagnostic: the binder is then unknown).
fn through_the_name(w: Wide.Good) [] -> Int {
    when w {
        is Int { return 1 }
    }
}

fn through_the_name_bound(w: Wide.Good) [] -> Int {
    return when w {
        //~ error[when-bind:several-types]
        is Int i { i }
    }
}

fn bind_first(w: Wide.Good) [] -> Int {
    if w is Good g {
        return when g {
            is Good n { n }
            is Bad n { n }
        }
    }
    return 0
}

//--- a_tagged_value_keeps_reading
type Verdict = Good Int | Bad Str

fn tagged() [] -> Int {
    let g = Good 3
    return g + 1
}

fn collapsed(x: Verdict.Good) [] -> Int {
    //~ error[union-arm-reading:payload-read]
    return x + 1
}

//--- a_binder_may_not_reuse_its_subject_name
type Verdict = Good Int | Bad Str

fn reuse(v: Verdict) [] -> Int {
    //~ error[var-no-shadow:already-declared]
    //~ warning[var-unused:never-used]
    if v is Good v {
        return 1
    }
    return 0
}

//--- let_arm_on_a_narrowed_name
type Expr = Neg Int | Lit Int

fn negate(x: Expr) [] -> Int {
    if x is Neg {
        let Neg child = x
        //~ type[Int in x]
        type?(child)
        return child
    }
    return 0
}

fn not_exactly_the_arm(x: Expr) [] -> Int {
    //~ error[let-arm:not-the-arm]
    let Neg child = x
    return child
}

//--- a_retype_to_an_arm_is_the_plain_conversion
type Verdict = Good Int | Bad Str

fn convert(v: Verdict) [] -> Int {
    //~ error[qual-retype:missing-arms]
    let _w = v :: Verdict.Good
    return 0
}

//--- an_arm_beside_literal_arms_is_its_arm
type Cmd = "go" | Move Int

fn f(c: Cmd) [] -> Int {
    if c is Move {
        //~ error[union-arm-reading:payload-read]
        return c + 1
    }
    return 0
}

fn g(c: Cmd) [] -> Int {
    if c is Move m {
        return m + 1
    }
    return 0
}

//--- a_part_of_only_literals_fits_its_base_type
// [union-literal-binder] A part of only literals is a literal union, a subset of its base type, so it fits its base
// without a binder, whatever its size; the binder reaches the same base value.
type Mode = "fast" | "slow" | Custom Int

fn f(m: Mode) [] -> Int {
    if m is "fast" {
        let s: Str = m
        return size(s)
    }
    if m is "slow" s {
        return size(s)
    }
    return 0
}

//--- a_conversion_to_the_payload_type_is_a_payload_read
// [union-arm-reading] `x :: Str` on a one-arm value reads its payload: only a binder reaches it
// (`::` converts between unions and drops claims).
type Json = Str | Num Int | Nul

fn f(j: Json) [] -> Int {
    if j is Str {
        //~ error[union-arm-reading:payload-read]
        let k = j :: Str
        return size(k)
    }
    if j is Num {
        //~ error[union-arm-reading:payload-read]
        let n: Int = j :: Int
        return n
    }
    return 0
}

fn by_binder(j: Json) [] -> Int {
    if j is Str s {
        return size(s)
    }
    return 0
}

//--- a_conversion_that_is_no_payload_read_stays
// [union-arm-reading] `::` converts between unions and drops claims; none of them reads a payload.
type Json = Str | Num Int | Nul
type Json2 = Str | Num Int | Nul | Extra Int

provenance qualifier Good<T> for T
type Verdict = Good Int | Str

fn widen(j: Json) [] -> Json2 => !j {
    return j :: Json2
}

fn a_claim_drop(v: Verdict) [] -> Int {
    if v is Good {
        let n = v :: -Good
        return n
    }
    return 0
}

fn a_claim_keep(v: Verdict) [] -> Int {
    if v is Good {
        let _n = v :: Good
        return 0
    }
    return 0
}

fn the_payload_type_by_expectation(j: Json) [] -> Int {
    if j is Str {
        //~ error[union-arm-reading:payload-read]
        let s: Str = j ::
        return size(s)
    }
    return 0
}
