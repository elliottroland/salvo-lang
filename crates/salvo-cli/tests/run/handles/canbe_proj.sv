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
// BACKENDS: kotlin
// A list of places passed to a generic: Rust refuses it until it passes a
// list of positions with its root (`rs-pos-list:unsupported`).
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
