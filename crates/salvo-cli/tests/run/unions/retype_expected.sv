// [qual-retype] [union-convert] `::` converts a union to a written type, or,
// bare, to the type the position expects: a widening into a larger union, at a
// call argument, an annotated `let`, a typed local and a return. Each backend
// spells the core's conversion.

//--- widen
// Two provenance claims of this file: std's `Ok T | Err E` is `Result<T, E>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
struct Timeout {}
type Waited = Good Int | Bad Str | Timeout

fn read(n: Int) -> Good Int | Bad Str {
    if n > 0 { return good(n) }
    return bad("e${n}")
}

fn show(x: Good Int | Bad Str | Timeout) -> Str {
    if x is Timeout { return "timeout" }
    when x {
        is Good x_good { return "ok ${x_good}" }
        is Bad x_bad {
    return "err ${x_bad}"
        }
    }
}

fn wider(n: Int) -> Good Int | Bad Str | Timeout {
    return read(n)
}

fn main() [use] -> None {
    use StdConsole
    println(show(read(1)))
    println(show(read(-2)))
    let w: Good Int | Bad Str | Timeout = read(3)
    println(show(w))
    let v = read(-4) :: Good Int | Bad Str | Timeout
    println(show(v))
    println(show(wider(5)))
}
//= stdout
//= ok 1
//= err e-2
//= ok 3
//= err e-4
//= ok 5

//--- by_the_subject_type
// A bare `::` argument picks its overload by the subject's own type.
struct A {}
struct B {}
struct C {}

// One overload per union instance: a second on `AnyABC` is refused, so the other takes a payload.
fn f(x: A | B) -> Str { return "two" }
fn f(x: C) -> Str { return "three" }

fn ab() -> A | B { return B {} }

fn main() [use] -> None {
    use StdConsole
    println(f(ab()))
    println(f(C {}))
}

type AnyABC = A | B | C
//= stdout
//= two
//= three
