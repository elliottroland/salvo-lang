// [error-trace] [error-trace-store] A trace survives being stored in a struct and a list; a copy shares it.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- stored_result
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct Holder {
    r: Result<Int, Str>
}

fn fail() [Throw<Str>] -> Int {
    throw("boom")
}

fn show(r: Result<Int, Str>) [Console] -> None => r {
    println(ErrorTrace.from(r)?.to_str() ?: "none")
}

fn main() [use] {
    use StdConsole()
    let r = try { fail() }
    let held = Holder { r: copy(r) }
    let rs = Mut List<Result<Int, Str>>()
    add(rs, copy(r))
    let shared = copy(r)
    show(held.r)
    for x in rs {
        show(x)
    }
    show(shared)
    show(r)
}
//= stdout
//= thrown    main:10:5   in main/fail
//= called    main:19:19  in main/main
//= caught    main:19:13  in main/main
//= thrown    main:10:5   in main/fail
//= called    main:19:19  in main/main
//= caught    main:19:13  in main/main
//= thrown    main:10:5   in main/fail
//= called    main:19:19  in main/main
//= caught    main:19:13  in main/main
//= thrown    main:10:5   in main/fail
//= called    main:19:19  in main/main
//= caught    main:19:13  in main/main
