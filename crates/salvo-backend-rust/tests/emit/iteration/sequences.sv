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

fn iter(bag: Bag) -> Mut ListIter<Int> => bag {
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

//--- an_adaptors_place_written_is_refused
// [rs-iter-place] An adaptor over an iterator hands out the source's places
// too: written or lent to a writer, refused.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        //~ refused[rs-iter-place:unsupported]
        p.hp = 3
    }
}

//--- an_adaptors_place_lent_to_a_writer_is_refused
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None { p.hp = p.hp + 1 }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    for p in taking(iter(squad), 1) {
        //~ refused[rs-iter-place:unsupported]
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
// [rs-iter-place] A walk handed to `each_mut`: positions walked, the callback
// bound over the element and wrapped to resolve each against the root.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ emits: let __wr2__ = &mut squad;
    //~ emits: &mut |__f0_, __x0_, __b_| __wcb3__(__f0_, crate::seq::Path::resolve(*__x0_, &mut *__wr2__))
    each_mut(iter(squad), (p) -> { p.hp = 3 })
}

//--- each_mut_beside_a_second_callback_is_refused
// [rs-iter-place] Two callbacks over the elements would each hold the root.
struct Player canbe Mut { name: Str, hp: Int }

fn both<It, T>(it: Mut It(?i), f: (x: Mut T) -> None, g: (x: T) -> None, ?Next<It, proj(?e) Mut T>) -> None => it: Mut {
    for x in it {
        f(x)
        g(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    //~ refused[rs-iter-place:call]
    both(iter(squad), (p) -> { p.hp = 3 }, (p) -> {})
}

//--- a_writing_callback_over_an_adaptor_is_refused
// [rs-iter-place] Over an adaptor, or a walk bound first, the callback's
// places would be the adaptor's borrows: refused until the root bundle.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "ada", hp: 1 })
    // (one message, reported once for both calls)
    //~ refused[rs-iter-place:unsupported]
    each_mut(filtering(iter(squad), (q) -> q.hp < 5), (p) -> { p.hp = 3 })
    let it = iter(squad)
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
