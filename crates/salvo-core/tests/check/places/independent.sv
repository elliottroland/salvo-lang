// Parameters are independent unless anchored: the call rule, a projection
// lent to a bare kept `T`, and read-only anchors [proj-independent]
// [proj-generic-lend] [proj-anchor].

//--- the_call_rule
// [proj-independent] An argument rooted in a value another parameter of the
// same call takes mutably, or consumes, is refused; two lists, a copy, and
// two parameters that only read are fine.
fn drop_first(list: Mut List<Str>, t: Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println(t)
}

fn drop_first_after(t: Str, list: Mut List<Str>) [Console] -> None => list: Mut, t {
    remove_first(list)
    println(t)
}

fn both_read(list: List<Str>, t: Str) [Console] -> None {
    println("${t} ${size(list)}")
}

fn add_to(a: Mut List<Str>, b: List<Str>) -> None => a: Mut, b {
    add(a, "x")
}

fn eat_after(t: Str, list: List<Str>) [Console] -> None => !list, t {
    println(t)
}

fn calls() [Console] -> None {
    let ws = Mut List("a", "b")
    let ys = Mut List("c", "d")
    //~ error[proj-independent:shared]
    drop_first(ws, get(ws, 0) ?: unreachable!())
    //~ error[proj-independent:shared]
    drop_first_after(get(ws, 0) ?: unreachable!(), ws)
    drop_first(ys, get(ws, 0) ?: unreachable!())
    drop_first(ws, copy(get(ws, 0) ?: unreachable!()))
    both_read(ws, get(ws, 0) ?: unreachable!())
    // The value itself is rooted in itself.
    //~ error[proj-independent:shared]
    add_to(ws, ws)
    let vs = List("e")
    //~ error[proj-independent:shared]
    eat_after(get(vs, 0) ?: unreachable!(), vs)
}

//--- a_lambda_counts_as_what_it_captures
// [proj-independent] [fate-lambda] A lambda that writes a capture took it
// at creation, so a projection into it beside the lambda is refused.
fn run_with(t: Str, g: (Str) -> None) [Console] -> None => t, g {
    g("z")
    println(t)
}

fn calls() [Console] -> None {
    let ws = Mut List("a", "b")
    //~ error[proj-independent:shared]
    run_with(get(ws, 0) ?: unreachable!(), (s) -> { add(ws, s) })
}

//--- a_projection_is_lent_to_a_bare_kept_t
// [proj-generic-lend] A projection passed to a bare kept `x: T` binds `T` to
// the projected type: the `Mut List<T>` beside it is a list of `Str`, so a
// call over two lists checks, and one over the same list is the call rule's.
fn drop_first_of<T>(list: Mut List<T>, t: T, ?to_str: (T) -> Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println(to_str(t))
}

fn calls() [Console] -> None {
    let ws = Mut List("a", "b")
    let ys = Mut List("c", "d")
    drop_first_of(ys, get(ws, 0) ?: unreachable!())
    //~ error[proj-independent:shared]
    drop_first_of(ws, get(ws, 0) ?: unreachable!())
    // A consumed bare `T` the list already bound to `Str` stays `Str`: the
    // projection would be given away.
    let owned = Mut List<Str>()
    //~ error[proj-consume:moved]
    add(owned, get(ws, 0) ?: unreachable!())
}

//--- read_only_anchors
// [proj-anchor] A read-only `proj(list)` parameter says `t` may be in
// `list`: the call passes a projection into that very list, and inside the
// body a change to `list` poisons `t`.
fn report(list: Mut List<Str>, t: proj(list) Str) [Console] -> None => list: Mut, t {
    println(t)
    remove_first(list)
    //~ error[fate-poison:shared-root]
    println(t)
}

fn report_before(list: Mut List<Str>, t: proj(list) Str) [Console] -> None => list: Mut, t {
    println(t)
    remove_first(list)
}

fn calls() [Console] -> None {
    let ws = Mut List("a", "b")
    let ys = Mut List("c")
    report_before(ws, get(ws, 0) ?: unreachable!())
    //~ error[proj-anchor:not-a-handle]
    report_before(ws, get(ys, 0) ?: unreachable!())
    //~ error[proj-anchor:not-a-handle]
    report_before(ws, "owned")
}

//--- writable_anchors_are_poisoned_by_a_shape_change
// [proj-anchor] A writable anchor too: a change to the container's shape
// poisons it; a write through one anchored sibling leaves the other.
struct P canbe Mut { hp: Int }

fn bump(c: Mut List<Mut P>, a: proj(c) Mut P, d: proj(c) Mut P) -> None => c: Mut, a: Mut, d: Mut {
    a.hp = 2
    d.hp = 3
    a.hp = a.hp + d.hp
    remove_first(c)
    //~ error[fate-poison:shared-root]
    a.hp = 1
}

