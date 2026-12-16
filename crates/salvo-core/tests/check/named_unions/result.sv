// [result-type] std's `Result<T, ...E> = Ok T ?| Err ...E`: a written `Ok T | Err E` is
// `Result<T, E>` (its arguments inferred from the payloads), `Result<Int>` is its `Ok` arm
// alone, `Ok T | Err E | None` is `Result<T, E>?`, and `?:` takes the marked `Err` arm.
// `Err` is no qualifier: a set with a third arm (`Ok T | Eof | Err E`) is held by no union.

//--- the_two_arm_form_is_result
fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err "odd"
}

fn spelled(n: Int) [] -> Result<Int, Str> {
    return half(n)
}

fn reads() [] -> Int {
    let _r = half(4)
    //~ type[Result<Int, Str>]
    type?(_r)
    let _s = spelled(2)
    //~ type[Ok Int | Err Str]
    type?(_s)
    return 0
}

//--- a_pick_takes_the_err_arm
fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err "odd"
}

fn picks() [] -> Int {
    let m = half(3) ?: -1
    //~ type[Int]
    type?(m)
    let v = half(4) ?: return 0
    //~ type[Int]
    type?(v)
    return m + v
}

//--- a_result_of_no_error_is_its_ok_arm
fn only() [] -> Int {
    let o: Result<Int> = Ok 3
    //~ type[Result.Ok Int]
    type?(o)
    //~ warning[arm-marked:dead]
    let k: Int = o ?: 0
    return k
}

//--- a_none_arm_makes_an_optional_result
fn maybe(n: Int) [] -> Result<Int, Str>? {
    if n == 0 {
        return None
    }
    return Ok(n)
}

fn reads() [] -> Int {
    let m = maybe(1)
    //~ type[Result<Int, Str>?]
    type?(m)
    let w: Result<Int, Str>? = m
    if w is None {
        return 0
    }
    return w ?: 1
}

//--- err_is_no_qualifier
// `Err` is only a tag: a set with a third arm beside it is held by no union, `:: -Err` unwraps
// a value known to be that arm to its payload (no claim is dropped), and written alone it is a
// arm of the union with its other argument open, which is refused.
struct Eof {}

//~ error[union-set:none]
fn legacy(n: Int) [] -> Ok Int | Eof | Err Str {
    return Eof {}
}

fn claims(r: Result<Int, Str>) [] -> Int => !r {
    if r is Err {
        let _a: Str = r :: -Err
        return 0
    }
    return r
}

//~ error[union-subset:open-argument]
fn lone(e: Err Str) [] -> Int {
    return 1
}

fn lone_full(e: Result<Int, Str>.Err Str) [] -> Int {
    return 1
}

//--- tag_applications_in_branches_take_the_expected_type
// A branch whose value applies a tag takes the type the `if` or `when` is expected to be,
// which says what `Result`'s other argument is.
fn branches(n: Int?) [] -> Result<Int, Str> {
    let out: Result<Int, Str> = when n {
        is Int { Ok n }
        is None { Err "none" }
    }
    return out
}

fn ifs(b: Bool) [] -> Result<Int, Str> {
    return if b { Ok 1 } else { Err "no" }
}

//--- err_passes_the_payload_straight_on
// `Err _` of a `?: return` hands the removed arm's payload on, and `Ok(v)` of a value
// narrowed to the `Ok` arm is its payload in the arm again.
fn half(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn passes(n: Int) [] -> Result<Int, Str> {
    let v = half(n) ?: return Err _
    return Ok(v)
}

//--- a_wider_row_at_a_call_is_rebuilt_by_itself
// A `Result` passed where its row is wider is rebuilt at the call; a `::` there converts nothing.
struct Timeout {}
struct Bad {}

fn wide(r: Result<Int, Bad | Timeout>) [] -> Int { return 1 }
fn half(n: Int) [] -> Result<Int, Bad> { return Err(Bad {}) }

fn calls() [] -> Int {
    let a = wide(half(1))
    //~ warning[union-lift:needless]
    return a + wide(half(1) ::)
}

//--- a_linear_payload_in_either_arm
// `T canbe linear`, and the row carries no written bound: a `Result` holding a linear value
// in its `Ok` or its `Err` arm is linear, and owes it on every path.
linear struct Lines { name: Str }

fn close(l: Lines) [] -> None => !l {}

fn open(flag: Bool) [] -> Result<Lines, Str> {
    if flag {
        return Ok(Lines { name: "a" })
    }
    return Err "no"
}

fn failing(flag: Bool) [] -> Result<Int, Lines> {
    if flag {
        return Err(Lines { name: "b" })
    }
    return Ok 1
}

fn uses(flag: Bool) [] -> Int {
    let r = open(flag)
    when r {
        is Ok r_ok { close(r_ok) }
        is Err { }
    }
    let f = failing(flag)
    when f {
        is Err f_err {
            close(f_err)
            return 0
        }
        is Ok f_ok {
            return f_ok
        }
    }
}

fn leaks(flag: Bool) [] -> None {
    //~ error[ir-linear-check:leak-at-exit]
    let _r = open(flag)
}

//--- a_link_keeps_the_result_and_replaces_the_ok_payload
// [op-safe-nav] `r?.f` over `Result<T, E>` is `Result<F, E>`: the kept part is the one unmarked
// tagged arm, so the union stays and that arm's payload becomes the link's type.
struct Inner {
    nanos: Long
}

fn label(i: Inner) -> Str {
    return "n"
}

fn found(n: Int) [] -> Result<Inner, Str> {
    if n > 0 {
        return Ok(Inner { nanos: 1L })
    }
    return Err "none"
}

fn navigates() [] -> Result<Long, Str> {
    let r = found(1)
    let n = r?.nanos
    //~ type[Result<Long, Str>]
    type?(n)
    let t = found(0)?.label()
    //~ type[Result<Str, Str>]
    type?(t)
    let _u: Result<Str, Str> = t
    return n
}

fn piped() [] -> Result<Str, Str> {
    let r = found(2)
    let p = r ?> label(_)
    //~ type[Result<Str, Str>]
    type?(p)
    return p
}

// [union-lift] A bare value lifts into the one tagged arm whose payload takes it.

//--- a_bare_value_lifts_into_the_one_arm_that_takes_it
fn bare(n: Int) [] -> Result<Int, Str> {
    if n > 0 {
        return n
    }
    return "negative"
}

fn bare_let(n: Int) [] -> Int {
    let r: Result<Int, Str> = n
    return r ?: 0
}

struct Held { r: Result<Int, Str> }

fn bare_field_and_assignment(n: Int) [] -> Int {
    let h = Held { r: n }
    let s: Result<Int, Str> = "first"
    s = n
    return (h.r ?: 0) + (s ?: 0)
}

type Outcome = Done Int | Str

fn beside_an_untagged_arm(n: Int) [] -> Outcome {
    return n
}

//--- two_arms_that_take_the_value_ask_for_the_tag
fn same(n: Int) [] -> Result<Int, Int> {
    //~ error[type-union:ambiguous-arm]
    return n
}

fn tagged(n: Int) [] -> Result<Int, Int> {
    return Ok n
}

// [result-type] `is Ok`, `is Err` and `when` heads on a `Result` are tag tests, narrowing to
// its one-arm subset.

//--- tag_tests_on_a_result
fn half(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn tests() [] -> Int {
    let r = half(4)
    if r is Ok r_ok {
        //~ type[Int in r]
        type?(r)
        return r_ok
    }
    //~ type[Str in r]
    type?(r)
    let t = half(3)
    return when t {
        is Ok t_ok { t_ok }
        is Err { 0 }
    }
}
