// [error-trace] [error-trace-store] The moved-payload form: the trace is read before the narrowing moves the payload out, for `cause =` and for `?: throw(_)`.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- cause_moved
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Problem {
    text: Str
}

fn inner() [Throw<Problem>] -> Int {
    throw(Problem { text: "deep" })
}

// The payload is moved out of `result` by the narrowing; the trace was read before it.
fn wrap() [Throw<Str>] -> Int {
    let result = try { inner() }
    when result {
        is Ok n { return n }
        is Err err { throw(err.text, cause = result) }
    }
}

fn passed_on() [Throw<Problem>] -> Int {
    let result = try { inner() }
    return result ?: throw(_)
}

fn main() [use] {
    use StdConsole()
    let a = try { wrap() }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let b = try { passed_on() }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:18:22  in main/wrap
//= called    main:29:19  in main/main
//= caught    main:29:13  in main/main
//= caused by:
//= thrown    main:10:5   in main/inner
//= called    main:15:24  in main/wrap
//= caught    main:15:18  in main/wrap
//= --
//= thrown    main:10:5   in main/inner
//= called    main:23:24  in main/passed_on
//= caught    main:23:18  in main/passed_on
//= rethrown  main:24:22  in main/passed_on
//= called    main:32:19  in main/main
//= caught    main:32:13  in main/main
