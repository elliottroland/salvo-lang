// [proj-type-var] [proj-root-slot] A generic over `List<T in ?root>`
// takes lists of projections: read-only ones, and places, whose writes
// reach the root; an owned list binds the slot to `None`.

//--- a_generic_over_read_only_projections
fn names<T>(xs: List<T in ?root>, ?to_str: (T) -> Str) -> Str => xs {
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

fn names<T>(xs: List<T in ?root>, ?to_str: (T) -> Str) -> Str => xs {
    let out = Mut Str()
    for x in xs {
        append(out, to_str(x))
        append(out, ";")
    }
    return out
}

fn heal_all(ps: List<Mut Player in ?root>) -> None {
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

fn each_mut<T>(xs: Mut List<T in ?root>, f: (x: Mut T) -> None) -> None => xs: Mut {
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

// [fn-callback-as-is] [rs-generic-proj] A bare `(x: T)` callback is handed
// `T` as it is: over a list of places, a position, which a lambda, a named
// fn taking `Mut Player` and std's `count` all write through to the root
// (on Rust each position resolves against its root mutably).
//--- a_bare_callback_writes_through_places
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 3 }, Mut Player { hp: 7 }, Mut Player { hp: 12 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    each(hurt, (p) -> { p.hp = 10 })
    let low = filter(squad, (p) -> p.hp < 9)
    each(low, bump)
    let n = count(low, (p) -> {
        p.hp = p.hp + 1
        return p.hp > 107
    })
    println("${n}")
    for p in squad {
        println("${p.hp}")
    }
}
//= stdout
//= 1
//= 10
//= 108
//= 12

// [fn-callback-as-is] A signature writing the list's slot apart from the
// callback's `T` (`List<T in ?root>` beside `(x: T)`) hands it the element
// itself, not a copy: a write through it reaches `squad`. Kotlin only: on
// Rust the element is lent `&` (`rs-callback-as-is:owned-element`).
//--- a_bare_callback_written_apart_writes_the_element
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

fn each_apart<T>(xs: List<T in ?root>, f: (x: T) -> None) -> None => xs {
    for x in xs {
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 3 }, Mut Player { hp: 7 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    each_apart(hurt, (p) -> { p.hp = 10 })
    for p in squad {
        println("${p.hp}")
    }
}
//= stdout
//= 10
//= 7

// [fn-callback-as-is] Over a list of `Mut` elements a bare `(x: T)` callback
// is handed the element itself, which it may write: a `Mut` value stays
// writable inside a read-only list. Kotlin only: on Rust the generic
// function walks the list read-only (`rs-callback-as-is:owned-element`).
//--- a_bare_callback_writes_mut_elements
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn heal_all(squad: List<Mut Player>) -> None {
    each(squad, (p) -> { p.hp = 9 })
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 3 }, Mut Player { hp: 7 })
    heal_all(squad)
    each(squad, bump)
    let n = count(squad, (p) -> {
        p.hp = p.hp + 1
        return true
    })
    println("${n}")
    for p in squad {
        println("${p.hp}")
    }
}
//= stdout
//= 2
//= 110
//= 110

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

fn total<T>(list: List<T in ?root>, f: (x: T) -> Int) -> Int => list {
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
// element off `hurt` leaves it standing. Kotlin only: on Rust `p` is read
// after a change to `hurt`, a root it was taken from, and only a pick's
// local is held as positions there (`rs-proj-position:unsupported`).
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
