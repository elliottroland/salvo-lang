// A list of writable projections is a list of positions, resolved against
// its root at each use [rs-pos-list] [proj-type-arg].

//--- filter_over_mut_elements_answers_positions
// [rs-pos-list] `filter` over a `List<Mut Player>` answers the indices of
// the elements that pass, and the loop writes the root's element through
// each: `squad[hurt[i]]`.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(squad: Mut List<Mut Player>) -> None {
    //~ emits: let mut hurt: Vec<usize> = { let __arg2__ = &(); crate::std_core_seq::List_filter::<usize, ()>(__arg2__, &(0..squad.len()).collect::<Vec<usize>>(),
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: for __pi3__ in 0..hurt.len() {
    for p in hurt {
        //~ emits: squad[hurt[__pi3__]].hp = 10i32;
        p.hp = 10
    }
}

//--- size_of_a_position_list_is_its_length
// [rs-pos-list] [platform-proj] `size` over a list of places is std's Salvo
// overload, rendered as any call: the list of positions is as long as the
// list of places.
struct Player canbe Mut { name: Str, hp: Int }

fn count_hurt(squad: Mut List<Mut Player>) -> Int {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: return crate::std_core_list::size_platform_(&hurt);
    return size(hurt)
}

//--- get_on_a_position_list_is_a_handle_into_the_root
// [rs-pos-list] An element taken by `get` is the position the list holds at
// that index, a handle into the list's root: std's `get` is a `Placed`
// locator, and over positions its place is the position stored there.
struct Player canbe Mut { name: Str, hp: Int }

fn heal_first(squad: Mut List<Mut Player>) -> None {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __h3__: usize = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(&hurt, 0i32).expect(
    let first = get(hurt, 0) ?: unreachable!()
    //~ emits: squad[__h3__].hp = 20i32;
    first.hp = 20
}

//--- a_canbe_proj_fn_takes_its_root_alongside
// [rs-canbe-proj] A fn over a slotted `List<T in ?root>` is emitted once, with a
// hidden root and `T` read through `Proj`; a list of positions passes its
// root, a list of owned values `()`.
struct Player canbe Mut { name: Str, hp: Int }

//~ emits: pub fn names<T: crate::lent::Own + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(xs: &Vec<T>, to_str: &mut dyn FnMut(&__E0_) -> String, __r0_: &__R0_) -> String {
fn names<T>(xs: List<T in ?root>, ?to_str: (T) -> Str) -> Str => xs {
    //~ emits: let to_str: &mut dyn FnMut(&T) -> String = &mut |__x0_| to_str(__x0_.elem(&*__r0_));
    let out = Mut Str()
    for x in xs {
        append(out, to_str(x))
    }
    return out
}

fn show(squad: Mut List<Mut Player>) -> Str {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: crate::main::names::<usize, Vec<crate::main::Player>, crate::main::Player>(&hurt,
    let a = names(hurt, to_str = (p) -> p.name)
    //~ emits: crate::main::names::<String, (), _>(&words,
    let words = List("x")
    let b = names(words)
    return a
}

//--- a_list_of_places_parameter_takes_its_root
// [rs-pos-list] A parameter that is a list of places in the caller's root
// takes that root alongside, `&mut`, and resolves each element against it.
struct Player canbe Mut { name: Str, hp: Int }

//~ emits: pub fn heal_all(ps: &mut Vec<usize>, __pr0_: &mut Vec<crate::main::Player>) {
fn heal_all(ps: List<Mut Player in ?root>) -> None {
    for p in ps {
        //~ emits: __pr0_[ps[__pi1__]].hp = 10i32;
        p.hp = 10
    }
}

fn heal(squad: Mut List<Mut Player>) -> None {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: crate::main::heal_all(&mut hurt, &mut *squad);
    heal_all(hurt)
}

//--- filter_over_mut_elements_passes_their_positions
// [rs-canbe-proj] The one `filter` over a list of `Mut` elements: the list is
// passed as its own positions, its root alongside, and the answer is the
// positions kept.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(squad: Mut List<Mut Player>) -> None {
    //~ emits: &(0..squad.len()).collect::<Vec<usize>>()
    let hurt = filter(squad, (p) -> p.hp < 5)
    for p in hurt {
        p.hp = 10
    }
}

//--- enumerating_a_position_list_walks_its_positions
// [rs-iter-place] [rs-canbe-proj] `for e in enumerate(hurt)`: std's own walk
// and step over the list of positions, each pair holding a position, which
// `e.elem` resolves at the root.
struct Player canbe Mut { name: Str, hp: Int }

fn show(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits:     let mut __pass__3_ = crate::std_core_list::enumerate::<usize>(&hurt);
    //~|     loop {
    //~|         let mut __step__4_ = crate::std_core_list::ListEnumerateIter_next(&mut __pass__3_);
    for e in enumerate(hurt) {
        //~ emits: squad[(*e.elem)].hp
        println(e.elem.hp)
    }
}

//--- an_enumerate_pair_over_positions_bound_again_resolves_the_same
// [rs-iter-place] The pair bound to another name is the same pair, its
// position resolved at the same root.
struct Player canbe Mut { name: Str, hp: Int }

fn show(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    for e in enumerate(hurt) {
        //~ emits: let mut f = e;
        let f = e
        //~ emits: squad[(*f.elem)].hp
        println("${f.index} ${f.elem.hp}")
    }
}

//--- an_enumerate_pair_over_positions_passed_whole_is_refused
// [rs-iter-place] [rs-canbe-proj] The pair holds a position, not the
// element: passed whole it would hand the position where the element is
// meant, so the walk is not held as positions, and a list of positions held
// inside a value is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn idx<T>(p: Enumerated<T in ?root>(?l)) [] -> Int {
    return p.index
}

