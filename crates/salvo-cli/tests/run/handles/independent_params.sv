// Parameters are independent unless anchored, on both backends
// [proj-independent] [proj-generic-lend] [proj-anchor].

//--- calls_the_rule_accepts
// [proj-independent] Two lists, a copy, and two parameters that only read;
// [proj-generic-lend] a projection lent to a bare kept `T` beside a
// `Mut List<T>` of another list; [proj-anchor] a read-only anchor read
// before the change to its container.
fn drop_first(list: Mut List<Str>, t: Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println("${t} ${size(list)}")
}

fn drop_first_of<T>(list: Mut List<T>, t: T, ?to_str: (T) -> Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println("${to_str(t)} ${size(list)}")
}

fn both_read(list: List<Str>, t: Str) [Console] -> None {
    println("${t} of ${size(list)}")
}

fn report(list: Mut List<Str>, t: proj(list) Str) [Console] -> None => list: Mut, t {
    println(t)
    remove_first(list)
    println(size(list))
}

fn main() [use] -> None {
    use StdConsole()
    let ws = Mut List("a", "b", "c")
    let ys = Mut List("x", "y")
    drop_first(ys, get(ws, 0) ?: unreachable!())
    drop_first(ws, copy(get(ws, 0) ?: unreachable!()))
    drop_first_of(ys, get(ws, 1) ?: unreachable!())
    both_read(ws, get(ws, 0) ?: unreachable!())
    report(ws, get(ws, 1) ?: unreachable!())
    println(ws)
}
//= stdout
//= a 1
//= a 2
//= c 0
//= b of 2
//= c
//= 1
//= [c]

//--- a_read_only_result_answered_by_an_if
// [proj-readonly-return] Projections.md's `pick`: a join of borrows of two
// roots, answered by one `if`.
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> proj(xs, ys) Str? {
    return if left { get(xs, 0) } else { get(ys, 0) }
}

fn pick_named(xs: List<Str>, ys: List<Str>, left: Bool) -> proj(xs, ys) Str {
    return if left { get(xs, 0) ?: unreachable!() } else { get(ys, 0) ?: unreachable!() }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a")
    let ys = List("b")
    println(pick(xs, ys, true) ?: "-")
    println(pick(xs, ys, false) ?: "-")
    println(pick_named(xs, ys, false))
}
//= stdout
//= a
//= b
//= b
