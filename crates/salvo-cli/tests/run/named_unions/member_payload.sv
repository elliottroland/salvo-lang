// [union-nominal] [free-union] A one-arm member whose payload is another member (`W = Wr Timeout`
// beside `Timeout`) is its own member: a `Timeout` is never a `W`, a `W` is never a `Timeout`, and a
// test, a lift, a throw and the wire tell them apart on both backends.

//--- a_thrown_member_is_caught_as_itself
import std/throw/Throw

struct Timeout { ms: Int }
type W = Wr Timeout

fn th(n: Int) [Throw<W | Timeout>] -> Int {
    if n == 1 {
        throw(Timeout { ms: 1 })
    }
    if n == 2 {
        throw(Wr(Timeout { ms: 2 }))
    }
    return n
}

fn kind(n: Int) [use] -> Str {
    let r = try { th(n) }
    if r is W {
        return "w"
    }
    if r is Timeout {
        return "timeout"
    }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(kind(1))
    println(kind(2))
    println(kind(3))
}
//= stdout
//= timeout
//= w
//= done

//--- a_when_over_the_set_tells_them_apart
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Timeout { ms: Int }
type W = Wr Timeout

fn make(n: Int) -> Outcome<Int, W | Timeout> {
    if n == 1 {
        return Fail(Timeout { ms: 1 })
    }
    if n == 2 {
        return Fail(Wr(Timeout { ms: 2 }))
    }
    return Done n
}

fn describe(r: Outcome<Int, W | Timeout>) -> Str => r {
    return when r {
        is W { "w" }
        is Timeout { "timeout" }
        is Done { "done" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(make(1)))
    println(describe(make(2)))
    println(describe(make(3)))
}
//= stdout
//= timeout
//= w
//= done

//--- a_let_lifts_each_member
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Timeout { ms: Int }
type W = Wr Timeout

fn describe(r: Outcome<Int, W | Timeout>) -> Str => r {
    if r is W {
        return "w"
    }
    if r is Timeout {
        return "timeout"
    }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let t = Timeout { ms: 1 }
    let a: Outcome<Int, W | Timeout> = Fail(t)
    let b: Outcome<Int, W | Timeout> = Fail(Wr(Timeout { ms: 2 }))
    println(describe(a))
    println(describe(b))
}
//= stdout
//= timeout
//= w

//--- each_member_crosses_the_wire_by_name
import std/codec/

type Outcome<T, ...E> = Done T ?| Fail ...E
struct Timeout { ms: Int }
type W = Wr Timeout
struct Row { r: Outcome<Int, W | Timeout> }

fn show(row: Row) -> Str => row {
    let x = row.r
    if x is W {
        return "w"
    }
    if x is Timeout {
        return "timeout"
    }
    return "done"
}

fn main() [use] {
    use StdConsole()
    let t = Row { r: Fail(Timeout { ms: 1 }) }
    let w = Row { r: Fail(Wr(Timeout { ms: 2 })) }
    let tb = encode(t)
    let wb = encode(w)
    println(to_hex(tb))
    println(to_hex(wb))
    let tr = decode<Row>(tb)
    let wr = decode<Row>(wb)
    println(if tr is Some tr_some { show(tr_some) } else { "lost" })
    println(if wr is Some wr_some { show(wr_some) } else { "lost" })
}
//= stdout
//= 000000044661696c0000000d54696d656f7574c2a76d61696e00000001
//= 000000044661696c0000000757c2a76d61696e00000002
//= timeout
//= w

//--- a_narrower_row_widens_and_tests_in_either_order
import std/throw/Throw

type Outcome<T, ...E> = Done T ?| Fail ...E
struct Timeout { ms: Int }
type W = Wr Timeout

fn onlyw() [Throw<W>] -> Int {
    throw(Wr(Timeout { ms: 2 }))
}
fn onlyt() [Throw<Timeout>] -> Int {
    throw(Timeout { ms: 1 })
}
fn both(n: Int) [Throw<W | Timeout>] -> Int {
    if n == 1 { return onlyw() }
    if n == 2 { return onlyt() }
    return n
}
fn widen(o: Outcome<Int, W>) -> Outcome<Int, W | Timeout> => !o {
    return o
}
fn widen2(o: Outcome<Int, Timeout>) -> Outcome<Int, W | Timeout> => !o {
    return o
}
fn k(r: Outcome<Int, W | Timeout>) -> Str => r {
    if r is Timeout { return "timeout" }
    if r is W { return "w" }
    return "done"
}
fn k2(n: Int) [use] -> Str {
    let r = try { both(n) }
    if r is Timeout { return "timeout" }
    if r is W { return "w" }
    return "done"
}
fn main() [use] -> None {
    use StdConsole()
    println(k2(1))
    println(k2(2))
    println(k2(3))
    let w: W = Wr(Timeout { ms: 3 })
    let a: Outcome<Int, W | Timeout> = Fail(w)
    println(k(a))
    let o: Outcome<Int, W> = Fail(w)
    println(k(widen(o)))
    let p: Outcome<Int, Timeout> = Fail(Timeout { ms: 4 })
    println(k(widen2(p)))
    println(k(Done 1))
    let t: Timeout = Timeout { ms: 5 }
    println(k(Fail(t)))
}
//= stdout
//= w
//= timeout
//= done
//= w
//= w
//= timeout
//= done
//= timeout


//--- three_members_a_named_union_and_a_failed_test_keep_each_apart
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Timeout { ms: Int }
struct Other { n: Int }
type W = Wr Timeout
type Count = Cnt Int
type Number = Int | Long

fn d3(r: Outcome<Int, W | Timeout | Other>) -> Str => r {
    return when r {
        is Other { "other" }
        is Timeout { "timeout" }
        is W { "w" }
        is Done { "done" }
    }
}

fn el(r: Outcome<Int, W | Timeout>) -> Str => r {
    if r is W {
        return "w"
    } else {
        if r is Timeout {
            return "timeout"
        }
    }
    return "done"
}

type WT = W | Timeout
fn param(x: WT) -> Str => x {
    if x is Timeout {
        return "timeout"
    }
    return "w"
}

fn payload(r: Outcome<Int, Count | Other>) -> Str => r {
    if r is Int {
        return "int"
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    println(d3(Fail(Other { n: 1 })))
    println(d3(Fail(Timeout { ms: 1 })))
    println(d3(Fail(Wr(Timeout { ms: 1 }))))
    println(el(Fail(Timeout { ms: 1 })))
    println(el(Fail(Wr(Timeout { ms: 1 }))))
    println(param(Timeout { ms: 1 }))
    println(param(Wr(Timeout { ms: 1 })))
    let c: Outcome<Int, Count | Other> = Fail(Cnt(3))
    println(payload(c))
    let d: Outcome<Int, Count | Other> = Done 1
    println(payload(d))
}
//= stdout
//= other
//= timeout
//= w
//= timeout
//= w
//= timeout
//= w
//= other
//= int