fn show(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-canbe-proj:unsupported]
    for e in enumerate(hurt) {
        println(idx(e))
    }
}

//--- contains_over_a_position_list_takes_the_elements_position
// [rs-canbe-proj] An element taken beside a list of positions passes as its
// position in the list's root, read through the root as the list's are.
struct Player canbe Mut { name: Str, hp: Int }

fn has(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    let b = get(squad, 1) ?: unreachable!()
    //~ emits: crate::std_core_list::contains::<usize>(&hurt, __h
    println("${contains(hurt, b, eq = (x, y) -> x.name == y.name)}")
}

//--- contains_given_a_handle_into_another_root_is_refused
// [rs-canbe-proj] An element beside a list of positions must be a handle into
// the list's root; one into another list is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn has(squad: Mut List<Mut Player>, bench: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    let b = get(bench, 0) ?: unreachable!()
    //~ refused[rs-generic-proj:shape]
    println("${contains(hurt, b, eq = (x, y) -> x.name == y.name)}")
}

//--- enumerate_over_positions_kept_as_a_value_is_refused
// [rs-iter-place] [rs-canbe-proj] A walk of a list of positions is held as
// positions only where every use is one the emitter renders; bound again
// it would carry positions with no root.
struct Player canbe Mut { name: Str, hp: Int }

fn show(squad: Mut List<Mut Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-canbe-proj:unsupported]
    let it = enumerate(hurt)
    let again = it
    println("${size(hurt)}")
}

//--- an_element_of_a_read_only_list_handed_to_a_mut_callback_is_refused
// [rs-canbe-proj] Handing an element of a type parameter to a `Mut` callback
// walks the list mutably on Rust, which a read-only `List<T>` cannot be.
// Kotlin runs it.
struct Player canbe Mut { hp: Int }

fn each_mut<T>(xs: List<T in ?root>, f: (x: Mut T) -> None) -> None => xs {
    for x in xs {
        //~ refused[rs-canbe-proj:elem-written]
        f(x)
    }
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 5 })
    let hurt = filter(squad, (p) -> p.hp < 3)
    each_mut(hurt, (p) -> { p.hp = 9 })
    println("${size(squad)}")
}

//--- get_on_a_position_list_indexes_it
// [rs-pos-list] [platform-proj] `get(hurt, i)` is std's platform `get`, a
// `Placed` locator as `last` is: over positions, each answers the position
// stored there (O(1), no loop).
struct Player canbe Mut { name: Str, hp: Int }

fn heal(squad: Mut List<Mut Player>, i: Int) -> None {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __h3__: Option<usize> = crate::std_core_list::List_get_platform_::<_, crate::seq::Stored>(&hurt, i);
    let p = get(hurt, i) ?: return
    p.hp = 10
    //~ emits: let __h6__: Option<usize> = crate::std_core_list::last::<_, crate::seq::Stored>(&hurt);
    let l = last(hurt) ?: return
    l.hp = 11
}

