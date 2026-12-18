// [proj-mixed] [rs-proj-held] A writable projection whose roots hold `None`
// (`Mut Player in (squad | None)`): a write lands where the value lives, in
// the container on the path that borrowed and in the binding's own value on
// the path that owned. On Rust it is a `crate::seq::Held`, a position
// re-resolved at each use or a value of its own; Kotlin needs nothing.

//--- a_local_writes_through_each_path_and_reads_the_write_back
struct Player canbe Mut { hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let a = get(squad, 0) ?: Mut Player { hp: 50 }
    a.hp = 10
    println(a.hp)
    let b = get(squad, 7) ?: Mut Player { hp: 50 }
    b.hp = 11
    println(b.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 10
//= 11
//= 10
//= 2

//--- a_join_of_branches_is_written_through_and_lent
// A join of an `if`, given whole to a writing and a reading fn, and a pick
// no local holds, lent for the call.
struct Player canbe Mut { hp: Int }

fn heal(p: Mut Player) [] -> None => p: Mut {
    p.hp = p.hp + 100
}

fn show(p: Player) [] -> Int {
    return p.hp
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let c = size(squad) > 1
    let j = if c { get(squad, 1) ?: unreachable!() } else { Mut Player { hp: 0 } }
    heal(j)
    println(show(j))
    let k = if !c { get(squad, 1) ?: unreachable!() } else { Mut Player { hp: 0 } }
    heal(k)
    println(show(k))
    heal(get(squad, 0) ?: Mut Player { hp: 9 })
    heal(get(squad, 8) ?: Mut Player { hp: 9 })
    println(show(get(squad, 8) ?: Mut Player { hp: 9 }))
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 102
//= 100
//= 9
//= 101
//= 102

//--- a_function_answers_a_place_or_a_value_of_its_own
// A locator declared `-> Mut Player in (squad | None)`, its answer held
// under a second name and written; a local of its own a join named is the
// answer's own value, the fn leaving.
struct Player canbe Mut { hp: Int }

fn pick(squad: Mut List<Mut Player>, i: Int) [] -> Mut Player in (squad | None) => squad: Mut {
    let fallback = Mut Player { hp: 100 }
    let p = get(squad, i) ?: fallback
    return p
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let a = pick(squad, 0)
    let b = a
    b.hp = b.hp + 10
    println(b.hp)
    let c = pick(squad, 4)
    c.hp = c.hp + 1
    println(c.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 11
//= 101
//= 11
//= 2

//--- a_slot_parameter_writes_through_each_path
struct Player canbe Mut { hp: Int }

fn bump(p: Mut Player in (?r | None)) [] -> None => p: Mut {
    p.hp = p.hp + 1
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let a = get(squad, 0) ?: Mut Player { hp: 50 }
    bump(a)
    println(a.hp)
    let b = get(squad, 9) ?: Mut Player { hp: 50 }
    bump(b)
    println(b.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 2
//= 51
//= 2
//= 2

//--- a_struct_field_writes_through_each_path
// BACKENDS: kotlin
// Rust holds one only in a local or a fn's answer (`rs-proj-held:shape`: a
// struct's root slot names no container type for the position).
struct Player canbe Mut { hp: Int }

struct Slot(r) canbe Mut {
    at: Mut Player in (r | None)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let s = Mut Slot { at: get(squad, 0) ?: Mut Player { hp: 9 } }
    s.at.hp = 4
    println(s.at.hp)
    let t = Mut Slot { at: get(squad, 5) ?: Mut Player { hp: 9 } }
    t.at.hp = 6
    println(t.at.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 4
//= 6
//= 4
//= 2

//--- a_list_element_writes_through_each_path
// BACKENDS: kotlin
// Rust renders no list of writable projections built by `add` yet (ROADMAP).
struct Player canbe Mut { hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let held: Mut List<Mut Player in (squad | None)> = Mut List()
    add(held, get(squad, 0) ?: Mut Player { hp: 9 })
    add(held, get(squad, 7) ?: Mut Player { hp: 8 })
    let h = get(held, 0) ?: unreachable!()
    h.hp = 40
    let k = get(held, 1) ?: unreachable!()
    k.hp = 80
    for x in held {
        println(x.hp)
    }
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 40
//= 80
//= 40
//= 2

//--- a_named_value_in_a_join_is_written_where_it_lives
// [proj-mixed] A join naming a value is a projection into the container or
// that value (`Mut Player in (squad | o)`): a write lands in `o` when the
// default was taken, at a local, a call's argument, a slot parameter and a
// field path; `o` stays usable.
struct Player canbe Mut { hp: Int }

struct Team canbe Mut { p: Mut Player }

fn heal(p: Mut Player) [] -> None => p: Mut {
    p.hp = p.hp + 100
}

fn bump(p: Mut Player in (?r | None)) [] -> None => p: Mut {
    p.hp = p.hp + 1
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let o = Mut Player { hp: 7 }
    let u = get(squad, 9) ?: o
    heal(u)
    println(o.hp)
    u.hp = u.hp + 1
    println(o.hp)
    heal(get(squad, 9) ?: o)
    println(o.hp)
    heal(get(squad, 0) ?: o)
    println(o.hp)
    bump(get(squad, 9) ?: o)
    println(o.hp)
    let t = Mut Team { p: Mut Player { hp: 3 } }
    let w = get(squad, 9) ?: t.p
    w.hp = 30
    println(t.p.hp)
    let c = size(squad) > 5
    let j = if c { get(squad, 1) ?: unreachable!() } else { o }
    j.hp = 0
    println(o.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 107
//= 108
//= 208
//= 208
//= 209
//= 30
//= 0
//= 101
//= 2

//--- a_named_value_in_a_join_held_in_a_struct_field
// BACKENDS: kotlin
// Rust holds one only in a local or a fn's answer (`rs-proj-held:shape`).
struct Player canbe Mut { hp: Int }

struct Slot(r) canbe Mut {
    at: Mut Player in (r | None)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let o = Mut Player { hp: 7 }
    let s = Mut Slot { at: get(squad, 9) ?: o }
    s.at.hp = 70
    println(o.hp)
    let r = Mut Slot { at: get(squad, 0) ?: o }
    r.at.hp = 10
    println(o.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 70
//= 70
//= 10

//--- a_join_naming_a_local_is_answered_owning_it
// A fn whose result may own its value answers a join naming a local of its
// own, returned whole or through a local: the local is the answer's own
// value, the fn leaving.
struct Player canbe Mut { hp: Int }

fn pick(squad: Mut List<Mut Player>, i: Int) [] -> Mut Player in (squad | None) => squad: Mut {
    let fallback = Mut Player { hp: 100 }
    return get(squad, i) ?: fallback
}

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn text(xs: List<Str>, i: Int) [] -> Str in (xs | None) => xs {
    let d = label(i)
    return get(xs, i) ?: d
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let a = pick(squad, 0)
    a.hp = a.hp + 1
    let c = pick(squad, 4)
    c.hp = c.hp + 1
    println(c.hp)
    for q in squad {
        println(q.hp)
    }
    let xs = List("a")
    println(text(xs, 0))
    println(text(xs, 3))
}
//= stdout
//= 101
//= 2
//= a
//= #3

//--- a_named_value_owned_on_some_path_is_stored_beside_its_roots
// A named value borrowed on one path and owned on the other, stored into a
// list whose roots name both: it stays readable after.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let e = get(xs, 9) ?: label(4)
    let f = get(xs, 0) ?: label(5)
    let named: Mut List<Str in (xs | e | f)> = Mut List()
    add(named, e)
    add(named, f)
    for s in named {
        println(s)
    }
    println(e)
}
//= stdout
//= #4
//= a
//= #4

//--- a_written_projection_naming_a_value_is_written_through
// [proj-mixed] `let p: Mut Player in (squad | o) = get(squad, i) ?: o` is the inferred type
// written out: a write lands in `squad[i]` or in `o`.
struct Player canbe Mut { hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let o = Mut Player { hp: 7 }
    let p: Mut Player in (squad | o) = get(squad, 9) ?: o
    p.hp = 3
    println(o.hp)
    let q: Mut Player in (squad | o) = get(squad, 0) ?: o
    q.hp = 40
    println(o.hp)
    for x in squad {
        println(x.hp)
    }
}
//= stdout
//= 3
//= 3
//= 40
//= 2

//--- a_slot_join_of_a_container_and_a_named_value_is_written_through
// [proj-mixed] [proj-root-slot] `pick(p, d, c)` over `T in ?r` joins a position in `squad`
// and the writable value `d` as the same type written out, `Mut Player in (squad | d)`: a
// write lands in `squad[0]` or in `d` (a local, a call's argument, a `?:` argument, a nested
// pick's answer), a read of `d` between writes sees the write, and a read-only use reads where
// the value lives.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn heal(p: Mut Player) [] -> None => p: Mut {
    p.hp = p.hp + 10
}

fn write(squad: Mut List<Mut Player>, d: Mut Player, c: Bool) [Console] -> None => squad: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    let x = pick(p, d, c)
    x.hp = 20
    println("d ${d.hp}")
    x.hp = x.hp + 1
    heal(x)
    println("x ${x.hp}")
}

fn heal_picked(squad: Mut List<Mut Player>, d: Mut Player, c: Bool) [] -> None => squad: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    heal(pick(p, d, c))
}

fn joined_arg(squad: Mut List<Mut Player>, d: Mut Player, c: Bool) [] -> None => squad: Mut, d: Mut {
    let x = pick(get(squad, 0) ?: unreachable!(), d, c)
    x.hp = x.hp + 1
}

fn nested(squad: Mut List<Mut Player>, d: Mut Player, c: Bool, e: Bool) [] -> None => squad: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    let q = get(squad, 1) ?: return
    let x = pick(pick(p, q, c), d, e)
    x.hp = x.hp + 1000
}

fn read(squad: Mut List<Mut Player>, d: Mut Player, c: Bool) [Console] -> None => squad: Mut, d: Mut {
    let p = get(squad, 1) ?: return
    let x = pick(p, d, c)
    println(x.name)
}

fn show(squad: Mut List<Mut Player>, d: Mut Player) [Console] -> None => squad, d {
    println("${(get(squad, 0) ?: unreachable!()).hp} ${d.hp}")
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 })
    let d = Mut Player { name: "d", hp: 4 }
    write(squad, d, false)
    show(squad, d)
    write(squad, d, true)
    show(squad, d)
    read(squad, d, true)
    read(squad, d, false)
    heal_picked(squad, d, false)
    show(squad, d)
    heal_picked(squad, d, true)
    show(squad, d)
    joined_arg(squad, d, true)
    joined_arg(squad, d, false)
    show(squad, d)
    nested(squad, d, false, true)
    nested(squad, d, true, false)
    show(squad, d)
    println("${(get(squad, 1) ?: unreachable!()).hp}")
}
//= stdout
//= d 20
//= x 31
//= 1 31
//= d 31
//= x 31
//= 31 31
//= b
//= d
//= 31 41
//= 41 41
//= 42 42
//= 42 1042
//= 1002

//--- a_list_element_of_a_container_and_a_named_value_is_written_through
// BACKENDS: kotlin
// Rust renders no list of writable projections built by `add` yet (ROADMAP).
// [proj-mixed] A list's element type over one container and a named value
// (`Mut List<Mut Player in (squad | o)>`) is a position: a write through an element lands in
// `squad` or in `o`.
struct Player canbe Mut { hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let o = Mut Player { hp: 7 }
    let named: Mut List<Mut Player in (squad | o)> = Mut List()
    let p = get(squad, 0) ?: unreachable!()
    add(named, pick(p, o, false))
    add(named, get(squad, 1) ?: o)
    for x in named {
        x.hp = x.hp + 100
    }
    println(o.hp)
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 107
//= 1
//= 102
