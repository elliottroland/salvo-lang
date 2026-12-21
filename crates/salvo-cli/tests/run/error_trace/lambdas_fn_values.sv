// [error-trace] [error-trace-element] Lambdas and fn values: a lambda held in a local, a fn value
// held in a struct field, and a lambda inside a lambda (`<function>.<lambda>.<lambda>`).
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- lambdas_fn_values
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return n
}

struct Step {
    run: (Int) [Throw<Str>] -> Int
}

fn twice(f: (Int) [Throw<Str>] -> Int, n: Int) [Throw<Str>] -> Int => f {
    return f(f(n))
}

fn main() [use] {
    use StdConsole()
    let held: (Int) [Throw<Str>] -> Int = (x) -> check(x - 5)
    let a = try { held(1) }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let step = Step { run: check }
    let b = try { step.run(-1) }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
    println("--")
    let c = try { twice((x) -> twice((y) -> check(y - 3), x), 2) }
    println(ErrorTrace.from(c)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:7:9    in main/check
//= called    main:22:50  in main/main.<lambda>
//= called    main:23:19  in main/main
//= caught    main:23:13  in main/main
//= --
//= thrown    main:7:9    in main/check
//= called    main:27:19  in main/main
//= caught    main:27:13  in main/main
//= --
//= thrown    main:7:9    in main/check
//= called    main:30:45  in main/main.<lambda>.<lambda>
//= called    main:17:14  in main/twice
//= called    main:30:32  in main/main.<lambda>
//= called    main:17:14  in main/twice
//= called    main:30:19  in main/main
//= caught    main:30:13  in main/main
