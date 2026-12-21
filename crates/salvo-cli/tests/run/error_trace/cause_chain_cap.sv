// [error-trace] [error-trace-store] A retry loop: the chain of causes keeps the 16 newest and prints how many it dropped.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- cause_chain_cap
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

fn attempt(n: Int) [Throw<Str>] -> Int {
    throw("attempt ${n} failed")
}

fn again(n: Int, last: Result<Int, Str>) [Throw<Str>] -> Int => last {
    throw("retry ${n}", cause = last)
}

// Each retry chains the failure before it: the chain keeps the 16 newest causes.
fn retry(times: Int) [Throw<Str>] -> Int {
    let last = try { attempt(0) }
    let i = 1
    while i < times {
        last = try { again(i, last) }
        i = i + 1
    }
    return last ?: throw(_)
}

fn depth(t: ErrorTrace) [] -> Int => t {
    if t.cause is ErrorTrace c {
        return depth(c) + 1
    }
    return 0
}

fn main() [use] {
    use StdConsole()
    let r = try { retry(20) }
    if ErrorTrace.from(r) is ErrorTrace t {
        println("${depth(t)} causes kept, ${t.causes_omitted} omitted")
        let text = t.to_str()
        println(text)
    }
    let few = try { retry(3) }
    if ErrorTrace.from(few) is ErrorTrace t {
        println("${depth(t)} causes kept, ${t.causes_omitted} omitted")
    }
}
//= stdout
//= 16 causes kept, 3 omitted
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= rethrown  main:21:20  in main/retry
//= called    main:33:19  in main/main
//= caught    main:33:13  in main/main
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= caused by:
//= thrown    main:10:5   in main/again
//= called    main:18:22  in main/retry
//= caught    main:18:16  in main/retry
//= ... 3 causes ...
//= 2 causes kept, 0 omitted
