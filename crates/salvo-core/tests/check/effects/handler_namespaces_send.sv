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
    Counter.bump(1)
    Logger.bump("x")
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
        self.bump(1, out)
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

//--- two_dotted_methods_of_one_base_name_are_named_by_their_effect_in_a_self_send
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
        self.(Counter.bump)(1)
        self.(Logger.bump)(2)
    }
}

//--- a_self_send_names_an_effect_the_handler_has_no_method_for
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Poke {
    send fn poke()
}

handler Both() for Ordered Counter, Poke {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
    send fn poke() {
        //~ error[actor-self-send:no-member]
        self.(Poke.bump)(1)
    }
}

//--- a_flat_send_method_is_named_by_either_effect_it_serves
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Meter {
    send fn bump(n: Int)
}

actor effect Poke {
    send fn poke()
}

handler Both() for Ordered Counter, Meter, Poke {
    mailbox { capacity: 4 }
    send fn bump(n: Int) {}
    send fn poke() {
        self.(Counter.bump)(1)
        self.(Meter.bump)(2)
    }
}

//--- a_qualified_self_send_names_an_effect_that_has_the_member
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Poke {
    send fn poke()
}

actor effect Elsewhere {
    send fn other()
}

handler Both() for Ordered Counter, Poke {
    mailbox { capacity: 4 }
    send fn bump(n: Int) {}
    send fn poke() {
        //~ error[actor-self-send:no-member]
        self.(Poke.bump)(1)
        //~ error[actor-self-send:no-member]
        self.(Nope.bump)(2)
        //~ error[actor-self-send:no-member]
        self.(Elsewhere.bump)(3)
    }
}

//--- a_qualified_replyto_names_an_effect_that_has_the_member
actor effect Counter {
    send fn bump(out: Reply<Int>, n: Int) => !out
}

actor effect Db {
    send fn get(out: Reply<Int>) => !out
}

handler Rows() for Ordered Db {
    mailbox { capacity: 4 }
    send fn get(out: Reply<Int>) { out.send(1) }
}

handler Both() [Db] for Ordered Counter {
    mailbox { capacity: 4 }
    send fn bump(out: Reply<Int>, n: Int) { out.send(n) }
    send fn run(out: Reply<Int>) => !out {
        get(replyto Counter.bump(out))
    }
    send fn run2(out: Reply<Int>) => !out {
        //~ error[actor-replyto:unknown-member]
        get(replyto Nope.bump(out))
    }
}

//--- two_dotted_methods_of_one_base_name_are_named_by_their_effect_in_a_replyto
actor effect Counter {
    send fn bump(out: Reply<Int>, n: Int) => !out
}

actor effect Logger {
    send fn bump(out: Reply<Int>, n: Int) => !out
}

actor effect Db {
    send fn get(out: Reply<Int>) => !out
}

handler Rows() for Ordered Db {
    mailbox { capacity: 4 }
    send fn get(out: Reply<Int>) { out.send(1) }
}

handler Both() [Db] for Ordered Counter, Logger {
    mailbox { capacity: 4 }
    send fn Counter.bump(out: Reply<Int>, n: Int) { out.send(n) }
    send fn Logger.bump(out: Reply<Int>, n: Int) { out.send(n) }
    send fn run(out: Reply<Int>) => !out {
        get(replyto Counter.bump(out))
    }
}

//--- an_unqualified_replyto_of_two_dotted_methods_is_ambiguous
actor effect Counter {
    send fn bump(out: Reply<Int>, n: Int) => !out
}

actor effect Logger {
    send fn bump(out: Reply<Int>, n: Int) => !out
}

actor effect Db {
    send fn get(out: Reply<Int>) => !out
}

handler Both() [Db] for Ordered Counter, Logger {
    mailbox { capacity: 4 }
    send fn Counter.bump(out: Reply<Int>, n: Int) { out.send(n) }
    send fn Logger.bump(out: Reply<Int>, n: Int) { out.send(n) }
    send fn run(out: Reply<Int>) => !out {
        //~ error[actor-send-fn:overloaded-own]
        get(replyto bump(out))
    }
}

