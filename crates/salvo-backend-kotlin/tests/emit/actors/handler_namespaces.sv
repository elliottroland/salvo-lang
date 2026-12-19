// [handler-member-ns] [kt-handler-faces] A `send fn` written in its effect's
// namespace: two effects sharing a member name get distinct, stable names for
// the handler's continuations and its faces, while the message classes and the
// codec names stay the effects' own.

//--- dotted_send_methods_key_continuations_by_effect_and_member
actor effect Counter {
    send fn bump(n: Int, out: Reply<Int>) => !out
}

actor effect Meter {
    send fn bump(n: Int, out: Reply<Int>) => !out
    send fn read(out: Reply<Int>) => !out
}

//~ emits: sealed class __Cont_Both_ {
//~|     class CounterBump(val n: Int) : __Cont_Both_()
//~|     class MeterBump(val n: Int) : __Cont_Both_()
//~|     class Read() : __Cont_Both_()
//~| }
//~ emits: val __face_Counter_main_: Counter = object : Counter {
//~ emits: val __face_Meter_main_: Meter = object : Meter {
//~ emits: is __Cont_Both_.CounterBump -> handler.__face_Counter_main_.bump(c.n, value as salvo.SalvoReply)
//~ emits: is __Cont_Both_.MeterBump -> handler.__face_Meter_main_.bump(c.n, value as salvo.SalvoReply)
//~ emits: salvo.StrCodec.enc("bump", out)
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
