// Writing through a projection, locators and their roots, consuming a
// projection, and the roots written on a local [proj-handle] [proj-root]
// [proj-consume] [proj-local].

//--- writing_through_a_projection
// [proj-handle] A `get` on a `List<Mut X>` answers a position, which may be
// written through and passed where a `Mut X` is expected; one on a
// `List<X>` is read-only [proj-readonly]; a `proj Mut X` with no known
// place (an iterator's element, a lambda's result) may only be read.
struct Player canbe Mut { name: Str, hp: Int }

fn heal(p: Mut Player) -> None {
    p.hp = p.hp + 1
}

fn writes_a_mut_element(live: List<Mut Player>) -> None {
    let b = get(live, 0) ?: unreachable!()
    b.hp = 1
    heal(b)
    heal(get(live, 0) ?: unreachable!())
}

fn refuses_a_read_only_element(fixed: List<Player>) -> None {
    let a = get(fixed, 0) ?: unreachable!()
    //~ error[proj-readonly:field-write]
    a.hp = 1
}

fn refuses_an_iterator_element(live: List<Mut Player>) -> None {
    for p in iter(live) {
        //~ error[proj-handle:no-place-write]
        p.hp = 3
    }
}

fn refuses_a_host_reader(arr: Array<Mut Player>) -> None {
    let w = get(arr, 0) ?: unreachable!()
    //~ error[proj-handle:no-place-write]
    w.hp = 3
    //~ error[proj-handle:plain-projection-mutated]
    heal(w)
}

// A fn value whose result is a writable projection is a locator: what it
// answers is a position.
fn writes_a_locator_value(live: List<Mut Player>, pick: (c: List<Mut Player>) -> proj(c) Mut Player?) -> None {
    let q = pick(live) ?: unreachable!()
    q.hp = 3
    heal(q)
}

//--- a_proj_mut_parameter_is_a_kept_mut_parameter
// [proj-handle] [proj-type] `p: proj Mut Player` means what a kept
// `p: Mut Player` means: the body writes through it, and it takes a
// writable projection or an owned `Mut Player`.
struct Player canbe Mut { name: Str, hp: Int }

fn relabel(p: proj Mut Player) -> None {
    p.name = "x"
}

fn callers(vs: List<Mut Player>) -> None {
    relabel(get(vs, 0) ?: unreachable!())
    let mine = Mut Player { name: "a", hp: 1 }
    relabel(mine)
}

//--- a_projection_is_never_given_away
// [proj-consume] Passing a projection where it is consumed, or returning it
// as an owned value, is one error naming `copy`.
struct Player canbe Mut { name: Str, hp: Int }

fn eat(p: Player) -> None => !p {}

fn give(xs: List<Player>) -> Player {
    let p = get(xs, 0) ?: unreachable!()
    //~ error[proj-consume:moved]
    return p
}

fn feed(xs: List<Player>) -> None {
    let p = get(xs, 0) ?: unreachable!()
    //~ error[proj-consume:moved]
    eat(p)
    eat(copy(get(xs, 0) ?: unreachable!()))
}

//--- a_writable_root_is_inferred_from_one_candidate
// [proj-root] One kept non-scalar parameter: the root is inferred. A read-only
// result with no root borrows from every kept non-scalar parameter.
struct Player canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }

fn leader(team: Team) -> proj Mut Player? {
    return get(team.roster, 0)
}

fn nth(team: Team, i: Int) -> proj Mut Player? {
    return get(team.roster, i)
}

fn pick(a: List<Str>, b: List<Str>, left: Bool) -> proj Str? {
    if left { return get(a, 0) }
    return get(b, 0)
}

fn either(a: List<Str>, b: List<Str>, left: Bool) -> proj(a, b) Str? {
    if left { return get(a, 0) }
    return get(b, 0)
}

fn uses(team: Team) -> None {
    let l = leader(team) ?: unreachable!()
    l.hp = 1
    let n = nth(team, 0) ?: unreachable!()
    n.hp = 2
}

//--- a_writable_root_is_required_with_two_candidates
struct Player canbe Mut { name: Str, hp: Int }

//~ error[proj-root:ambiguous]
fn either(a: List<Mut Player>, b: List<Mut Player>) -> proj Mut Player? {
    return get(a, 0)
}

//--- a_writable_projection_has_one_root
struct Player canbe Mut { name: Str, hp: Int }

//~ error[proj-root:several]
fn both(a: List<Mut Player>, b: List<Mut Player>) -> proj(a, b) Mut Player? {
    return get(a, 0)
}

//--- a_writable_projection_needs_a_root
struct Player canbe Mut { name: Str, hp: Int }

//~ error[proj-infer:return-no-source]
fn nowhere(n: Int) -> proj Mut Player? {
    return None
}

//--- a_locals_written_root_is_checked
// [proj-local] A root written on a local is checked against where the value
// is; an owned annotation over a projection is refused, naming `copy`.
fn roots(xs: List<Str>, ys: List<Str>) -> None {
    let _s: proj(xs) Str = get(xs, 0) ?: unreachable!()
    //~ error[proj-local:root-mismatch]
    let _t: proj(ys) Str = get(xs, 0) ?: unreachable!()
    //~ error[proj-local:owned-annotation]
    let _u: Str = get(xs, 0) ?: unreachable!()
    let _v: Str = copy(get(xs, 0) ?: unreachable!())
    let _w: (proj(xs) Str)? = get(xs, 0)
}

//--- a_narrowed_union_projection_is_read_only
// [proj-handle] A position over a union element, narrowed to one arm by `is`,
// is read through the arm; writing through it is not supported yet.
struct A canbe Mut { x: Int }
struct B canbe Mut { y: Int }

fn bump(a: Mut A) -> None {
    a.x = a.x + 1
}

fn uses(xs: List<Mut A | Mut B>) -> Int {
    let h = get(xs, 0) ?: unreachable!()
    if h is A {
        //~ error[proj-handle:narrowed-union-write]
        h.x = 5
        //~ error[proj-handle:narrowed-union-write]
        bump(h)
        return h.x
    }
    return 0
}

//--- a_user_containers_locator_answers_a_place_in_it
// [col-locate] [place] A locator over an array field answers an index step
// of it; a fresh value is no place in the container.
struct Player canbe Mut { name: Str, hp: Int }

struct Roster canbe Mut {
    items: Mut Array<Mut Player>,
    len: Int
}

fn first(r: Roster) -> proj(r) Mut Player {
    return r.items[0]
}

fn newest(r: Roster) -> proj(r) Mut Player {
    //~ error[proj-readonly-return:not-derived]
    return Mut Player { name: "x", hp: 0 }
}
