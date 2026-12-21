// The `cause` argument of `throw` [throw-cause] [error-trace-cause]: any `Result`, named
// only, read where it is written and not consumed. What a throw continues is decided by what
// is written [error-trace-continue].

import std/throw/

linear struct Token {
    id: Int
}

fn drop(t: Token) -> None => !t {}

fn step() [Throw<Str>] -> Int {
    throw("step failed")
}

fn load() [Throw<Str>] -> Result<Int, Str> {
    return Ok(1)
}

struct Pair {
    r: Result<Int, Str>
    s: Result<Int, Str>
}

fn pretty(err: Str) -> Str => !err {
    return err
}

// A `Result` of one error type and of a free union of several are both causes.
type Bad = Open Str | Close Int

fn one_row() [Throw<Str>] -> Int {
    let r: Result<Int, Str> = try { step() }
    throw("outer", cause = r)
}

fn many_rows(r: Result<Int, Bad>) [Throw<Str>] -> Int {
    throw("outer", cause = r)
}

// The cause is read, not consumed: it stays usable, and may be the cause of several throws.
fn read_twice(r: Result<Int, Str>, again: Bool) [Throw<Str>] -> Int {
    if again {
        throw("first", cause = r)
    }
    throw("second", cause = r)
}

fn used_after(r: Result<Int, Str>) -> Result<Int, Str> => !r {
    let _ = try { throw("kept", cause = r) }
    return r
}

// Inside the arm that matched `r`, the payload is bound and `cause = r` still names `r`.
fn in_the_arm(str: Str) [Throw<Str>] -> Int {
    let result = try { step() }
    when result {
        is Ok n { return n }
        is Err err { throw(pretty(err), cause = result) }
    }
}

// Not a place: the cause is evaluated once, after the message.
fn computed() [Throw<Str>] -> Int {
    throw("ctx", cause = try { step() })
}

fn computed_call() [Throw<Str>] -> Int {
    throw("ctx", cause = load())
}

// An indexed element is bound the same way.
fn indexed(xs: Array<Result<Int, Str>>) [Throw<Str>] -> Int {
    throw("ctx", cause = xs[0])
}

// Two places of one value are two places: `a.s` is not the narrowing of `a.r`.
fn place_equality(a: Pair) [Throw<Str>] -> Int {
    if a.r is Err e {
        throw("in a.r: ${e}", cause = a.s)
    }
    return 0
}

// An indexed cause is accepted wherever it is written: it is bound to a local, not refused.
fn indexed_in_the_arm(xs: Array<Result<Int, Str>>) [Throw<Str>] -> Int {
    if xs[0] is Err e {
        throw("in xs[0]: ${e}", cause = xs[1])
    }
    return 0
}

// A cause that is no `Result` is refused.
fn not_a_result() [Throw<Str>] -> Int {
    //~ error[throw-cause:not-result]
    throw("outer", cause = "text")
}

fn an_option(o: Int?) [Throw<Str>] -> Int {
    //~ error[throw-cause:not-result]
    throw("outer", cause = o)
}

// Only `cause` is named, and it is never positional.
fn positional(r: Result<Int, Str>) [Throw<Str>] -> Int {
    //~ error[throw-cause:positional]
    throw("outer", r)
}

fn other_name(r: Result<Int, Str>) [Throw<Str>] -> Int {
    //~ error[throw-cause:unknown-argument]
    throw("outer", why = r)
}

fn twice(r: Result<Int, Str>) [Throw<Str>] -> Int {
    //~ error[throw-cause:twice]
    throw("outer", cause = r, cause = r)
}

// `throw(_)` is the message as ever, and a `cause` outside a `throw` is an ordinary argument.
fn rethrow(r: Result<Int, Str>) [Throw<Str>] -> Int {
    return r ?: throw(_)
}

fn not_a_throw(r: Result<Int, Str>) -> Str {
    //~ error[implicit-override:no-implicit]
    return pretty("x", cause = r)
}

// A `Result` moved on is not there to be a cause.
fn moved_then_cause(result: Result<Int, Str>) [Throw<Str>] -> Int => !result {
    let moved = result
    note(moved)
    //~ error[fate-move-mode:bound-away]
    throw("late", cause = result)
}

// A `Result` whose payload is linear cannot be live across a throw, a cause or not.
//~ error[ir-linear-check:leak-at-exit]
fn linear_cause(r: Result<Token, Str>) [Throw<Str>] -> Int => !r {
    throw("outer", cause = r)
}

fn note(r: Result<Int, Str>) -> None => !r {}
