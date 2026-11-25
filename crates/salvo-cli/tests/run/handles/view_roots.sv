// Writable views over several roots, roots of two types, and a field of
// their root [proj-root-slot]. On Rust each root slot is a root of its own,
// passed alongside the view, and a view over a field of its root passes
// that field [rs-view].

//--- a_pair_of_views_into_two_arrays
// [proj-root-slot] [rs-view] `Pair<T, U>(a, b)` looks into two roots: passed
// to a function, held in a struct, given to a fn value and a lambda, in a
// list and picked out of it, each writes both arrays.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

struct Holder<T, U>(a, b) {
    pair: Pair<T, U>(a, b),
    n: Int
}

fn pair_up<T, U>(xs: Mut Array<T>, ys: Mut Array<U>) -> Pair<T, U>(xs, ys) {
    return Pair { first: xs, second: ys }
}

fn bump(p: Pair<Int, Int>(?a, ?b)) -> None {
    p.first[0] += 10
    p.second[size(p.second) - 1] += 100
}

fn bump_held(h: Holder<Int, Int>(?a, ?b)) -> None {
    bump(h.pair)
    h.pair.first[1] += h.n
}

fn apply(p: Pair<Int, Int>(?a, ?b), f: (p: Pair<Int, Int>(?a, ?b)) -> None) -> None {
    f(p)
}

fn main() [use] {
    use StdConsole()
    let xs = array_of(1, 2, 3)
    let ys = array_of(4, 5)
    let p = pair_up(xs, ys)
    bump(p)
    apply(p, bump)
    apply(p, (q) -> bump(q))
    let h = Holder { pair: p, n: 7 }
    bump_held(h)
    let ps = List(pair_up(xs, ys), pair_up(xs, ys))
    for q in ps {
        bump(q)
    }
    let w = get(ps, 1) ?: unreachable!()
    bump(w)
    println("${xs[0]} ${xs[1]} ${ys[0]} ${ys[1]}")
}
//= stdout
//= 71 9 4 705

//--- a_view_into_a_deque_and_an_array
// [proj-root-slot] [rs-view] Roots of two types: a `Deque` and an `Array`,
// each passed alongside as its own root.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Mixed<T>(d, a) {
    deque: proj(d) Mut Deque<T>,
    extra: proj(a) Mut Array<T>
}

fn mixed<T>(d: Mut Deque<T>, a: Mut Array<T>) -> Mixed<T>(d, a) {
    return Mixed { deque: d, extra: a }
}

fn shift(m: Mixed<Int>(?d, ?a)) -> None {
    m.deque.items[m.deque.head] += m.extra[0]
    m.extra[0] += 1
    m.deque.head += 1
}

fn main() [use] {
    use StdConsole()
    let q = Mut Deque { items: array_of(1, 2), head: 0 }
    let a = array_of(5, 6)
    let m = mixed(q, a)
    shift(m)
    let ms = List(mixed(q, a))
    for x in ms {
        shift(x)
    }
    println("${q.items[0]} ${q.items[1]} ${q.head} ${a[0]}")
}
//= stdout
//= 6 8 2 7

//--- a_view_over_a_field_of_its_root
// [proj-root-slot] [rs-view] `Window { deque: o.inner }` looks into a field
// of `o`: returned from a function, built in place, held in a list, given to
// a fn value and a lambda, and made through a handle into a list.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { inner: Mut Deque<T>, tag: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn inner_window<T>(o: Mut Outer<T>) -> Window<T>(o) {
    return Window { deque: o.inner }
}

fn again<T>(o: Mut Outer<T>) -> Window<T>(o) {
    return inner_window(o)
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[w.deque.head] += 10
}

fn twice(w: Window<Int>(?d), f: (w: Window<Int>(?d)) -> None) -> None {
    f(w)
    f(w)
}

