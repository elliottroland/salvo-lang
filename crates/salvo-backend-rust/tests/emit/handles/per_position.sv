// [rs-proj-partial] [fate-position] A local read after a change to one of
// its roots, at a position that root does not reach, is held as positions:
// each projection an index into its root, re-resolved at a read. Where the
// backend cannot hold it so, the fn is refused [rs-proj-position].

//--- a_pick_out_of_a_call_answering_pairs_is_refused
// A pick straight out of the list a call answers: the list is not a local
// the backend holds as positions (bind it first).
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(proj(xs) T, proj(ys) U)> {
    let out: Mut List<(proj(xs) T, proj(ys) U)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let pair: (proj(xs) T, proj(ys) U) = (x, y)
        add(out, pair)
        i = i + 1
    }
    return out
}

//~ refused[rs-proj-position:unsupported]
fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    let first = get(zip(names, tags), 0) ?: unreachable!()
    let name = first.0
    add(tags, "z")
    println(name)
}

//--- a_pair_bound_from_a_call_is_held_as_positions
// The call's borrows become positions in the roots its binding's links
// name, and the field is read in its root.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    //~ emits: let mut p: (crate::seq::At<str>, crate::seq::At<str>,) = { let __r_ = crate::pair_up::<String, String>(&xs, &ys); (crate::seq::At::<str>::Ix(crate::seq::index_of::<str, _>(&xs, __r_.first)), crate::seq::At::<str>::Ix(crate::seq::index_of::<str, _>(&ys, __r_.second)),) };
    let p = pair_up(xs, ys)
    add(ys, "c")
    //~ emits: p.0.of(&xs)
    println(p.first)
}

//--- a_list_of_pairs_and_a_pick_out_of_it_are_held_as_positions
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(proj(xs) T, proj(ys) U)> {
    let out: Mut List<(proj(xs) T, proj(ys) U)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let pair: (proj(xs) T, proj(ys) U) = (x, y)
        add(out, pair)
        i = i + 1
    }
    return out
}

fn main() [use] {
    use StdConsole()
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    //~ emits: let mut pairs: Vec<(crate::seq::At<str>, crate::seq::At<str>,)> = (crate::zip::<String, String>(&names, &tags)).into_iter().map(|__r_| (crate::seq::At::<str>::Ix(crate::seq::index_of::<str, _>(&names, __r_.0)), crate::seq::At::<str>::Ix(crate::seq::index_of::<str, _>(&tags, __r_.1)),)).collect::<Vec<_>>();
    let pairs = zip(names, tags)
    //~ emits: Some(__l1__) => pairs[__l1__]
    let first = get(pairs, 1) ?: unreachable!()
    //~ emits: let mut name: &str = first.0.of(&names);
    let name = first.0
    add(tags, "z")
    println(first.0)
    println(name)
    //~ emits: for mut p in (crate::zip::<String, String>(&names, &tags)).into_iter().map(
    for p in zip(names, tags) {
        add(tags, "w")
        println(p.0)
    }
}

//--- a_tuple_of_picks_is_held_as_positions
fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    //~ emits: let mut t: (crate::seq::At<str>, crate::seq::At<str>) = ({ match crate::std_core_list::get_platform_(&xs, 0i32) { Some(__l1__) => crate::seq::At::Ix(__l1__), None => panic!(
    let t = (get(xs, 0) ?: unreachable!(), get(ys, 0) ?: "none")
    add(xs, "c")
    //~ emits: t.1.of(&ys)
    println(t.1)
}

//--- a_field_bound_before_the_change_is_refused_in_a_handler_member
// A field bound out of the pair before the change holds the other root
// nowhere, and a handler member is refused as a fn is.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

effect Show {
    fn show() -> None
}

handler Shower [Console] for Show {
    //~ refused[rs-proj-position:unsupported]
    fn show() -> None {
        let xs = Mut List("a")
        let ys = Mut List("b")
        let p = pair_up(xs, ys)
        let f = p.first
        add(ys, "c")
        println(f)
    }
}

fn main() [use] {
    use StdConsole()
    use Shower()
    show()
}

//--- a_read_before_the_change_is_rendered
// Reading the pair's fields before the change, the read the checker accepted
// already, renders as before.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    let p = pair_up(xs, ys)
    println(p.first)
    add(ys, "c")
    //~ emits: crate::std_core_list::add_platform_::<String>(&mut ys, String::from("c"));
    println(size(ys))
}

//--- a_tuple_of_projection_locals_is_refused
// A tuple of projection locals: the locals are borrows, not positions.
//~ refused[rs-proj-position:unsupported]
fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    let a = get(xs, 0) ?: unreachable!()
    let b = get(ys, 0) ?: unreachable!()
    let w: (proj(xs) Str, proj(ys) Str) = (a, b)
    add(xs, "c")
    println(w.1)
}

//--- a_loop_temporary_kept_by_an_outer_local_is_refused
// [rs-loop-temp] A temporary a pick in a loop borrows is one variable of the
// fn, replaced each turn: a local from outside the loop given a projection
// of it could outlive the turn.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let start = List("start")
    let saved: proj(start) Str = get(start, 0) ?: ""
    let i = 0
    while i < 3 {
        //~ refused[rs-loop-temp:loop-owner]
        let k = substr(label(i), 0, 1) ?: ""
        if i == 0 {
            saved = k
        }
        i = i + 1
    }
    println(saved)
}
