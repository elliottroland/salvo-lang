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
