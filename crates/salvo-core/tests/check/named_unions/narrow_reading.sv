// [union-narrow-view] A name narrowed to one arm is a view of the arm's payload in the variable
// (`Int in v`), which ranks as the payload: a call with a candidate for the payload and one for
// the union takes the payload's, and one parameter of the union itself, for an arm that holds the
// union (`Neg Expr`), takes the payload. [union-narrow-reading] A written type says otherwise: a
// binding names the payload; `x :: -Tag` (`-U.Tag`, `-U.*`) unwraps; `x :: U.Tag`, `x :: U.(A |
// B)` and `x :: U.*` are values of the union, which rank as the union.

//--- a_narrowed_name_is_a_view_of_its_payload
type Verdict = Good Int | Bad Str

fn tags(v: Verdict) [] -> Int {
    if v is Good {
        //~ type[Int in v]
        type?(v)
        return v + 1
    }
    return 0
}

fn bound(v: Verdict) [] -> Int {
    if v is Good n {
        //~ type[Int]
        type?(n)
        return n
    }
    return 0
}

fn in_a_when(v: Verdict) [] -> Int {
    return when v {
        is Bad s {
            //~ type[Str in v]
            type?(s)
            size(s)
        }
        is Good { 0 }
    }
}

//--- the_payloads_candidate_wins_and_a_written_type_says_the_union
fn f(x: Int) [] -> Int { return 1 }
fn f(x: Number) [] -> Str { return "number" }

fn calls(o: Number) [] -> Int {
    if o is Int {
        let a: Int = f(o)
        let b: Int = f(o :: Int)
        let _b: Str = f(o :: Number)
        let c: Int = f(o :: -Int)
        let _d: Str = f(o :: Number.*)
        let _e: Str = f(o :: Number.Int)
        return a + b + c
    }
    return 0
}

//--- a_result_between_the_payloads_function_and_the_unions
fn f(s: Str) [] -> Int { return 1 }
fn f(r: Result<Str, Str>) [] -> Str { return "result" }

fn calls(r: Result<Str, Str>) [] -> Int => r {
    if r is Ok {
        let a: Int = f(r)
        let _b: Str = f(r :: Result<Str, Str>.*)
        return a + f(r :: -Ok)
    }
    return 0
}

//--- a_recursive_arm_passes_its_payload
// `Neg Expr` holds the union itself: `eval(e)` passes the child (`Expr in e`, ranking as `Expr`),
// and `eval(e :: Expr.Neg)` the `Neg` value.
type Expr = Lit Int | Neg Expr | Pos Expr

fn eval(e: Expr) [] -> Int => e {
    if e is Neg {
        //~ type[Expr in e]
        type?(e)
        return 0 - eval(e) + eval(e :: Expr.Neg) - eval(e :: -Neg)
    }
    if e is Pos child {
        return eval(child)
    }
    return 1
}

//--- a_payload_of_one_arm_in_another_arm_is_a_second_reading
type U = Int | Count Int

fn label(u: U) [] -> Str => u {
    return when u {
        is Count { "count" }
        is Int { "int" }
    }
}

fn calls(u: U) [] -> Str => u {
    if u is Count {
        // The view's payload is an `Int`, which `U` holds as its `Int` arm: passed as the
        // variable, it is the `Count` value.
        return "${label(u)} ${label(u :: U.*)}"
    }
    return "other"
}

//--- an_auto_tagged_arm_into_its_own_union_is_one_reading
// An `Int` entering `Number` is its `Int` arm either way: no ambiguity with one candidate.
fn g(x: Number) [] -> Int { return 2 }

fn calls(o: Number) [] -> Int {
    if o is Int {
        return g(o)
    }
    return 0
}

//--- interpolation_follows_the_rule
fn shown(o: Number, r: Result<Int, Str>) [] -> Str => r {
    if o is Int {
        let _payload = "${o}"
        let _unwrapped = "${o :: -Int}"
        let _whole = "${o :: Number.*}"
    }
    if r is Ok {
        return "${r} ${r :: -Ok} ${r :: Result<Int, Str>.*}"
    }
    return ""
}

