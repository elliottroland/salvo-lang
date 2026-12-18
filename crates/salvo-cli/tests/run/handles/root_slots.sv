// Structs that declare the roots their projection fields look into
// [proj-root-slot] [proj-type-arg].

//--- a_pair_names_its_two_roots
// [proj-root-slot] `pair_up` answers a `Pair<T, U>(xs, ys)`, read through a
// parameter written with root slots; `log` is not lent, so it may change.
struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>, log: Mut List<Str>) -> Pair<T, U>(xs, ys) {
    add(log, "paired")
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, size(ys) - 1) ?: unreachable!() }
}

fn show(p: Pair<Str, Int>(?a, ?b)) [use] -> None {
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
// [proj-type-arg] `Box<Str in xs>` is a declared borrow of `xs`.
struct Box<T> { value: T }

fn boxed(xs: List<Str>) -> Box<Str in xs> {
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
// [proj-root-slot] [rs-view] A writable view: a `Window<T>(d)` over a deque
// stored as a ring buffer, whose range wraps; its locator answers a place in
// the deque, written through directly and by a fn taking the window (on
// Rust, with the deque alongside).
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

fn size<T>(w: Window<T>(?d)) -> Int { return w.len }

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}

fn fill_with(w: Window<Mut Cell>(?d), n: Int) -> None {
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
// [fate-elem-distinct] [rs-view] Two windows proven apart by their own
// `disjoint`: an element of each is written, in turn and by one call.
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
// [qual-depend-field] [var-let-destructure] [rs-view] std's `Split`, as
// Projections.md writes it: the literal is proven by the `assert!`, and
// destructuring keeps the claim, so both halves are sorted at once.

fn main() [use] {
    use StdConsole()
    let xs = array_of(5, 3, 8, 1, 9, 2)
    let { left, right } = split_at(xs, 3)
    sort(left)
    sort(right)
    left[0] = 0
    println(size(right))
    println(to_str(xs))
}
//= stdout
//= 3
//= [0, 5, 8, 1, 2, 9]

//--- a_wrong_disjoint_traps_at_the_call_taking_both
// [proj-disjoint] [rs-view] A `disjoint` that calls two windows onto one
// range apart is the author's bug: the claim is tested, never trusted, so
// the one call that takes an element of each stops where the two turn out
// to be one, on both backends (Rust's split, Kotlin's `salvoApart`).
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn disjoint<T>(a: Window<T>(?d), b: Window<T>(?d2)) -> Bool {
    return true
}

fn duel(a: Mut Cell, b: Mut Cell) -> None { a.v = a.v + b.v }

fn main() [use] {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let left = window(q, 0)
    let right = window(q, 0)
    if right is Disjoint(left) {
        let c = get(left, 0)
        let d = get(right, 0)
        c.v = 5
        println(d.v)
        duel(c, d)
        println("not reached")
    }
}
//= trap two handles to one element at main:38:9
//= stdout
//= 5

//--- a_splits_halves_read_as_fields_are_places
// [place] [proj-root-slot] `s.left` is a field step off the place `s`, so
// sorting and filling the halves through the fields writes `xs`.
fn main() [use] -> None {
    use StdConsole()
    let xs = array_of(5, 3, 8, 1)
    let s = split_at(xs, 2)
    sort(s.left)
    sort(s.right)
    println(to_str(xs))
    fill(s.left, 0)
    fill(s.right, 1)
    println(to_str(xs))
}
//= stdout
//= [3, 5, 1, 8]
//= [0, 0, 1, 1]

//--- a_view_parameter_anchored_by_its_struct_root
// [proj-anchor] [proj-root-slot] `w: Window<Mut Cell>(d)` takes a window
// into the very deque passed as `d`, so the body may write through both.
// On Rust `d` is the view's root: nothing comes alongside [rs-view].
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
    d.head = 1
}
fn main() [use] -> None {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    bump(q, window(q, 1, 1))
    let w = window(q, 0, 1)
    bump(q, w)
    println((get(q.items, 1) ?: unreachable!()).v)
    println((get(q.items, 0) ?: unreachable!()).v)
}
//= stdout
//= 22
//= 1

//--- two_views_anchored_in_one_root_at_one_call
// [proj-independent] [proj-anchor] Two views of one root meet in one call
// through parameters anchored in it: overlapping runs, one run twice and two
// windows, each written through, the same on both backends.
struct Cell canbe Mut { v: Int }
struct Run<T>(a) { items: Mut Array<T> in a }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: Mut Deque<T> in d,
    from: Int
}
fn run_of<T>(xs: Mut Array<T>, from: Int, to: Int) -> Run<T>(xs) {
    return Run { items: xs[from..to] }
}
fn swap_in(xs: Mut Array<Int>, a: Run<Int>(xs), b: Run<Int>(xs)) -> None {
    let t = a.items[0]
    a.items[0] = b.items[0]
    b.items[0] = t
}
fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}
fn get<T>(w: Window<T>(?d), i: Int) -> T in w {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}
fn bump_both(q: Mut Deque<Mut Cell>, a: Window<Mut Cell>(q), b: Window<Mut Cell>(q)) -> None {
    let c = get(a, 0)
    c.v = c.v + 10
    let d = get(b, 0)
    d.v = d.v + 100
}
fn main() [use] {
    use StdConsole()
    let xs = array_of(1, 2, 3, 4)
    swap_in(xs, run_of(xs, 0, 2), run_of(xs, 2, 4))
    println(to_str(xs))
    let a = run_of(xs, 0, 2)
    let b = run_of(xs, 1, 3)
    swap_in(xs, a, b)
    println(to_str(xs))
    let c = run_of(xs, 3, 4)
    swap_in(xs, c, c)
    println(to_str(xs))
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let w = window(q, 1)
    bump_both(q, w, w)
    bump_both(q, window(q, 0), window(q, 1))
    println((get(q.items, 0) ?: unreachable!()).v)
    println((get(q.items, 1) ?: unreachable!()).v)
}
//= stdout
//= [3, 2, 1, 4]
//= [2, 3, 1, 4]
//= [2, 3, 1, 4]
//= 11
//= 212

//--- a_join_of_two_roots
// [proj-type] A value from either of two lists is one of their elements
// (`Str in (xs | ys)`), as is an optional of it, and reads as the element.
fn longer(xs: List<Str>, ys: List<Str>) [use] -> None {
    use StdConsole()
    let a: Str in xs = get(xs, 0) ?: unreachable!()
    let b: Str in ys = get(ys, 0) ?: unreachable!()
    let w = if size(xs) > size(ys) { a } else { b }
    let o = if size(xs) > 5 { a } elif size(ys) > 0 { b } else { None }
    let n: Str in None = "own"
    println("${w} ${o ?: "-"} ${n}")
}

fn main() [use] {
    use StdConsole()
    longer(List("ada", "bo"), List("cy"))
    longer(List("ada"), List("bo", "cy"))
}
//= stdout
//= ada cy own
//= bo bo own

//--- a_field_holds_a_value_owned_on_some_path
// [proj-mixed] [proj-root-slot] A field written `Str in (r | None)` holds a
// view of `r` or an owned text.
struct Tag(r) {
    text: Str in (r | None)
}

fn label(n: Int) -> Str {
    return "#${n}"
}

fn tag(xs: List<Str>, i: Int) -> Tag(xs) {
    return Tag { text: get(xs, i) ?: label(i) }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    println(tag(xs, 1).text)
    println(tag(xs, 5).text)
    let u = get(xs, 7) ?: label(7)
    let t = Tag { text: u }
    println("${t.text} ${u}")
}
//= stdout
//= b
//= #5
//= #7 #7
