// [error-trace] [error-trace-store] `xs[0] ?: throw(_)` and `xs[1] ?: throw(_)` continue their own elements' traces.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- list_places
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn fail(s: Str) [Throw<Str>] -> Int => s {
    throw(copy(s))
}

fn first_of(xs: Array<Result<Int, Str>>) [Throw<Str>] -> Int => !xs {
    return xs[0] ?: throw(_)
}

fn second_of(xs: Array<Result<Int, Str>>) [Throw<Str>] -> Int => !xs {
    return xs[1] ?: throw(_)
}

fn main() [use] {
    use StdConsole()
    let xs = array_of(try { fail("zero") }, try { fail("one") })
    let a = try { first_of(copy(xs)) }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let b = try { second_of(xs) }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:6:5    in main/fail
//= called    main:19:29  in main/main
//= caught    main:19:23  in main/main
//= rethrown  main:10:21  in main/first_of
//= called    main:20:19  in main/main
//= caught    main:20:13  in main/main
//= --
//= thrown    main:6:5    in main/fail
//= called    main:19:51  in main/main
//= caught    main:19:45  in main/main
//= rethrown  main:14:21  in main/second_of
//= called    main:23:19  in main/main
//= caught    main:23:13  in main/main
