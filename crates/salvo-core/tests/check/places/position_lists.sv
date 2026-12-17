// Lists of writable projections, the sibling rule, and picks as places
// [proj-type-arg] [proj-handle] [place].

//--- a_list_of_writable_projections_writes_its_root
// [proj-type-arg] `filter` over a list of `Mut` elements answers writable
// projections of the list's own elements. A write through one writes the
// root, and leaves its siblings in the list standing; only a shape change
// of the root poisons them, all together.
struct Player canbe Mut { name: Str, hp: Int }

fn siblings(squad: Mut List<Mut Player>) -> None {
    let hurt = filter(squad, (p) -> p.hp < 6)
    for p in hurt {
        p.hp = 10
    }
    for p in hurt {
        p.hp = p.hp + 1
    }
    add(squad, Mut Player { name: "Cy", hp: 1 })
    //~ error[fate-poison:shared-root]
    for p in hurt {
        p.hp = 12
    }
}

// [proj-type-arg] A write through the list's elements may reach any
// element of the root, so a separate projection of the root is poisoned
// by it, and a write through a separate projection poisons the list.
fn others(squad: Mut List<Mut Player>) -> None {
    let first = get(squad, 0) ?: unreachable!()
    let hurt = filter(squad, (p) -> p.hp < 6)
    for p in hurt {
        p.hp = 10
    }
    //~ error[fate-poison:shared-root]
    first.hp = 1
    let more = filter(squad, (p) -> p.hp < 6)
    let a = get(squad, 0) ?: unreachable!()
    a.hp = 1
    //~ error[fate-poison:shared-root]
    for p in more {
        p.hp = 2
    }
}

// [proj-type-arg] Two lists of projections into one root are two values,
// which might share an element: a write through one poisons the other.
fn two_lists(squad: Mut List<Mut Player>) -> None {
    let low = filter(squad, (p) -> p.hp < 6)
    let mid = filter(squad, (p) -> p.hp < 9)
    for p in low {
        p.hp = 1
    }
    //~ error[fate-poison:shared-root]
    for q in mid {
        q.hp = 2
    }
}

//--- a_result_built_from_a_list_of_projections_is_in_their_root
// [fate-link] [proj-root-subst] What `filter`, `remove_first` and `to_list`
// answer over a list of projections into `squad` is in `squad`, as their
// types say, not in the list: a change to the list leaves them standing,
// and a change to `squad` poisons them.
struct Player { name: Str, hp: Int }

fn main(squad: Mut List<Player>) [use] -> None {
    use StdConsole()
    let hurt = filter(squad, (p) -> p.hp < 6)
    let worst = filter(hurt, (p) -> p.hp < 3)
    let first = remove_first(hurt)
    let all = to_list(iter(hurt))
    add(hurt, get(squad, 0) ?: unreachable!())
    println(size(worst))
    println((first ?: unreachable!()).name)
    println(size(all))
    add(squad, Player { name: "Cy", hp: 1 })
    //~ error[fate-poison:shared-root]
    println(size(worst))
    let Some first_some = first
    //~ error[fate-poison:shared-root]
    println(first_some.name)
    //~ error[fate-poison:shared-root]
    println(size(all))
}

// A list of projections that is a parameter is linked to the parameter
// its type names, as a local bound from it is: what is built from it is in
// `squad`, so a change to the list leaves it standing and a change to
// `squad` poisons it.
fn from_a_parameter(squad: Mut List<Player>, hurt: Mut List<Player in squad>) [use] -> None {
    use StdConsole()
    let worst = filter(hurt, (p) -> p.hp < 3)
    add(hurt, get(squad, 0) ?: unreachable!())
    println(size(worst))
    add(squad, Player { name: "Cy", hp: 1 })
    //~ error[fate-poison:shared-root]
    println(size(worst))
}

fn a_parameter_list_of_projections_is_in_its_root(squad: Mut List<Player>, hurt: Mut List<Player in squad>) [use] -> None {
    use StdConsole()
    add(squad, Player { name: "Cy", hp: 1 })
    //~ error[fate-poison:shared-root]
    println(size(hurt))
}

