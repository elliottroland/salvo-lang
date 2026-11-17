// Structs that declare the roots their projection fields look into
// [proj-root-slot] [proj-type-arg].

//--- a_pair_names_its_two_roots
// [proj-root-slot] `pair_up` answers a `Pair<T, U>(xs, ys)`, read through a
// parameter that leaves its roots off; `log` is not lent, so it may change.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>, log: Mut List<Str>) -> Pair<T, U>(xs, ys) {
    add(log, "paired")
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, size(ys) - 1) ?: unreachable!() }
}

fn show(p: Pair<Str, Int>) [use] -> None {
    use StdConsole()
    println("${p.first} ${p.second}")
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("ada", "bo")
    let ys = Mut List(1, 2, 3)
    let log = Mut List<Str>()
    let p: Pair<Str, Int>(xs, ys) = pair_up(xs, ys, log)
    add(log, "shown")
    show(p)
    println(size(log))
    add(ys, 4)
    let q = pair_up(xs, ys, log)
    show(q)
}
//= stdout
//= ada 3
//= 2
//= ada 4

//--- a_box_of_a_rooted_projection
// [proj-type-arg] `Box<proj(xs) Str>` is a declared borrow of `xs`.
struct Box<T> { value: T }

fn boxed(xs: List<Str>) -> Box<proj(xs) Str> {
    return Box { value: get(xs, 1) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a", "b")
    let b = boxed(xs)
    println(b.value)
    add(xs, "c")
    println(size(xs))
}
//= stdout
//= b
//= 3

//--- a_window_onto_a_ring_buffer
// BACKENDS: kotlin
// [proj-root-slot] A writable view: a `Window<T>(d)` over a deque stored
// as a ring buffer, whose range wraps; its locator answers a place in the
// deque, written through directly and by a fn taking the window. Rust
// refuses writable views (`rs-view:unsupported`, its emit data).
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

fn size<T>(w: Window<T>) -> Int { return w.len }

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn fill_with(w: Window<Mut Cell>, n: Int) -> None {
    let i = 0
    while i < size(w) {
        let c = get(w, i)
        c.v = n + i
        i += 1
    }
}

fn main() [use] {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }, Mut Cell { v: 3 }, Mut Cell { v: 4 }), head: 3, len: 4 }
    let back = window(q, 0, 3)
    println(size(back))
    let first = get(back, 0)
    first.v = 70
    println(first.v)
    fill_with(back, 10)
    let s = ""
    for c in q.items { s = "${s} ${c.v}" }
    println(s)
}
//= stdout
//= 3
//= 70
//=  11 12 3 10
//--- a_generic_box_of_a_projection_is_read_before_the_change
// [proj-field] [fate-link] A generic literal holding a projection is linked
// to its root: read before the root changes shape, or copy the element.
struct Box<T> { item: T }

fn main() [use] {
    use StdConsole()
    let xs = Mut List("a", "b", "c")
    let b = Box { item: get(xs, 0) ?: unreachable!() }
    let c = Box { item: copy(get(xs, 1) ?: unreachable!()) }
    println(b.item)
    add(xs, "d")
    println(c.item)
    println(size(xs))
}
//= stdout
//= a
//= b
//= 4
//--- disjoint_windows_are_written_at_once
// BACKENDS: kotlin
// [fate-elem-distinct] Two windows proven apart by their own `disjoint`:
// an element of each is written, in turn and by one call. Rust refuses
// writable views (`rs-view:unsupported`).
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

fn duel(a: Mut Cell, b: Mut Cell) -> None { a.v = a.v + b.v }

fn main() [use] {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }, Mut Cell { v: 3 }), head: 2, len: 3 }
    let left = window(q, 0, 1)
    let right = window(q, 1, 2)
    if right is Disjoint(left) {
        let c = get(left, 0)
        let d = get(right, 0)
        c.v = 5
        d.v = 6
        c.v = c.v + 2
        duel(c, d)
        println(c.v)
    }
    let s = ""
    for c in q.items { s = "${s} ${c.v}" }
    println(s)
}
//= stdout
//= 13
//=  6 2 13
//--- a_split_is_sorted_half_by_half
// BACKENDS: kotlin
// [qual-depend-field] [var-let-destructure] Projections.md's `Split`: the
// literal is proven by the `assert!`, and destructuring keeps the claim, so
// both halves are sorted at once. Rust refuses writable views
// (`rs-view:unsupported`).
struct Split<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

fn split_at<T>(xs: Mut Array<T>, at: Idx(xs) Int) -> Split<T>(xs) {
    let left = xs[0..at]
    let right = xs[at..size(xs)]
    assert!(right is Disjoint(left))
    return Split { left: left, right: right }
}

fn main() [use] {
    use StdConsole()
    let xs = array_of(5, 3, 8, 1, 9, 2)
    let at = 3
    assert!(at is Idx(xs))
    let { left, right } = split_at(xs, at)
    sort(left)
    sort(right)
    left[0] = 0
    println(size(right))
    println(to_str(xs))
}
//= stdout
//= 3
//= [0, 5, 8, 1, 2, 9]