//--- idx_over_a_position_list_measures_the_positions
// [rs-pos-list] `i is Idx(hurt)` passes the positions to `Idx`'s
// `qualifies`, which only measures them, and the proven `get`, a `Placed`
// locator, answers the stored position.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(squad: Mut List<Mut Player>, i: Int) -> None {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: crate::std_core_index::Idx__Int_qualifies_::<Vec<usize>>(i, &hurt,
    if i is Idx(hurt) {
        //~ emits: let __h3__: usize = crate::std_core_list::Idx_get::<_, crate::seq::Stored>(&hurt, i);
        let p = get(hurt, i)
        p.hp = 30
    }
}

//--- a_pick_with_its_natural_body_answers_a_borrow
// [rs-slot-root] `pick`'s slot is a top-level lent parameter: it takes no
// root, and given read-only projections its `T` is the borrow, each
// argument lent as the borrow `&X` (its `Ref`) and the answer the borrow. (A body answering
// `copy(a)` there is the checker's `proj-type:owned-value`.)
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn one(squad: List<Player>, c: Bool) [use] -> None {
    use StdConsole()
    let a = get(squad, 0) ?: return
    let b = get(squad, 1) ?: return
    //~ emits:     let mut w: &crate::main::Player = crate::main::pick::<&crate::main::Player>(a, b, c);
    let w = pick(a, b, c)
    println(w.name)
}

//--- a_pick_written_through_answers_a_position
// [rs-slot-root] Written through, the result is a position: `T` is the
// path type, the arguments are their positions, and the result is bound as
// a handle into their container.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn write(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let p = get(squad, 0)
    let q = get(squad, 1)
    if p is None { return }
    if q is None { return }
    //~ emits:     let __h5__: usize = crate::pick::<usize>(__h3__, __h4__, c);
    //~|     squad[__h5__].hp = 9i32;
    let Some p_some = p
    let Some q_some = q
    let w = pick(p_some, q_some, c)
    w.hp = 9
}

fn main() -> None {
}

//--- a_pick_written_through_over_picked_elements_answers_a_position
// [rs-slot-root] [rs-pick-handle] An element taken with `?: return` is a
// handle, as one taken with `get` and `is`: a pick written through is handed
// its positions.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn write(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    //~ emits:     let __h1__: Option<usize> = crate::std_core_list::List_get_platform_::<_, crate::seq::Owned>(&*squad, 0i32);
    //~|     let __h3__: usize = match __h1__ { Some(__l2__) => __l2__, None => { return; } };
    let p = get(squad, 0) ?: return
    let q = get(squad, 1) ?: return
    //~ emits:     let __h7__: usize = crate::pick::<usize>(__h3__, __h6__, c);
    //~|     squad[__h7__].hp = 9i32;
    let w = pick(p, q, c)
    w.hp = 9
}

fn main() -> None {
}

//--- a_pick_written_through_over_nested_positions_is_refused
// [rs-slot-root] A position under another position (an element of a team's
// list, in a list of teams) is no single `usize`: refused (Kotlin runs it).
struct Player canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { members: Mut List<Mut Player> }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn write(teams: Mut List<Mut Team>, c: Bool) -> None => teams: Mut {
    let t = get(teams, 0)
    if t is None { return }
    let Some t_some = t
    let p = get(t_some.members, 0)
    let q = get(t_some.members, 1)
    if p is None { return }
    if q is None { return }
    //~ refused[rs-slot-root:position]
    let Some p_some = p
    let Some q_some = q
    let w = pick(p_some, q_some, c)
    w.hp = 9
}

fn main() -> None {
}

//--- a_bare_t_beside_a_read_only_slot_is_lent_as_the_borrow
// [rs-slot-root] Read only, a bare `T` beside the slot is lent as the
// borrow (`&X`, its `Ref`) and a callback over `T` takes it; no root. A fn value over
// `T` answering no `T` is no refusal.
struct Player canbe Mut { name: Str, hp: Int }

