// [proj-type-var] A type variable binds any type: a projection, a view or a
// type with roots, as well as an owned type. The body never reads through a
// `T`, so it needs no root; the call's fate links say where the value lives,
// and a change to its root ends what holds it.

//--- a_type_variable_binds_a_projection
struct Player canbe Mut { hp: Int }

fn count_owned<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn first_of<T>(xs: List<T>) -> T? => xs {
    return None
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let _n = count_owned(hurt)
    let _f = first_of(hurt)
    //~ type[Mut Player in squad | None]
    type?(_f)
}

//--- a_bare_value_lends_only_where_another_occurrence_binds_owned
// [proj-generic-lend] [proj-type-var] Q-G1: a projection at a bare `x: T`
// is lent where an occurrence that is no bare value parameter (`Mut
// List<T>`), or a temporary at a bare one, binds `T` to an owned type;
// otherwise `T` binds the projection, read-only at a kept `x: T`.
struct Player canbe Mut { hp: Int }

fn show<T>(x: T, ?to_str: (T) -> Str) [Console] -> None => x {
    println(to_str(x))
}

fn first<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> Bool {
    return eq(a, b)
}

fn eq(a: Player, b: Player) -> Bool {
    return a.hp == b.hp
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    show(get(xs, 0) ?: unreachable!())
    let owned = Mut List<Str>()
    //~ error[proj-consume:moved]
    add(owned, get(xs, 0) ?: unreachable!())
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let q = get(squad, 1) ?: return
    let _t = first(q, Player { hp: 9 })
}

//--- a_closure_over_a_bare_projection_holds_its_root
// [fate-lambda-view] [proj-type-var] A kept bare `x: T` bound to a
// projection (Q-G1) may be captured by a closure the result holds: the
// result holds its roots, so a shape change ends it.
fn later<T>(x: T, ?to_str: (v: T) -> Str) -> () -> Str => x {
    return () -> to_str(x)
}

fn main() -> None {
    let xs = Mut List("a", "b")
    let f = later(get(xs, 0) ?: unreachable!())
    let _r = remove_first(xs)
    //~ error[fate-poison:shared-root]
    let _s = f()
}

//--- an_owned_place_joins_a_projection_at_a_bare_variable
// [proj-type-var] Q-G1: an owned place beside a projection at bare
// occurrences of `T` stands for its place, as at a slot: `T` is a borrow
// in both roots, the place is lent (not moved, its qualifiers kept), and
// the result is a view of both.
struct Player canbe Mut { hp: Int }

fn pick<T>(a: T, b: T, first: Bool) -> T => !a, !b {
    if first {
        return a
    }
    return b
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let d = Mut Player { hp: 4 }
    let p = get(squad, 0) ?: return
    let w = pick(p, d, false)
    //~ type[Player in (squad | d)]
    type?(w)
    //~ type[Mut Player]
    type?(d)
    d.hp = 5
    //~ error[fate-poison:shared-root]
    let _hp = w.hp
}

fn mix<T>(a: T, b: T) -> T => !a, b {
    return a
}

fn keep(p: Player) -> None => !p {
}

fn writes_and_moves() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let d = Mut Player { hp: 4 }
    let p = get(squad, 0) ?: return
    let w = pick(p, d, false)
    //~ error[proj-readonly:field-write]
    w.hp = 5
    let q = get(squad, 1) ?: return
    let r = get(squad, 0) ?: return
    let _m = mix(q, r)
    //~ type[Player in squad]
    type?(_m)
    let r2 = get(squad, 1) ?: return
    let q2 = get(squad, 0) ?: return
    let _m2 = mix(q2, r2)
    //~ type[Player in squad]
    type?(_m2)
}

fn moves() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let e = Mut Player { hp: 2 }
    let p3 = get(squad, 1) ?: return
    let w3 = pick(p3, e, true)
    keep(e)
    //~ error[fate-poison:shared-root]
    let _hp3 = w3.hp
}

//--- a_result_bound_to_a_projection_shares_its_roots
// [fate-poison] What a generic answers over a projection is a view of the
// projection's roots: a change to `squad` ends it.
struct Player canbe Mut { hp: Int }

