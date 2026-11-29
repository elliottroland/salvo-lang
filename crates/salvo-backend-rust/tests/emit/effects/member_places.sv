//--- a_write_through_a_members_step_is_refused
// [iter-hands-out] [rs-iter-place] A member's step is called through its
// handler, which steps a walk holding a borrow of its list, not positions in
// it: what it hands out is read through that borrow, and a write through it
// is refused (the Kotlin backend runs it).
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
    let squad = Mut List<Mut Player>(Mut Player { hp: 1 })
    let it = iter(squad)
    let b = step(it)
    //~ refused[rs-iter-place:unsupported]
    if b is Emitted { b.hp = 20 }
}

//--- a_read_through_a_members_step_is_a_shared_borrow
// [iter-hands-out] [rs-iter-place] Read, it is bound at a shared borrow.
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
    let squad = Mut List<Mut Player>(Mut Player { hp: 1 })
    let it = iter(squad)
    //~ emits: let mut b: crate::unions::Union2<&crate::Player, crate::std_core_iterator::Finished> = 
    let b = step(it)
    if b is Emitted { println(b.hp) }
}
