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

//--- an_owned_value_stands_in_a_read_only_projection_slot
// [proj-type] [proj-local] A read-only projection is a value of its type a
// program cannot tell from a copy, so `X <: proj X` in storage as in
// arguments: a projection local may be assigned an owned value, a written
// root accepts one, and a pick or a branch joining a projection and an owned
// value of its type is the projection (one arm).
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() -> None {
    let xs = List("a", "b")
    let k = get(xs, 0)
    k = "none"
    k = label(1)
    let _l = k
    let _v: proj(xs) Str = "literal"
    let _name = get(xs, 1) ?: "anonymous"
    //~ type[proj(xs) Str]
    type?(_name)
    let _other = get(xs, 5) ?: label(size(xs))
    //~ type[proj(xs) Str]
    type?(_other)
    let text = "hello"
    let _part = substr(text, 1, 3) ?: ""
    //~ type[proj(text) Str]
    type?(_part)
    let c = size(xs) > 1
    let _joined = if c { get(xs, 0) ?: unreachable!() } else { label(2) }
    //~ type[proj(xs) Str]
    type?(_joined)
    let _opt = if c { get(xs, 0) } else { "x" }
    //~ type[(proj(xs) Str)?]
    type?(_opt)
    // An owned annotation over a projection is still the silent copy.
    //~ error[proj-local:owned-annotation]
    let _u: Str = get(xs, 0) ?: unreachable!()
}

//--- an_owned_value_is_stored_in_a_projection_slot
// [proj-type] [proj-consume] A list of read-only projections, a struct's
// `proj` field and a union arm in one may hold owned values beside
// projections: storing an owned value there is storing it. Storing a
// projection into a projection slot is not giving it away; an owned field
// refuses one.
struct Holder { elem: proj Str }
struct Owner { elem: Str }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn show_all(vs: List<proj Str>) -> Int {
    return size(vs)
}

fn main() -> None {
    let xs = List("a", "b")
    let views: Mut List<proj(xs) Str> = Mut List()
    add(views, get(xs, 0) ?: unreachable!())
    add(views, "extra")
    add(views, label(3))
    let e = get(xs, 9) ?: label(4)
    add(views, e)
    let _n = show_all(views)
    let _h = Holder { elem: label(5) }
    let _g = Holder { elem: get(xs, 1) ?: unreachable!() }
    let arms: Mut List<proj(xs) Str | Int> = Mut List()
    add(arms, 1)
    add(arms, get(xs, 0) ?: unreachable!())
    add(arms, label(6))
    //~ error[struct-decl:field-mismatch]
    let _o = Owner { elem: get(xs, 0) ?: unreachable!() }
}

//--- an_owned_linear_value_is_never_held_by_a_projection
// [proj-type] The exception: a linear value must be used and nothing may
// consume a projection, so an owned one fits a projection only as an
// argument the callee keeps.
linear struct Handle { fd: Int }

fn close(h: Handle) [] -> None => !h {}

fn peek(h: proj Handle) [] -> Int {
    return h.fd
}

fn main() -> None {
    let mine = Handle { fd: 1 }
    let _n = peek(mine)
    //~ error[proj-type:linear-owned]
    let _p: proj Handle = Handle { fd: 2 }
    close(mine)
}

//--- a_result_union_may_answer_an_owned_arm
// [proj-readonly-return] Only the projection arms of a result union are
// derived from its root; an owned arm, or an owned value where a read-only
// projection is answered, is free.
fn f(s: Str, n: Int) -> proj(s) Str | Int {
    if n > 0 {
        return n
    }
    return s
}

fn pick(s: Str, n: Int) -> proj(s) Str {
    if n > 5 {
        return "big"
    }
    return s
}

fn main() -> None {
    let s = "abc"
    let _r = f(s, 3)
    //~ type[proj(s) Str | Int]
    type?(_r)
    let _p = pick(s, 9)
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

//--- a_read_only_result_answered_by_an_if
// [proj-readonly-return] A join of borrows is a borrow of every root it
// joins: each branch answers for itself, so a branch from a root the
// result does not name is refused there.
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> proj Str? {
    return if left { get(xs, 0) } else { get(ys, 0) }
}

fn pick_named(xs: List<Str>, ys: List<Str>, left: Bool) -> proj(xs, ys) Str {
    return if left { get(xs, 0) ?: unreachable!() } elif size(ys) > 1 { get(ys, 1) ?: unreachable!() } else { get(ys, 0) ?: unreachable!() }
}

fn pick_one(xs: List<Str>, ys: List<Str>, left: Bool) -> proj(xs) Str? {
    //~ error[proj-readonly-return:not-derived]
    return if left { get(xs, 0) } else { get(ys, 0) }
}