fn keep_all<T>(xs: List<T>) -> Mut List<T> => xs {
    let out = Mut List<T>()
    return out
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let kept = keep_all(hurt)
    let _a = size(kept)
    let _gone = remove_first(squad)
    //~ error[fate-poison:shared-root]
    let _b = size(kept)
}

//--- a_type_with_roots_binds_a_bare_variable
// A generator and an iterator over a list both bind `It`: the iterator is a
// view of `xs`.
fn sum_rootless<It>(it: Mut It, ?Next<It, Int>) -> Int {
    let s = 0
    for x in it { s = s + x }
    return s
}

fn main() -> None {
    let xs = Mut List(1, 2, 3)
    let _a = sum_rootless(range(1, 4))
    let _b = sum_rootless(iter(xs))
}

//--- a_view_struct_binds_a_bare_variable
// A view struct, one with roots or `proj` fields, binds a bare `T` too.
struct Pair<A, B>(r) {
    first: A in r,
    second: B in r
}

fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn calls(words: List<Str>) -> Int => words {
    let p = Pair { first: get(words, 0) ?: unreachable!(), second: get(words, 1) ?: unreachable!() }
    let ps = List(p)
    return keep(ps)
}

//--- a_slotted_body_passes_its_t_on
// A slotted body's `T` may be a projection, and it may hand it to a generic
// that writes no slot.
fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn pass_on<T>(xs: List<T in ?root>) -> Int => xs {
    return keep(xs)
}

//--- a_returned_closure_holds_what_the_call_consumed
// [fate-lambda-view] A result that may hold a fn value holds the roots of
// what the call consumed, whatever its type names: the closure `later`
// answers reads the projection it was given, so a change to `xs` ends it.
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn later<T>(x: T, ?to_str: (x: T) -> Str) -> () -> Str => !x {
    return () -> to_str(x)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(P { name: "a" }, P { name: "b" })
    let f = later(get(xs, 0) ?: unreachable!())
    println(f())
    let _gone = remove_first(xs)
    add(xs, P { name: "c" })
    //~ error[fate-poison:shared-root]
    println(f())
    let g = later(P { name: "owned" })
    let _again = remove_first(xs)
    println(g())
}

//--- a_closure_stored_in_a_writable_argument_holds_what_the_call_consumed
// [fate-lambda-view] The same for a writable argument whose type may hold a
// fn value: `thunks` holds `ys` once `stash` was given a projection of it.
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn stash<T>(x: T, out: Mut List<() -> Str>, ?to_str: (x: T) -> Str) -> None => !x, out: Mut {
    add(out, () -> to_str(x))
}

fn main() [use] -> None {
    use StdConsole()
    let ys = Mut List(P { name: "a" }, P { name: "b" })
    let thunks = Mut List<() -> Str>()
    stash(get(ys, 0) ?: unreachable!(), thunks)
    println(size(thunks))
    let _gone = remove_first(ys)
    //~ error[fate-poison:shared-root]
    for g in thunks { println(g()) }
    let owned = Mut List<() -> Str>()
    stash(P { name: "owned" }, owned)
    let _again = remove_first(ys)
    for g in owned { println(g()) }
}

//--- an_adaptor_over_a_slot_gains_no_link
// [iter-yield-proj] An adaptor carries its source's roots through its slots
// and its moved view, so a write through its elements stays valid.
struct Player canbe Mut { hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
    for p in taking(iter(squad), 1) {
        p.hp = 11
    }
}

//--- a_writable_place_is_no_key_at_any_type_variable
// [generic-canbe-mut] A set never holds writable places, whether or not a
// slot is written over the element: `keyed`'s `T` says `!canbe Mut`.
struct Unit canbe Mut { hp: Int }

fn hash(u: Unit) -> Long => u {
    return hash(u.hp)
}

fn eq(a: Unit, b: Unit) -> Bool => a, b {
    return a.hp == b.hp
}

fn keyed<T !canbe Mut>(xs: List<T>, ?hash: (x: T) -> Long, ?eq: (a: T, b: T) -> Bool) -> Set<T>(?hash, ?eq) => xs {
    return Set<T>()
}

fn main() -> None {
    let units = Mut List(Mut Unit { hp: 1 }, Mut Unit { hp: 2 })
    let hurt = filter(units, (u) -> u.hp < 2)
    //~ error[generic-canbe-mut:binds-mut]
    let _s = keyed(hurt)
}