//--- a_flat_plain_method_for_a_send_member_is_refused
actor effect Counter {
    send fn bump(n: Int)
}

handler Wrong() for Counter {
    mailbox { capacity: 4 }
    //~ error[handler-member-ns:send]
    fn bump(n: Int) {}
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
        self.bump(1)
    }
}

//--- a_qualified_self_send_picks_the_flat_method_that_serves_its_effect
actor effect A {
    send fn put(n: Int)
}

actor effect B {
    send fn put(s: Str) => !s
}

actor effect Poke {
    send fn poke()
}

handler Both() for Ordered A, B, Poke {
    mailbox { capacity: 4 }
    send fn put(n: Int) {}
    send fn put(s: Str) {}
    send fn poke() {
        self.(A.put)(3)
        self.(B.put)("x")
    }
}

//--- a_qualified_self_send_checks_its_arguments_against_the_member_of_its_effect
actor effect A {
    send fn put(n: Int)
}

actor effect B {
    send fn put(s: Str) => !s
}

actor effect Poke {
    send fn poke()
}

handler Both() for Ordered A, B, Poke {
    mailbox { capacity: 4 }
    send fn put(n: Int) {}
    send fn put(s: Str) {}
    send fn poke() {
        //~ error[call-resolve:no-overload]
        self.(A.put)("x")
    }
}

//--- an_unqualified_self_send_of_two_flat_methods_serving_two_effects_is_ambiguous
actor effect A {
    send fn put(n: Int)
}

actor effect B {
    send fn put(s: Str) => !s
}

actor effect Poke {
    send fn poke()
}

handler Both() for Ordered A, B, Poke {
    mailbox { capacity: 4 }
    send fn put(n: Int) {}
    send fn put(s: Str) {}
    send fn poke() {
        //~ error[actor-send-fn:overloaded-own]
        self.put(3)
    }
}

//--- a_qualified_replyto_picks_the_flat_method_that_serves_its_effect
actor effect Db {
    send fn get(out: Reply<Int>) => !out
}

actor effect A {
    send fn put(out: Reply<Int>, n: Int) => !out
}

actor effect B {
    send fn put(out: Reply<Int>, s: Str) => !out, !s
}

handler Rows() for Ordered Db {
    mailbox { capacity: 4 }
    send fn get(out: Reply<Int>) { out.send(1) }
}

handler Both() [Db] for Ordered A, B {
    mailbox { capacity: 4 }
    send fn put(out: Reply<Int>, n: Int) { out.send(n) }
    send fn put(out: Reply<Int>, s: Str) { out.send(0) }
    send fn run(out: Reply<Int>) => !out {
        get(replyto A.put(out))
    }
}

//--- an_unqualified_replyto_of_two_flat_methods_serving_two_effects_is_ambiguous
actor effect Db {
    send fn get(out: Reply<Int>) => !out
}

actor effect A {
    send fn put(out: Reply<Int>, n: Int) => !out
}

actor effect B {
    send fn put(out: Reply<Int>, s: Str) => !out, !s
}

handler Both() [Db] for Ordered A, B {
    mailbox { capacity: 4 }
    send fn put(out: Reply<Int>, n: Int) { out.send(n) }
    send fn put(out: Reply<Int>, s: Str) { out.send(0) }
    send fn run(out: Reply<Int>) => !out {
        //~ error[actor-send-fn:overloaded-own]
        get(replyto put(out))
    }
}

//--- a_qualified_self_send_of_a_flat_method_serving_two_faces_beside_another_of_its_name
actor effect A {
    send fn put(n: Int)
}

actor effect B {
    send fn put(n: Int)
}

actor effect C {
    send fn put(s: Str) => !s
}

actor effect Poke {
    send fn poke()
}

handler Three() for Ordered A, B, C, Poke {
    mailbox { capacity: 4 }
    send fn put(n: Int) {}
    send fn put(s: Str) {}
    send fn poke() {
        //~ error[actor-send-fn:overloaded-own]
        self.(A.put)(1)
        self.(C.put)("x")
    }
}
