// A throw is a return value on Kotlin [kt-throw-return]
//
// Compile-and-run data ([test-run-data]): a throwing fn answers its value or its message and each
// call site passes a message on, so what leaves a `try` (a loop exit, a nested lambda, a fn value,
// a generic row, deep recursion, an actor body) has to behave as on Rust.

//--- a_throw_leaves_a_loop_body
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n % 4 == 0 {
        throw("multiple of four: ${n}")
    }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let sum = 0
    for i in List(1, 2, 3, 4, 5, 6) {
        let r = try {
            check(i)
        }
        when r {
            is Ok r_ok { sum = sum + r_ok }
            is Err r_err { println("caught ${r_err}") }
        }
    }
    println("sum ${sum}")
    let r2 = try {
        for j in List(1, 2, 3, 4, 5) {
            check(j)
        }
        100
    }
    when r2 {
        is Ok r2_ok { println("ok ${r2_ok}") }
        is Err r2_err { println("loop body threw ${r2_err}") }
    }
}
//= stdout
//= caught multiple of four: 4
//= sum 17
//= loop body threw multiple of four: 4

// `break` and `continue` in a `try` body leave the loop around the `try`. The Rust backend writes
// the `try` as a labelled block and refuses them there (rustc E0695, ROADMAP).
//--- break_and_continue_inside_a_try
// BACKENDS: kotlin
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n % 4 == 0 {
        throw("multiple of four: ${n}")
    }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let sum = 0
    for i in List(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11) {
        let r = try {
            if i == 1 {
                continue
            }
            if i == 9 {
                break
            }
            check(i)
        }
        when r {
            is Ok r_ok { sum = sum + r_ok }
            is Err r_err { println("caught ${r_err}") }
        }
    }
    println("sum ${sum}")
}
//= stdout
//= caught multiple of four: 0
//= caught multiple of four: 4
//= caught multiple of four: 8
//= sum 23

//--- a_return_out_of_a_try_body
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return n
}

