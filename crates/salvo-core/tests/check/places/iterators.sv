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

//--- a_bare_type_variable_binds_a_type_with_roots
// [proj-type-var] A type variable binds a type with roots whether or not a
// slot is written on it (`It(?i)`); a generator has none.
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
    let _b = sum_rootless(iter(xs))
    let _c = sum(iter(xs))
    let _d = sum(range(1, 4))
}

//--- an_adaptor_hands_out_places_in_the_source
// [iter-yield-proj] An adaptor holds the view it was given (`=> !it`, `It`
// in its result), so what it hands out is a projection into the view's
// source: a write through an element is a write into the list, which
// drops its `Sorted` [proj-write-claims] and poisons a read-only
// projection of the list held across it.
struct P canbe Mut {
    hp: Int

    fn cmp(a: P, b: P) [] -> Int => a, b {
        return a.hp - b.hp
    }
}

fn sorted_dropped() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    for p in filtering(iter(xs), (q) -> q.hp < 5) {
        //~ type[proj(xs) Mut P]
        type?(p)
        p.hp = 99
        //~ type[List<Mut P>]
        type?(xs)
    }
}

fn every_adaptor() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    for p in taking(iter(xs), 1) { p.hp = 9 }
    for p in taking_while(iter(xs), (q) -> q.hp < 5) { p.hp = 9 }
    for p in skipping(iter(xs), 1) { p.hp = 9 }
    for p in skipping_while(iter(xs), (q) -> q.hp < 5) { p.hp = 9 }
    for p in taking(filtering(iter(xs), (q) -> q.hp < 5), 1) {
        //~ type[proj(xs) Mut P]
        type?(p)
        p.hp = 9
    }
    //~ type[List<Mut P>]
    type?(xs)
}

fn a_projection_held_across_is_poisoned() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let a = get(xs, 0) ?: unreachable!("two elements")
    for p in filtering(iter(xs), (q) -> q.hp < 5) {
        p.hp = 99
    }
    //~ error[fate-poison:shared-root]
    let _h = a.hp
}

fn a_change_to_the_source_poisons_the_adaptor() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let f = filtering(iter(xs), (q) -> q.hp < 5)
    add(xs, Mut P { hp: 3 })
    //~ error[fate-poison:shared-root]
    for p in f { let _h = p.hp }
}

fn a_bound_view_travels_into_the_adaptor() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let it = iter(xs)
    let f = filtering(it, (q) -> q.hp < 5)
    add(xs, Mut P { hp: 3 })
    //~ error[fate-poison:shared-root]
    let _g = detach(f)
}

fn consumers_over_an_adaptor_read_the_source() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let hps = map(mapping(iter(xs), (q) -> q), (q) -> q.hp)
    let _t = reduce(skipping(iter(xs), 1), 0, (acc, q) -> acc + q.hp)
    let _d = map_to(Mut List<Int>(), taking(iter(xs), 1), (q) -> q.hp)
    let kept = to_list(filtering(iter(xs), (q) -> q.hp > 1))
    add(xs, Mut P { hp: 3 })
    let _n = size(hps)
    //~ error[fate-poison:shared-root]
    let _k = size(kept)
}

fn a_collected_list_of_borrows_has_no_places() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let picked = filter(taking(iter(xs), 2), (q) -> q.hp > 0)
    //~ error[proj-handle:no-place-write]
    for p in picked { p.hp = 5 }
}

fn stash<It>(it: It(?i), out: Mut List<It>) -> None => !it, out: Mut {
    add(out, it)
}

fn last<It, T>(it: It(?i), ?Next<It, proj(?e) T>) -> (proj(?e) T)? => !it {
    let src = it
    let out: (proj(e) T)? = None
    for x in src { out = x }
    return out
}

fn stash_too<It>(it: It(?i), out: Mut List<It>) -> It? => !it, out: Mut {
    add(out, it)
    return None
}

fn a_view_a_writable_parameter_could_keep_stays_refused() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let out = Mut List<Mut ListIter<Mut P>>()
    let it = iter(xs)
    //~ error[fate-derived-readonly:shares-fate]
    let _r = stash_too(it, out)
}

fn a_view_given_where_no_result_holds_it_stays_refused() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let out = Mut List<Mut ListIter<Mut P>>()
    let it = iter(xs)
    //~ error[fate-derived-readonly:shares-fate]
    stash(it, out)
}

fn a_result_reached_through_the_views_elements_holds_its_source() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let l = last(iter(xs))
    add(xs, Mut P { hp: 3 })
    //~ error[fate-poison:shared-root]
    if l is P { let _h = l.hp }
}

fn an_adaptor_over_a_temporary_is_not_bound() -> None {
    //~ error[proj-anywhere:temporary]
    let f = filtering(iter(List(Mut P { hp: 1 })), (q) -> q.hp < 5)
    for p in f { let _h = p.hp }
    for p in filtering(iter(List(Mut P { hp: 1 })), (q) -> q.hp < 5) {
        //~ error[proj-handle:no-place-write]
        p.hp = 2
    }
}

