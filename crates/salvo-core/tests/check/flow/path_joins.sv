// [flow-join] [type-query] [test-data] Where paths meet, a variable's type is
// the join of its types on every path that reaches the point; a path that
// leaves (`return`, `break`, `continue`) is not one of them. Paths that
// disagree on a variable's arm give the union of what they hold, in the
// declared union's arm order [type-union-arm-identity], never the type one
// path narrowed it to.

import std/throw/

struct P {
    x: Int | Str
}

fn step(n: Int) [] -> Int | Str {
    if n > 2 {
        return "s"
    }
    return n
}

fn wants(v: Int | Str) [] -> Bool {
    return v is Int
}

// The defect's repro: the path that skipped the `if` keeps the pre-branch
// type, so `v` is not an `Int` after it.
fn the_path_that_skips_the_if(x: Int | Str, c: Bool) [] -> Int {
    let v = x
    if c {
        if v !is Int {
            return 0
        }
        //~ type[Int]
        type?(v)
    }
    //~ type[Int | Str]
    type?(v)
    //~ error[call-resolve:no-overload]
    return v + 1
}

// With an `else` that does not narrow, and with one that does.
fn an_else_on_either_side(x: Int | Str, c: Bool) [] -> None {
    let v = x
    if c {
        if v !is Int {
            return
        }
    } else {
        let _k = 1
    }
    //~ type[Int | Str]
    type?(v)
    if c {
        let _k = 1
    } else {
        if v !is Int {
            return
        }
    }
    //~ type[Int | Str]
    type?(v)
}

// An `elif` chain: one narrowing branch among several paths.
fn an_elif_chain(x: Int | Str, c: Bool, d: Bool) [] -> None {
    let v = x
    if c {
        if v !is Int {
            return
        }
    } elif d {
        let _k = 1
    }
    //~ type[Int | Str]
    type?(v)
}

// Every path narrows, to different arms: the union of the two, in the
// declared order.
fn two_paths_two_arms(x: Int | Str | Bool, c: Bool) [] -> None {
    let v = x
    if c {
        if v !is Bool {
            return
        }
    } else {
        if v !is Int {
            return
        }
    }
    //~ type[Int | Bool]
    type?(v)
    type!(v: Int | Bool)
}

// Every path narrows to the same arm: the narrowing holds.
fn two_paths_one_arm(x: Int | Str, c: Bool) [] -> Int {
    let v = x
    if c {
        if v !is Int {
            return 0
        }
    } else {
        if v !is Int {
            return 1
        }
    }
    //~ type[Int]
    type?(v)
    let Int v_int = v
    return v_int + 1
}

// Nested branches: the inner join, then the outer one.
fn nested_branches(x: Int | Str | Bool, c: Bool, d: Bool) [] -> None {
    let v = x
    if c {
        if d {
            if v !is Int {
                return
            }
        } else {
            if v !is Str {
                return
            }
        }
        //~ type[Int | Str]
        type?(v)
    }
    //~ type[Int | Str | Bool]
    type?(v)
}

// An inner guard that eliminates every arm but one, and a path that never
// reaches it.
fn a_narrowing_one_path_completes(x: Int | Str, c: Bool) [] -> None {
    let v = x
    if c {
        if v is Int {
            return
        }
        if v is Str {
            let _k = 1
        }
    }
    //~ type[Int | Str]
    type?(v)
}

// A variable assigned on one path: its declared type after the join.
fn assigned_on_one_path(x: Int | Str, c: Bool) [] -> None {
    let v = x
    if v !is Int {
        return
    }
    if c {
        v = step(3)
    }
    //~ type[Int | Str]
    type?(v)
}

// A field narrowing one path made.
fn a_field_narrowed_on_one_path(p: P, c: Bool) [] -> None {
    if c {
        if p.x !is Int {
            return
        }
    }
    //~ type[Int | Str]
    type?(p.x)
}

// A `when` statement whose arms leave the variable differently.
fn a_when_statement(x: Int | Str, y: Int | Bool) [] -> None {
    let v = x
    when y {
        is Int {
            if v !is Int {
                return
            }
        }
        is Bool {
            let _k = 1
        }
    }
    //~ type[Int | Str]
    type?(v)
}

// A `when` on the variable whose leaving arm takes its arm away: what is
// left, in the declared order.
fn a_when_that_leaves(x: Int | Str | Bool) [] -> None {
    let v = x
    when v {
        is Str {
            let _k = 1
        }
        is Int {
            let _k = 2
        }
        is Bool {
            return
        }
    }
    //~ type[Int | Str]
    type?(v)
}

// Guards in an `if` chain whose `else` leaves.
fn guards_in_a_chain(x: Int | Str | Bool) [] -> None {
    let v = x
    if v is Str {
        let _k = 1
    } elif v is Int {
        let _k = 2
    } else {
        return
    }
    //~ type[Int | Str]
    type?(v)
}

// `||`: a place both sides narrow is one of the two.
fn either_side_of_an_or(x: Int | Str | Bool) [] -> None {
    let v = x
    if v is Str || v is Int {
        //~ type[Int | Str]
        type?(v)
    }
}

