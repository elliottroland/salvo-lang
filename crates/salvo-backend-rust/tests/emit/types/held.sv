// [rs-proj-held] A writable projection owned on some path (`Mut Player in
// (squad | None)`) is a `crate::seq::Held`: `At` a position in its
// container, re-resolved against the container at each use, or `Own` a
// value of its own, matched at each use so a write lands where the value
// lives. Run data: `types/mixed_writable.sv`.

//--- a_held_local_matches_at_each_use
struct Player canbe Mut { hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    //~ emits: let mut __h3__: crate::seq::Held<usize, crate::Player> = {
    //~ emits: crate::seq::Held::At(__h2__)
    //~ emits: crate::seq::Held::Own(crate::Player { hp: 50i32 })
    let a = get(squad, 0) ?: Mut Player { hp: 50 }
    //~ emits: (*match __h3__ { crate::seq::Held::At(__p4__) => &mut squad[__p4__].hp, crate::seq::Held::Own(ref mut __v5__) => &mut (*__v5__).hp }) = 10i32;
    a.hp = 10
    println(a.hp)
}

//--- a_locator_answers_a_held
struct Player canbe Mut { hp: Int }

//~ emits: pub fn pick(squad: &Vec<crate::Player>, mut i: i32) -> crate::seq::Held<usize, crate::Player> {
fn pick(squad: Mut List<Mut Player>, i: Int) [] -> Mut Player in (squad | None) => squad: Mut {
    return get(squad, i) ?: Mut Player { hp: 100 }
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    //~ emits: = crate::pick(&squad, 0i32);
    let c = pick(squad, 0)
    c.hp = 20
    println(c.hp)
}

//--- a_struct_field_is_refused
// A field's root is a slot of its struct, whose container type the
// declaration does not know (the Kotlin backend runs it).
struct Player canbe Mut { hp: Int }

//~ refused[rs-proj-held:shape]
struct Slot(r) canbe Mut {
    at: Mut Player in (r | None)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    // The view machinery refuses the literal and the read as well.
    //~ refused[rs-view:unsupported]
    let s = Mut Slot { at: get(squad, 0) ?: Mut Player { hp: 9 } }
    //~ refused[rs-view:unsupported]
    println(s.at.hp)
}

//--- a_named_value_the_program_goes_on_using_is_refused
// A call's argument that may own a named value the checker leaves in place:
// the `Held` would hold a copy, and the write would land in it (the Kotlin
// backend runs it, sharing the value).
struct Player canbe Mut { hp: Int }

fn heal(p: Mut Player) [] -> None => p: Mut {
    p.hp = p.hp + 100
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let o = Mut Player { hp: 7 }
    //~ refused[rs-proj-held:shape]
    heal(get(squad, 9) ?: o)
    println(o.hp)
}

//--- a_slot_parameter_is_lent_the_held_place
struct Player canbe Mut { hp: Int }

fn bump(p: Mut Player in (?r | None)) [] -> None => p: Mut {
    p.hp = p.hp + 1
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let a = get(squad, 0) ?: Mut Player { hp: 50 }
    //~ emits: crate::bump(&mut (*match __h3__ { crate::seq::Held::At(__p4__) => &mut squad[__p4__], crate::seq::Held::Own(ref mut __v5__) => &mut (*__v5__) }));
    bump(a)
    println(a.hp)
}