//--- two_views_of_one_root_meet_only_through_anchored_parameters
// [proj-independent] [proj-anchor] Two views of one root, one of which can
// write it, at one call: refused unless the callee anchors both in that root
// (user decision 2026-11-18), a `Disjoint` proof included, and for a fn
// value too. Anchored, the body writes through either and the other stands.
// Two read-only views share freely, and views stored by a consuming
// parameter (a list's) are not written by the call.
struct Run<T>(a) { items: proj(a) Mut Array<T>, tag: Int }

struct Reader<T>(a) { items: proj(a) Array<T> }

fn run_of<T>(xs: Mut Array<T>, from: Int, to: Int, tag: Int) -> Run<T>(xs) {
    return Run { items: xs[from..to], tag: tag }
}

fn reader<T>(xs: Array<T>) -> Reader<T>(xs) {
    return Reader { items: xs }
}

fn disjoint<T>(a: Run<T>(?a2), b: Run<T>(?a3)) -> Bool { return a.tag != b.tag }

fn swap_runs(a: Run<Int>(?a2), b: Run<Int>(?a3)) -> None {
    let t = a.items[0]
    a.items[0] = b.items[0]
    b.items[0] = t
}

fn swap_in(xs: Mut Array<Int>, a: Run<Int>(xs), b: Run<Int>(xs)) -> None {
    let t = a.items[0]
    a.items[0] = b.items[0]
    b.items[0] = t
}

fn peek(a: Run<Int>(?a2), b: Reader<Int>(?a3)) -> Int { return b.items[0] }

fn both_read(a: Reader<Int>(?a2), b: Reader<Int>(?a3)) -> Int { return a.items[0] + b.items[0] }

fn through(a: Run<Int>(?a2), b: Run<Int>(?a3), f: (x: Run<Int>(?a2), y: Run<Int>(?a3)) -> None) -> None {
    f(a, b)
}

fn three(a: Run<Int>(?a2), b: Run<Int>(?a3), c: Run<Int>(?a4)) -> None {
}

fn main() -> None {
    let xs = array_of(1, 2, 3, 4)
    let a = run_of(xs, 0, 2, 0)
    let b = run_of(xs, 2, 4, 1)
    //~ error[proj-independent:two-views]
    swap_runs(a, b)
    if b is Disjoint(a) {
        //~ error[proj-independent:two-views]
        swap_runs(a, b)
        swap_runs(a, run_of(array_of(5, 6), 0, 1, 2))
    }
    //~ error[proj-independent:two-views]
    let _n = peek(a, reader(xs))
    //~ error[proj-independent:two-views]
    through(a, b, swap_runs)
    let g = swap_runs
    //~ error[proj-independent:two-views]
    g(a, b)
    let c = run_of(xs, 3, 4, 2)
    //~ error[proj-independent:two-views]
    //~ error[proj-independent:two-views]
    three(a, b, c)
    let _m = both_read(reader(xs), reader(xs))
    let _rs = List(a, b)
    swap_in(xs, run_of(xs, 0, 2, 0), run_of(xs, 1, 3, 1))
}

//--- a_holder_of_a_view_is_a_view
// [proj-independent] [proj-type-var] A struct whose field is a view is a
// view of the same root, however deep and with roots or without: the call
// rule counts it beside another view, and a type variable binds it.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

struct Holder<T> {
    w: Window<T>,
    tag: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn pair(a: Window<Mut Cell>(?d), h: Holder<Mut Cell>) -> None {
}

fn beside(w: Window<Mut Cell>(?d), c: Cell) -> None {
}

fn keep_all<T>(xs: List<T>) -> Int { return size(xs) }

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let h = Holder { w: window(q, 0), tag: 1 }
    //~ error[proj-independent:two-views]
    pair(window(q, 1), h)
    let p = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    pair(window(p, 0), h)
    // A view that can write its root takes it mutably: a projection of the
    // root beside it is the call rule's.
    //~ error[proj-independent:shared]
    beside(window(q, 0), get(q.items, 0) ?: unreachable!())
    beside(window(p, 0), get(q.items, 0) ?: unreachable!())
    let hs = List(Holder { w: window(q, 0), tag: 2 })
    let _k = keep_all(hs)
}

//--- a_lambda_reaching_the_root_beside_a_writable_view
// [proj-independent] [fate-lambda] A lambda counts as what it captures: one
// that reads the root, or the view itself, beside a view that can write the
// root, is refused, as beside a parameter taking the root mutably.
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

fn apply(w: Window<Mut Cell>(?d), f: (v: Window<Mut Cell>(?d)) -> None) -> None {
    f(w)
}

fn total(q: Deque<Mut Cell>) -> Int {
    return q.len
}

fn run(w: Window<Mut Cell>(?d), f: (v: Window<Mut Cell>(?d), g: () -> Int) -> None) -> None {
    //~ error[proj-independent:shared]
    f(w, () -> w.deque.len)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    let w = window(q, 0)
    //~ error[proj-independent:shared]
    apply(w, (v) -> { fill3(v)
        let _n = total(q) })
    run(window(q, 0), (v, g) -> { let _n = g() })
}
