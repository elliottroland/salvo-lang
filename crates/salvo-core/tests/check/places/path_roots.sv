// [proj-root-path] A root may be a static path below a parameter or a
// local: fields and tuple positions. A write to another field spares a
// projection in the path; a write to the path, below it, or to the whole
// variable ends it.

struct Player canbe Mut { hp: Int }
struct Team canbe Mut { name: Str, members: Mut List<Mut Player>, bench: Mut List<Mut Player> }
struct League canbe Mut { teams: Mut List<Mut Team> }

fn pick(t: Mut Team, i: Int) -> (Mut Player in t.members)? => t { return get(t.members, i) }

fn either(t: Team, i: Int, first: Bool) -> (Player in (t.members | t.bench))? => t {
    return if first { get(t.members, i) } else { get(t.bench, i) }
}

// Two paths below one variable are places in one root: writable.
fn either_mut(t: Mut Team, i: Int, first: Bool) -> (Mut Player in (t.members | t.bench))? => t {
    return if first { get(t.members, i) } else { get(t.bench, i) }
}

fn write_either(t: Mut Team) -> None {
    let a = either_mut(t, 0, false) ?: return
    a.hp = 5
}

fn retitle(t: Mut Team) -> None {
    t.name = "renamed"
}

// A sibling write spares a handle into another field, through a call as
// written directly.
fn relabel(t: Mut Team) -> None {
    let a = pick(t, 0) ?: return
    t.name = "renamed"
    a.hp = 1
    let b = get(t.members, 0) ?: return
    t.name = "again"
    b.hp = 2
}

// A write to the path, under it, or to the whole variable ends it.
fn overlapping(t: Mut Team, other: Mut List<Mut Player>) -> None {
    let a = pick(t, 0) ?: return
    t.members = other
    //~ error[fate-poison:shared-root]
    a.hp = 1
    let b = pick(t, 0) ?: return
    add(t.members, Mut Player { hp: 3 })
    //~ error[fate-poison:shared-root]
    b.hp = 1
    let c = pick(t, 0) ?: return
    retitle(t)
    //~ error[fate-poison:shared-root]
    c.hp = 1
}

fn whole(u: Mut Team) -> None {
    let t = Mut Team { name: "t", members: Mut List(), bench: Mut List() }
    let a = pick(t, 0) ?: return
    t = u
    //~ error[fate-poison:shared-root]
    a.hp = 1
}

// Several paths below one parameter end at a write to either.
fn joined(t: Mut Team) -> None {
    let a = either(t, 0, true) ?: return
    let _h = a.hp
    add(t.bench, Mut Player { hp: 4 })
    //~ error[fate-poison:shared-root]
    let _k = a.hp
}

// A narrower root fits a wider one; not the reverse, nor a sibling.
fn widen(t: Mut Team) -> None {
    let a: Mut Player in t = pick(t, 0) ?: return
    a.hp = 1
    //~ error[proj-local:root-mismatch]
    let b: Mut Player in t.bench = pick(t, 0) ?: return
    b.hp = 2
}

fn narrower(t: Mut Team, i: Int) -> (Mut Player in t)? => t { return pick(t, i) }

//~ error[proj-readonly-return:not-derived]
fn wrong_field(t: Mut Team, i: Int) -> (Mut Player in t.members)? => t { return get(t.bench, i) }

// A parameter's type names a path below another parameter.
fn names_of(t: Team, xs: List<Str in t.name>) -> Int => t, xs { return size(xs) }

// A path is resolved against its variable's type.
//~ error[struct-field-resolve:no-field]
fn unknown(t: Mut Team, i: Int) -> (Mut Player in t.membrs)? => t { return get(t.members, i) }

//~ error[proj-root-path:dynamic-step]
fn dynamic(l: Mut League, i: Int) -> (Mut Team in l.teams[0])? => l { return get(l.teams, i) }

