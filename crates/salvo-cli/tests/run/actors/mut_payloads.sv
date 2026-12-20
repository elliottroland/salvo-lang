// [actor-sendable] [actor-send-fn] A `Mut` parameter of a `send fn` (user
// decision 2026-11-27): every payload is consumed, so a `Mut` value moves to
// the receiver, which owns it alone and writes it in place. On an actor
// effect's member, a free send fn and a servant's own send member.

//--- an_actor_writes_what_it_was_sent

struct Person canbe Mut {
    name: Str,
    age: Int
}

actor effect Clinic {
    send fn birthday(p: Mut Person, out: Reply<Str>) => !p, !out
    send fn tally(xs: Mut List<Int>, out: Reply<Int>) => !xs, !out
}

handler Doctor() for Clinic {
    mailbox { capacity: 8 }
    // Named apart from the effect's `p`: rebound under the body's name.
    send fn birthday(who: Mut Person, out: Reply<Str>) => !who, !out {
        who.age = who.age + 1
        who.name = "${who.name}!"
        send(out, "${who.name} is ${who.age}")
    }
    send fn tally(xs: Mut List<Int>, out: Reply<Int>) => !xs, !out {
        xs.add(4)
        let s = 0
        for x in xs {
            s = s + x
        }
        send(out, s)
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let d = spawn Doctor() on pool(2)
    let ann = Mut Person { name: "Ann", age: 41 }
    println(waitfor out: Reply<Str> { d.birthday(ann, out) })
    let xs = Mut List<Int>(1, 2, 3)
    println(waitfor out: Reply<Int> { d.tally(xs, out) })
    use Doctor()
    let bo = Mut Person { name: "Bo", age: 7 }
    println(waitfor out: Reply<Str> { birthday(bo, out) })
}
//= stdout
//= Ann! is 42
//= 10
//= Bo! is 8

//--- a_task_writes_what_it_was_given

struct Person canbe Mut {
    name: Str,
    age: Int
}

send fn grow(p: Mut Person, out: Reply<Str>, n: Int) => !p, !out {
    p.age = p.age + n
    out.send("${p.name} is ${p.age}")
}

send fn total(xs: Mut List<Int>, out: Reply<Int>, n: Int) => !xs, !out {
    xs.add(n)
    let s = 0
    for x in xs {
        s = s + x
    }
    out.send(s)
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let bob = Mut Person { name: "Bob", age: 7 }
    println(waitfor out: Reply<Str> {
        let k = replyto grow(bob, out)
        k.send(3)
    })
    let xs = Mut List<Int>(1, 2)
    println(waitfor out: Reply<Int> {
        let k = replyto total(xs, out) on pool(1)
        k.send(3)
    })
}
//= stdout
//= Bob is 10
//= 6

//--- a_servant_writes_what_it_was_sent

struct Tally canbe Mut {
    label: Str,
    n: Int
}

effect Counter {
    fn bump(label: Str) -> Str => !label
}

handler Keeping() for Counter {
    mailbox { capacity: 8 }
    state {
        total: Int = 0
    }

    send fn add(t: Mut Tally, out: Reply<Str>) => !t, !out {
        total = total + 1
        t.n = t.n + total
        send(out, "${t.label} ${t.n}")
    }

    fn bump(label: Str) -> Str => !label {
        let t = Mut Tally { label: label, n: 10 }
        return waitfor got: Reply<Str> {
            self.add(t, got)
        }
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let c = spawn Keeping() on pool(1)
    use c
    println(bump("a"))
    println(bump("b"))
}
//= stdout
//= a 11
//= b 12
