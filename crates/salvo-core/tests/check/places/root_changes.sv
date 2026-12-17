// [fate-poison] A change to the shape of a projection's root poisons it,
// however the projection was narrowed, and wherever the narrowing's first
// use lands after the test: a write or a read through it after the change is
// refused.

//--- a_narrowed_projection_is_poisoned_by_a_change_after_its_test
struct P canbe Mut { hp: Int }

fn write_after_not_none() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if h is Some h_some {
        let _gone = remove_front(xs, 1)
        //~ error[fate-poison:shared-root]
        h_some.hp = 50
    }
}

fn read_after_not_none() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if h is Some h_some2 {
        add(xs, Mut P { hp: 3 })
        //~ error[fate-poison:shared-root]
        let _hp = h_some2.hp
    }
}

fn negated_is_none(c: Bool) -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if c && !(h is None) {
        add(xs, Mut P { hp: 3 })
        let Some h_some3 = h
        //~ error[fate-poison:shared-root]
        h_some3.hp = 4
    }
}

fn while_not_none() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    while h is Some h_some4 {
        add(xs, Mut P { hp: 3 })
        //~ error[fate-poison:shared-root]
        h_some4.hp = 4
        return
    }
}

fn is_p() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if h is P h_p {
        add(xs, Mut P { hp: 3 })
        //~ error[fate-poison:shared-root]
        h_p.hp = 4
    }
}

fn is_p_bound() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if h is P q {
        add(xs, Mut P { hp: 3 })
        //~ error[fate-poison:shared-root]
        q.hp = 4
    }
}

fn when_arm() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    when h {
        is P h_p2 {
            add(xs, Mut P { hp: 3 })
            //~ error[fate-poison:shared-root]
            h_p2.hp = 4
        }
        is None { }
    }
}

fn picked() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let k = get(xs, 0) ?: return
    add(xs, Mut P { hp: 3 })
    //~ error[fate-poison:shared-root]
    k.hp = 4
}

fn narrowed_next_result() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let it = iter(xs)
    let a = next(it)
    if a is Some a_some {
        add(xs, Mut P { hp: 3 })
        //~ error[fate-poison:shared-root]
        let _hp = a_some.hp
    }
}

fn written_next_result() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let it = iter(xs)
    let a = next(it)
    if a is Some a_some2 {
        add(xs, Mut P { hp: 3 })
        //~ error[fate-poison:shared-root]
        a_some2.hp = 5
    }
}

fn element_after_an_add() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    for p in xs {
        if size(xs) < 4 {
            add(xs, Mut P { hp: 3 })
            //~ error[fate-poison:shared-root]
            p.hp = 7
            break
        }
    }
}

fn main() -> None { }

//--- a_narrowed_projection_fetched_again_after_the_change_stands
struct P canbe Mut { hp: Int }

fn main() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 0)
    if h is Some h_some {
        h_some.hp = 10
        let _gone = remove_front(xs, 1)
        let again = get(xs, 0)
        if again is Some again_some { again_some.hp = 50 }
    }
}

//--- a_loop_whose_next_step_reads_a_changed_source_is_refused
// A `for`'s pass is a view of what it walks: a change to that inside the
// loop is refused when the loop may step again, for a list walked in place
// and for an iterator over it alike.
struct P canbe Mut { hp: Int }
struct Team canbe Mut { items: Mut List<Mut P> }

fn in_place() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ error[fate-poison:loop-source]
    for _p in xs {
        if size(xs) < 4 { add(xs, Mut P { hp: 3 }) }
    }
}

fn over_an_iterator() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ error[fate-poison:loop-source]
    for _p in iter(xs) {
        if size(xs) < 4 { add(xs, Mut P { hp: 3 }) }
    }
}

fn over_an_adaptor() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ error[fate-poison:loop-source]
    for _p in filtering(iter(xs), (p) -> p.hp > 0) {
        if size(xs) < 4 { add(xs, Mut P { hp: 3 }) }
    }
}

fn a_swap_inside() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ error[fate-poison:loop-source]
    for _p in xs {
        let _s = swap(xs, 0, 1)
    }
}

fn a_field_walked_in_place() -> None {
    let t = Mut Team { items: Mut List(Mut P { hp: 1 }) }
    //~ error[fate-poison:loop-source]
    for _p in t.items {
        if size(t.items) < 4 { add(t.items, Mut P { hp: 3 }) }
    }
}

fn a_map_walked() -> None {
    let m: Mut Map<Str, Int> = Mut Map(("a", 1))
    //~ error[fate-poison:loop-source]
    for e in m {
        if size(m) < 3 { put(m, "${e.key}x", 2) }
    }
}

fn reassigned_inside() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    //~ error[fate-poison:loop-source]
    for _p in xs {
        xs = Mut List(Mut P { hp: 9 })
    }
}

fn a_continue_steps_again() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ error[fate-poison:loop-source]
    for p in xs {
        if p.hp == 1 {
            add(xs, Mut P { hp: 3 })
            continue
        }
    }
}

