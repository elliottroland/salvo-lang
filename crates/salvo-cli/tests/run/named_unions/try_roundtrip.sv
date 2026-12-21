// [throw-try] `try { … }` is a `Result<T, M>`: it is returned, passed, matched and thrown on again
// with `?: throw(_)` like any `Result`, and a body throwing several named types collects them into
// a free union.

//--- try_then_throw_again
import std/throw/

struct A { x: Int }
struct B { y: Int }

fn fa(n: Int) [Throw<A>] -> Int {
    if n == 0 { throw(A { x: 10 }) }
    return n
}

fn fb(n: Int) [Throw<B>] -> Int {
    if n == 0 { throw(B { y: 20 }) }
    return n
}

fn both(n: Int, m: Int) [] -> Result<Int, A | B> {
    return try { fa(n) + fb(m) }
}

fn again(n: Int, m: Int) [Throw<A | B>] -> Int {
    let v = both(n, m) ?: throw(_)
    return v * 2
}

fn show(n: Int, m: Int) [Console] -> None {
    let r = try { again(n, m) }
    when r {
        is Ok r_ok { println("ok ${r_ok}") }
        is A { println("A ${r.x}") }
        is B { println("B ${r.y}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(1, 2)
    show(0, 2)
    show(1, 0)
}
//= stdout
//= ok 6
//= A 10
//= B 20

//--- try_gives_a_result_that_is_passed_on
import std/throw/

fn parse(s: Str) [Throw<Str>] -> Int {
    if size(s) == 0 { throw("empty") }
    return size(s)
}

fn twice(r: Result<Int, Str>) [] -> Result<Int, Str> => !r {
    let v = r ?: return _
    return Ok(v * 2)
}

fn show(r: Result<Int, Str>) [Console] -> None {
    when r {
        is Ok r_ok { println("ok ${r_ok}") }
        is Err r_err { println("err ${r_err}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(twice(try { parse("abc") }))
    show(twice(try { parse("") }))
    let r: Result<Int, Str> = try { parse("x") }
    show(r)
}
//= stdout
//= ok 6
//= err empty
//= ok 1

//--- a_body_that_always_exits_is_ok_none
import std/throw/

fn boom() [Throw<Str>] -> Int {
    throw("boom")
}

fn main() [use] -> None {
    use StdConsole()
    let r = try { boom() }
    println(r is Err)
}
//= stdout
//= true

//--- a_kept_one_arm_subset_thrown_throws_its_payload
// `let e = r ?: return 0` keeps `Result.Ok AB`, and `throw(e)` throws the `AB` value it holds.
import std/throw/

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn pick(r: Result<AB, C>) [Throw<AB | C>] -> Int => !r {
    let e = r ?: return 0
    throw(e)
}

fn one(r: Result<Str, Int>) [Throw<Str>] -> Int => !r {
    let e = r ?: return 0
    throw(e)
}

fn show(r: Result<AB, C>) [Console] -> None => !r {
    let o = try { pick(r) }
    when o {
        is Ok o_ok { println("ok ${o_ok}") }
        is AB {
            let ab: AB = o
            when ab {
                is A ab_a { println("A ${ab_a.x}") }
                is B ab_b { println("B ${ab_b.y}") }
            }
        }
        is C { println("C ${o.z}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(Ok(A { x: 1 }))
    show(Ok(B { y: 2 }))
    show(Err(C { z: 3 }))
    let s = try { one(Ok("hi")) }
    when s {
        is Ok s_ok { println("ok ${s_ok}") }
        is Err s_err { println("thrown ${s_err}") }
    }
}
type AB = A | B
//= stdout
//= A 1
//= B 2
//= ok 0
//= thrown hi

//--- arms_of_one_payload_type_keep_their_tags_when_thrown
// `Bad 1` and `Good 1` of `type V = Good Int | Bad Int` are told apart by their tag after the throw,
// thrown through a free row beside `Timeout` and through `Throw<V>` alone.
import std/throw/

struct Timeout { ms: Int }
type V = Good Int | Bad Int

fn f(n: Int) [Throw<V | Timeout>] -> Int {
    if n == 0 { throw(Bad 1) }
    if n == 1 { throw(Good 2) }
    if n == 2 { throw(Timeout { ms: 3 }) }
    return n
}

fn g(n: Int) [Throw<V>] -> Int {
    if n == 0 { throw(Bad 1) }
    if n == 1 { throw(Good 2) }
    return n
}

fn show(n: Int) [Console] -> None {
    let r = try { f(n) }
    when r {
        is Ok r_ok { println("ok ${r_ok}") }
        is Good r_good { println("Good ${r_good}") }
        is Bad r_bad { println("Bad ${r_bad}") }
        is Timeout { println("Timeout ${r.ms}") }
    }
    let s = try { g(n) }
    when s {
        is Ok s_ok { println("ok ${s_ok}") }
        is Err s_err {
            let v: V = s_err
            when v {
                is Good v_good { println("Good ${v_good}") }
                is Bad v_bad { println("Bad ${v_bad}") }
            }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(0)
    show(1)
    show(2)
}
//= stdout
//= Bad 1
//= Bad 1
//= Good 2
//= Good 2
//= Timeout 3
//= ok 2

//--- a_result_and_a_thrown_set_of_the_same_arms_are_two_types
// `Result<AB, C>` and the thrown `AB | C` have the same arms and different tags: a value of one
// is read as its own (`Ok`, `Err`), the other by its members.
import std/throw/

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

type AB = A | B

fn kind(r: Result<AB, C>) -> Str {
    return when r {
        is Ok { "ok" }
        is Err { "err" }
    }
}

fn pick(r: Result<AB, C>) [Throw<AB | C>] -> Int => !r {
    let e = r ?: return 0
    throw(e)
}

fn main() [use] -> None {
    use StdConsole()
    println(kind(Ok(A { x: 1 })))
    println(kind(Err(C { z: 2 })))
    let o = try { pick(Ok(B { y: 3 })) }
    when o {
        is Ok o_ok { println("ok ${o_ok}") }
        is AB { println("ab") }
        is C { println("c") }
    }
}
//= stdout
//= ok
//= err
//= ab
