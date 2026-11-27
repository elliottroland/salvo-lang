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

fn moved_into_a_consuming_call_it_takes_the_holder(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out
    add(w, "x")
    let n = take(w)
    //~ error[fate-move-mode:bound-away]
    return n + size(out)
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

fn the_holder_moves_into_a_consuming_call(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let n = take(out)
    //~ error[flow-use-after-move:consumed]
    return n + size(out)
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

//--- a_container_of_views_moves_into_a_call
// [proj-local-holder] A list of views owned by its local moves into a
// consuming parameter that can keep it nowhere but in the call's result, or
// in a store whose type names the views' roots: the views go with it, and a
// result holding them is in what they are in.
fn keep(s: Str) -> Bool { return size(s) > 1 }
fn take(xs: List<Str in ?r>) -> Int => !xs { return size(xs) }
fn pass(xs: List<Str in ?r>) -> List<Str in ?r> => !xs { return xs }
fn stash(xs: List<Str in ?r>, out: Mut List<List<Str in ?r>>) -> Int => !xs, out: Mut {
    add(out, xs)
    return 0
}
fn count_it<It, T>(it: It(?i), ?Next<It, T in ?e>) -> Int => !it {
    let n = 0
    for _s in it { n++ }
    return n
}

fn moved(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    return take(out)
}

fn rebound_then_moved(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out
    return take(w)
}

fn the_result_holds_the_views() -> Int {
    let src = Mut List<Str>("ab", "cd")
    let out = filter(src, keep)
    let r = pass(out)
    add(src, "z")
    //~ error[fate-poison:shared-root]
    return size(r)
}

fn rebound_the_result_holds_the_views() -> Int {
    let src = Mut List<Str>("ab", "cd")
    let out = filter(src, keep)
    let w = out
    let r = pass(w)
    add(src, "z")
    //~ error[fate-poison:shared-root]
    return size(r)
}

// A store whose type names the views' root takes them (`keepers` holds
// lists of views of `mine`, and is linked to it).
fn a_store_declaring_the_roots_takes_it(mine: List<Str>) -> Int {
    let keepers = Mut List<List<Str in mine>>()
    let out = filter(mine, keep)
    return stash(out, keepers) + size(keepers)
}

fn a_view_moves_into_a_consuming_call(xs: List<Str>) -> Int {
    let it = iter(xs)
    let it2 = it
    let n = count_it(it2)
    //~ error[fate-move-mode:bound-away]
    for _s in it { n++ }
    return n
}

fn dropped_by_the_callee_it_ends_nothing() -> Int {
    let src = Mut List<Str>("a")
    let it = iter(src)
    let n = count_it(it)
    add(src, "b")
    return n + size(src)
}

fn stash_unslotted(xs: List<Str in ?r>, out: Mut List<List<Str>>) -> Int => !xs, out: Mut {
    //~ error[call-resolve:no-overload]
    add(out, xs)
    return 0
}

fn apply(xs: List<Str in ?r>, g: (v: List<Str in ?r>) -> None) -> None => !xs {
    g(xs)
}

fn a_fn_parameter_could_keep_it(mine: List<Str>) -> None {
    let out = filter(mine, keep)
    //~ error[fate-derived-readonly:shares-fate]
    apply(out, (v) -> { let _n = size(v) })
}

fn hide(xs: List<Str in ?r>) -> once () -> Int => !xs {
    return () -> take(xs)
}

fn a_result_holding_a_closure_could_keep_it() -> Int {
    let src = Mut List<Str>("ab")
    let out = filter(src, keep)
    //~ error[fate-derived-readonly:shares-fate]
    let g = hide(out)
    return g()
}

fn stash_elem(xs: List<Str in ?r>, out: List<Mut List<List<Str in ?r>>>) -> Int => !xs {
    for o in out {
        add(o, xs)
        return 0
    }
    return 0
}

fn a_writable_element_could_keep_it(mine: List<Str>) -> Int {
    let h = List(Mut List<List<Str in mine>>())
    let out = filter(mine, keep)
    //~ error[fate-derived-readonly:shares-fate]
    let n = stash_elem(out, h)
    return n + size(h)
}

fn pair(xs: List<Str in ?r>) -> (List<Str in ?r>, once () -> Int) => !xs {
    return (List<Str in r>(), () -> take(xs))
}

fn a_result_naming_the_slot_beside_a_closure_holds_them() -> Int {
    let src = Mut List<Str>("ab")
    let out = filter(src, keep)
    let p = pair(out)
    add(src, "x")
    //~ error[fate-poison:shared-root]
    return p.1()
}

fn sink_into<T>(xs: List<T>, ?sink: (v: List<T>) -> None) -> None => !xs {
    sink(xs)
}

fn an_implicit_cannot_keep_it(mine: List<Str>) -> Int {
    let keepers = Mut List<List<Str in mine>>()
    let out = filter(mine, keep)
    //~ error[fn-contract:consume-kept]
    sink_into(out, sink = (v) -> add(keepers, v))
    return size(keepers)
}

fn returned_it_still_names_its_roots(mine: List<Str>) -> List<Str in mine> {
    let out = filter(mine, keep)
    let w = out
    return w
}

//--- a_tuple_holds_a_container_of_views
// [proj-local-holder] [fate-position] A tuple element holding views below
// its top holds what they are in, at that element.
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn the_element_is_the_list(mine: List<Str>) -> Int {
    let pr = (filter(mine, keep), 1)
    //~ type[(Mut List<Str in mine>, Int)]
    type?(pr)
    let l = pr.0
    add(l, "x")
    return size(l) + pr.1
}

fn a_change_to_the_root_reaches_it() -> Int {
    let src = Mut List<Str>("ab")
    let pr = (filter(src, keep), 1)
    add(src, "x")
    //~ error[fate-poison:shared-root]
    return size(pr.0)
}

fn a_holder_moved_into_the_tuple() -> Int {
    let src = Mut List<Str>("ab")
    let out = filter(src, keep)
    let pr = (out, 1)
    add(src, "x")
    //~ error[fate-poison:shared-root]
    return size(pr.0)
}
