// [error-trace] [error-trace-store] A trace past 64 elements keeps the innermost 16 and the outermost 47, and prints the split line.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- deep_recursion
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn down(n: Int) [Throw<Str>] -> Int {
    if n == 0 {
        throw("bottom")
    }
    return down(n - 1) + 1
}

fn main() [use] {
    use StdConsole()
    let r = try { down(10000) }
    if ErrorTrace.from(r) is ErrorTrace t {
        println("${t.elements.size()} kept, ${t.omitted} omitted")
        println(t.to_str())
    }
    println("--")
    let small = try { down(1) }
    println(ErrorTrace.from(small)?.to_str() ?: "none")
    println("--")
    let edge = try { down(61) }
    if ErrorTrace.from(edge) is ErrorTrace e {
        println("${e.elements.size()} kept, ${e.omitted} omitted")
    }
    let past = try { down(62) }
    if ErrorTrace.from(past) is ErrorTrace p {
        println("${p.elements.size()} kept, ${p.omitted} omitted")
    }
}
//= stdout
//= 63 kept, 9940 omitted
//= thrown    main:7:9    in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= ... 9940 elements ...
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:9:12   in main/down
//= called    main:14:19  in main/main
//= caught    main:14:13  in main/main
//= --
//= thrown    main:7:9    in main/down
//= called    main:9:12   in main/down
//= called    main:20:23  in main/main
//= caught    main:20:17  in main/main
//= --
//= 64 kept, 0 omitted
//= 63 kept, 2 omitted
