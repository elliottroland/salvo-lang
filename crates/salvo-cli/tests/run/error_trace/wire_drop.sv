// [error-trace] [error-trace-store] The wire form carries no trace (a decoded `Err` has none); a send in process keeps it.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- wire_drop
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/
import std/codec/

actor effect Keeper {
    send fn keep(r: Result<Int, Str>) => !r
    send fn report(out: Reply<Str>) => !out
}

handler Keeping() for Ordered Keeper {
    mailbox { capacity: 4 }

    state {
        seen: Mut List<Str> = Mut List<Str>()
    }

    send fn keep(r: Result<Int, Str>) => !r {
        seen.add(ErrorTrace.from(r)?.to_str() ?: "none")
    }

    send fn report(out: Reply<Str>) => !out {
        out.send(join(seen, "\n"))
    }
}

fn fail() [Throw<Str>] -> Int {
    throw("lost on the wire")
}

fn main() [use, spawn] {
    use StdConsole()
    let r = try { fail() }
    // The wire form carries the payload only: a decoded `Err` has no trace.
    let again = decode<Result<Int, Str>>(encode(copy(r)))
    if again is Result<Int, Str> back {
        when back {
            is Err e { println("decoded ${e}") }
            is Ok n { println("${n}") }
        }
        println(ErrorTrace.from(back)?.to_str() ?: "none")
    }
    // An in-process send keeps it.
    let keeper = spawn Keeping() on pool(1)
    keeper.keep(r)
    let seen = waitfor out: Reply<Str> {
        keeper.report(out)
    }
    println(seen)
}
//= stdout
//= decoded lost on the wire
//= none
//= thrown    main:28:5   in main/fail
//= called    main:33:19  in main/main
//= caught    main:33:13  in main/main
