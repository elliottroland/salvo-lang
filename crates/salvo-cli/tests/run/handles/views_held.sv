// Writable views held in other values, and views of views [proj-root-slot]:
// a struct, a list or an optional holding views is a view of the same root,
// and a view of a view looks into its root. On Rust each is positions, with
// the root alongside [rs-view].

//--- a_struct_holding_views_is_a_view_of_their_root
// [proj-root-slot] [rs-view] `Halves` holds two windows into one deque; a fn
// taking it takes the deque alongside, and its fields are views too.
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
fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}
fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let i = 0
    while i < w.len {
        let c = get(w, i)
        c.v = v
        i = i + 1
    }
}
fn show(q: Deque<Mut Cell>) [Console] -> None {
    let out = Mut List<Int>()
    for c in q.items {
        add(out, c.v)
    }
    println(to_str(out))
}
struct Halves<T>(d) {
    a: Window<T>(d),
    b: Window<T>(d)
}
fn halves<T>(d: Mut Deque<T>) -> Halves<T>(d) {
    return Halves { a: window(d, 0, 2), b: window(d, 2, 2) }
}
fn fill_both(h: Halves<Mut Cell>(?d), x: Int) -> None {
    fill(h.a, x)
    fill(h.b, x + 1)
    h.b.deque.items[0].v = 100
}
fn main() [use] -> None {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 4 }
    let h = halves(q)
    fill(h.b, 5)
    show(q)
    fill_both(h, 1)
    show(q)
}
//= stdout
//= [0, 0, 5, 5]
//= [100, 1, 2, 2]

//--- a_list_or_an_optional_of_views_looks_into_their_root
// [proj-root-slot] [rs-view] The windows in a list, picked from it, iterated
// or narrowed out of an optional, all write the deque they look into.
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
fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}
fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let i = 0
    while i < w.len {
        let c = get(w, i)
        c.v = v
        i = i + 1
    }
}
fn show(q: Deque<Mut Cell>) [Console] -> None {
    let out = Mut List<Int>()
    for c in q.items {
        add(out, c.v)
    }
    println(to_str(out))
}
fn fill_all(ws: List<Window<Mut Cell>(?d)>, v: Int) -> None {
    for w in ws {
        fill(w, v)
    }
}
fn main() [use] -> None {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 4 }
    let ws = Mut List(window(q, 0, 1), window(q, 2, 1))
    fill_all(ws, 3)
    show(q)
    add(ws, window(q, 3, 1))
    for w in ws {
        fill(w, 4)
    }
    show(q)
    let second = get(ws, 1)
    if second is Window<Mut Cell> {
        fill(second, 6)
    }
    let o: Window<Mut Cell>(q)? = window(q, 1, 1)
    if o is Window<Mut Cell> {
        fill(o, 7)
    }
    show(q)
}
//= stdout
//= [3, 0, 3, 0]
//= [4, 0, 4, 4]
//= [4, 7, 6, 4]

//--- a_view_of_a_view_looks_into_its_root
// [proj-root-slot] [rs-view] `window_of(w, …)` answers a window rooted at `w`,
// so at `w`'s deque; positions compose, through two levels too.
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
fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}
fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let i = 0
    while i < w.len {
        let c = get(w, i)
        c.v = v
        i = i + 1
    }
}
fn show(q: Deque<Mut Cell>) [Console] -> None {
    let out = Mut List<Int>()
    for c in q.items {
        add(out, c.v)
    }
    println(to_str(out))
}
fn window_of<T>(w: Window<T>(?d), from: Int, len: Int) -> Window<T>(w) {
    return Window { deque: w.deque, from: w.from + from, len: len }
}
fn fill_inner(w: Window<Mut Cell>(?d), v: Int) -> None {
    let inner = window_of(w, 1, 2)
    fill(inner, v)
    fill(window_of(inner, 1, 1), v + 1)
}
fn main() [use] -> None {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 5 }
    let w = window(q, 1, 4)
    fill(window_of(w, 2, 2), 3)
    show(q)
    fill_inner(w, 7)
    show(q)
}
//= stdout
//= [0, 0, 0, 3, 3]
//= [0, 0, 7, 8, 3]

