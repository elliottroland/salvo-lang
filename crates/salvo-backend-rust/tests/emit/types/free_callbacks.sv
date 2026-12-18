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
    //~|         let x: usize = *x;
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
    //~ emits: crate::two::<usize>(&hurt, __h3__, &mut |p| -> i32 {
    println(two(hurt, h, (p) -> p.hp))
}

//--- a_borrow_beside_positions_written_is_refused
// A parameter `p: Mut Player in ?r` is a borrow on Rust; `List<Mut T>`
// makes `T` the position. Declared only: the checker refuses every call of
// `inner2` (Kotlin runs the program).
struct Player canbe Mut { name: Str, hp: Int }

fn bw<T>(xs: List<Mut T>, x: T, f: (y: Mut T, z: T) -> None) -> None {
    for y in xs { f(y, x) }
}

fn inner2(p: Mut Player in ?r, ps: List<Mut Player in ?r>) -> None {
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

fn inner(p: Mut Player in ?r, ps: List<Mut Player in ?r>) -> Int {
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
    //~ emits: let __arg3__ = crate::std_core_list::size_platform_::<crate::Player>(&squad); crate::each::<usize>(&mut hurt, &mut |p| {
    println(each(hurt, (p) -> { p.hp = 10 }, size(squad)))
    //~ emits: let __arg5__ = crate::grow(&mut squad); crate::keep_n::<usize>(&hurt, &mut |q| -> bool {
    println(keep_n(hurt, (q) -> q.hp < 2, grow(squad)))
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
    //~ emits: let __arg3__ = &mut { let __f_ = crate::below(2i32); move |__a0_: &crate::Player| __f_(__a0_) }; crate::keep_if::<usize>(&hurt, &mut |__x0_| (__arg3__)(crate::lent::LentAt::lend(&squad[__x0_])))
    println(keep_if(hurt, below(2)))
    //~ emits: crate::show_all::<usize>(&__handle__2_, &hurt, &mut |__x0_| (&mut |__a0_: &crate::Player| crate::label(__a0_))(crate::lent::LentAt::lend(&squad[__x0_])));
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
    //~|         let p: usize = p;
    //~|         p
    println(size(lmap(hurt, (p) -> p)))
    //~ emits: crate::lmap::<usize, String>(&hurt, &mut |p| -> String {
    println(size(lmap(hurt, (p) -> p.name)))
}

//--- a_written_top_level_slot_builds_its_callbacks_at_the_call
struct Player canbe Mut { name: Str, hp: Int }

fn set_hp<T>(a: Mut T in ?r, f: (x: Mut T) -> None) -> None {
    f(a)
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let h = get(squad, 1)
    if h is None { return }
    //~ emits: crate::set_hp::<usize>(&mut { __h2__ }, &mut |x| {
    //~|         let x: usize = *x;
    //~|         squad[x].hp = 66i32;
    set_hp(h, (x) -> { x.hp = 66 })
}

//--- a_placed_locator_over_positions_answers_the_stored_position
// [rs-place] The place of a position collapses to the position (`Stored`):
// a handle into the positions' root.
struct Player canbe Mut { hp: Int }

fn second<T>(xs: List<T>) -> (T in xs)? => xs {
    return get(xs, 1)
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 }, Mut Player { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ emits: let __h3__: usize = crate::second::<_, crate::seq::Stored>(&hurt)
    //~ emits: squad[__h3__].hp = 7i32;
    let p = second(hurt) ?: unreachable!()
    p.hp = 7
}

//--- a_placed_locator_over_positions_with_a_callback_stays_refused
// Only a `Placed` locator whose variable nothing but its anchor mentions
// answers the stored position.
struct Player canbe Mut { name: Str, hp: Int }

fn second_if<T>(xs: List<T>, keep: (x: T) -> Bool) -> (T in xs)? => xs {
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

//--- a_writing_callback_beside_a_scalar_read_through_a_handle_renders
// `first.hp` reads `squad` while the closure holds it to write: the scalar is
// copied out first, as Salvo evaluates arguments left to right.
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 1) ?: unreachable!()
    //~ emits: { let __arg4__ = squad[__h3__].hp; crate::each_with::<usize, i32>(&mut hurt, &mut |p| {
    each_with(hurt, (p) -> { p.hp = 1 }, first.hp)
}