//--- a_handler_type_argument_never_reaches_a_place
// [proj-handler] A handler's type arguments never bind a type that reaches
// the caller's places, written or inferred from a constructor argument: its
// state is its own for the whole `use`.
effect Store<T> {
    fn put(value: T) -> None => !value
    fn first() -> Str
}

handler Keep<T>(?to_str: (x: T) -> Str) for Store<T> {
    state { held: Mut List<T> = Mut List<T>() }
    fn put(value: T) -> None => !value { add(held, value) }
    fn first() -> Str {
        let v = get(held, 0) ?: return "none"
        return to_str(v)
    }
}

handler Seeded<T>(seed: T, ?to_str: (x: T) -> Str) for Store<T> {
    fn put(value: T) -> None => !value { }
    fn first() -> Str { return to_str(seed) }
}

fn written() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    //~ error[proj-handler:type-arg]
    use Keep<Str in xs>()
    put(get(xs, 0) ?: unreachable!())
    let _gone = remove_first(xs)
    println(first())
}

fn inferred() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    //~ error[proj-handler:type-arg]
    use Seeded(get(xs, 0) ?: unreachable!())
    println(first())
}

fn owned() [use] -> None {
    use StdConsole()
    use Keep<Str>()
    put("a")
    println(first())
}

//--- a_handler_in_a_generic_body_takes_its_t
// [proj-handler] Inside a generic body a `T` may be a projection, and the
// `use` ends inside the call: accepted.
effect Store<T> {
    fn put(value: T) -> None => !value
    fn first() -> Str
}

handler Keep<T>(?to_str: (x: T) -> Str) for Store<T> {
    state { held: Mut List<T> = Mut List<T>() }
    fn put(value: T) -> None => !value { add(held, value) }
    fn first() -> Str {
        let v = get(held, 0) ?: return "none"
        return to_str(v)
    }
}

fn inside<T>(x: T, ?to_str: (x: T) -> Str) [use, Console] -> None => !x {
    use Keep<T>()
    put(x)
    println(first())
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    inside(get(xs, 0) ?: unreachable!())
}

//--- a_generic_reply_refuses_a_projection
// [proj-send] Actors are closed: a generic body's `send(out, x)` with `T`
// bound to a projection is refused at the call that binds it.
fn answer<T>(out: Reply<T>, x: T) -> None => !out, !x {
    send(out, x)
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    //~ error[proj-send:view]
    let r = waitfor out: Reply<Str in xs> { answer(out, get(xs, 0) ?: unreachable!()) }
    println(r)
}

//--- a_generic_reply_in_a_struct_or_alias_refuses_a_projection
// [proj-send] The same where the reply is inside a struct parameter or
// behind an alias: what the parameter's type may hold is read through
// struct fields and aliases.
linear struct Out<T> { r: Reply<T> }

type Answer<T> = Reply<T>

fn answer_in<T>(o: Out<T>, x: T) -> None => !o, !x {
    send(o.r, x)
}

fn answer_as<T>(out: Answer<T>, x: T) -> None => !out, !x {
    send(out, x)
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let xs = Mut List("a", "b")
    //~ error[proj-send:view]
    let r = waitfor out: Reply<Str in xs> { answer_in(Out { r: out }, get(xs, 0) ?: unreachable!()) }
    println(r)
    //~ error[proj-send:view]
    let s = waitfor out: Reply<Str in xs> { answer_as(out, get(xs, 1) ?: unreachable!()) }
    println(s)
}

//--- an_unslotted_iterator_consumer_takes_the_walk_s_elements
// [proj-type-var] [implicit-infer] A consumer with no slot binds its `T`
// from the `?Next` group, so a callback over a walk of places, of borrows
// or of owned values is typed by what the walk hands out; a writing one
// beside the walk shares its root.
struct Player canbe Mut { hp: Int }

fn cw<It, T>(it: Mut It, keep: (x: T) -> Bool, ?Next<It, T>) -> Int => it: Mut, keep {
    let n = 0
    for x in it {
        if keep(x) {
            n = n + 1
        }
    }
    return n
}

