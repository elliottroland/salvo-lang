// [kt-union-bridge] [union-bridge] Where a named union meets another spelling of the same
// arms, every arm lands in the arm of its own tag, even when the payloads are one type and
// the orders differ: the arms' Kotlin types alone cannot tell them apart.

//--- reordered_tags_of_one_payload_keep_their_arms
type A = View Str | Owned Str
type B = Owned Str | View Str

fn f(x: A) -> B => !x {
    return x ::
}

fn show(b: B) -> Str {
    return when b {
        is View { "view ${b}" }
        is Owned { "owned ${b}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let v: A = View "v"
    let o: A = Owned "o"
    println(show(f(v)))
    println(show(f(o)))
}
//= stdout
//= view v
//= owned o

//--- a_namespaced_union_of_one_payload_keeps_its_arms
// `Ns.B` is declared in a namespace, so Kotlin keeps it positional: the sealed `A` meets it by tag.
type A = One Str | Two Str | N Int

namespace Ns {
    export type B = Two Str | One Str | N Int
}

fn f(x: A) -> Ns.B => !x {
    return x ::
}

fn show(b: Ns.B) -> Str {
    return when b {
        is One { "one ${b}" }
        is Two { "two ${b}" }
        is N { "n ${b}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let one: A = One "a"
    let two: A = Two "b"
    println(show(f(one)))
    println(show(f(two)))
    println(show(f(N 3)))
}
//= stdout
//= one a
//= two b
//= n 3

//--- a_tagged_subset_widens_to_its_ceiling
type Verdict = Good Int | Bad Str | Unsure Bool

fn up(v: Good Int | Bad Str) -> Verdict => !v {
    return v ::
}

fn name(v: Verdict) -> Str {
    return when v {
        is Good { "good ${v}" }
        is Bad { "bad ${v}" }
        is Unsure { "unsure ${v}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Good Int | Bad Str = Bad "b"
    let g: Good Int | Bad Str = Good 1
    println(name(up(a)))
    println(name(up(g)))
}
//= stdout
//= bad b
//= good 1

//--- a_join_enters_a_reordered_root_union_by_arm
type Text(l) = Owned Str | View (Str in l)

fn label(n: Int) -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, i: Int) -> Text(xs) {
    return get(xs, i) ?: label(i)
}

fn show(t: Text(?l)) -> Str {
    return when t {
        is View { "view ${t}" }
        is Owned { "owned ${t}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "bc")
    println(show(pick(xs, 1)))
    println(show(pick(xs, 5)))
    let both: Text(xs) = if size(xs) > 1 { get(xs, 0) ?: unreachable!() } else { label(0) }
    println(show(both))
}
//= stdout
//= view bc
//= owned #5
//= view a

//--- a_borrowed_entry_copied_into_a_map
// [kt-union-class] A map entry's union value, read through the borrowed entry and copied
// into another map: the same union's object, no re-wrap.
type Cell = Num Int | Word Str | Gap Str

fn main() [use] -> None {
    use StdConsole()
    let a: Cell = Num 1
    let b: Cell = Word "w"
    let src = Map(("a", a), ("b", b))
    let out: Mut Map<Str, Cell> = Mut Map()
    for { key, value } in src {
        put(out, copy(key), copy(value))
    }
    let v = get(out, "b")
    if v is None {
        return None
    }
    let c: Cell = copy(v)
    when c {
        is Num { println("num ${c}") }
        is Word { println("word ${c}") }
        is Gap { println("gap ${c}") }
    }
}
//= stdout
//= word w
