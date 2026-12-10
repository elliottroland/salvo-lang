// [union-wire] A value decoded at a subset's type is checked against the subset: the arm's name
// must be one the subset lists, or the decode fails like any malformed input. Both backends
// check at a struct field and at a message parameter; a union of literals admits its literals.

//--- a_subset_in_a_struct_rejects_an_arm_outside_it
import std.codec

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

struct Wide { body: Event }
struct Envelope { body: Ping | Pong }

fn show(e: Envelope) -> Str => e {
    let b = e.body
    return when b {
        is Ping { "ping ${b.n}" }
        is Pong { "pong ${b.n}" }
    }
}

fn main() [use] {
    use StdConsole()
    for w in List(Wide { body: Ping { n: 1 } }, Wide { body: Pong { n: 2 } }, Wide { body: Done { n: 3 } }) {
        let back = decode<Envelope>(encode(w))
        println(if back is None { "refused" } else { show(back) })
    }
}
//= stdout
//= ping 1
//= pong 2
//= refused

//--- a_subset_in_a_message_works
import std.codec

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
            is Ping { e.n }
            is Pong { e.n * 10 }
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
import std.codec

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
import std.codec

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
import std.codec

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
import std.codec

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
import std.codec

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
import std.codec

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
import std.net
import std.codec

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
            is Ping { e.n }
            is Pong { e.n * 10 }
        }
    }
    send fn total(out: Reply<Int>) => !out { out.send(sum) }
}

fn bring_up(at: NodeEndpoint, net: eff[MemNet]) [Transport, spawn] -> None => at, net {
    let p = pool(1)
    let _connected = connect(copy(at), copy(p))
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
    far.bump(Ping { n: 1 })
    far.bump(Pong { n: 2 })
    far.bump(Ping { n: 3 })
    let sum = waitfor out: Reply<Int> { far.total(out) }
    println("total over the wire: ${sum}")
}
//= stdout
//= total over the wire: 24
