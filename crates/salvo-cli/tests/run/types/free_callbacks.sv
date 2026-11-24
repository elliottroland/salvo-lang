// [rs-generic-proj] [proj-type-var] A type variable no slot is written
// over, bound to the caller's writable places: on Rust the position, with
// each fn value over it built at the call (Rust emit data
// `types/free_callbacks.sv`).

//--- callbacks_over_positions_read_and_write_the_caller_s_places
struct Player canbe Mut { name: Str, hp: Int }

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn bump<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None) -> None {
    for x in xs { f(x) }
}

fn keep_if<T>(xs: List<T>, f: (x: T) -> Bool) -> Int {
    let n = 0
    for x in xs { if f(x) { n = n + 1 } }
    return n
}

fn two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int {
    let n = f(x)
    for y in xs { n = n + f(y) }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(count_owned(hurt))
    println(keep_if(hurt, (q) -> q.hp < 2))
    let h = get(squad, 1) ?: unreachable!()
    println(two(hurt, h, (p) -> p.hp))
    bump(hurt, (x) -> { x.hp = x.hp + 100 })
    for q in squad { print("${q.hp} ") }
    println("")
}
//= stdout
//= 2
//= 1
//= 12
//= 101 9 102 

//--- the_other_arguments_are_evaluated_first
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
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(each(hurt, (p) -> { p.hp = 10 }, size(squad)))
    let hurt2 = filter(squad, (p) -> p.hp < 50)
    println(keep_n(hurt2, (q) -> q.hp < 2, grow(squad)))
}
//= stdout
//= 3
//= 4

//--- named_computed_and_answering_callbacks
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

fn lmap<T, U>(xs: List<T>, f: (x: T) -> U) -> List<U> {
    let out = Mut List<U>()
    for x in xs { add(out, f(x)) }
    return out
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    println(keep_if(hurt, below(2)))
    show_all(hurt, label)
    println(size(lmap(hurt, (p) -> p)))
    println(size(lmap(hurt, (p) -> p.name)))
}
//= stdout
//= 1
//= a:1c:2
//= 2
//= 2

//--- a_written_top_level_slot_with_a_callback
struct Player canbe Mut { name: Str, hp: Int }

fn set_hp<T>(a: proj(?r) Mut T, f: (x: Mut T) -> None) -> None {
    f(a)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let h = get(squad, 1)
    if h is None { return }
    set_hp(h, (x) -> { x.hp = 66 })
    println(h.hp)
}
//= stdout
//= 66

//--- a_parameter_assigned_whole_rebinds_a_copy
// BACKENDS: rust
// Kotlin renders a lambda's parameter as a `val`, which cannot be assigned
// (ROADMAP §0ce, "WP-J5a left").
struct Player canbe Mut { name: Str, hp: Int }

fn bump<T>(xs: Mut List<Mut T>, f: (x: Mut T) -> None) -> None {
    for x in xs { f(x) }
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let h = get(squad, 1) ?: unreachable!()
    bump(hurt, (x) -> {
        x = h
        x.hp = 70
    })
    for q in hurt { print("${q.hp} ") }
    println("")
    for q in squad { print("${q.hp} ") }
    println("")
}
//= stdout
//= 1 2 
//= 1 70 2 

//--- a_placed_locator_over_positions_answers_a_place_in_the_root
struct Player canbe Mut { hp: Int }

fn second<T>(xs: List<T>) -> proj(xs) T? => xs {
    return get(xs, 1)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 }, Mut Player { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let p = second(hurt) ?: unreachable!()
    println(p.hp)
    p.hp = 7
    for q in squad { print("${q.hp} ") }
    println("")
}
//= stdout
//= 2
//= 1 9 7 

//--- a_list_made_by_a_call_is_evaluated_in_its_place
// `filter` runs before `grow` adds a player it would keep.
struct Player canbe Mut { name: Str, hp: Int }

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
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 }, Mut Player { name: "c", hp: 2 })
    println(keep_n(filter(squad, (r) -> r.hp < 50), (q) -> q.hp < 2, grow(squad)))
}
//= stdout
//= 5

//--- borrows_stay_borrows
// Read-only projections are held as borrows: `T` is the borrow, and a
// projection argument at a bare `T` is lent as one.
struct Player canbe Mut { name: Str, hp: Int }

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn keep_if<T>(xs: List<T>, f: (x: T) -> Bool) -> Int {
    let n = 0
    for x in xs { if f(x) { n = n + 1 } }
    return n
}

fn two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int {
    let n = f(x)
    for y in xs { n = n + f(y) }
    return n
}

fn lmap<T, U>(xs: List<T>, f: (x: T) -> U) -> List<U> {
    let out = Mut List<U>()
    for x in xs { add(out, f(x)) }
    return out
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
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 9 }, Player { name: "c", hp: 2 })
    let fine = filter(squad, (p) -> p.hp < 5)
    println(count_owned(fine))
    println(keep_if(fine, (q) -> q.hp < 2))
    let b = get(squad, 1) ?: unreachable!()
    println(two(fine, b, (p) -> p.hp))
    println(size(lmap(fine, (p) -> p)))
    for n in lmap(fine, (p) -> p.name) { print(n) }
    println("")
    show_all(fine, label)
    let words = Mut List("a", "bbbb", "cccc")
    let long = filter(words, (w) -> size(w) > 3)
    println(count_owned(long))
    println(keep_if(long, (w) -> size(w) > 3))
    let w = get(long, 0) ?: unreachable!()
    println(two(long, w, (s) -> size(s)))
    for x in lmap(long, (v) -> v) { print(x) }
    println("")
}
//= stdout
//= 2
//= 1
//= 12
//= 2
//= ac
//= a:1c:2
//= 2
//= 2
//= 12
//= bbbbcccc

//--- a_writing_callback_beside_a_scalar_read_through_a_handle
// `first.hp` is read before the callback writes `squad` (Rust copies it out
// first).
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U, ?to_str: (x: U) -> Str) [Console] -> None {
    for x in xs { f(x) }
    println(to_str(v))
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 0) ?: unreachable!()
    each_with(hurt, (p) -> { p.hp = 4 }, first.hp)
    for q in squad { println(q.hp) }
}
//= stdout
//= 1
//= 4
//= 9

//--- fn_values_kept_past_the_call
// A fn returning a fn value it was given, a closure over what it consumed,
// and a lambda stored into a list of fn values.
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn keeper<T>(xs: List<T>, f: (x: T) -> Bool) -> (y: T) -> Bool => !f {
    return f
}

fn later<T>(x: T, ?to_str: (x: T) -> Str) -> () -> Str => !x {
    return () -> to_str(x)
}

fn main() [use] -> None {
    use StdConsole()
    let k = keeper(List("a", "bb"), (q) -> size(q) < 2)
    println(k("a"))
    let f = later(P { name: "owned" })
    println(f())
    let fs = Mut List<() -> Str>()
    add(fs, () -> "x")
    add(fs, f)
    for g in fs { println(g()) }
}
//= stdout
//= true
//= owned
//= x
//= owned

//--- a_fn_returning_a_fn_value_over_none_of_its_callbacks
// `make` only calls `f`: a caller hands it its own fn parameter.
fn make(f: (x: Int) -> Int, n: Int) -> () -> Int {
    let m = f(n)
    return () -> m
}

fn caller(g: (x: Int) -> Int) -> Int {
    let h = make(g, 1)
    return h()
}

fn main() [use] -> None {
    use StdConsole()
    println(caller((x) -> x + 1))
}
//= stdout
//= 2
