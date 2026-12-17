// Writing through a projection, locators and their roots, consuming a
// projection, and the roots written on a local [proj-handle] [proj-root]
// [proj-consume] [proj-local].

//--- writing_through_a_projection
// [proj-handle] A `get` on a `List<Mut X>` answers a position, which may be
// written through and passed where a `Mut X` is expected; one on a
// `List<X>` is read-only [proj-readonly]; a `Mut X in _` with no known
// place (a lambda's result, a host reader's) may only be read.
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

fn writes_an_iterator_element(live: List<Mut Player>) -> None {
    // [iter-yield-proj] An iterator's element is a place in its source.
    for p in iter(live) {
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
fn writes_a_locator_value(live: List<Mut Player>, pick: (c: List<Mut Player>) -> (Mut Player in c)?) -> None {
    let q = pick(live) ?: unreachable!()
    q.hp = 3
    heal(q)
}

//--- a_proj_mut_parameter_is_a_kept_mut_parameter
// [proj-handle] [proj-type] `p: Mut Player in _` means what a kept
// `p: Mut Player` means: the body writes through it, and it takes a
// writable projection or an owned `Mut Player`.
struct Player canbe Mut { name: Str, hp: Int }

fn relabel(p: Mut Player in ?root) -> None {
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

//--- a_projection_result_names_its_roots
// [proj-root] A result names its roots: a writable one the one container its
// place is in, a read-only one each it may be in (`in (a | b)`).
struct Player canbe Mut { name: Str, hp: Int }
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }

fn leader(team: Team) -> (Mut Player in team)? {
    return get(team.roster, 0)
}

fn nth(team: Team, i: Int) -> (Mut Player in team)? {
    return get(team.roster, i)
}

fn pick(a: List<Str>, b: List<Str>, left: Bool) -> (Str in (a | b))? {
    if left { return get(a, 0) }
    return get(b, 0)
}

fn either(a: List<Str>, b: List<Str>, left: Bool) -> (Str in (a | b))? {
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

//~ error[proj-root:several]
fn either(a: List<Mut Player>, b: List<Mut Player>) -> (Mut Player in (a | b))? {
    return get(a, 0)
}

//--- a_writable_projection_has_one_root
struct Player canbe Mut { name: Str, hp: Int }

//~ error[proj-root:several]
fn both(a: List<Mut Player>, b: List<Mut Player>) -> (Mut Player in (a | b))? {
    return get(a, 0)
}

//--- a_writable_projection_needs_a_root
struct Player canbe Mut { name: Str, hp: Int }

//~ error[proj-type:rootless]
fn nowhere(n: Int) -> (Mut Player in _)? {
    return None
}

//--- a_locals_written_root_is_checked
// [proj-local] A root written on a local is checked against where the value
// is; an owned annotation over a projection is refused, naming `copy`.
fn roots(xs: List<Str>, ys: List<Str>) -> None {
    let _s: Str in xs = get(xs, 0) ?: unreachable!()
    //~ error[proj-local:root-mismatch]
    let _t: Str in ys = get(xs, 0) ?: unreachable!()
    //~ error[proj-local:owned-annotation]
    let _u: Str = get(xs, 0) ?: unreachable!()
    let _v: Str = copy(get(xs, 0) ?: unreachable!())
    let _w: (Str in xs)? = get(xs, 0)
}

//--- an_owned_value_enters_a_projection_slot_only_through_an_owner
// [proj-mixed] [proj-local] A slot typed `T in xs` holds only
// projections: an owned value enters it only through an owner, a literal (a
// constant place) or a named value; a computed one is refused with the
// remedies (bind it, or write the mixed type). A pick or a branch joining a
// projection and a literal is the projection; joining a computed value keeps
// both arms, and joining a named one has it among the roots.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() -> None {
    let xs = List("a", "b")
    let k = get(xs, 0)
    k = "none"
    //~ error[proj-type:owned-value]
    k = label(1)
    let d = label(2)
    k = d
    let _l = k
    let _v: Str in xs = "literal"
    //~ error[proj-type:owned-value]
    let _w: Str in xs = label(3)
    let e = label(4)
    // A named value is a root of the slot: a written root set names it.
    //~ error[proj-local:root-mismatch]
    let _x: Str in xs = e
    let _x2: Str in (xs | e) = e
    let _m: Text(xs) = Owned label(5)
    let _name = get(xs, 1) ?: "anonymous"
    //~ type[Str in xs]
    type?(_name)
    let _other = get(xs, 5) ?: label(size(xs))
    //~ type[Str in xs | Str]
    type?(_other)
    let f = label(6)
    let _named = get(xs, 5) ?: f
    //~ type[Str in (xs | f)]
    type?(_named)
    //~ error[proj-type:owned-value]
    let _y: Str in xs = get(xs, 5) ?: label(7)
    let text = "hello"
    let _part = substr(text, 1, 3) ?: ""
    //~ type[Str in text]
    type?(_part)
    let c = size(xs) > 1
    let _joined = if c { get(xs, 0) ?: unreachable!() } else { label(2) }
    //~ type[Str in xs | Str]
    type?(_joined)
    let _opt = if c { get(xs, 0) } else { "x" }
    //~ type[(Str in xs)?]
    type?(_opt)
    // An owned annotation over a projection is still the silent copy.
    //~ error[proj-local:owned-annotation]
    let _u: Str = get(xs, 0) ?: unreachable!()
}

//--- a_projection_slot_of_a_list_or_a_struct_holds_only_projections
// [proj-mixed] [proj-slot-store] [proj-consume] A list of read-only
// projections, a struct's `proj` field and a union arm in one hold
// projections, literals and named values; a computed owned value needs the
// mixed type (`List<Text(xs)>`). Storing a projection into a
// projection slot is not giving it away; an owned field refuses one, naming
// `copy`, as the generic store does.
type Text(l) = View (Str in l) | Owned Str
type Arm(l) = Seen (Str in l) | Count Int
struct Holder(r) { elem: Str in r }
struct Mixed(r) { elem: Text(r) }
struct Owner { elem: Str }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn show_all(vs: List<Str in ?root>) -> Int {
    return size(vs)
}

fn main() -> None {
    let xs = List("a", "b")
    let views: Mut List<Str in xs> = Mut List()
    add(views, get(xs, 0) ?: unreachable!())
    add(views, "extra")
    //~ error[proj-type:owned-value]
    add(views, label(3))
    // A value owned on some path is no place of `xs`: the list is not in
    // its roots.
    //~ error[proj-type:root-mismatch]
    add(views, get(xs, 9) ?: label(4))
    let e = get(xs, 9) ?: label(4)
    //~ error[proj-type:root-mismatch]
    add(views, e)
    let d = label(4)
    let named: Mut List<Str in (xs | d)> = Mut List()
    add(named, d)
    add(named, get(xs, 0) ?: unreachable!())
    let _n = show_all(views) + show_all(named)
    let mixed: Mut List<Text(xs)> = Mut List()
    add(mixed, Owned label(3))
    add(mixed, View(get(xs, 0) ?: unreachable!()))
    //~ error[call-resolve:no-overload]
    add(mixed, get(xs, 9) ?: label(4))
    //~ error[proj-type:owned-value]
    let _h = Holder { elem: label(5) }
    let _g = Holder { elem: get(xs, 1) ?: unreachable!() }
    let _i = Mixed { elem: Owned label(5) }
    let arms: Mut List<Arm(xs)> = Mut List()
    add(arms, Count 1)
    add(arms, Seen(get(xs, 0) ?: unreachable!()))
    //~ error[proj-type:owned-value]
    add(arms, Seen(label(6)))
    //~ error[proj-consume:moved]
    let _o = Owner { elem: get(xs, 0) ?: unreachable!() }
}

//--- a_mixed_value_is_one_value_whose_path_is_not_tested
// [proj-mixed] A value borrowed on one path and owned on another is one
// `Str in (xs | None)`, no union: which path it took is not known at run
// time, so a test of its roots is refused and `when` has no arms to take.
// A program that branches on it declares a union over the root.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() -> None {
    let xs = List("a", "b")
    let _size = size(xs)
    let m = get(xs, 5) ?: label(1)
    //~ type[Str in (xs | None)]
    type?(m)
    //~ error[proj-mixed:is-path]
    if m is Str in _ {
        let _k = m
    }
    //~ error[when-union-subject:not-a-union]
    let _n = when m {
        is Str { 2 }
    }
    let t: Text(xs) = if size(xs) > 5 { View(get(xs, 0) ?: unreachable!()) } else { Owned label(2) }
    let _o = when t {
        is View { 1 }
        is Owned { 2 }
    }
}

//--- a_change_to_the_root_poisons_a_mixed_value
// [proj-mixed] A shape change of `xs` poisons a value borrowed from it on
// one path and owned on another (`Str in (xs | None)`): it may be the
// borrow. A join and a pick are linked to their roots.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn take<T>(v: T) -> Int {
    return 1
}

