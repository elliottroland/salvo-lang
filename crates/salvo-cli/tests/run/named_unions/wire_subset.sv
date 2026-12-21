// [union-wire] A value decoded at a subset's type is checked against the subset: the arm's name
// must be one the subset lists, or the decode fails like any malformed input. Both backends
// check at a struct field and at a message parameter; a union of literals admits its literals.

//--- a_subset_in_a_struct_rejects_an_arm_outside_it
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

struct Wide { body: Event }
struct Envelope { body: Ping | Pong }

fn show(e: Envelope) -> Str => e {
    let b = e.body
    return when b {
        is Ping b_ping { "ping ${b_ping.n}" }
        is Pong b_pong { "pong ${b_pong.n}" }
    }
}

fn main() [use] {
    use StdConsole()
    for w in List(Wide { body: Ping { n: 1 } }, Wide { body: Pong { n: 2 } }, Wide { body: Done { n: 3 } }) {
        let back = decode<Envelope>(encode(w))
        println(if back is Some back_some { show(back_some) } else { "refused" })
    }
}
//= stdout
//= ping 1
//= pong 2
//= refused

//--- a_subset_in_a_message_works
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

actor effect Sink {
    send fn put(e: Ping | Pong) => !e
    send fn all(e: Event) => !e
    send fn total(out: Reply<Int>) => !out
}

