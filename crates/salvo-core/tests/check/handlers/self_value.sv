// [handler-init] `self` is the enclosing handler's own address under every actor face it
// implements, `eff[F1, …, Fn]`; `self[Face]` is the address as one face. A plain face is not
// in it, a handler with no actor face has no `self`, and a handler that names its address is
// spawn-only.
actor effect Counter {
    send fn bump(n: Int)
    send fn total(out: Reply<Int>) => !out
}

actor effect Log {
    send fn note(what: Str) => !what
}

effect Plain {
    fn plain() -> Int
}

actor effect Registry {
    send fn join(who: eff[Counter]) => !who
}

fn want(_who: eff[Counter]) -> None {}

fn wants_log(_who: eff[Log]) -> None {}

// One actor face: `self` is `eff[Counter]`.
handler OneFace() for Counter {
    mailbox { capacity: 1 }
    init {
        let _me: eff[Counter] = self
    }
    send fn bump(n: Int) {}
    send fn total(out: Reply<Int>) { out.send(0) }
}

// Two actor faces: the value fits a place wanting either one, by subsumption, and
// `self[Face]` projects.
handler TwoFaces() for Counter, Log {
    mailbox { capacity: 1 }
    init {
        let both: eff[Counter, Log] = self
        want(self)
        wants_log(self)
        let _one: eff[Counter] = self[Counter]
        let _other: eff[Log] = self[Log]
        drop(both)
    }
    send fn bump(n: Int) {}
    send fn total(out: Reply<Int>) { out.send(0) }
    send fn note(what: Str) {}
}

// No actor face, no `self`.
handler Quiet() for Plain {
    fn plain() -> Int {
        //~ error[actor-self-send:no-actor-face]
        let _me = self
        return 0
    }
}

//~ error[actor-self-send:address-outside-member]
fn free() -> None { let _x = self }

// A face the handler lacks.
handler Wrong() for Counter {
    mailbox { capacity: 1 }
    //~ error[actor-self-send:no-face]
    send fn bump(n: Int) { let _me = self[Log] }
    send fn total(out: Reply<Int>) { out.send(0) }
}

// Spawn-only: a `use` of a handler that names its address is refused.
fn binds() [use] {
    //~ error[actor-replyto:use-bound]
    use OneFace()
}
