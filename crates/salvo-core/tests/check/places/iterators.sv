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
        //~ type[Mut P in xs]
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
        //~ type[Mut P in xs]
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

fn last<It, T>(it: It(?i), ?Next<It, T in ?e>) -> (T in ?e)? => !it {
    let src = it
    let out: (T in e)? = None
    for x in src { out = x }
    return out
}

fn stash_too<It>(it: It(?i), out: Mut List<It>) -> It? => !it, out: Mut {
    add(out, it)
    return None
}

fn a_view_a_writable_parameter_could_keep_stays_refused() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let out = Mut List<Mut ListIter<Mut P>(xs)>()
    let it = iter(xs)
    //~ error[fate-derived-readonly:shares-fate]
    let _r = stash_too(it, out)
}

fn a_view_given_where_no_result_holds_it_stays_refused() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    let out = Mut List<Mut ListIter<Mut P>(xs)>()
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
        // [fate-held] `with_mut` hands `xs` to both its arguments, and its
        // callback writes it.
        //~ error[proj-handle:no-place-write]
        //~ error[proj-independent:shared]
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
// (U in ?u)`: the slot is `U`'s own, so whether an element borrows is the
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
        //~ type[Mut P in xs]
        type?(m)
        add(xs, Mut P { hp: 2 })
        //~ error[fate-poison:shared-root]
        let _h = m.hp
    }
}

//--- a_step_of_any_name_hands_out_places
// [iter-hands-out] [iter-yield-proj] Which fn hands out places is read off
// its signature, whatever it is called: `step` advances a view whose type
// names the roots its result lies in, so what it answers over writable
// elements is a place in the source, as `next`'s is: a write through it
// drops the list's `Sorted`, advancing poisons nothing it handed out, and a
// change to the source poisons it.
struct P canbe Mut {
    hp: Int

    fn cmp(a: P, b: P) [] -> Int => a, b {
        return a.hp - b.hp
    }
}

struct Walk<T>(l) canbe Mut {
    items: List<T> in l
    at: Int
}

fn walk<T>(list: List<T in ?root>) [] -> Mut Walk<T in ?root>(list) => list {
    return Mut Walk<T in root> { items: list, at: 0 }
}

fn step<T>(p: Mut Walk<T in ?root>(?l)) [] -> Emitted (T in ?root & ?l) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn skip_one<T>(p: Mut ListIter<T in ?root>(?l)) [] -> Emitted (T in ?root & ?l) | Finished => p: Mut {
    let _ = next(p)
    return next(p)
}

fn total<It>(it: Mut It(?i), ?Next<It, Mut P in ?i>) [] -> Int => it: Mut {
    let s = 0
    for p in it { s = s + p.hp }
    return s
}

fn over_a_walk_of_ones_own() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    let w = walk(xs)
    let a = step(w)
    let _b = step(w)
    if a is Emitted {
        //~ type[Emitted (Mut P in xs)]
        type?(a)
        a.hp = 5
    }
    //~ type[List<Mut P>]
    type?(xs)
    let ys = Mut List(Mut P { hp: 1 })
    let c = step(walk(ys))
    add(ys, Mut P { hp: 3 })
    //~ error[fate-poison:shared-root]
    if c is Emitted { let _h = c.hp }
}

fn over_a_lists_walk() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let it = iter(xs)
    let a = skip_one(it)
    if a is Emitted { a.hp = 7 }
    let _t = total(iter(xs), next = skip_one)
}

fn main() -> None {
    over_a_walk_of_ones_own()
    over_a_lists_walk()
}

//--- a_next_rooted_in_no_views_roots_hands_out_no_places
// [iter-hands-out] A fn called `next` hands out places only by its
// signature: this one's result lies in the holder itself, which owns its
// list, not in roots its type names, so what it answers is read only.
struct P canbe Mut { hp: Int }

struct Holder<T> canbe Mut {
    items: List<T>
    at: Int
}

fn next<T>(h: Mut Holder<T>) [] -> Emitted (T in h) | Finished => h: Mut {
    let elem = get(h.items, h.at)
    if elem is None {
        return finished()
    }
    h.at = h.at + 1
    return emitted(elem)
}

fn main() -> None {
    let h = Mut Holder<Mut P> { items: Mut List(Mut P { hp: 1 }), at: 0 }
    let a = next(h)
    if a is Emitted {
        //~ error[proj-handle:no-place-write]
        a.hp = 7
    }
}

//--- an_iter_fns_step_hands_out_places
// [iter-hands-out] [iter-fn] An `iter fn`'s generated step answers a
// projection into its pass (`in __p_`), a view of the parameters it
// borrows only: what it hands out over writable elements is a place in the
// list, called directly as in a `for`.
struct P canbe Mut { hp: Int }

iter fn walk<T>(xs: List<T>) -> Emitted (T in xs) | Finished {
    state WalkIter {
        at: Int = 0
    }
    let e = get(xs, at)
    if e is None {
        return finished()
    }
    at = at + 1
    return emitted(e)
}

