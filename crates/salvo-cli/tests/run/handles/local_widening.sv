// [var-local-widen] A local's written type widens a container's element
// roots as a call's read-only parameter does, and a fresh value fits a
// wider `Mut` container: Rust holds the views as one `Vec<&str>` borrowing
// from both roots, Kotlin as one list.

//--- a_container_of_views_widens_at_a_let_and_an_assignment
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn show(xs: List<Str in ?r>) -> Str {
    let s = ""
    for x in xs { s = "${s}${x}," }
    return s
}

fn at_let(ws: List<Str>, mine: List<Str>) -> Str {
    let out: List<Str in (mine | ws)> = filter(mine, keep)
    return show(out)
}

fn from_a_named_local(ws: List<Str>, mine: List<Str>, pick: Bool) -> Str {
    let out = filter(mine, keep)
    let wide: List<Str in (mine | ws)> = filter(ws, keep)
    if pick { wide = out }
    return show(wide)
}

fn at_an_assignment(ws: List<Str>, mine: List<Str>, pick: Bool) -> Str {
    let out: List<Str in (mine | ws)> = filter(mine, keep)
    if pick { out = filter(ws, keep) }
    return show(out)
}

fn a_local_root(ws: List<Str>, pick: Bool) -> Str {
    let mine = List("aa", "b", "cc")
    let out: List<Str in (mine | ws)> = filter(mine, keep)
    if pick { out = filter(ws, keep) }
    return show(out)
}

fn a_fresh_value_in_a_mut_container(ws: List<Str>, mine: List<Str>, pick: Bool) -> Str {
    let out: Mut List<Str in (mine | ws)> = filter(mine, keep)
    if pick { out = filter(ws, keep) }
    add(out, get(ws, 0) ?: "x")
    return show(out)
}

fn a_fresh_join_assigned(ws: List<Str>, mine: List<Str>, pick: Bool) -> Str {
    let mine2 = List("l1", "l2")
    let out: Mut List<Str in (mine | ws | mine2)> = Mut List()
    out = if pick { filter(ws, keep) } else { filter(mine, keep) }
    add(out, get(mine2, 1) ?: "x")
    let n = 0
    (out, n) = (filter(mine2, keep), 1)
    add(out, get(mine, 0) ?: "x")
    return "${show(out)}${n}"
}

fn pair(mine: List<Str>) -> (Mut List<Str in mine>, Int) {
    return (filter(mine, keep), 2)
}

fn tuple_assignments(ws: List<Str>, mine: List<Str>) -> Str {
    let x: List<Str in (mine | ws)> = filter(ws, keep)
    let n = 0
    (x, n) = pair(mine)
    let a = show(x)
    let named = filter(ws, keep)
    (x, n) = (named, n + 1)
    return "${a}${show(x)}${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let ws = List("w1", "x", "w2")
    let mine = List("m1", "y", "m2")
    println(at_let(ws, mine))
    println(from_a_named_local(ws, mine, true))
    println(from_a_named_local(ws, mine, false))
    println(at_an_assignment(ws, mine, true))
    println(a_local_root(ws, false))
    println(a_local_root(ws, true))
    println(a_fresh_value_in_a_mut_container(ws, mine, true))
    println(a_fresh_value_in_a_mut_container(ws, mine, false))
    println(a_fresh_join_assigned(ws, mine, true))
    println(tuple_assignments(ws, mine))
}
//= stdout
//= m1,m2,
//= m1,m2,
//= w1,w2,
//= w1,w2,
//= aa,cc,
//= w1,w2,
//= w1,w2,w1,
//= m1,m2,w1,
//= l1,l2,m1,1
//= m1,m2,w1,w2,3

//--- a_tuple_element_that_drops_its_mut_is_held_without_it
fn main() [use] -> None {
    use StdConsole()
    let x: List<Str> = List("a")
    let n = 0
    (x, n) = (Mut List("b", "c"), 3)
    println("${size(x) + n}")
}
//= stdout
//= 5

//--- a_named_container_of_views_moves_into_a_wider_mut_one
// [var-local-widen] [proj-local-holder] A named list of views widens into a
// writable container, which takes it over: written through, the binding
// moves the list, and the views travel with it.
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn show(xs: List<Str in ?r>) -> Str {
    let s = ""
    for x in xs { s = "${s}${x}," }
    return s
}

fn wide(ws: List<Str>, mine: List<Str>) -> Str {
    let out = filter(mine, keep)
    let wide: Mut List<Str in (mine | ws)> = out
    add(wide, get(ws, 0) ?: "x")
    return show(wide)
}

fn rebound(mine: List<Str>) -> Str {
    let out = filter(mine, keep)
    let w = out
    add(w, get(mine, 1) ?: "x")
    return show(w)
}

fn main() [use] -> None {
    use StdConsole()
    let ws = List("w1", "x", "w2")
    let mine = List("m1", "y", "m2")
    println(wide(ws, mine))
    println(rebound(mine))
}
//= stdout
//= m1,m2,w1,
//= m1,m2,y,

//--- a_container_of_views_moves_into_a_call
// [proj-local-holder] A list of views (and a view) owned by its local moves
// into a consuming call; a result that holds the views is in their roots.
fn keep(s: Str) -> Bool { return size(s) > 1 }
fn take(xs: List<Str in ?r>) -> Int => !xs { return size(xs) }
fn pass(xs: List<Str in ?r>) -> List<Str in ?r> => !xs { return xs }
fn count_it<It, T>(it: It(?i), ?Next<It, T in ?e>) -> Int => !it {
    let n = 0
    for _s in it { n++ }
    return n
}

fn moved(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    return take(out)
}

fn rebound(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out
    add(w, "zz")
    return take(w)
}

fn passed(mine: List<Str>) -> Str {
    let out = filter(mine, keep)
    let r = pass(out)
    return copy(get(r, 1) ?: "-")
}

fn a_view(xs: List<Str>) -> Int {
    let it = iter(xs)
    let it2 = it
    return count_it(it2)
}

fn in_a_tuple(mine: List<Str>) -> Int {
    let pr = (filter(mine, keep), 1)
    let l = pr.0
    add(l, "x")
    return size(l) + pr.1
}

fn main() [use] -> None {
    use StdConsole()
    let mine = List("ab", "c", "de")
    println("${moved(mine)} ${rebound(mine)} ${passed(mine)} ${a_view(mine)} ${in_a_tuple(mine)}")
}
//= stdout
//= 2 3 de 3 4
