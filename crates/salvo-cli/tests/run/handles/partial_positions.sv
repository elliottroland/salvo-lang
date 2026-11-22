// [fate-position] [fate-mixed-arm] [rs-proj-partial] Values that stay partly
// usable after a change to one of their roots: each read a change to
// another root leaves standing runs on both backends (on Rust the value is
// held as positions, each re-resolved in its root at the read).

//--- a_tuple_of_picks_reads_the_position_of_the_root_that_did_not_change
fn main() [use] {
    use StdConsole()
    let xs = Mut List("a", "b")
    let ys = Mut List("y")
    let t = (get(xs, 1) ?: unreachable!(), get(ys, 0) ?: "none")
    let u: (proj(xs) Str, proj(ys) Str) = (get(xs, 0) ?: unreachable!(), get(ys, 4) ?: "none")
    add(xs, "c")
    println(t.1)
    println(u.1)
    add(ys, "z")
    println(size(xs) + size(ys))
}
//= stdout
//= y
//= none
//= 5

//--- a_struct_literal_over_two_roots_reads_the_unchanged_field
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    let p = Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
    add(ys, "c")
    println(p.first)
    let q = Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 1) ?: unreachable!() }
    add(xs, "d")
    println(q.second)
}
//= stdout
//= a
//= c

//--- a_pair_of_struct_elements_answered_by_a_call
// The elements are structs: their positions come from the borrows'
// addresses.
struct Num { n: Int }

struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn last_of<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, size(xs) - 1) ?: unreachable!(), second: get(ys, size(ys) - 1) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List(Num { n: 1 }, Num { n: 2 })
    let ys = Mut List(Num { n: 10 }, Num { n: 20 }, Num { n: 30 })
    let p = last_of(xs, ys)
    add(ys, Num { n: 40 })
    println(p.first.n)
    let q = last_of(xs, ys)
    add(xs, Num { n: 3 })
    println(q.second.n)
}
//= stdout
//= 2
//= 40

//--- mixed_values_read_on_their_owned_arm_after_a_change
// [proj-mixed] A mixed pick read on its owned arm after a change to its
// root, narrowed before the change and after it; its projection arm read
// before the change.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a", "b")
    let hit = get(xs, 1) ?: label(1)
    let miss = get(xs, 7) ?: label(7)
    when hit {
        is proj Str { println("view ${hit}") }
        is Str { println("own ${hit}") }
    }
    if miss is Str {
        add(xs, "c")
        println("before ${miss}")
    }
    add(xs, "d")
    if miss is Str { println("after ${miss}") }
    if hit is proj Str { println("hit was a view") }
    println(size(xs))
}
//= stdout
//= view b
//= before #7
//= after #7
//= hit was a view
//= 4

//--- a_named_value_lent_to_a_list_in_a_loop_body
// [proj-mixed] A named value is a root of the list that holds it: the list
// is declared where the name is, inside the loop's body, so each turn's
// list dies with its name.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let i = 0
    while i < 2 {
        let d = label(i)
        let views: Mut List<proj(xs | d) Str> = Mut List()
        add(views, get(xs, 0) ?: unreachable!())
        add(views, d)
        println(views)
        println(d)
        i = i + 1
    }
}
//= stdout
//= [a, #0]
//= #0
//= [a, #1]
//= #1
