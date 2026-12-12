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
// under a second name and written; a named value an owned path gives it is
// moved in.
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
