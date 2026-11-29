// [struct-field-canbe-mut] A field written `Mut T` stays writable inside a
// read-only value, as a `Mut` element does inside a read-only list: the
// write lands in the caller's value. Rust lends a parameter written into
// that way `&mut`, walks a list whose elements are written so `iter_mut()`,
// and binds a local written so as the place it reads; Kotlin shares the
// object.

//--- a_mut_field_is_written_through_read_only_values
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }
struct League { a: Team }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn poke_deep(l: League) -> None {
    l.a.p.hp = 8
}

fn pass_on(t: Team) -> None {
    poke(t)
}

fn pass_field(l: League) -> None {
    poke(l.a)
}

fn both(a: Team, b: Team) -> None {
    a.p.hp = a.p.hp + 1
    b.p.hp = b.p.hp + 10
}

fn each_team(ts: List<Team>) -> None {
    for t in ts {
        t.p.hp = 5
    }
}

fn each_pass(ts: List<Team>) -> None {
    for t in ts {
        poke(t)
    }
}

fn each_deep(ls: List<League>) -> None {
    for l in ls {
        l.a.p.hp = 6
    }
}

fn read(t: Team) -> Int {
    return t.p.hp
}

fn rebound(t: Team) -> None {
    let u = t
    u.p.hp = 12
}

fn sub(l: League) -> None {
    let u = l.a
    u.p.hp = 9
}

fn captured(t: Team) -> None {
    let f = () -> { t.p.hp = 3 }
    f()
}

fn main() [use] -> None {
    use StdConsole()
    let t = Team { p: Mut Player { hp: 1 } }
    poke(t)
    println("${t.p.hp} ${read(t)}")
    both(t, copy(t))
    println("${t.p.hp}")
    rebound(t)
    println("${t.p.hp}")
    captured(t)
    println("${t.p.hp}")
    let u = t
    u.p.hp = 4
    println("${t.p.hp}")
    let m = Mut Team { p: Mut Player { hp: 1 } }
    pass_on(m)
    println("${m.p.hp}")
    let l = League { a: Team { p: Mut Player { hp: 1 } } }
    poke_deep(l)
    println("${l.a.p.hp}")
    pass_field(l)
    println("${l.a.p.hp}")
    sub(l)
    println("${l.a.p.hp}")
    let ts = List(Team { p: Mut Player { hp: 1 } }, Team { p: Mut Player { hp: 2 } })
    each_team(ts)
    println("${(get(ts, 1) ?: unreachable!()).p.hp}")
    each_pass(ts)
    println("${(get(ts, 0) ?: unreachable!()).p.hp}")
    let ls = List(League { a: Team { p: Mut Player { hp: 1 } } })
    each_deep(ls)
    println("${(get(ls, 0) ?: unreachable!()).a.p.hp}")
    for x in ts {
        x.p.hp = 3
    }
    println("${(get(ts, 0) ?: unreachable!()).p.hp} ${size(ts)}")
}
//= stdout
//= 7 7
//= 8
//= 12
//= 3
//= 4
//= 7
//= 8
//= 7
//= 9
//= 5
//= 7
//= 6
//= 3 2

//--- a_mut_field_is_written_through_aliases_and_paths_handed_on
// The write reaches the parameter through a local bound from it and a
// place below it handed to a writer, and through a `for` element's field.
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }
struct League { a: Team }
struct Holder { tags: Mut List<Int> }

fn poke(t: Team) -> None {
    t.p.hp = t.p.hp + 1
}

fn via_alias(l: League) -> None {
    let u = l
    poke(u.a)
}

fn via_elements(ls: List<League>) -> None {
    for l in ls {
        poke(l.a)
    }
}

fn grow(other: Holder) -> None {
    let h = other
    add(h.tags, 2)
}

fn main() [use] -> None {
    use StdConsole()
    let l = League { a: Team { p: Mut Player { hp: 1 } } }
    via_alias(l)
    println("${l.a.p.hp}")
    let ls = List(l, League { a: Team { p: Mut Player { hp: 10 } } })
    via_elements(ls)
    for x in ls {
        println("${x.a.p.hp}")
    }
    let h = Holder { tags: Mut List(1) }
    grow(h)
    println("${size(h.tags)}")
}
//= stdout
//= 2
//= 3
//= 11
//= 2

//--- two_elements_handed_to_two_writers_must_be_apart
// Two elements handed to two parameters that write into their `Mut` fields
// are two writable places, so they must be apart, as two `Mut` elements
// handed to two writers are: the same element twice traps.
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { p: Mut Player }

fn both(a: Team, b: Team) -> None {
    a.p.hp = a.p.hp + 1
    b.p.hp = b.p.hp + 10
}

fn main() [use] -> None {
    use StdConsole()
    let ts = List(Team { p: Mut Player { hp: 1 } }, Team { p: Mut Player { hp: 2 } })
    both(get(ts, 0) ?: unreachable!(), get(ts, 1) ?: unreachable!())
    println("${(get(ts, 0) ?: unreachable!()).p.hp} ${(get(ts, 1) ?: unreachable!()).p.hp}")
    both(get(ts, 0) ?: unreachable!(), get(ts, 0) ?: unreachable!())
}
//= trap two handles to one element at main:17:5
//= stdout
//= 2 12

//--- a_plain_struct_s_mut_field_is_written_in_a_loop_naming_its_list
// The struct has no `canbe Mut`; the loop body names the list beside the
// element it writes, so Rust walks it by position.
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player }

fn poke(t: Team) -> None {
    t.p.hp = 7
}

fn each_team(ts: List<Team>) -> None {
    for t in ts {
        t.p.hp = size(ts)
    }
}

fn each_poke(ts: List<Team>) -> None {
    for t in ts {
        poke(t)
        t.p.hp = t.p.hp + size(ts)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let ts = List(Team { p: Mut Player { hp: 1 } }, Team { p: Mut Player { hp: 2 } })
    each_team(ts)
    for t in ts {
        println("${t.p.hp}")
    }
    each_poke(ts)
    for t in ts {
        println("${t.p.hp}")
    }
}
//= stdout
//= 2
//= 2
//= 9
//= 9
