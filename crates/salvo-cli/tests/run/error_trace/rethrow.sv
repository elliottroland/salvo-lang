// [error-trace] [error-trace-store] `r ?: throw(_)` continues the trace of `r`; on an `Err` written by hand it starts one, printed as a `throw`.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- rethrow
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn parse(s: Str) [Throw<Str>] -> Int => s {
    if size(s) == 0 {
        throw("empty")
    }
    return size(s)
}

fn load(s: Str) [Throw<Str>] -> Int => s {
    let r = try { parse(s) }
    return r ?: throw(_)
}

fn by_hand(fail: Bool) [Throw<Str>] -> Int {
    let r: Result<Int, Str> = Ok 1
    if fail {
        r = Err "written by hand"
    }
    return r ?: throw(_)
}

fn main() [use] {
    use StdConsole()
    let a = try { load("") }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let b = try { by_hand(true) }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
    let h: Result<Int, Str> = Err "x"
    println(ErrorTrace.from(h)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:7:9    in main/parse
//= called    main:13:19  in main/load
//= caught    main:13:13  in main/load
//= rethrown  main:14:17  in main/load
//= called    main:27:19  in main/main
//= caught    main:27:13  in main/main
//= --
//= thrown    main:22:17  in main/by_hand
//= called    main:30:19  in main/main
//= caught    main:30:13  in main/main
//= none
