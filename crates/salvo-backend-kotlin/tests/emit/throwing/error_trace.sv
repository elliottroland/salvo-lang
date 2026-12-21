// Recording error traces [error-trace] [error-trace-element] [kt-trace]: the
// failure path of a call passes the trace on with the call's element, the success
// path gains nothing, and a fn with no throwing call holds no element.

//--- call_passes_the_trace_on
import std/throw/

fn parse(s: Str) [Throw<Str>] -> Int => s {
    if size(s) == 0 {
        // A throw starts a trace at its own element.
        //~ emits: return salvo.Try(salvo.Thrown("empty", salvo.traceStart("thrown\u001Fmain:7:9\u001Fmain/parse")))
        throw("empty")
    }
    return size(s)
}

// The failure arm of a call holds one `thrownPassed` with the call's element, and the success
// path is the value, as before: no recording on the success path.
//~ emits: salvo.orReturn(salvo.main.parse(s)) { __m_ -> return salvo.Try(salvo.thrownPassed(__m_, "called\u001Fmain:18:12\u001Fmain/twice")) }
// The call's element literal appears once.
//~ emits 1: "called\u001Fmain:18:12\u001Fmain/twice"
fn twice(s: Str) [Throw<Str>] -> Int => s {
    return parse(s) * 2
}

// A fn that calls nothing that may throw has no element literal.
//~ emits: fun quiet(n: Int): Int {
//~|     return (n + 1)
//~| }
fn quiet(n: Int) [] -> Int {
    return n + 1
}

fn main() [use] {
    use StdConsole()
    // A `try` adds its `caught` element to the trace it puts in the `Err`.
    //~ emits: salvo.tracePush(salvo.tracePush(__m_.trace, "called\u001Fmain:33:19\u001Fmain/main"), "caught\u001Fmain:33:13\u001Fmain/main")
    let r = try { twice("") }
    println("${r is Err} ${quiet(1)}")
}

//--- the_hidden_field_is_a_body_property_and_a_narrowing_reads_the_trace_first
// [kt-trace-hidden-field] std's `Result.Err` holds the trace in its body, so the data class's
// equality, hashing and text ignore it; a `Result` read for `?: throw(_)` has its trace read
// before the payload is taken out.
//~ emits(std/core/result.kt): data class Err<T, E>(override val value: E) : Result<T, E>, salvo.Traced {
//~ emits(std/core/result.kt): override var trace: salvo.Trace? = null
//~ !emits(std/core/result.kt): data class Ok<T, E>(override val value: T) : Result<T, E>, salvo.Traced
import std/throw/

fn rethrow(r: Result<Int, Str>) [Throw<Str>] -> Int => !r {
    //~ emits: val __trace3_: salvo.Trace? = salvo.traceOf(r)
    //~ emits: salvo.Thrown(__rest1_, salvo.traceContinued(__trace3_, "rethrown\u001Fmain:
    return r ?: throw(_)
}

//--- a_forwarded_call_adds_its_element_and_a_cause_chains_a_trace
// [kt-trace] A call returned as it is hands the callee's `Try` on through `passTry`, which adds
// the call's element to a failure and leaves a success alone; `cause = r` starts a trace over the
// trace of `r`.
import std/throw/

fn leaf(n: Int) [Throw<Str>] -> Int {
    if n == 0 {
        throw("zero")
    }
    return n
}

fn forward(n: Int) [Throw<Str>] -> Int {
    //~ emits: return salvo.passTry(salvo.main.leaf(n), "called\u001Fmain:
    return leaf(n)
}

fn chained(r: Result<Int, Str>) [Throw<Str>] -> Int => !r {
    when r {
        is Ok n { return n }
        is Err e {
            //~ emits: salvo.traceCause("thrown\u001Fmain:
            throw("while loading: ${e}", cause = r)
        }
    }
}

//--- an_err_rebuilt_into_another_result_carries_its_trace
// [kt-trace-hidden-field] A widening and a copy rebuild the `Err` and share the trace of the
// one they replace.
import std/throw/

struct A {
    n: Int
}

struct B {
    s: Str
}

fn widened(r: Result<Int, A>) [] -> Result<Int, A | B> => !r {
    //~ emits: salvo.carryTrace(it,
    return r
}

fn copied(r: Result<Int, A>) [] -> Result<Int, A> {
    //~ emits: salvo.carryTrace(it,
    return copy(r)
}
