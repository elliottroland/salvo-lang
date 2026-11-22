// The type relations read roots (design §3.9): a projection fits where
// every root it names is named too (`proj(a) T` fits `proj(a | b) T`, never
// the reverse), a container whose elements are written holds exactly its
// roots, a read-only one widens them, and `type!` stays exact.

//--- a_projection_fits_a_parameter_naming_more_roots
// [proj-type] A `proj(a)` value at a `proj(a | b)` parameter fits; the
// reverse, and another root, do not.
fn both(a: List<Str>, b: List<Str>, x: proj(a | b) Str) -> Int => a, b, x {
    return size(x)
}

fn one(a: List<Str>, b: List<Str>, x: proj(a) Str) -> Int => a, b, x {
    return size(x)
}

fn calls(xs: List<Str>, ys: List<Str>, c: Bool) -> None {
    let p = get(xs, 0) ?: return
    let q = if c { p } else { get(ys, 0) ?: return }
    let _a = both(xs, ys, p)
    let _b = both(xs, ys, q)
    let _c = one(xs, ys, p)
    // A parameter projecting a list's elements is anchored to the list, and
    // says so in its own words.
    //~ error[proj-anchor:not-a-handle]
    let _d = one(xs, ys, q)
    //~ error[proj-anchor:not-a-handle]
    let _e = both(ys, ys, p)
}

//--- a_written_container_holds_its_roots_exactly
// [proj-type] A writable `Mut List<proj(xs) Str>` refuses an element of
// another root (the slot joins `{xs, ys}`, which the list's exact element
// type refuses); a read-only `List<proj(a | b) Str>` takes a list of
// `proj(a)` elements, and a `List<proj(a) Str>` no wider one.
fn reads_ab(a: List<Str>, b: List<Str>, xs: List<proj(a | b) Str>) -> Int => a, b, xs {
    return size(xs)
}

fn reads_a(a: List<Str>, b: List<Str>, xs: List<proj(a) Str>) -> Int => a, b, xs {
    return size(xs)
}

fn lists(xs: List<Str>, ys: List<Str>) -> None {
    let p = get(xs, 0) ?: return
    let y = get(ys, 0) ?: return
    let only: Mut List<proj(xs) Str> = Mut List()
    add(only, p)
    //~ error[proj-type:root-mismatch]
    add(only, y)
    let _k = reads_ab(xs, ys, only)
    let _j = reads_a(xs, ys, only)
    //~ error[proj-type:root-mismatch]
    let _i = reads_a(ys, xs, only)
    let wide: Mut List<proj(xs | ys) Str> = Mut List()
    add(wide, p)
    add(wide, y)
    //~ error[proj-type:root-mismatch]
    let _w = reads_a(xs, ys, wide)
}

//--- a_view_of_another_root_is_refused_by_its_type
// [proj-type] [proj-root-slot] A list of views holds views of its root: a
// view of another stored into it, or written over one of its elements, is
// a mismatch of the views' roots, on every backend.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }), head: 0, len: 1 }
    let r = Mut Deque { items: array_of(Mut Cell { v: 0 }), head: 0, len: 1 }
    let ws = Mut List(window(q, 0, 1))
    //~ error[proj-type:root-mismatch]
    add(ws, window(r, 0, 1))
    let vs = array_of(window(q, 0, 1))
    //~ error[var-no-widen:assign-mismatch]
    vs[0] = window(r, 0, 1)
}

//--- a_root_mismatch_at_a_let_is_reported_once
// [proj-local] A local's written root is checked against the value: one
// diagnostic, the root's.
struct Player canbe Mut { name: Str, hp: Int }

fn annotated(squad: Mut List<Mut Player>, other: Mut List<Mut Player>) -> None => squad: Mut, other: Mut {
    //~ error[proj-local:root-mismatch]
    let a: proj(squad) Mut Player = get(other, 0) ?: return
    a.hp = 1
}

//--- type_assertions_stay_exact
// [type-assert] `type!` asks for the roots exactly: a value in `xs` is not
// asserted to be in `{xs, ys}`, though it fits there.
fn asserts(xs: List<Str>, ys: List<Str>, c: Bool) -> None {
    let p = get(xs, 0) ?: return
    let _q = if c { p } else { get(ys, 0) ?: return }
    type!(p: proj(xs) Str)
    type!(_q: proj(xs | ys) Str)
    //~ error[type-assert:mismatch]
    type!(p: proj(xs | ys) Str)
    //~ error[type-assert:mismatch]
    type!(_q: proj(xs) Str)
}

//--- an_unannotated_local_fixes_its_roots_at_its_initializer
// [proj-local] [var-no-widen] An unannotated local's type, roots included,
// is its initializer's: the local bound from `names` cannot be given an
// element of `others`, and the message shows the annotation that widens it.
fn last_of(names: List<Str>, others: List<Str>) [Console] -> None {
    let best = get(names, 0) ?: return
    for n in others {
        //~ error[var-no-widen:roots]
        best = n
    }
    println(best)
}

fn last_of_either(names: List<Str>, others: List<Str>) [Console] -> None {
    let best: proj(names | others) Str = get(names, 0) ?: return
    for n in others {
        best = n
    }
    //~ type[proj(names | others) Str]
    type?(best)
    println(best)
}

fn swapped(names: List<Str>, others: List<Str>) [Console] -> None {
    let a = get(names, 0) ?: return
    let b = get(others, 0) ?: return
    //~ error[var-no-widen:roots]
    //~ error[var-no-widen:roots]
    (a, b) = (b, a)
    println(a)
    println(b)
}

