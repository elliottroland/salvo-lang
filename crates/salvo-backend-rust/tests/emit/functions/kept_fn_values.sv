//--- a_kept_fn_parameter_is_taken_owned
// [rs-fn-field] A fn handing a fn parameter on to a callee that keeps it
// takes it owned.
fn keeper(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    return f
}

//~ emits: pub fn caller(g: impl Fn(i32) -> i32 + Send + Sync + 'static) -> i32 {
fn caller(g: (x: Int) -> Int) -> Int => !g {
    let k = keeper(g)
    return k(2)
}

fn main() -> None {
    let _n = caller((x) -> x + 1)
}

//--- a_kept_lambda_assigning_a_capture_is_refused
// [rs-fn-field] A kept closure owns copies of its captures, so the write
// would not reach `c` (the Kotlin backend runs it).
fn keeper(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    return f
}

fn main() -> None {
    let c = 0
    //~ refused[rs-fn-field:writes-capture]
    let k = keeper((x) -> {
        c = c + x
        return c
    })
    let _n = k(1)
}

//--- a_call_cycle_hands_on_a_fn_parameter
// [rs-fn-field] Whether a fn keeps its fn parameters is a fixpoint over the
// program: `b` hands `g` to `a`, which keeps it, while `a` hands its own
// `f` to `b`.
fn a(f: (x: Int) -> Int, n: Int) -> (x: Int) -> Int => !f {
    if n > 5 {
        return b(f, 0)
    }
    return f
}

//~ emits: pub fn b(g: impl Fn(i32) -> i32 + Send + Sync + 'static, mut n: i32) -> std::sync::Arc<dyn Fn(i32) -> i32 + Send + Sync> {
fn b(g: (x: Int) -> Int, n: Int) -> (x: Int) -> Int => !g {
    return a(g, n)
}

fn main() -> None {
    let k = b((x) -> x + 1, 7)
    let _n = k(1)
}

//--- a_lambda_handed_round_a_call_cycle_of_kept_callbacks_is_refused
// [rs-fn-field] [backend-never-wrong] A closure built in `a` has a type of
// `a`'s instantiation: `a::<F>` hands `b` one, `b` hands it to `a`, and every
// round instantiates the pair at a new closure type (rustc's recursion
// limit). The Kotlin backend runs it (run data
// `regressions/rust_refusals_kotlin_runs.sv`).
fn a(f: (x: Int) -> Int, n: Int) -> (x: Int) -> Int => !f {
    if n > 5 {
        //~ refused[rs-fn-field:recursive-callback]
        let _m = b((x) -> x * 2, 0)
    }
    return f
}

fn b(g: (x: Int) -> Int, n: Int) -> Int => !g {
    let k = a(g, n)
    return k(1)
}

fn main() -> None {
    let _n = b((x) -> x + 1, 7)
}

//--- a_caller_lending_its_callback_round_the_cycle_is_refused_too
// [rs-fn-field] `a` keeps nothing, but its lent `f` is an `&mut impl FnMut`
// type parameter, so the closure it builds over `f` grows each round too.
fn a(f: (x: Int) -> Int, n: Int) -> Int {
    if n > 5 {
        //~ refused[rs-fn-field:recursive-callback]
        return b((x) -> f(x), 0)
    }
    return f(n)
}

fn b(g: (x: Int) -> Int, n: Int) -> Int => !g {
    let k = keep(g)
    return a(k, n)
}

fn keep(g: (x: Int) -> Int) -> (x: Int) -> Int => !g {
    return g
}

fn main() -> None {
    let _n = b((x) -> x + 1, 7)
}
