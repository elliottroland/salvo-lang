// The reader of a trace [error-trace-read] [error-trace-element]: `ErrorTrace.from` takes any
// `Result` and answers `ErrorTrace?` without consuming it, and the trace's types read as
// ordinary std structs and a named union.

import std/throw/

fn load() [Throw<Str>] -> Int {
    throw("no")
}

struct Missing {
    key: Str
}

struct Bad {
    why: Str
}

fn kind_name(k: ErrorTraceElementKind) [] -> Str => k {
    return when k {
        is Thrown { "thrown" }
        is Called { "called" }
        is Caught { "caught" }
        is Rethrown { "rethrown" }
        is Returned { "returned" }
    }
}

fn main() [use] {
    use StdConsole()
    let r = try { load() }
    let t = ErrorTrace.from(r)
    //~ type[ErrorTrace?]
    type?(t)
    // `r` is not consumed: it is still readable.
    println("${r is Err}")
    // Any value type and any error row.
    let wide: Result<Str, Missing | Bad> = Ok "x"
    let _w = ErrorTrace.from(wide)
    if t is ErrorTrace trace {
        //~ type[List<ErrorTraceElement>]
        type?(trace.elements)
        //~ type[Int]
        type?(trace.omitted)
        //~ type[ErrorTrace?]
        type?(trace.cause)
        for e in trace.elements {
            println("${kind_name(e.kind)} ${e.at} ${e.function}")
        }
        println(trace.to_str())
    }
    // A value that is no `Result` is no argument of it.
    //~ error[call-resolve:no-overload]
    let _n = ErrorTrace.from(1)
}
