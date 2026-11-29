// [proj-root-slot] [proj-root-subst] [proj-root-temp] [proj-root-none]
// Sources of a projection's or a view's roots that the types say, with no
// read-back from fate links: a view parameter's root slot, an element of a
// list of such views, the element a walk's `Next` claim projects (a lambda
// over an adaptor), a field read off a pick, a re-typed read, and a
// literal's root a field names inside a list.

//--- roots_said_by_types
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}
fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: 1 }
}
struct Bag<T>(d) {
    ws: List<Window<T>(d)>,
    n: Int
}
struct P canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { members: Mut List<Mut P> }
fn one(w: Window<Mut Cell>(?d), ws: List<Window<Mut Cell>(?d)>) -> None {
    //~ type[Window<Mut Cell>(d)]
    type?(w)
    for x in ws {
        //~ type[Window<Mut Cell>(d) in ws]
        type?(x)
        let _y = x
    }
}
fn second(teams: List<Team>) -> Int => teams {
    let p = get((get(teams, 0) ?: return 0).members, 1) ?: return 0
    //~ type[Mut P in teams]
    type?(p)
    return p.hp
}
fn main() -> None {
    let squad = Mut List(Mut P { name: "a", hp: 1 })
    let n = reduce(filtering(iter(squad), (q) -> q.hp > 0), 0, (a, p) -> {
        // A `Mut P in squad` no annotation spells (a written one is a
        // position): its root says it.
        //~ proj[squad live]
        proj?(p)
        a + p.hp })
    let ws = List("w")
    let w = get((ws: -NonEmpty), 0) ?: unreachable!()
    //~ type[Str in ws]
    type?(w)
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 2 }
    let b = Bag { ws: List(window(q, 0), window(q, 1)), n: 2 }
    //~ type[Bag<Mut Cell>(q)]
    type?(b)
    let _m = n + b.n + size(w)
}

//--- a_view_parameters_field_takes_only_its_roots
// [proj-root-slot] A view parameter's root slot is in its type, so its field
// takes a string in that slot and no other parameter's.
struct Cursor(r) canbe Mut { str: Str in r, pos: Int }
fn set(cursor: Mut Cursor(?r), same: Cursor(?r), other: Cursor(?o)) -> None => cursor: Mut, same, other {
    cursor.str = same.str
    //~ error[var-no-widen:assign-mismatch]
    cursor.str = other.str
}
fn main() -> None {
}

//--- a_re_typed_read_is_its_place
// [qual-retype] [fate-link] A re-typed read is the place it re-types: what
// a call finds in it is in that place, and a call writing it writes that
// place, poisoning what was bound from it.
fn main() [use] -> None {
    use StdConsole()
    let ys = Mut List("a", "b")
    let s = get(ys, 0) ?: unreachable!()
    let t = get((ys: -NonEmpty), 1) ?: unreachable!()
    //~ type[Str in ys]
    type?(t)
    println(t)
    add((ys: -NonEmpty), "c")
    //~ error[fate-poison:shared-root]
    println(s)
}
