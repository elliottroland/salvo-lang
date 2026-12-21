// [error-trace] [error-trace-store] A throw, the calls that pass it on and the `try` that catches it are elements, innermost first.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- throw_site
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn parse(s: Str) [Throw<Str>] -> Int => s {
    if size(s) == 0 {
        throw("empty")
    }
    return size(s)
}

fn twice(s: Str) [Throw<Str>] -> Int => s {
    return parse(s) * 2
}

fn main() [use] {
    use StdConsole()
    let r = try { twice("") }
    if ErrorTrace.from(r) is ErrorTrace t {
        println(t.to_str())
        println("${t.elements.size()} ${t.omitted} ${t.cause is ErrorTrace} ${t.causes_omitted}")
        for e in t.elements {
            println("${e.at} | ${e.function}")
        }
    }
    let ok = try { twice("abc") }
    println("${ErrorTrace.from(ok) is ErrorTrace}")
}
//= stdout
//= thrown    main:7:9    in main/parse
//= called    main:13:12  in main/twice
//= called    main:18:19  in main/main
//= caught    main:18:13  in main/main
//= 4 0 false 0
//= main:7:9 | main/parse
//= main:13:12 | main/twice
//= main:18:19 | main/main
//= main:18:13 | main/main
//= false