fn main() -> None {
    sorted_dropped()
    every_adaptor()
    a_projection_held_across_is_poisoned()
    a_change_to_the_source_poisons_the_adaptor()
    a_bound_view_travels_into_the_adaptor()
    consumers_over_an_adaptor_read_the_source()
    a_collected_list_of_borrows_has_no_places()
    a_view_given_where_no_result_holds_it_stays_refused()
    a_view_a_writable_parameter_could_keep_stays_refused()
    a_result_reached_through_the_views_elements_holds_its_source()
    an_adaptor_over_a_temporary_is_not_bound()
}

//--- a_next_result_is_a_place_in_the_source
// [iter-yield-proj] [iter-for-elem-write] Outside a `for`, what `next`
// answers over writable elements is a place in the iterator's source, as
// the `for` element is: a write through it is a write into the list.
struct P canbe Mut {
    hp: Int

    fn cmp(a: P, b: P) [] -> Int => a, b {
        return a.hp - b.hp
    }
}

fn heal(p: Mut P) -> None { p.hp = p.hp + 1 }

fn main() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    let held = get(xs, 1) ?: unreachable!("two elements")
    let it = iter(xs)
    let a = next(it)
    if a is Emitted {
        a.hp = 5
        heal(a)
    }
    //~ type[List<Mut P>]
    type?(xs)
    //~ error[fate-poison:shared-root]
    let _h = held.hp
}

fn not_over_a_list_of_borrows() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    let picked = filter(iter(xs), (q) -> q.hp > 0)
    let it = iter(picked)
    let a = next(it)
    if a is Emitted {
        //~ error[proj-handle:no-place-write]
        a.hp = 100
    }
}

fn not_over_read_only_elements() -> None {
    let xs = List(P { hp: 1 })
    let it = iter(xs)
    let a = next(it)
    if a is Emitted {
        //~ error[proj-readonly:field-write]
        a.hp = 100
    }
}

fn not_through_an_adaptors_next() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let f = filtering(iter(xs), (q) -> q.hp > 0)
    let a = next(f)
    if a is Emitted {
        //~ error[proj-handle:no-place-write]
        a.hp = 100
    }
}

fn not_when_chosen_by_an_if() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let it = iter(xs)
    let it2 = iter(xs)
    let a = if size(xs) > 0 { next(it) } else { next(it2) }
    if a is Emitted {
        //~ error[proj-handle:no-place-write]
        a.hp = 3
    }
}

fn not_through_an_iterator_over_a_list_of_borrows() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let picked = filter(iter(xs), (q) -> q.hp > 0)
    //~ error[proj-handle:no-place-write]
    for p in iter(picked) { p.hp = 5 }
    //~ error[proj-handle:no-place-write]
    for p in taking(iter(picked), 1) { p.hp = 5 }
}

// [iter-yield-proj] A lambda at a `(x: Mut T)` callback position over a walk
// of places is handed places, and may write them (`each_mut`); over a list of
// borrows it has none.
fn each_mut_writes_places() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    each_mut(iter(xs), (p) -> { p.hp = 5 })
    let hurt = filter(xs, (q) -> q.hp > 0)
    each_mut(iter(hurt), (p) -> { p.hp = 6 })
}

fn each_mut_over_borrows_has_no_places() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let picked = filter(iter(xs), (q) -> q.hp > 0)
    //~ error[proj-handle:no-place-write]
    each_mut(iter(picked), (p) -> { p.hp = 5 })
}

fn with_mut<T>(x: Mut T, f: (y: Mut T) -> None) -> None => x: Mut, f {
    f(x)
}

fn a_lambda_beside_no_walk_has_no_places() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let picked = filter(iter(xs), (q) -> q.hp > 0)
    let a = next(iter(picked))
    if a is Emitted {
        //~ error[proj-handle:no-place-write]
        with_mut(a, (p) -> { p.hp = 100 })
    }
}

fn a_callback_reading_the_walked_list_is_refused() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    //~ error[proj-independent:shared]
    each_mut(iter(xs), (p) -> { p.hp = size(xs) })
}

//--- an_adaptors_owned_elements_are_the_loops_own
// [iter-yield-proj] [proj-root-slot] `mapping`'s `next` writes `Emitted
// (proj(?u) U)`: the slot is `U`'s own, so whether an element borrows is the
// binding of `U`. A lambda answering an owned `Mut P` makes owned elements,
// which the loop may write and the source does not see.
struct P canbe Mut { hp: Int }

fn main() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 7 })
    for m in mapping(iter(xs), (q) -> Mut P { hp: q.hp }) {
        //~ type[Mut P]
        type?(m)
        m.hp = 3
    }
    add(xs, Mut P { hp: 2 })
}

//--- an_adaptors_borrowed_elements_stay_the_sources
// [iter-yield-proj] [proj-root-slot] The same `next` at a `U` bound to a
// projection: an identity lambda hands out the source's elements, so a
// change to the source inside the loop ends the pass and the element.
struct P canbe Mut { hp: Int }

fn main() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 7 })
    //~ error[fate-poison:loop-source]
    for m in mapping(iter(xs), (q) -> q) {
        //~ type[proj(xs) P]
        type?(m)
        add(xs, Mut P { hp: 2 })
        //~ error[fate-poison:shared-root]
        let _h = m.hp
    }
}
