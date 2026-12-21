// [error-trace] [error-trace-store] A `cause` that is a `try` or a call (no place); a cause with no trace adds none.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- cause_sources
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn step() [Throw<Str>] -> Int {
    throw("step failed")
}

fn load() [] -> Result<Int, Str> {
    return try { step() }
}

fn from_try() [Throw<Str>] -> Int {
    throw("from a try", cause = try { step() })
}

fn from_call() [Throw<Str>] -> Int {
    throw("from a call", cause = load())
}

fn from_ok() [Throw<Str>] -> Int {
    let fine: Result<Int, Str> = Ok 1
    throw("no cause", cause = fine)
}

fn main() [use] {
    use StdConsole()
    let a = try { from_try() }
    println(ErrorTrace.from(a)?.to_str() ?: "none")
    println("--")
    let b = try { from_call() }
    println(ErrorTrace.from(b)?.to_str() ?: "none")
    println("--")
    let c = try { from_ok() }
    println(ErrorTrace.from(c)?.to_str() ?: "none")
}
//= stdout
//= thrown    main:14:5   in main/from_try
//= called    main:28:19  in main/main
//= caught    main:28:13  in main/main
//= caused by:
//= thrown    main:6:5    in main/step
//= called    main:14:39  in main/from_try
//= caught    main:14:33  in main/from_try
//= --
//= thrown    main:18:5   in main/from_call
//= called    main:31:19  in main/main
//= caught    main:31:13  in main/main
//= caused by:
//= thrown    main:6:5    in main/step
//= called    main:10:18  in main/load
//= caught    main:10:12  in main/load
//= returned  main:10:5   in main/load
//= --
//= thrown    main:23:5   in main/from_ok
//= called    main:34:19  in main/main
//= caught    main:34:13  in main/main
