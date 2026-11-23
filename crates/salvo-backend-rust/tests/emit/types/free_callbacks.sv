// [rs-generic-proj] A type variable no slot is written over, bound to a
// projection the call's arguments hold as positions (or that the callee
// writes), is bound to the position's path type; each fn value over it is
// built at the call over the position, resolving it in the root it
// captures. Run data: `types/free_callbacks.sv`.

//--- a_list_consumer_over_positions_takes_the_path_type
struct Player canbe Mut { name: Str, hp: Int }

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: crate::count_owned::<usize>(&hurt)
    println(count_owned(hurt))
}

//--- a_writable_element_in_the_signature_forces_the_position
// `List<Mut T>` and `(x: Mut T)` bind `T` read-only (the checker splits the
// `Mut` off), but the signature writes through it.
struct Player canbe Mut { name: Str, hp: Int }

fn bump<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: crate::bump::<usize>(&mut hurt, &mut |x| {
    //~|         let mut x: usize = *x;
    //~|         squad[x].hp = i32::wrapping_add(squad[x].hp, 100i32);
    bump(hurt, (x) -> { x.hp = x.hp + 100 })
}

//--- a_handle_beside_positions_is_passed_as_its_position
struct Player canbe Mut { name: Str, hp: Int }

fn two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int {
    let n = f(x)
    for y in xs { n = n + f(y) }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let h = get(squad, 1) ?: unreachable!()
    //~ emits: crate::two::<usize>(&hurt, &__h1__, &mut |p| -> i32 {
    println(two(hurt, h, (p) -> p.hp))
}

//--- a_borrow_beside_positions_written_is_refused
// A parameter `p: proj(?r) Mut Player` is a borrow on Rust; `List<Mut T>`
// makes `T` the position. Declared only: the checker refuses every call of
// `inner2` (Kotlin runs the program).
struct Player canbe Mut { name: Str, hp: Int }

fn bw<T>(xs: List<Mut T>, x: T, f: (y: Mut T, z: T) -> None) -> None {
    for y in xs { f(y, x) }
}

fn inner2(p: proj(?r) Mut Player, ps: List<proj(?r) Mut Player>) -> None {
    //~ refused[rs-generic-proj:two-reps]
    bw(ps, p, (y, z) -> { y.hp = z.hp })
}

fn main() -> None {
}

//--- a_borrow_beside_positions_read_is_refused
// Read only, `ps` could be made a list of borrows, at the cost of a copy;
// not built.
struct Player canbe Mut { name: Str, hp: Int }

fn two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int {
    let n = f(x)
    for y in xs { n = n + f(y) }
    return n
}

fn inner(p: proj(?r) Mut Player, ps: List<proj(?r) Mut Player>) -> Int {
    //~ refused[rs-generic-proj:two-reps]
    return two(ps, p, (q) -> q.hp)
}

fn main() -> None {
}

//--- the_other_arguments_are_evaluated_before_the_callbacks
// A closure over `squad` is built after every other argument has been
// evaluated, in order: a read of `squad` after a writing callback, and a
// write of it after a reading one.
struct Player canbe Mut { name: Str, hp: Int }

fn each<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, n: Int) -> Int {
    for x in xs { f(x) }
    return n
}

fn keep_n<T>(xs: List<T>, f: (x: T) -> Bool, n: Int) -> Int {
    let k = 0
    for x in xs { if f(x) { k = k + 1 } }
    return k + n
}

