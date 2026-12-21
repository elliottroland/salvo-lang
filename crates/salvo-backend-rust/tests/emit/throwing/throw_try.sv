// throw and `try` [throw] [throw-try] [rs-throw-controlflow].

//--- throw_and_try
// The whole of non-resumption in one program: propagation through a frame
// that declares the effect, a linear resource released *before* the call that
// may throw (which is the only way since `defer` was removed, 2026-09-10 —
// the checker rejects holding it across the call), two message types meeting
// at one delimiter
// (`Result<Int, Bad | Over>`), a may-throw call inside a loop, and a nested
// delimiter that must not swallow the outer throw.
//
// throw_lowers_to_controlflow:
// [rs-throw-controlflow] A fn that may throw returns `ControlFlow<Thrown<M>, T>`:
// the message and its trace are the `Break` payload [rs-trace-thrown], so
// `throw` is a plain return and propagation a `match` — no handler, no
// dispatch, and no allocation on the success path. `Throw` is never a
// `&mut dyn` parameter.
//
// try_lowers_to_a_labelled_block:
// [rs-try-label] `try` is a *labelled block*, not a closure: nothing is
// captured (the body reads the fn's effect parameters directly), and an
// throw inside it breaks the label with the outcome's thrown arm.

// [throw] The effect emits no trait: there are no handlers to implement.
//~ !emits(std/throw.rs): trait Throw
import std/throw/

linear struct FileHandle {
    fd: Int
}

fn close(x: FileHandle) -> None => !x {}


fn open_file(n: Int) [Console] -> FileHandle {
    println("open ${n}")
    return FileHandle {fd: n}
}

fn close_file(h: FileHandle) [Console] -> None => !h {
    println("close fd=${h.fd}")
    close(h)
}

//~ emits(main.rs): pub fn parse(console_: &crate::std_core_console::Console, mut line: String) -> std::ops::ControlFlow<crate::trace::Thrown<String>, i32>
fn parse(line: Str) [Throw<Str>, Console] -> Int => !line {
    println("parse ${line}")
    if size(line) == 0 {
        //~ emits(main.rs): return std::ops::ControlFlow::Break(crate::trace::Thrown::start(String::from("empty line"), "thrown\u{1f}main:
        throw("empty line")
    }
    //~ emits(main.rs): return std::ops::ControlFlow::Continue(
    return size(line)
}

struct Over {
    n: Int
}

struct Bad {
    why: Str
}

fn limit(n: Int) [Throw<Over>] -> Int {
    if n > 4 {
        throw(Over { n: n })
    }
    return n
}

fn vet(n: Int) [Throw<Bad>] -> Int {
    if n < 0 {
        throw(Bad { why: "negative" })
    }
    return n
}

// [rs-exit-splice] With nothing pending at the exit, propagation is the
// plain re-raise, with the call's element added [rs-trace-thrown]: the
// release was written before the call, so the throw path owes nothing.
fn measure(line: Str) [Throw<Str>, Console] -> Int => !line {
    let h = open_file(1)
    let fd = copy(h.fd)
    //~ emits(main.rs): crate::close_file(console_, h);
    //~|     let mut n: i32 = (match crate::parse(console_, line) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => return std::ops::ControlFlow::Break(crate::trace::Thrown { msg: __m_.msg, trace: __m_.trace.push("called\u{1f}main:
    close_file(h)
    let n = parse(line)
    return n + fd
}

fn total(lines: Array<Str>) [Throw<Str>, Console] -> Int => !lines {
    let sum = 0
    for line in lines {
        //~ emits(main.rs): break 'try1_ crate::std_core_result::Result::Err(__t_.msg, __t_.trace.push("caught\u{1f}
        let inner = try {
            limit(size(line))
        }
        when inner {
            is Ok inner_ok {
                println("within limit ${inner_ok}")
            }
            is Err inner_err {
                println("over limit ${inner_err.n}")
            }
        }
        sum = sum + parse(line)
    }
    return sum
}

fn report_text(outcome: Result<Int, Str>) [Console] -> None => !outcome {
    when outcome {
        is Ok outcome_ok {
            println("ok ${outcome_ok}")
        }
        is Err outcome_err {
            println("thrown: ${outcome_err}")
        }
    }
}

//~ emits(main.rs): 'try1_: {
//~ !emits(main.rs): || -> ControlFlow
fn main() [use] -> None {
    use StdConsole
    report_text(try { measure("hello") })
    report_text(try { measure("") })
    // Two message types meeting at one delimiter wrap into the message
    // union's arms [type-union-arm-identity]; a single type stays bare.
    //~ emits(main.rs): break 'try3_ crate::std_core_result::Result::Err(crate::free_unions::Free_Bad_Over_8b34350e::Bad(__t_.msg), __t_.trace.push("caught\u{1f}
    //~ emits(main.rs): break 'try3_ crate::std_core_result::Result::Err(crate::free_unions::Free_Bad_Over_8b34350e::Over(__t_.msg), __t_.trace.push("caught\u{1f}
    let mixed = try {
        let n = vet(size("longer line"))
        limit(n)
    }
    when mixed {
        is Ok mixed_ok {
            println("mixed ok ${mixed_ok}")
        }
        is Err {
            println("mixed thrown")
        }
    }
    let counted = try {
        total(array_of("ab", "cdefg"))
    }
    when counted {
        is Ok counted_ok {
            println("counted ${counted_ok}")
        }
        is Err counted_err {
            println("counted thrown: ${counted_err}")
        }
    }
    println("done")
}
