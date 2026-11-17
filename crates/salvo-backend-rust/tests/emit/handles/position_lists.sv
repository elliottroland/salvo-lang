// A list of writable projections is a list of positions, resolved against
// its root at each use [rs-pos-list] [proj-type-arg].

//--- filter_over_mut_elements_answers_positions
// [rs-pos-list] `filter` over a `List<Mut Player>` answers the indices of
// the elements that pass, and the loop writes the root's element through
// each: `squad[hurt[i]]`.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(squad: Mut List<Mut Player>) -> None {
    //~ emits: let mut hurt: Vec<usize> = crate::std_core_seq::filter__List_Fn_::<crate::main::Player, ()>(&(), &mut *squad,
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: for __pi1__ in 0..hurt.len() {
    for p in hurt {
        //~ emits: squad[hurt[__pi1__]].hp = 10i32;
        p.hp = 10
    }
}
