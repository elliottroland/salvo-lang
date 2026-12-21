// Recording error traces [error-trace] [error-trace-element] [rs-trace-thrown]: the
// failure path of a call passes the trace on with the call's element, the success
// path gains nothing, and a fn with no throwing call holds no element.

//--- call_passes_the_trace_on
import std/throw/

fn parse(s: Str) [Throw<Str>] -> Int => s {
    if size(s) == 0 {
        // A throw starts a trace at its own element.
        //~ emits(main.rs): return std::ops::ControlFlow::Break(crate::trace::Thrown::start(String::from("empty"), "thrown\u{1f}main:7:9\u{1f}main/parse"));
        throw("empty")
    }
    return size(s)
}

// The `Break` arm of a call holds one `.push(` with the call's element, and the
// `Continue` arm is the value, as before: no recording on the success path.
//~ emits(main.rs): (match crate::parse(s) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => return std::ops::ControlFlow::Break(crate::trace::Thrown { msg: __m_.msg, trace: __m_.trace.push("called\u{1f}main:18:12\u{1f}main/twice") }) })
// The call's element literal appears once.
//~ emits(main.rs) 1: "called\u{1f}main:18:12\u{1f}main/twice"
fn twice(s: Str) [Throw<Str>] -> Int => s {
    return parse(s) * 2
}

// A fn that calls nothing that may throw has no element literal.
//~ emits(main.rs): pub fn quiet(mut n: i32) -> i32 {
//~|     return i32::wrapping_add(n, 1i32);
//~| }
fn quiet(n: Int) [] -> Int {
    return n + 1
}

fn main() [use] {
    use StdConsole()
    // A `try` adds its `caught` element to the trace it puts in the `Err`.
    //~ emits(main.rs): break 'try1_ crate::std_core_result::Result::Err(__t_.msg, __t_.trace.push("caught\u{1f}main:33:13\u{1f}main/main"))
    let r = try { twice("") }
    println("${r is Err} ${quiet(1)}")
}
