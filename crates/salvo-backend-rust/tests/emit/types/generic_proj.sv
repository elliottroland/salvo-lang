// [rs-generic-proj] A call whose type variable, with no slot written over
// it, binds a projection, a value holding one, or a type with roots. Read-only
// projections, views and types with roots are the caller's own
// representation (run data `types/free_binding.sv`); positions are
// `types/free_callbacks.sv`. Refused (`kept-callback`) where the callee may
// keep a fn value over the variable or a closure over what it consumes, or a
// fn value built at the call captures a root beside another use of it.

//--- a_list_of_projections_at_a_bare_variable
// Read-only projections held as borrows: `T` is the borrow.
fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb", "cccc")
    let long = filter(words, (w) -> size(w) > 3)
    //~ emits: crate::count_owned::<&str>(&long)
    println(count_owned(long))
}

//--- a_result_holding_the_variable
// A result over the borrow the caller holds.
fn first_of<T>(xs: List<T>) -> T? => xs {
    return None
}

fn main() -> None {
    let words = Mut List("a", "bbbb")
    let long = filter(words, (w) -> size(w) > 3)
    //~ emits: let mut _f: Option<&str> = crate::first_of::<&str>(&long);
    let _f = first_of(long)
}

//--- a_type_with_roots_at_a_bare_variable
// A view is the caller's own value.
fn sum_rootless<It>(it: Mut It, ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2, 3)
    println(sum_rootless(range(1, 4)))
    //~ emits: crate::sum_rootless::<crate::std_core_list::ListIter<'_, i32>>(&mut crate::std_core_list::iter::<i32, (), _>(&xs, &())
    println(sum_rootless(iter(xs)))
}

//--- a_view_struct_at_a_bare_variable
struct Window<T>(d) {
    deque: proj(d) Mut List<T>,
    from: Int
}

fn keep<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let cells = Mut List(1, 2)
    let ws = List(Window { deque: cells, from: 0 })
    //~ emits: crate::keep::<crate::Window<i32>>(&ws)
    println(keep(ws))
}

//--- a_variable_met_only_through_implicits
fn total<C, It, T>(c: C, ?iter: (c: C) -> Mut It(?i), ?Next<It, T>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb")
    //~ emits: crate::total::<Vec<String>, crate::std_core_list::ListIter<'_, String>, &str, ()>(&words,
    println(total(words))
}

//--- a_slotted_body_passing_its_t_on
// A slotted body's own `T` may be a projection: handed on as the body holds
// it.
fn keep<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn pass_on<T>(xs: List<proj(?root) T>) -> Int => xs {
    //~ emits: return crate::keep::<T>(xs);
    return keep(xs)
}

fn main() [use] -> None {
    use StdConsole()
    println(pass_on(List(1, 2)))
}

//--- a_lent_projection_and_owned_values_render
fn show<T>(x: T, ?to_str: (T) -> Str) [Console] -> None => x {
    println(to_str(x))
}

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb")
    show(get(words, 0) ?: unreachable!())
    println(count_owned(words))
    //~ emits: count_owned::<String>(&words)
}

//--- a_callback_over_the_variable_does_not_hold_it
// `T` met only bare and in a callback's type is not held: rendered.
fn apply<T>(x: T, f: (x: T) -> Int) -> Int => x {
    return f(x)
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb")
    let long = filter(words, (w) -> size(w) > 3)
    println(apply(long, (l) -> size(l)))
    //~ emits: apply::<
}

//--- a_writing_callback_beside_a_borrow_of_its_root_is_refused
// §7 clause 3: the closure would capture `squad` `&mut` while `first` is
// lent as a borrow into it.
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 0) ?: unreachable!()
    //~ refused[rs-generic-proj:kept-callback]
    each_with(hurt, (p) -> { p.hp = 1 }, first)
}

//--- a_callback_ignoring_its_parameter_captures_nothing
// N8: a lambda that never uses its parameter over the position resolves no
// handle, so it captures no root, and the borrow beside it is fine. `U` is
// bound to the borrow `first` is (Q-G1: a kept bare `v: U` is no longer
// lent the element).
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs { f(x) }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 0) ?: unreachable!()
    //~ emits: crate::each_with::<usize, &crate::Player>(&mut hurt, &mut |p| {
    each_with(hurt, (p) -> { let _n = 1 }, first)
}

