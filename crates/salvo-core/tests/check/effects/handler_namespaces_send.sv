// [handler-member-ns] [actor-send-fn] A `send fn` is written in its effect's
// namespace as a plain method is (`send fn Counter.bump`): two actor effects
// that share a member name are answered by one handler, each by its own method.

//--- two_actor_effects_one_send_member_name
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
}

handler Both() for Ordered Counter, Logger {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    send fn Logger.bump(msg: Str) {}
}

fn main() [use, spawn] -> None {
    let both = spawn Both() on pool(1)
    use both
    bump@Counter(1)
    bump@Logger("x")
}

//--- a_dotted_send_method_beside_a_flat_one_for_a_unique_member
actor effect Counter {
    send fn bump(n: Int)
    send fn reset()
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
}

handler Both() for Ordered Counter, Logger {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    send fn Logger.bump(msg: Str) {}
    send fn reset() {}
}

//--- a_flat_send_method_still_answers_a_member_of_two_effects
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Meter {
    send fn bump(n: Int)
}

handler Both() for Ordered Counter, Meter {
    mailbox { capacity: 4 }
    send fn bump(n: Int) {}
}

//--- a_dotted_send_method_with_a_reply_and_a_bare_self_send_of_its_base_name
actor effect Counter {
    send fn bump(n: Int, out: Reply<Int>) => !out
}

actor effect Meter {
    send fn read(out: Reply<Int>) => !out
}

handler Both() for Ordered Counter, Meter {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int, out: Reply<Int>) {
        out.send(n)
    }
    send fn read(out: Reply<Int>) {
        bump@self(1, out)
    }
}

//--- a_dotted_plain_method_for_a_send_member_is_refused
actor effect Counter {
    send fn bump(n: Int)
}

handler Wrong() for Ordered Counter {
    mailbox { capacity: 4 }
    //~ error[handler-member-ns:send]
    fn Counter.bump(n: Int) {}
}

//--- a_dotted_send_method_for_an_effect_the_handler_lacks
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Logger {
    send fn bump(n: Int)
}

handler OnlyCounter() for Ordered Counter {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    //~ error[handler-member-ns:not-an-effect]
    send fn Logger.bump(n: Int) {}
}

//--- a_dotted_send_method_for_a_name_the_effect_lacks
actor effect Counter {
    send fn bump(n: Int)
}

handler Wrong() for Ordered Counter {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    //~ error[handler-member-ns:no-member]
    send fn Counter.reset() {}
}

//--- a_flat_and_a_dotted_send_method_for_one_member
actor effect Counter {
    send fn bump(n: Int)
}

handler Twice() for Ordered Counter {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    //~ error[handler-member-ns:duplicate]
    send fn bump(n: Int) {}
}

//--- a_dotted_send_method_whose_parameters_differ_from_its_member
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
}

handler Wrong() for Ordered Counter, Logger {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    //~ error[handler-member-ns:signature]
    send fn Logger.bump(msg: Int) {}
}

//--- a_handler_with_send_members_and_a_dotted_plain_method
effect Plain {
    fn total() -> Int
}

handler Mixed() for Plain {
    mailbox { capacity: 4 }
    send fn extra(n: Int) {}
    fn Plain.total() -> Int {
        return 0
    }
}

//--- a_dotted_send_method_for_a_plain_member_is_refused
effect Plain {
    fn total() -> Int
}

handler Wrong() for Plain {
    mailbox { capacity: 4 }
    //~ error[handler-member-ns:send]
    send fn Plain.total() {}
}

//--- two_dotted_methods_of_one_base_name_cannot_be_named_by_a_sibling_send
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Logger {
    send fn bump(n: Int)
}

actor effect Poke {
    send fn poke()
}

handler Both() for Ordered Counter, Logger, Poke {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    send fn Logger.bump(n: Int) {}
    send fn poke() {
        //~ error[actor-send-fn:overloaded-own]
        bump@self(1)
    }
}
