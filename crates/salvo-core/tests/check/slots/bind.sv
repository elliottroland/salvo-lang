// Root slots in the types: what a slot binds at a call, and the fate links
// the bound type's roots carry.

//--- slot_join_names_every_root
// [proj-root-slot] [fate-link] A slot used twice binds the join of both
// arguments' roots, and the result's fate links reach each of them: a
// write to either root, then a use of the pick, is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn across(squad: Mut List<Mut Player>, other: Mut List<Mut Player>, c: Bool) -> None => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return
    let q = get(other, 0) ?: return
    let w = pick(p, q, c)
    //~ type[proj(squad, other) Mut Player]
    type?(w)
    add(other, Mut Player { name: "n", hp: 2 })
    //~ error[fate-poison:shared-root]
    let _hp = w.hp
}

fn with_owned(squad: Mut List<Mut Player>, d: Mut Player, c: Bool) -> None => squad: Mut, d: Mut {
    let p = get(squad, 0) ?: return
    let x = pick(p, d, c)
    //~ type[proj(squad, d) Mut Player]
    type?(x)
    d.hp = 3
    //~ error[fate-poison:shared-root]
    let _hp = x.hp
}

fn owned_temporaries(c: Bool) -> None {
    let o = pick(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 2 }, c)
    //~ type[Mut Player]
    type?(o)
    let _o = o
}

//--- slot_types_at_calls
// [proj-root-slot] [proj-root-subst] What a slot binds, as `type?` reports
// it: a type variable binds the element, the slot its roots, and the
// result names them (collapsed: `hurt`'s elements are in `squad`). A slot
// against a mixed union binds arm by arm (`map`'s `proj(?u) U` collects
// both kinds; `remove_first` keeps both arms).
struct Player canbe Mut { name: Str, hp: Int }

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn reads(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let _g = get(hurt, 0)
    //~ type[(proj(squad) Mut Player)?]
    type?(_g)
    let _f = first(hurt)
    //~ type[(proj(squad) Mut Player)?]
    type?(_f)
    let _it = iter(hurt)
    //~ type[Mut ListIter<proj(squad) Mut Player>(hurt)]
    type?(_it)
    let _names = map(hurt, (p) -> p.name)
    //~ type[Mut List<Str>]
    type?(_names)
    let _r = remove_first(hurt)
    //~ type[(proj(squad) Mut Player)?]
    type?(_r)
}

fn copies(xs: List<Str>) -> None {
    let _c = copy(get(xs, 0))
    //~ type[Str?]
    type?(_c)
}

fn mixed(xs: List<Str>) -> None {
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 0) ?: unreachable!())
    add(ms, label(3))
    let _both = map(ms, (v) -> v)
    //~ type[Mut List<proj(xs) Str | Str>]
    type?(_both)
    let _rm = remove_first(ms)
    //~ type[proj(xs) Str | Str | None]
    type?(_rm)
}

//--- slot_join_refuses_what_the_container_does_not_hold
// [proj-root-slot] [proj-type-arg] `add(hurt, …)` binds `hurt`'s slot from
// both arguments: an owned temporary is not a projection into `squad`, and a
// place in `other` joins `{squad, other}`, which `hurt`'s exact element type
// refuses.
struct Player canbe Mut { name: Str, hp: Int }

fn adds(squad: Mut List<Mut Player>, other: Mut List<Mut Player>) -> None => squad: Mut, other: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[proj-type:owned-value]
    add(hurt, Mut Player { name: "n", hp: 1 })
    let o = get(other, 0) ?: return
    //~ error[proj-handle:plain-projection-mutated]
    add(hurt, o)
}

//--- a_join_in_one_container_keeps_the_position
// [proj-root-slot] [proj-handle] Two positions in one container join to a
// position in it (the kind join: `ref` for one root), which a write may go
// through; an owned value stored into a list of positions is in no
// container, named or not; a pick of a projection and a temporary may be
// the temporary, so it is not bound.
struct Player canbe Mut { name: Str, hp: Int }

fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn one(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let a = get(squad, 0) ?: return
    let b = get(squad, 1) ?: return
    let w = pick(a, b, c)
    //~ type[proj(squad) Mut Player]
    type?(w)
    w.hp = 3
}

fn named(squad: Mut List<Mut Player>, d: Mut Player) -> None => squad: Mut, !d {
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ error[proj-type:owned-value]
    add(hurt, d)
}

fn temp(squad: Mut List<Mut Player>, c: Bool) -> None => squad: Mut {
    let a = get(squad, 0) ?: return
    //~ error[proj-anywhere:temporary]
    let _w = pick(a, Mut Player { name: "t", hp: 1 }, c)
}

//--- a_mixed_list_of_positions_takes_an_owned_value
// [proj-root-slot] [proj-mixed] A list whose element type has an owned arm
// takes an owned value there: only a slot of positions alone refuses one.
struct Player canbe Mut { name: Str, hp: Int }

fn mixed(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let ms: Mut List<proj(squad) Mut Player | Mut Player> = Mut List()
    add(ms, Mut Player { name: "o", hp: 1 })
    let _n = size(ms)
}
