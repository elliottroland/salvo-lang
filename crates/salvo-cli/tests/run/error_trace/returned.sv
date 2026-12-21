// [error-trace-returned] A `return` or final expression of a function or lambda declared to return std's `Result` adds a `returned` element to a failing value, and starts a trace for an `Err` written by hand; an `Ok`, a stored or passed `Result` and a generic `T` add nothing.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- returned_by_hand
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn parse(s: Str) -> Result<Int, Str> {
    if size(s) == 0 {
        return Err "empty"
    }
    return Ok size(s)
}

fn load(s: Str) -> Result<Int, Str> {
    return parse(s)
}

fn show(r: Result<Int, Str>) [Console] -> None => r {
    println(ErrorTrace.from(r)?.to_str() ?: "none")
}

fn main() [use] {
    use StdConsole()
    show(load(""))
    println("--")
    show(load("ok"))
}
//= stdout
//= returned  main:7:9   in main/parse
//= returned  main:13:5  in main/load
//= --
//= none

//--- caught_returned_rethrown
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn parse(s: Str) [Throw<Str>] -> Int {
    if size(s) == 0 {
        throw("empty")
    }
    return size(s)
}

fn attempt(s: Str) -> Result<Int, Str> {
    return try { parse(s) }
}

fn load(s: Str) [Throw<Str>] -> Int => s {
    let r = attempt(s)
    return r ?: throw(_)
}

fn main() [use] {
    use StdConsole()
    let out = try { load("") }
    println(ErrorTrace.from(out)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:7:9    in main/parse
//= called    main:13:18  in main/attempt
//= caught    main:13:12  in main/attempt
//= returned  main:13:5   in main/attempt
//= rethrown  main:18:17  in main/load
//= called    main:23:21  in main/main
//= caught    main:23:15  in main/main

//--- lambda_returns
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn apply(f: (Int) -> Result<Int, Str>, n: Int) -> Result<Int, Str> => f {
    return f(n)
}

fn main() [use] {
    use StdConsole()
    let by_return = apply((n) -> {
        if n < 0 {
            return Err "negative"
        }
        let ok: Result<Int, Str> = Ok n
        ok
    }, -1)
    println(ErrorTrace.from(by_return)?.to_str() ?: "none")
    println("--")
    let by_final = apply((n) -> {
        let failing: Result<Int, Str> = Err "always"
        failing
    }, 1)
    println(ErrorTrace.from(by_final)?.to_str() ?: "none")
    println("--")
    let fine = apply((n) -> {
        if n < 0 {
            return Err "negative"
        }
        let ok: Result<Int, Str> = Ok n
        ok
    }, 1)
    println(ErrorTrace.from(fine)?.to_str() ?: "none")
}
//= stdout
//= returned  main:13:13  in main/main.<lambda>
//= returned  main:6:5    in main/apply
//= --
//= returned  main:22:9  in main/main.<lambda>
//= returned  main:6:5   in main/apply
//= --
//= none

//--- nothing_added
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Holder {
    r: Result<Int, Str>
}

fn id<T>(x: T) -> T => !x {
    return x
}

fn maybe(r: Result<Int, Str>) -> Result<Int, Str>? => !r {
    return r
}

fn passed(r: Result<Int, Str>) [Console] -> None => r {
    println(ErrorTrace.from(r)?.to_str() ?: "none")
}

fn fail() [Throw<Str>] -> Int {
    throw("boom")
}

fn main() [use] {
    use StdConsole()
    let caught = try { fail() }
    let held = Holder { r: copy(caught) }
    passed(held.r)
    passed(id(copy(caught)))
    let by_hand: Result<Int, Str> = Err "x"
    passed(id(by_hand))
    let boxed = maybe(copy(caught))
    if boxed is Some inner {
        passed(inner)
    }
}
//= stdout
//= thrown    main:22:5   in main/fail
//= called    main:27:24  in main/main
//= caught    main:27:18  in main/main
//= thrown    main:22:5   in main/fail
//= called    main:27:24  in main/main
//= caught    main:27:18  in main/main
//= none
//= thrown    main:22:5   in main/fail
//= called    main:27:24  in main/main
//= caught    main:27:18  in main/main

//--- returned_reads
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Holder {
    r: Result<Int, Str>
}

fn fail() [Throw<Str>] -> Int {
    throw("boom")
}

fn from_field(h: Holder) -> Result<Int, Str> => !h {
    return h.r
}

fn copied(r: Result<Int, Str>) -> Result<Int, Str> {
    return copy(r)
}

fn passed_on(r: Result<Int, Str>) -> Result<Int, Str> => !r {
    return r
}

fn show(r: Result<Int, Str>) [Console] -> None => r {
    println(ErrorTrace.from(r)?.to_str() ?: "none")
}

fn main() [use] {
    use StdConsole()
    let caught = try { fail() }
    let by_hand: Result<Int, Str> = Err "x"
    show(from_field(Holder { r: copy(caught) }))
    println("--")
    show(copied(caught))
    println("--")
    show(passed_on(by_hand))
}
//= stdout
//= thrown    main:10:5   in main/fail
//= called    main:31:24  in main/main
//= caught    main:31:18  in main/main
//= returned  main:14:5   in main/from_field
//= --
//= thrown    main:10:5   in main/fail
//= called    main:31:24  in main/main
//= caught    main:31:18  in main/main
//= returned  main:18:5   in main/copied
//= --
//= returned  main:22:5  in main/passed_on