//--- overloads_do_not_differ_by_roots
// [fn-overload-rank] [proj-type] Two overloads that differ only in the
// roots a parameter names are one signature: no overload ranks on roots.
fn f(a: List<Str>, b: List<Str>, x: proj(a) Str) -> Int => a, b, x {
    return 1
}

//~ error[fn-overload-return:duplicate-fn]
fn f(a: List<Str>, b: List<Str>, x: proj(b) Str) -> Int => a, b, x {
    return 2
}

//--- an_override_is_checked_by_subtyping
// [proj-root-slot] [proj-type] `root = x` is checked by subtyping: every
// root the arguments bind must be `x`, and an owned place standing for
// itself is such a root, and so is a container of owned elements, but an
// owned temporary fits a projection of `x` and leaves the binding owned.
// An effect member takes the override as a
// fn does.
struct Player canbe Mut { name: Str, hp: Int }

effect Pick {
    fn both<T>(a: proj(?k) T, b: proj(?k) T) -> proj(?k) T => a, b
}

fn view<T>(x: proj(?r) T) -> proj(?r) T => x {
    //~ warning[assert-fn:todo]
    return todo!()
}

fn members(squad: Mut List<Mut Player>, other: Mut List<Mut Player>) [Pick] -> None => squad: Mut, other: Mut {
    let p = get(squad, 0) ?: return
    let _w = both(p, p, k = squad)
    //~ type[proj(squad) Mut Player]
    type?(_w)
    //~ error[proj-root-slot:override-disagrees]
    let _z = both(p, p, k = other)
}

fn owned(xs: List<Str>, w: Str) -> None {
    let _t = view("made", r = xs)
    //~ type[Str]
    type?(_t)
    //~ error[proj-root-slot:override-disagrees]
    let _u = view(w, r = xs)
}

//--- a_view_parameter_takes_views_of_its_root
// [proj-type] [proj-anchor] A read-only view parameter whose struct names
// its root takes a view of that root only.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn read(d: Deque<Mut Cell>, w: Window<Mut Cell>(d)) -> Int => d, w {
    return w.from
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }), head: 0, len: 1 }
    let r = Mut Deque { items: array_of(Mut Cell { v: 0 }), head: 0, len: 1 }
    let _a = read(q, window(q, 0, 1))
    //~ error[proj-anchor:not-a-handle]
    let _b = read(q, window(r, 0, 1))
}

//--- written_roots_hold_past_the_let
// [proj-type] [proj-local] A written type holds its roots: an annotated
// local is not given a value of another root, an annotation's nested roots
// are compared, and so is a result's (the flow pass answers only for a
// value's own roots at a `let` and a `return`).
struct Player canbe Mut { name: Str, hp: Int }

fn annotated(squad: Mut List<Mut Player>, other: Mut List<Mut Player>) -> None => squad: Mut, other: Mut {
    let a: proj(squad) Mut Player = get(squad, 0) ?: return
    //~ error[var-no-widen:assign-mismatch]
    a = get(other, 0) ?: return
    a.hp = 1
}

fn nested(xs: List<Str>, ys: List<Str>) -> None {
    let yv = filter(ys, (s) -> true)
    //~ error[var-let-infer:annotation-mismatch]
    let _l: List<proj(xs) Str> = yv
}

fn result(a: List<Str>, b: List<Str>) -> Mut List<proj(a) Str> => a, b {
    let out: Mut List<proj(b) Str> = Mut List()
    let y = get(b, 0) ?: return Mut List()
    add(out, y)
    //~ error[fn-syntax:return-mismatch]
    return out
}

//--- an_effect_member_with_an_implicit_takes_an_override
// [proj-root-slot] An effect member's override is bound before its
// implicits resolve, as a fn's is: the name is no implicit's.
struct Player canbe Mut { name: Str, hp: Int }

effect Tally {
    fn tally<T>(list: List<proj(?root) T>, ?to_str: (x: T) -> Str) -> Int => list
}

fn to_str(p: Player) -> Str {
    return p.name
}

fn uses(squad: Mut List<Mut Player>) [Tally] -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    let _t = tally(hurt, root = squad)
}

//--- a_structs_roots_are_compared_by_position
// [proj-type] [proj-root-slot] A struct's roots are part of its type, each
// at its position: a pair into `xs` and `ys` is not one into `ys` and
// `xs`, a result naming one root does not answer a view of another, and a
// field written through a value whose roots are said takes a projection of
// its root only. A literal names each root from the fields projecting it.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) canbe Mut {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn pairs(xs: Mut Array<Int>, ys: Mut Array<Int>) -> None => xs: Mut, ys: Mut {
    let _p = Pair { first: xs[0..1], second: ys[0..1] }
    //~ type[Pair<Int, Int>(xs, ys)]
    type?(_p)
    let _q: Pair<Int, Int>(xs, ys) = Pair { first: xs[0..1], second: ys[0..1] }
    //~ error[var-let-infer:annotation-mismatch]
    let _r: Pair<Int, Int>(ys, xs) = Pair { first: xs[0..1], second: ys[0..1] }
}

// The lend check answers for a result's struct roots, once.
//~ error[proj-infer:lends-disagree]
fn other_view<T>(d: Mut Deque<T>, r: Mut Deque<T>) -> Window<T>(d) {
    return window(r, 0)
}

fn rewrite(q: Mut Deque<Mut Cell>, r: Mut Deque<Mut Cell>) -> None => q: Mut, r: Mut {
    let w: Mut Window<Mut Cell>(q) = Mut Window { deque: q, from: 0 }
    let v = window(r, 0)
    //~ error[var-no-widen:assign-mismatch]
    w.deque = v.deque
}
