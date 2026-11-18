// A value holding borrows of several roots renders them with one lifetime,
// so a read that stands only by per-position poisoning (a change to one
// root, a read at a position it does not reach) is refused [rs-proj-position]
// [fate-position].

//--- a_zip_read_after_a_change_to_one_list_is_refused
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(proj(xs) T, proj(ys) U)> {
    let out: Mut List<(proj T, proj U)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let pair: (proj T, proj U) = (x, y)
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

//--- a_pair_field_read_after_a_change_to_the_other_root_is_refused
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

//~ refused[rs-proj-position:unsupported]
fn main() [use] {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    let p = pair_up(xs, ys)
    add(ys, "c")
    println(p.first)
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