fn hp_or<T>(a: (T in ?r)?, d: T, f: (x: T) -> Int) -> Int {
    if a is None {
        return f(d)
    }
    let Some a_some = a
    return f(a_some)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    //~ emits: crate::hp_or::<&crate::Player>(
    //~ emits: &crate::Player { name: String::from("d"), hp: 5i32 }, &mut |mut p| -> i32 {
    println(hp_or(get(squad, 1), Mut Player { name: "d", hp: 5 }, (p) -> p.hp))
}

//--- a_bare_t_consumed_beside_a_slot_is_refused
// [rs-slot-root] A bare `T` the callee consumes needs an element of its
// own, which a borrow is not (Kotlin runs it and prints `9`).
struct Player canbe Mut { name: Str, hp: Int }

fn hp_take<T>(a: (T in ?r)?, d: T, f: (x: T) -> Int) -> Int => !d {
    if a is None {
        return f(d)
    }
    let Some a_some = a
    return f(a_some)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    //~ refused[rs-slot-root:element]
    println(hp_take(get(squad, 1), Mut Player { name: "d", hp: 5 }, (p) -> p.hp))
}

//--- a_struct_field_holding_positions_is_refused
// [rs-pos-list] A field holding a list of positions would need its root
// beside it, which a struct does not carry yet: refused at the struct
// (Kotlin runs it, run/types/written_positions.sv).
struct Player canbe Mut { name: Str, hp: Int }

//~ refused[rs-pos-list:unsupported]
struct Hold(e) {
    items: Mut List<Mut Player in e>
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let hold = Hold(squad) { items: filter(squad, (p) -> p.hp < 50) }
    println(size(hold.items))
}

//--- an_optional_field_holding_positions_is_refused
// [rs-pos-list] The same for a list of positions held deeper in a field's
// type.
struct Player canbe Mut { name: Str, hp: Int }

//~ refused[rs-pos-list:unsupported]
struct Hold(e) {
    items: (Mut List<Mut Player in e>)?
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let hold = Hold(squad) { items: filter(squad, (p) -> p.hp < 50) }
    //~ refused[rs-pos-list:unsupported]
    let n = hold.items ?: return
    println(size(n))
}

//--- a_list_of_positions_given_to_a_lambda_is_refused
// [rs-pos-list] A lambda's parameter takes no root, so the positions it is
// given cannot be resolved (Kotlin runs it, run/types/written_positions.sv).
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let hurt = filter(squad, (p) -> p.hp < 50)
    let heal = (h: Mut List<Mut Player in squad>) -> size(h)
    //~ refused[rs-pos-list:unsupported]
    println(heal(hurt))
}

//--- a_fn_type_taking_positions_is_refused
// [rs-pos-list] A fn type's parameter takes no root either: a struct field
// of that type is refused at the struct, and a fn value given a list of
// positions at the call (Kotlin runs `apply`, run/types/written_positions.sv).
struct Player canbe Mut { name: Str, hp: Int }

//~ refused[rs-pos-list:unsupported]
struct Meter(e) {
    f: (h: Mut List<Mut Player in e>) -> Int
}

fn apply(squad: List<Mut Player>, hurt: Mut List<Mut Player in squad>, f: (h: Mut List<Mut Player in squad>) -> Int) -> Int {
    //~ refused[rs-pos-list:unsupported]
    return f(hurt)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let hurt = filter(squad, (p) -> p.hp < 50)
    println(apply(squad, hurt, (h: Mut List<Mut Player in squad>) -> size(h)))
}

//--- two_lists_of_positions_in_two_roots_take_a_root_each
// [rs-slot-root] [rs-canbe-proj] Two list slots, one group each: each takes
// its own hidden root, and the call passes the root its positions are in.
struct Player canbe Mut { name: Str, hp: Int }

