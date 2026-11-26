// [var-local-widen] A local's written type widens a container's element
// roots as a call's read-only parameter does: a read-only container takes
// any value whose elements are in roots it names, a `Mut` one only a fresh
// value (a call's result, a struct literal, a join of them), which nothing
// else holds. [var-no-widen] An unannotated local still fixes its roots at
// its initializer; the refusal shows the annotation that takes both.

//--- a_read_only_container_widens_at_a_let_and_an_assignment
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn at_let(ws: List<Str>, mine: List<Str>) -> Int {
    let out: List<Str in (mine | ws)> = filter(mine, keep)
    //~ type[List<Str in (mine | ws)>]
    type?(out)
    return size(out)
}

fn from_a_named_local(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out = filter(mine, keep)
    let wide: List<Str in (mine | ws)> = out
    let other = filter(ws, keep)
    if pick { wide = other }
    return size(wide)
}

fn at_an_assignment(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out: List<Str in (mine | ws)> = filter(mine, keep)
    if pick { out = filter(ws, keep) }
    return size(out)
}

fn a_local_root(ws: List<Str>, pick: Bool) -> Int {
    let mine = List("aa", "b")
    let out: List<Str in (mine | ws)> = filter(mine, keep)
    if pick { out = filter(ws, keep) }
    return size(out)
}

fn a_tuple_assignment(ws: List<Str>, mine: List<Str>) -> Int {
    let x: List<Str in (mine | ws)> = filter(mine, keep)
    let n = 0
    let named = filter(ws, keep)
    (x, n) = (named, 3)
    return size(x) + n
}

fn pair(mine: List<Str>) -> (Mut List<Str in mine>, Int) {
    return (filter(mine, keep), 2)
}

fn an_element_not_written_out(ws: List<Str>, mine: List<Str>) -> Int {
    let x: List<Str in (mine | ws)> = filter(ws, keep)
    let n = 0
    (x, n) = pair(mine)
    return size(x) + n
}

//--- a_fresh_value_fits_a_wider_mut_container
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn at_let(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out: Mut List<Str in (mine | ws)> = filter(mine, keep)
    if pick { out = filter(ws, keep) }
    add(out, get(ws, 0) ?: "x")
    return size(out)
}

fn a_join_of_fresh_values(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out: Mut List<Str in (mine | ws)> = if pick { filter(mine, keep) } else { Mut List() }
    out = if pick { filter(ws, keep) } else { filter(mine, keep) }
    let n = 0
    (out, n) = (filter(ws, keep), 1)
    return size(out) + n
}

fn an_inferred_local_over_both(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out = if pick { filter(mine, keep) } else { filter(ws, keep) }
    out = filter(mine, keep)
    return size(out)
}

//--- a_mut_container_held_by_a_name_stays_invariant
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn at_let(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    //~ error[var-local-widen:held-mut]
    let out: Mut List<Str in (mine | ws)> = narrow
    return size(out)
}

fn at_an_assignment(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = filter(ws, keep)
    //~ error[var-local-widen:held-mut]
    out = narrow
    return size(out)
}

fn at_a_tuple_assignment(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = filter(ws, keep)
    let n = 0
    //~ error[var-local-widen:held-mut]
    (out, n) = (narrow, 1)
    return size(out) + n
}

fn an_inferred_local_over_both(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out = if pick { filter(mine, keep) } else { filter(ws, keep) }
    let narrow = filter(ws, keep)
    //~ error[var-local-widen:held-mut]
    out = narrow
    return size(out)
}

fn an_element_not_written_out(ws: List<Str>, mine: List<Str>) -> Int {
    let out: Mut List<Str in (mine | ws)> = filter(ws, keep)
    let n = 0
    //~ error[var-local-widen:held-mut]
    (out, n) = pair(mine)
    return size(out) + n
}

fn pair(mine: List<Str>) -> (Mut List<Str in mine>, Int) {
    return (filter(mine, keep), 2)
}

// A read-only list of writable lists hands its elements out writable.
fn writable_elements(ws: List<Str>, mine: List<Str>) -> Int {
    let inner = filter(mine, keep)
    let outer = Mut List(inner)
    //~ error[var-local-widen:held-mut]
    let w: List<Mut List<Str in (mine | ws)>> = outer
    return size(w)
}

//--- an_unannotated_local_keeps_its_initializers_roots
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn fresh(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out = filter(mine, keep)
    //~ error[var-no-widen:roots]
    if pick { out = filter(ws, keep) }
    return size(out)
}

fn named(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let held = filter(mine, keep)
    let out = held
    //~ error[var-no-widen:roots]
    if pick { out = filter(ws, keep) }
    return size(out)
}