//--- a_run_of_a_run_is_one_run_of_the_array
// [proj-root-slot] [rs-view] A view over a run of an array, and a view of
// that: one run of the array, composed.
struct Run<T>(a) {
    xs: proj(a) Mut Array<T>
}
fn run<T>(a: Mut Array<T>) -> Run<T>(a) {
    return Run { xs: a[1..4] }
}
fn sub<T>(r: Run<T>(?a)) -> Run<T>(r) {
    return Run { xs: r.xs[1..2] }
}
fn zero(r: Run<Int>(?a)) -> None {
    r.xs[0] = 0
}
fn main() [use] -> None {
    use StdConsole()
    let a = array_of(1, 2, 3, 4, 5)
    let r = run(a)
    zero(sub(r))
    println(to_str(a))
    zero(run(a))
    println(to_str(a))
}
//= stdout
//= [1, 2, 0, 4, 5]
//= [1, 0, 0, 4, 5]

//--- a_list_of_views_answered_by_a_call_looks_into_its_borrowed_root
// [proj-root-slot] [rs-view] `more` is given a list of views into `q` but
// answers views into `d`: its result looks into the parameter it borrows.
// [proj-root-slot] [rs-view] The windows in a list, picked from it, iterated
// or narrowed out of an optional, all write the deque they look into.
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
fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]
}
fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let i = 0
    while i < w.len {
        let c = get(w, i)
        c.v = v
        i = i + 1
    }
}
fn show(q: Deque<Mut Cell>) [Console] -> None {
    let out = Mut List<Int>()
    for c in q.items {
        add(out, c.v)
    }
    println(to_str(out))
}
fn more(ws: List<Window<Mut Cell>(?d2)>, d: Mut Deque<Mut Cell>) -> List<Window<Mut Cell>(d)> {
    return List(window(d, 0, 1))
}
fn main() [use] -> None {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 2 }
    let r = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 2 }
    let ws = List(window(q, 0, 1))
    let ws2 = more(ws, r)
    for w in ws2 {
        fill(w, 9)
    }
    show(q)
    show(r)
}
//= stdout
//= [0, 0]
//= [9, 0]

//--- a_view_written_through_a_view_made_from_it
// [proj-root-slot] [rs-view] `Run<Int>` carries no `Mut`, yet writing through
// a view of it (`sub(r)`), a struct holding it, or a list of it writes the
// array: its root is lent mutably.
struct Run<T>(a) {
    xs: proj(a) Mut Array<T>
}
struct Holder<T>(a) {
    r: Run<T>(a)
}
fn run<T>(a: Mut Array<T>) -> Run<T>(a) {
    return Run { xs: a[1..4] }
}
fn sub<T>(r: Run<T>(?a)) -> Run<T>(r) {
    return Run { xs: r.xs[1..2] }
}
fn zero(r: Run<Int>(?a)) -> None {
    r.xs[0] = 0
}
fn zero_sub(r: Run<Int>(?a)) -> None {
    zero(sub(r))
}
fn zero_h(h: Holder<Int>(?a)) -> None {
    zero(h.r)
}
fn via_holder(h: Holder<Int>(?a)) -> None {
    zero_h(h)
}
fn all(rs: List<Run<Int>(?a)>) -> None {
    for r in rs {
        zero(r)
    }
}
fn main() [use] -> None {
    use StdConsole()
    let a = array_of(1, 2, 3, 4, 5)
    zero_sub(run(a))
    println(to_str(a))
    let b = array_of(1, 2, 3, 4, 5)
    via_holder(Holder { r: run(b) })
    println(to_str(b))
    let c = array_of(1, 2, 3, 4, 5)
    all(List(run(c)))
    println(to_str(c))
}
//= stdout
//= [1, 2, 0, 4, 5]
//= [1, 0, 3, 4, 5]
//= [1, 0, 3, 4, 5]

//--- a_fn_value_taking_a_view_takes_its_root
// [proj-root-slot] [rs-view] A lambda and a named fn given where a fn type
// takes a view; on Rust the fn value takes the view's root alongside.
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}
fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}
fn fill(w: Window<Mut Cell>(?d), n: Int) -> None {
    let i = 0
    while i < w.deque.len {
        let k = (w.deque.head + w.from + i) % size(w.deque.items)
        w.deque.items[k].v = n
        i = i + 1
    }
}
fn fill3(v: Window<Mut Cell>(?d)) -> None {
    fill(v, 3)
}
fn apply(w: Window<Mut Cell>(?d), f: (v: Window<Mut Cell>(?d)) -> None) -> None {
    f(w)
}
fn show(q: Deque<Mut Cell>) [use] -> None {
    use StdConsole()
    for c in q.items {
        println("${c.v}")
    }
}
fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let w = window(q, 0)
    apply(w, (v) -> fill(v, 7))
    show(q)
    apply(w, fill3)
    show(q)
}
//= stdout
//= 7
//= 7
//= 3
//= 3

