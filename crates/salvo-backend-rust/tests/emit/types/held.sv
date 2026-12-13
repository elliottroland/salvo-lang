// [rs-proj-held] A writable projection into a container or a value (`Mut
// Player in (squad | None)`, `Mut Player in (squad | o)`) is a
// `crate::seq::Held`: `At` a position in its container, re-resolved against
// the container at each use, `Name` a named value, re-resolved against that
// name, or `Own` a value of its own, matched at each use so a write lands
// where the value lives. Run data: `types/mixed_writable.sv`.

//--- a_held_local_matches_at_each_use
struct Player canbe Mut { hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    //~ emits: let mut __h3__: crate::seq::Held<usize, crate::Player> = {
    //~ emits: crate::seq::Held::At(__h2__)
    //~ emits: crate::seq::Held::Own(crate::Player { hp: 50i32 })
    let a = get(squad, 0) ?: Mut Player { hp: 50 }
    //~ emits: (*match __h3__ { crate::seq::Held::At(__p4__) => &mut squad[__p4__].hp, crate::seq::Held::Name(_) => unreachable!(), crate::seq::Held::Own(ref mut __v5__) => &mut (*__v5__).hp }) = 10i32;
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

//--- a_named_value_is_resolved_against_its_name_at_each_use
// A join naming a value (`get(squad, 9) ?: o`) holds the name's index, so a
// write lands in `o` itself, and `o` is read between the uses.
struct Player canbe Mut { hp: Int }

fn heal(p: Mut Player) [] -> None => p: Mut {
    p.hp = p.hp + 100
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let o = Mut Player { hp: 7 }
    //~ emits: crate::seq::Held::Name(0)
    let u = get(squad, 9) ?: o
    //~ emits: crate::heal(&mut (*match __h3__ { crate::seq::Held::At(__p4__) => &mut squad[__p4__], crate::seq::Held::Name(0) => &mut o, crate::seq::Held::Name(_) => unreachable!(), crate::seq::Held::Own(ref mut __v5__) => &mut (*__v5__) }));
    heal(u)
    println(o.hp)
    heal(get(squad, 9) ?: o)
    println(o.hp)
}

//--- a_locator_moves_a_named_local_into_its_answer
// A local of the locator's own its answer names dies with the call: the
// answer owns it.
struct Player canbe Mut { hp: Int }

fn pick(squad: Mut List<Mut Player>, i: Int) [] -> Mut Player in (squad | None) => squad: Mut {
    let fallback = Mut Player { hp: 100 }
    let p = get(squad, i) ?: fallback
    //~ emits: match __h3__ { crate::seq::Held::Name(0) => crate::seq::Held::Own(fallback), __h4__ => __h4__ }
    return p
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 })
    let c = pick(squad, 4)
    c.hp = 20
    println(c.hp)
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
    //~ emits: crate::bump(&mut (*match __h3__ { crate::seq::Held::At(__p4__) => &mut squad[__p4__], crate::seq::Held::Name(_) => unreachable!(), crate::seq::Held::Own(ref mut __v5__) => &mut (*__v5__) }));
    bump(a)
    println(a.hp)
}

//--- a_read_only_join_naming_a_local_answered_through_a_local_is_refused
// A `&str` says not which root it borrows, so the local cannot become the
// answer's own value (the join returned whole can, and Kotlin runs both).
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, i: Int) [] -> Str in (xs | None) => xs {
    let d = label(1)
    let r = get(xs, i) ?: d
    //~ refused[rs-proj-mixed:named-local]
    return r
}

fn main() [] -> None {
    let xs = List("a")
    let _p = pick(xs, 0)
}

//--- a_locator_answering_a_field_of_its_anchor_as_a_value_is_refused
// The field is a place of the anchor, no position names it, and the answer
// cannot own it (the Kotlin backend runs it).
struct Player canbe Mut { hp: Int }

struct Team canbe Mut { squad: Mut List<Mut Player>, p: Mut Player }

fn pick(t: Mut Team, i: Int) [] -> Mut Player in (t | None) => t: Mut {
    let p = get(t.squad, i) ?: t.p
    //~ refused[rs-proj-held:shape]
    return p
}

fn main() [] -> None {
    let t = Mut Team { squad: Mut List(Mut Player { hp: 1 }), p: Mut Player { hp: 5 } }
    let a = pick(t, 4)
    a.hp = 50
}
