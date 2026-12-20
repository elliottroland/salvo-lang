// Throwing [throw] [throw-try] [kt-throw-signal]: the signal class, `throw`
// and the catching `try`.

//--- throw_lowers_to_a_signal_and_try_to_a_catch
// [kt-throw-signal] The JVM's unwinding *is* the propagation: `throw`
// throws a generated stack-trace-less signal, an intermediate frame does
// nothing at all (no `ControlFlow`, no colouring), and `try` is Kotlin's
// own `try`/`catch` *expression*, so the outcome falls out of it. `Throw`
// is never a handler parameter.
// The whole of non-resumption in one program (`THROW_DEMO` in
// codegen_tests.rs, which also keeps the plain-propagation assertion scoped to
// `measure`).
// The signal class is generated once for the program.
//~ emits(throwsignal.kt): class ThrowSignal(val payload: Any?, val tag: String)
//~ emits(throwsignal.kt): RuntimeException(null, null, false, false)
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
        // `throw` throws; the message is *not* wrapped at the throw (the
        // throwing frame cannot know which `try` will catch it).
        //~ emits: throw salvo.ThrowSignal("empty line", "Str")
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
        // The delimiter picks the arm at the catch, by tag.
        //~ emits: catch (__signal_: salvo.ThrowSignal)
        //~ emits: when (__signal_.tag)
        //~ emits: else -> throw __signal_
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

//--- a_generic_throw_is_tagged_at_the_call
// [kt-throw-generic] A throw of a type parameter is tagged with the parameter's name in the
// generic body; the call re-tags it as the type it binds, arm by arm for a union.
import std/throw/

struct A { x: Int }
struct B { y: Int }

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn caller(r: Result<Int, A | B>) [Throw<A | B>] -> Int => !r {
    //~ emits:     return (try { salvo.main.generic(r) } catch (__s_: salvo.ThrowSignal) { if (__s_.tag == "<E>") throw (when (val __t_: Any = (__s_.payload as Any)) { is A -> salvo.ThrowSignal(__t_, "A"); is B -> salvo.ThrowSignal(__t_, "B"); else -> salvo.ThrowSignal(__t_, "A | B") }) else throw __s_ })
    return generic(r)
}


//--- a_generic_throw_that_holds_its_parameter_is_refused
// [kt-throw-generic] A message that holds the parameter (`List<E>`) has no tag a call can
// replace.
import std/throw/

fn generic<E>(xs: List<E>) [Throw<List<E>>] -> Int => !xs {
    throw(xs)
}

//~ refused[kt-throw-generic:holds]
fn caller(xs: List<Str>) [Throw<List<Str>>] -> Int => !xs {
    return generic(xs)
}

//--- a_throw_row_that_grows_in_a_generic_function_is_refused
// [throw-row] [union-row] The generic body would throw a set the caller's row does not spell.
import std/throw/

struct A { x: Int }

//~ refused[union-row:grow-not-yet]
fn generic<...E>(r: Result<Int, ...E>) [Throw<A | ...E>] -> Int => !r {
    return r ?: throw(_)
}