//--- a_fn_value_answering_a_view_answers_positions_in_its_argument
// [proj-root-slot] [rs-view] A fn type answering a view over its one
// parameter; the view the call answers looks into the argument. Also a fn
// type over a list of views.
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}
fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}
fn front(d: Mut Deque<Mut Cell>) -> Window<Mut Cell>(d) {
    return window(d, 1)
}
fn bump(w: Window<Mut Cell>(?d)) -> None {
    let k = (w.deque.head + w.from) % size(w.deque.items)
    w.deque.items[k].v += 10
}
fn make_and_bump(d: Mut Deque<Mut Cell>, mk: (d: Mut Deque<Mut Cell>) -> Window<Mut Cell>(d)) -> None {
    let w = mk(d)
    bump(w)
}
fn each(ws: List<Window<Mut Cell>(?d)>, f: (w: Window<Mut Cell>(?d)) -> None) -> None {
    for w in ws {
        f(w)
    }
}
fn main() [use] {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }, Mut Cell { v: 3 }), head: 0, len: 3 }
    make_and_bump(q, (d) -> window(d, 0))
    make_and_bump(q, front)
    let ws = List(window(q, 2), window(q, 2))
    each(ws, (w) -> bump(w))
    each(ws, bump)
    for c in q.items {
        println("${c.v}")
    }
}
//= stdout
//= 11
//= 12
//= 43

//--- a_fn_type_answering_a_struct_over_two_borrowed_parameters
// [proj-root-slot] [rs-view] A fn type whose result holds projections of
// both its parameters; on Rust one higher-ranked lifetime ties them.
struct Num { n: Int }
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}
fn both_heads(xs: List<Num>, ys: List<Num>) -> Pair<Num, Num>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}
fn use_pick(xs: List<Num>, ys: List<Num>, pick: (xs: List<Num>, ys: List<Num>) -> Pair<Num, Num>(xs, ys)) -> Int {
    let p = pick(xs, ys)
    return p.first.n * 10 + p.second.n
}
fn main() [use] {
    use StdConsole()
    let n = use_pick(List(Num { n: 1 }), List(Num { n: 2 }), both_heads)
    let m = use_pick(List(Num { n: 3 }), List(Num { n: 4 }), (a, b) -> Pair { first: get(a, 0) ?: unreachable!(), second: get(b, 0) ?: unreachable!() })
    println("${n} ${m}")
}
//= stdout
//= 12 34

//--- a_pick_with_a_default_out_of_a_list_of_views
// [proj-root-slot] [rs-view] `get(ws, 1) ?: unreachable!()` is a view of
// the list's root; so is a list of views held in a struct's field.
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}
struct Bag<T>(d) {
    ws: List<Window<T>(d)>,
    n: Int
}
fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}
fn bump(w: Window<Mut Cell>(?d)) -> None {
    let k = (w.deque.head + w.from) % size(w.deque.items)
    w.deque.items[k].v += 10
}
fn bump_all(b: Bag<Mut Cell>(?d)) -> None {
    for w in b.ws {
        bump(w)
    }
}
fn main() [use] {
    use StdConsole()
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let ws = List(window(q, 0), window(q, 1))
    let w = get(ws, 1) ?: unreachable!()
    bump(w)
    let b = Bag { ws: List(window(q, 0), window(q, 1)), n: 2 }
    bump_all(b)
    for v in b.ws {
        bump(v)
    }
    let x = get(b.ws, 0) ?: unreachable!()
    bump(x)
    for c in q.items {
        println("${c.v}")
    }
}
//= stdout
//= 31
//= 32

//--- a_generic_fn_value_over_a_view
// [proj-root-slot] [rs-view] A generic higher-order fn over `Window<T>`,
// given a named fn and a lambda: the slot is read at the call's type.
struct Cell canbe Mut { v: Int }
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}
fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}
fn fill3(v: Window<Mut Cell>(?d)) -> None {
    let k = v.from % size(v.deque.items)
    v.deque.items[k].v = 3
}
fn apply<T>(w: Window<T>(?d), f: (v: Window<T>(?d)) -> None) -> None {
    f(w)
}
fn show(q: Deque<Mut Cell>) [use] -> None {
    use StdConsole()
    for c in q.items {
        println("${c.v}")
    }
}
fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let w = window(q, 1)
    apply(w, fill3)
    show(q)
    let u = window(q, 0)
    apply(u, (v) -> fill3(v))
    show(q)
}
//= stdout
//= 1
//= 3
//= 3
//= 3
