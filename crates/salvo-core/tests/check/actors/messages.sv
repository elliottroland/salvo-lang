// [actor-message] `message[E]`: one arm per send member, a struct of its
// parameters, named after the effect (`Inventory.Reserve`).
// [actor-sent] `send fn sent(m: message[E])` answers every send
// member of `E`, and `send(to, m)` hands a message on.
export comptime qualifier Key for Field

actor effect Inventory {
    send fn reserve(Key sku: Str, qty: Int, out: Reply<Str>) => !sku, !out
    send fn restock(qty: Int)
}

actor effect Ping {
    send fn ping()
}

// A message is a union of its arms, narrowed like any union.
fn describe(m: message[Inventory]) [] -> Str => m {
    return when m {
        is .Reserve m_reserve { "reserve ${m_reserve.qty} of ${m_reserve.sku}" }
        is Inventory.Restock m_restock { "restock ${m_restock.qty}" }
    }
}

// A protocol of one send is that one arm.
fn ping_text(m: message[Ping]) [] -> Str => m {
    return "${m is Ping.Ping}"
}

handler Front(back: eff[Inventory]) for Inventory {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory]) => !m {
        send(back, m)
    }
}

// Answering a message by hand: its reply moves out.
handler Answers() for Inventory {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory]) => !m {
        when m {
            is .Reserve m_reserve2 {
                let text = "no ${m_reserve2.sku}"
                send(m_reserve2.out, text)
            }
            is .Restock { }
        }
    }
}

// All or nothing.
handler Both(back: eff[Inventory]) for Inventory {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory]) => !m {
        send(back, m)
    }
    //~ error[actor-sent:both]
    send fn restock(qty: Int) {}
}

// A message holding a reply owes it.
handler Leaky() for Inventory {
    mailbox { capacity: 8 }
    //~ error[ir-linear-check:leak-at-exit]
    send fn sent(m: message[Inventory]) => !m {
    }
}

// A comptime qualifier stands before a send fn's parameter only.
//~ error[comptime-qualifier:on-param]
fn keyed(Key k: Str) [] -> Str => !k {
    return k
}

fn main() {
    let _a = describe(Inventory.Restock { qty: 1 })
    let _b = ping_text(Ping.Ping {})
}

//--- send members are not overloaded
// [actor-message] Each send member is one `message[E]` arm named after it,
// so an actor effect's send members have distinct names, and names that
// make distinct arms (user decision 2026-11-05). The same name on two faces
// is unaffected: each face has its own `message[E]`. (A handler's private
// send members were refused overloading already,
// `actor-mixed-handler:overloaded-send`.)
actor effect Sink {
    send fn put(a: Int)
    //~ error[actor-message:overloaded-send]
    send fn put(a: Str) => !a
    send fn get_all(out: Reply<Int>) => !out
    //~ error[actor-message:arm-collision]
    send fn getAll(out: Reply<Int>) => !out
}

actor effect Ping {
    send fn ping(n: Int)
}

actor effect Pong {
    send fn ping(s: Str) => !s
}

handler Both() for Ping, Pong {
    mailbox { capacity: 4 }
    send fn ping(n: Int) {}
    send fn ping(s: Str) {}
}

//--- sent is no call target
// [actor-sent] `sent` is the form a handler takes its messages in, recognised
// by its name and its shape; it is no member a send, a servant send or a
// mint can name. A self-send of a message is `send(self[E], m)`. A member
// named `sent` of another shape is an ordinary member.
actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
}

handler Selfish() for Inventory {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory]) => !m {
        when m {
            is .Restock {
                //~ error[actor-sent:called]
                self.sent(Inventory.Clear {})
                send(self[Inventory], Inventory.Clear {})
            }
            is .Clear { }
        }
    }
}

actor effect Inbox {
    send fn sent(n: Int)
}

handler Counting() for Inbox {
    mailbox { capacity: 8 }
    send fn sent(n: Int) {}
}

fn poke(i: eff[Inbox]) [] -> None => i {
    i.sent(1)
}

//--- sent over several faces
// [actor-sent] A face is taken by one `sent`, which takes all of its
// messages; a `sent` takes only the handler's own faces.
actor effect Inventory {
    send fn restock(qty: Int)
}

actor effect Payments {
    send fn charge(cents: Long)
}

actor effect Audit {
    send fn note(n: Int)
}

handler Both() for Inventory, Payments {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory, Payments]) => !m {}
}

handler Twice() for Inventory, Payments {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory, Payments]) => !m {}
    //~ error[actor-sent:face-twice]
    send fn sent(m: message[Payments]) => !m {}
}

