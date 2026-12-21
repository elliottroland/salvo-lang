// [error-trace] [error-trace-store] `a.r` and `a.s` hold different traces: each `cause =` and `?:` reads its own.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- field_places
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Pair {
    r: Result<Int, Str>
    s: Result<Int, Str>
}

fn first() [Throw<Str>] -> Int {
    throw("first")
}

fn second() [Throw<Str>] -> Int {
    throw("second")
}

fn chain_s(a: Pair) [Throw<Str>] -> Int => a {
    if a.r is Err why {
        throw("r failed: ${why}", cause = a.s)
    }
    return 0
}

fn continue_s(a: Pair) [Throw<Str>] -> Int => !a {
    return a.s ?: throw(_)
}

fn main() [use] {
    use StdConsole()
    let a = Pair { r: try { first() }, s: try { second() } }
    let x = try { chain_s(a) }
    println(ErrorTrace.from(x)?.to_str() ?: "none")
    println("--")
    let y = try { continue_s(a) }
    println(ErrorTrace.from(y)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:20:9   in main/chain_s
//= called    main:32:19  in main/main
//= caught    main:32:13  in main/main
//= caused by:
//= thrown    main:15:5   in main/second
//= called    main:31:49  in main/main
//= caught    main:31:43  in main/main
//= --
//= thrown    main:15:5   in main/second
//= called    main:31:49  in main/main
//= caught    main:31:43  in main/main
//= rethrown  main:26:19  in main/continue_s
//= called    main:35:19  in main/main
//= caught    main:35:13  in main/main