//--- a_returned_closure_over_positions_is_refused
// §7 clause 1: a fn value over `T` in the result.
struct Player canbe Mut { name: Str, hp: Int }

fn keeper<T>(xs: List<T>, f: (x: T) -> Bool) -> (y: T) -> Bool => !f {
    return f
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-generic-proj:kept-callback]
    let k = keeper(hurt, (q) -> q.hp < 2)
    println(k(get(hurt, 0) ?: unreachable!()))
}

//--- a_kept_implicit_is_refused
// §7 clause 1: an implicit is a fn value, here consumed and answered.
struct Player canbe Mut { name: Str, hp: Int }

fn to_str(p: Player) -> Str => p {
    return "c:${p.hp}"
}

fn shower<T>(xs: List<T>, ?to_str: (x: T) -> Str) -> (x: T) -> Str => !to_str {
    return to_str
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-generic-proj:kept-callback]
    let _s = shower(hurt)
}

//--- a_returned_closure_over_a_consumed_projection_is_refused
// §7 clause 2: the result may hold a fn value, and the call consumes `T`'s
// projection, which the closure may keep.
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn later<T>(x: T, ?to_str: (x: T) -> Str) -> () -> Str => !x {
    return () -> to_str(x)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(P { name: "a" }, P { name: "b" })
    //~ refused[rs-generic-proj:kept-callback]
    let f = later(get(xs, 0) ?: unreachable!())
    println(f())
}

//--- a_closure_stored_in_a_writable_argument_over_a_consumed_projection_is_refused
// §7 clause 2: a writable argument that may hold a fn value, beside a
// consumed projection.
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn stash<T>(x: T, out: Mut List<() -> Str>, ?to_str: (x: T) -> Str) -> None => !x, out: Mut {
    add(out, () -> to_str(x))
}

fn main() [use] -> None {
    use StdConsole()
    let ys = Mut List(P { name: "a" }, P { name: "b" })
    let thunks = Mut List<() -> Str>()
    //~ refused[rs-generic-proj:kept-callback]
    stash(get(ys, 0) ?: unreachable!(), thunks)
    println(size(thunks))
}

//--- an_owned_value_at_a_consumed_parameter_renders
// Clause 2 is about the binding: an owned `T` is kept as it is.
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn later<T>(x: T, ?to_str: (x: T) -> Str) -> () -> Str => !x {
    return () -> to_str(x)
}

fn main() [use] -> None {
    use StdConsole()
    //~ emits: crate::later::<crate::P>(
    let f = later(P { name: "owned" })
    println(f())
}

//--- a_writing_callback_beside_a_view_of_its_root_is_refused
// §7 clause 3 over a binding the caller holds: `iter(squad)` borrows
// `squad`, which the lambda writes through the handle `h`.
struct Player canbe Mut { hp: Int }

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let h = get(squad, 1) ?: unreachable!()
    //~ refused[rs-generic-proj:kept-callback]
    walk(iter(squad), () -> { h.hp = 3 })
    println(h.hp)
}

//--- a_reading_callback_beside_a_view_of_its_root_renders
// The lambda only reads `squad`, beside the borrow.
struct Player canbe Mut { hp: Int }

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let h = get(squad, 1) ?: unreachable!()
    //~ emits: crate::walk::<crate::std_core_list::ListIter<'_, crate::Player>>(
    walk(iter(squad), () -> { let _x = h.hp })
}

//--- a_callback_writing_its_root_through_a_loop_beside_a_view_is_refused
// The lambda writes `squad` through `q`, a local bound from it.
struct Player canbe Mut { hp: Int }

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    //~ refused[rs-generic-proj:kept-callback]
    walk(iter(squad), () -> { for q in squad { q.hp = 3 } })
}

//--- a_let_bound_fn_value_beside_a_view_is_refused
// A fn value a `let` bound may hold a borrow of the root for as long as it
// lives, and its captures are not read at the call.
struct Player canbe Mut { hp: Int }

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let h = get(squad, 0) ?: unreachable!()
    let cb = () -> { h.hp = 3 }
    //~ refused[rs-generic-proj:kept-callback]
    walk(iter(squad), cb)
}