//~ emits: (xs: &mut Vec<T>, ys: &mut Vec<U>, f: &mut dyn FnMut(&mut __E0_, &mut __E1_), __r0_: &mut __R0_, __r1_: &mut __R1_) {
fn zip_heal<T, U>(xs: Mut List<T in ?a>, ys: Mut List<U in ?b>, f: (x: Mut T, y: Mut U) -> None) -> None {
    for i in range(0, size(xs)) {
        let x = get(xs, i)
        let y = get(ys, i)
        if x is None { return }
        if y is None { return }
        let Some x_some = x
        let Some y_some = y
        f(x_some, y_some)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let team = Mut List(Mut Player { name: "di", hp: 3 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let tired = filter(team, (p) -> p.hp < 5)
    //~ emits:     }, &mut squad, &mut team);
    zip_heal(hurt, tired, (a, b) -> {
        a.hp = a.hp + 10
        b.hp = b.hp + 20
    })
}

//--- two_lists_of_positions_in_one_root_written_through_are_refused
// [rs-slot-root] Two list slots bound to positions in one container, written
// through: one hidden root each would be two borrows of `squad`, one `&mut`
// (Kotlin runs it).
struct Player canbe Mut { name: Str, hp: Int }

fn zip_heal<T, U>(xs: Mut List<T in ?a>, ys: Mut List<U in ?b>, f: (x: Mut T, y: Mut U) -> None) -> None {
    for i in range(0, size(xs)) {
        let x = get(xs, i)
        let y = get(ys, i)
        if x is None { return }
        if y is None { return }
        let Some x_some = x
        let Some y_some = y
        f(x_some, y_some)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let fine = filter(squad, (p) -> p.hp > 5)
    //~ refused[rs-slot-root:shared]
    zip_heal(hurt, fine, (a, b) -> {
        a.hp = a.hp + 10
        b.hp = b.hp + 20
    })
}

//--- one_variable_s_lists_of_positions_in_two_roots_are_refused
// [rs-slot-root] Two lists of one rooted variable, given positions in two
// containers: the variable's one hidden root cannot be both, and resolving
// `team`'s positions in `squad` would write the wrong player (Kotlin runs
// it).
struct Player canbe Mut { name: Str, hp: Int }

fn heal_both<T>(xs: Mut List<T in ?a>, ys: Mut List<T in ?b>, g: (x: Mut T) -> None) -> None {
    for i in range(0, size(xs)) {
        let x = get(xs, i) ?: return
        g(x)
    }
    for i in range(0, size(ys)) {
        let y = get(ys, i) ?: return
        g(y)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let team = Mut List(Mut Player { name: "di", hp: 3 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let tired = filter(team, (p) -> p.hp < 5)
    //~ refused[rs-slot-root:two-roots]
    heal_both(hurt, tired, (a) -> { a.hp = a.hp + 10 })
}

//--- a_read_only_list_of_positions_whose_elements_are_written_is_refused
// [rs-canbe-proj] `xs` is a read-only list, a `&Vec`, so the element handed
// to the writing callback cannot be lent `&mut` (the Kotlin backend runs
// it; the `Mut List<…>` form renders, above).
struct Player canbe Mut { name: Str, hp: Int }

fn zip_heal<T, U>(xs: List<T in ?a>, ys: List<U in ?b>, f: (x: Mut T, y: Mut U) -> None) -> None {
    for i in range(0, size(xs)) {
        let x = get(xs, i)
        let y = get(ys, i)
        if x is None { return }
        if y is None { return }
        //~ refused[rs-canbe-proj:elem-written]
        //~ refused[rs-canbe-proj:elem-written]
        let Some x_some = x
        let Some y_some = y
        f(x_some, y_some)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let team = Mut List(Mut Player { name: "di", hp: 3 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let tired = filter(team, (p) -> p.hp < 5)
    zip_heal(hurt, tired, (a, b) -> {
        a.hp = a.hp + 10
        b.hp = b.hp + 20
    })
}

//--- a_list_of_places_rooted_in_another_parameter_takes_no_hidden_root
// [rs-pos-list] `hurt`'s positions are in `squad`, a parameter of the same
// fn: they resolve there, and the call passes `squad` once.
struct Player canbe Mut { name: Str, hp: Int }

//~ emits: pub fn count(squad: &mut Vec<crate::Player>, hurt: &mut Vec<usize>) -> i32 {
fn count(squad: List<Mut Player>, hurt: Mut List<Mut Player in squad>) -> Int {
    for p in hurt { p.hp = p.hp + 100 }
    return size(hurt)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ann", hp: 3 }, Mut Player { name: "bo", hp: 90 })
    let hurt = filter(squad, (p) -> p.hp < 50)
    //~ emits: crate::count(&mut squad, &mut hurt)
    let _n = count(squad, hurt)
}
