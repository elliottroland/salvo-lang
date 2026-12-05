// [qual-retype] [union-collapse] `::` converts a union to a written type, or,
// bare, to the type the position expects: a widening into a larger union, a
// collapse into a type every arm fits, at a call argument, an annotated
// `let`, a typed local and a return. Each backend spells the core's
// conversion.

//--- widen_and_collapse
struct Timeout {}

fn read(n: Int) -> Ok Int | Err Str {
    if n > 0 { return ok(n) }
    return err("e${n}")
}

fn both(n: Int) -> Ok Int | Err Int {
    if n > 0 { return ok(n) }
    return err(n)
}

fn show(x: Ok Int | Err Str | Timeout) -> Str {
    if x is Timeout { return "timeout" }
    if x is Ok { return "ok ${x}" }
    return "err ${x}"
}

fn takes(n: Int) -> Int { return n * 10 }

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
    let n: Int = both(-6) ::
    let m = both(7) :: Int
    println("${n} ${m}")
    let c: Int = 0
    c = both(8) ::
    println(c)
    println(takes(both(9) ::) + takes(both(-1) :: Int))
}
//= stdout
//= ok 1
//= err e-2
//= ok 3
//= err e-4
//= ok 5
//= -6 7
//= 8
//= 80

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

//--- a_drop_list_collapses_where_its_target_is_written
// A re-typing writes its target: the union a drop list leaves collapses into
// the annotated `let`'s type.
fn pick(n: Int, good: Bool) -> Ok InRange(1, 10) Int | Err InRange(1, 10) Int {
    if n is InRange(1, 10) {
        if good { return ok(n) }
        return err(n)
    }
    unreachable!()
}

fn main() [use] -> None {
    use StdConsole
    let a: Int = pick(3, true) :: -InRange
    let b: Int = pick(4, false) :: -InRange
    println("${a} ${b}")
}
//= stdout
//= 3 4
