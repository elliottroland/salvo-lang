// `_` written where a binding goes binds no name
//
// [var-discard] Each `_` binding evaluates its value exactly once, in order,
// and holds it as a named local would (each backend spells it with a name the
// compiler makes), so any number share a scope. A pick's right side still
// reads `_` as the placeholder [expr-placeholder].

//--- discards_run_in_order
struct Totals {
    apples: Int,
    pears: Int,
    plums: Int
}

effect Greet {
    fn greet(_: Int, name: Str) -> None
    => name
}

handler Hello(_: Int, _: Str) for Greet {
    fn greet(_: Int, name: Str) -> None {
        let _ = name
    }
}

iter fn ones(_: Str, _: Int) -> Emitted Int | Finished {
    state Ones {
        left: Int = 2
    }
    if left <= 0 {
        return finished()
    }
    left = left - 1
    return emitted(1)
}

fn noisy(n: Int) [Console] -> Int {
    println("eval ${n}")
    return n
}

fn record(log: Mut List<Str>, w: Str) [] -> Int => log, !w {
    log.add(w)
    return log.size()
}

fn second(_: Int, b: Str, _: Bool) [] -> Str => !b {
    return b
}

fn kind(x: Int | Str | Bool) [] -> Str {
    let _ = "outer"
    if x is Int _ {
        return "int"
    }
    when x {
        is Str _ { return "str" }
        is Bool _ { return "bool" }
    }
}

fn main() [use] -> None {
    use StdConsole
    use Hello(1, "h")
    greet(2, "g")
    let _ = noisy(1)
    let _ = noisy(2)
    let (_, b, _) = (noisy(3), noisy(4), noisy(5))
    println("b ${b}")
    let { apples: _, pears: _, plums } = Totals { apples: 1, pears: 2, plums: 3 }
    println("plums ${plums}")
    let log = Mut List<Str>()
    let _ = record(log, "a")
    let _ = record(log, "b")
    let _ = log
    println(log.join(","))
    for _ in List("x", "y") {
        println("loop")
    }
    for (_, n) in List(("p", 7), ("q", 8)) {
        println("n ${n}")
    }
    let counted = 0
    for _ in ones("s", 3) {
        counted = counted + 1
    }
    println("ones ${counted}")
    let lens = List("ab", "c").map((_) -> 1)
    println("lens ${lens.size()} ${lens.get(0) ?: 0}")
    let pick: (Int, Int) -> Int = (_, k) -> k
    println("pick ${pick(1, 2)}")
    println(second(1, "second", true))
    println(kind(1 ::))
    println(kind("s" ::))
    println(kind(true ::))
    let m: Int? = 4
    let _ = "outer"
    println((m ?> to_str(_)) ?: "none")
    println(5 |> to_str(_))
}

type AnyIntStrBool = Int | Str | Bool
//= stdout
//= eval 1
//= eval 2
//= eval 3
//= eval 4
//= eval 5
//= b 4
//= plums 3
//= a,b
//= loop
//= loop
//= n 7
//= n 8
//= ones 2
//= lens 2 1
//= pick 2
//= second
//= int
//= str
//= bool
//= 4
//= 5
