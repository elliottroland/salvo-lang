// [proj-root-slot] Root slots in the checker's types, run: a slot binds the
// roots its arguments are in, a type variable the element, and a slot
// against a mixed union binds arm by arm, so what a call collects or takes
// out keeps each value's kind.

//--- a_map_collects_projections
// The Rust backend refuses this (`rs-pos-list:unsupported`, Rust emit data
// handles/position_lists.sv): the callback answers a projection of an
// element of a list of positions. Owned by WP-S (std's `map` unslotted).
// BACKENDS: kotlin
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let views = map(hurt, (p) -> p)
    for v in views {
        println(v.name)
    }
    println(size(views))
}
//= stdout
//= ann
//= 1

//--- a_list_of_mixed_values_is_taken_from_arm_by_arm
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 0) ?: unreachable!())
    add(ms, label(3))
    let first = remove_first(ms)
    when first {
        is None { println("none") }
        is proj Str { println("view ${first}") }
        is Str { println("own ${first}") }
    }
    println(size(ms))
}
//= stdout
//= view a
//= 1

//--- a_map_collects_mixed_values_arm_by_arm
// [proj-root-slot] A list of mixed values mapped: the slot is bound arm by
// arm, on both backends.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 0) ?: unreachable!())
    add(ms, label(3))
    let both = map(ms, (v) -> v)
    for v in both {
        if v is Str { println("own ${v}") } else { println("view ${v}") }
    }
}
//= stdout
//= view a
//= own #3

//--- a_copy_of_a_mixed_value_is_one_owned_value
// [proj-mixed] Each arm of `proj(xs) Str | Str` copies into the one `Str`.
fn show(xs: List<Str>, w: Str, i: Int) [Console] -> None {
    let m = get(xs, i) ?: w
    let c: Str = copy(m)
    println(c)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    show(xs, "w", 0)
    show(xs, "w", 5)
}
//= stdout
//= a
//= w

//--- a_written_root_override_restates_the_slot
// [proj-root-slot] `root = squad` binds the slot the arguments bind.
struct Player canbe Mut { name: Str, hp: Int }

fn total<T>(list: List<proj(?root) T>, f: (x: T) -> Int) -> Int {
    let sum = 0
    for x in list { sum = sum + f(x) }
    return sum
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(total(hurt, (q) -> q.hp, root = squad))
}
//= stdout
//= 3

//--- a_pick_with_its_natural_body_answers_its_arguments_places
// [proj-root-slot] [rs-slot-root] `pick` written as it reads returns its
// parameters: a pick across two containers is read (on Rust, `T` the
// borrow), one within a container written through (`T` the position).
// [rs-pick-handle] The elements are taken with `?:`, handles as ones taken
// with `get` and tested with `is` are.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
    if first {
        return a
    }
    return b
}

fn read(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> Int => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return 0
    let q = get(other, 0) ?: return 0
    let w = pick(p, q, c)
    let a = w.hp
    let n = size(squad)
    return a + n + w.hp
}

fn write(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let p = get(squad, 0) ?: return
    let q = get(squad, 1) ?: return
    let w = pick(p, q, c)
    w.hp = 9
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 })
    let other = Mut List(Mut Player { name: "c", hp: 7 })
    println(read(squad, other, false))
    write(squad, false)
    println((get(squad, 1) ?: unreachable!()).hp)
}
//= stdout
//= 16
//= 9

//--- two_lists_of_positions_in_two_roots_are_written_through
// [rs-slot-root] Two list slots, each bound to positions in its own root:
// the writes land in both containers.
struct Player canbe Mut { name: Str, hp: Int }

fn zip_heal<T, U>(xs: Mut List<proj(?a) T>, ys: Mut List<proj(?b) U>, f: (x: Mut T, y: Mut U) -> None) -> None {
    for i in range(0, size(xs)) {
        let x = get(xs, i) ?: return
        let y = get(ys, i) ?: return
        f(x, y)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 }, Mut Player { name: "cy", hp: 2 })
    let team = Mut List(Mut Player { name: "di", hp: 3 }, Mut Player { name: "ed", hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let tired = filter(team, (p) -> p.hp < 5)
    zip_heal(hurt, tired, (a, b) -> {
        a.hp = a.hp + 10
        b.hp = b.hp + 20
    })
    for p in squad { println("${p.name} ${p.hp}") }
    for p in team { println("${p.name} ${p.hp}") }
}
//= stdout
//= ada 11
//= bo 9
//= cy 12
//= di 23
//= ed 21

//--- a_bare_t_beside_a_read_only_slot_takes_the_borrow
// [rs-slot-root] A slot at a top-level lent parameter with a bare `T` and a
// callback beside it, read only: on Rust `T` is the borrow, the bare
// argument lent as it, no root.
struct Player canbe Mut { name: Str, hp: Int }

fn hp_or<T>(a: proj(?r) T?, d: T, f: (x: T) -> Int) -> Int {
    if a is None {
        return f(d)
    }
    return f(a)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    println(hp_or(get(squad, 1), Mut Player { name: "d", hp: 5 }, (p) -> p.hp))
    println(hp_or(get(squad, 7), Mut Player { name: "d", hp: 5 }, (p) -> p.hp))
}
//= stdout
//= 9
//= 5

//--- a_type_written_without_roots_takes_them_from_its_first_write
// [proj-first-write] [proj-root-none] A list written `Mut List<proj Str>()`
// is in the roots of what is first added to it; a struct literal over Copy
// scalars or a string literal holds no place, and neither does a spread of
// one.
struct Pair<A, B>(a, b) { first: proj(a) A, second: proj(b) B }
struct Cursor(s) { str: proj(s) Str, pos: Int }

fn main() [use] {
    use StdConsole()
    let xs = List("ada", "bo")
    let us = Mut List<proj Str>()
    add(us, get(xs, 1) ?: unreachable!())
    add(us, get(xs, 0) ?: unreachable!())
    for u in us {
        println(u)
    }
    let p = Pair { first: 3, second: 4 }
    println(p.first + p.second)
    let d = Cursor { str: "abc", pos: 1 }
    println(d.str)
    let e = Cursor { ...d, pos: 2 }
    println("${e.str} ${e.pos}")
}
//= stdout
//= bo
//= ada
//= 7
//= abc
//= abc 2