fn em<It, T>(it: Mut It, f: (x: Mut T) -> None, ?Next<It, Mut T>) -> None => it: Mut, f {
    for x in it {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let names = Mut List("a", "bb")
    let ps = List(Player { hp: 1 })
    let _a = cw(iter(squad), (q) -> q.hp < 5)
    let _b = cw(iter(names), (s) -> s == "a")
    let _c = cw(iter(ps), (q) -> q.hp < 5)
    // [fate-held] `em` writes no slot over `T`: its callback holds `squad`
    // writably beside the walk reading it.
    //~ error[proj-independent:shared]
    em(iter(squad), (q) -> { q.hp = 3 })
}

//--- a_callback_over_a_walk_is_lent_the_element_in_the_walk_s_source
// [proj-root-slot] [implicit-infer] A callback's bare `T` bound from the
// `?Next` group, or lent by an adaptor over a view, is a borrow in the
// walked view's roots, read off the `next` the group finds.
struct Player canbe Mut { hp: Int }

fn cw<It, T>(it: Mut It, keep: (x: T) -> Bool, ?Next<It, T>) -> Int => it: Mut, keep {
    let n = 0
    for x in it {
        if keep(x) {
            n = n + 1
        }
    }
    return n
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let words = List("a", "bb")
    let _a = cw(iter(squad), (q) -> {
        // A `Mut Player in squad` no annotation spells (a written one is a
        // position): its root says it.
        //~ proj[squad live]
        proj?(q)
        return q.hp < 5
    })
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        p.hp = 1
    }
    let _n: Mut List<Int> = map(iter(words), (w) -> {
        //~ type[Str in words]
        type?(w)
        return size(w)
    })
}

//--- a_body_spells_a_struct_root_as_its_own_slot
// [proj-root-slot] In a fn's body, a struct root named like one of the
// fn's slots is the slot: `Gate<T>(e)` answers `Gate<T>(?e)`, and the
// moved list of places in `?e` is no borrow of the parameter.
struct Player canbe Mut { hp: Int }

struct Gate<T>(e) canbe Mut {
    items: List<T in e>,
    at: Int,
    keep: (x: T in e) -> Bool
}

fn gate<T>(items: List<T in ?e>, keep: (x: T in ?e) -> Bool) -> Mut Gate<T>(?e) => !items, !keep {
    return Mut Gate<T>(e) { items: items, at: 0, keep: keep }
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    //~ warning[var-unused:never-used]
    let g = gate(hurt, (q) -> q.hp < 2)
    //~ type[Mut Gate<Mut Player>(squad)]
    type?(g)
}

//--- a_struct_root_written_as_a_slot_holds_only_that_slot_s_places
// [proj-root-slot] A field projecting a root written as the fn's slot holds
// a projection in that slot: a list that is no place in `?e` (kept or
// consumed) is refused, and a local named like the slot is the local.
struct Holder<T>(e) {
    xs: List<T> in e
}

struct Gate<T>(e) canbe Mut {
    items: List<T in e>,
    at: Int
}

fn hold<T>(items: List<T in ?e>) -> Holder<T in ?e>(?e) => items {
    //~ error[proj-type:root-mismatch]
    return Holder<T in e>(e) { xs: items }
}

fn hold_moved<T>(items: List<T in ?e>) -> Holder<T in ?e>(?e) => !items {
    //~ error[proj-type:root-mismatch]
    return Holder<T in e>(e) { xs: items }
}

fn local_named_e<T>(items: List<T in ?e>) -> Mut Gate<T>(?e) => !items {
    let e = Mut List(1)
    add(e, 2)
    //~ error[fn-syntax:return-mismatch]
    //~ error[struct-decl:field-mismatch]
    return Mut Gate<T>(e) { items: items, at: 0 }
}

//--- an_unslotted_consumer_s_result_is_in_the_walk_s_root
// [proj-type-var] A `?Next` consumer with no slot answering its `T`
// answers a place in the walk's root: a shape change ends it.
struct Player canbe Mut { hp: Int }

fn find<It, T>(it: Mut It, keep: (x: T) -> Bool, ?Next<It, T>) -> T? => it: Mut, keep {
    for x in it {
        if keep(x) {
            return x
        }
    }
    return None
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let p = find(iter(squad), (q) -> q.hp > 5) ?: return
    let _r = remove_first(squad)
    //~ error[fate-poison:shared-root]
    let _hp = p.hp
}
