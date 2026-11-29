// [fn-lambda] A lambda parameter's type is written, or comes from the fn
// type expected where the lambda is written; with neither it is refused
// (user decision 2026-11-24). [fn-param-const] A lambda's parameter is a
// constant binding, as a declared fn's is.

//--- a_parameter_with_no_type_and_nothing_expected_is_refused
fn ret2(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    //~ error[fn-lambda:untyped-param]
    let h = (x) -> f(x)
    return h
}

fn main() -> None {
    //~ error[fn-lambda:untyped-param]
    //~ error[fn-lambda:untyped-param]
    let _pair = (a, b) -> 0
    let _n = ret2((x: Int) -> x + 1)
    // A bare type parameter is no fn type: nothing types `x` there either.
    //~ error[fn-lambda:untyped-param]
    let _f = ident((x) -> x)
}

fn ident<T>(x: T) -> T => !x {
    return x
}

//--- a_report_in_the_call_that_is_no_error_does_not_hide_the_refusal
// Only an error says what is wrong: the parameter is still refused beside
// another diagnostic (a `type?` report here, as a warning would be).
fn ident<T>(x: T) -> T => !x {
    return x
}

fn main() -> None {
    //~ error[fn-lambda:untyped-param]
    let _f = ident((x) -> Int {
        let n = 3
        //~ type[Int]
        type?(n)
        return 0
    })
}

//--- a_failed_call_is_one_diagnostic
// The call's own error says what is wrong; the lambda is not refused again,
// nor where a type that failed to resolve is expected.
fn main() -> None {
    //~ error[call-resolve:no-overload]
    let _n = size((x) -> x)
    //~ error[call-resolve:unknown-fn]
    let _m = nope((x) -> x)
    //~ error[name-resolve:unknown-type]
    let _f: Nope = (x) -> x
}

//--- a_lambda_in_a_branch_under_an_annotated_let_is_typed
fn main() -> None {
    let c = size("ab") > 1
    let _f: (x: Int) -> Int = if c { (x) -> x + 1 } else { (x) -> x - 1 }
    let _g: (x: Int) -> Int = { (x) -> x * 2 }
}

//--- an_expected_fn_type_types_the_parameters
fn apply(f: (n: Int) -> Int, v: Int) -> Int {
    return f(v)
}

fn adder(k: Int) -> (x: Int) -> Int {
    return (x) -> x + k
}

fn ret2(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    let h: (x: Int) -> Int = (x) -> f(x)
    return h
}

fn main() -> None {
    let _a = apply((n) -> n * 2, 3)
    let _b = adder(1)
    let _c = ret2((x) -> x)
    let _d = (x: Int) -> x + 1
}

//--- a_lambda_parameter_is_a_constant_binding
struct Player canbe Mut { name: Str, hp: Int }

fn bump<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let h = Mut Player { name: "c", hp: 2 }
    bump(squad, (x) -> {
        //~ error[fn-param-const:assigned]
        x = h
        x.hp = 70
    })
    let _f = (n: Int) -> {
        //~ error[fn-param-const:assigned]
        n = n + 1
        //~ error[fn-param-const:assigned]
        n++
        let m = n + 1
        let _k = m
    }
}
