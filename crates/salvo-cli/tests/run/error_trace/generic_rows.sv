// [error-trace] [error-trace-element] Generic rows: one function generic over the row of a fn
// value, instantiated at two rows, and a failure widened into a larger row as it passes on,
// each keeping one trace.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- generic_rows
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Missing {
    key: Str
}

struct Bad {
    why: Str
}

fn find(key: Str) [Throw<Missing>] -> Int => key {
    throw(Missing { key: copy(key) })
}

fn validate(n: Int) [Throw<Bad>] -> Int {
    if n < 0 {
        throw(Bad { why: "negative" })
    }
    return n
}

fn passed<T, ...E>(f: () [Throw<...E>] -> T) [Throw<...E>] -> T => f {
    return f()
}

// The `Missing` of `passed`'s row becomes an arm of `Missing | Bad` as it passes on.
fn wider(key: Str) [Throw<Missing | Bad>] -> Int => key {
    return validate(passed(() -> find(key)))
}

fn main() [use] {
    use StdConsole()
    let a = try { passed(() -> find("a")) }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let b = try { passed(() -> validate(-1)) }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
    println("--")
    let c = try { wider("port") }
    if c is Err Missing m {
        println("missing ${m.key}")
    }
    println(ErrorTrace.from(c)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:14:5   in main/find
//= called    main:35:32  in main/main.<lambda>
//= called    main:25:12  in main/passed
//= called    main:35:19  in main/main
//= caught    main:35:13  in main/main
//= --
//= thrown    main:19:9   in main/validate
//= called    main:38:32  in main/main.<lambda>
//= called    main:25:12  in main/passed
//= called    main:38:19  in main/main
//= caught    main:38:13  in main/main
//= --
//= missing port
//= thrown    main:14:5   in main/find
//= called    main:30:34  in main/wider.<lambda>
//= called    main:25:12  in main/passed
//= called    main:30:21  in main/wider
//= called    main:41:19  in main/main
//= caught    main:41:13  in main/main