handler Summing() for Ordered Sink {
    mailbox { capacity: 8 }

    state {
        sum: Int = 0
    }

    send fn put(e: Ping | Pong) => !e {
        sum = sum + when e {
            is Ping e_ping { e_ping.n }
            is Pong e_pong { e_pong.n * 10 }
        }
    }

    send fn all(e: Event) => !e {
        sum = sum + 100
    }

    send fn total(out: Reply<Int>) {
        out.send(sum)
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let sink = spawn Summing() on pool(1)
    sink.put(Ping { n: 1 })
    sink.put(Pong { n: 2 })
    sink.all(Done { n: 3 })
    let n = waitfor out: Reply<Int> {
        sink.total(out)
    }
    println("total ${n}")
}
//= stdout
//= total 121

//--- a_number_subset_rejects_a_member_outside_it
import std/codec/

struct Narrow { n: Number.(Int | Long) }
struct Num { n: Number }

fn main() [use] {
    use StdConsole()
    let ok = decode<Narrow>(encode(Num { n: 5L }))
    println(if ok is None { "refused" } else { "long ok" })
    let bad = decode<Narrow>(encode(Num { n: 1.5 }))
    println(if bad is None { "refused" } else { "double ok" })
}
//= stdout
//= long ok
//= refused

//--- a_literal_subset_rejects_a_string_outside_it
import std/codec/

type Mode = "fast" | "slow" | "off"
type Open = "fast" | "slow" | Other Str

struct Loose { mode: Str }
struct Subset { mode: "fast" | "slow" }
struct Whole { mode: Mode }
struct Wild { mode: Open }

fn main() [use] {
    use StdConsole()
    for m in List("fast", "off", "zzz") {
        let bytes = encode(Loose { mode: copy(m) })
        let s = decode<Subset>(bytes)
        let w = decode<Whole>(bytes)
        let o = decode<Wild>(bytes)
        println("${m}: subset ${s is None} whole ${w is None} open ${o is None}")
    }
}
//= stdout
//= fast: subset false whole false open false
//= off: subset true whole false open false
//= zzz: subset true whole true open false

//--- a_one_arm_subset_rejects_the_other_arm
import std/codec/

struct OnlyOk { r: Result<Int, Str>.Ok }
struct Both { r: Result<Int, Str> }

fn main() [use] {
    use StdConsole()
    let good = decode<OnlyOk>(encode(Both { r: Ok 3 }))
    println(if good is None { "refused" } else { "ok kept" })
    let bad = decode<OnlyOk>(encode(Both { r: Err "no" }))
    println(if bad is None { "refused" } else { "err kept" })
}
//= stdout
//= ok kept
//= refused

//--- an_optional_none_round_trips
import std/codec/

struct Holder { v: None?, w: Int?? }

fn main() [use] {
    use StdConsole()
    let some_none: Int?? = None
    let h = Holder { v: None, w: some_none }
    let back = decode<Holder>(encode(h))
    println(if back is None { "lost" } else { "round trip" })
    println(to_hex(encode(h)))
}
//= stdout
//= round trip
//= 0000

//--- a_subset_is_checked_through_a_list_an_optional_and_a_tuple
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

struct Wide { many: List<Event>, maybe: Event?, pair: (Event, Int), both: (List<Event>, Event?) }
struct Narrow { many: List<Ping | Pong>, maybe: (Ping | Pong)?, pair: (Ping | Pong, Int), both: (List<Ping | Pong>, (Ping | Pong)?) }

fn probe(label: Str, w: Wide) [Console] -> None => label, !w {
    let back = decode<Narrow>(encode(w))
    println("${label}: ${if back is None { "refused" } else { "accepted" }}")
}

fn main() [use] {
    use StdConsole()
    let nothing: Event? = None
    probe("all inside", Wide { many: List<Event>(Ping { n: 1 }, Pong { n: 2 }), maybe: Ping { n: 3 }, pair: (Pong { n: 4 }, 5), both: (List<Event>(Ping { n: 1 }), Pong { n: 2 }) })
    probe("none", Wide { many: List<Event>(), maybe: None, pair: (Ping { n: 1 }, 1), both: (List<Event>(), copy(nothing)) })
    probe("list outside", Wide { many: List<Event>(Ping { n: 1 }, Done { n: 2 }), maybe: None, pair: (Ping { n: 1 }, 1), both: (List<Event>(), copy(nothing)) })
    probe("optional outside", Wide { many: List<Event>(), maybe: Done { n: 1 }, pair: (Ping { n: 1 }, 1), both: (List<Event>(), copy(nothing)) })
    probe("second element outside", Wide { many: List<Event>(), maybe: None, pair: (Ping { n: 1 }, 1), both: (List<Event>(), Done { n: 1 }) })
    probe("tuple outside", Wide { many: List<Event>(), maybe: None, pair: (Done { n: 1 }, 1), both: (List<Event>(), copy(nothing)) })
}
//= stdout
//= all inside: accepted
//= none: accepted
//= list outside: refused
//= optional outside: refused
//= second element outside: refused
//= tuple outside: refused

//--- a_literal_with_a_dollar_sign_is_checked
import std/codec/

struct Loose { v: Str }
struct Priced { v: "$5" | "$HOME" }

fn main() [use] {
    use StdConsole()
    for s in List("$5", "$HOME", "5") {
        let back = decode<Priced>(encode(Loose { v: copy(s) }))
        println("${s} ${if back is None { "refused" } else { "accepted" }}")
    }
}
//= stdout
//= $5 accepted
//= $HOME accepted
//= 5 refused

//--- a_subset_message_crosses_the_wire
import std/net/
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

actor effect Counter {
    send fn bump(e: Ping | Pong) => !e
    send fn total(out: Reply<Int>) => !out
}

handler Counting() for Ordered Counter {
    mailbox { capacity: 4 }
    state {
        sum: Int = 0
    }
    send fn bump(e: Ping | Pong) => !e {
        sum = sum + when e {
            is Ping e_ping { e_ping.n }
            is Pong e_pong { e_pong.n * 10 }
        }
    }
    send fn total(out: Reply<Int>) => !out { out.send(sum) }
}

fn bring_up(at: NodeEndpoint, net: eff[MemNet]) [Transport, spawn] -> None => at, net {
    let p = pool(1)
    let _connected = connect_on(copy(at), copy(p))
}

actor effect Boot {
    send fn boot(at: NodeEndpoint, net: eff[MemNet], done: Reply<Bool>) => !at, !net, !done
}

handler Booting() [Transport, spawn] for Ordered Boot {
    mailbox { capacity: 1 }
    send fn boot(at: NodeEndpoint, net: eff[MemNet], done: Reply<Bool>) => !at, !net, !done {
        bring_up(at, net)
        done.send(true)
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let a = NodeEndpoint { host: "a", port: 1 }
    let b = NodeEndpoint { host: "b", port: 1 }
    let net = spawn MemNetwork() on pool(1)
    use MemTransport(copy(a), copy(net))
    bring_up(copy(a), copy(net))
    let pb = pool_at(new_node(), 1)
    let booter = spawn Booting() with MemTransport(copy(b), copy(net)) on pb
    let _up = waitfor done: Reply<Bool> { booter.boot(copy(b), copy(net), done) }
    let there = spawn Counting() on pb
    let far = decode<eff[Counter]>(encode(copy(there)))
    if far is None {
        println("addr did not decode")
        return
    }
    let Some far_some = far
    far_some.bump(Ping { n: 1 })
    far_some.bump(Pong { n: 2 })
    far_some.bump(Ping { n: 3 })
    let sum = waitfor out: Reply<Int> { far_some.total(out) }
    println("total over the wire: ${sum}")
}
//= stdout
//= total over the wire: 24

// [union-wire] `decode<T>` at a subset is checked like a field of that type: a value whose arm the
// subset excludes decodes to `None`.
//--- decode_of_a_one_arm_subset_checks_the_arm
import std/codec/

fn main() [use] {
    use StdConsole()
    let good: Result<Int, Str> = Ok 3
    let ok = decode<Result<Int, Str>.Ok>(encode(good))
    println(if ok is None { "refused" } else { "ok kept" })
    let worse: Result<Int, Str> = Err "no"
    let bad = decode<Result<Int, Str>.Ok>(encode(worse))
    println(if bad is None { "refused" } else { "err kept" })
}
//= stdout
//= ok kept
//= refused

//--- decode_of_a_subset_checks_the_arm
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

fn main() [use] {
    use StdConsole()
    for e in List<Event>(Ping { n: 1 }, Pong { n: 2 }, Done { n: 3 }) {
        let back = decode<Ping | Pong>(encode(e))
        println(if back is None { "refused" } else { "accepted" })
    }
    let many = decode<List<Ping | Pong>>(encode(List<Event>(Ping { n: 1 }, Done { n: 2 })))
    println(if many is None { "list refused" } else { "list accepted" })
}
//= stdout
//= accepted
//= accepted
//= refused
//= list refused

// A subset as the type argument of a struct, or an element of an array, is checked at decode.
//--- a_subset_as_a_type_argument_is_checked
import std/codec/

struct Box<T> { value: T }
struct Many<T> { items: List<T>, first: T? }
struct Num { n: Number }
struct Nums { ns: List<Number> }
struct BoxNum { value: Number }
struct Outer { inner: Box<Number.(Int | Long)> }
struct OuterWide { inner: Box<Number> }
struct Lists { ns: List<Number.(Int | Long)> }

fn main() [use] {
    use StdConsole()
    let b1 = decode<Box<Number.(Int | Long)>>(encode(Box<Number> { value: 5L }))
    println(if b1 is None { "box refused" } else { "box kept" })
    let b2 = decode<Box<Number.(Int | Long)>>(encode(Box<Number> { value: 1.5 }))
    println(if b2 is None { "box refused" } else { "box kept" })
    let o1 = decode<Outer>(encode(OuterWide { inner: Box<Number> { value: 7 } }))
    println(if o1 is None { "outer refused" } else { "outer kept" })
    let o2 = decode<Outer>(encode(OuterWide { inner: Box<Number> { value: 0.5 } }))
    println(if o2 is None { "outer refused" } else { "outer kept" })
    let l1 = decode<Lists>(encode(Nums { ns: List<Number>(1, 2L) }))
    println(if l1 is None { "list refused" } else { "list kept" })
    let l2 = decode<Lists>(encode(Nums { ns: List<Number>(1, 2.5) }))
    println(if l2 is None { "list refused" } else { "list kept" })
    let m1 = decode<Many<Number.(Int | Long)>>(encode(Many<Number> { items: List<Number>(1), first: 2.5 }))
    println(if m1 is None { "many refused" } else { "many kept" })
    let m2 = decode<Many<Number.(Int | Long)>>(encode(Many<Number> { items: List<Number>(1), first: 3L }))
    println(if m2 is None { "many refused" } else { "many kept" })
}
//= stdout
//= box kept
//= box refused
//= outer kept
//= outer refused
//= list kept
//= list refused
//= many refused
//= many kept

// [union-wire] A free-union member names itself the same on both backends, whatever union it
// mentions: the bytes below (the name `Box§main<…>` with its argument's name inside) are what Rust and
// Kotlin both write, so a Rust peer and a Kotlin peer read each other's frames.
//--- a_union_inside_a_free_union_member_has_one_name
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done
type Mix2 = Str | Bool
type Outcome<T, ...E> = Done2 T ?| Fail ...E
struct Box<T> { v: T }

fn a1() -> Outcome<Int, Box<Int?> | Ping> {
    return Fail(Box<Int?> { v: 3 })
}
fn a2() -> Outcome<Int, Box<Event> | Ping> {
    return Fail(Box<Event> { v: Pong { n: 1 } })
}
fn a3() -> Outcome<Int, Box<Event?> | Ping> {
    return Fail(Box<Event?> { v: Pong { n: 1 } })
}
fn a4() -> Outcome<Int, Box<List<Event>> | Ping> {
    return Fail(Box<List<Event>> { v: List<Event>(Pong { n: 1 }) })
}
fn a5() -> Outcome<Int, Box<Mix2> | Ping> {
    let m: Mix2 = "q"
    return Fail(Box<Mix2> { v: m })
}
fn a6() -> Outcome<Int, Box<Number> | Ping> {
    return Fail(Box<Number> { v: 2 })
}
fn main() [use] {
    use StdConsole()
    println(to_hex(encode(a1())))
    println(to_hex(encode(a2())))
    println(to_hex(encode(a3())))
    println(to_hex(encode(a4())))
    println(to_hex(encode(a5())))
    println(to_hex(encode(a6())))
}
//= stdout
//= 000000044661696c0000000f426f78c2a76d61696e3c496e743f3e0100000003
//= 000000044661696c00000016426f78c2a76d61696e3c4576656e74c2a76d61696e3e00000004506f6e6700000001
//= 000000044661696c00000017426f78c2a76d61696e3c4576656e74c2a76d61696e3f3e0100000004506f6e6700000001
//= 000000044661696c0000001c426f78c2a76d61696e3c4c6973743c4576656e74c2a76d61696e3e3e0000000100000004506f6e6700000001
//= 000000044661696c00000015426f78c2a76d61696e3c4d697832c2a76d61696e3e000000035374720000000171
//= 000000044661696c00000011426f78c2a76d61696e3c4e756d6265723e00000003496e7400000002

// Each `decode` call carries its own subset, though one fn holds several.
//--- decode_calls_in_one_fn_keep_their_own_subsets
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

fn three(b: Bytes) -> Str => b {
    let x = decode<Ping | Pong>(b)
    let y = decode<Event>(b)
    let z = decode<Ping | Done>(b)
    return "${x is None} ${y is None} ${z is None}"
}

fn main() [use] {
    use StdConsole()
    for e in List<Event>(Ping { n: 1 }, Pong { n: 2 }, Done { n: 3 }) {
        println(three(encode(e)))
    }
}
//= stdout
//= false false false
//= false false true
//= true false false

// [call-generic-progressive] `decode` named ahead of the argument that binds `T`: `T` is `Event`
// there, so the decoder answers a value and not `None`.
//--- decode_named_before_the_argument_that_binds_t
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
type Event = Ping | Pong

fn apply2<T>(f: (b: Bytes) -> T?, w: T, b: Bytes) -> T? => b, !w {
    return f(b)
}

fn main() [use] {
    use StdConsole()
    let w: Event = Ping { n: 1 }
    let e: Event = Pong { n: 7 }
    let t = apply2(decode, w, encode(e))
    println(if t is None { "none" } else { "some" })
    let w2: Event = Ping { n: 2 }
    let u = apply2(decode, w2, encode(5))
    println(if u is None { "none" } else { "some" })
}
//= stdout
//= some
//= none