fn main() -> None {
    let squad = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let it = walk(squad)
    let a = next(it)
    if a is Emitted { a.hp = 50 }
    for p in walk(squad) { p.hp = p.hp + 1 }
}

//--- a_function_over_any_source_binds_its_walk_from_the_instance
// [iter-group] [proj-type-var] A function over any source writes no roots:
// the `It` and `T` an `?Iter` binds are bound by the instance at the source
// given for `c` (`List<T> : Iter<self, ListIter<T>(self), T in self>`),
// so the elements are places in that source.
struct Player canbe Mut { hp: Int }

fn total<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let sum = 0
    for x in c {
        sum = sum + f(x)
    }
    return sum
}

fn count_of<C, It, T>(c: C, ?Iter<C, It, T>) -> Int => c {
    let n = 0
    for _x in c {
        n = n + 1
    }
    return n
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let _a = total(List(1, 2, 3), (n) -> n)
    let _b = total(squad, (p) -> {
        // A `Mut Player in squad` no annotation spells (a written one is a
        // position): its root says it.
        //~ proj[squad live]
        proj?(p)
        return p.hp
    })
    let _c = total(hurt, (p) -> p.hp)
    let _d = count_of(List(1, 2))
}

//--- a_generic_for_writes_through_a_source_it_was_handed
// [iter-group] [proj-type-var] Writing the elements of a source needs the
// slots `each_mut` writes: the source and the writing callback reach one
// root. Without them the call is refused as two arguments sharing it.
struct Player canbe Mut { hp: Int }

fn each_in<C, It, T>(c: C(?s), f: (x: Mut T) -> None, ?Iter<C, It, Mut T in ?e>) -> None => c, f {
    for x in c {
        f(x)
    }
}

fn each_unslotted<C, It, T>(c: C, f: (x: Mut T) -> None, ?Iter<C, It, T>) -> None => c, f {
    for x in c {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    each_in(squad, (p) -> { p.hp = 10 })
    //~ error[proj-independent:shared]
    each_unslotted(squad, (p) -> { p.hp = 10 })
    // Read-only elements fit no writing step (the second report is the
    // cascade `each_mut(iter(fixed), …)` shows too: ROADMAP §0ce).
    let fixed = List(Player { hp: 1 })
    //~ error[implicit-resolve:no-fit]
    //~ error[proj-independent:shared]
    each_in(fixed, (p) -> { p.hp = 10 })
}

//--- a_source_has_one_type_the_join_of_its_parameters
// [iter-group] [iter-group-join] A source's type variable has one type in
// the whole signature, the join of what its parameters bind: a body
// walking two sources hands out elements in both (`in (squad | other)`,
// places in either, as `T` is bound); a body walking a copy
// hands out elements in a place the call made for itself
// (`… in total_copy(…)`), which a callback may write, since nothing of
// the caller's is.
struct Player canbe Mut { hp: Int }

fn total_copy<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let d = copy(c)
    let sum = 0
    for x in d {
        sum = sum + f(x)
    }
    return sum
}

fn each_copy<C, It, T>(c: C(?s), f: (x: Mut T) -> None, ?Iter<C, It, Mut T in ?e>) -> None => c, f {
    let d = copy(c)
    for x in d {
        f(x)
    }
}

