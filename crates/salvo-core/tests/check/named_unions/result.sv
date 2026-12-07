// [result-type] std's `Result<T, ...E> = Ok T | ?Err ...E`: a written `Ok T | Err E` is
// `Result<T, E>` (its arguments inferred from the payloads), `Result<Int>` is its `Ok` arm
// alone, `Ok T | Err E | None` is `Result<T, E>?`, and `?:` takes the marked `Err` arm.
// A set with a third arm (`Ok T | End | Err E`) is a legacy set whose `Ok` and `Err` are
// still claims [result-bridge].

//--- the_two_arm_form_is_result
fn half(n: Int) [] -> Ok Int | Err Str {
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
fn half(n: Int) [] -> Ok Int | Err Str {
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
    //~ type[Result.Ok Int]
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
fn maybe(n: Int) [] -> Ok Int | Err Str | None {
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

//--- a_third_arm_keeps_the_legacy_claims
struct Eof {}

fn legacy(n: Int) [] -> Ok Int | Eof | Err Str {
    if n == 0 {
        return Eof {}
    }
    if n < 0 {
        return err("negative")
    }
    return ok(n)
}

fn reads() [] -> Int {
    let l = legacy(1)
    //~ type[Ok Int | Eof | Err Str]
    type?(l)
    if l is Ok {
        //~ type[Ok Int]
        type?(l)
        return l
    }
    let r: Ok Int | Err Str = ok(2)
    if r is Ok {
        //~ type[Result.Ok Int]
        type?(r)
        return r
    }
    return 0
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
fn half(n: Int) [] -> Ok Int | Err Str {
    return ok(n)
}

fn passes(n: Int) [] -> Result<Int, Str> {
    let v = half(n) ?: return Err _
    return Ok(v)
}

//--- a_wider_row_at_a_call_is_written
// A `Result` passed where its row is wider is rebuilt only with `::` at the argument; the
// refusal says so (not `over`).
struct Timeout {}
struct Bad {}

fn wide(r: Result<Int, Bad | Timeout>) [] -> Int { return 1 }
fn half(n: Int) [] -> Ok Int | Err Bad { return Err Bad {} }

fn calls() [] -> Int {
    //~ error[call-resolve:no-overload]
    let a = wide(half(1))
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
        is Ok { close(r) }
        is Err { }
    }
    let f = failing(flag)
    if f is Err {
        close(f)
        return 0
    }
    return f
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
