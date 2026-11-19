// [iter-yield-proj] [proj-root-slot] An iterator's elements live in its
// source: advancing it poisons none of them, a change to the source poisons
// them all, and a write through one is a write into the source
// [proj-write-claims].

//--- advancing_poisons_nothing_handed_out
struct P canbe Mut { hp: Int }

fn main() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let it = iter(xs)
    let a = next(it)
    let _b = next(it)
    if a is Emitted { let _h = a.hp }
}

//--- a_change_to_the_source_poisons_what_was_handed_out
struct P canbe Mut { hp: Int }

fn main() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let it = iter(xs)
    let a = next(it)
    add(xs, Mut P { hp: 3 })
    //~ error[fate-poison:shared-root]
    if a is Emitted { let _h = a.hp }
}

//--- a_write_through_a_walked_element_drops_sorted
struct P canbe Mut {
    hp: Int

    fn cmp(a: P, b: P) [] -> Int => a, b {
        return a.hp - b.hp
    }
}

fn main() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    for p in iter(xs) {
        p.hp = 99
        //~ type[List<Mut P>]
        type?(xs)
    }
}
