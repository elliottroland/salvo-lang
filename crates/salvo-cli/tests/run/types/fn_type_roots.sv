// [fn-type-roots] A fn type names its result's roots by its own
// parameters, and a call through the value is in the arguments' places.

//--- a_fn_value_answering_a_view_over_two_roots
// [fn-type-roots] Each root slot of a fn value's view result looks into the
// argument at the parameter it names.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn pair_up(xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys) {
    return Pair { first: xs, second: ys }
}

fn bump(p: Pair<Int, Int>(?a, ?b)) -> None {
    p.first[0] += 10
    p.second[0] += 1
}

fn make(xs: Mut Array<Int>, ys: Mut Array<Int>, mk: (a: Mut Array<Int>, b: Mut Array<Int>) -> Pair<Int, Int>(a, b)) -> None {
    let p = mk(xs, ys)
    bump(p)
    let q = mk(ys, xs)
    bump(q)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = array_of(1)
    let ys = array_of(2)
    make(xs, ys, pair_up)
    println("${xs[0]} ${ys[0]}")
    make(xs, ys, (a, b) -> pair_up(a, b))
    println("${xs[0]} ${ys[0]}")
}
//= stdout
//= 12 13
//= 23 24

//--- a_fn_value_answering_a_view_over_fields_of_two_roots
// [fn-type-roots] A fn value's view over two roots, each over a field its
// returns disagree on, looks into each argument at the field it answered.
struct Deque canbe Mut { items: Mut Array<Int>, head: Int }

struct Outer canbe Mut { a: Mut Deque, b: Mut Deque }

struct Two(d, e) {
    left: proj(d) Mut Deque,
    right: proj(e) Mut Deque
}

fn pick(o: Mut Outer, p: Mut Outer, first: Bool) -> Two(o, p) {
    if first {
        return Two { left: o.a, right: p.b }
    }
    return Two { left: o.b, right: p.a }
}

fn bump(t: Two(?d, ?e)) -> None {
    t.left.items[0] += 10
    t.right.items[0] += 1
}

fn via(o: Mut Outer, p: Mut Outer, mk: (o: Mut Outer, p: Mut Outer, first: Bool) -> Two(o, p)) -> None {
    let t = mk(o, p, false)
    bump(t)
    let u = mk(p, o, true)
    bump(u)
}

fn main() [use] -> None {
    use StdConsole()
    let o = Mut Outer { a: Mut Deque { items: array_of(1), head: 0 }, b: Mut Deque { items: array_of(2), head: 0 } }
    let p = Mut Outer { a: Mut Deque { items: array_of(3), head: 0 }, b: Mut Deque { items: array_of(4), head: 0 } }
    via(o, p, pick)
    println("${o.a.items[0]} ${o.b.items[0]} ${p.a.items[0]} ${p.b.items[0]}")
}
//= stdout
//= 1 13 14 4

//--- a_fn_typed_field_s_result_is_a_view_of_its_argument
// [fn-type-roots] [proj-root-subst] A call through a fn-typed field, or
// through a call's result, is in the argument its result names, as a call
// through a local fn value is.
struct Holder { pick: (c: List<Str>) -> proj(c) Str? }

fn first(c: List<Str>) -> proj(c) Str? {
    return get(c, 0)
}

fn picker() -> (c: List<Str>) -> proj(c) Str? {
    return first
}

fn main() [use] -> None {
    use StdConsole()
    let names = List("ann", "bo")
    let h = Holder { pick: first }
    let p = h.pick(names)
    let q = picker()(names)
    println("${p ?: "-"} ${q ?: "-"}")
}
//= stdout
//= ann ann