fn grow(squad: Mut List<Mut Player>) -> Int {
    add(squad, Mut Player { name: "d", hp: 0 })
    return size(squad)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __arg1__ = crate::std_core_list::size_platform_::<crate::Player>(&squad); crate::each::<usize>(&mut hurt, &mut |p| {
    println(each(hurt, (p) -> { p.hp = 10 }, size(squad)))
    //~ emits: let __arg3__ = crate::grow(&mut squad); crate::keep_n::<usize>(&hurt, &mut |q| -> bool {
    println(keep_n(hurt, (q) -> q.hp < 2, grow(squad)))
}

//--- a_parameter_assigned_whole_is_a_copy_rebound
// The lambda holds a copy of the position, so `x = h` rebinds the copy, and
// `hurt` keeps its positions. (Kotlin cannot render a lambda's parameter
// assigned: ROADMAP §0ce.)
struct Player canbe Mut { name: Str, hp: Int }

fn bump<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let h = get(squad, 1) ?: unreachable!()
    //~ emits:         x = __h1__;
    //~|         squad[x].hp = 70i32;
    bump(hurt, (x) -> {
        x = h
        x.hp = 70
    })
}

//--- a_named_fn_and_a_computed_one_are_wrapped
struct Player canbe Mut { name: Str, hp: Int }

fn keep_if<T>(xs: List<T>, f: (x: T) -> Bool) -> Int {
    let n = 0
    for x in xs { if f(x) { n = n + 1 } }
    return n
}

fn below(k: Int) -> (p: Player) -> Bool {
    return (p) -> p.hp < k
}

fn label(p: Player) -> Str {
    return "${p.name}:${p.hp}"
}

fn show_all<T>(xs: List<T>, f: (x: T) -> Str) [Console] -> None {
    for x in xs { print(f(x)) }
    println("")
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __arg1__ = &mut { let __f_ = crate::below(2i32); move |__a0_: &crate::Player| __f_(__a0_) }; crate::keep_if::<usize>(&hurt, &mut |__x0_| (__arg1__)(&squad[*__x0_]))
    println(keep_if(hurt, below(2)))
    //~ emits: crate::show_all::<usize>(&__handle__2_, &hurt, &mut |__x0_| (&mut |__a0_: &crate::Player| crate::label(__a0_))(&squad[*__x0_]));
    show_all(hurt, label)
}

//--- a_callback_answering_its_element_answers_the_position
struct Player canbe Mut { name: Str, hp: Int }

fn lmap<T, U>(xs: List<T>, f: (x: T) -> U) -> List<U> {
    let out = Mut List<U>()
    for x in xs { add(out, f(x)) }
    return out
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: crate::lmap::<usize, usize>(&hurt, &mut |p| -> usize {
    //~|         let mut p: usize = *p;
    //~|         p
    println(size(lmap(hurt, (p) -> p)))
    //~ emits: crate::lmap::<usize, String>(&hurt, &mut |p| -> String {
    println(size(lmap(hurt, (p) -> p.name)))
}

//--- a_written_top_level_slot_builds_its_callbacks_at_the_call
struct Player canbe Mut { name: Str, hp: Int }

fn set_hp<T>(a: proj(?r) Mut T, f: (x: Mut T) -> None) -> None {
    f(a)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let h = get(squad, 1)
    if h is None { return }
    //~ emits: crate::set_hp::<usize>(&mut { __h2__ }, &mut |x| {
    //~|         let mut x: usize = *x;
    //~|         squad[x].hp = 66i32;
    set_hp(h, (x) -> { x.hp = 66 })
}

//--- a_writing_callback_beside_a_borrow_of_its_root_stays_refused
// The closure would capture `squad` `&mut` while `first` is lent as a
// borrow into it (RUST_RENDERING.md §7 clause 3).
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 0) ?: unreachable!()
    //~ refused[rs-generic-proj:unsupported]
    each_with(hurt, (p) -> { p.hp = 1 }, first)
}

//--- a_kept_callback_over_positions_stays_refused
struct Player canbe Mut { name: Str, hp: Int }

fn keeper<T>(xs: List<T>, f: (x: T) -> Bool) -> (y: T) -> Bool => !f {
    return f
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-generic-proj:unsupported]
    let k = keeper(hurt, (q) -> q.hp < 2)
    println(k(get(hurt, 0) ?: unreachable!()))
}

//--- a_placed_locator_over_positions_answers_the_stored_position
// [rs-place] The place of a position collapses to the position (`Stored`):
// a handle into the positions' root.
struct Player canbe Mut { hp: Int }

fn second<T>(xs: List<T>) -> proj(xs) T? => xs {
    return get(xs, 1)
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 }, Mut Player { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __h1__: usize = crate::second::<_, crate::seq::Stored>(&hurt)
    //~ emits: squad[__h1__].hp = 7i32;
    let p = second(hurt) ?: unreachable!()
    p.hp = 7
}

//--- a_read_only_callback_writing_its_root_by_name_stays_refused
// The lambda writes `squad` through the handle `h` it captures, beside
// `first`, a borrow into `squad`.
struct Player canbe Mut { name: Str, hp: Int }

fn look_with<T, U>(xs: List<T>, f: (x: T) -> Bool, v: U) -> Int {
    let n = 0
    for x in xs { if f(x) { n = n + 1 } }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let h = get(squad, 1) ?: unreachable!()
    let first = get(squad, 0) ?: unreachable!()
    //~ refused[rs-generic-proj:unsupported]
    println(look_with(hurt, (q) -> {
        h.hp = 3
        q.hp < 2
    }, first))
}

//--- a_placed_locator_over_positions_with_a_callback_stays_refused
// Only a `Placed` locator whose variable nothing but its anchor mentions
// answers the stored position.
struct Player canbe Mut { name: Str, hp: Int }

fn second_if<T>(xs: List<T>, keep: (x: T) -> Bool) -> proj(xs) T? => xs {
    let p = get(xs, 1)
    if p is None { return None }
    if keep(p) { return p }
    return None
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-pos-list:unsupported]
    let p = second_if(hurt, (q) -> q.hp < 5) ?: unreachable!()
    p.hp = 7
}

//--- a_writing_callback_beside_a_read_through_a_handle_stays_refused
// `first.hp` reads `squad` while the closure holds it to write.
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 1) ?: unreachable!()
    //~ refused[rs-generic-proj:unsupported]
    each_with(hurt, (p) -> { p.hp = 1 }, first.hp)
}