struct Holder(r) { elem: Str in r }

// Holds the join of `v` below: a view of `xs` beside a view struct.
type Got(l) = Text (Str in l) | Box Holder(l)

// A view struct's arm may hold a projection though its type spells none,
// and a tail naming a block's local is linked through it: both poisoned.
fn views_and_block_tails() -> None {
    let xs = Mut List("a", "b")
    let c = size(xs) > 1
    let v = if c { get(xs, 0) ?: unreachable!() } else { Holder { elem: get(xs, 1) ?: unreachable!() } }
    let w = if c { let y = get(xs, 0) ?: "d"
        y } else { "e" }
    let n = if c { let y = get(xs, 0) ?: "d"
        if c { y } else { "e" } } else { "f" }
    let u = if c { { let y = get(xs, 0) ?: "d"
        y } } else { "e" }
    add(xs, "z")
    // Held, so poisoned whole: the tag test too.
    //~ error[fate-poison:shared-root]
    if v is Holder v_holder {
        let _e = v_holder.elem
    }
    //~ error[fate-poison:shared-root]
    let _r = w
    //~ error[fate-poison:shared-root]
    let _n = n
    //~ error[fate-poison:shared-root]
    let _u = u
}

fn main() -> None {
    let xs = Mut List("a", "b")
    let p = get(xs, 0) ?: label(3)
    let early = get(xs, 9) ?: label(4)
    let q = get(xs, 0) ?: "x"
    let c = size(xs) > 1
    let j = if c { get(xs, 0) ?: unreachable!() } else { label(2) }
    let _k = copy(early)
    add(xs, "z")
    //~ error[fate-poison:shared-root]
    let _e = early
    add(xs, "c")
    //~ error[fate-poison:shared-root]
    let _whole = take(p)
    //~ error[fate-poison:shared-root]
    let _q = q
    //~ error[fate-poison:shared-root]
    let _j = take(j)
}

