// [let-in-roots] A `let` or `const` annotation may write only roots, `let
// who: in o = o.customer`: the type is the one the local would be inferred,
// with its one root position re-rooted. [proj-local] A written root, there or
// in a full type, is checked like a supertype: it contains where the value
// is.

//--- a_roots_only_annotation_re_roots_the_inferred_type
struct Order { customer: Str, note: Str }

fn keep(s: Str) -> Bool { return size(s) > 1 }

fn a_field(o: Order, pick: Bool) -> Str in o {
    let who: in o = o.customer
    //~ type[Str in o]
    type?(who)
    if pick { who = o.note }
    return who
}

fn a_field_path(o: Order) -> Str in o {
    const who: in o.customer = o.customer
    //~ type[Str in o.customer]
    type?(who)
    return who
}

fn an_optional(xs: List<Str>, ys: List<Str>) -> Int {
    let first: in (xs | ys) = get(xs, 0)
    //~ type[(Str in (xs | ys))?]
    type?(first)
    first = get(ys, 0)
    return if first is Str { size(first) } else { 0 }
}

fn a_mixed_union(xs: List<Str>, ys: List<Str>) -> Int {
    let first: in (xs | ys) = get(xs, 0) ?: "none"
    //~ type[Str in (xs | ys)]
    type?(first)
    return size(first)
}

fn a_container(mine: List<Str>, ws: List<Str>) -> Int {
    let out: in (mine | ws) = filter(mine, keep)
    //~ type[Mut List<Str in (mine | ws)>]
    type?(out)
    add(out, get(ws, 0) ?: "x")
    return size(out)
}

fn a_view(xs: List<Str>, ys: List<Str>, pick: Bool) -> Int {
    let it: in (xs | ys) = iter(xs)
    //~ type[Mut ListIter<Str>(xs | ys)]
    type?(it)
    if pick { it = iter(ys) }
    let n = 0
    for _s in it { n++ }
    return n
}

//--- a_roots_only_annotation_needs_one_root_position
struct Two<A, B> { a: A, b: B }

fn several(xs: List<Str>, ys: List<Str>) -> Int {
    let t = Two<Str in xs, Str in ys> { a: get(xs, 0) ?: unreachable!(), b: get(ys, 0) ?: unreachable!() }
    //~ error[let-in-roots:several]
    let _p: in xs = t
    return 0
}

fn none_to_re_root(xs: List<Str>) -> Int {
    //~ error[let-in-roots:none]
    let n: in xs = 3
    return n
}

fn a_chain(xs: List<Str>, ys: List<Str>) -> Int {
    //~ error[let-in-roots:chain]
    let _p: in xs & ys = get(xs, 0)
    return 0
}

fn a_pattern(xs: List<Str>) -> Int {
    //~ error[let-in-roots:pattern]
    let { a: _a, b }: in xs = Two { a: 1, b: 2 }
    return b + size(xs)
}

//--- a_written_root_is_checked_like_a_supertype
struct Order { customer: Str, note: Str }

fn name_of(o: Order) -> Str in o {
    return o.customer
}

fn wider_roots_fit(o: Order, p: Order) -> Int {
    let a: in o = o.customer
    let b: in (o | p) = o.customer
    let c: Str in o = o.customer
    let d: Str in (o | p) = o.customer
    let e: Str in o.customer = o.customer
    return size(a) + size(b) + size(c) + size(d) + size(e)
}

fn another_field_is_refused(o: Order) -> Int {
    //~ error[proj-local:root-outside]
    let a: in o.note = o.customer
    //~ error[proj-local:root-outside]
    let b: Str in o.note = o.customer
    return size(a) + size(b)
}

fn another_value_is_refused(o: Order, p: Order) -> Int {
    //~ error[proj-local:root-outside]
    let a: in p = o.customer
    //~ error[proj-local:root-outside]
    let b: Str in p = o.customer
    return size(a) + size(b)
}

fn a_narrower_root_is_refused(o: Order) -> Int {
    //~ error[proj-local:root-mismatch]
    let a: Str in o.customer = name_of(o)
    //~ error[proj-local:root-outside]
    let b: in o.customer = name_of(o)
    return size(a) + size(b)
}

fn a_place_read_is_in_the_place(xs: List<Str>) -> Int {
    let n = 0
    for v in xs {
        let w: Str in v = v
        n += size(w)
    }
    return n
}
