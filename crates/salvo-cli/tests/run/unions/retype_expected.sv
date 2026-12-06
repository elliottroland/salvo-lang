// [qual-retype] [union-convert] `::` converts a union to a written type, or,
// bare, to the type the position expects: a widening into a larger union, at a
// call argument, an annotated `let`, a typed local and a return. Each backend
// spells the core's conversion.

//--- widen
struct Timeout {}

fn read(n: Int) -> Ok Int | Err Str {
    if n > 0 { return ok(n) }
    return err("e${n}")
}

fn show(x: Ok Int | Err Str | Timeout) -> Str {
    if x is Timeout { return "timeout" }
    if x is Ok { return "ok ${x}" }
    return "err ${x}"
}

fn wider(n: Int) -> Ok Int | Err Str | Timeout {
    return read(n) ::
}

fn main() [use] -> None {
    use StdConsole
    println(show(read(1) ::))
    println(show(read(-2) ::))
    let w: Ok Int | Err Str | Timeout = read(3) ::
    println(show(w))
    let v = read(-4) :: Ok Int | Err Str | Timeout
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

fn f(x: A | B) -> Str { return "two" }
fn f(x: A | B | C) -> Str { return "three" }

fn ab() -> A | B { return B {} }
fn abc() -> A | B | C { return C {} }

fn main() [use] -> None {
    use StdConsole
    println(f(ab() ::))
    println(f(abc() ::))
}

type AnyABC = A | B | C
//= stdout
//= two
//= three
