// [handler-member-ns] The conformance check names a member of an effect by
// its full name: a missing `B.close` is listed as `B.close(Int)`.

//--- a_missing_member_of_one_effect
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

//~ error[effect-handler-multi:missing-member]
handler Half for A, B {
    fn A.close(s: Int) -> Int {
        return s
    }
}

//--- a_dotted_method_does_not_stand_for_the_other_effect
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Int
}

//~ error[effect-handler-multi:missing-member]
handler Half for A, B {
    fn B.close(s: Int) -> Int {
        return s
    }
}

//--- a_dotted_method_whose_parameters_differ_from_its_member
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Int
}

handler Wrong for A, B {
    fn A.close(s: Int) -> Int {
        return s
    }
    //~ error[handler-member-ns:signature]
    fn B.close(s: Str) -> Int {
        return 0
    }
}

//--- a_handler_with_send_members_writes_a_plain_method_in_a_namespace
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

//--- a_missing_send_member_is_listed_by_its_full_name
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
}

//~ error[effect-handler-multi:missing-member]
handler Half() for Ordered Counter, Logger {
    mailbox { capacity: 4 }
    send fn Counter.bump(n: Int) {}
}

//--- a_result_left_out_is_none_on_either_side
effect A {
    fn note(n: Int) -> None
}

effect B {
    fn note(n: Int)
}

handler Both for A, B {
    fn A.note(n: Int) {
    }
    fn B.note(n: Int) -> None {
    }
}

//--- an_effect_of_another_module_with_its_own_aliases
// FILE: shop.sv
export type Id = Int

export effect Fs {
    fn close(f: Id) -> Id => f
}

export effect Net {
    fn close(f: Id) -> Str => f
}
// FILE: main.sv
import shop/Fs
import shop/Net

handler Both for Fs, Net {
    fn Fs.close(f: Int) -> Int => f {
        return f
    }
    fn Net.close(f: Int) -> Str => f {
        return "net"
    }
}
