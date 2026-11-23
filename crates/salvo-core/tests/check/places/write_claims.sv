// A write through a projection is a mutation of every link of its chain
// [proj-write-claims]: each link's state qualifiers are dropped and its
// provenance qualifiers stay, and the dependent claims other values hold
// about it are stripped unless the operation preserves them.

//--- a_write_through_an_element_drops_sorted
// The repro: the element write leaves `xs` unsorted, so a position demanding
// a sorted list refuses it.
struct P canbe Mut {
    hp: Int

    fn cmp(a: P, b: P) [] -> Int => a, b {
        return a.hp - b.hp
    }
}

fn search<T>(xs: Sorted<T>(?cmp) List<T>) [] -> Int => xs {
    return size(xs)
}

fn main() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    let _n = search(xs)
    let p = get(xs, 0) ?: return
    p.hp = 99
    //~ type[List<Mut P>]
    type?(xs)
    //~ error[call-resolve:no-overload-why]
    let _m = search(xs)
}

//--- the_write_strips_an_index_and_keeps_provenance
// A plain write preserves nothing: `i` loses `Idx(squad)`, whichever element
// it named. A state qualifier of the list goes; a provenance one stays.
struct P canbe Mut { hp: Int }

qualifier Fresh<T> for List<T>
provenance qualifier Loaded<T> for List<T>

fn direct(squad: Fresh Loaded List<Mut P>, i: Idx(squad) Int) -> None {
    let p = get(squad, 0) ?: return
    p.hp = 1
    //~ type[Int]
    type?(i)
    //~ type[Loaded List<Mut P>]
    type?(squad)
}

fn stepped(squad: List<Mut P>, i: Idx(squad) Int) -> None {
    let p = get(squad, i)
    p.hp++
    //~ type[Int]
    type?(i)
}

fn bump(p: Mut P) -> None {
    p.hp = p.hp + 1
}

// A call writing through an element it is lent counts the same.
fn lent(squad: Fresh List<Mut P>, i: Idx(squad) Int) -> None {
    bump(get(squad, i))
    //~ type[Int]
    type?(i)
    //~ type[List<Mut P>]
    type?(squad)
}

// So does a `for` over the list writing its elements.
fn looped(squad: Fresh List<Mut P>, i: Idx(squad) Int) -> None {
    for p in squad {
        p.hp = 0
    }
    //~ type[Int]
    type?(i)
    //~ type[List<Mut P>]
    type?(squad)
}

// A read keeps everything.
fn read(squad: Fresh List<Mut P>, i: Idx(squad) Int) -> None {
    let p = get(squad, i)
    let _hp = p.hp
    //~ type[Idx(squad) Int]
    type?(i)
    //~ type[Fresh List<Mut P>]
    type?(squad)
}

//--- update_preserves_the_index
// `update` hands the element to a callback taking it `Mut`, so the call is a
// write into `squad`'s elements: `Fresh` goes, and `Idx`, which `update`
// preserves, stays.
struct P canbe Mut { hp: Int }

qualifier Fresh<T> for List<T>

fn edit(squad: Fresh List<Mut P>, i: Idx(squad) Int) -> None {
    update(squad, i, (c) -> { c.hp = 2 })
    //~ type[Idx(squad) Int]
    type?(i)
    //~ type[List<Mut P>]
    type?(squad)
}

//--- a_collapsed_chain_writes_the_element_root
// `get(hurt, j)` collapses to a projection into `squad`: the write mutates
// `squad`, and `hurt`, whose positions did not move, keeps its claims.
struct P canbe Mut { hp: Int }

fn main() -> None {
    let squad = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 2)
    let j = 0
    let k = 0
    if j is Idx(hurt) {
        if k is Idx(squad) {
            let q = get(hurt, j)
            q.hp = 5
            //~ type[Idx(hurt) Int]
            type?(j)
            //~ type[Int]
            type?(k)
        }
    }
}

//--- a_list_of_places_lent_mut_writes_its_roots
// A callee given a list of places `Mut`, with a callback that may write
// through them, counts at the call as writing into `squad`'s elements.
struct P canbe Mut { hp: Int }

qualifier Fresh<T> for List<T>

fn each_mut<T>(xs: Mut List<proj(?root) T>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs {
        f(x)
    }
}

fn calls(squad: Fresh Mut List<Mut P>, i: Idx(squad) Int) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 3)
    each_mut(hurt, (p) -> { p.hp = 9 })
    //~ type[Int]
    type?(i)
    //~ type[Mut List<Mut P>]
    type?(squad)
}

//--- a_callee_that_may_write_the_elements_counts
// A callee whose parameter's elements are `Mut` may write through them, so
// the call drops `Sorted`, whether or not it writes on a given run; `update`
// is one, and keeps the `Idx` it preserves.
struct P canbe Mut {
    hp: Int

    fn cmp(a: P, b: P) [] -> Int => a, b {
        return a.hp - b.hp
    }
}

fn poke(xs: List<Mut P>) -> None {
    let p = get(xs, 0) ?: return
    p.hp = 99
}

fn main() -> None {
    let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    poke(xs)
    //~ type[List<Mut P>]
    type?(xs)
    let ys = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))
    let i = 0
    if i is Idx(ys) {
        update(ys, i, (c) -> { c.hp = 2 })
        //~ type[List<Mut P>]
        type?(ys)
        //~ type[Idx(ys) Int]
        type?(i)
    }
}

//--- a_write_through_one_field_keeps_claims_about_another
// Claims are matched by the link's place: a write through an element of
// `t.a` strips `Idx(t.a)` and keeps `Idx(t.b)`.
struct P canbe Mut { hp: Int }

struct Teams canbe Mut {
    a: List<Mut P>,
    b: List<Mut P>
}

fn main() -> None {
    let t = Mut Teams { a: List(Mut P { hp: 1 }), b: List(Mut P { hp: 2 }) }
    let i = 0
    let j = 0
    if i is Idx(t.a) {
        if j is Idx(t.b) {
            let p = get(t.a, i)
            p.hp = 5
            //~ type[Int]
            type?(i)
            //~ type[Idx(t.b) Int]
            type?(j)
        }
    }
}

//--- adding_to_a_list_of_places_counts_as_a_write_to_its_root
// Lending a list of places `Mut` lets the callee write through it, so even
// `add` counts as a write into `squad`'s elements.
struct P canbe Mut { hp: Int }

fn main() -> None {
    let squad = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 2)
    let i = 0
    if i is Idx(squad) {
        add(hurt, get(squad, i))
        //~ type[Int]
        type?(i)
    }
}
