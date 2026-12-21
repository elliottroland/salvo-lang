// The trace of a narrowed `Result` [error-trace-store] [rs-trace-hidden-field]: it is
// read from the `Result`'s hidden field before the narrowing that moves the payload out,
// so `cause = result` and `result ?: throw(_)` read the binding, never the moved `Result`.

//--- trace_read_before_the_move
import std/throw/

fn inner() [Throw<Str>] -> Int {
    throw("deep")
}

// The narrowing moves `err` out of `result` (`match result`, not `match &result`); the
// line before it reads the trace.
//~ emits(main.rs): let __trace4_: crate::trace::Trace = (result).__trace_();
//~|         let mut err = match result { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
//~|         return std::ops::ControlFlow::Break(crate::trace::Thrown::start_with_cause(err, "thrown\u{1f}main:16:22\u{1f}main/wrap", &__trace4_.clone()))
fn wrap() [Throw<Str>] -> Int {
    let result = try { inner() }
    when result {
        is Ok n { return n }
        is Err err { throw(err, cause = result) }
    }
}

// `?: throw(_)` continues the trace read before its narrowing.
//~ emits(main.rs): let __trace4_: crate::trace::Trace = (result).__trace_();
//~|         let mut __rest1_ = match &result { crate::std_core_result::Result::Err(__v_, ..) => __v_, _ => unreachable!() };
//~|         return std::ops::ControlFlow::Break(crate::trace::Thrown::continued(__rest1_.to_string(), &__trace4_.clone(), "rethrown\u{1f}main:26:22\u{1f}main/passed_on"))
fn passed_on() [Throw<Str>] -> Int {
    let result = try { inner() }
    return result ?: throw(_)
}

fn main() [use] {
    use StdConsole()
    let a = try { wrap() }
    let b = try { passed_on() }
    println("${a is Err} ${b is Err}")
}
