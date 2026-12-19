// [handler-member-ns] [rs-handler-faces] A `send fn` written in its effect's
// namespace: two effects sharing a member name get distinct, stable names for
// the handler's continuations, while the message enums and the codec names
// stay the effects' own.

//--- dotted_send_methods_key_continuations_by_effect_and_member
actor effect Counter {
    send fn bump(n: Int, out: Reply<Int>) => !out
}

actor effect Meter {
    send fn bump(n: Int, out: Reply<Int>) => !out
    send fn read(out: Reply<Int>) => !out
}

//~ emits: pub enum __Cont_Both_ {
//~|     CounterBump(i32),
//~|     MeterBump(i32),
//~|     Read,
//~| }
//~ emits: __Cont_Both_::CounterBump(n) => crate::__dispatch_Both_Counter_(&mut self.handler, crate::__Msg_Counter_::Bump(n,
//~ emits: __Cont_Both_::MeterBump(n) => crate::__dispatch_Both_Meter_(&mut self.handler, crate::__Msg_Meter_::Bump(n,
//~ emits: crate::wire::__enc_name_("bump", out);
//~ emits: "Counter.Bump§main".to_string()
//~ emits: "Meter.Bump§main".to_string()
//~ !emits: Counter.bump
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
    println(waitfor out: Reply<Int> { bump@Counter(2, out) })
}
