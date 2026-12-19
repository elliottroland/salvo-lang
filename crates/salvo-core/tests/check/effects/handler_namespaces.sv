// [handler-member-ns] A handler of several effects writes a method in an
// effect's namespace (`fn A.close`) to implement that effect's member alone.
// A flat method keeps implementing every member it fits.

//--- two_effects_one_member_name
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

handler Both for A, B {
    fn A.close(s: Int) -> Int {
        return s
    }
    fn B.close(s: Int) -> Str {
        return "b"
    }
}

fn run() [A, B] -> Str {
    let n = A.close(1)
    return "${n} ${B.close(2)}"
}

fn main() [use] -> None {
    use Both()
    drop(run())
}

//--- a_flat_method_still_implements_a_unique_member
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn open(s: Int) -> Int
}

handler Both for A, B {
    fn A.close(s: Int) -> Int {
        return s
    }
    fn open(s: Int) -> Int {
        return s
    }
}

//--- a_flat_method_still_implements_two_identical_members
effect A {
    fn ping(n: Int) -> Int
}

effect B {
    fn ping(n: Int) -> Int
}

handler Both for A, B {
    fn ping(n: Int) -> Int {
        return n
    }
}

//--- a_dotted_method_pins_one_of_two_identical_members
effect A {
    fn ping(n: Int) -> Int
}

effect B {
    fn ping(n: Int) -> Int
}

handler Both for A, B {
    fn A.ping(n: Int) -> Int {
        return n
    }
    fn B.ping(n: Int) -> Int {
        return n + 1
    }
}

//--- a_dotted_head_for_an_effect_the_handler_lacks
effect A {
    fn close(s: Int) -> Int
}

effect C {
    fn close(s: Int) -> Int
}

handler OnlyA for A {
    fn A.close(s: Int) -> Int {
        return s
    }
    //~ error[handler-member-ns:not-an-effect]
    fn C.close(s: Int) -> Int {
        return s
    }
}

//--- a_dotted_head_for_a_non_member
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn open(s: Int) -> Int
}

handler Both for A, B {
    fn A.close(s: Int) -> Int {
        return s
    }
    fn B.open(s: Int) -> Int {
        return s
    }
    //~ error[handler-member-ns:no-member]
    fn A.open(s: Int) -> Int {
        return s
    }
}

//--- a_flat_and_a_dotted_method_for_one_member
effect A {
    fn ping(n: Int) -> Int
}

effect B {
    fn ping(n: Int) -> Int
}

handler Both for A, B {
    fn A.ping(n: Int) -> Int {
        return n
    }
    //~ error[handler-member-ns:duplicate]
    fn ping(n: Int) -> Int {
        return n
    }
}

//--- two_dotted_methods_for_one_member
effect A {
    fn ping(n: Int) -> Int
}

handler Twice for A {
    fn A.ping(n: Int) -> Int {
        return n
    }
    //~ error[handler-member-ns:duplicate]
    fn A.ping(n: Int) -> Int {
        return n + 1
    }
}

//--- overloads_of_one_effect_are_told_apart_by_parameters
effect A {
    fn put(n: Int) -> Int
    fn put(s: Str) -> Int => s
}

handler Store for A {
    fn A.put(n: Int) -> Int {
        return n
    }
    fn A.put(s: Str) -> Int => s {
        return 1
    }
}
