// [actor-self-send] [handler-init] `self.k(…)` sends to the handler's own mailbox, after the
// current activation; `self` is the handler's own address under every actor face, which fits a
// place wanting one face and projects with `self[Face]`.
//
// Compile-and-run data ([test-run-data]).

//--- a_self_send_runs_after_the_current_activation
actor effect Steps {
    send fn start(out: Reply<Str>) => !out
    send fn later(out: Reply<Str>) => !out
}

handler Stepping() for Ordered Steps {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn start(out: Reply<Str>) {
        self.later(out)
        log = "${log}start;"
    }
    send fn later(out: Reply<Str>) {
        log = "${log}later;"
        out.send(copy(log))
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let s = spawn Stepping() on pool(1)
    println(waitfor out: Reply<Str> { s.start(out) })
}
//= stdout
//= start;later;

//--- self_is_handed_off_under_one_face_of_two
actor effect Counter {
    send fn bump(n: Int)
    send fn total(out: Reply<Int>) => !out
}

actor effect Named {
    send fn name(out: Reply<Str>) => !out
}

actor effect Registry {
    send fn join(who: eff[Counter]) => !who
    send fn join_named(who: eff[Named]) => !who
    send fn report(out: Reply<Str>) => !out
}

handler Registering() for Ordered Registry {
    mailbox { capacity: 8 }
    state { counters: Int = 0, names: Int = 0 }
    send fn join(who: eff[Counter]) {
        counters = counters + 1
        who.bump(10)
    }
    send fn join_named(who: eff[Named]) { names = names + 1 }
    send fn report(out: Reply<Str>) { out.send("${counters} ${names}") }
}

handler Member(reg: eff[Registry]) for Ordered Counter, Named {
    mailbox { capacity: 8 }
    state { sum: Int = 0 }
    init {
        reg.join(self)
        reg.join_named(self[Named])
    }
    send fn bump(n: Int) { sum = sum + n }
    send fn total(out: Reply<Int>) { out.send(sum) }
    send fn name(out: Reply<Str>) { out.send("member") }
}

fn main() [use, spawn] {
    use StdConsole()
    let p = pool(1)
    let reg = spawn Registering() on p
    let (c, n) = spawn Member(copy(reg)) on p
    println(waitfor out: Reply<Str> { n.name(out) })
    println(waitfor out: Reply<Str> { reg.report(out) })
    println(waitfor out: Reply<Int> { c.total(out) })
}
//= stdout
//= member
//= 1 1
//= 10

//--- a_bare_call_of_an_own_send_fn_runs_after_the_current_activation
actor effect Steps {
    send fn start(out: Reply<Str>) => !out
    send fn later(out: Reply<Str>) => !out
}

handler Stepping() for Ordered Steps {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn start(out: Reply<Str>) {
        later(out)
        log = "${log}start;"
    }
    send fn later(out: Reply<Str>) {
        log = "${log}later;"
        out.send(copy(log))
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let s = spawn Stepping() on pool(1)
    println(waitfor out: Reply<Str> { s.start(out) })
}
//= stdout
//= start;later;

//--- a_bare_own_send_in_a_used_handler_runs_inline
actor effect Steps {
    send fn start(out: Reply<Str>) => !out
    send fn later(out: Reply<Str>) => !out
}

handler Stepping() for Ordered Steps {
    mailbox { capacity: 8 }
    state { log: Str = "" }
    send fn start(out: Reply<Str>) {
        later(out)
        log = "${log}start;"
    }
    send fn later(out: Reply<Str>) {
        log = "${log}later;"
        out.send(copy(log))
    }
}

fn main() [use] {
    use StdConsole()
    use Stepping()
    println(waitfor out: Reply<Str> { start(out) })
}
//= stdout
//= later;