fn first_ok(a: Int, b: Int) -> Int {
    let r = try {
        check(a)
    }
    when r {
        is Ok r_ok { return r_ok }
        is Err { }
    }
    let q = try {
        if b > 0 {
            return -1
        }
        check(b)
    }
    when q {
        is Ok q_ok { return q_ok }
        is Err { return -2 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println("${first_ok(3, 4)} ${first_ok(-3, 4)} ${first_ok(-3, -4)}")
}
//= stdout
//= 3 -1 -2

//--- a_release_owed_in_a_loop_while_a_throw_passes
import std/throw/

linear struct Handle : Next<self, Int> canbe Mut {
    at: Int
}

fn open_handle(from: Int) -> Mut Handle {
    return Mut Handle { at: from }
}

fn next(h: Mut Handle) -> Int? => h: Mut {
    if h.at <= 0 {
        return None
    }
    let v = copy(h.at)
    h.at = h.at - 1
    return v
}

fn close(h: Handle) [Console] -> None => !h {
    println("closed at ${h.at}")
}

fn drain(it: Mut Handle, stop: Int) [Throw<Str>, Console] -> Int => !it {
    let sum = 0
    for n in it {
        if n == stop {
            println("throwing at ${n}")
            close(it)
            throw("hit ${n}")
        }
        sum = sum + n
    }
    close(it)
    return sum
}

fn main() [use] -> None {
    use StdConsole()
    let a = try {
        drain(open_handle(4), 2)
    }
    when a {
        is Ok a_ok { println("sum ${a_ok}") }
        is Err a_err { println("caught ${a_err}") }
    }
    let b = try {
        drain(open_handle(3), 9)
    }
    when b {
        is Ok b_ok { println("sum ${b_ok}") }
        is Err b_err { println("caught ${b_err}") }
    }
}
//= stdout
//= throwing at 2
//= closed at 1
//= caught hit 2
//= closed at 0
//= sum 6

//--- a_throw_through_three_nested_lambdas_and_a_fn_value
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n > 2 {
        throw("too big: ${n}")
    }
    return n
}

fn apply(n: Int, f: (n: Int) [Throw<Str>] -> Int) [Throw<Str>] -> Int => f {
    return f(n) + 1
}

fn delimited(n: Int, f: (n: Int) [Throw<Str>] -> Int) [] -> Str => f {
    let r = try {
        apply(n, f)
    }
    when r {
        is Ok r_ok { return "ok ${r_ok}" }
        is Err r_err { return "thrown ${r_err}" }
    }
}

fn plain(n: Int, f: (n: Int) -> Int) -> Int {
    return f(n)
}

fn main() [use] -> None {
    use StdConsole()
    println(delimited(1, check))
    println(delimited(5, check))
    println(delimited(0, (n: Int) -> {
        return apply(n, (m: Int) -> {
            return apply(m, (k: Int) -> {
                return apply(k, check)
            })
        })
    }))
    println(delimited(7, (n: Int) -> {
        return apply(n, (m: Int) -> {
            return apply(m, (k: Int) -> {
                return apply(k, check)
            })
        })
    }))
    // A lambda that delimits its own throw leaves the `try` around its call alone.
    let inside = try {
        let v = plain(9, (n: Int) -> {
            let r = try {
                check(n)
            }
            when r {
                is Ok r_ok { return r_ok }
                is Err { return -1 }
            }
        })
        check(v + 10)
    }
    when inside {
        is Ok inside_ok { println("lambda answered ${inside_ok}") }
        is Err inside_err { println("escaped ${inside_err}") }
    }
}
//= stdout
//= ok 2
//= thrown too big: 5
//= ok 4
//= thrown too big: 7
//= escaped too big: 9

//--- a_generic_row_at_three_bindings
import std/throw/

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn via_a(r: Result<Int, A>) [Throw<A>] -> Int => !r {
    return generic(r)
}

fn via_ab(r: Result<Int, A | B>) [Throw<C | A | B>] -> Int => !r {
    return generic(r)
}

fn via_str(r: Result<Int, Str>) [Throw<Str>] -> Int => !r {
    return generic(r)
}

fn main() [use] -> None {
    use StdConsole()
    let a: Result<Int, A> = Err A { x: 1 }
    let ab: Result<Int, A | B> = Err B { y: 2 }
    let s: Result<Int, Str> = Err "plain"
    let ok: Result<Int, Str> = Ok 5
    let ra = try { via_a(a) }
    when ra {
        is Ok { println("a ok") }
        is Err ra_err { println("a ${ra_err.x}") }
    }
    let rab = try { via_ab(ab) }
    when rab {
        is Ok { println("ab ok") }
        is A { println("ab A ${rab.x}") }
        is B { println("ab B ${rab.y}") }
        is C { println("ab C ${rab.z}") }
    }
    let rs = try { via_str(s) }
    when rs {
        is Ok { println("s ok") }
        is Err rs_err { println("s ${rs_err}") }
    }
    let ro = try { via_str(ok) }
    when ro {
        is Ok ro_ok { println("o ${ro_ok}") }
        is Err { println("o err") }
    }
}
//= stdout
//= a 1
//= ab B 2
//= s plain
//= o 5

//--- a_recursion_ten_thousand_deep
import std/throw/

fn down(n: Int) [Throw<Str>] -> Int {
    if n == 0 {
        throw("bottom")
    }
    return down(n - 1)
}

fn sum_down(n: Int) [Throw<Str>] -> Int {
    if n == 0 {
        return 0
    }
    return sum_down(n - 1) + 1
}

fn main() [use] -> None {
    use StdConsole()
    let r = try { down(10000) }
    when r {
        is Ok { println("ok") }
        is Err r_err { println("caught ${r_err}") }
    }
    let q = try { sum_down(2000) }
    when q {
        is Ok q_ok { println("sum ${q_ok}") }
        is Err q_err { println("caught ${q_err}") }
    }
}
//= stdout
//= caught bottom
//= sum 2000

//--- a_try_in_an_actor_member_catching_a_helper_throw
import std/throw/

fn helper(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative ${n}")
    }
    return n * 2
}

actor effect Calc {
    send fn run(n: Int, out: Reply<Str>) => !n => !out
}

