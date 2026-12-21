// [error-trace] [error-trace-store] A throwing call inside an argument, an interpolation and a `?:`.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- expr_position
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative ${n}")
    }
    return n
}

fn add(a: Int, b: Int) [] -> Int {
    return a + b
}

fn in_argument(n: Int) [Throw<Str>] -> Int {
    return add(1, check(n))
}

fn in_interpolation(n: Int) [Throw<Str>] -> Str {
    return "value ${check(n)}"
}

fn in_elvis(n: Int, m: Int?) [Throw<Str>] -> Int {
    return m ?: check(n)
}

fn main() [use] {
    use StdConsole()
    let a = try { in_argument(-1) }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let b = try { in_interpolation(-2) }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
    println("--")
    let c = try { in_elvis(-3, None) }
    println(ErrorTrace.from(c)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:7:9    in main/check
//= called    main:17:19  in main/in_argument
//= called    main:30:19  in main/main
//= caught    main:30:13  in main/main
//= --
//= thrown    main:7:9    in main/check
//= called    main:21:21  in main/in_interpolation
//= called    main:33:19  in main/main
//= caught    main:33:13  in main/main
//= --
//= thrown    main:7:9    in main/check
//= called    main:25:17  in main/in_elvis
//= called    main:36:19  in main/main
//= caught    main:36:13  in main/main
