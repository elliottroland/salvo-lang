// [handler-member-ns] A handler of several effects writes a method in an
// effect's namespace when two effects share a member name: each method
// answers its own effect, on both backends alike.

//--- same_name_same_parameters_different_results

effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

handler Both(base: Int) for A, B {
    state {
        closed: Int = 0
    }
    fn A.close(s: Int) -> Int {
        closed = closed + 1
        return s + base + closed
    }
    fn B.close(s: Int) -> Str {
        return "closed ${s} after ${closed}"
    }
}

fn shut(s: Int) [A, B] -> Str {
    let n = A.close(s)
    return "${n}, ${B.close(n)}"
}

fn main() [use] -> None {
    use StdConsole
    use Both(100)
    println(shut(1))
    println(shut(2))
    println(A.close(5))
}
//= stdout
//= 102, closed 102 after 1
//= 104, closed 104 after 2
//= 108

//--- same_name_different_parameters_and_a_flat_method

effect Fs {
    fn close(fd: Int) -> Int
    fn open(path: Int) -> Int
}

effect Net {
    fn close(label: Str) -> Str => label
    fn ping(n: Int) -> Int
}

handler Both() for Fs, Net {
    state {
        opened: Int = 0
        pings: Int = 0
    }
    fn Fs.close(fd: Int) -> Int {
        opened = opened - 1
        return fd
    }
    fn Net.close(label: Str) -> Str => label {
        return "net ${label}"
    }
    fn open(path: Int) -> Int {
        opened = opened + 1
        return path + opened
    }
    fn ping(n: Int) -> Int {
        pings = pings + n
        return pings
    }
}

fn main() [use] -> None {
    use StdConsole
    use Both()
    let h = Fs.open(5)
    println(h)
    println(Fs.close(h))
    println(Net.close("x"))
    println(Net.ping(3))
    println(Net.ping(4))
}
//= stdout
//= 6
//= 6
//= net x
//= 3
//= 7

//--- one_method_pinned_and_one_flat_method_for_identical_members

effect Left {
    fn tag(n: Int) -> Int
}

effect Right {
    fn tag(n: Int) -> Int
}

effect Both {
    fn both(n: Int) -> Int
}

handler Pair() for Left, Right {
    fn Left.tag(n: Int) -> Int {
        return n * 10
    }
    fn Right.tag(n: Int) -> Int {
        return n * 100
    }
}

handler Shared() for Left, Right {
    fn tag(n: Int) -> Int {
        return n + 1
    }
}

fn both() [Left, Right] -> Int {
    return Left.tag(2) + Right.tag(3)
}

fn main() [use] -> None {
    use StdConsole
    {
        use Pair()
        println(both())
    }
    {
        use Shared()
        println(both())
    }
}
//= stdout
//= 320
//= 7

//--- a_handler_value_handed_on_as_an_effect_value

effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

handler Both() for A, B {
    fn A.close(s: Int) -> Int {
        return s + 1
    }
    fn B.close(s: Int) -> Str {
        return "b${s}"
    }
}

fn report(caps: eff[A, B]) [use] -> Str => caps {
    use caps
    return "${A.close(1)} ${B.close(2)}"
}

fn main() [use] -> None {
    use StdConsole
    let caps = use Both()
    println(report(caps))
}
//= stdout
//= 2 b2
