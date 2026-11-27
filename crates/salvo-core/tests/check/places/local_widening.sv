// [var-local-widen] A local's written type widens a container's element
// roots as a call's read-only parameter does: a read-only container takes
// any value whose elements are in roots it names, a `Mut` one a fresh
// value (a call's result, a struct literal, a join of them), which nothing
// else holds, or a named place, which it takes over when written. [var-no-widen] An unannotated local still fixes its roots at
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

//--- a_mut_container_takes_a_named_place_over
// A named place widens into a writable container: the binding moves it once
// written through [proj-local-holder], so no name is left reading an element
// in the wider roots as in the narrower one.
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn at_let(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = narrow
    add(out, get(ws, 0) ?: "x")
    return size(out)
}

fn the_place_is_gone_once_written(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = narrow
    add(out, get(ws, 0) ?: "x")
    //~ error[fate-move-mode:bound-away]
    return size(narrow)
}

fn read_only_it_stays_an_alias(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = narrow
    return size(out) + size(narrow)
}

fn at_an_assignment(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = filter(ws, keep)
    out = narrow
    return size(out)
}

fn at_a_tuple_assignment(ws: List<Str>, mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let out: Mut List<Str in (mine | ws)> = filter(ws, keep)
    let n = 0
    (out, n) = (narrow, 1)
    return size(out) + n
}

fn an_inferred_local_over_both(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out = if pick { filter(mine, keep) } else { filter(ws, keep) }
    let narrow = filter(ws, keep)
    out = narrow
    return size(out)
}

//--- a_mut_container_held_elsewhere_stays_invariant
fn keep(s: Str) -> Bool { return size(s) > 1 }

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

// A read-only list of writable lists hands its elements out writable: a
// `get` through the alias would write `outer`'s element.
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

//--- an_owned_container_of_views_binds_by_use
// [proj-local-holder] A list of views bound from the local owning it is the
// list moved when written, a read-only alias otherwise: the views it holds
// travel with it, and a change to what they are in still reaches it.
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn written_it_moves(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out
    add(w, get(mine, 0) ?: "")
    //~ type[Mut NonEmpty List<Str in mine>]
    type?(w)
    //~ error[fate-move-mode:bound-away]
    return size(out)
}

fn read_it_is_an_alias(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out
    return size(w) + size(out)
}

fn the_views_stay_linked() -> Int {
    let src = Mut List<Str>("ab", "cd")
    let out = filter(src, keep)
    let w = out
    add(w, "x")
    add(src, "z")
    //~ error[fate-poison:shared-root]
    return size(w)
}

fn moving_it_away_is_refused(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out
    add(w, "x")
    //~ error[fate-derived-readonly:shares-fate]
    return take(w)
}

fn take(xs: List<Str in ?r>) -> Int => !xs { return size(xs) }

fn bound_again_the_views_stay_linked(mine: List<Str>) -> Int {
    let ws = Mut List<Str>("w1")
    let out = filter(mine, keep)
    let w: Mut List<Str in (mine | ws)> = out
    add(w, get(ws, 0) ?: "x")
    let v = w
    add(v, "y")
    add(ws, "z")
    //~ error[fate-poison:shared-root]
    return size(v)
}

fn roots_only_bound_again(mine: List<Str>) -> Int {
    let ws = Mut List<Str>("w1")
    let out = filter(mine, keep)
    let w: in (mine | ws) = out
    add(w, get(ws, 0) ?: "x")
    let v = w
    add(v, "y")
    add(ws, "z")
    //~ error[fate-poison:shared-root]
    return size(v)
}

fn in_a_loop(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let i = 0
    while i < 2 {
        //~ error[fate-move-mode:bound-away]
        let w = out
        add(w, "x")
        i++
    }
    return i
}

fn at_an_assignment(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = filter(mine, keep)
    w = out
    add(w, "x")
    //~ error[fate-move-mode:bound-away]
    return size(out)
}

fn at_a_tuple_assignment(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = filter(mine, keep)
    let n = 0
    (w, n) = (out, 1)
    add(w, "x")
    //~ error[flow-use-after-move:consumed]
    return size(out) + n
}

fn the_holder_itself_cannot_be_moved_away(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    //~ error[fate-derived-readonly:shares-fate]
    return take(out)
}

fn from_a_kept_parameter(ws: List<Str>, mine: Mut List<Str in ws>) -> Int {
    let out: Mut List<Str in ws> = mine
    //~ error[fate-derived-readonly:shares-fate]
    add(out, "x")
    return size(out)
}

fn in_a_lambda(mine: List<Str>) -> Int {
    let narrow = filter(mine, keep)
    let f = () -> Int {
        let out = narrow
        //~ error[fate-derived-readonly:shares-fate]
        add(out, "x")
        return size(out)
    }
    return f()
}
