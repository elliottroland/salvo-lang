// [error-trace] [error-trace-store] A lambda is `<function>.<lambda>`; a named function passed as a value records its own elements.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- lambda_hops
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return n
}

fn apply(f: (Int) [Throw<Str>] -> Int, n: Int) [Throw<Str>] -> Int => f {
    return f(n)
}

fn main() [use] {
    use StdConsole()
    let via_lambda = try { apply((x) -> check(x) + 1, -1) }
    println(ErrorTrace.from(via_lambda)?.to_str() ?: "none")
    println("--")
    let via_name = try { apply(check, -2) }
    println(ErrorTrace.from(via_name)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:7:9    in main/check
//= called    main:18:41  in main/main.<lambda>
//= called    main:13:12  in main/apply
//= called    main:18:28  in main/main
//= caught    main:18:22  in main/main
//= --
//= thrown    main:7:9    in main/check
//= called    main:13:12  in main/apply
//= called    main:21:26  in main/main
//= caught    main:21:20  in main/main