fn both<C, It, T>(a: C, b: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => a, b, f {
    let sum = 0
    for x in a {
        sum = sum + f(x)
    }
    for y in b {
        sum = sum + f(y)
    }
    return sum
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let other = Mut List(Mut Player { hp: 2 })
    // `p` is a `Player in total_copy(…)`, a root no program can spell.
    let _a = total_copy(squad, (p) -> {
        return p.hp
    })
    each_copy(squad, (p) -> { p.hp = 10 })
    let _b = both(squad, other, (p) -> {
        //~ type[Mut Player in (squad | other)]
        type?(p)
        return p.hp
    })
}

//--- a_source_walked_otherwise_than_by_minting_joins_the_call_s_own_place
// [iter-group-join] A source the body hands on, or keeps with no clause
// saying so, may be walked as given: its argument's roots are in the join
// beside the call's own place, so a writing callback over it shares the
// argument as `each_unslotted`'s does; so does one over two sources.
struct Player canbe Mut { hp: Int }

fn count_of<C, It, T>(c: C, ?Iter<C, It, T>) -> Int => c {
    let n = 0
    for _x in c {
        n = n + 1
    }
    return n
}

fn handon<C, It, T>(c: C, f: (x: Mut T) -> None, ?Iter<C, It, T>) -> None => c, f {
    let _n = count_of(c)
    for x in c {
        f(x)
    }
}

fn noclause<C, It, T>(c: C, f: (x: Mut T) -> None, ?Iter<C, It, T>) -> None {
    for x in c {
        f(x)
    }
}

fn both_w<C, It, T>(a: C, b: C, f: (x: Mut T) -> None, ?Iter<C, It, T>) -> None => a, b, f {
    for x in a {
        f(x)
    }
    for y in b {
        f(y)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let other = Mut List(Mut Player { hp: 2 })
    //~ error[proj-independent:shared]
    handon(squad, (p) -> { p.hp = 10 })
    //~ error[proj-independent:shared]
    noclause(squad, (p) -> { p.hp = 10 })
    //~ error[proj-independent:shared]
    //~ error[proj-independent:shared]
    both_w(squad, other, (p) -> { p.hp = 10 })
}

//--- a_step_result_prints_its_projection_bracketed
// [proj-type] A qualified value's projection prints bracketed, as it parses
// back: `Emitted (Mut Player in squad)`, `Emitted (Str in names) | Finished`.
struct Player canbe Mut { hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let e = next(iter(squad))
    if e is Emitted {
        //~ type[Emitted (Mut Player in squad)]
        type?(e)
        type!(e: Emitted (Mut Player in squad))
    }
    let names = List("a")
    let n = next(iter(names))
    //~ type[Emitted (Str in names) | Finished]
    type?(n)
    type!(n: Emitted (Str in names) | Finished)
    let _o: (Emitted (Str in names))? = if n is Emitted { n } else { None }
    //~ type[(Emitted (Str in names))?]
    type?(_o)
    type!(_o: (Emitted (Str in names))?)
}

//--- an_effect_members_step_hands_out_places
// [iter-hands-out] [effect-member-call] A member is called as a fn of its
// signature is: `step` advances a list's walk and answers what it walks, so
// over writable elements what it answers is a place in `squad`, through the
// handler as through `own_step`. Advancing again poisons nothing it handed
// out; a change to `squad` does. Named by its effect, it is the same call.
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

fn heal(squad: Mut List<Mut Player>) [Stepper] -> None => squad: Mut {
    let it = iter(squad)
    let a = step(it)
    if a is Emitted {
        //~ type[Emitted (Mut Player in squad)]
        type?(a)
        a.hp = 10
    }
    let b = step@Stepper(it)
    if b is Emitted { b.hp = 20 }
    add(squad, Mut Player { hp: 3 })
    //~ error[fate-poison:shared-root]
    if a is Emitted { a.hp = 30 }
}

//--- an_effect_members_step_over_read_only_elements_answers_no_place
// [iter-hands-out] Over read-only elements a member's step answers what it
// walks, read-only, as a fn's does.
struct Player canbe Mut { hp: Int }

effect Peeker {
    fn peek(p: Mut ListIter<Player>(?l)) -> Emitted (Player in ?l) | Finished
    => p: Mut
}

fn look(team: List<Player>) [Peeker] -> Int => team {
    let it = iter(team)
    let c = peek(it)
    if c is Emitted {
        //~ type[Emitted (Player in team)]
        type?(c)
        return c.hp
    }
    return 0
}

//--- a_handler_member_handing_out_places_must_answer_one
// [iter-hands-out] [proj-readonly-return] A handler's member is checked
// against its declaration as a fn body is: one declared to hand out places
// in its walk's roots must answer what the walk hands out.
struct Player canbe Mut { hp: Int }

effect Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut
}

handler FreshStepper for Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut {
        let x = Mut Player { hp: 1 }
        //~ error[proj-readonly-return:not-derived]
        return emitted(x)
    }
}

//--- a_lending_members_handle_is_rooted_in_what_it_was_given
// [proj-root-subst] [proj-readonly-return] A locator member's result names
// its parameter (`in es`); the call roots it in its argument, whatever the
// caller calls it, and a change to the list poisons the handle.
struct Player canbe Mut { hp: Int }

effect Finder {
    fn find(es: List<Mut Player>) -> (Mut Player in es)?
    => es
}

fn heal(squad: Mut List<Mut Player>) [Finder] -> None => squad: Mut {
    let f = find(squad)
    if f is Mut Player {
        //~ type[Mut Player in squad]
        type?(f)
        f.hp = 30
    }
    add(squad, Mut Player { hp: 3 })
    //~ error[fate-poison:shared-root]
    if f is Mut Player { f.hp = 40 }
}

//--- a_platform_handled_members_step_hands_out_no_places
// [iter-hands-out] [platform-proj] A member some `platform handler` serves is
// host code at every call, and a host step answers host values, never
// places, as a `platform fn`'s does: what it answers is read only.
struct Player canbe Mut { hp: Int }

effect Stepper {
    fn step(p: Mut ListIter<Mut Player>(?l)) -> Emitted (Mut Player in ?l) | Finished
    => p: Mut
}

platform handler HostStepper() for Stepper

fn heal(squad: Mut List<Mut Player>) [Stepper] -> None => squad: Mut {
    let it = iter(squad)
    let b = step(it)
    if b is Emitted {
        //~ error[proj-handle:no-place-write]
        b.hp = 20
    }
}
