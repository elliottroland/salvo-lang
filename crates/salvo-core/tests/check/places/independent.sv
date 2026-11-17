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
