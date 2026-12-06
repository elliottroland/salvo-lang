// Writing through `get`'s projections, user locators, anchored projection
// parameters, `Disjoint` and the `Get` group, on both backends
// [proj-handle] [col-locate] [proj-anchor] [proj-disjoint] [proj-root].

//--- writing_through_get_on_every_container
// [col-locate] `get` is the locator of a list, a deque and a map, optional
// and total: on `Mut` elements its projection is written through.
struct Player canbe Mut { name: Str, hp: Int }

fn hp(xs: List<Mut Player>, i: Int) -> Int {
    let p = get(xs, i) ?: unreachable!()
    return p.hp
}

fn main() [use] {
    use StdConsole()
    let squad = List(Mut Player { name: "Ada", hp: 10 }, Mut Player { name: "Bo", hp: 7 })
    let first = get(squad, 0) ?: unreachable!()
    first.hp = first.hp + 5
    let i = 1
    if i is Idx(squad) {
        let second = get(squad, i)
        second.hp = second.hp * 2
    }
    println("${hp(squad, 0)} ${hp(squad, 1)}")
    let d: Mut Deque<Mut Player> = mut_deque_of()
    add_last(d, Mut Player { name: "Cy", hp: 5 })
    let g = get(d, 0) ?: unreachable!()
    g.hp = 50
    let j = 0
    if j is Idx(d) {
        let h = get(d, j)
        h.hp = h.hp + 1
    }
    let g2 = get(d, 0) ?: unreachable!()
    println(g2.hp)
    let m = Mut Map<Str, Mut Player>()
    put(m, "a", Mut Player { name: "Di", hp: 4 })
    let e = get(m, "a") ?: unreachable!()
    e.hp = 40
    let k = "a"
    if k is KeyOf(m) {
        let f = get(m, k)
        f.hp = f.hp + 2
    }
    let e2 = get(m, "a") ?: unreachable!()
    println(e2.hp)
}
//= stdout
//= 15 14
//= 51
//= 42

//--- user_locators_delegate_and_search
// [proj-handle] [proj-root] A locator delegating to `get`, a search loop, a
// field path; the root inferred from the one kept non-scalar parameter, or
// named where there are two.
struct Player canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }

fn leader(team: Team) -> (Mut Player in team)? {
    return get(team.roster, 0)
}

fn find(team: Team, name: Str) -> (Mut Player in team)? {
    for p in team.roster {
        if p.name == name { return p }
    }
    return None
}

fn coach(team: Team) -> Str in team {
    return team.coach
}

fn main() [use] {
    use StdConsole()
    let team = Team { coach: "Zed", roster: List(Mut Player { name: "Di", hp: 3 }, Mut Player { name: "Ed", hp: 4 }) }
    let l = leader(team) ?: unreachable!()
    l.hp = 30
    let f = find(team, "Ed") ?: unreachable!()
    f.hp = f.hp + 1
    let a = get(team.roster, 0) ?: unreachable!()
    let b = get(team.roster, 1) ?: unreachable!()
    println("${a.hp} ${b.hp} ${coach(team)}")
}
//= stdout
//= 30 5 Zed

//--- anchored_projection_parameters
// [proj-anchor] Two projections anchored at one container may be one
// element; a `Mut … in _` parameter takes a projection or an owned value.
struct Player canbe Mut { name: Str, hp: Int }

fn strike(squad: List<Mut Player>, a: Mut Player in squad, d: Mut Player in squad) -> None {
    a.hp = a.hp - 1
    d.hp = d.hp - 2
}

fn heal(p: Mut Player in ?root) -> None {
    p.hp = p.hp + 1
}

fn main() [use] {
    use StdConsole()
    let squad = List(Mut Player { name: "Ada", hp: 10 }, Mut Player { name: "Bo", hp: 7 })
    strike(squad, get(squad, 0) ?: unreachable!(), get(squad, 1) ?: unreachable!())
    strike(squad, get(squad, 0) ?: unreachable!(), get(squad, 0) ?: unreachable!())
    heal(get(squad, 1) ?: unreachable!())
    let mine = Mut Player { name: "Cy", hp: 1 }
    heal(mine)
    let a = get(squad, 0) ?: unreachable!()
    let b = get(squad, 1) ?: unreachable!()
    println("${a.hp} ${b.hp} ${mine.hp}")
}
//= stdout
//= 6 6 2

//--- two_get_projections_proven_disjoint
// [proj-disjoint] Two `get` projections into one list, proven apart, are
// written and passed together.
struct Player canbe Mut { name: Str, hp: Int }

fn duel(a: Mut Player, d: Mut Player) -> None {
    a.hp = a.hp + 1
    d.hp = d.hp - 1
}

fn main() [use] {
    use StdConsole()
    let squad = List(Mut Player { name: "Ada", hp: 10 }, Mut Player { name: "Bo", hp: 7 })
    let a = get(squad, 0) ?: unreachable!()
    let d = get(squad, 1) ?: unreachable!()
    if d is Disjoint(a) {
        a.hp = a.hp + 10
        d.hp = d.hp + 10
        duel(a, d)
    }
    let same = get(squad, 0) ?: unreachable!()
    println("${a.hp} ${d.hp} ${same is Disjoint(a)}")
}
//= stdout
//= 21 16 false

//--- a_locator_passed_as_a_fn_value
// [col-locate] A generic algorithm asks for `?Get`, and the caller's
// `get` fills it; a lambda answering `get` is a locator value too.
struct Counter canbe Mut { n: Int }

fn bump_at<C, L>(c: C, l: L, ?Get<C, L, Mut Counter>) -> None {
    let counter = get(c, l) ?: return
    counter.n = counter.n + 1
}

fn bump_with(cs: List<Mut Counter>, i: Int, locate: (c: List<Mut Counter>, k: Int) -> (Mut Counter in c)?) -> None {
    let counter = locate(cs, i) ?: return
    counter.n = counter.n + 10
}

fn main() [use] {
    use StdConsole()
    let cs = List(Mut Counter { n: 1 }, Mut Counter { n: 2 })
    bump_at(cs, 0)
    bump_at(cs, 5)
    bump_with(cs, 1, (c: List<Mut Counter>, k: Int) -> get(c, k))
    let a = get(cs, 0) ?: unreachable!()
    let b = get(cs, 1) ?: unreachable!()
    println("${a.n} ${b.n}")
}
//= stdout
//= 2 12

//--- a_union_element_narrowed_and_read
// [proj-handle] [rs-path] A `get` projection of a union element, narrowed by
// `is`, reads the arm it holds while the list is read beside it.
struct A canbe Mut { x: Int }
struct B canbe Mut { y: Int }

fn main() [use] {
    use StdConsole()
    let xs = Mut List<MAB>()
    add(xs, Mut A { x: 1 })
    add(xs, Mut B { y: 2 })
    let h = get(xs, 0) ?: unreachable!()
    if h is A {
        println("${h.x} ${size(xs)}")
    }
    let k = get(xs, 1) ?: unreachable!()
    if k is B {
        println("${k.y}")
    }
}

type AOrB = A | B
type MAB = Mut A | Mut B
//= stdout
//= 1 2
//= 2
