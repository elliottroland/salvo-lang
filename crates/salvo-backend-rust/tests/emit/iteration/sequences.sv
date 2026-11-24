// [rs-seq] [seq-iterator] [implicit-group] The sequence functions on the Rust backend.

//--- sequence_functions_lower_to_helpers
// The same source and stdout as the Kotlin backend's
// `kotlinc_compiles_and_runs_sequences`: `map`/`filter`/`reduce` over a `List`
// (the intrinsic fast path), and over the *passes* an array, a `Str`, an origin
// and a struct of the program's own hand out — `iter` written at each use site
// [seq-iterator].
//
// [rs-seq] The `List` fast paths are std functions (`filter` a platform fn),
// whose parameter types are what give a callback its expected type.
// [implicit-intrinsic] The generic overload's implicit `iter` arrives as an
// adapter closure whose body is the *intrinsic's own lowering*: emitting
// `iter(__i0)` would name the generated `iter` **module** (E0423).
struct Bag {
    items: List<Int>
}

fn iter(bag: Bag) -> Mut ListIter<Int>(bag) => bag {
    return iter(bag.items)
}

fn double(n: Int) -> Int {
    return n * 2
}

struct Naturals {
    from: Int
}

fn naturals(from: Int) -> Naturals {
    return Naturals {from: from}
}

iter fn iter(n: Naturals) -> Emitted Int | Finished {
    state NaturalsIter2 {
        at = n.from
    }
    if at >= n.from + 4 {
        return finished()
    }
    let v = copy(at)
    at = at + 1
    return emitted(v)
}

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2, 3, 4)
    //~ emits: map__List_Fn_::<i32, i32, ()>(&(), &xs, &mut |mut __leff0_, mut n| -> i32 {
    //~|         i32::wrapping_mul(*n, 2i32)
    let doubled = map(xs, (n) -> n * 2)
    //~ emits: reduce__List_A_Fn_::<i32, i32, ()>(&(), &xs, 0i32, &mut |mut __leff0_, mut a, mut b| -> i32 {
    //~|         i32::wrapping_add(*a, *b)
    let sum = reduce(xs, 0, (a, b) -> a + b)
    //~ emits: filter__List_Fn_::<i32, ()>(&(), &xs, &mut |mut __leff0_, mut n| -> bool {
    //~|         (*n > 2i32)
    let big = filter(xs, (n) -> n > 2)
    println("list: ${size(doubled)} ${sum} ${size(big)}")
    // A named fn as the callback wraps in an adapter: a fn item's own
    // convention is by value, and `map` hands it `&T` [fn-contract]; the
    // adapter also takes the empty effect pack `map` passes [effect-var].
    //~ emits: (&(), &xs, &mut |mut __fx0_, mut __a0_| -> i32 {
    //~|         crate::double(*__a0_)
    let named = map(xs, double)
    println("named: ${size(named)}")
    let arr = array_of(10, 20, 30)
    let arr_sum = reduce(iter(copy(arr)), 0, (a, b) -> a + b)
    let arr_mapped = map(iter(arr), (n) -> n + 1)
    println("array: ${arr_sum} ${size(arr_mapped)}")
    let hello = "hello"
    let letters = filter(iter(hello), (c) -> c == 'l')
    println("chars: ${size(letters)}")
    // [iter-fn] A pass subject reaches the generic overload through its `iter`,
    // and the `next` the checker resolved arrives as the implicit argument.
    //~ emits: NaturalsIter2
    let lazy_sum = reduce(iter(naturals(1)), 0, (a, b) -> a + b)
    let tripled = map(xs, (n) -> n * 3)
    let chained = filter(iter(tripled), (n) -> n > 6)
    println("iter: ${lazy_sum} ${size(chained)}")
    let names = List("ann", "bob", "carol")
    let lens = map(names, (n) -> size(n))
    let long = filter(names, (n) -> size(n) > 3)
    println("names: ${size(lens)} ${size(long)}")
    let bag = Bag {items: List(5, 6)}
    println("bag: ${reduce(iter(bag), 0, (a, b) -> a + b)}")
    // [iter-mint] `for` over a *container of one's own*: the loop calls its
    // `iter` once and drives the pass that answers. Until 2026-09-09 the
    // checker recorded that mint and neither emitter made the call, so this
    // shape emitted code the target compiler rejected.
    // (a second bag, because this demo's `iter` *moves* its container — the
    // one above was consumed by the `reduce`.)
    let more = Bag {items: List(5, 6)}
    for n in more {
        println("bag element ${n}")
    }
}

