// A test body may throw any error [test-body-throw]: its fn keeps `[Throw<Failure>]`, a throw
// of another member leaves it as a `Failure` with the member's text. The conversion is the
// test body's alone: any other fn still has to cover what it throws.

import std/throw/

export struct Boom {
    code: Int
}

export struct Quiet {
    n: Int
}

export fn to_str(b: Boom) [] -> Str => b {
    return "boom ${b.code}"
}

export fn boom() [Throw<Boom>] -> None {
    throw(Boom { code: 1 })
}

export fn either(n: Int) [Throw<Boom | Quiet>] -> Int {
    if n == 0 {
        throw(Boom { code: 2 })
    }
    throw(Quiet { n: n })
}

// FILE: main.test.sv

// [test-body-throw] A test calls what throws, with no `try`.
test "a callee's throw" {
    boom()
}

// [test-body-throw] A row of several members, and a throw written in the body.
test "a row" {
    either(1)
    throw(Quiet { n: 3 })
}

// [test-body-throw] A throw of a `Failure` only is the declared row's, as before.
test "a failure" {
    throw(Failure { message: "no" })
}

// [test-body-throw] A `try` of the body catches first.
test "a caught throw" {
    let r = try {
        boom()
    }
    expect(r is Err, "caught")
}

// [test-body-throw] A fn of the annex is no test body: it covers what it throws.
fn a_helper_is_no_test_body() [Throw<Failure>] -> None {
    //~ error[throw-try:message-mismatch]
    boom()
}

// FILE: wrapped.sv

import std/throw/

export struct Wrapped<T> {
    inner: T
}

export struct Plain {
    n: Int
}

export fn to_str<T>(w: Wrapped<T>, ?to_str: (T) -> Str) [] -> Str => w {
    return "wrapped ${to_str(w.inner)}"
}

export fn wrapped() [Throw<Wrapped<Plain>>] -> None {
    throw(Wrapped { inner: Plain { n: 1 } })
}

// FILE: wrapped.test.sv

// [test-body-throw] A `to_str` found for a thrown member whose own implicits cannot be filled
// is refused where the test throws it, not read as having none.
//~ error[implicit-recursive:incomplete]
test "a to_str that cannot be filled" {
    wrapped()
}