// Passed on beside a writable `squad`, the parameter is rooted in it, as a
// local list filtered from `squad` is at the same call.
fn passed_on(squad: Mut List<Player>, hurt: Mut List<Player in squad>, n: Int) -> Int => squad: Mut, hurt {
    if n == 0 { return size(hurt) }
    //~ error[proj-independent:shared]
    return passed_on(squad, hurt, n - 1)
}

fn from_a_local(squad: Mut List<Player>) -> Int => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 6)
    //~ error[proj-independent:shared]
    return passed_on(squad, hurt, 2)
}

// Linked through a parameter that is itself anchored, as the anchored are
// chained; a fn value's signature naming a root holds none of it.
struct Q canbe Mut { name: Str }

fn chained(c: Mut List<Mut Q>, a: Mut Q in c, ns: List<Str in a>) [use] -> None => c: Mut, a, ns {
    use StdConsole()
    let _r = remove_first(c)
    //~ error[fate-poison:shared-root]
    println(size(ns))
}

fn apply(squad: Mut List<Player>, f: (h: Mut List<Player in squad>) -> Int) -> Int => squad: Mut, f {
    add(squad, Player { name: "x", hp: 1 })
    return f(filter(squad, (p) -> p.hp < 3))
}

//--- a_list_of_borrows_is_read_only
// [proj-type-arg] An iterator's elements collected are borrows, not places.
struct Player canbe Mut { name: Str, hp: Int }

fn reads(squad: List<Mut Player>) -> None {
    let it = filter(iter(squad), (p) -> p.hp < 6)
    for p in it {
        //~ error[proj-handle:no-place-write]
        p.hp = 10
    }
}

//--- a_generic_result_over_its_list_parameter_holds_places
// [proj-type-arg] [proj-root-slot] A generic fn's `Mut List<T in xs>`
// over its `xs: List<T>` holds places in `xs` at a `Mut` instantiation, as
// std's `filter` does: a parameter's place in a result is a parameter root.
struct Player canbe Mut { name: Str, hp: Int }

fn keep<T>(xs: List<T>) -> Mut List<T in xs> {
    return filter(xs, (x) -> true)
}

fn writes(squad: List<Mut Player>) -> Int {
    let k = keep(squad)
    let n = 0
    for p in k {
        p.hp = 10
        n = n + p.hp
    }
    return n
}

//--- a_writable_projection_held_in_a_list_names_one_root
// [proj-root] A list of writable projections has one root, as a writable
// result does: written, or the one kept candidate.
struct Player canbe Mut { name: Str, hp: Int }

//~ error[proj-root:several]
fn either(a: List<Mut Player>, b: List<Mut Player>) -> Mut List<Mut Player in (a | b)> {
    return filter(a, (p) -> true)
}

//--- a_pick_is_a_place
// [place] A pick whose kept arms are places and whose fallback never
// returns is a place: it may be written through directly, for std's
// containers and a container of the program's own alike.
struct Player canbe Mut { name: Str, hp: Int }

struct Bag<T> canbe Mut { items: Mut Array<T>, len: Int }

fn size<T>(bag: Bag<T>) -> Int {
    return bag.len
}

fn get<T>(bag: Bag<T>, i: Int) -> (T in bag)? {
    if i is Idx(bag) { return bag.items[i] }
    return None
}

fn writes(squad: Mut List<Mut Player>, bag: Bag<Mut Player>) -> None {
    (get(squad, 0) ?: unreachable!()).hp = 5
    (get(squad, 1) ?: unreachable!()).hp += 2
    (get(bag, 0) ?: unreachable!()).hp = 3
}

fn refuses_a_read_only_pick(fixed: List<Player>) -> None {
    //~ error[proj-readonly:field-write]
    (get(fixed, 0) ?: unreachable!()).hp = 5
}

//--- an_element_in_another_root_joins_a_list_of_places
// [proj-type-var] A kept bare `elem: T` given a projection in roots apart
// from the ones the read-only list binds `T` to joins them: `T :=
// Mut Player in (squad | bench)`, which the list's elements fit.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let bench = Mut List(Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let b = get(bench, 0) ?: unreachable!()
    let _in = contains(hurt, b, eq = (x, y) -> x.name == y.name)
    let _at = index_of(hurt, b, eq = (x, y) -> x.name == y.name)
}
