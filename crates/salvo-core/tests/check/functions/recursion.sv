// [fn-recursion-same] [fn-recursion-cycle] [fn-recursion-always] Warnings for
// calls that can recurse forever, in ordinary and stamped functions alike: a
// call that hands the enclosing fn its own values, a cycle of such calls, and
// a fn every path of which calls itself. No call is refused: each is a
// warning, and resolution is what it always was.

import std.throw

// ===== (a) a call with the function's own values =====

fn same_value(x: Int) -> Int {
    if x > 0 {
        //~ warning[fn-recursion-same:same-values]
        return same_value(x)
    }
    return 0
}

// A smaller value is progress.
fn smaller(x: Int) -> Int {
    if x > 0 {
        return smaller(x - 1)
    }
    return 0
}

// No parameters and no effects: every call is in the same state.
fn again() -> Int {
    //~ warning[fn-recursion-same:same-values]
    return again()
}

// A named argument in its own place is the same value.
fn named(a: Int, b: Int = 0) -> Int {
    if a > b {
        //~ warning[fn-recursion-same:same-values]
        return named(a, b = b)
    }
    return a
}

// One warning per written call, though the checker walks a loop body twice.
fn spin(x: Int) -> Int {
    while x > 0 {
        //~ warning[fn-recursion-same:same-values]
        spin(x)
    }
    return 0
}

// After a loop that only returns, the trailing call never runs.
fn trailing(x: Int) -> Int {
    while true {
        if x > 0 {
            return x
        }
    }
    //~ warning[expr-dead-code:unreachable]
    return trailing(x)
}

// The rule is syntactic: a parameter through a `let`, a `copy` or a lambda
// is not seen.
fn aliased(x: Int) -> Int {
    let y = x
    if y > 0 {
        return aliased(y)
    }
    return 0
}

fn copied(x: Int) -> Int {
    if x > 0 {
        return copied(copy(x))
    }
    return 0
}

fn in_lambda(x: Int) -> Int {
    let again = () -> in_lambda(x)
    if x > 0 {
        return again()
    }
    return 0
}

// An operator and an interpolation are calls.
struct Pt {
    x: Int
}

fn eq(a: Pt, b: Pt) -> Bool {
    //~ warning[fn-recursion-same:same-values]
    return a == b
}

fn to_str(p: Pt) -> Str {
    //~ warning[fn-recursion-same:same-values]
    return "${p}"
}

// A call whose implicit is filled with the enclosing fn, given its values.
fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool {
    return eq(a, b)
}

struct Cell {
    v: Int
}

fn eq(a: Cell, b: Cell) -> Bool {
    //~ warning[fn-recursion-same:same-values]
    return same(a, b)
}

// The same state is the same values, unchanged by anything else: a `Mut`
// argument may have changed, a fn value may carry state, an effect may answer
// differently, and parameters in other places are other values.
fn drain(xs: Mut List<Int>) -> None {
    if size(xs) > 0 {
        drain(xs)
    }
}

fn repl() [Console] {
    if readln() != "q" {
        repl()
    }
}

fn gcd(a: Int, b: Int) -> Int {
    if b == 0 {
        return a
    }
    return gcd(b, a)
}

fn loop_until(done: () -> Bool) -> None {
    if !done() {
        loop_until(done)
    }
}

// Inside a tuple, a union or an optional too.
fn tuple_mut(p: (Mut List<Int>, Int)) -> None {
    if size(p.0) > p.1 {
        tuple_mut(p)
    }
}

fn union_mut(u: Mut List<Int> | Int) -> None {
    if u is Int {
        return
    }
    union_mut(u)
}

fn optional_fn(done: (() -> Bool)?, n: Int) -> None {
    if n > 0 {
        optional_fn(done, n)
    }
}

// A struct's `Mut` field stays writable in a read-only value, and a struct may
// hold a fn.
struct Player canbe Mut {
    hp: Int
}

struct Team {
    p: Mut Player
}

fn heal(t: Team) -> None {
    if t.p.hp < 10 {
        t.p.hp = t.p.hp + 1
        heal(t)
    }
}

struct Task {
    run: () -> Bool
}

fn retry(t: Task) -> None {
    if !t.run() {
        retry(t)
    }
}

// A narrowed parameter is still the parameter.
fn narrowed(x: Int | Str) -> Int {
    if x is Int {
        //~ warning[fn-recursion-same:same-values]
        return narrowed(x)
    }
    return 0
}

// An `iter fn`'s call builds a lazy iterator.
struct Walk {
    from: Int
}

iter fn walk(w: Walk) -> Emitted Int | Finished {
    state WalkIter {
        at: Int = w.from
    }
    if at <= 0 {
        for _x in walk(w) {
        }
        return finished()
    }
    at = at - 1
    return emitted(at)
}

// A send to oneself is a message, not a call.
actor effect Ticks {
    send fn tick(n: Int)
}

handler Ticking() for Ticks {
    mailbox { capacity: 1 }

    send fn tick(n: Int) {
        tick@self(n)
    }
}

// ===== (b) cycles of such calls =====

fn even(n: Int) -> Bool {
    if n > 0 {
        //~ warning[fn-recursion-cycle:same-values]
        return odd(n)
    }
    return true
}

fn odd(n: Int) -> Bool {
    return even(n)
}

// Swapped twice is in place.
fn swap_a(a: Int, b: Int) -> Int {
    if a > b {
        //~ warning[fn-recursion-cycle:same-values]
        return swap_b(b, a)
    }
    return a
}

fn swap_b(a: Int, b: Int) -> Int {
    return swap_a(b, a)
}

