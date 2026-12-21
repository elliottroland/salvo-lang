// [error-trace] [error-trace-store] A throw from the body of a `for`.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- for_throwing_iterator
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n > 2 {
        throw("too big: ${n}")
    }
    return n
}

fn total(xs: List<Int>) [Throw<Str>] -> Int => xs {
    let sum = 0
    for x in xs {
        sum = sum + check(x)
    }
    return sum
}

fn main() [use] {
    use StdConsole()
    let r = try { total(List(1, 2, 3)) }
    when r {
        is Err e { println(e) }
        is Ok n { println("${n}") }
    }
    println(ErrorTrace.from(r)?.to_str() ?: "none")
}
//= stdout
//= too big: 3
//= thrown    main:7:9    in main/check
//= called    main:15:21  in main/total
//= called    main:22:19  in main/main
//= caught    main:22:13  in main/main