//--- a_slot_and_its_bare_variable_in_one_result_union_are_refused
// [rs-slot-root] `T in ?s | T`: Rust holds `T` as the projection the slot
// is given, so the owned arm would be a borrow too (rustc's E0308, both
// arms `&Player`). Kotlin runs both (run data
// `regressions/rust_refusals_kotlin_runs.sv`).
struct Player canbe Mut { name: Str, hp: Int }

fn h4<T>(x: T in ?s, f: (y: T in ?s) -> T in ?s | T) -> T in ?s | T {
    return f(x)
}

fn h5<T>(x: T in ?s, o: T) -> T in ?s | T => !o {
    if size("ab") > 5 { return x }
    return o
}

fn main() -> None {
    let squad = List(Player { name: "a", hp: 1 })
    let a = get(squad, 0) ?: unreachable!()
    //~ refused[rs-slot-root:element]
    let _r = h4(a, copy)
    let b = Player { name: "b", hp: 2 }
    //~ refused[rs-slot-root:element]
    let _s = h5(a, b)
}

//--- a_named_writer_over_positions_is_handed_the_element_mut
// [fn-callback-as-is] [rs-generic-proj] A fn whose parameter writes, passed
// at a bare `(x: T)` over positions, is handed each element `&mut`.
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn boost(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let low = filter(squad, (p) -> p.hp < 9)
    //~ emits: |__a0_: &mut crate::main::Player| crate::main::bump(
    //~ emits: (crate::lent::LentMutAt::lend_mut(&mut squad[__x0_]))
    each(low, bump)
}

//--- a_writer_of_owned_mut_elements_is_refused
// [rs-callback-as-is] A bare `(x: T)` callback writing the `Mut` elements of
// the list itself: the generic function walks the list `&`, so the element
// cannot be reached `&mut` (the Kotlin backend runs it).
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn heal(squad: Mut List<Mut Player>) -> None => squad: Mut {
    //~ refused[rs-callback-as-is:owned-element]
    each(squad, (p) -> { p.hp = 9 })
}

//--- a_named_writer_of_owned_mut_elements_is_refused
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn boost(squad: Mut List<Mut Player>) -> None => squad: Mut {
    //~ refused[rs-callback-as-is:owned-element]
    each(squad, bump)
}

//--- a_writing_bare_callback_beside_another_is_refused
// [fn-callback-as-is] [rs-generic-proj] A lambda writing through what a
// bare `(x: T)` hands it captures the root writably, as a `(x: Mut T)` one
// does: beside another callback over it, or the root passed again, the
// call is refused.
struct Player canbe Mut { hp: Int }

fn two<T>(xs: List<T>, f: (x: T) -> None, g: (x: T) -> Int) -> Int {
    let n = 0
    for x in xs {
        f(x)
        n = n + g(x)
    }
    return n
}

fn each2<T, U>(xs: List<T>, ys: List<U>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 100
}

fn a(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 9)
    //~ refused[rs-generic-proj:shape]
    return two(hurt, (p) -> { p.hp = 1 }, (p) -> p.hp)
}

fn b(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 9)
    //~ refused[rs-generic-proj:shape]
    each2(hurt, squad, bump)
}

fn pair<U>(xs: List<U>, f: (x: U) -> None, g: (x: U) -> Int) -> Int {
    let n = 0
    for x in xs {
        f(x)
        n = n + g(x)
    }
    return n
}

// A refused call's callback is not refused again; a later call's is.
fn c(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 9)
    //~ refused[rs-generic-proj:shape]
    let n = pair(hurt, (p) -> { p.hp = 1 }, (p) -> p.hp)
    //~ refused[rs-callback-as-is:owned-element]
    each2(squad, hurt, (p) -> { p.hp = 2 })
    return n
}
