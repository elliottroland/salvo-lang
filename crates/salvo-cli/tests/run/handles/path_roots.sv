// [proj-root-path] A root may be a static path below a parameter or a
// local: a projection into it survives a write to another field.

//--- a_handle_into_a_field_survives_a_sibling_write
// [proj-root-path] `pick` answers a place in `t.members`, so renaming the
// team leaves the handle standing, and the write lands in the list.
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { name: Str, members: Mut List<Mut Player> }

fn pick(t: Mut Team, i: Int) -> (Mut Player in t.members)? => t { return get(t.members, i) }

fn relabel(t: Mut Team) -> None {
    let a = pick(t, 0) ?: return
    t.name = "renamed"
    a.hp = 1
    let b = get(t.members, 1) ?: return
    t.name = "${t.name}!"
    b.hp = 2
}

fn main() [use] {
    use StdConsole()
    let t = Mut Team { name: "x", members: Mut List(Mut Player { hp: 5 }, Mut Player { hp: 6 }) }
    relabel(t)
    let s = t.name
    for p in t.members { s = "${s} ${p.hp}" }
    println(s)
}
//= stdout
//= renamed! 1 2

//--- a_parameter_anchored_in_a_field
// [proj-root-path] [proj-anchor] A parameter that is a place in another
// parameter's field: the caller passes a handle into that field, and the
// callee writes a sibling field while it holds it.
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { name: Str, tags: List<Str>, members: Mut List<Mut Player> }

fn heal(t: Mut Team, p: Mut Player in t.members) -> None => t, p {
    t.name = "healed"
    p.hp = 99
}

fn longest(t: Team, xs: List<Str in t.tags>) -> Int => t, xs {
    let n = 0
    for x in xs { if size(x) > n { n = size(x) } }
    return n
}

fn main() [use] {
    use StdConsole()
    let t = Mut Team { name: "x", tags: List("a", "bcd", "ef"), members: Mut List(Mut Player { hp: 5 }, Mut Player { hp: 7 }) }
    let p = get(t.members, 0) ?: return
    heal(t, p)
    let long = filter(t.tags, (g) -> size(g) > 1)
    t.name = "${t.name}?"
    let q = get(t.members, 0) ?: return
    println("${t.name} ${q.hp} ${longest(t, long)}")
}
//= stdout
//= healed? 99 3

//--- a_view_over_a_field_of_a_holder
// [proj-root-path] [proj-root-slot] A view whose root is a field of a holder
// (`Window<Cell>(h.cells)`): a write to the holder's other field leaves it
// standing.
struct Cell canbe Mut { v: Int }
struct Holder canbe Mut { label: Str, cells: Mut Array<Mut Cell> }

struct Window<T>(d) {
    items: Mut Array<T> in d,
    from: Int
}

fn window<T>(d: Mut Array<T>, from: Int) -> Window<T>(d) {
    return Window { items: d, from: from }
}

fn first<T>(w: Window<T>(?d)) -> T in w { return w.items[w.from] }

fn main() [use] {
    use StdConsole()
    let h = Mut Holder { label: "h", cells: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }) }
    let w: Window<Mut Cell>(h.cells) = window(h.cells, 1)
    h.label = "relabelled"
    let c = first(w)
    c.v = 20
    let s = h.label
    for x in h.cells { s = "${s} ${x.v}" }
    println(s)
}
//= stdout
//= relabelled 1 20

//--- a_writable_handle_into_one_of_two_fields
// [proj-root-path] Two paths below one variable are one container: the
// answer is a writable place in either field. (A write to a third field
// ends it, as one to the whole variable would: the link is in the paths'
// common prefix.)
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { name: Str, members: Mut List<Mut Player>, bench: Mut List<Mut Player> }

fn either_mut(t: Mut Team, i: Int, first: Bool) -> (Mut Player in (t.members | t.bench))? => t {
    if first { return get(t.members, i) }
    return get(t.bench, i)
}

fn main() [use] {
    use StdConsole()
    let t = Mut Team { name: "x", members: Mut List(Mut Player { hp: 5 }), bench: Mut List(Mut Player { hp: 6 }) }
    let a = either_mut(t, 0, false) ?: return
    a.hp = 9
    t.name = "y"
    let b = either_mut(t, 0, true) ?: return
    b.hp = 8
    let s = t.name
    for p in t.members { s = "${s} ${p.hp}" }
    for p in t.bench { s = "${s} ${p.hp}" }
    println(s)
}
//= stdout
//= y 8 9