//--- an_iterators_place_written_walks_positions
// [rs-iter-place] A walk whose places are written steps through positions in
// its source, each element a handle into it; a read-only walk keeps its
// borrow. Nothing is copied: the walk is made over the list and held apart
// from it, its view of the list an empty list, and each step makes it again
// over the list for that step only, answering the position by value.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 1 }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ !emits: (0..squad.len())
    //~ !emits: squad.clone()
    //~ !emits: squad.to_vec()
    for p in iter(squad) {
        //~ emits:     let __nil1__ = crate::seq::nil_of(&squad);
        //~|     let mut __pass__1_ = { let __w_ = crate::std_core_list::iter(&squad); crate::std_core_list::ListIter { items: &__nil1__, at: __w_.at } };
        //~ emits:         let mut __step__2_ = { let mut __w_ = crate::std_core_list::ListIter { items: &squad, at: __pass__1_.at }; let __s_ = crate::std_core_list::next__ListIter_(&mut __w_); __pass__1_.at = __w_.at; match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(crate::seq::index_in(&squad, __e_)), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } };
        //~ emits:             squad[__emitted__3_].hp = 3i32;
        p.hp = 3
    }
    for p in iter(squad) {
        //~ emits:             crate::heal(&mut squad[__emitted__6_]);
        heal(p)
    }
}

//--- an_adaptors_place_written_is_a_position
// [rs-iter-place] [rs-root-bundle] An adaptor over a walk of writable places
// walks their positions too: its callbacks resolve them in the bundle each
// step is handed (the root itself), and the element is a handle into it.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ !emits: (0..squad.len())
    //~ emits: crate::std_core_seq::filtering({ let __w_ = crate::std_core_list::iter(&squad); crate::std_core_list::ListIter { items: &__nil1__, at: __w_.at } }, move |__f0_, __x0_, __b_| __wcb2__(__f0_, crate::seq::Path::resolve_ref(&*__x0_, &*__b_)), move |__p0_, __p1_, __b_| { let mut __w_ = crate::std_core_list::ListIter { items: &*__b_, at: (*__p1_).at }; let __s_ = crate::std_core_list::next__ListIter_(&mut __w_); (*__p1_).at = __w_.at; match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(crate::seq::index_in(&*__b_, __e_)), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } }, &squad)
    //~ emits: let mut __step__2_ = crate::std_core_seq::next__Filtering_(&(), &mut __pass__1_, &squad);
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        //~ emits: squad[__emitted__3_].hp = 3i32;
        p.hp = 3
    }
}

//--- an_adaptors_place_lent_to_a_writer_is_a_position
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 1 }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    for p in taking(iter(squad), 1) {
        //~ emits: crate::heal(&mut squad[__emitted__3_]);
        heal(p)
    }
}

//--- a_next_result_written_is_a_position
// [rs-iter-place] What `next` answers over a walk held as positions is a
// position, by value, and the narrowed element a handle at it.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let it = iter(squad)
    let a = next(it)
    //~ emits:     let mut a = { let mut __w_ = crate::std_core_list::ListIter { items: &squad, at: it.at }; let __s_ = crate::std_core_list::next__ListIter_(&mut __w_); it.at = __w_.at; match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(crate::seq::index_in(&squad, __e_)), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } };
    if a is Emitted {
        //~ emits:         squad[a__1_].hp = 3i32;
        a.hp = 3
    }
}

//--- each_mut_wraps_its_callback
// [rs-iter-place] [rs-slot-root] A walk handed to `each_mut`: positions
// walked, the root passed as its group's hidden root, and the callback bound
// over the element and wrapped to resolve each position in it.
struct Player canbe Mut { name: Str, hp: Int }

//~ emits(std/core/seq.rs): pub fn each_mut<It, T: Clone, E: Clone, __R0_>(e_: &E, it: &mut It, f: &mut dyn FnMut(&E, &mut T, &mut __R0_), next: &mut dyn FnMut(&E, &mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>, __r0_: &mut __R0_) {
fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ emits: &mut |__f0_, __x0_, __b_| __wcb2__(__f0_, crate::seq::Path::resolve(&*__x0_, &mut *__b_)), &mut |__p0_, __p1_, __b_| { let mut __w_ = crate::std_core_list::ListIter { items: &*__b_, at: (*__p1_).at }; let __s_ = crate::std_core_list::next__ListIter_(&mut __w_); (*__p1_).at = __w_.at; match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(crate::seq::index_in(&*__b_, __e_)), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } }, &mut squad); __wv_ }
    each_mut(iter(squad), (p) -> { p.hp = 3 })
}

