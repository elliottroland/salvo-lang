// A struct declares the roots its projection fields look into in
// parentheses after its type parameters; a use names them there
// [proj-root-slot] [proj-field] [proj-infer].

//--- a_result_names_its_roots
// [proj-root-slot] [fate-position] `-> Pair<T, U>(xs, ys)` lends `xs` and
// `ys`, and not `log`: a shape change of a root poisons the field that
// projects it (and every use of the whole pair), one of `log` nothing.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>, log: Mut List<Str>) -> Pair<T, U>(xs, ys) {
    add(log, "pair")
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn show(p: Pair<Str, Int>(?a, ?b)) [use] -> None {
    use StdConsole()
    println("${p.first} ${p.second}")
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List(1)
    let log = Mut List<Str>()
    let p = pair_up(xs, ys, log)
    add(log, "more")
    show(p)
    add(ys, 2)
    println(p.first)
    //~ error[fate-poison:shared-root]
    println(p.second)
    //~ error[fate-poison:shared-root]
    show(p)
}

//--- each_field_answers_to_its_own_root
// [fate-position] [proj-root-slot] A field answers to the root it projects:
// a change to one root poisons that field of a pair bound from a call, of a
// literal and of a destructured pair, and leaves the other field (and what
// was read out of it) readable. A use of the whole pair is poisoned.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List("a")
    let ys = Mut List("b")
    let p = pair_up(xs, ys)
    let f = p.first
    let { first, second } = p
    add(ys, "c")
    println(p.first)
    println(f)
    println(first)
    //~ error[fate-poison:shared-root]
    println(p.second)
    //~ error[fate-poison:shared-root]
    println(second)
    //~ error[fate-poison:shared-root]
    let _q = p
    let lit = Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
    add(xs, "d")
    println(lit.second)
    //~ error[fate-poison:shared-root]
    println(lit.first)
}

//--- a_parameter_anchored_by_two_roots
// [proj-anchor] [proj-independent] Every root written on a parameter's
// struct anchors it: `p: Pair<Int, Int>(xs, ys)` beside `xs` and `ys` takes
// a pair into those very arrays, and the call is not refused for sharing
// either.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn sort_both(xs: Mut Array<Int>, ys: Mut Array<Int>, p: Pair<Int, Int>(xs, ys)) -> None {
    sort(p.first)
    sort(p.second)
}

fn main() -> None {
    let xs = array_of(3, 1, 2)
    let ys = array_of(9, 7, 8)
    let p = Pair { first: xs[0..3], second: ys[0..3] }
    sort_both(xs, ys, p)
    // The two anchors are still independent of each other.
    let q = Pair { first: xs[0..1], second: xs[1..2] }
    //~ error[proj-independent:shared]
    sort_both(xs, xs, q)
}

//--- every_projection_type_outside_a_signature_names_its_roots
// [proj-type] A struct's field, its obligation, a local's written type and
// a call's written type argument name their roots; a type test and a type
// assertion are not refused for leaving them out, though a rootless `proj`
// in `type!` matches no value that has roots [type-assert].
struct Trio<T>(a, b) {
    first: proj(a) T,
    //~ error[proj-type:rootless]
    other: proj T,
    second: proj(b) T
}

//~ error[proj-type:rootless]
struct Step<T>(l) : Next<self, proj T> canbe Mut {
    items: proj(l) List<T>,
    at: Int
}

fn next<T>(p: Mut Step<T>(?l)) -> Emitted (proj(?l) T) | Finished => p: Mut {
    let e = get(p.items, p.at) ?: return finished()
    p.at = p.at + 1
    return emitted(e)
}

struct Holder(h) { elem: proj(h) Str }

// A result's root slot must be one a parameter's type binds.
//~ error[proj-root-slot:unbound]
fn nowhere(xs: List<Str>) -> Holder(?z) {
    return Holder { elem: get(xs, 0) ?: unreachable!() }
}

// So must a root slot of a fn type's result: one the fn type's parameters
// or the fn's own parameters bind (`d` below), not one written only there.
// A type variable's slot there (`It(?i)`) is bound by the implicit's
// candidate.
fn walked<T>(c: List<T>,
    //~ error[proj-root-slot:unbound]
    ?iter: (c: List<T>) -> Mut ListIter<T>(?l)) -> Int => c {
    return size(c)
}

fn walked_beside<T>(c: List<T>, d: ListIter<T>(?l), ?iter: (c: List<T>) -> Mut ListIter<T>(?l)) -> Int => c {
    return size(c)
}

fn walked_any<C, It>(c: C, ?iter: (c: C) -> Mut It(?i)) -> Int => c {
    return 0
}

fn main() -> None {
    let xs = List("a")
    // [proj-never-written] Nothing writes these, so nothing says where
    // their values are.
    //~ error[proj-type:rootless]
    let vs: Mut List<proj Str> = Mut List()
    //~ error[proj-type:rootless]
    let us = Mut List<proj Str>()
    let ws: Mut List<proj(xs) Str> = Mut List()
    add(ws, get(xs, 0) ?: unreachable!())
    let _s = get(xs, 0) ?: unreachable!()
    //~ error[proj-type:rootless]
    type!(_s: proj Str)
    type!(_s: proj(xs) Str)
    let _n = size(vs) + size(us) + size(ws)
}

