// [error-trace] [error-trace-store] A row of several messages, and a function generic over the row of a fn value.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- generic_row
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

fn lookup(key: Str) [Throw<Missing | Bad>] -> Int => key {
    return validate(find(key))
}

fn passed<T, ...E>(f: () [Throw<...E>] -> T) [Throw<...E>] -> T => f {
    return f()
}

fn main() [use] {
    use StdConsole()
    let r = try { lookup("port") }
    when r {
        is Err Missing m { println("missing ${m.key}") }
        is Err Bad b { println("bad ${b.why}") }
        is Ok n { println("${n}") }
    }
    println(ErrorTrace.from(r)?.to_str() ?: "none")
    println("--")
    let g = try { passed(() -> validate(-1)) }
    println(ErrorTrace.from(g)?.to_str() ?: "none")
}
//= stdout
//= missing port
//= thrown    main:14:5   in main/find
//= called    main:25:21  in main/lookup
//= called    main:34:19  in main/main
//= caught    main:34:13  in main/main
//= --
//= thrown    main:19:9   in main/validate
//= called    main:42:32  in main/main.<lambda>
//= called    main:29:12  in main/passed
//= called    main:42:19  in main/main
//= caught    main:42:13  in main/main
