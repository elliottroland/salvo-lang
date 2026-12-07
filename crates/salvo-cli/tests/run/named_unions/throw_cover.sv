// [throw-row] A callee's `[Throw<A>]` is covered by a caller's `[Throw<B>]` when `A`'s members are
// a subset of `B`'s, and the thrown value is rebuilt into the caller's row where the member
// order differs. `try` still gives `Ok T | Thrown M`; the tests read `M` through a named union
// that lists the members (the `try` of a row answers a `Result` from N10b).

//--- a_member_thrown_through_wider_rows_arrives_as_itself
import std.throw

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn fa(n: Int) [Throw<A>] -> Int {
    if n == 0 { throw(A { x: 10 }) }
    return n
}

fn fb(n: Int) [Throw<B>] -> Int {
    if n == 0 { throw(B { y: 20 }) }
    return n
}

fn fc(n: Int) [Throw<C>] -> Int {
    if n == 0 { throw(C { z: 30 }) }
    return n
}

fn both(n: Int, m: Int) [Throw<A | B>] -> Int {
    return fa(n) + fb(m)
}

fn wide(n: Int, m: Int, k: Int) [Throw<C | B | A>] -> Int {
    return both(n, m) + fc(k)
}

fn show(n: Int, m: Int, k: Int) [Console] -> None {
    let r = try { wide(n, m, k) }
    when r {
        is Ok { println("ok ${r}") }
        is Thrown {
            let t: A | B | C = r
            when t {
                is A { println("A ${t.x}") }
                is B { println("B ${t.y}") }
                is C { println("C ${t.z}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(0, 1, 1)
    show(1, 0, 1)
    show(1, 1, 0)
    show(1, 1, 1)
}

type AnyABC = A | B | C
//= stdout
//= A 10
//= B 20
//= C 30
//= ok 3

//--- a_thrown_member_is_lifted_into_the_row
import std.throw

struct A { x: Int }
struct B { y: Int }

fn lift(n: Int) [Throw<A | B>] -> Int {
    if n > 0 {
        throw(B { y: n })
    }
    throw(A { x: n })
}

fn show(n: Int) [Console] -> None {
    let r = try { lift(n) }
    when r {
        is Ok { println("ok") }
        is Thrown {
            let t: A | B = r
            when t {
                is A { println("A ${t.x}") }
                is B { println("B ${t.y}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(3)
    show(-2)
}

type AorB = A | B
//= stdout
//= B 3
//= A -2

//--- a_named_union_row_takes_its_arms_and_a_member_beside_it
import std.throw

struct Timeout { ms: Int }
type Code = Bad Int | Worse Str

fn fail(n: Int) [Throw<Code>] -> Int {
    if n == 0 { throw(Bad 1) }
    if n == 1 { throw(Worse "w") }
    return n
}

fn guarded(n: Int, ms: Int) [Throw<Code | Timeout>] -> Int {
    if ms > 100 { throw(Timeout { ms: ms }) }
    return fail(n)
}

fn show(n: Int, ms: Int) [Console] -> None {
    let r = try { guarded(n, ms) }
    when r {
        is Ok { println("ok ${r}") }
        is Thrown {
            let t: Code | Timeout = r
            when t {
                is Code {
                    let c: Code = t
                    when c {
                        is Bad { println("Bad ${c}") }
                        is Worse { println("Worse ${c}") }
                    }
                }
                is Timeout { println("Timeout ${t.ms}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(0, 1)
    show(1, 1)
    show(5, 500)
    show(5, 1)
}

type Failure = Code | Timeout
//= stdout
//= Bad 1
//= Worse w
//= Timeout 500
//= ok 5

//--- a_payload_passed_straight_on_becomes_a_throw_of_its_row
import std.throw

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn pass(r: Result<Int, A | B>) [Throw<C | A | B>] -> Int {
    return r ?: throw(_)
}

fn pass_one(r: Result<Int, Str>) [Throw<Str>] -> Int {
    return r ?: throw(_)
}

fn show(r: Result<Int, A | B>) [Console] -> None {
    let o = try { pass(r) }
    when o {
        is Ok { println("ok ${o}") }
        is Thrown {
            let t: A | B | C = o
            when t {
                is A { println("A ${t.x}") }
                is B { println("B ${t.y}") }
                is C { println("C ${t.z}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(Ok(4))
    show(Err(B { y: 5 }))
    show(Err(A { x: 6 }))
    let s = try { pass_one(Err("bad")) }
    when s {
        is Ok { println("ok") }
        is Thrown { println("thrown ${s}") }
    }
}

type AnyABC = A | B | C
//= stdout
//= ok 4
//= B 5
//= A 6
//= thrown bad

//--- a_payload_passed_straight_on_inside_a_try_is_rebuilt_into_its_message
import std.throw

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn main() [use] -> None {
    use StdConsole()
    let first: Result<Int, A | B> = Err(B { y: 5 })
    let r1 = try {
        let n = first ?: throw(_)
        n
    }
    when r1 {
        is Ok { println("ok") }
        is Thrown { println("thrown") }
    }
    let second: Result<Int, A | B> = Err(A { x: 6 })
    let r2 = try {
        let c: Result<Int, C> = Err(C { z: 1 })
        let k = c ?: throw(_)
        let n = second ?: throw(_)
        n + k
    }
    when r2 {
        is Ok { println("ok") }
        is Thrown {
            let t: A | B | C = r2
            when t {
                is A { println("A ${t.x}") }
                is B { println("B ${t.y}") }
                is C { println("C ${t.z}") }
            }
        }
    }
}

type AnyABC = A | B | C
//= stdout
//= thrown
//= C 1

//--- a_row_generic_function_passes_its_row_to_the_throw
import std.throw

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn caller(r: Result<Int, A | B>) [Throw<C | A | B>] -> Int => !r {
    return generic(r)
}

fn main() [use] -> None {
    use StdConsole()
    let bad: Result<Int, A | B> = Err(A { x: 8 })
    let o = try { caller(bad) }
    when o {
        is Ok { println("ok") }
        is Thrown {
            let t: A | B | C = o
            when t {
                is A { println("A ${t.x}") }
                is B { println("B ${t.y}") }
                is C { println("C ${t.z}") }
            }
        }
    }
    let fine: Result<Int, A | B> = Ok(2)
    let p = try { caller(fine) }
    when p {
        is Ok { println("ok ${p}") }
        is Thrown { println("thrown") }
    }
}

type AnyABC = A | B | C
//= stdout
//= A 8
//= ok 2

//--- a_fn_value_throwing_a_row_is_called_under_the_same_row
import std.throw

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn apply(f: (n: Int) [Throw<A | B>] -> Int, n: Int) [Throw<C | A | B>] -> Int {
    return f(n)
}

fn pick(n: Int) [Throw<A | B>] -> Int {
    if n == 0 { throw(A { x: 1 }) }
    if n == 1 { throw(B { y: 2 }) }
    return n
}

fn show(n: Int) [Console] -> None {
    let o = try { apply(pick, n) }
    when o {
        is Ok { println("ok ${o}") }
        is Thrown {
            let t: A | B | C = o
            when t {
                is A { println("A ${t.x}") }
                is B { println("B ${t.y}") }
                is C { println("C ${t.z}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(0)
    show(1)
    show(7)
}

type AnyABC = A | B | C
//= stdout
//= A 1
//= B 2
//= ok 7

//--- a_generic_throw_bound_to_one_member_lands_in_a_wider_try
// A generic function's throw is tagged where it is called, with the type the call binds: one
// member here, caught by a `try` whose message has two.
import std.throw

struct A { x: Int }
struct C { z: Int }

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn fc(n: Int) [Throw<C>] -> Int {
    if n == 0 { throw(C { z: 1 }) }
    return n
}

fn caller(r: Result<Int, A>, n: Int) [Throw<A | C>] -> Int => !r {
    return generic(r) + fc(n)
}

fn show(r: Result<Int, A>, n: Int) [Console] -> None => !r {
    let o = try { caller(r, n) }
    when o {
        is Ok { println("ok ${o}") }
        is Thrown {
            let t: A | C = o
            when t {
                is A { println("A ${t.x}") }
                is C { println("C ${t.z}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(Err(A { x: 8 }), 1)
    show(Ok(2), 0)
    show(Ok(2), 3)
}

type AC = A | C
//= stdout
//= A 8
//= C 1
//= ok 5
