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

//--- size_of_a_position_list_is_its_length
// [rs-pos-list] [platform-proj] `size` over a list of places is std's Salvo
// overload, rendered at the call as the list's length.
struct Player canbe Mut { name: Str, hp: Int }

fn count_hurt(squad: Mut List<Mut Player>) -> Int {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: return (hurt.len() as i32);
    return size(hurt)
}

//--- get_on_a_position_list_is_a_handle_into_the_root
// [rs-pos-list] An element taken by `get` is the position the list holds at
// that index, a handle into the list's root.
struct Player canbe Mut { name: Str, hp: Int }

fn heal_first(squad: Mut List<Mut Player>) -> None {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __h1__: usize = { let __k_: i32 = 0i32; if __k_ >= 0 && (__k_ as usize) < hurt.len() { Some(hurt[__k_ as usize]) } else { None } }
    let first = get(hurt, 0) ?: unreachable!()
    //~ emits: squad[__h1__].hp = 20i32;
    first.hp = 20
}

//--- a_position_list_passed_on_is_refused
// [rs-pos-list] Passed to a fn (here a generic one that may hold views), the
// list would need its root alongside; refused.
struct Player canbe Mut { name: Str, hp: Int }

fn count<T canbe proj>(xs: List<T>) -> Int {
    return size(xs)
}

fn count_hurt(squad: Mut List<Mut Player>) -> Int {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-pos-list:unsupported]
    return count(hurt)
}

//--- enumerating_a_position_list_is_refused
// [rs-pos-list] `enumerate(hurt)` would hand out the positions as elements.
struct Player canbe Mut { name: Str, hp: Int }

fn show(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-pos-list:unsupported]
    for e in enumerate(hurt) { println(e.elem.hp) }
}
