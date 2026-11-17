// A struct with a writable projection field is a writable view of its root
// [proj-root-slot] [proj-field] [fate-poison].

//--- a_writable_field_declares_its_root
// [proj-root-slot] There is no default root for a writable projection.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T> {
    //~ error[proj-root-slot:writable-unrooted]
    deque: proj Mut Deque<T>,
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
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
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
// [proj-infer] [fate-move] A view of a local cannot be returned, and it
// cannot be moved into a map as a key.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn hash(w: Window<Mut Cell>) -> Long { return 1 }
fn eq(a: Window<Mut Cell>, b: Window<Mut Cell>) -> Bool { return a.from == b.from }

fn leak() -> Window<Mut Cell> {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    //~ error[proj-infer:local-borrow]
    return window(q, 0)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    let w = window(q, 0)
    let m = Mut Map<Window<Mut Cell>, Int>()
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
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn disjoint<T>(a: Window<T>, b: Window<T>) -> Bool {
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
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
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
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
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
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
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
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Mut Window<T>(d) {
    return Mut Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn disjoint<T>(a: Window<T>, b: Window<T>) -> Bool {
    return a.from + a.len <= b.from || b.from + b.len <= a.from
}

fn slide<T>(w: Mut Window<T>, by: Int) -> None => w: Mut { w.from = w.from + by }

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
