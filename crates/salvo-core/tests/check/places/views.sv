// A struct with a writable projection field is a writable view of its root
// [proj-root-slot] [proj-field] [fate-poison].

//--- a_writable_field_declares_its_root
// [proj-type] There is no default root for a projection field, writable
// or read-only.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T> {
    //~ error[proj-type:rootless]
    deque: Mut Deque<T> in _,
    from: Int
}

//--- a_view_lends_its_root
// [proj-root-slot] A view lends its root: building a second one is no
// write, a shape change of the root poisons both, and a write through one
// view's element poisons the other, which might overlap it, but not the
// view written through.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 1)
    let a = get(left, 0)
    a.v = 5
    let again = get(left, 0)
    again.v = 6
    //~ error[fate-poison:shared-root]
    let b = get(right, 0)
    b.v = 7
    let w = window(q, 0, 2)
    q.items = array_of(Mut Cell { v: 9 })
    //~ error[fate-poison:shared-root]
    let c = get(w, 0)
    c.v = 8
}

//--- a_view_cannot_outlive_its_root_or_be_a_key
// [proj-infer] [fate-move] [generic-canbe-mut] A view of a local cannot be
// returned, and a writable one cannot be a map's key: the map hashes its
// keys, which a write through the view would change. The map's other
// operations take the map, whose key was checked where it was made. A
// read-only view is a key when what it shows declares no `Mut` field: the
// deque's items follow its own `Mut`.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Array<T> canbe Mut, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn Window.hash(w: Window<Mut Cell>(?d)) -> Long { return 1 }
fn Window.eq(a: Window<Mut Cell>(?d), b: Window<Mut Cell>(?d2)) -> Bool { return a.from == b.from }

//~ error[proj-root-slot:unsaid]
fn leak() -> Window<Mut Cell> {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    //~ error[proj-infer:local-borrow]
    return window(q, 0)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    let w = window(q, 0)
    //~ error[generic-canbe-mut:binds-mut]
    let m = Mut Map<Window<Mut Cell>, Int>()
    put(m, w, 1)
}

struct Peek<T>(d) {
    deque: Deque<T> in d,
    from: Int
}

fn peek<T>(d: Deque<T>, from: Int) -> Peek<T>(d) {
    return Peek { deque: d, from: from }
}

fn Peek.hash(w: Peek<Cell>(?d)) -> Long { return 1 }
fn Peek.eq(a: Peek<Cell>(?d), b: Peek<Cell>(?d2)) -> Bool { return a.from == b.from }

fn keyed() -> None {
    let q = Deque { items: array_of(Cell { v: 1 }), head: 0, len: 1 }
    let w = peek(q, 0)
    let m = Mut Map<Peek<Cell>(q), Int>()
    //~ error[fate-derived-readonly:shares-fate]
    put(m, w, 1)
}

//--- disjoint_views_spare_their_elements
// [fate-elem-distinct] [proj-disjoint] A `Disjoint` claim between two views
// stands for every position each answers: a write through an element of
// one spares the other view and the elements it answered, and one call may
// take one element of each. Without the claim they might overlap, and the
// write poisons them (the next program).
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn disjoint<T>(a: Window<T>(?d), b: Window<T>(?d2)) -> Bool {
    return a.from + a.len <= b.from || b.from + b.len <= a.from
}

fn duel(a: Mut Cell, b: Mut Cell) -> None { a.v = b.v }

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 1)
    if right is Disjoint(left) {
        let c = get(left, 0)
        let d = get(right, 0)
        c.v = 5
        d.v = 6
        c.v = 7
        duel(c, d)
        let e = get(left, 0)
        e.v = 8
    }
}

//--- views_not_proven_apart_poison_each_other
// [fate-elem-distinct] Without a `Disjoint` claim, two views of one root
// might overlap.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 1)
    let c = get(left, 0)
    let d = get(right, 0)
    c.v = 5
    //~ error[fate-poison:shared-root]
    d.v = 6
}

//--- one_call_takes_unproven_view_elements
// [fate-elem-distinct] An element of each of two views not proven apart
// cannot go to one call.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn duel(a: Mut Cell, b: Mut Cell) -> None { a.v = b.v }

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 1)
    let c = get(left, 0)
    let d = get(right, 0)
    //~ error[fate-elem-distinct:two-handles]
    duel(c, d)
}