//--- two_callbacks_over_the_elements_share_the_bundle
// [rs-root-bundle] Two callbacks over the elements, one writing: neither holds
// the root, each is handed the bundle.
struct Player canbe Mut { name: Str, hp: Int }

fn both<It, T>(it: Mut It(?i), f: (x: Mut T) -> None, g: (x: T) -> None, ?Next<It, proj(?e) Mut T>) -> None => it: Mut {
    for x in it {
        f(x)
        g(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ emits: pub fn both<It: Clone, T: Clone, __R0_>(it: &mut It, f: &mut dyn FnMut(&mut T, &mut __R0_), g: &mut dyn FnMut(&T, &__R0_), next: &mut dyn FnMut(&mut It, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>, __r0_: &mut __R0_) {
    //~ emits: f(&mut x, &mut *__r0_);
    //~ emits: g(&x, &*__r0_);
    both(iter(squad), (p) -> { p.hp = 3 }, (p) -> {})
}

//--- a_writing_callback_over_an_adaptor_has_one_bundle_entry
// [rs-root-bundle] Over an adaptor of a walk, the adaptor's slot and the
// element's both bind `squad`: one root, passed once, as the bundle.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ emits: &mut |__p0_, __p1_, __b_| crate::std_core_seq::next__Filtering_(&(), &mut *__p1_, &*__b_), &mut squad); __wv_ }
    each_mut(filtering(iter(squad), (q) -> q.hp < 5), (p) -> { p.hp = 3 })
    let it = iter(squad)
    //~ emits: crate::std_core_seq::each_mut(&(), &mut it,
    each_mut(it, (p) -> { p.hp = 4 })
}

//--- a_read_only_next_over_a_walk_renders
// [rs-iter-place] A walk only read is no walk call.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let a = next(iter(squad))
    //~ emits:     if matches!(a, crate::unions::Union2::U1(_)) {
    if a is Emitted { println(a.name) }
}

//--- a_held_walk_of_positions_inside_a_wrapped_callback_is_refused
// [rs-iter-place] [rs-canbe-proj] The walk call's own argument is exempt from
// the "held inside a value" refusal; a call inside its callback is not.
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let others = Mut List(Mut Player { name: "bo", hp: 2 })
    let hurt = filter(others, (q) -> q.hp < 5)
    each_mut(iter(squad), (p) -> {
        //~ refused[rs-canbe-proj:unsupported]
        for q in iter(hurt) { println(q.name) }
        p.hp = 1
    })
}

//--- an_adaptor_over_a_walk_bound_first_is_refused
// [rs-iter-place] An adaptor over a walk bound first keeps the walk's borrow:
// a write through its elements is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let it = iter(squad)
    for p in filtering(it, (q) -> q.hp < 5) {
        //~ refused[rs-iter-place:unsupported]
        p.hp = 3
    }
}

//--- two_walks_of_places_in_one_call_are_refused
// [rs-iter-place] [rs-slot-root] Two walks of writable places, one hidden
// root each: the call builds one walk of positions only.
struct Player canbe Mut { name: Str, hp: Int }

