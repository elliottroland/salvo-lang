// [error-trace] [error-trace-store] A pattern binds the payload only, interpolation prints no trace, a copy shares it, another union holds the payload only.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- pattern_interp_copy
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

type Choice = Left Int | Right Str

fn fail() [Throw<Str>] -> Int {
    throw("why")
}

fn as_choice(r: Result<Int, Str>) [] -> Choice => !r {
    return when r {
        is Ok n { Left n }
        is Err e { Right e }
    }
}

fn main() [use] {
    use StdConsole()
    let r = try { fail() }
    // A pattern binds the payload only, and interpolation prints it.
    if r is Err e {
        println("bound ${e}")
    }
    println("text ${r}")
    // A copy shares the trace.
    let c = copy(r)
    println(ErrorTrace.from(c)?.to_str() ?: "none")
    // Another union holds the payload only.
    let ch = as_choice(r)
    when ch {
        is Left n { println("left ${n}") }
        is Right s { println("right ${s}") }
    }
}
//= stdout
//= bound why
//= text why
//= thrown    main:8:5    in main/fail
//= called    main:20:19  in main/main
//= caught    main:20:13  in main/main
//= right why