// A `while` whose body narrows: the loop may not run.
fn after_a_while(x: Int | Str, n: Int) [] -> Int {
    let v = x
    let k = 0
    while k < n {
        k++
        if v !is Int {
            return 0
        }
    }
    //~ type[Int | Str]
    type?(v)
    //~ error[call-resolve:no-overload]
    return v + 1
}

// A `for` whose body narrows.
fn after_a_for(x: Int | Str, xs: List<Int>) [] -> None => xs {
    let v = x
    for _e in xs {
        if v !is Int {
            return
        }
    }
    //~ type[Int | Str]
    type?(v)
}

// A loop's `else` runs only when the loop did not: what follows is reached
// from its end and from the loop that ran.
fn after_a_loop_else(x: Int | Str, xs: List<Int>, n: Int) [] -> None => xs {
    let v = x
    for _e in xs {
        let _k = 1
    } else {
        if v !is Int {
            return
        }
    }
    //~ type[Int | Str]
    type?(v)
    let w = x
    let k = 0
    while k < n {
        k++
    } else {
        if w !is Int {
            return
        }
    }
    //~ type[Int | Str]
    type?(w)
}

// A `break` path joins what follows the loop, and a `continue` path the
// loop's back edge.
fn a_break_and_a_continue(x: Int | Str, n: Int) [] -> None {
    let v = x
    let k = 0
    while k < n {
        k++
        if v is Str {
            break
        }
        //~ type[Int]
        type?(v)
    }
    //~ type[Int | Str]
    type?(v)
    let w = x
    let j = 0
    while j < n {
        j++
        //~ type[Int | Str]
        type?(w)
        if j > 1 {
            w = step(j)
            continue
        }
        if w !is Int {
            return
        }
    }
}

// A throw lands just after its `try`: what follows is reached from the
// body's end and from every throw site, so a guard that throws does not
// narrow past the `try`, nor does one after a call that may throw.
fn parse(s: Str) [Throw<Str>] -> Int {
    if s == "" {
        throw("empty")
    }
    return size(s)
}

fn after_a_try(x: Int | Str, s: Str) [] -> Int {
    let v = x
    let _r = try {
        if v !is Int {
            throw("no")
        }
        //~ type[Int]
        type?(v)
        0
    }
    //~ type[Int | Str]
    type?(v)
    let w = x
    let _t = try {
        let _n = parse(s)
        if w !is Int {
            return 0
        }
        1
    }
    //~ type[Int | Str]
    type?(w)
    let u = x
    let _q = try {
        if u !is Int {
            return 0
        }
        parse(s)
    }
    //~ type[Int]
    type?(u)
    //~ error[call-resolve:no-overload]
    return v + 1
}

// A call through a fn value throws after its arguments run, so a write in
// an argument is on the throw's path.
fn a_throw_after_the_arguments(x: Int | Str, g: (n: Int) [Throw<Str>] -> Int) [] -> Int => g {
    let v = x
    if v !is Int {
        return 0
    }
    let _r = try {
        let _m = g({
            v = "s"
            1
        })
        return 0
    }
    //~ type[Str]
    type?(v)
    return size(v)
}

// The loop head is reached from the entry and from the back edge: the body
// sees the join of the two, not the narrowing the back edge brings.
fn the_head_of_a_loop(x: Int | Str, n: Int) [] -> None {
    let v = x
    let k = 0
    while k < n {
        //~ type[Int | Str]
        type?(v)
        k++
        if v !is Int {
            return
        }
    }
}

// A body that writes another arm into a variable its condition narrowed:
// the condition is tested again in what the body left.
fn a_write_the_head_sees(x: Int | Str | Bool, n: Int) [] -> None {
    let v = x
    if v is Bool {
        return
    }
    let k = 0
    //~ error[call-resolve:no-overload]
    while k < n && wants(v) && v is Int {
        v = true
        k++
    }
}

fn main() {}

type AnyIntStrBool = Int | Str | Bool

//--- a_handle_and_a_borrow_of_one_source_join_as_the_borrow
// [proj-handle] `get` answers a handle, a `for` element over a read-only
// list a borrow of the same list: the join is the borrow, `T in list`, not
// `T` (which made the loop's join `T | T in list`). A `Mut` every path
// keeps stays.
struct Player canbe Mut { name: Str, hp: Int }

fn largest<T>(list: List<T>, ?cmp: (a: T, b: T) -> Int) -> (T in list)? => list {
    let best = get(list, 0) ?: return None
    for x in list {
        //~ type[T in list]
        type?(best)
        if cmp(x, best) > 0 { best = x }
    }
    //~ type[T in list]
    type?(best)
    return best
}

fn weakest(squad: Mut List<Mut Player>) -> Int {
    let best = get(squad, 0) ?: return 0
    for x in iter(squad) {
        if x.hp < best.hp { best = x }
    }
    //~ type[Mut Player in squad]
    type?(best)
    best.hp = 3
    return 0
}

fn main() -> None {
    let _b = largest(List(3, 9, 1)) ?: 0
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    let _w = weakest(squad)
}
