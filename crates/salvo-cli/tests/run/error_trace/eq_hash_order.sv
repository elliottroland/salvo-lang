// [error-trace] [error-trace-store] A traced `Err` equals, hashes and orders as one written by hand.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- eq_hash_order
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn fail(s: Str) [Throw<Str>] -> Int => s {
    throw(copy(s))
}

// Ordering compares the payloads, never a trace.
fn order(a: Result<Int, Str>, b: Result<Int, Str>) [] -> Int => a, b {
    if a is Err x && b is Err y {
        return cmp(x, y)
    }
    return 9
}

fn main() [use] {
    use StdConsole()
    let thrown = try { fail("x") }
    let by_hand: Result<Int, Str> = Err "x"
    let other: Result<Int, Str> = Err "y"
    println("${thrown == by_hand} ${thrown == other}")
    println("${(hash(thrown) over *) == (hash(by_hand) over *)}")
    println("${order(thrown, by_hand)} ${order(thrown, other)}")
    println("${thrown}")
    when thrown {
        is Err e { println("payload ${e}") }
        is Ok n { println("${n}") }
    }
}
//= stdout
//= true false
//= true
//= 0 -1
//= x
//= payload x
