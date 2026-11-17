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
