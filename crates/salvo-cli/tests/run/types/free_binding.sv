// [proj-type-var] [rs-generic-proj] A type variable binds any type: a
// projection, a view or a type with roots. On Rust a read-only projection
// is the borrow the caller holds, a view or a type with roots is the
// caller's own value, and positions are positions (run data
// `types/free_callbacks.sv`); a callee that may keep a fn value over such a
// binding is refused there (`rs-generic-proj:kept-callback`, Rust emit data
// `types/generic_proj.sv`).

//--- a_generic_holds_projections_and_views
struct Player canbe Mut { hp: Int }

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn sum_rootless<It>(it: Mut It, ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn second<T>(xs: List<T>) -> proj(xs) T? => xs {
    return get(xs, 1)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 }, Mut Player { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(count_owned(hurt))
    let xs = Mut List(1, 2, 3)
    println(sum_rootless(iter(xs)))
    let p = second(hurt) ?: unreachable!()
    println(p.hp)
    p.hp = 7
    for q in squad { println(q.hp) }
}
//= stdout
//= 2
//= 6
//= 2
//= 1
//= 9
//= 7

//--- a_view_struct_and_a_variable_met_only_through_implicits
// A view struct at `List<T>`, and a variable met only through implicits
// (bound to a view and a read-only projection).
struct Window<T>(d) {
    deque: proj(d) Mut List<T>,
    from: Int
}

fn keep<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn total<C, It, T>(c: C, ?iter: (c: C) -> Mut It(?i), ?Next<It, T>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let words = Mut List("a", "bbbb", "cccc")
    let cells = Mut List(1, 2)
    let ws = List(Window { deque: cells, from: 0 })
    println(keep(ws))
    println(total(words))
}
//= stdout
//= 1
//= 3

//--- a_callback_ignoring_its_parameter_beside_a_borrow_of_its_root
// The lambda never uses its parameter over the position, so it captures no
// root on Rust, and `first` is lent beside it as a borrow into `squad`.
struct Player canbe Mut { hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs { f(x) }
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 1) ?: unreachable!()
    each_with(hurt, (p) -> { let _n = 1 }, first)
    println(first.hp)
}
//= stdout
//= 9

//--- a_generic_answering_its_slot_with_a_fn_value_written_through
// [rs-slot-root] `h3` answers its slot's projection through a fn value
// over `T`: on Rust the call builds the fn value over the position
// (`h3::<usize>(&a, &mut |p| … p)`).
struct Player canbe Mut { name: Str, hp: Int }

fn h3<T>(x: proj(?s) T, f: (y: proj(?s) T) -> proj(?s) T) -> proj(?s) T {
    return f(x)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 })
    let a = get(squad, 0) ?: unreachable!()
    let w = h3(a, (p) -> p)
    w.hp = 50
    for q in squad { println(q.hp) }
}
//= stdout
//= 50
//= 2

//--- a_generic_answering_its_slot_with_a_fn_value_read_only
// The same read only, and given a borrow and a fn by name (on Rust `T` is
// the borrow: `h3::<&Player>(&x, …)`).
struct Player canbe Mut { name: Str, hp: Int }

fn h3<T>(x: proj(?s) T, f: (y: proj(?s) T) -> proj(?s) T) -> proj(?s) T {
    return f(x)
}

fn same(p: proj(?q) Player) -> proj(?q) Player {
    return p
}

fn look(x: proj(?r) Player) [Console] -> None {
    let w = h3(x, (p) -> p)
    println(w.hp)
    let v = h3(x, same)
    println(v.hp)
}

fn main() [use] {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 })
    let a = get(squad, 1) ?: unreachable!()
    let w = h3(a, (p) -> p)
    println(w.hp)
    look(get(squad, 0) ?: unreachable!())
}
//= stdout
//= 2
//= 1
//= 1

//--- an_unslotted_iterator_consumer_over_borrows_and_owned_values
// A `?Next` consumer with no slot binds its `T` from the walk: a callback
// over a walk of borrows or of owned values reads them.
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

fn main() [use] -> None {
    use StdConsole()
    let names = Mut List("a", "bb", "a")
    println(cw(iter(names), (s) -> s == "a"))
    let ps = List(Player { hp: 1 }, Player { hp: 9 })
    println(cw(iter(ps), (q) -> q.hp < 5))
}
//= stdout
//= 2
//= 1

//--- an_unslotted_iterator_consumer_over_places
// BACKENDS: kotlin
// Over a walk of writable places the callback reads and writes the
// caller's elements; the Rust backend refuses the call
// (`rs-generic-proj:shape`, its emit data `types/generic_proj.sv`).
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

fn em<It, T>(it: Mut It, f: (x: Mut T) -> None, ?Next<It, Mut T>) -> None => it: Mut, f {
    for x in it {
        f(x)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    println(cw(iter(squad), (q) -> q.hp < 5))
    em(iter(squad), (q) -> { q.hp = 3 })
    for q in squad {
        println(q.hp)
    }
}
//= stdout
//= 1
//= 3
//= 3

//--- a_body_spells_a_struct_root_as_its_own_slot
// BACKENDS: kotlin
// `Gate<T>(e)` in a fn answering `Gate<T>(?e)` is the slot. The Rust
// backend has no struct root group for it yet (`rs-pos-list:unsupported`).
struct Player canbe Mut { hp: Int }

struct Gate<T>(e) canbe Mut {
    items: List<proj(e) T>,
    at: Int,
    keep: (x: proj(e) T) -> Bool
}

fn gate<T>(items: List<proj(?e) T>, keep: (x: proj(?e) T) -> Bool) -> Mut Gate<T>(?e) => !items, !keep {
    return Mut Gate<T>(e) { items: items, at: 0, keep: keep }
}

fn kept<T>(g: Mut Gate<T>(?e)) -> Int => g: Mut {
    let n = 0
    let keep = g.keep
    for x in g.items {
        if keep(x) {
            n = n + 1
        }
    }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 }, Mut Player { hp: 3 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let g = gate(hurt, (q) -> q.hp < 2)
    println(kept(g))
}
//= stdout
//= 1

//--- an_owned_place_joins_a_projection_at_a_bare_variable
// BACKENDS: kotlin
// Q-G1: an owned place beside a projection at bare occurrences of `T` is
// lent as its place, so `T` is a borrow in both roots and `d` stays the
// caller's. The Rust backend refuses the join for now
// (`rs-generic-proj:shape`, its emit data `types/generic_proj.sv`).
struct Player canbe Mut { hp: Int }

fn pick<T>(a: T, b: T, first: Bool) -> T => !a, !b {
    if first {
        return a
    }
    return b
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool {
    return eq(a, b)
}

fn eq(a: Player, b: Player) -> Bool {
    return a.hp == b.hp
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let d = Mut Player { hp: 4 }
    let p = get(squad, 0) ?: return
    let w = pick(p, d, false)
    println(w.hp)
    let q = get(squad, 1) ?: return
    println(same(q, d))
    d.hp = 9
    println(same(q, d))
}
//= stdout
//= 4
//= false
//= true

//--- a_bare_value_binds_a_borrow_and_a_temporary_lends_it
// A kept bare `x: T` given only projections binds the borrow; given a
// temporary beside one it is lent the element. Both backends.
struct Player canbe Mut { hp: Int }

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool {
    return eq(a, b)
}

fn eq(a: Player, b: Player) -> Bool {
    return a.hp == b.hp
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let p = get(squad, 0) ?: return
    let q = get(squad, 1) ?: return
    println(same(p, q))
    println(same(q, Player { hp: 9 }))
}
//= stdout
//= false
//= true
