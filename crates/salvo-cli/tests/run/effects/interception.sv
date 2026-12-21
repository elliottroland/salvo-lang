// interception [effect-intercept]
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- interception

effect Greeter {
    fn greet(name: Str) -> Str => name
}

effect Store<T> {
    fn keep(value: T) -> Str => value
}

handler Plain for Greeter {
    fn greet(name: Str) -> Str => name {
        return "hello ${name}"
    }
}

handler Formal for Greeter {
    fn greet(name: Str) -> Str => name {
        return "Good day, ${name}"
    }
}

handler Loud [inner: Greeter] for Greeter {
    fn greet(name: Str) -> Str => name {
        return "${inner.greet(name)}!"
    }
}

handler Counting [inner: Greeter] for Greeter {
    state {
        count: Int = 0
    }
    fn greet(name: Str) -> Str => name {
        count = count + 1
        return "${inner.greet(name)} (${count})"
    }
}

handler MemStore<T> for Store<T> {
    fn keep(value: T) -> Str => value {
        return "kept"
    }
}

handler Twice [inner: Store<Int>] for Store<Int> {
    fn keep(value: Int) -> Str => value {
        return "${inner.keep(value)} ${inner.keep(value)}"
    }
}

fn shout(name: Str) [Greeter, Console] -> None => name {
    println(greet(name))
}

fn main() [use] -> None {
    use StdConsole
    use Plain
    shout("a")
    use Formal
    shout("b")
    use Counting
    shout("c")
    if true {
        use Loud
        shout("d")
    }
    shout("e")
    use MemStore<Int>()
    use MemStore<Str>()
    println(keep(1))
    println(keep("x"))
    use Twice
    println(keep(2))
    println(keep("y"))
}
//= stdout
//= hello a
//= Good day, b
//= Good day, c (1)
//= Good day, d (2)!
//= Good day, e (3)
//= kept
//= kept
//= kept kept
//= kept