handler Calculating() for Ordered Calc {
    mailbox { capacity: 8 }

    send fn run(n: Int, out: Reply<Str>) {
        let r = try {
            helper(n)
        }
        when r {
            is Ok r_ok { out.send("ok ${r_ok}") }
            is Err r_err { out.send("caught ${r_err}") }
        }
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let calc = spawn Calculating() on pool(1)
    let a = waitfor out: Reply<Str> {
        calc.run(4, out)
    }
    println(a)
    let b = waitfor out: Reply<Str> {
        calc.run(-4, out)
    }
    println(b)
}
//= stdout
//= ok 8
//= caught negative -4

//--- a_message_that_holds_a_type_parameter
import std/throw/

fn generic<E>(xs: List<E>) [Throw<List<E>>] -> Int => !xs {
    throw(xs)
}

fn caller(xs: List<Str>) [Throw<List<Str>>] -> Int => !xs {
    return generic(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let r = try { caller(List("a", "b")) }
    when r {
        is Ok { println("ok") }
        is Err r_err { println("thrown ${r_err.size()}") }
    }
    let q = try { generic(List(1, 2, 3)) }
    when q {
        is Ok { println("ok") }
        is Err q_err { println("thrown ${q_err.size()}") }
    }
}
//= stdout
//= thrown 2
//= thrown 3

//--- a_generic_throwing_fn_passed_as_a_value
import std/throw/

fn fail<E>(m: E) [Throw<E>] -> Int {
    throw(m)
}

fn call_with(f: (m: Str) [Throw<Str>] -> Int) [] -> Str => f {
    let r = try { f("passed") }
    when r {
        is Ok { return "ok" }
        is Err r_err { return "thrown ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(call_with(fail))
}
//= stdout
//= thrown passed

//--- a_throw_that_is_the_whole_answer_is_forwarded
import std/throw/

fn leaf(n: Int) [Throw<Str>] -> Int {
    if n == 0 {
        throw("zero")
    }
    return n
}

fn forward(n: Int) [Throw<Str>] -> Int {
    return leaf(n)
}

fn forward_unit(n: Int) [Throw<Str>] -> None {
    return unit_leaf(n)
}

fn unit_leaf(n: Int) [Throw<Str>] -> None {
    if n == 0 {
        throw("unit zero")
    }
}

fn tail_in_a_try(n: Int) [Throw<Str>] -> Int {
    let r = try {
        let v = leaf(n)
        if v > 100 {
            return v
        }
        v
    }
    when r {
        is Ok r_ok { return r_ok }
        is Err r_err { throw("inner ${r_err}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    for n in List(2, 0) {
        let a = try { forward(n) }
        when a {
            is Ok a_ok { println("forward ${a_ok}") }
            is Err a_err { println("forward threw ${a_err}") }
        }
        let b = try { forward_unit(n) }
        when b {
            is Ok { println("unit ok") }
            is Err b_err { println("unit threw ${b_err}") }
        }
        let c = try { tail_in_a_try(n) }
        when c {
            is Ok c_ok { println("tail ${c_ok}") }
            is Err c_err { println("tail threw ${c_err}") }
        }
    }
}
//= stdout
//= forward 2
//= unit ok
//= tail 2
//= forward threw zero
//= unit threw unit zero
//= tail threw inner zero

// A list of throwing fn values written by name: the Rust backend wraps each in a closure that
// answers its value without a `ControlFlow` (rustc E0308, ROADMAP 0de).
//--- a_throwing_fn_value_called_from_a_for_variable
// BACKENDS: kotlin
import std/throw/

fn ok_step() [Throw<Str>] -> None {
}

fn bad_step() [Throw<Str>] -> None {
    throw("bad step")
}

fn run_all(steps: List<() [Throw<Str>] -> None>) [Throw<Str>, Console] -> None => !steps {
    for step in steps {
        step()
        println("step done")
    }
}

fn main() [use] -> None {
    use StdConsole()
    let r = try { run_all(List(ok_step, ok_step)) }
    when r {
        is Ok { println("all ok") }
        is Err r_err { println("thrown ${r_err}") }
    }
    let q = try { run_all(List(ok_step, bad_step, ok_step)) }
    when q {
        is Ok { println("all ok") }
        is Err q_err { println("thrown ${q_err}") }
    }
}
//= stdout
//= step done
//= step done
//= all ok
//= step done
//= thrown bad step

//--- a_value_that_throws_nothing_fills_a_throwing_slot
import std/throw/

fn quiet(n: Int) -> Int {
    return n + 1
}

fn apply(n: Int, f: (n: Int) [Throw<Str>] -> Int) [] -> Str => f {
    let r = try { f(n) }
    when r {
        is Ok r_ok { return "ok ${r_ok}" }
        is Err r_err { return "thrown ${r_err}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(apply(1, (n: Int) -> {
        return n * 2
    }))
    println(apply(2, quiet))
    println(apply(3, (n: Int) -> {
        if n > 2 {
            throw("big")
        }
        return n
    }))
    let held: (n: Int) [Throw<Str>] -> Int = (n: Int) -> {
        return n - 1
    }
    let r = try { held(5) }
    when r {
        is Ok r_ok { println("held ${r_ok}") }
        is Err r_err { println("held thrown ${r_err}") }
    }
}
//= stdout
//= ok 2
//= ok 3
//= thrown big
//= held 4

//--- a_handler_calls_a_throwing_fn_it_was_constructed_with
import std/throw/

fn check(n: Int) [Throw<Str>] -> Int {
    if n > 2 {
        throw("too big: ${n}")
    }
    return n
}

effect Source {
    fn pull(n: Int) -> Str
}

handler Pulling(fetch: (n: Int) [Throw<Str>] -> Int) for Source {
    state {
        pulls: Int = 0
    }

    fn pull(n: Int) -> Str {
        pulls = pulls + 1
        let r = try { fetch(n) }
        when r {
            is Ok r_ok { return "got ${r_ok} after ${pulls}" }
            is Err r_err { return "failed ${r_err} after ${pulls}" }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Pulling(check)
    println(pull(1))
    println(pull(7))
}
//= stdout
//= got 1 after 1
//= failed too big: 7 after 2
