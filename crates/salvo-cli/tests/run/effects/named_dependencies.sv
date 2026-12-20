// [handler-dep-name] A handler's named dependency is called through its name: an interceptor's
// `inner.greet(…)` reaches the instance registered before it, and two instances of one generic
// effect are told apart by their names.
//
// Compile-and-run data ([test-run-data]).

//--- an_interceptor_calls_through_its_dependency
effect Greeter {
    fn greet(n: Int) -> Int
}

handler Plain for Greeter {
    fn greet(n: Int) -> Int { return n + 1 }
}

handler Doubling [inner: Greeter] for Greeter {
    fn greet(n: Int) -> Int { return inner.greet(n) * 2 }
}

fn main() [use] {
    use StdConsole()
    use Plain()
    println("${greet(1)}")
    use Doubling()
    println("${greet(1)}")
}
//= stdout
//= 2
//= 4

//--- two_instances_of_one_generic_effect
effect Store<T> {
    fn put(v: T) -> None => v
    fn count() -> Int
}

handler MemStore<T> for Store<T> {
    state {
        n: Int = 0
    }
    fn put(v: T) -> None => v { n = n + 1 }
    fn count() -> Int { return n }
}

effect Both {
    fn both(n: Int, b: Bool) -> None
    fn report() -> Str
}

handler Splitting [ints: Store<Int>, flags: Store<Bool>] for Both {
    fn both(n: Int, b: Bool) -> None {
        ints.put(n)
        ints.put(n)
        flags.put(b)
    }
    fn report() -> Str { return "${ints.count()} ints, ${flags.count()} flags" }
}

fn main() [use] {
    use StdConsole()
    use MemStore<Int>()
    use MemStore<Bool>()
    use Splitting()
    both(1, true)
    println(report())
}
//= stdout
//= 2 ints, 1 flags