fn two<I, J, T, U>(a: Mut I(?i), b: Mut J(?j), f: (x: Mut T) -> None, ?Next<I, proj(?e) Mut T>, ?Next<J, proj(?g) U>) -> None => a: Mut, b: Mut {
    for x in a {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let team = Mut List(Mut Player { name: "bo", hp: 2 })
    //~ refused[rs-iter-place:call]
    two(iter(squad), iter(team), (p) -> { p.hp = 1 })
}

//--- a_fn_stepping_two_iterators_takes_a_root_per_group
// [rs-slot-root] Two slot groups that take a parameter, `{?i, ?e}` and
// `{?j, ?g}`: each fn type takes the root of the groups whose variables it
// mentions, and only those. Declared, not called (the call is refused
// above).
struct Player canbe Mut { name: Str, hp: Int }

//~ emits: pub fn two<I: Clone, J: Clone, T: Clone, U: Clone, __R0_, __R1_>(a: &mut I, b: &mut J, f: &mut dyn FnMut(&mut T, &mut __R0_), next: &mut dyn FnMut(&mut I, &__R0_) -> crate::unions::Union2<T, crate::std_core_iterator::Finished>, next__1: &mut dyn FnMut(&mut J, &__R1_) -> crate::unions::Union2<U, crate::std_core_iterator::Finished>, __r0_: &mut __R0_, __r1_: &__R1_) {
//~ emits:             f(&mut x, &mut *__r0_);
fn two<I, J, T, U>(a: Mut I(?i), b: Mut J(?j), f: (x: Mut T) -> None, ?Next<I, proj(?e) Mut T>, ?Next<J, proj(?g) U>) -> None => a: Mut, b: Mut {
    for x in a {
        f(x)
    }
}

fn main() -> None {
}

//--- a_fn_stepping_two_iterators_is_refused_at_its_call
// [rs-slot-root] [rs-root-bundle] A call to a fn with two groups that take a
// root, over walks of no positions: each group would be handed its own root
// and its own closures, which the Rust backend does not build (Kotlin runs
// it).
fn two<I, J, T, U>(a: Mut I(?i), b: Mut J(?j), f: (x: T) -> Int, ?Next<I, proj(?e) T>, ?Next<J, proj(?g) U>) -> Int => a: Mut, b: Mut {
    let n = 0
    for x in a {
        n = n + f(x)
    }
    return n
}

fn main() -> None {
    let xs = List(1, 2)
    let ys = List("a")
    //~ refused[rs-root-bundle:unsupported]
    let _n = two(iter(xs), iter(ys), (n) -> n)
}

//--- a_fn_stepping_two_iterators_is_refused_beside_one_walk_of_places
// [rs-slot-root] [rs-root-bundle] The same with one walk of writable places
// and one of plain values: the walk would be handed as the first group's
// root, and the second group's left with none.
struct Player canbe Mut { name: Str, hp: Int }

fn two<I, J, T, U>(a: Mut I(?i), b: Mut J(?j), f: (x: Mut T) -> None, ?Next<I, proj(?e) Mut T>, ?Next<J, proj(?g) U>) -> None => a: Mut, b: Mut {
    for x in a {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ refused[rs-root-bundle:unsupported]
    two(iter(squad), iter(List(1, 2)), (p) -> { p.hp = 7 })
}

//--- a_walk_of_ones_own_writes_through_positions
// [rs-iter-place] [iter-hands-out] Which walk is made over positions is read
// off the maker's signature, not its name: `walk` takes a list of a type
// parameter's elements and answers a struct rooted in it whose fields view
// the list or are scalars, as std's `iter` does, so a bound walk of it whose
// places are written is held apart from the list and stepped by `step` (any
// name: [iter-hands-out]) over it, as std's walk is.
struct Player canbe Mut { name: Str, hp: Int }

struct Walk<T>(l) canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn walk<T>(list: List<proj(?root) T>) [] -> Mut Walk<proj(?root) T>(list) => list {
    return Mut Walk<proj(root) T> { items: list, at: 0 }
}

fn step<T>(p: Mut Walk<proj(?root) T>(?l)) [] -> Emitted (proj(?l) proj(?root) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ !emits: (0..squad.len())
    //~ emits:     let mut w = { let __w_ = crate::walk::<_, (), _>(&squad, &()); crate::Walk { items: &__nil1__, at: __w_.at } };
    let w = walk(squad)
    //~ emits:     let mut a = { let mut __w_ = crate::Walk { items: &squad, at: w.at }; let __s_ = crate::step(&mut __w_); w.at = __w_.at; match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(crate::seq::index_in(&squad, __e_)), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } };
    let a = step(w)
    if a is Emitted {
        //~ emits:         squad[a__1_].hp = 50i32;
        a.hp = 50
    }
}

//--- a_walk_viewing_its_list_writable_keeps_its_borrow
// [rs-iter-place] A maker lending its list writable, whose walk views it
// writable (`proj(l) Mut List<T>`, a position on Rust, not a borrow), is no
// maker a walk of positions is made by: the walk keeps its borrow, and a
// write through what its step answers is refused (the Kotlin backend runs
// it).
struct Player canbe Mut { name: Str, hp: Int }

struct MWalk<T>(l) canbe Mut {
    items: proj(l) Mut List<T>
    at: Int
}

fn mwalk<T>(list: Mut List<proj(?root) T>) [] -> Mut MWalk<proj(?root) T>(list) => list: Mut {
    return Mut MWalk<proj(root) T> { items: list, at: 0 }
}

fn mstep<T>(p: Mut MWalk<proj(?root) T>(?l)) [] -> Emitted (proj(?l) proj(?root) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let w = mwalk(squad)
    let a = mstep(w)
    if a is Emitted {
        //~ refused[rs-iter-place:unsupported]
        a.hp = 50
    }
}

//--- a_walk_of_a_list_of_positions_copies_each_position_out
// [rs-iter-place] [rs-pos-list] A walk of a list of positions borrows that
// list (the root is another), and each step copies the position it answers
// out: one element shape, a position by value, over either kind of list.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    //~ emits:     let mut __pass__1_ = crate::std_core_list::reversed::<usize>(&hurt);
    //~ emits:         let mut __step__2_ = { let __s_ = crate::std_core_list::next__ListReversedIter_(&mut __pass__1_); match __s_ { crate::unions::Union2::U1(__e_) => crate::unions::Union2::U1(*__e_), crate::unions::Union2::U2(__f_) => crate::unions::Union2::U2(__f_) } };
    for p in reversed(hurt) {
        //~ emits:             squad[__emitted__3_].hp = 2i32;
        p.hp = 2
    }
}

//--- a_walk_of_ones_own_not_bound_writing_its_places_is_refused
// [rs-iter-place] [iter-hands-out] A walk stepped where it is made (not bound
// to a name) is not held as positions: its places are read through the
// walk's borrow, as a `next`'s would be, so a write through one is refused.
struct Player canbe Mut { name: Str, hp: Int }

struct Walk<T>(l) canbe Mut {
    items: proj(l) List<T>
    at: Int
}

fn walk<T>(list: List<proj(?root) T>) [] -> Mut Walk<proj(?root) T>(list) => list {
    return Mut Walk<proj(root) T> { items: list, at: 0 }
}

fn step<T>(p: Mut Walk<proj(?root) T>(?l)) [] -> Emitted (proj(?l) proj(?root) T) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let a = step(walk(squad))
    if a is Emitted {
        //~ refused[rs-iter-place:unsupported]
        a.hp = 50
    }
}

