// [proj-type-var] [proj-root-slot] A generic over `List<proj(?root) T>`
// takes lists of projections: read-only ones, and places, whose writes
// reach the root; an owned list binds the slot to `None`.

//--- a_generic_over_read_only_projections
fn names<T>(xs: List<proj(?root) T>, ?to_str: (T) -> Str) -> Str => xs {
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

fn names<T>(xs: List<proj(?root) T>, ?to_str: (T) -> Str) -> Str => xs {
    let out = Mut Str()
    for x in xs {
        append(out, to_str(x))
        append(out, ";")
    }
    return out
}

fn heal_all(ps: List<proj(?root) Mut Player>) -> None {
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
// [proj-type-arg] [proj-type-var] The one `filter`: over owned values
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

// [proj-generic-lend] [rs-canbe-proj] A `(x: Mut T)` callback takes a
// writing lambda where `T` is a place (on Rust each position resolves
// against its root mutably) and where `T` is a `Mut` element type.
//--- a_writing_lambda_at_a_mut_callback
struct Player canbe Mut { hp: Int }

fn each_mut<T>(xs: Mut List<proj(?root) T>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 5 })
    let hurt = filter(squad, (p) -> p.hp < 3)
    each_mut(hurt, (p) -> { p.hp = 9 })
    each_mut(squad, (p) -> { p.hp = p.hp + 1 })
    for p in squad {
        println("${p.hp}")
    }
}
//= stdout
//= 10
//= 6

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

//--- a_root_slot_bound_to_a_root_and_to_none
// [proj-root-slot] One signature, two calls: `hurt` binds the slot to
// `squad`, `names` to `None`.
struct Player canbe Mut { hp: Int }

fn total<T>(list: List<proj(?root) T>, f: (x: T) -> Int) -> Int => list {
    let n = 0
    for x in list {
        n = n + f(x)
    }
    return n
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 }, Mut Player { hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 2)
    println(total(hurt, (p) -> p.hp))
    let names = List("a", "bb")
    println(total(names, (s) -> size(s)))
    let p = get(hurt, 0) ?: return
    p.hp = 7
    println(total(squad, (q) -> q.hp))
}
//= stdout
//= 2
//= 3
//= 10

//--- a_collapsed_element_survives_a_change_to_its_list
// [proj-chain] `get(hurt, 0)` is a projection into `squad`, so taking an
// element off `hurt` leaves it standing. Kotlin only: Rust refuses a list
// of places given to `remove_first` (`rs-pos-list:host`: the host answers
// one of the positions it holds, outside a list; ROADMAP §0ce "P6 left").
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 }, Mut Player { hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 2)
    let p = get(hurt, 0) ?: return
    let _gone = remove_first(hurt)
    p.hp = 7
    println(size(hurt))
    println(get(squad, 0)?.hp ?: 0)
}
//= stdout
//= 1
//= 7
