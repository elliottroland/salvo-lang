// [handler-dep-name] A handler's dependency may be named, `[inner: Greeter]`, and its members are
// then called through the name, `inner.greet(name)`. A dependency of an effect the handler
// implements (interception) must be named, since a bare call of one of its members means the
// handler's own. Named dependencies also tell two instances of one generic effect apart.

//--- interception_is_named
effect Greeter {
    fn greet(n: Int) -> Int
}

handler Plain for Greeter {
    fn greet(n: Int) -> Int { return n + 1 }
}

handler Loud [inner: Greeter] for Greeter {
    fn greet(n: Int) -> Int { return inner.greet(n) * 2 }
}

fn run() [use] -> Int {
    use Plain()
    use Loud()
    return greet(1)
}

//--- an_unnamed_interception_is_refused
effect Greeter {
    fn greet(n: Int) -> Int
}

//~ error[handler-dep-name:interception]
handler Loud [Greeter] for Greeter {
    fn greet(n: Int) -> Int { return greet(n) }
}

//--- a_dependency_of_another_effect_may_be_named_or_not
effect Greeter {
    fn greet(n: Int) -> Int
}

effect Logger {
    fn log(m: Int) -> None
}

handler Quiet [log: Logger] for Greeter {
    fn greet(n: Int) -> Int {
        log.log(n)
        return n
    }
}

handler Bare [Logger] for Greeter {
    fn greet(n: Int) -> Int {
        log(n)
        return n
    }
}

//--- two_instances_of_a_generic_effect
effect Store<T> {
    fn put(v: T) -> None => v
}

effect Both {
    fn both(n: Int, s: Bool) -> None
}

handler Splitting [ints: Store<Int>, names: Store<Bool>] for Both {
    fn both(n: Int, s: Bool) -> None {
        ints.put(n)
        names.put(s)
    }
}

//--- a_name_reaches_only_its_own_instance
effect Store<T> {
    fn put(v: T) -> None => v
}

effect Both {
    fn both(n: Int, s: Bool) -> None
}

handler Splitting [ints: Store<Int>, names: Store<Bool>] for Both {
    fn both(n: Int, s: Bool) -> None {
        //~ error[call-resolve:no-overload]
        ints.put(s)
        names.put(s)
    }
}

//--- the_effect_must_have_the_member
effect Greeter {
    fn greet(n: Int) -> Int
}

handler Plain for Greeter {
    fn greet(n: Int) -> Int { return n }
}

handler Loud [inner: Greeter] for Greeter {
    fn greet(n: Int) -> Int {
        //~ error[handler-dep-name:no-member]
        return inner.shout(n)
    }
}

//--- a_dependency_name_is_one_name
effect Greeter {
    fn greet(n: Int) -> Int
}

effect Logger {
    fn log(m: Int) -> None
}

//~ error[handler-dep-name:clash]
handler Quiet(log: Int) [log: Logger] for Greeter {
    fn greet(n: Int) -> Int { return n }
}

//~ error[handler-dep-name:duplicate]
handler Twice [a: Logger, a: Greeter] for Greeter {
    fn greet(n: Int) -> Int { return n }
}

//--- a_dependency_name_is_not_a_value
effect Greeter {
    fn greet(n: Int) -> Int
}

handler Loud [inner: Greeter] for Greeter {
    fn greet(n: Int) -> Int {
        //~ error[handler-dep-name:value]
        let _g = inner
        return inner.greet(n)
    }
}