//--- a_view_with_no_disjoint_cannot_be_tested
// [fate-elem-distinct] [proj-disjoint] A view type with no `disjoint` of its
// own has no `Disjoint` test: std's identity test is for elements, which
// two windows onto one range would pass. The error is the one diagnostic:
// the body is checked as if the claim held.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn duel(a: Mut Cell, b: Mut Cell) -> None { a.v = b.v }

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 0, 1)
    //~ error[proj-disjoint:no-test]
    if right is Disjoint(left) {
        let c = get(left, 0)
        let d = get(right, 0)
        duel(c, d)
    }
}

//--- a_view_changed_in_place_loses_its_proof
// [fate-elem-distinct] A view moved in place may look where the other one
// does: the claim proven before falls.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) canbe Mut {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Mut Window<T>(d) {
    return Mut Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn disjoint<T>(a: Window<T>(?d), b: Window<T>(?d2)) -> Bool {
    return a.from + a.len <= b.from || b.from + b.len <= a.from
}

fn slide<T>(w: Mut Window<T>(?d), by: Int) -> None => w: Mut { w.from = w.from + by }

fn duel(a: Mut Cell, b: Mut Cell) -> None { a.v = b.v }

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 1)
    if right is Disjoint(left) {
        slide(left, 1)
        let c = get(left, 0)
        let d = get(right, 0)
        //~ error[fate-elem-distinct:two-handles]
        duel(c, d)
    }
}

//--- a_parameters_struct_root_is_an_anchor
// [proj-anchor] [proj-root-slot] A root written on a parameter's own struct
// naming another parameter anchors the view there: the caller passes a
// view into that very argument, an unanchored view beside a parameter
// taking its root mutably is the call rule's, and inside the body a change
// to the root poisons the view. Anywhere else in a parameter a root is
// still refused.
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}
fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}
fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}
fn bump(d: Mut Deque<Mut Cell>, w: Window<Mut Cell>(d)) -> None => d: Mut, w {
    let c = get(w, 0)
    c.v = c.v + 10
    d.items = array_of(Mut Cell { v: 0 })
    //~ error[fate-poison:shared-root]
    let e = get(w, 0)
    e.v = 1
}
fn bump_any(d: Mut Deque<Mut Cell>, w: Window<Mut Cell>(?d2)) -> None => d: Mut, w {
    d.head = 0
}
//~ error[proj-root-slot:param]
fn nested(d: Mut Deque<Mut Cell>, ws: List<Window<Mut Cell>(d)>) -> None {
}
//~ error[proj-root-slot:param]
fn self_root(w: Window<Mut Cell>(w)) -> None {
}
fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let p = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    bump(q, window(q, 1, 1))
    //~ error[proj-anchor:not-a-handle]
    bump(q, window(p, 0, 1))
    //~ error[proj-independent:shared]
    bump_any(q, window(q, 0, 1))
    bump_any(q, window(p, 0, 1))
}

//--- a_views_writable_field_is_a_place
// [place] [proj-root-slot] Reading a writable projection field off a view
// is a place: `sort(s.left)` writes the array, and a write through
// `left.deque` is a write to `q`, poisoning the other window's field into
// it; the window's own fields stand [fate-position].
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}
fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}
fn rotate<T>(d: Mut Deque<T>) -> None => d: Mut {
    d.head = d.head + 1
}
fn halves() -> None {
    let xs = array_of(5, 3, 8, 1)
    let s = split_at(xs, 2)
    sort(s.left)
    sort(s.right)
    fill(s.left, 0)
    fill(s.right, 1)
}
fn windows() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 1)
    rotate(left.deque)
    let _n = right.len
    //~ error[fate-poison:shared-root]
    let _h = right.deque.head
}

//--- a_claim_about_a_sub_view_reaches_its_positions
// [fate-elem-distinct] A position records every view on its way from the
// root, so a `Disjoint` between two sub-windows of one window spares the
// positions taken through each.
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}
fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}
fn sub<T>(w: Window<T>(?d), from: Int, len: Int) -> Window<T>(w) {
    return Window { deque: w.deque, from: w.from + from, len: len }
}
fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}
fn disjoint<T>(a: Window<T>(?d), b: Window<T>(?d2)) -> Bool {
    return a.from + a.len <= b.from || b.from + b.len <= a.from
}
fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }, Mut Cell { v: 3 }), head: 0, len: 3 }
    let all = window(q, 0, 3)
    let ls = sub(all, 0, 1)
    let rs = sub(all, 1, 2)
    if rs is Disjoint(ls) {
        let a = get(ls, 0)
        let b = get(rs, 0)
        a.v = 5
        b.v = 6
        a.v = 7
    }
}

