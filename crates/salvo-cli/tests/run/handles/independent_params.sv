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

fn report(list: Mut List<Str>, t: Str in list) [Console] -> None => list: Mut, t {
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
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> (Str in (xs | ys))? {
    return if left { get(xs, 0) } else { get(ys, 0) }
}

fn pick_named(xs: List<Str>, ys: List<Str>, left: Bool) -> Str in (xs | ys) {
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

//--- a_bound_handle_given_to_an_anchored_parameter
// [proj-anchor] Projections.md's `bump`: a handle bound first, narrowed,
// bound in a parameter's body, rooted at a field path, and a `for`'s
// element whose body names the list too (Rust walks it by position).
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { squad: List<Mut Player> }

fn bump(squad: List<Mut Player>, p: Mut Player in squad) -> None {
    p.hp = p.hp + size(squad)
}

fn via_param(squad: Mut List<Mut Player>) -> None {
    let p = get(squad, 0) ?: unreachable!()
    bump(squad, p)
}

fn main() [use] -> None {
    use StdConsole()
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let p = get(squad, 0) ?: unreachable!()
    bump(squad, p)
    println(p.hp)
    let q = get(squad, 1)
    if q is Some q_some { bump(squad, q_some) }
    via_param(squad)
    let t = Mut Team { squad: Mut List(Mut Player { hp: 5 }) }
    let s = get(t.squad, 0) ?: unreachable!()
    bump(t.squad, s)
    for x in squad { bump(squad, x) }
    for x in squad { x.hp = x.hp * size(squad) }
    for x in t.squad { println("${x.hp} of ${size(t.squad)}") }
    println((get(squad, 0) ?: unreachable!()).hp)
    println((get(squad, 1) ?: unreachable!()).hp)
}
//= stdout
//= 3
//= 6 of 1
//= 14
//= 12

//--- a_local_reassigned_from_a_loops_element_is_returned
// [proj-readonly-return] A projection local reassigned from a `for`'s
// element, returned under the walked list's root.
fn longest(names: List<Str>) -> Str in names {
    let best = get(names, 0) ?: return ""
    for n in names {
        if size(n) > size(best) { best = n }
    }
    return best
}

fn main() [use] -> None {
    use StdConsole()
    let names = List("a", "zzz", "yy")
    println(longest(names))
    println(longest(List()))
}
//= stdout
//= zzz
//=
