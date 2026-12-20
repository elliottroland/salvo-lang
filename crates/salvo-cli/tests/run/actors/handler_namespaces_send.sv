// [handler-member-ns] [actor-send-fn] A `send fn` written in its effect's namespace
// (`send fn Counter.bump`), and two effects that share a send member's name: the
// message structs, the mailbox dispatch, the parked continuations and the handler's
// faces key a member by its effect and its name, on both backends alike.
//
// Compile-and-run data ([test-run-data]).

//--- two_actor_effects_sharing_a_send_member_name_each_with_its_own_handler
actor effect Counter {
    send fn bump(n: Int)
    send fn total(out: Reply<Int>) => !out
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
    send fn dump(out: Reply<Str>) => !out
}

handler Counting() for Ordered Counter {
    mailbox { capacity: 8 }
    state { sum: Int = 0 }
    send fn bump(n: Int) { sum = sum + n }
    send fn total(out: Reply<Int>) { out.send(sum) }
}

handler Logging() for Ordered Logger {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn bump(msg: Str) { log = "${log}${msg};" }
    send fn dump(out: Reply<Str>) { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let c = spawn Counting() on pool(1)
    let l = spawn Logging() on pool(1)
    c.bump(2)
    c.bump(3)
    l.bump("x")
    l.bump("y")
    println(waitfor out: Reply<Int> { c.total(out) })
    println(waitfor out: Reply<Str> { l.dump(out) })
}
//= stdout
//= 5
//= x;y;

//--- one_handler_answers_two_effects_sharing_a_send_member_name
actor effect Counter {
    send fn bump(n: Int)
    send fn total(out: Reply<Int>) => !out
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
    send fn dump(out: Reply<Str>) => !out
}

handler Both() for Ordered Counter, Logger {
    mailbox { capacity: 8 }
    state { sum: Int = 0, log: Str = "" }
    send fn Counter.bump(n: Int) { sum = sum + n }
    send fn Logger.bump(msg: Str) { log = "${log}${msg};" }
    send fn total(out: Reply<Int>) { out.send(sum) }
    send fn dump(out: Reply<Str>) { out.send(copy(log)) }
}

fn main() [use, spawn] {
    use StdConsole()
    let both = spawn Both() on pool(1)
    use both
    Counter.bump(2)
    Counter.bump(3)
    Logger.bump("x")
    Logger.bump("y")
    println(waitfor out: Reply<Int> { Counter.total(out) })
    println(waitfor out: Reply<Str> { Logger.dump(out) })
}
//= stdout
//= 5
//= x;y;

//--- a_flat_send_method_answers_the_same_member_of_two_effects
actor effect Counter {
    send fn bump(n: Int)
    send fn total(out: Reply<Int>) => !out
}

actor effect Meter {
    send fn bump(n: Int)
    send fn read(out: Reply<Int>) => !out
}

handler Both() for Ordered Counter, Meter {
    mailbox { capacity: 8 }
    state { sum: Int = 0 }
    send fn bump(n: Int) { sum = sum + n }
    send fn total(out: Reply<Int>) { out.send(sum) }
    send fn read(out: Reply<Int>) { out.send(sum * 10) }
}

fn main() [use, spawn] {
    use StdConsole()
    let both = spawn Both() on pool(1)
    use both
    Counter.bump(2)
    Meter.bump(3)
    println(waitfor out: Reply<Int> { Counter.total(out) })
    println(waitfor out: Reply<Int> { Meter.read(out) })
}
//= stdout
//= 5
//= 50

//--- dotted_send_methods_with_replies_keep_state_apart
actor effect Counter {
    send fn bump(n: Int, out: Reply<Int>) => !out
}

actor effect Meter {
    send fn bump(n: Int, out: Reply<Int>) => !out
    send fn read(out: Reply<Int>) => !out
}

handler Both() for Ordered Counter, Meter {
    mailbox { capacity: 8 }
    state { sum: Int = 0 }
    send fn Counter.bump(n: Int, out: Reply<Int>) {
        sum = sum + n
        out.send(sum)
    }
    send fn Meter.bump(n: Int, out: Reply<Int>) {
        sum = sum + n * 10
        out.send(sum)
    }
    send fn read(out: Reply<Int>) { out.send(sum) }
}

fn main() [use, spawn] {
    use StdConsole()
    let both = spawn Both() on pool(1)
    use both
    println(waitfor out: Reply<Int> { Counter.bump(2, out) })
    println(waitfor out: Reply<Int> { Meter.bump(3, out) })
    println(waitfor out: Reply<Int> { Meter.read(out) })
}
//= stdout
//= 2
//= 32
//= 32

//--- a_mixed_handler_writes_its_plain_method_in_the_namespace
effect Counter {
    fn get() -> Int
}

handler Both() for Counter {
    mailbox { capacity: 8 }
    state { sum: Int = 0, log: Int = 0 }
    send fn bump_sum(out: Reply<Int>) => !out {
        sum = sum + 1
        send(out, sum)
    }
    send fn bump_log(out: Reply<Int>) => !out {
        log = log + 10
        send(out, log)
    }
    fn Counter.get() -> Int {
        return waitfor got: Reply<Int> { bump_sum(got) }
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let h = spawn Both()
    use h
    println(Counter.get())
    println(Counter.get())
}
//= stdout
//= 1
//= 2

//--- a_dotted_send_method_is_the_target_of_a_replyto_by_its_base_name
actor effect Db {
    send fn lookup(id: Int, out: Reply<Str>) => !out
}

actor effect Ask {
    send fn fetch(id: Int, out: Reply<Str>) => !out
    send fn arrived(out: Reply<Str>, text: Str) => !out, !text
}

actor effect Peek {
    send fn peek(id: Int, out: Reply<Str>) => !out
    send fn seen(out: Reply<Str>, text: Str) => !out, !text
}

handler Rows() for Ordered Db {
    mailbox { capacity: 4 }
    send fn lookup(id: Int, out: Reply<Str>) { out.send("row ${id}") }
}

handler Fetching() [Db] for Ordered Ask, Peek {
    mailbox { capacity: 4 }
    send fn fetch(id: Int, out: Reply<Str>) { lookup(id, replyto arrived(out)) }
    send fn peek(id: Int, out: Reply<Str>) { lookup(id, replyto seen(out)) }
    send fn Ask.arrived(out: Reply<Str>, text: Str) { out.send("ask got ${text}") }
    send fn seen(out: Reply<Str>, text: Str) { out.send("peek got ${text}") }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(2)
    let rows = spawn Rows() on p
    let f = spawn Fetching() with rows on p
    use f
    println(waitfor out: Reply<Str> { Ask.fetch(7, out) })
    println(waitfor out: Reply<Str> { Peek.peek(8, out) })
}
//= stdout
//= ask got row 7
//= peek got row 8

//--- replyto_and_a_self_send_name_the_effect_of_two_dotted_send_methods
actor effect Db {
    send fn lookup(id: Int, out: Reply<Str>) => !out
}

actor effect Ask {
    send fn fetch(id: Int, out: Reply<Str>) => !out
    send fn echo(out: Reply<Str>) => !out
    send fn arrived(out: Reply<Str>, text: Str) => !out, !text
}

actor effect Peek {
    send fn peek(id: Int, out: Reply<Str>) => !out
    send fn echo2(out: Reply<Str>) => !out
    send fn arrived(out: Reply<Str>, text: Str) => !out, !text
}

handler Rows() for Ordered Db {
    mailbox { capacity: 4 }
    send fn lookup(id: Int, out: Reply<Str>) { out.send("row ${id}") }
}

handler Fetching() [Db] for Ordered Ask, Peek {
    mailbox { capacity: 8 }
    send fn fetch(id: Int, out: Reply<Str>) { lookup(id, replyto Ask.arrived(out)) }
    send fn peek(id: Int, out: Reply<Str>) { lookup(id, replyto Peek.arrived(out)) }
    send fn echo(out: Reply<Str>) { self.(Ask.arrived)(out, "ask self") }
    send fn echo2(out: Reply<Str>) { self.(Peek.arrived)(out, "peek self") }
    send fn Ask.arrived(out: Reply<Str>, text: Str) { out.send("ask got ${text}") }
    send fn Peek.arrived(out: Reply<Str>, text: Str) { out.send("peek got ${text}") }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(2)
    let rows = spawn Rows() on p
    let f = spawn Fetching() with rows on p
    use f
    println(waitfor out: Reply<Str> { Ask.fetch(7, out) })
    println(waitfor out: Reply<Str> { Peek.peek(8, out) })
    println(waitfor out: Reply<Str> { Ask.echo(out) })
    println(waitfor out: Reply<Str> { Peek.echo2(out) })
}
//= stdout
//= ask got row 7
//= peek got row 8
//= ask got ask self
//= peek got peek self

//--- timer_like_effects_sharing_after_and_a_ctl_member
import std/time/

actor effect Alarm {
    send fn after(wait: Duration, done: Reply<Str>) => !wait, !done
    send fn ring(done: Reply<Str>) => !done
}

actor effect Beeper {
    send fn after(count: Int, done: Reply<Str>) => !done
    send fn ring(done: Reply<Str>) => !done
}

handler Chimes() for Ordered Alarm, Beeper {
    mailbox { capacity: 8 }
    state { rung: Int = 0 }
    send fn Alarm.after(wait: Duration, done: Reply<Str>) {
        done.send("alarm ${to_millis(wait)}")
    }
    send fn Beeper.after(count: Int, done: Reply<Str>) {
        done.send("beeper ${count}")
    }
    send fn Alarm.ring(done: Reply<Str>) {
        rung = rung + 1
        done.send("alarm rang ${rung}")
    }
    send fn Beeper.ring(done: Reply<Str>) {
        rung = rung + 10
        done.send("beeper rang ${rung}")
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let chimes = spawn Chimes() on pool(1)
    use chimes
    println(waitfor out: Reply<Str> { Alarm.after(millis(250), out) })
    println(waitfor out: Reply<Str> { Beeper.after(3, out) })
    println(waitfor out: Reply<Str> { Alarm.ring(out) })
    println(waitfor out: Reply<Str> { Beeper.ring(out) })
}
//= stdout
//= alarm 250
//= beeper 3
//= alarm rang 1
//= beeper rang 11

//--- qualified_self_sends_and_replytos_pick_the_flat_method_of_their_effect
actor effect Db {
    send fn lookup(id: Int, out: Reply<Str>) => !out
    send fn count(id: Int, out: Reply<Int>) => !out
}

actor effect A {
    send fn put(n: Int, out: Reply<Str>) => !out
    send fn put_via(id: Int, out: Reply<Str>) => !out
    send fn arrived(out: Reply<Str>, text: Str) => !out, !text
}

actor effect B {
    send fn put(s: Str, out: Reply<Str>) => !s, !out
    send fn put_via(id: Int, out: Reply<Str>) => !out
    send fn arrived(out: Reply<Str>, n: Int) => !out
}

handler Rows() for Ordered Db {
    mailbox { capacity: 4 }
    send fn lookup(id: Int, out: Reply<Str>) { out.send("row ${id}") }
    send fn count(id: Int, out: Reply<Int>) { out.send(id * 2) }
}

handler Both() [Db] for Ordered A, B {
    mailbox { capacity: 8 }
    send fn put(n: Int, out: Reply<Str>) { self.(A.arrived)(out, "self ${n}") }
    send fn put(s: Str, out: Reply<Str>) { self.(B.arrived)(out, s.size()) }
    send fn A.put_via(id: Int, out: Reply<Str>) { lookup(id, replyto A.arrived(out)) }
    send fn B.put_via(id: Int, out: Reply<Str>) { count(id, replyto B.arrived(out)) }
    send fn arrived(out: Reply<Str>, text: Str) { out.send("A got ${text}") }
    send fn arrived(out: Reply<Str>, n: Int) { out.send("B got ${n}") }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(2)
    let rows = spawn Rows() on p
    let both = spawn Both() with rows on p
    use both
    println(waitfor out: Reply<Str> { A.put(3, out) })
    println(waitfor out: Reply<Str> { B.put("four", out) })
    println(waitfor out: Reply<Str> { A.put_via(7, out) })
    println(waitfor out: Reply<Str> { B.put_via(8, out) })
}
//= stdout
//= A got self 3
//= B got 4
//= A got row 7
//= B got 16
