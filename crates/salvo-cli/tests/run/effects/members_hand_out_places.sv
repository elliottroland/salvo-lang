// [iter-hands-out] [effect-member-call] [proj-root-subst] An effect member is
// called as a fn of its signature is: a member whose declaration hands out
// places answers places, and a member's result is rooted in what the call
// gave it.
//
// Compile-and-run data ([test-run-data]).

//--- a_members_step_hands_out_places
// [iter-hands-out] `step` advances a list's walk and answers what it walks, so
// over writable elements what it answers through the handler is a place in
// `squad`, as `own_step`'s is. On Rust a concrete step's walk holds a borrow,
// not positions, so the write is refused there (rs-iter-place, the
// backend's emit data).
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

effect Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut
}

handler NextStepper for Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut {
        return next(p)
    }
}

fn own_step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
=> p: Mut { return next(p) }

fn heal(squad: Mut List<Mut Player>) [Stepper] -> None {
    let it = iter(squad)
    let a = own_step(it)
    when a { is Emitted { a.hp = 10 } is Finished {} }
    let b = step(it)
    when b { is Emitted { b.hp = 20 } is Finished {} }
}

fn main() [use] {
    use StdConsole()
    use NextStepper()
    let squad = Mut List<Mut Player>(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    heal(squad)
    for p in squad { println("${p.hp}") }
}
//= stdout
//= 10
//= 20

//--- a_members_step_named_by_its_effect
// [iter-hands-out] [effect-available] `step@Stepper(it)` is the same call.
// BACKENDS: kotlin
struct Player canbe Mut { hp: Int }

effect Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut
}

handler NextStepper for Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut {
        return next(p)
    }
}

fn main() [use] {
    use StdConsole()
    use NextStepper()
    let squad = Mut List<Mut Player>(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let it = iter(squad)
    let _ = step@Stepper(it)
    let b = step@Stepper(it)
    if b is Emitted { b.hp = 7 }
    for p in squad { println("${p.hp}") }
}
//= stdout
//= 1
//= 7

//--- a_members_step_read_on_both_backends
// [iter-hands-out] [rs-iter-place] What a member's step hands out is read on
// both backends; on Rust it is read through the walk's borrow.
struct Player canbe Mut { hp: Int }

effect Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut
}

handler NextStepper for Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut {
        return next(p)
    }
}

fn main() [use] {
    use StdConsole()
    use NextStepper()
    let squad = Mut List<Mut Player>(Mut Player { hp: 4 }, Mut Player { hp: 5 })
    let it = iter(squad)
    let a = step(it)
    let b = step(it)
    if a is Emitted { println(a.hp) }
    if b is Emitted { println(b.hp) }
    println(step(it) is Finished)
}
//= stdout
//= 4
//= 5
//= true

//--- a_lending_members_handle_is_in_the_callers_list
// [proj-root-subst] [proj-handle] A locator member's result names its
// parameter (`in es`); the call roots it in what it was given (`squad`),
// whatever the caller calls it, and a write through it reaches the list.
struct Player canbe Mut { hp: Int }

effect Finder {
    fn find(es: List<Mut Player>, hp: Int) -> (Mut Player in es)?
    => es, hp
}

handler ByHp for Finder {
    fn find(es: List<Mut Player>, hp: Int) -> (Mut Player in es)?
    => es, hp {
        for i in indices(es) {
            let q = get(es, i)
            if q.hp == hp {
                return q
            }
        }
        return None
    }
}

fn main() [use] {
    use StdConsole()
    use ByHp()
    let squad = Mut List<Mut Player>(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let f = find(squad, 2) ?: unreachable!()
    f.hp = 30
    let g = find(squad, 9)
    println(g is None)
    for p in squad { println("${p.hp}") }
}
//= stdout
//= true
//= 1
//= 30