// Swapped once is not.
fn ping(a: Int, b: Int) -> Int {
    if a > b {
        return pong(b, a)
    }
    return a
}

fn pong(a: Int, b: Int) -> Int {
    return ping(a, b)
}

fn tick_a(n: Int) -> Int {
    if n > 0 {
        return tick_b(n - 1)
    }
    return 0
}

fn tick_b(n: Int) -> Int {
    return tick_a(n)
}

// ===== (c) unconditional recursion =====

//~ warning[fn-recursion-always:every-path]
fn countdown(x: Int) -> Int {
    return countdown(x - 1)
}

//~ warning[fn-recursion-always:every-path]
fn both_ways(x: Int) -> Int {
    if x > 0 {
        return both_ways(x - 1)
    }
    return both_ways(x + 1)
}

// A loop may not run.
fn in_loop(n: Int) -> Int {
    while n > 0 {
        in_loop(n - 1)
    }
    return 0
}

//~ warning[fn-recursion-always:every-path]
fn after_loop(n: Int) -> Int {
    while n > 100 {
        let _m = n
    }
    return after_loop(n - 1)
}

// A path that throws ends the call.
fn thrown(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return thrown(n - 1)
}

// So does a `Never` that is not the call.
fn given_up(n: Int) -> Int {
    if n < 0 {
        //~ warning[assert-fn:todo]
        todo!()
    }
    return given_up(n - 1)
}

// And a call that may throw, and an assertion or an unwrap that may trap.
fn thrower(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return n
}

fn may_throw(n: Int) [Throw<Str>] -> Int {
    let _v = thrower(n)
    return may_throw(n - 1)
}

fn bounded(n: Int) -> Int {
    assert!(n < 10)
    return bounded(n + 1)
}

fn unwrapped(x: Int?, n: Int) -> Int {
    let _v = x ?: unreachable!("absent")
    return unwrapped(x, n - 1)
}

// A throw a `try` catches goes on after it.
//~ warning[fn-recursion-always:every-path]
fn caught(n: Int) -> Int {
    let _r = try {
        thrower(n)
    }
    return caught(n - 1)
}

// One arm of a `when` that returns is a way out.
fn by_arm(x: Int | Str, n: Int) -> Int {
    when x {
        is Int {
            return n
        }
        is Str {
        }
    }
    return by_arm(x, n - 1)
}

//~ warning[fn-recursion-always:every-path]
fn every_arm(x: Int | Str, n: Int) -> Int {
    when x {
        is Int {
            return every_arm(x, n - 1)
        }
        is Str {
            return every_arm(x, n + 1)
        }
    }
}

// The right of `&&` may not run.
fn right_side(n: Int) -> Bool {
    return n > 0 && right_side(n - 1)
}

// A call inside a lambda is not on the path.
fn deferred(n: Int) -> () -> Int {
    return () -> deferred(n - 1)()
}

// Already warned as the same values: not again.
fn give_up(reason: Str) -> Never => !reason {
    //~ warning[fn-recursion-same:same-values]
    return give_up(reason)
}

fn main() [use] {
    use StdConsole()
    let _a = same_value(1) + smaller(1) + again() + named(1, b = 2) + trailing(1) + aliased(1) + copied(1) + in_lambda(1)
    let _b = gcd(4, 2) + swap_a(1, 2) + ping(1, 2) + tick_a(1) + countdown(1) + both_ways(1) + in_loop(1) + after_loop(1)
    let _c = given_up(1) + deferred(1)() + spin(1)
    let _d = bounded(1) + unwrapped(1, 1) + caught(1) + by_arm(1, 1) + every_arm(1, 1) + narrowed(1)
    tuple_mut((Mut List<Int>(), 0))
    union_mut(1)
    optional_fn(None, 1)
    heal(Team { p: Mut Player { hp: 1 } })
    retry(Task { run: () -> true })
    let _r = right_side(1)
    let _t = try {
        thrown(1) + may_throw(1)
    }
    let _e = eq(Pt { x: 1 }, Pt { x: 1 }) && eq(Cell { v: 1 }, Cell { v: 1 }) && even(2)
    let _s = to_str(Pt { x: 1 })
    drain(Mut List<Int>())
    repl()
    loop_until(() -> true)
    for _i in walk(Walk { from: 1 }) {
    }
    give_up("no")
}

type IntOrStr = Int | Str

type ListOrInt = Mut List<Int> | Int

//--- stamps
// [fn-recursion-same] [comptime-instantiate] A union's stamp at an arm with no
// function of its own: the arm's call resolves to the stamp, with the same
// values, at every arm without `eq`, `to_str`, `cmp` or `hash`; the warning
// lands on the arm.
struct A {
    v: Int
}

struct B {
    w: Int
}

//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
//~ warning[fn-recursion-same:same-values]
type U = A | B : Eq<self> by auto, ToStr<self> by auto, Ordered<self> by auto, Hashed<self> by auto

// A recursive struct by auto compares its children, which are smaller.
struct Tree : Eq<self> by auto {
    kids: List<Tree>
}

// A stamp and a fn passing a value between them.
struct C {
    v: Int
}

struct D {
    w: Int
}

type V = C | D : Eq<self> by auto

fn eq(a: C, b: C) -> Bool {
    //~ warning[fn-recursion-cycle:same-values]
    return eq@V(a, b)
}

fn eq(a: D, b: D) -> Bool {
    return a.w == b.w
}

fn main() [use] {
    use StdConsole()
    let u: U = A { v: 1 }
    let v: V = C { v: 1 }
    let t = Tree { kids: List<Tree>() }
    println("${u == u} ${u} ${u < u} ${v == v} ${t == t}")
}
