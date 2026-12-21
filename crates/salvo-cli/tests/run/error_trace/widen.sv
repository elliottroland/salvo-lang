// [error-trace] [error-trace-store] A `Result<Int, A>` widened into `Result<Int, A | B>` keeps its trace, as does a message converted into a wider row.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- widen
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct A {
    n: Int
}

struct B {
    s: Str
}

fn fail_a() [Throw<A>] -> Int {
    throw(A { n: 1 })
}

fn either(flag: Bool) [Throw<A | B>] -> Int {
    if flag {
        throw(B { s: "b" })
    }
    return fail_a()
}

fn widened(r: Result<Int, A>) [] -> Result<Int, A | B> => !r {
    return r
}

fn main() [use] {
    use StdConsole()
    let narrow = try { fail_a() }
    let wide = widened(narrow)
    println(ErrorTrace.from(wide)?.to_str() ?: "none")
    println("--")
    let row = try { either(false) }
    println(ErrorTrace.from(row)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:14:5   in main/fail_a
//= called    main:30:24  in main/main
//= caught    main:30:18  in main/main
//= returned  main:25:5   in main/widened
//= --
//= thrown    main:14:5   in main/fail_a
//= called    main:21:12  in main/either
//= called    main:34:21  in main/main
//= caught    main:34:15  in main/main
