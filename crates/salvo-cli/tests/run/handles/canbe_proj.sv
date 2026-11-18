// [generic-canbe-proj] A generic that says `canbe proj` takes lists of
// projections: read-only ones, and places, whose writes reach the root.

//--- a_generic_over_read_only_projections
fn names<T canbe proj>(xs: List<T>, ?to_str: (T) -> Str) -> Str => xs {
    let out = Mut Str()
    for x in xs {
        append(out, to_str(x))
        append(out, ";")
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let words = Mut List("a", "bbbb", "cc", "dddd")
    let long = filter(words, (w) -> size(w) > 3)
    println(names(long))
    // `filter` over a filtered list: views of the same words.
    let again = filter(long, (w) -> w != "bbbb")
    println(names(again))
    println(size(again))
}
//= stdout
//= bbbb;dddd;
//= dddd;
//= 1

//--- a_generic_over_places
// [rs-canbe-proj] [rs-pos-list] A list of places passed to a generic, and to
// a list-of-places parameter: on Rust the positions travel with their root.
struct Player canbe Mut { name: Str, hp: Int }

fn names<T canbe proj>(xs: List<T>, ?to_str: (T) -> Str) -> Str => xs {
    let out = Mut Str()
    for x in xs {
        append(out, to_str(x))
        append(out, ";")
    }
    return out
}

fn heal_all(ps: List<proj Mut Player>) -> None {
    for p in ps {
        p.hp = 10
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(names(hurt, to_str = (p) -> "${p.name}"))
    heal_all(hurt)
    for p in squad {
        println(p.hp)
    }
}
//= stdout
//= a;c;
//= 10
//= 9
//= 10

//--- one_filter_over_every_kind_of_list
// [proj-type-arg] [generic-canbe-proj] The one `filter`: over owned values
// it answers borrows, over `Mut` elements places, and over a list of places
// the same places, in the same root.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    for p in hurt {
        p.hp = p.hp + 10
    }
    let worst = filter(hurt, (p) -> p.hp > 12)
    for p in worst {
        p.hp = 100
    }
    println(size(worst))
    for p in squad {
        println("${p.name} ${p.hp}")
    }
    let words = Mut List("a", "bbbb", "cc", "dddd")
    let long = filter(words, (w) -> size(w) > 3)
    let longer = filter(long, (w) -> w != "bbbb")
    for w in longer {
        println(w)
    }
    let nums = List(1, 5, 2)
    println(size(filter(nums, (n) -> n > 1)))
}
//= stdout
//= 1
//= a 100
//= b 9
//= c 11
//= dddd
//= 2

// [rs-canbe-proj] A lambda that writes through its parameter, given to a
// callback over a bare `T` at a list of places (`T` is itself a place):
// Kotlin runs it; Rust refuses it (`rs-canbe-proj:unsupported`, the emit
// data's), since the one shape hands the callback the element read-only.
//--- a_writing_lambda_at_a_bare_callback_over_places
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

fn each<T canbe proj>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 5 })
    let hurt = filter(squad, (p) -> p.hp < 3)
    each(hurt, (p) -> { p.hp = 9 })
    for p in squad {
        println("${p.hp}")
    }
}
//= stdout
//= 9
//= 5

// [rs-canbe-proj] `enumerate` and `contains` over a list of places: on Rust
// the pairs hold positions resolved at the list's root, and `contains` is
// given the element's position in that root.
//--- enumerate_and_contains_over_places
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 5 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 3)
    for e in enumerate(hurt) {
        println("${e.index} ${e.elem.name} ${e.elem.hp}")
    }
    for e in enumerate_rev(hurt) {
        println("${e.index} ${e.elem.name}")
    }
    let b = get(squad, 1) ?: unreachable!()
    println("${contains(hurt, b, eq = (x, y) -> x.name == y.name)}")
    let c = get(squad, 2) ?: unreachable!()
    println("${contains(hurt, c, eq = (x, y) -> x.name == y.name)}")
}
//= stdout
//= 0 a 1
//= 1 c 2
//= 1 c
//= 0 a
//= false
//= true