//--- an_owned_linear_value_is_never_held_by_a_projection
// [proj-type] The exception: a linear value must be used and nothing may
// consume a projection, so an owned one fits a projection only as an
// argument the callee keeps.
linear struct Handle { fd: Int }

fn close(h: Handle) [] -> None => !h {}

fn peek(h: Handle in ?root) [] -> Int {
    return h.fd
}

fn main() -> None {
    let mine = Handle { fd: 1 }
    let _n = peek(mine)
    //~ error[proj-type:linear-owned]
    let _p: Handle in mine = Handle { fd: 2 }
    close(mine)
}

//--- a_result_union_may_answer_an_owned_arm
// [proj-readonly-return] Only the projection arms of a result union are
// derived from its root; an owned arm is free, and so is a literal where a
// read-only projection is answered [proj-mixed] [union-root].
type Arm(l) = Seen (Str in l) | Count Int

fn f(s: Str, n: Int) -> Arm(s) {
    if n > 0 {
        return Count n
    }
    return Seen s
}

fn pick(s: Str, n: Int) -> Str in s {
    if n > 5 {
        return "big"
    }
    return s
}

fn main() -> None {
    let s = "abc"
    let _r = f(s, 3)
    //~ type[Arm(s)]
    type?(_r)
    let _p = pick(s, 9)
}

//--- a_pick_with_a_literal_default_is_a_read_only_result
// [proj-readonly-return] [proj-mixed] A pick answers for each of its arms:
// a projection of a root, or a literal default (a constant place); a
// computed default needs the mixed result type.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn f(xs: List<Str>, ys: List<Str>) -> Str in (xs | ys) {
    return get(ys, 0) ?: "none"
}

fn g(xs: List<Str>, n: Int) -> Str in xs {
    //~ error[proj-type:owned-value]
    return get(xs, 0) ?: label(n)
}