//--- a_lambda_calling_a_let_bound_fn_value_beside_a_view_is_refused
// The same one level down: the lambda captures `cb`.
struct Player canbe Mut { hp: Int }

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let h = get(squad, 0) ?: unreachable!()
    let cb = () -> { h.hp = 3 }
    //~ refused[rs-generic-proj:kept-callback]
    walk(iter(squad), () -> { cb() })
}

//--- an_unslotted_consumer_over_a_walk_of_a_list_renders_over_its_borrows
// [rs-generic-proj] [rs-iter-place] A `?Next` consumer with no slot, given
// a walk of a list it reads only: its `T` is what the walk lends, a borrow
// of each element (run data `types/free_binding.sv`).
struct Player canbe Mut { hp: Int }

fn cw<It, T>(it: Mut It, keep: (x: T) -> Bool, ?Next<It, T>) -> Int => it: Mut, keep {
    let n = 0
    for x in it {
        if keep(x) {
            n = n + 1
        }
    }
    return n
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    //~ emits: crate::cw::<crate::std_core_list::ListIter<'_, crate::Player>, &crate::Player>(&mut crate::std_core_list::iter::<crate::Player, (), _>(&squad, &()), &mut |mut q| -> bool {
    let _a = cw(iter(squad), (q) -> q.hp < 5)
}

//--- a_writing_unslotted_consumer_over_a_walk_of_places_is_refused
// [rs-generic-proj] [rs-iter-place] The same with a writable callback: the
// walk and the callback would both reach `squad`, one writing, which a
// slot over `T` says (`each_mut`'s `?e`); with none, refused (Kotlin runs
// it).
struct Player canbe Mut { hp: Int }

fn em<It, T>(it: Mut It, f: (x: Mut T) -> None, ?Next<It, Mut T>) -> None => it: Mut, f {
    for x in it {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    //~ refused[rs-generic-proj:shape]
    //~ refused[rs-iter-place:unsupported]
    em(iter(squad), (q) -> { q.hp = 3 })
}

//--- a_struct_root_written_as_a_slot_has_no_rendering_yet
// [rs-pos-list] A struct whose root a fn's slot names, holding a list of
// places, has no root group on Rust yet (Kotlin runs it).
struct Player canbe Mut { hp: Int }

struct Gate<T>(e) canbe Mut {
    items: List<proj(e) T>,
    at: Int
}

fn gate<T>(items: List<proj(?e) T>) -> Mut Gate<T>(?e) => !items {
    return Mut Gate<T>(e) { items: items, at: 0 }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ refused[rs-pos-list:unsupported]
    let _g = gate(hurt)
}

//--- an_owned_place_joined_with_a_projection_is_refused
// [rs-generic-proj] The checker's Q-G1 join of an owned place with a
// projection at a bare `T` (`proj(squad | d) Player`) would lend the place
// as a borrow of a borrow: refused for now (Kotlin runs it, run data
// `types/free_binding.sv`).
struct Player canbe Mut { hp: Int }

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool {
    return eq(a, b)
}

fn eq(a: Player, b: Player) -> Bool {
    return a.hp == b.hp
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let d = Mut Player { hp: 4 }
    let q = get(squad, 1) ?: return
    //~ refused[rs-generic-proj:shape]
    let _s = same(q, d)
}

//--- an_owned_place_joined_at_an_effectful_callee_is_refused
// The same through a callee that performs an effect (its instance comes
// first among the call's arguments).
struct Player canbe Mut { hp: Int }

fn same_shown<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [Console] -> Bool {
    println("comparing")
    return eq(a, b)
}

fn eq(a: Player, b: Player) -> Bool {
    return a.hp == b.hp
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let d = Mut Player { hp: 4 }
    let q = get(squad, 1) ?: return
    //~ refused[rs-generic-proj:shape]
    let _s = same_shown(q, d)
}

//--- an_owned_place_joined_behind_another_projection_binding_is_refused
// The join is found at any type parameter, not only the first one bound
// to a projection.
struct Player canbe Mut { hp: Int }

fn two<U, T>(u: U, a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool {
    return eq(a, b)
}

fn eq(a: Player, b: Player) -> Bool {
    return a.hp == b.hp
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let d = Mut Player { hp: 4 }
    let p = get(squad, 0) ?: return
    let q = get(squad, 1) ?: return
    //~ refused[rs-generic-proj:shape]
    let _s = two(p, q, d)
}
