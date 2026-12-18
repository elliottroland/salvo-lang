// [iter-option] Iterators answer `T?` at run time on both backends: a loop ends at the outer
// `None` only, so a `None` element of a `List<Int?>` (an `Int??` step) is an element; the
// position a loop reached stays with a named iterator; std's adaptors pass the optional
// through; and an `iter fn` declared `-> Int?` yields optionals.

//--- an_iterator_over_optionals_does_not_stop_at_a_none_element
struct Countdown : Next<self, Int> canbe Mut {
    at: Int
}

fn next(c: Mut Countdown) [] -> Int? => c: Mut {
    if c.at <= 0 {
        return None
    }
    c.at = c.at - 1
    return c.at + 1
}

iter fn maybes(n: Int) -> Int? {
    state Maybes {
        at: Int = 0
    }
    if at >= n {
        return None
    }
    at = at + 1
    if at == 2 {
        return Some None
    }
    return Some(Some at)
}

iter fn halving(start: Int) -> Int {
    state Halving {
        at: Int = start
    }
    if at <= 0 {
        return None
    }
    let now = copy(at)
    at = at / 2
    return now
}

fn show(x: Int?) [] -> Str => x {
    if x is Int x_int {
        return "${x_int}"
    }
    return "none"
}

fn take_two(c: Mut Countdown) [] -> Int => c: Mut {
    let sum = 0
    let seen = 0
    for n in c {
        sum = sum + n
        seen = seen + 1
        if seen == 2 {
            break
        }
    }
    return sum
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List<Int?>(1, None, 3)
    let line = Mut Str()
    for x in iter(xs) {
        append(line, "${show(copy(x))},")
    }
    println("iter: ${line}")
    let line2 = Mut Str()
    for x in xs {
        append(line2, "${show(copy(x))},")
    }
    println("native: ${line2}")
    println("count: ${count(iter(xs))}")
    let line3 = Mut Str()
    for x in maybes(4) {
        append(line3, "${show(x)},")
    }
    println("iter fn: ${line3}")
    let ms = maybes(3)
    let m = mapping(ms, (v) -> show(v))
    let mapped = Mut Str()
    for t in m {
        append(mapped, "${t},")
    }
    println("mapped: ${mapped}")
    let c = Mut Countdown { at: 5 }
    println("first two: ${take_two(c)}")
    let rest = Mut Str()
    for n in c {
        append(rest, "${n},")
    }
    println("rest: ${rest}")
    let h = Mut Str()
    for n in taking(halving(40), 3) {
        append(h, "${n},")
    }
    println("halving: ${h}")
}
//= stdout
//= iter: 1,none,3,
//= native: 1,none,3,
//= count: 3
//= iter fn: 1,none,3,4,
//= mapped: 1,none,3,
//= first two: 9
//= rest: 3,2,1,
//= halving: 40,20,10,

//--- an_iterator_over_a_union_binds_the_whole_union
// A step answering `Result<Str, Str>?` hands out the whole `Result` each turn, both arms.
struct Reader canbe Mut {
    at: Int
}

fn next(r: Mut Reader) -> (Result<Str, Str>)? => r: Mut {
    r.at = r.at + 1
    if r.at > 3 {
        return None
    }
    if r.at == 2 {
        let bad: Result<Str, Str> = Err("bad")
        return bad
    }
    let good: Result<Str, Str> = Ok("good")
    return good
}

fn main() [use] {
    use StdConsole()
    let rd = Mut Reader { at: 0 }
    for o in rd {
        when o {
            is Ok o_ok { println("ok ${o_ok}") }
            is Err o_err { println("err ${o_err}") }
        }
    }
}
//= stdout
//= ok good
//= err bad
//= ok good