//--- the_written_readings
type V = A Int | B Str | C Int

fn readings(v: V) [] -> Int => v {
    if v is A {
        let _a = v :: V.A
        //~ type[V.A Int]
        type?(_a)
        let _b = v :: V.*
        //~ type[V]
        type?(_b)
        let c = v :: -A
        //~ type[Int]
        type?(c)
        let d = v :: -V.A
        //~ type[Int]
        type?(d)
        let h = v :: -V.*
        //~ type[Int]
        type?(h)
        let _g = v :: V.(A | C)
        //~ type[V.(A Int | C Int)]
        type?(_g)
        return c + d + h
    }
    return 0
}

// The same on a recursive union, where `-Neg` is the child and `Expr.*` the `Neg` value.
type Expr = Lit Int | Neg Expr | Pos Expr

fn eval(e: Expr) [] -> Int => e {
    return 0
}

fn recursive(e: Expr) [] -> Int => e {
    if e is Neg {
        let _a = e :: Expr.Neg
        return eval(e :: Expr.*) + eval(e :: -Neg) + eval(e :: -Expr.Neg) + eval(e :: -Expr.*)
    }
    return 0
}

//--- the_written_readings_refused
type Expr = Lit Int | Neg Expr | Pos Expr
type V = A Int | B Int | C Str

fn refused(e: Expr, v: V, n: Int) [] -> Int => e, v {
    if e is Neg {
        // The value and its payload are both an `Expr`.
        //~ error[union-narrow:retype-ambiguous]
        let _a = e :: Expr
        // Not known to be `Pos`.
        //~ error[union-narrow:unwrap-not-exact]
        let _b = e :: -Pos
    }
    // Not known to be one arm.
    //~ error[union-narrow:unwrap-not-exact]
    let _c = v :: -V.A
    // Two arms, one payload: not built yet.
    if v is A | B {
        //~ error[union-narrow:unwrap-several]
        let _d = v :: -V.(A | B)
    }
    // Two payloads.
    //~ error[union-narrow:unwrap-payloads]
    let _e = v :: -V.*
    // No union.
    //~ error[union-narrow:unwrap-not-arms]
    let _f = n :: -V.*
    return 0
}

//--- an_unwrap_naming_no_arm_of_the_value
type Expr = Lit Int | Neg Expr
type Other = Neg Int | Pos Int

fn no_tag(e: Expr) [] -> Int => e {
    if e is Lit {
        // `Other.Neg` is no arm of `Expr`.
        //~ error[union-narrow:unwrap-no-tag]
        let _a = e :: -Other.Neg
        return e :: -Lit
    }
    return 0
}

//--- a_row_arm_keeps_its_union
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn arm(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    if r is Fail {
        //~ type[Outcome.Fail (HttpError | ParseError)]
        type?(r)
        return 1
    }
    return 0
}

//--- a_bare_type_variable_takes_no_reading
// `println(message: Str)` takes the payload; `println<T>`'s bare `T` takes the value as it is and is
// no reading of it, so the call is not ambiguous.
fn read() [] -> Result<Str, Str> {
    return Ok("a")
}

fn main() [use] -> None {
    use StdConsole()
    let r = read()
    if r is Ok {
        println(r)
    }
}

//--- the_kept_side_of_a_pick_is_the_arm
fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err "odd"
}

fn picks() [] -> Int {
    let a = half(4) ?: return 0
    //~ type[Int]
    type?(a)
    let r = half(4)
    let _b = r?.to_long()
    //~ type[Result<Long, Str>]
    type?(_b)
    let n: Int = a
    return a + n
}

fn shown() [] -> Str {
    let r = half(4)
    let v = r ?: return ""
    return "${v} ${r :: -Ok} ${r :: Result<Int, Str>.*}"
}

//--- re_tagging_into_another_arm_is_refused
type R = Good Int | Bad Int

fn other(u: R) [] -> R.Bad Int => !u {
    if u is Good {
        //~ error[fn-syntax:return-mismatch]
        return u
    }
    return Bad(0)
}

fn whole(u: R) [] -> R => !u {
    if u is Good {
        return u
    }
    return Bad(0)
}
