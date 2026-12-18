// [loop-do] [is-narrow-step] [type-query] [type-assert] Types across a `do`
// loop. The body is entered from the loop's entry and from the back edge,
// where the condition held, so it sees the join of the two; after the loop,
// the condition failed (or a `break` left).

struct Parsing(r) canbe Mut {
    str: Str in r
    pos: Idx(str) Int
}

fn at(s: Str, i: Idx(s) Int) [] -> Char => s, i {
    return char_at(s, i)
}

fn step(n: Int) [] -> Int | Str {
    if n > 2 {
        return "done"
    }
    return n
}

// The demo's shape: the index is claimed on entry, and the step's test makes
// the claim again on the back edge, so the body keeps it; after the loop the
// test failed, and the index is the stepped `Int`.
fn a_claimed_index_stepped_in_the_condition(parsing: Mut Parsing(?r)) [] -> None => parsing: Mut {
    let { str, pos } = parsing
    do {
        //~ type[Idx(str) Int]
        type?(pos)
        type!(pos: Idx(parsing.str) Int)
        let _c = char_at(str, pos)
    } while ++pos is Idx(str)
    //~ type[Int]
    type?(pos)
}

// The terminal form reads the same.
fn the_terminal_form(parsing: Mut Parsing(?r)) [] -> None => parsing: Mut {
    let { str, pos } = parsing
    do ... while ++pos is Idx(str)
    //~ type[Idx(str) Int]
    type?(pos)
    let _c = char_at(str, pos)
}

// On entry the index is a plain `Int`: the first pass is not the test's,
// so the body does not have the claim.
fn the_first_pass_is_the_entry_state(s: Str) [] -> None => s {
    let i = 0
    do {
        //~ type[Int]
        type?(i)
        //~ error[call-resolve:no-overload]
        let _c = at(s, i)
    } while ++i is Idx(s)
    //~ type[Int]
    type?(i)
}

// A union narrowed on entry, written in the body and tested again on the
// back edge: the body sees the arm both give; after the loop, the arm the
// failed test leaves.
fn a_union_narrowed_on_entry_and_on_the_back_edge(x: Int | Str) [] -> None {
    let v = x
    if v !is Int {
        return
    }
    do {
        //~ type[Int]
        type?(v)
        let Int v_int = v
        v = step(v_int + 1)
    } while v is Int
    //~ type[IntOrStr.Str]
    type?(v)
}

// The back edge loses the narrowing the entry had: the body sees the join.
fn the_back_edge_loses_the_narrowing(x: Int | Str, n: Int) [] -> None {
    let v = x
    if v !is Int {
        return
    }
    let k = 0
    do {
        //~ type[Int | Str]
        type?(v)
        v = step(k)
        k++
    } while k < n
    //~ type[Int | Str]
    type?(v)
}

// A body that narrows nothing and touches nothing narrowed: the entry's
// narrowing holds throughout, and after.
fn a_body_that_never_narrows(x: Int | Str, n: Int) [] -> None {
    let v = x
    if v !is Int {
        return
    }
    let k = 0
    do {
        //~ type[Int]
        type?(v)
        k++
    } while k < n
    //~ type[Int]
    type?(v)
    let Int v_int2 = v
    let _ = v_int2 + 1
}

// A `break` leaves with what it had: after the loop, the failed test's arm
// joins the break's.
fn a_break_joins_the_failed_test(x: Int | Str, stop: Bool) [] -> None => stop {
    let v = x
    if v !is Int {
        return
    }
    do {
        if stop {
            break
        }
        let Int v_int3 = v
        v = step(v_int3 + 1)
    } while v is Int
    //~ type[Int | Str]
    type?(v)
}

// A `continue` goes to the condition: the state it leaves is tested there,
// with the body's end.
fn a_continue_reaches_the_condition(s: Str, n: Int) [] -> None => s, n {
    let i = 0 as! Idx(s)
    let k = 0
    do {
        //~ type[Int]
        type?(i)
        k++
        if k > 1 {
            i++
            continue
        }
    } while k < n
    //~ type[Int]
    type?(i)
}

type IntOrStr = Int | Str
