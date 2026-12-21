// Throwing [throw] [throw-try] [kt-throw-return]: the `Try` class, `throw` and the labelled
// `try`.

//--- throw_returns_a_try_and_try_tests_it
// [kt-throw-return] A throwing fn answers a `salvo.Try`, its value or a `salvo.Thrown` holding
// the message; each call site passes a message on (no exception, no colouring), and `try` is a
// labelled `run` whose throws are `return@label`. `Throw` is never a handler parameter.
// The whole of non-resumption in one program (`THROW_DEMO` in codegen_tests.rs, which also keeps
// the propagation assertion scoped to `measure`).
// The `Try` class is generated once for the program.
//~ emits(try.kt): value class Try<out T, out M>(val value: Any?)
//~ emits(try.kt): class Thrown<out M>(@JvmField val message: M)
//~ !emits(try.kt): RuntimeException
// [throw] The effect itself emits nothing: there are no handlers to
// implement, so an interface for it would be dead code. (The test this came
// from looked in `std/core/throw.kt`, which is never emitted.)
//~ !emits(std/throw.kt): interface Throw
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

fn parse(line: Str) [Throw<Str>, Console] -> Int => !line {
    println("parse ${line}")
    if size(line) == 0 {
        // `throw` returns the message out of the fn.
        //~ emits: return salvo.Try(salvo.Thrown("empty line"))
        throw("empty line")
    }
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

fn measure(line: Str) [Throw<Str>, Console] -> Int => !line {
    let h = open_file(1)
    let fd = copy(h.fd)
    close_file(h)
    let n = parse(line)
    return n + fd
}

fn total(lines: Array<Str>) [Throw<Str>, Console] -> Int => !lines {
    let sum = 0
    for line in lines {
        // A throw leaves the `run` of the `try` as its `Err`, and no signal is caught.
        //~ emits: kotlin.run<salvo.std.core.result.Result<Int, Over>> __try1_@{
        //~ emits: return@__try1_ salvo.std.core.result.Result.Err<Int, Over>(__m_.message)
        //~ !emits: catch (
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

fn main() [use] -> None {
    use StdConsole
    report_text(try { measure("hello") })
    report_text(try { measure("") })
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

//--- a_variable_mutated_only_inside_a_try_body_is_declared_var
// [throw-try] A variable assigned *only* inside a `try` body still needs the
// mutable declaration. `collect_mutated_expr` had no `Expr::Try` arm, so it
// emitted `val counter` next to `counter = counter + 1` and kotlinc
// rejected the output — a [backend-never-wrong] miss caught by nothing but
// the toolchain. (`TRY_MUTATION_DEMO` in codegen_tests.rs.)
import std/throw/

fn risky(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return n
}

fn main() [use] -> None {
    use StdConsole
    //~ emits: var counter: Int = 0
    let counter = 0
    let outcome = try {
        counter = counter + 1
        risky(3)
    }
    println("counter ${counter}")
}

//--- a_generic_throw_is_spelled_with_the_parameter_and_converted_at_the_call
// [kt-throw-return] A generic callee answers `Try<Int, E>`; the call binds `E`, and the message
// is placed into the caller's row at the call as Rust's `propagate` does.
import std/throw/

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

//~ emits: fun<E> generic(r: salvo.std.core.result.Result<Int, E>): salvo.Try<Int, E> {
fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn caller(r: Result<Int, A | B>) [Throw<C | A | B>] -> Int => !r {
    return generic(r)
}

//--- a_message_that_holds_a_type_parameter_is_converted_at_the_call
// [kt-throw-return] A message that holds the parameter (`List<E>`) is spelled with it in the
// callee's `Try` and with the binding in the caller's.
import std/throw/

//~ emits: salvo.Try<Int, List<E>>
fn generic<E>(xs: List<E>) [Throw<List<E>>] -> Int => !xs {
    throw(xs)
}

fn caller(xs: List<Str>) [Throw<List<Str>>] -> Int => !xs {
    return generic(xs)
}

//--- a_throwing_fn_type_answers_a_try
// [kt-throw-return] A fn type with `Throw<M>` answers a `salvo.Try`, and a fn value of it is
// called as a throwing callee is.
import std/throw/

//~ emits: f: (Int) -> salvo.Try<Int, String>
fn apply(n: Int, f: (n: Int) [Throw<Str>] -> Int) [Throw<Str>] -> Int => f {
    //~ emits: salvo.orReturn(f(n)) { __m_ -> return salvo.Try(__m_) }
    return f(n) + 1
}

//--- a_throwing_call_that_is_the_whole_answer_is_returned_as_it_is
// [kt-throw-return] A call returned unchanged, whose callee throws what the caller does and
// answers its type, hands the callee's `Try` on.
import std/throw/

fn leaf(n: Int) [Throw<Str>] -> Int {
    if n == 0 {
        throw("zero")
    }
    return n
}

fn forward(n: Int) [Throw<Str>] -> Int {
    //~ emits:     return salvo.main.leaf(n)
    return leaf(n)
}

fn not_forward(n: Int) [Throw<Str>] -> Int {
    //~ emits:     return salvo.Try((salvo.orReturn(salvo.main.leaf(n)) { __m_ -> return salvo.Try(__m_) } + 1))
    return leaf(n) + 1
}

//--- a_throw_row_that_grows_in_a_generic_function_is_refused
// [throw-row] [union-row] The generic body would throw a set the caller's row does not spell.
import std/throw/

struct A { x: Int }

//~ refused[union-row:grow-not-yet]
fn generic<...E>(r: Result<Int, ...E>) [Throw<A | ...E>] -> Int => !r {
    return r ?: throw(_)
}

//--- error_trace_from_is_not_lowered_yet
// [error-trace-read] Kotlin records no trace yet: a call of `ErrorTrace.from` is refused, never
// answered wrongly. A program that imports `std/throw/` and throws without reading a trace
// emits as before (the cases above).
//~ refused[platform-intrinsic-fn:unsupported-by-kotlin]
import std/throw/

fn load() [Throw<Str>] -> Int {
    throw("no")
}

fn main() [use] {
    use StdConsole()
    let r = try { load() }
    println("${ErrorTrace.from(r) is ErrorTrace}")
}
