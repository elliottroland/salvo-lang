// [flow-join] [loop-do] [type-query] Loops walked until what their head knows
// stops changing. A narrowing passed down a chain of copies weakens one link
// per turn, so a chain of n links takes n + 1 walks; every read in the body
// is typed by the last walk, which is in the join of every turn's state, and
// only that walk reports.

fn step(n: Int) [] -> Int | Str {
    if n > 0 {
        return "s"
    }
    return n
}

fn flag(n: Int) [] -> Int | Bool {
    if n > 0 {
        return true
    }
    return n
}

// Three links (four walks): `c` is a `Str` from the third turn on.
fn a_chain_of_three(x: Int | Str, n: Int) [] -> None => x, n {
    let a = x
    let b = x
    let c = x
    if a !is Int || b !is Int || c !is Int {
        return
    }
    let t = 0
    let k = 0
    while k < n {
        //~ type[Int | Str]
        type?(c)
        //~ type[Int | Str]
        type?(b)
        //~ type[Int | Str]
        type?(a)
        //~ error[call-resolve:no-overload]
        t = t + c
        c = copy(b)
        b = copy(a)
        a = step(k)
        k++
    }
    //~ type[Int | Str]
    type?(c)
}

// Four links (five walks), in a `do` loop.
fn a_chain_of_four_in_a_do_loop(x: Int | Str, n: Int) [] -> None => x, n {
    let a = x
    let b = x
    let c = x
    let d = x
    if a !is Int || b !is Int || c !is Int || d !is Int {
        return
    }
    let t = 0
    let k = 0
    do {
        //~ type[Int | Str]
        type?(d)
        if d is Int d_int {
            t = t + d_int
        }
        d = copy(c)
        c = copy(b)
        b = copy(a)
        a = step(k)
        k++
    } while k < n
    let _ = t
}

// A `for` loop's body is walked the same way.
fn a_chain_in_a_for_loop(x: Int | Str, xs: List<Int>) [] -> None => x, xs {
    let a = x
    let b = x
    let c = x
    if a !is Int || b !is Int || c !is Int {
        return
    }
    for k in xs {
        //~ type[Int | Str]
        type?(c)
        c = copy(b)
        b = copy(a)
        a = step(k)
    }
}

// The head widens over several walks: `v` gains `Str` from a chain of two
// links on the third walk, and `Bool` from a chain of three on the fourth.
fn a_head_that_widens_twice(x: Int | Str | Bool, n: Int) [] -> None => x, n {
    let v = x
    let p = x
    let q = x
    let r = x
    if v !is Int || p !is Int || q !is Int || r !is Int {
        return
    }
    let k = 0
    while k < n {
        //~ type[Int | Str | Bool]
        type?(v)
        //~ type[Int | Str]
        type?(p)
        //~ type[Int | Bool]
        type?(q)
        if k > 3 {
            v = copy(p) ::
        } else {
            v = copy(q) ::
        }
        p = step(k) ::
        q = copy(r) ::
        r = flag(k) ::
        k++
    }
}

// An inner loop is walked to its own fixpoint on every walk of the outer
// one; what it reads is the outer loop's last walk.
fn a_chain_across_an_outer_loop(x: Int | Str, n: Int) [] -> None => x, n {
    let a = x
    let b = x
    let c = x
    if a !is Int || b !is Int || c !is Int {
        return
    }
    let k = 0
    while k < n {
        let j = 0
        while j < n {
            //~ type[Int | Str]
            type?(c)
            j++
        }
        c = copy(b)
        b = copy(a)
        a = step(k)
        k++
    }
}

// What only the first turn's state would refuse is not refused: a `when`
// over a variable the entry narrowed to one arm reads the union every turn
// after the first may hold.
fn a_first_turn_refusal_is_not_reported(x: Int | Str, n: Int) [] -> None => x, n {
    let a = x
    let b = x
    if a !is Int || b !is Int {
        return
    }
    let t = 0
    let k = 0
    while k < n {
        when b {
            is Int i { t = t + i }
            is Str s { t = t + size(s) }
        }
        b = copy(a)
        a = step(k)
        k++
    }
    let _ = t
}

// The same refusal on the first turn would leave `t` unknown on the back
// edge; the head keeps `t` an `Int`, and the last walk, which takes the
// `when`, is all that is reported.
fn a_first_turn_refusal_that_would_leave_a_type_unknown(x: Int | Str, n: Int) [] -> None => x, n {
    let a = x
    let b = x
    if a !is Int || b !is Int {
        return
    }
    let t = 0
    let k = 0
    while k < n {
        t = when b {
            is Int i { i }
            is Str s { size(s) }
        }
        //~ type[Int]
        type?(t)
        b = copy(a)
        a = step(k)
        k++
    }
    let _ = t
}

// An error the checker reports once per file is reported by the last walk,
// though the first made it first.
fn a_once_reported_error_in_a_walked_body(x: Int | Str, n: Int) [] -> None => x, n {
    let b = x
    if b !is Int {
        return
    }
    let k = 0
    while k < n {
        //~ error[implicit-resolve:no-fit]
        let s = Set(1.5)
        let _ = size(s)
        b = step(k)
        k++
    }
}

// A derived value moved on the first turn is refused, though every later
// turn moves the owned string the body put in its place: a later walk
// starts from the back edge's links, so the first turn's are the first
// walk's, and its rows of them are kept.
fn a_derived_value_moved_on_the_first_turn(v: Str, n: Int) -> Str => v, n {
    let w = v
    let k = 0
    while k < n {
        if k == 0 {
            //~ error[fate-derived-readonly:shares-fate]
            return w
        }
        w = "fresh"
        k++
    }
    return "none"
}

// A `while`'s condition is tested once before the first walk, and again in
// every walk after it: an error in it is reported once.
fn an_error_in_a_walked_condition(x: Int | Str, n: Int) [] -> None => x, n {
    let a = x
    if a !is Int {
        return
    }
    let k = 0
    //~ error[call-resolve:unknown-fn]
    while k < nope(n) {
        a = step(k)
        k++
    }
}

type AnyIntStrBool = Int | Str | Bool
