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
    //~ emits: map__List_Fn_::<i32, i32, (), (), _>(&(), &xs, &mut |mut __leff0_, mut n| -> i32 {
    //~|         i32::wrapping_mul(*n, 2i32)
    let doubled = map(xs, (n) -> n * 2)
    //~ emits: reduce__List_A_Fn_::<i32, i32, (), (), _>(&(), &xs, 0i32, &mut |mut __leff0_, mut a, mut b| -> i32 {
    //~|         i32::wrapping_add(*a, *b)
    let sum = reduce(xs, 0, (a, b) -> a + b)
    //~ emits: filter__List_Fn_::<i32, (), (), _>(&(), &xs, &mut |mut __leff0_, mut n| -> bool {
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
// borrow.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 1 }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    for p in iter(squad) {
        //~ emits:     let __ps1__: Vec<usize> = (0..squad.len()).collect();
        //~|     let mut __pass__1_ = crate::std_core_list::iter::<usize, (), _>(&__ps1__, &());
        //~ emits:             squad[*__emitted__3_].hp = 3i32;
        p.hp = 3
    }
    for p in iter(squad) {
        //~ emits:             crate::heal(&mut squad[*__emitted__6_]);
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
    //~ emits: crate::std_core_seq::filtering(crate::std_core_list::iter::<usize, (), _>(&__ps1__, &()), move |__f0_, __x0_, __b_| __wcb2__(__f0_, crate::seq::Path::resolve_ref(*__x0_, &*__b_)), move |__p0_, __p1_, __b_| crate::std_core_list::next__ListIter_(&mut *__p1_), &squad)
    //~ emits: let mut __step__2_ = crate::std_core_seq::next__Filtering_(&(), &mut __pass__1_, &squad);
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        //~ emits: squad[*__emitted__3_].hp = 3i32;
        p.hp = 3
    }
}

//--- an_adaptors_place_lent_to_a_writer_is_a_position
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 1 }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    for p in taking(iter(squad), 1) {
        //~ emits: crate::heal(&mut squad[*__emitted__3_]);
        heal(p)
    }
}

//--- a_next_result_written_is_a_position
// [rs-iter-place] What `next` answers over a walk held as positions is a
// borrow of a position, and the narrowed element a handle at it.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    let it = iter(squad)
    let a = next(it)
    //~ emits:     let mut a = crate::std_core_list::next__ListIter_(&mut it);
    if a is Emitted {
        //~ emits:         squad[*a__1_].hp = 3i32;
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
    //~ emits: &mut |__f0_, __x0_, __b_| __wcb2__(__f0_, crate::seq::Path::resolve(*__x0_, &mut *__b_)), &mut |__p0_, __p1_, __b_| crate::std_core_list::next__ListIter_(&mut *__p1_), &mut squad); __wv_ }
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

//--- a_walk_of_ones_own_writing_its_places_is_refused
// [rs-iter-place] [iter-hands-out] A step of any name over a walk other than
// a list's: its places are read through the walk's borrow, as a `next`'s
// would be, so a write through one is refused.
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