fn tuple(p: (Str, Mut List<Mut Player>), i: Int) -> (Mut Player in p.1)? => p { return get(p.1, i) }

// A slot binds a path argument's root; joined with a sibling path, the
// value is in both.
fn pick2<T>(a: T in ?r, b: T in ?r, left: Bool) -> T in ?r { return if left { a } else { b } }

fn slotted(t: Mut Team) -> None {
    let x = get(t.members, 0) ?: return
    let y = get(t.members, 1) ?: return
    let p = pick2(x, y, true)
    t.name = "x"
    //~ type[Mut Player in t.members]
    type?(p)
    p.hp = 1
}

fn slotted_join(t: Mut Team) -> None {
    let x = get(t.members, 0) ?: return
    let z = get(t.bench, 0) ?: return
    let q = pick2(x, z, true)
    //~ type[Mut Player in (t.members | t.bench)]
    type?(q)
    q.hp = 2
}

// A projection into a projection's path is in the projection's root.
fn league(l: Mut League) -> None {
    let t = get(l.teams, 0) ?: return
    let a = pick(t, 0) ?: return
    a.hp = 1
}

// A value joined from two paths of one variable lies in their common
// prefix: a write to either path ends it, through a slot as through two
// arguments naming one variable.
fn slotted_write(t: Mut Team, other: Mut List<Mut Player>) -> None {
    let x = get(t.members, 0) ?: return
    let z = get(t.bench, 0) ?: return
    let q = pick2(x, z, false)
    t.bench = other
    //~ error[fate-poison:shared-root]
    q.hp = 2
}

fn two(a: Team, b: Team, l: Bool) -> (Player in (a.members | b.bench))? => a, b {
    return if l { get(a.members, 0) } else { get(b.bench, 0) }
}

fn two_args(t: Mut Team, u: Mut Team, other: Mut List<Mut Player>) -> None {
    let r = two(t, u, false) ?: return
    u.bench = other
    //~ error[fate-poison:shared-root]
    let _h = r.hp
}

// A write through an alias is a write to the place it names.
fn aliased(t: Mut Team) -> None {
    alias n = t.name
    alias m = t.members
    let a = pick(t, 0) ?: return
    n = "renamed"
    a.hp = 1
    add(m, Mut Player { hp: 3 })
    //~ error[fate-poison:shared-root]
    a.hp = 2
}

// A parameter anchored in a path is spared by a write to a sibling field,
// and ended by one to the path.
fn heal(t: Mut Team, p: Mut Player in t.members, other: Mut List<Mut Player>) -> None => t, p {
    t.name = "healed"
    p.hp = 99
    t.members = other
    //~ error[fate-poison:shared-root]
    p.hp = 1
}

// Tuple positions and fields chain in a path.
struct Squad canbe Mut { label: Str, items: Mut List<Mut Player> }

fn nested(p: (Mut Squad, Int), i: Int) -> (Mut Player in p.0.items)? => p { return get(p.0.items, i) }

fn deep(p: ((Str, Mut List<Mut Player>), Int), i: Int) -> (Mut Player in p.0.1)? => p { return get(p.0.1, i) }

// An anchor reached both directly at a path and through another anchor is
// the whole: through `p`, `q` may be in `t.members`.
fn anchors(t: Mut Team, p: Mut Player in t.members, q: Mut Player in (p | t.bench), other: Mut List<Mut Player>) -> None => t, p, q {
    t.members = other
    //~ error[fate-poison:shared-root]
    q.hp = 1
}

// A path through a tuple position spares a write to a sibling field
// below it, and a write to the path ends it (tuple elements themselves
// are not assignable).
fn tuple_fate(p: (Mut Squad, Int)) -> None {
    let a = nested(p, 0) ?: return
    p.0.label = "x"
    a.hp = 1
    add(p.0.items, Mut Player { hp: 3 })
    //~ error[fate-poison:shared-root]
    a.hp = 2
}
