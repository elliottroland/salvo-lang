// Results that hold borrows and name their roots on nested positions
// [proj-infer] [proj-anywhere].

//--- a_zip_of_two_lists_reads_both
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(T in xs, U in ys)> {
    let out: Mut List<(T in xs, U in ys)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let Some y_some = y
        let pair: (T in xs, U in ys) = (x, y_some)
        add(out, pair)
        i = i + 1
    }
    return out
}

fn keep_long(words: List<Str>, limits: List<Int>) -> Mut List<Str in words> {
    return filter(words, (w) -> size(w) > size(limits))
}

fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo", "cy")
    let ages = List(36, 41)
    for p in zip(names, ages) {
        println("${p.0} ${p.1}")
    }
    let limits = Mut List(1)
    let long = keep_long(names, limits)
    add(limits, 2)
    println(size(long))
    for w in long {
        println(w)
    }
}
//= stdout
//= ada 36
//= bo 41
//= 3
//= ada
//= bo
//= cy

//--- filter_then_write_through_every_element
// [proj-type-arg] `filter` over a list of `Mut` elements answers writable
// projections: a write through each writes the list's own element, and
// the siblings stay usable after every write.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "Ada", hp: 3 }, Mut Player { name: "Bo", hp: 7 }, Mut Player { name: "Cy", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 6)
    println(size(hurt))
    for p in hurt {
        p.hp = p.hp + 10
    }
    for p in hurt {
        println("${p.name} ${p.hp}")
    }
    for p in squad {
        println("${p.name} ${p.hp}")
    }
}
//= stdout
//= 2
//= Ada 13
//= Cy 11
//= Ada 13
//= Bo 7
//= Cy 11

//--- a_pick_is_written_through
// [place] A pick that never falls back is a place: std's `get` and a
// container of the program's own alike.
struct Player canbe Mut { name: Str, hp: Int }

struct Bag<T> canbe Mut { items: Mut Array<T>, len: Int }

fn size<T>(bag: Bag<T>) -> Int {
    return bag.len
}

fn get<T>(bag: Bag<T>, i: Int) -> (T in bag)? {
    if i is Idx(bag) { return bag.items[i] }
    return None
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "Ada", hp: 10 }, Mut Player { name: "Bo", hp: 7 })
    (get(squad, 0) ?: unreachable!()).hp = 5
    (get(squad, 1) ?: unreachable!()).hp += 2
    println((get(squad, 0) ?: unreachable!()).hp)
    println((get(squad, 1) ?: unreachable!()).hp)
    let bag = Mut Bag { items: array_of(Mut Player { name: "Cy", hp: 1 }), len: 1 }
    (get(bag, 0) ?: unreachable!()).hp = 4
    println((get(bag, 0) ?: unreachable!()).hp)
}
//= stdout
//= 5
//= 9
//= 4

//--- a_position_list_element_is_passed_on
// [rs-pos-list] An element of a list of positions, bound by `for`, is a
// handle into the root and may be lent to a fn; `size` measures the list.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None {
    p.hp = 50
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "Ada", hp: 3 }, Mut Player { name: "Bo", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(size(hurt))
    for p in hurt { heal(p) }
    println((get(squad, 0) ?: unreachable!()).hp)
    println((get(squad, 1) ?: unreachable!()).hp)
}
//= stdout
//= 1
//= 50
//= 9

//--- an_element_taken_from_a_position_list_by_get
// [rs-pos-list] `get(hurt, i)` answers the position at `i`, a handle into
// the root (`squad[hurt[i]]` on Rust), written through and read again.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let second = get(hurt, 1) ?: unreachable!()
    second.hp = 20
    let first = get(hurt, 0) ?: unreachable!()
    println(first.hp)
    println(get(hurt, 2)?.hp ?: -1)
    for p in squad { println(p.hp) }
}
//= stdout
//= 3
//= -1
//= 3
//= 9
//= 20

//--- a_zip_and_a_pair_read_after_a_change_to_one_root
// [fate-position] [rs-proj-partial] A change to one root leaves the
// positions and fields that answer to the other readable: the `.0` of a
// pair `zip` made, what was read out of it, a pair walked while the other
// root grows, and a `Pair`'s `first`. On Rust each is held as positions in
// its roots.
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(T in xs, U in ys)> {
    let out: Mut List<(T in xs, U in ys)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let Some y_some = y
        let pair: (T in xs, U in ys) = (x, y_some)
        add(out, pair)
        i = i + 1
    }
    return out
}

struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    let pairs = zip(names, tags)
    let first = get(pairs, 1) ?: unreachable!()
    let name = first.0
    add(tags, "z")
    println(first.0)
    println(name)
    for p in zip(names, tags) {
        add(tags, "w")
        println(p.0)
    }
    let p = pair_up(names, tags)
    add(tags, "v")
    println(p.first)
    println(size(tags))
}
//= stdout
//= bo
//= bo
//= ada
//= bo
//= ada
//= 6

//--- a_pair_anchored_by_both_its_roots
// [proj-anchor] A parameter anchored by two struct roots takes a pair into
// the very arrays passed beside it.
struct Pair<T, U>(a, b) {
    first: Mut Array<T> in a,
    second: Mut Array<U> in b
}

fn sort_both(xs: Mut Array<Int>, ys: Mut Array<Int>, p: Pair<Int, Int>(xs, ys)) -> None {
    sort(p.first)
    sort(p.second)
}

fn main() [use] {
    use StdConsole()
    let xs = array_of(3, 1, 2)
    let ys = array_of(9, 7, 8)
    let p = Pair { first: xs[0..3], second: ys[0..3] }
    sort_both(xs, ys, p)
    println("${xs[0]} ${xs[2]} ${ys[0]} ${ys[2]}")
}
//= stdout
//= 1 3 7 9

//--- get_and_size_over_a_list_of_places_index_it
// [rs-pos-list] [platform-proj] [proj-type-arg-param] `get` and `size` over
// a list of places are the platform ones, O(1): `get` answers a writable
// place in the root, `None` out of range; an `Idx`-proven index answers the
// place itself; `first` and `last` are `get` at the ends.
struct Player canbe Mut { name: Str, hp: Int }

fn heal_second(squad: List<Mut Player>) -> None {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let p = get(hurt, 1) ?: return
    p.hp = 10
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 3 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 1 }, Mut Player { name: "d", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(size(hurt))
    let second = get(hurt, 1) ?: unreachable!()
    second.hp = 20
    println(get(hurt, 1)?.hp ?: -1)
    println(get(hurt, 3)?.hp ?: -1)
    println(get(hurt, -1)?.hp ?: -1)
    let i = 2
    if i is Idx(hurt) {
        let p = get(hurt, i)
        p.hp = 30
    }
    let l = last(hurt) ?: unreachable!()
    l.hp = l.hp + 1
    println(l.hp)
    println((first(hurt) ?: unreachable!()).name)
    heal_second(squad)
    for p in squad { println(p.hp) }
}
//= stdout
//= 3
//= 20
//= -1
//= -1
//= 31
//= a
//= 3
//= 9
//= 20
//= 31
