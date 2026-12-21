// [error-trace] [error-trace-store] The JSON shape: a failure caught, then thrown again with it as the cause; two sections.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- cause
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Pos {
    at: Int
    why: Str
}

fn next_number(str: Str, pos: Int) [Throw<Pos>] -> Int => str {
    if size(str) <= pos {
        throw(Pos { at: pos, why: "expected a number" })
    }
    return pos
}

fn parse_inner(str: Str) [Throw<Pos>] -> Int => str {
    return next_number(str, 3)
}

fn parse(str: Str) [Throw<Str>] -> Int => str {
    let result = try { parse_inner(str) }
    when result {
        is Ok n { return n }
        is Err err { throw("at ${err.at}: ${err.why}", cause = result) }
    }
}

fn main() [use] {
    use StdConsole()
    let r = try { parse("ab") }
    when r {
        is Err e { println(e) }
        is Ok n { println("${n}") }
    }
    if ErrorTrace.from(r) is ErrorTrace t {
        println(t.to_str())
        if t.cause is ErrorTrace c {
            println("cause has ${c.elements.size()} elements")
        }
    }
}
//= stdout
//= at 3: expected a number
//= thrown    main:25:22  in main/parse
//= called    main:31:19  in main/main
//= caught    main:31:13  in main/main
//= caused by:
//= thrown    main:12:9   in main/next_number
//= called    main:18:12  in main/parse_inner
//= called    main:22:24  in main/parse
//= caught    main:22:18  in main/parse
//= cause has 4 elements