fn main() [use] {
    use StdConsole()
    let o = Mut Outer { inner: Mut Deque { items: array_of(1, 2), head: 1 }, tag: 3 }
    let w = inner_window(o)
    bump(w)
    let v = Window { deque: o.inner }
    bump(v)
    let ws = List(inner_window(o), Window { deque: o.inner })
    for x in ws {
        bump(x)
    }
    println("${o.inner.items[1]} ${o.tag}")
    let os = Mut List(Mut Outer { inner: Mut Deque { items: array_of(1, 2), head: 0 }, tag: 3 })
    let p = get(os, 0) ?: unreachable!()
    bump(again(p))
    twice(inner_window(p), bump)
    twice(inner_window(p), (u) -> bump(u))
    println("${p.inner.items[0]}")
}
//= stdout
//= 42 3
//= 51

//--- a_view_over_a_field_given_to_an_anchored_parameter
// [proj-anchor] [rs-view] `w: Window<Int>(o)` given a window over one of
// `o`'s deques: the callee writes through it and through `o`. On Rust the
// path from `o` to the deque comes alongside as data (an enum of `Outer`'s
// two deques, an index into `Shelf`'s array).
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { a: Mut Deque<T>, b: Mut Deque<T>, tag: Int }

struct Shelf canbe Mut { ds: Mut Array<Mut Deque<Int>>, tag: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn bump_at(o: Mut Outer<Int>, w: Window<Int>(o)) -> None {
    w.deque.items[0] += 10
    o.tag += 1
}

fn set_at<T>(o: Mut Outer<T>, w: Window<T>(o), x: T) -> None {
    w.deque.items[1] = x
    o.tag += 1
}

fn bump_shelf(s: Mut Shelf, w: Window<Int>(s)) -> None {
    w.deque.items[0] += 100
    s.tag += 1
}

fn main() [use] {
    use StdConsole()
    let o = Mut Outer { a: Mut Deque { items: array_of(1, 2), head: 0 }, b: Mut Deque { items: array_of(5, 6), head: 0 }, tag: 3 }
    let w = Window { deque: o.b }
    bump_at(o, w)
    bump_at(o, Window { deque: o.a })
    set_at(o, Window { deque: o.b }, 9)
    println("${o.a.items[0]} ${o.b.items[0]} ${o.b.items[1]} ${o.tag}")
    let s = Mut Shelf { ds: array_of(Mut Deque { items: array_of(1), head: 0 }, Mut Deque { items: array_of(2), head: 0 }), tag: 0 }
    let i = 1
    let v = Window { deque: s.ds[i] }
    bump_shelf(s, v)
    println("${s.ds[0].items[0]} ${s.ds[1].items[0]} ${s.tag}")
}
//= stdout
//= 11 15 9 6
//= 1 102 1

//--- a_view_over_a_field_its_returns_take_different_ways
// [proj-root-slot] [rs-view] `pick` answers a window over either of `o`'s
// deques, `at` one over an element of an array in `s`, and `inner_a` is
// taken as a fn value. On Rust each view carries the path from the
// parameter to its root, which the caller (or the fn value's) resolves.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { a: Mut Deque<T>, b: Mut Deque<T>, tag: Int }

struct Shelf canbe Mut { ds: Mut Array<Mut Deque<Int>>, tag: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn pick<T>(o: Mut Outer<T>, first: Bool) -> Window<T>(o) {
    if first {
        return Window { deque: o.a }
    }
    return Window { deque: o.b }
}

fn again(o: Mut Outer<Int>) -> Window<Int>(o) {
    return pick(o, false)
}

fn at(s: Mut Shelf, i: Int) -> Window<Int>(s) {
    return Window { deque: s.ds[i] }
}

fn inner_a(o: Mut Outer<Int>) -> Window<Int>(o) {
    return Window { deque: o.a }
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[0] += 10
}

fn via(o: Mut Outer<Int>, mk: (o: Mut Outer<Int>) -> Window<Int>(o)) -> None {
    let w = mk(o)
    bump(w)
}

fn main() [use] {
    use StdConsole()
    let o = Mut Outer { a: Mut Deque { items: array_of(1, 2), head: 0 }, b: Mut Deque { items: array_of(5, 6), head: 0 }, tag: 3 }
    let w = pick(o, true)
    bump(w)
    let v = pick(o, false)
    bump(v)
    let u = again(o)
    bump(u)
    println("${o.a.items[0]} ${o.b.items[0]}")
    via(o, inner_a)
    via(o, again)
    println("${o.a.items[0]} ${o.b.items[0]}")
    let s = Mut Shelf { ds: array_of(Mut Deque { items: array_of(1), head: 0 }, Mut Deque { items: array_of(2), head: 0 }), tag: 0 }
    let x = at(s, 1)
    bump(x)
    println("${s.ds[0].items[0]} ${s.ds[1].items[0]}")
}
//= stdout
//= 11 25
//= 21 35
//= 1 12

//--- a_view_whose_root_is_one_of_two_places
// [proj-root-slot] A result whose one struct root may be in either
// parameter, `Two(xs | ys)`, and a struct field of that type, whose root is
// one of its holder's two.
struct Two(a) {
    first: proj(a) Str
}

struct Outer(a, b) {
    inner: Two(a | b)
    other: proj(b) Str
}

fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> Two(xs | ys) {
    if left {
        return Two { first: get(xs, 0) ?: unreachable!() }
    }
    return Two { first: get(ys, 0) ?: unreachable!() }
}

fn main() [use] {
    use StdConsole()
    let xs = List("a")
    let ys = List("b")
    let p = pick(xs, ys, false)
    println(p.first)
    let o = Outer { inner: p, other: get(xs, 0) ?: unreachable!() }
    println("${o.inner.first} ${o.other}")
}
//= stdout
//= b
//= b a

//--- a_list_filtered_from_a_list_of_projections_outlives_a_change_to_it
// [fate-link] [proj-root-subst] `filter(hurt, f)` and `remove_first(hurt)`
// over `hurt: Mut List<proj(squad) Player>` are in `squad`, as their types
// say: a change to `hurt` leaves them standing.
struct Player { name: Str, hp: Int }

fn main() [use] -> None {
    use StdConsole()
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 5 })
    let hurt = filter(squad, (p) -> p.hp < 6)
    let worst = filter(hurt, (p) -> p.hp < 3)
    let first = remove_first(hurt)
    add(hurt, get(squad, 1) ?: unreachable!())
    println(size(worst))
    for p in worst {
        println(p.name)
    }
    println((first ?: unreachable!()).name)
    println(size(hurt))
    // So are `to_list`, `to_set` and `sort` of one.
    let ws = List("pear", "fig", "apple", "kiwi")
    let vs = filter(ws, (w) -> size(w) > 3)
    let all = to_list(iter(vs))
    let st = to_set(vs)
    let sorted = sort(filter(vs, (w) -> size(w) > 0))
    add(vs, get(ws, 1) ?: unreachable!())
    println(size(all))
    println(size(st))
    for w in sorted {
        println(w)
    }
    println(size(vs))
}
//= stdout
//= 1
//= a
//= a
//= 2
//= 3
//= 3
//= apple
//= kiwi
//= pear
//= 4

//--- a_copy_of_a_writable_view_writes_the_same_root
// [proj-copy-view] [copy-plan] A copy of a writable view is a second writer
// of the view's root: what it adds through its `proj(d) Mut` field lands in
// `q`, on both backends (the copy shares the field, it does not duplicate
// the deque).
struct Cell canbe Mut { v: Int }

struct Dq<T> canbe Mut { items: Mut List<T>, head: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Dq<T>,
    from: Int
}

fn window<T>(d: Mut Dq<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn main() [use] {
    use StdConsole()
    let q = Mut Dq<Mut Cell> { items: Mut List<Mut Cell>(), head: 0 }
    let w = window(q, 4)
    let d = copy(w)
    add(d.deque.items, Mut Cell { v: 1 })
    d.deque.head = d.from + 1
    println(size(q.items))
    println(q.head)
}
//= stdout
//= 1
//= 5
