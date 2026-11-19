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

//--- a_bare_type_variable_refuses_a_type_with_roots
// [proj-type-var] A type variable binds a type with roots only where a slot
// is written on it (`It(?i)`); a generator has none.
fn sum_rootless<It>(it: Mut It, ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn sum<It>(it: Mut It(?i), ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn main() -> None {
    let xs = Mut List(1, 2, 3)
    let _a = sum_rootless(range(1, 4))
    //~ error[proj-type-var:rooted]
    let _b = sum_rootless(iter(xs))
    let _c = sum(iter(xs))
    let _d = sum(range(1, 4))
}