fn an_inner_loop_changes_what_the_outer_walks() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ error[fate-poison:loop-source]
    for _p in xs {
        let ys = Mut List(1, 2)
        for _y in ys {
            add(xs, Mut P { hp: 3 })
            break
        }
    }
}

fn a_handle_changes_the_list_an_inner_loop_walks() -> None {
    let teams = Mut List(Mut Team { items: Mut List(Mut P { hp: 1 }) })
    for t in teams {
        //~ error[fate-poison:loop-source]
        for _q in t.items {
            if size(t.items) < 4 { add(t.items, Mut P { hp: 3 }) }
        }
    }
}

fn a_handle_reorders_the_list_an_inner_loop_walks() -> None {
    let teams = Mut List(Mut Team { items: Mut List(Mut P { hp: 1 }, Mut P { hp: 2 }) })
    for t in teams {
        //~ error[fate-poison:loop-source]
        for _q in t.items {
            let _s = swap(t.items, 0, 1)
        }
    }
}

fn a_named_iterator() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let it = iter(xs)
    //~ error[fate-poison:shared-root]
    for _p in it {
        if size(xs) < 4 { add(xs, Mut P { hp: 3 }) }
    }
}

fn main() -> None { }

//--- a_loop_that_stops_after_changing_its_source_stands
// The loop does not step again after a `break` or a `return`, writes through
// its elements leave the source's shape, and a change in a nested loop
// followed by leaving the outer one never reaches the outer's next step. A
// part moved out of an element and put back, or a write through another
// handle, leaves the list's shape; a temporary list holding borrows of
// `tags` is the loop's own, not a view of `tags`.
struct P canbe Mut { hp: Int }
struct Team canbe Mut { items: Mut List<Mut P> }

fn add_then_break() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    for p in xs {
        if p.hp == 1 {
            add(xs, Mut P { hp: 3 })
            break
        }
    }
}

fn add_then_return() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    for _p in iter(xs) {
        add(xs, Mut P { hp: 3 })
        return
    }
}

fn writes_elements() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    for p in xs {
        p.hp = p.hp + 1
    }
    for p in iter(xs) {
        p.hp = p.hp + 1
    }
}

fn another_list() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let ys = Mut List(Mut P { hp: 1 })
    for p in xs {
        add(ys, Mut P { hp: p.hp })
    }
}

fn moves_out_of_an_element_and_back() -> None {
    let teams = Mut List(Mut Team { items: Mut List(Mut P { hp: 1 }) })
    for t in teams {
        t.items = with_one(t.items)
    }
}

fn with_one(l: Mut List<Mut P>) -> Mut List<Mut P> => !l {
    add(l, Mut P { hp: 1 })
    return l
}

fn writes_through_another_handle() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    let h = get(xs, 1) ?: return
    for p in xs {
        let hp = p.hp
        h.hp = h.hp + hp
    }
}

fn changes_the_list_an_inner_loop_walks_after_it() -> None {
    let teams = Mut List(Mut Team { items: Mut List(Mut P { hp: 1 }) })
    for t in teams {
        for _q in t.items { }
        add(t.items, Mut P { hp: 3 })
    }
}

fn walks_a_temporary_holding_borrows() -> None {
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    for p in zip(names, tags) {
        add(tags, "z")
        let _n = p.0
    }
}

fn zip<A, B>(xs: List<A>, ys: List<B>) -> Mut List<(A in xs, B in ys)> {
    let out: Mut List<(A in xs, B in ys)> = Mut List()
    let i = 0
    for x in xs {
        let y = get(ys, i)
        if y is None { return out }
        let Some y_some = y
        let pair: (A in xs, B in ys) = (x, y_some)
        add(out, pair)
        i = i + 1
    }
    return out
}

fn nested_then_leave() -> None {
    let xs = Mut List(Mut P { hp: 1 }, Mut P { hp: 2 })
    for _p in xs {
        let n = 0
        while n < 2 {
            n++
            add(xs, Mut P { hp: 3 })
        }
        break
    }
}

fn main() -> None { }

//--- a_list_of_a_parameters_positions_is_poisoned_by_a_change_to_it
// [fate-poison] [proj-root-subst] A parameter whose type names another
// parameter as its root is linked to it: a change to the root's shape
// poisons the list, before a write into it and after one.
struct P canbe Mut { hp: Int }

fn after_a_write(squad: Mut List<Mut P>, hurt: Mut List<Mut P in squad>) -> None => squad: Mut, hurt: Mut {
    add(hurt, get(squad, 0) ?: unreachable!())
    add(squad, Mut P { hp: 1 })
    //~ error[fate-poison:shared-root]
    let _n = size(hurt)
}

fn without_one(squad: Mut List<Mut P>, hurt: Mut List<Mut P in squad>) -> None => squad: Mut, hurt: Mut {
    add(squad, Mut P { hp: 1 })
    //~ error[fate-poison:shared-root]
    let _n = size(hurt)
}