//--- a_step_not_generic_in_its_walk_writing_its_places_is_refused
// [rs-iter-place] [iter-hands-out] A step over a list's walk at one element
// type cannot be handed the walk of positions Rust holds: the walk keeps its
// borrow, and a write through what the step answers is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn step(p: Mut ListIter<Mut Player>(?l)) [] -> Emitted (proj(?l) Mut Player) | Finished => p: Mut {
    return next(p)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let it = iter(squad)
    let a = step(it)
    if a is Emitted {
        //~ refused[rs-iter-place:unsupported]
        a.hp = 50
    }
}

//--- a_step_answering_an_optional_writing_its_places_is_refused
// [rs-iter-place] [iter-hands-out] A fn handing out places that is no step
// (`(proj(?l) T)?`, not `Emitted T | Finished`) is not one a walk of
// positions is stepped by: the walk keeps its borrow, and a write through
// what it answers is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn here<T>(p: Mut ListIter<proj(?root) T>(?l)) [] -> (proj(?l) proj(?root) T)? => p: Mut {
    return get(p.items, p.at)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let it = iter(squad)
    let o = here(it)
    if o is Player {
        //~ refused[rs-iter-place:unsupported]
        o.hp = 3
    }
}

//--- a_function_over_any_source_lends_the_elements
// [rs-generic-proj] [iter-group] A generic body over a source the call gives
// (`?Iter<C, It, T>`) reads its elements as borrows of the caller's list.
struct Player canbe Mut { hp: Int }

fn total<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let sum = 0
    for x in c {
        sum = sum + f(x)
    }
    return sum
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    //~ emits(main.rs): crate::total::<Vec<crate::Player>, crate::std_core_list::ListIter<'_, crate::Player>, &crate::Player>(&squad,
    let _n = total(squad, (p) -> p.hp)
}

//--- a_function_over_a_list_of_positions_is_refused
// [rs-generic-proj] [iter-group] A list of positions given as a generic
// source would be walked as the positions themselves.
struct Player canbe Mut { hp: Int }

fn total<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let sum = 0
    for x in c {
        sum = sum + f(x)
    }
    return sum
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-generic-proj:shape]
    let _n = total(hurt, (p) -> p.hp)
}

//--- a_generic_for_writing_a_source_is_refused
// [rs-iter-place] [iter-group] A generic body writing the elements of a
// source it mints its walk from: the walk holds a borrow, not positions.
struct Player canbe Mut { hp: Int }

fn each_in<C, It, T>(c: C(?s), f: (x: Mut T) -> None, ?Iter<C, It, proj(?e) Mut T>) -> None => c, f {
    for x in c {
        //~ refused[rs-iter-place:unsupported]
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    each_in(squad, (p) -> { p.hp = 10 })
}

//--- a_function_over_two_sources_is_refused
// [rs-generic-proj] [iter-group] Two sources of one variable bind no places
// (the checker leaves the elements' roots unsaid), and an unsaid writable
// element has no container to stand in.
struct Player canbe Mut { hp: Int }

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
    //~ refused[rs-generic-proj:shape]
    let _n = both(squad, other, (p) -> p.hp)
}