//--- a_local_written_without_roots_is_refused_only_where_nothing_writes_it
// [proj-never-written] A write that says no roots (a removal) still
// writes the local; a binding a loop's walk writes is written; a read
// inside another error is not refused again; an inferred local of
// literals' views has its roots (the constant root).
fn main() -> None {
    let xs = List("a")
    let us = Mut List<proj Str>()
    let _f = remove_first(us)
    // [proj-entry-gate] What is found in it is in it, rooted.
    let _g = get(us, 0)
    //~ type[proj(us) Str?]
    type?(_g)
    for _x in xs {
        let ws = Mut List<proj Str>()
        add(ws, get(xs, 0) ?: unreachable!())
    }
    let vs = Mut List<proj Str>()
    //~ error[name-ident-resolve:unknown]
    add(vs, nowhere)
    let cs = Mut List(substr("a", 0, 1) ?: "")
    // Assigned a value of another root, it is written without its roots
    // fixed: it keeps the open type, read-only.
    let ds = Mut List(substr("a", 0, 1) ?: "")
    ds = Mut List(get(xs, 0) ?: "")
    let _n = size(us) + size(cs) + size(ds)
}

//--- a_local_names_its_roots_and_is_checked
// [proj-root-slot] On a `let` the roots are inferred, or written and
// checked against what the value projects into.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

fn main() -> None {
    let xs = List("a")
    let ys = List(1)
    let zs = List(2)
    let _n = size(zs)
    let _p: Pair<Str, Int>(xs, ys) = pair_up(xs, ys)
    //~ error[proj-root-slot:mismatch]
    let _q: Pair<Str, Int>(xs, zs) = pair_up(xs, ys)
    //~ error[proj-root-slot:not-a-value]
    let _r: Pair<Str, Int>(xs, nowhere) = pair_up(xs, ys)
}

//--- roots_are_named_all_or_none
// [proj-root-slot] A use names every root, or (in a parameter) none; a
// parameter's roots are anchors [proj-anchor], so each names another
// parameter.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

//~ error[proj-root-slot:arity]
fn left<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs) {
    return unreachable!()
}

fn read<T, U>(xs: List<T>, ys: List<U>, p: Pair<T, U>(xs, ys)) -> None {
}

//~ error[proj-root-slot:param]
fn read_stray<T, U>(xs: List<T>, ys: List<U>, p: Pair<T, U>(xs, zs)) -> None {
}

//~ error[proj-root-slot:not-a-value]
fn stray<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, zs) {
    return unreachable!()
}

//--- a_field_names_a_declared_root
// [proj-field] [proj-root-slot] A field's root must be one of the struct's.
struct One<T>(a) {
    //~ error[proj-field:source-named]
    item: proj(b) T
}

//--- roots_come_first_and_only_on_structs
// [proj-root-slot] Roots lead a struct's parentheses; a qualifier or type
// declares none.
//~ error[proj-root-slot:after-slot]
struct Late<T>(?cmp: (T, T) -> Int, a) {
    item: proj(a) T
}

//~ error[proj-root-slot:not-a-struct]
qualifier Odd<T>(a) for T {
    fn qualifies(x: T) -> Bool { return true }
}

//--- a_generic_literal_holding_a_projection_is_linked
// [proj-field] [fate-link] A literal whose type parameter is instantiated at
// a projection holds that borrow as a declared `proj` field does: a shape
// change of the root poisons it. A copy holds nothing.
struct Box<T> { item: T }

fn main() -> None {
    let xs = Mut List("a", "b", "c")
    let b = Box { item: get(xs, 0) ?: unreachable!() }
    let c = Box { item: copy(get(xs, 1) ?: unreachable!()) }
    add(xs, "d")
    //~ error[fate-poison:shared-root]
    let _i = b.item
    let _j = c.item
}

//--- a_fn_types_struct_roots_are_its_lends
// [proj-root-slot] [proj-infer-fn-type] A struct's roots on a fn type's
// result are the fn type's lends, as on a fn: `pick(xs, ys)` lends `xs`
// only, so `ys` may change while the pair lives.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn use_pick(xs: Mut List<Str>, ys: Mut List<Str>, pick: (xs: List<Str>, ys: List<Str>) -> Pair<Str, Str>(xs, xs)) [Console] -> None => xs: Mut, ys: Mut, pick {
    let p = pick(xs, ys)
    add(ys, "z")
    println("${p.first} ${p.second}")
    add(xs, "w")
    //~ error[fate-poison:shared-root]
    println(p.first)
}

//--- a_root_slot_is_named_like_nothing_else_in_its_signature
// [proj-root-slot] One name is one thing in a signature (user, 2026-11-21):
// a root slot named like a parameter or a fn binder of the same signature
// is refused at the declaration. A slot shared by a projection and a
// struct's root (`?l`) is one slot, and so is a type variable's (`It(?i)`).

//~ error[proj-root-slot:name-clash]
fn like_a_param<T>(x: T, y: proj(?x) T) -> None => x, y {}

fn like_a_binder<T>(xs: Sorted<T>(?cmp) List<T>,
    //~ error[proj-root-slot:name-clash]
    y: proj(?cmp) T) -> None => xs, y {}

//~ error[proj-root-slot:name-clash]
fn like_a_key_slot<T !canbe Mut>(s: Set<T>(?hash, ?eq), y: proj(?hash) T) -> None => s, y {}

fn shared<T>(it: Mut ListIter<proj(?root) T>(?l), y: proj(?l) T) -> None => it: Mut, y {}

fn var_slot<It>(it: It(?i), y: proj(?i) Str) -> None => it, y {}

fn main() -> None {}