//--- a_signatures_view_names_its_roots
// [proj-root-slot] A view struct (one declaring roots) names them in a
// signature: a result the parameters it views (or slots a parameter
// binds), a parameter slots bound at each call. A body infers them: a
// `let` annotation from its initializer, a type argument from what the
// list is given.
struct Cursor(l) {
    at: Int in l
}

//~ error[proj-root-slot:unsaid]
fn mine(xs: List<Int>) -> Mut ListIter<Int> {
    return iter(xs)
}

fn ours(xs: List<Int>) -> Mut ListIter<Int>(xs) {
    return iter(xs)
}

//~ error[proj-root-slot:unsaid]
fn look(c: Cursor) -> Int {
    return copy(c.at)
}

fn peek(c: Cursor(?l)) -> Int {
    return copy(c.at)
}

effect Src {
    //~ error[proj-root-slot:unsaid]
    fn seen(xs: List<Int>) -> Mut ListIter<Int> => xs
    //~ error[proj-root-slot:unsaid]
    fn told(c: Cursor) -> Int => c
}

//~ error[proj-root-slot:unsaid]
handler Keeper(start: Cursor) for Src {
    fn seen(xs: List<Int>) -> Mut ListIter<Int>(xs) => xs {
        return iter(xs)
    }
    fn told(c: Cursor(?l)) -> Int => c {
        return 0
    }
}

//~ error[proj-root-slot:unsaid]
fn all(cs: List<Cursor>) -> Int {
    return size(cs)
}

// A fn type's parameter in a signature writes its view's roots too: a slot
// of the enclosing signature, which the call binds.
//~ error[proj-root-slot:unsaid]
fn apply(c: Cursor(?l), f: (v: Cursor) -> Int) -> Int {
    return f(c)
}

fn applied(c: Cursor(?l), f: (v: Cursor(?l)) -> Int) -> Int {
    return f(c)
}

//~ error[proj-root-slot:unsaid]
fn made(xs: List<Int>) -> (v: Cursor) -> Int {
    return (v) -> copy(v.at)
}

fn counted(xs: List<Int>) -> Int {
    // An inferred local's roots are its initializer's, here none, since a
    // Copy scalar holds no place.
    let c = Cursor { at: get(xs, 0) ?: return 0 }
    //~ type[Cursor(None)]
    type?(c)
    // Written, the annotation says the same.
    let _d: Cursor(None) = Cursor { at: get(xs, 0) ?: return 0 }
    // `None` holds no place, so it fits any root: a value that does hold
    // one is checked by its links (`root_slots.sv`'s `Pair(xs, zs)`).
    let ys = List(4)
    let _n = size(ys)
    let _e: Cursor(ys) = Cursor { at: get(xs, 0) ?: return 0 }
    let its = Mut List<Mut ListIter<Int>(xs)>()
    add(its, iter(xs))
    return peek(c) + size(its)
}

//--- a_writable_view_has_one_root
// [proj-root] A result's view whose struct root is one of several places
// is refused when the struct writes through that root, as a write through
// `Mut X in (a | b)` is; a view that only reads may be one of several.
struct View(d) {
    items: Mut List<Int> in d
}

struct Look(d) {
    items: List<Int> in d
}

//~ error[proj-root:several-view]
fn pick(a: Mut List<Int>, b: Mut List<Int>, left: Bool) -> View(a | b) {
    if left { return View { items: a } }
    return View { items: b }
}

fn peek(a: List<Int>, b: List<Int>, left: Bool) -> Look(a | b) {
    if left { return Look { items: a } }
    return Look { items: b }
}

// Writable through a type argument: `Window<Mut Cell>`'s `deque` holds
// writable cells of its root.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Deque<T> in d,
    from: Int
}

//~ error[proj-root:several-view]
fn either(a: Deque<Mut Cell>, b: Deque<Mut Cell>, left: Bool) -> Window<Mut Cell>(a | b) {
    if left { return Window { deque: a, from: 0 } }
    return Window { deque: b, from: 0 }
}

fn reads(a: Deque<Cell>, b: Deque<Cell>, left: Bool) -> Window<Cell>(a | b) {
    if left { return Window { deque: a, from: 0 } }
    return Window { deque: b, from: 0 }
}
