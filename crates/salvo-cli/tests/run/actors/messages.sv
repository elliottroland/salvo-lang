// [actor-message] [actor-sent] Messages as values: a handler that
// takes every message with `sent` and hands it on with `send`,
// spawned and bound by `use`, and a message narrowed by its arm.

//--- receive_and_forward

actor effect Inventory {
    send fn reserve(sku: Str, qty: Int, out: Reply<Str>) => !sku, !out
    send fn restock(qty: Int)
}

handler Store() for Ordered Inventory {
    mailbox { capacity: 8 }
    state { stock: Int = 10 }
    send fn reserve(sku: Str, qty: Int, out: Reply<Str>) => !sku, !out {
        stock = stock - qty
        send(out, "${sku}: ${stock} left")
    }
    send fn restock(qty: Int) {
        stock = stock + qty
    }
}

handler Front(back: eff[Inventory]) for Inventory {
    mailbox { capacity: 8 }
    state { seen: Int = 0 }
    send fn sent(m: message[Inventory]) => !m {
        seen = seen + 1
        send(back, m)
    }
}

fn describe(m: message[Inventory]) [] -> Str => m {
    return when m {
        is .Reserve m_reserve { "reserve ${m_reserve.qty} of ${m_reserve.sku}" }
        is .Restock m_restock { "restock ${m_restock.qty}" }
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let p = pool(2)
    let store = spawn Store() on p
    let front = spawn Front(copy(store)) on p
    println(waitfor out: Reply<Str> { front.reserve("apple", 3, out) })
    front.restock(5)
    println(waitfor out: Reply<Str> { front.reserve("pear", 1, out) })
    println(describe(Inventory.Restock { qty: 2 }))
    use Front(copy(store))
    println(waitfor out: Reply<Str> { reserve("fig", 2, out) })
}
//= stdout
//= apple: 7 left
//= pear: 11 left
//= restock 2
//= fig: 9 left

//--- a_generic_relay
// [actor-router] A handler serving its own type parameter, built once per
// protocol it is used at: spawned and bound by `use`.

actor effect Inventory {
    send fn reserve(sku: Str, qty: Int, out: Reply<Str>) => !sku, !out
    send fn restock(qty: Int)
}

handler Store() for Ordered Inventory {
    mailbox { capacity: 8 }
    state { stock: Int = 10 }
    send fn reserve(sku: Str, qty: Int, out: Reply<Str>) => !sku, !out {
        stock = stock - qty
        send(out, "${sku}: ${stock} left")
    }
    send fn restock(qty: Int) {
        stock = stock + qty
    }
}

handler Relay<E>(back: eff[E]) for E {
    mailbox { capacity: 8 }
    send fn sent(m: message[E]) => !m {
        send(back, m)
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let p = pool(2)
    let store = spawn Store() on p
    let front = spawn Relay(copy(store)) on p
    println(waitfor out: Reply<Str> { front.reserve("apple", 3, out) })
    use Relay(copy(store))
    println(waitfor out: Reply<Str> { reserve("fig", 2, out) })
}
//= stdout
//= apple: 7 left
//= fig: 5 left

//--- messages_through_a_namespace_import
// [actor-message] [mod-namespace] The arms are a namespace named after the
// effect: `import shop.Inventory` brings the effect and its messages, and a
// namespace the program writes under the name holds its own types beside them.
import shop.Inventory
import shop.Store

fn describe(m: message[Inventory]) [] -> Str => m {
    return when m {
        is .Restock m_restock { "restock ${m_restock.qty}" }
        is Inventory.Clear { "clear" }
        is .Done { "done" }
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let m = Inventory.Restock { qty: 2 }
    println(describe(m))
    let n = Inventory.Note { text: "noted" }
    println(n.text)
    let s = spawn Store() on pool(1)
    send(s, Inventory.Restock { qty: 3 })
    let _ = waitfor r: Reply<Int> { s.done(r) }
}
// FILE: shop.sv
export actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
    send fn done(out: Reply<Int>) => !out
}

export handler Store() [Console] for Ordered Inventory {
    mailbox { capacity: 4 }
    send fn restock(qty: Int) { println("restock ${qty}") }
    send fn clear() {}
    send fn done(out: Reply<Int>) => !out { out.send(1) }
}

export namespace Inventory {
    export struct Note { text: Str }
}
//= stdout
//= restock 2
//= noted
//= restock 3

//--- a_message_known_to_be_one_arm
// [actor-sent] `send(to, m)` sends the member `m` is a message of. A value
// already known to be one arm (a literal, or `m` after `is .Restock`) is
// sent as that member, with no switch over the arms it cannot be (which
// narrowed a `Clear` to a `Restock` and read a field it does not have).
actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
    send fn report(out: Reply<Str>) => !out
}

handler Store() for Ordered Inventory {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn restock(qty: Int) { log = "${log}restock ${qty}; " }
    send fn clear() { log = "${log}clear; " }
    send fn report(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn pick(m: message[Inventory]) [] -> message[Inventory] => !m {
    return m
}

fn main() [use, spawn] {
    use StdConsole()
    let s = spawn Store() on pool(1)
    send(s, Inventory.Clear {})
    send(s, Inventory.Restock { qty: 3 })
    let m = pick(Inventory.Restock { qty: 4 })
    when m {
        is .Restock m_restock { send(s, m_restock) }
        is .Clear { }
        is .Report m_report { send(s, m_report) }
    }
    println(waitfor out: Reply<Str> { send(s, Inventory.Report { out: out }) })
}
//= stdout
//= clear; restock 3; restock 4; 

//--- sent_over_several_faces
// [actor-sent] One `sent` may take several faces (its parameter the messages
// of each, `message[A, B]`), or each face its own `sent`. Narrowed to one
// face's arms, a message is sent on as that face's; on Rust the narrowing
// clones the kept arms one by one, since the whole union holds a `Reply`.
// Every answer is asked for after what it reports on, so the output does
// not depend on how the actors interleave.
actor effect Inventory {
    send fn restock(qty: Int)
    send fn report(out: Reply<Str>) => !out
}

actor effect Payments {
    send fn charge(cents: Long)
    send fn refund(cents: Long)
}

actor effect Seen {
    send fn seen(out: Reply<Str>) => !out
}

handler Store() for Ordered Inventory {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn restock(qty: Int) { log = "${log}restock ${qty}; " }
    send fn report(out: Reply<Str>) => !out { out.send(copy(log)) }
}

actor effect Ledger {
    send fn total(out: Reply<Long>) => !out
}

handler Till() for Ordered Payments, Ordered Ledger {
    mailbox { capacity: 8 }
    state { sum: Long = 0L }
    send fn charge(cents: Long) { sum = sum + cents }
    send fn refund(cents: Long) { sum = sum - cents }
    send fn total(out: Reply<Long>) => !out { out.send(sum) }
}

// One `sent` for two faces.
handler Audit(inv: eff[Inventory], pay: eff[Payments]) for Inventory, Payments, Seen {
    mailbox { capacity: 32 }
    state { log: Str = "" }
    send fn sent(m: message[Inventory, Payments]) => !m {
        when m {
            is .Restock | .Report {
                log = "${log}inventory; "
                send(inv, m)
            }
            is .Charge | .Refund {
                log = "${log}payments; "
                send(pay, m)
            }
        }
    }
    send fn seen(out: Reply<Str>) => !out { out.send(copy(log)) }
}

// A `sent` per face.
handler Splitter(inv: eff[Inventory], pay: eff[Payments]) for Inventory, Payments, Seen {
    mailbox { capacity: 32 }
    state { log: Str = "" }
    send fn sent(m: message[Inventory]) => !m {
        log = "${log}inventory; "
        send(inv, m)
    }
    send fn sent(m: message[Payments]) => !m {
        log = "${log}payments; "
        send(pay, m)
    }
    send fn seen(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let store = spawn Store() on p
    let (till, ledger) = spawn Till() on p
    let (inv, pay, audit) = spawn Audit(copy(store), copy(till)) on p
    pay.charge(100L)
    inv.restock(5)
    println("audit: ${waitfor out: Reply<Str> { audit.seen(out) }}")
    let (inv2, pay2, split) = spawn Splitter(copy(store), copy(till)) on p
    pay2.refund(50L)
    inv2.restock(2)
    println("split: ${waitfor out: Reply<Str> { split.seen(out) }}")
    println(waitfor out: Reply<Str> { store.report(out) })
    println("${waitfor out: Reply<Long> { ledger.total(out) }}")
}
//= stdout
//= audit: payments; inventory; 
//= split: payments; inventory; 
//= restock 5; restock 2; 
//= 50

//--- a_message_set_inside_a_larger_union
// [actor-message] A message set as one arm of a declared union, or of an optional: the
// set is one arm, and a test by one of its structs narrows it.
actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
}

type InvOrInt = message[Inventory] | Int

fn f(m: InvOrInt) [] -> Int => !m {
    if m is Inventory.Restock m_restock {
        return m_restock.qty
    }
    if m is Int m_int {
        return m_int
    }
    return 0
}

fn g(m: message[Inventory]?) [] -> Int => m {
    if m is Inventory.Restock m_restock2 {
        return m_restock2.qty
    }
    if m is None {
        return -1
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println("${f(Inventory.Restock { qty: 4 })} ${f(7)} ${f(Inventory.Clear {})}")
    println("${g(Inventory.Restock { qty: 5 })} ${g(None)} ${g(Inventory.Clear {})}")
}
//= stdout
//= 4 7 0
//= 5 -1 0

//--- sent_over_a_one_message_face
// [actor-message] A face with one message is one struct, not a union of one: beside another
// face it is still a member the `sent` tells apart.
actor effect Ping {
    send fn ping(n: Int)
}

actor effect Duo {
    send fn left(n: Int)
    send fn right(n: Int)
}

actor effect Tally {
    send fn tally(out: Reply<Str>) => !out
}

handler Sink() for Ping, Duo, Tally {
    mailbox { capacity: 16 }
    state { log: Str = "" }
    send fn sent(m: message[Ping, Duo]) => !m {
        when m {
            is .Ping { log = "${log}ping; " }
            is .Left | .Right { log = "${log}duo; " }
        }
    }
    send fn tally(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let (ping, duo, tally) = spawn Sink() on p
    ping.ping(1)
    duo.left(2)
    duo.right(3)
    println(waitfor out: Reply<Str> { tally.tally(out) })
}
//= stdout
//= ping; duo; duo; 

//--- a_strict_subset_of_a_protocol_is_sent_on
// [actor-message] A message narrowed to some of its protocol's messages, not all, is sent on
// as the member it is; so is one narrowed to a single message, and a message of a
// one-message face beside it is its own member.
actor effect Shop {
    send fn add(n: Int)
    send fn remove(n: Int)
    send fn clear()
}

actor effect Bell {
    send fn ring(n: Int)
}

actor effect Peek {
    send fn peek(out: Reply<Str>) => !out
}

handler Cart() for Shop, Peek {
    mailbox { capacity: 16 }
    state { total: Int = 0 }
    send fn add(n: Int) { total = total + n }
    send fn remove(n: Int) { total = total - n }
    send fn clear() { total = 0 }
    send fn peek(out: Reply<Str>) => !out { out.send("${total}") }
}

handler Relay(shop: eff[Shop]) for Shop, Bell, Peek {
    mailbox { capacity: 16 }
    state { log: Str = "" }
    send fn sent(m: message[Shop]) => !m {
        when m {
            is .Add | .Remove {
                log = "${log}change; "
                send(shop, m)
            }
            is .Clear m_clear {
                log = "${log}clear; "
                send(shop, m_clear)
            }
        }
    }
    send fn sent(m: message[Bell]) => !m {
        log = "${log}bell; "
    }
    send fn peek(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let (cart, peek) = spawn Cart() on p
    let (shop, bell, seen) = spawn Relay(copy(cart)) on p
    shop.add(5)
    shop.remove(2)
    bell.ring(1)
    println(waitfor out: Reply<Str> { seen.peek(out) })
    println(waitfor out: Reply<Str> { peek.peek(out) })
    shop.clear()
    println(waitfor out: Reply<Str> { seen.peek(out) })
}
//= stdout
//= change; change; bell; 
//= 3
//= change; change; bell; clear; 

//--- a_message_set_travels_as_a_parameter
// [actor-message] A `message[E]` is a parameter of another send member, and what arrives is
// the message it was sent as, on the wire codec of each backend.
actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
}

actor effect Hub {
    send fn relay(m: message[Inventory]) => !m
    send fn seen(out: Reply<Str>) => !out
}

handler Store() for Inventory {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn restock(qty: Int) { log = "${log}restock ${qty}; " }
    send fn clear() { log = "${log}clear; " }
}

handler Front() for Hub {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn relay(m: message[Inventory]) => !m {
        when m {
            is .Restock m_restock { log = "${log}restock ${m_restock.qty}; " }
            is .Clear { log = "${log}clear; " }
        }
    }
    send fn seen(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let front = spawn Front() on p
    front.relay(Inventory.Restock { qty: 4 })
    front.relay(Inventory.Clear {})
    println(waitfor out: Reply<Str> { front.seen(out) })
}
//= stdout
//= restock 4; clear; 

//--- a_message_narrowed_beside_a_reply_is_sent_on
// [actor-sent] A message narrowed to arms that hold no `Reply`, sent on while the protocol has an
// arm that does: the forward switches over the narrowed arms only.
actor effect Shop {
    send fn add(n: Int)
    send fn remove(n: Int)
    send fn count(out: Reply<Int>) => !out
}

handler Real() for Ordered Shop {
    mailbox { capacity: 8 }
    state { total: Int = 0 }
    send fn add(n: Int) { total = total + n }
    send fn remove(n: Int) { total = total - n }
    send fn count(out: Reply<Int>) => !out { out.send(total) }
}

handler Relay(shop: eff[Shop]) for Shop {
    mailbox { capacity: 8 }
    send fn sent(m: message[Shop]) => !m {
        when m {
            is .Add | .Remove { send(shop, m) }
            is .Count m_count { send(shop, m_count) }
        }
    }
}

handler Narrow(shop: eff[Shop]) for Shop {
    mailbox { capacity: 8 }
    send fn sent(m: message[Shop]) => !m {
        when m {
            is .Add m_add { send(shop, m_add) }
            is .Remove m_remove { send(shop, m_remove) }
            is .Count m_count2 { send(shop, m_count2) }
        }
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let real = spawn Real() on p
    let relay = spawn Relay(copy(real)) on p
    relay.add(3)
    println("${waitfor out: Reply<Int> { relay.count(out) }}")
}
//= stdout
//= 3

//--- a_message_named_message_beside_its_set
// [rs-union-enum] A message set is its effect's enum on Rust, `Parcel__Message`, apart from the
// struct of a message named `message` (`ParcelMessage`).
actor effect Parcel {
    send fn message(n: Int)
    send fn other(n: Int)
}

actor effect Tally {
    send fn tally(out: Reply<Str>) => !out
}

handler Sink() for Parcel, Tally {
    mailbox { capacity: 16 }
    state { log: Str = "" }
    send fn sent(m: message[Parcel]) => !m {
        when m {
            is .Message m_message { log = "${log}message ${m_message.n}; " }
            is .Other m_other { log = "${log}other ${m_other.n}; " }
        }
    }
    send fn tally(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let (b, tally) = spawn Sink() on p
    b.message(1)
    b.other(2)
    println(waitfor out: Reply<Str> { tally.tally(out) })
}
//= stdout
//= message 1; other 2; 

//--- a_message_set_held_in_a_union_is_sent_on_by_the_arms_it_holds
// [actor-message] A message set that is one arm of a named union, narrowed to some of its messages
// with `is`, is sent on as the member it is, on both backends.
actor effect Shop {
    send fn add(n: Int)
    send fn remove(n: Int)
    send fn clear()
}

actor effect Seen {
    send fn seen(out: Reply<Str>) => !out
}

handler Cart() for Ordered Shop, Ordered Seen {
    mailbox { capacity: 16 }
    state { log: Str = "" }
    send fn add(n: Int) { log = "${log}add ${n}; " }
    send fn remove(n: Int) { log = "${log}remove ${n}; " }
    send fn clear() { log = "${log}clear; " }
    send fn seen(out: Reply<Str>) => !out { out.send(copy(log)) }
}

type ShopOrInt = message[Shop] | Int

fn forward(shop: eff[Shop], x: ShopOrInt) [] -> None => !x {
    if x is Shop.Add | Shop.Clear {
        send(shop, x)
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let (shop, seen) = spawn Cart() on p
    forward(copy(shop), Shop.Add { n: 3 })
    forward(copy(shop), 7)
    forward(copy(shop), Shop.Clear {})
    forward(copy(shop), Shop.Remove { n: 1 })
    println(waitfor out: Reply<Str> { seen.seen(out) })
}
//= stdout
//= add 3; clear; 

//--- a_reply_arm_of_a_message_set_in_a_free_union_is_handled_apart
// [actor-message] [linear-obligation] A free union's message set narrowed to some of its messages in
// one `when` arm, its `Reply` message handled in another, or with another message in one arm,
// is sent on by what it holds, on both backends.
actor effect Shop {
    send fn add(n: Int)
    send fn clear()
    send fn report(out: Reply<Str>) => !out
}

actor effect Pay {
    send fn charge(n: Int)
}

handler Cart() for Ordered Shop {
    mailbox { capacity: 16 }
    state { log: Str = "" }
    send fn add(n: Int) { log = "${log}add ${n}; " }
    send fn clear() { log = "${log}clear; " }
    send fn report(out: Reply<Str>) => !out { out.send(copy(log)) }
}

handler Till() for Ordered Pay {
    mailbox { capacity: 16 }
    state { sum: Int = 0 }
    send fn charge(n: Int) { sum = sum + n }
}

fn apart(shop: eff[Shop], m: message[Shop, Pay]) [] -> None => !m {
    when m {
        is .Add | .Clear {
            send(shop, m)
        }
        is .Report r {
            send(shop, r)
        }
        is .Charge { }
    }
}

fn together(shop: eff[Shop], m: message[Shop, Pay]) [] -> None => !m {
    when m {
        is .Clear | .Report {
            send(shop, m)
        }
        is .Add { }
        is .Charge { }
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let shop = spawn Cart() on p
    apart(copy(shop), Shop.Add { n: 1 })
    apart(copy(shop), Pay.Charge { n: 5 })
    together(copy(shop), Shop.Clear {})
    together(copy(shop), Shop.Add { n: 2 })
    apart(copy(shop), Shop.Add { n: 3 })
    println(waitfor out: Reply<Str> { shop.report(out) })
    println(waitfor out: Reply<Str> { apart(copy(shop), Shop.Report { out }) })
    println(waitfor out: Reply<Str> { together(copy(shop), Shop.Report { out }) })
}
//= stdout
//= add 1; clear; add 3; 
//= add 1; clear; add 3; 
//= add 1; clear; add 3; 

//--- a_reply_arm_never_reached_is_not_cloned_when_forwarding
// [actor-message] A message narrowed to its non-`Reply` arms in one `when` arm and forwarded whole
// compiles on Rust, though the whole union holds a `Reply`: only the kept arms are cloned.
actor effect Shop {
    send fn add(n: Int)
    send fn clear()
    send fn report(out: Reply<Str>) => !out
}

handler Cart() for Ordered Shop {
    mailbox { capacity: 16 }
    state { log: Str = "" }
    send fn add(n: Int) { log = "${log}add ${n}; " }
    send fn clear() { log = "${log}clear; " }
    send fn report(out: Reply<Str>) => !out { out.send(copy(log)) }
}

fn one(shop: eff[Shop], m: message[Shop]) [] -> None => !m {
    when m {
        is .Add | .Clear { send(shop, m) }
        is .Report r { send(shop, r) }
    }
}

fn two(shop: eff[Shop], m: message[Shop]) [] -> None => !m {
    when m {
        is .Add a { send(shop, a) }
        is .Clear | .Report { send(shop, m) }
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let shop = spawn Cart() on p
    one(copy(shop), Shop.Add { n: 1 })
    two(copy(shop), Shop.Clear {})
    println(waitfor out: Reply<Str> { one(copy(shop), Shop.Report { out }) })
    println(waitfor out: Reply<Str> { two(copy(shop), Shop.Report { out }) })
}
//= stdout
//= add 1; clear; 
//= add 1; clear; 