fn h(xs: List<Str>, n: Int) -> Text(xs) {
    let v = get(xs, 0)
    if v is None {
        return Owned label(n)
    }
    let Some v_some = v
    return View v_some
}

fn k(xs: List<Str>, n: Int) -> Str in xs {
    let v = get(xs, 0) ?: label(n)
    //~ error[proj-type:owned-value]
    return v
}

// A mixed tail inside a join keeps its owned arm: no fold.
fn nested(xs: List<Str>, n: Int) -> Str in xs {
    let c = size(xs) > 1
    let v = if c { get(xs, 0) ?: label(n) } else { "d" }
    //~ type[Str in xs | Str]
    type?(v)
    //~ error[proj-type:owned-value]
    return v
}

fn main() -> None {
    let xs = List("a")
    let _a = f(xs, xs)
    let _b = h(xs, 1)
    //~ type[Text(xs)]
    type?(_b)
}

//--- a_narrowed_union_projection_is_read_only
// [proj-handle] A position over a union element, narrowed to one arm by `is`,
// is read through the arm; writing through it is not supported yet.
struct A canbe Mut { x: Int }
struct B canbe Mut { y: Int }
type MAB = Mut A | Mut B

fn bump(a: Mut A) -> None {
    a.x = a.x + 1
}

fn uses(xs: List<MAB>) -> Int {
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

type AOrB = A | B

//--- a_user_containers_locator_answers_a_place_in_it
// [col-locate] [place] A locator over an array field answers an index step
// of it; a fresh value is no place in the container.
struct Player canbe Mut { name: Str, hp: Int }

struct Roster canbe Mut {
    items: Mut Array<Mut Player>,
    len: Int
}

fn first(r: Roster) -> Mut Player in r {
    return r.items[0]
}

fn newest(r: Roster) -> Mut Player in r {
    //~ error[proj-readonly-return:not-derived]
    return Mut Player { name: "x", hp: 0 }
}

//--- a_read_only_result_answered_by_an_if
// [proj-readonly-return] A join of borrows is a borrow of every root it
// joins: each branch answers for itself, so a branch from a root the
// result does not name is refused there.
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> (Str in (xs | ys))? {
    return if left { get(xs, 0) } else { get(ys, 0) }
}

fn pick_named(xs: List<Str>, ys: List<Str>, left: Bool) -> Str in (xs | ys) {
    return if left { get(xs, 0) ?: unreachable!() } elif size(ys) > 1 { get(ys, 1) ?: unreachable!() } else { get(ys, 0) ?: unreachable!() }
}

fn pick_one(xs: List<Str>, ys: List<Str>, left: Bool) -> (Str in xs)? {
    //~ error[proj-readonly-return:not-derived]
    return if left { get(xs, 0) } else { get(ys, 0) }
}

//--- a_local_reassigned_from_a_loops_element_is_derived
// [proj-readonly-return] A projection local reassigned from a `for`'s
// element (or a local bound from it) still projects the walked list after
// the loop, written root or not. An element of another list is refused at
// the assignment ([proj-local]: an unannotated local's roots are its
// initializer's), so the return is not reported again.
fn last(names: List<Str>) -> Str in names {
    let best = get(names, 0) ?: return ""
    for n in names { best = n }
    return best
}

fn longest(names: List<Str>) -> Str in names {
    let best: Str in names = get(names, 0) ?: return ""
    for n in names {
        let m = n
        if size(m) > size(best) { best = m }
    }
    return best
}

fn other(names: List<Str>, others: List<Str>) -> Str in names {
    let best = get(names, 0) ?: return ""
    //~ error[var-no-widen:roots]
    for n in others { best = n }
    return best
}

fn dropped(names: List<Str>, c: Bool) -> Str in names {
    let best = get(names, 0) ?: return ""
    if c {
        let tmp = List("q")
        //~ error[var-no-widen:roots]
        best = get(tmp, 0) ?: best
    }
    return best
}

//--- a_named_value_is_lent_to_the_list_that_holds_it
// [proj-mixed] A named value stored into a list of read-only projections is
// lent, not given: the name stays usable, and the list must be a local of
// the body (a parameter's list outlives the name).
fn label(n: Int) -> Str {
    return "#${n}"
}

fn into(vs: Mut List<Str in ?root>, d: Str) -> None {
    //~ error[proj-type:named-escapes]
    add(vs, d)
}

fn main() -> None {
    let xs = List("a")
    let d = label(1)
    let views: Mut List<Str in (xs | d)> = Mut List()
    add(views, d)
    add(views, get(xs, 0) ?: unreachable!())
    let _again = size(d)
    let _n = size(views)
}

//--- what_a_list_stores_and_a_loop_answers_is_linked
// [fate-link] [fate-poison] A list holds the roots of what is stored in it,
// declared with its roots (`Mut List<Str in ys>`) or built by a call (`List(p)`):
// a shape change of the root poisons it. A loop's value holds what its
// `break` values and its tails do.
fn main() [use] {
    use StdConsole()
    let ys: Mut List<Str> = Mut List("a", "b")
    let vs: Mut List<Str in ys> = Mut List()
    add(vs, get(ys, 0) ?: "x")
    add(ys, "z")
    //~ error[fate-poison:shared-root]
    println(vs)
    let zs: Mut List<Str> = Mut List("a", "b")
    let p = get(zs, 0) ?: unreachable!()
    let ws = List(p)
    add(zs, "z")
    //~ error[fate-poison:shared-root]
    println(ws)
    let xs: Mut List<Str> = Mut List("a", "b")
    let i = 0
    let v = while i < 3 {
        i = i + 1
        if i == 2 {
            break get(xs, 0) ?: "x"
        }
    } else {
        "none"
    }
    add(xs, "z")
    //~ error[fate-poison:shared-root]
    let _w = v
    let ks: Mut List<Str> = Mut List("a", "b")
    let us: Mut List<Str in ks> = Mut List()
    add(us, get(ks, 0) ?: "x")
    println(us)
    let qs: Mut List<Str> = Mut List("a", "b")
    let k = for n in List(1, 2) {
        if n == 2 {
            break get(qs, 0) ?: "x"
        }
    } else {
        "none"
    }
    let _k = k
    add(qs, "z")
    //~ error[fate-poison:shared-root]
    let _l = k
}

//--- a_join_of_two_roots_is_one_of_them
// [proj-type] Arms one but for their roots are one arm whose roots are the
// join: either branch's value is one of `xs`'s or `ys`'s, and an optional
// of the join keeps it. `in None` is no projection. A change to either
// root poisons the join.
fn main() [use] {
    use StdConsole()
    let xs: Mut List<Str> = Mut List("a", "b")
    let ys: Mut List<Str> = Mut List("c")
    let c = size(xs) > size(ys)
    let a: Str in xs = get(xs, 0) ?: unreachable!()
    let b: Str in ys = get(ys, 0) ?: unreachable!()
    let w = if c { a } else { b }
    //~ type[Str in (xs | ys)]
    type?(w)
    let o = if c { a } elif size(ys) > 0 { b } else { None }
    //~ type[(Str in (xs | ys))?]
    type?(o)
    let n: Str in None = "x"
    //~ type[Str]
    type?(n)
    println("${w} ${o ?: "-"} ${n}")
    add(ys, "d")
    //~ error[fate-poison:shared-root]
    println(w)
}

//--- an_alias_of_a_parameter_is_a_place_in_it
// [proj-root-subst] A whole-variable alias of a parameter is a place in the
// parameter: what is found through it is rooted there, and a change to
// either poisons it. A moved local is no alias: its places are its own.
fn through_the_parameter(xs: Mut List<Str>) [Console] -> None => xs: Mut {
    let local = xs
    let p = get(local, 0) ?: return
    //~ type[Str in xs]
    type?(p)
    add(xs, "z")
    //~ error[fate-poison:shared-root]
    println(p)
}

fn through_the_alias(xs: Mut List<Str>) [Console] -> None => xs: Mut {
    let local = xs
    let _p = get(local, 0) ?: return
    //~ error[fate-derived-readonly:shares-fate]
    add(local, "z")
}

fn moved() [Console] -> None {
    let a = Mut List("x")
    let b = a
    let p = get(b, 0) ?: return
    //~ type[Str in b]
    type?(p)
    add(b, "y")
    //~ error[fate-poison:shared-root]
    println(p)
}