handler Stray() for Inventory {
    mailbox { capacity: 8 }
    //~ error[actor-sent:not-a-face]
    send fn sent(m: message[Inventory, Audit]) => !m {}
}

handler Written() for Inventory, Payments {
    mailbox { capacity: 8 }
    send fn sent(m: message[Inventory, Payments]) => !m {}
    //~ error[actor-sent:both]
    send fn charge(cents: Long) {}
}

//--- several protocols' messages are one free union
// [actor-message] [free-union] `message[A, B]` is the free union of the two protocols'
// message unions, in canonical order: the same type however the protocols are listed.
actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
}

actor effect Payments {
    send fn charge(cents: Long)
}

fn both(m: message[Inventory, Payments]) [] -> message[Payments, Inventory] => !m {
    //~ type[message[Inventory] | message[Payments]]
    type?(m)
    return m
}

fn one(m: message[Inventory]) [] -> message[Payments, Inventory] => !m {
    return m
}

fn widen() [] -> message[Inventory, Payments] {
    return Payments.Charge { cents: 3 }
}

fn arm(m: message[Inventory, Payments]) [] -> Int => m {
    return when m {
        is Inventory.Restock m_restock { m_restock.qty }
        is .Clear { 0 }
        is Payments.Charge { 1 }
    }
}

//--- a message set inside a larger union
// [actor-message] [union-set] `message[E]` is a named union: written beside another arm it is
// held by a declaration, as any named union is, with `message[E]` as one arm whose tags
// are reached through it. Written with no declaration holding it, it is refused.
actor effect Inventory {
    send fn restock(qty: Int)
    send fn clear()
}

type InvOrInt = message[Inventory] | Int

fn f(m: InvOrInt) [] -> Int => !m {
    //~ type[InvOrInt]
    type?(m)
    if m is Inventory.Restock m_restock {
        return m_restock.qty
    }
    if m is Int m_int {
        return m_int
    }
    return 0
}

// Written as the declaration's arms, the set is the declared union.
fn written(m: message[Inventory] | Int) [] -> None => m {
    //~ type[InvOrInt]
    type?(m)
}

fn g(m: message[Inventory]?) [] -> None => m {
    //~ type[message[Inventory]?]
    type?(m)
}

//--- a message set beside another arm no declaration holds
// [actor-message] [union-set] `message[E] | Int` with no declaration holding it is a free
// union with a member that is not a named type: refused as any other.
actor effect Inventory {
    send fn restock(qty: Int)
}

//~ error[union-set:none]
fn undeclared(m: message[Inventory] | Int) [] -> None => m {}

//--- the old spelling
// [actor-message] `message[E]` is the spelling; `Message<E>` is the
// compiler's internal name, refused as written (no compatibility form).
actor effect Ping {
    send fn ping()
}

//~ error[actor-message:old-spelling]
fn old(m: Message<Ping>) [] -> None => m {}

//--- claims and emptiness
// [actor-message] A claim has no place in `message[…]`, nor an empty list.
actor effect Ping {
    send fn ping()
}

//~ error[actor-message:claim]
fn claimed(m: message[Ordered Ping]) [] -> None => m {}

//--- a free union's message set handled by its arms
// [linear-obligation] `m is .Add | .Clear` on a set held in a free union tests the union's arm,
// then the set's: the `Report` arm, handled in another `when` arm, is the one value `m` owes.
actor effect Shop {
    send fn add(n: Int)
    send fn clear()
    send fn report(out: Reply<Str>) => !out
}

actor effect Pay {
    send fn charge(n: Int)
}

fn all_arms(shop: eff[Shop], m: message[Shop, Pay]) [] -> None => !m {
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

fn the_report_by_itself(shop: eff[Shop], m: message[Shop, Pay]) [] -> None => !m {
    when m {
        is .Clear | .Report {
            send(shop, m)
        }
        is .Add { }
        is .Charge { }
    }
}

//--- a free union's message set whose reply is dropped
// [linear-obligation] The `Report` arm handled by a `when` arm that does not send it on leaks, as
// it does where the set is not held in a free union.
actor effect Shop {
    send fn add(n: Int)
    send fn clear()
    send fn report(out: Reply<Str>) => !out
}

actor effect Pay {
    send fn charge(n: Int)
}

handler Dropper() for Shop, Pay {
    mailbox { capacity: 8 }
    //~ error[ir-linear-check:leak-at-exit]
    send fn sent(m: message[Shop, Pay]) => !m {
        when m {
            is .Clear | .Report { }
            is .Add { }
            is .Charge { }
        }
    }
}
