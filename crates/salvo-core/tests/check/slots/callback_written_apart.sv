// [proj-type-var] [proj-type-arg] [proj-root-slot] What a callback's bare
// `T` is given: written as the list's elements are (`List<T>` beside `(x:
// T)`, std's `map`), the projection `T` binds, so `(p) -> p` collects views
// of the list's root; written apart from the elements' slot (`List<T in ?root>` beside `(x: T)`), the element itself, so `(p) ->
// copy(p)` collects values and `(p) -> p` is refused; a writing `(x: Mut
// T)` is given the place. An unslotted `Mut List<T in list>` result over an
// owned list of `Mut` elements holds places in it, as the slotted form's
// did.

//--- written_the_same_hands_on_the_projection
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let views = map(hurt, (p) -> p)
    let _gone = remove_first(squad)
    //~ error[fate-poison:shared-root]
    let _n = size(views)
}

//--- written_apart_hands_on_the_element
struct Player canbe Mut { name: Str, hp: Int }

fn lmap<T, U>(list: List<T in ?root>, f: (x: T) -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let values = lmap(hurt, (p) -> copy(p))
    let _gone = remove_first(squad)
    let _n = size(values)
}

//--- an_unslotted_filter_over_an_owned_list_holds_places
struct Player canbe Mut { name: Str, hp: Int }

fn ufilter<T>(list: List<T>, keep: (x: T) -> Bool) -> Mut List<T in list> => list, keep {
    let out: Mut List<T in list> = Mut List()
    for x in list {
        if keep(x) {
            add(out, x)
        }
    }
    return out
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = ufilter(squad, (q) -> q.hp < 5)
    for p in hurt {
        p.hp = 10
    }
}

//--- written_apart_a_writing_callback_keeps_the_place
struct Player canbe Mut { name: Str, hp: Int }

fn lmapw<T, U>(list: List<T in ?root>, f: (x: Mut T) -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let _hps = lmapw(hurt, (p) -> Int {
        p.hp = 10
        return p.hp
    })
}

//--- a_lent_element_is_not_answered
// [proj-consume] The materialized element, and a projection at a written
// owned parameter type, are lent: answering one gives it away.
struct Player canbe Mut { name: Str, hp: Int }

fn lmap<T, U>(list: List<T in ?root>, f: (x: T) -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    //~ error[proj-consume:moved]
    let _v1 = lmap(hurt, (p) -> p)
    let _v2 = lmap(hurt, (p) -> copy(p))
    let _v3 = lmap(hurt, (p) -> p.hp)
    //~ error[proj-consume:moved]
    let _v4 = map(hurt, (pl: Mut Player) -> pl)
    //~ error[proj-consume:moved]
    let _v5 = map(iter(squad), (pl: Mut Player) -> pl)
    //~ error[proj-consume:moved]
    let _v6 = map(hurt, (pl: Player) -> Player { return pl })
    let _v7 = map(squad, (pl: Mut Player) -> pl)
}

//--- a_written_parameter_type_does_not_bind_the_element
// [proj-type-var] [fn-kept-borrow] A lambda whose parameter type is
// written takes the projection an argument (or the walk's `next`) binds
// `T` to, lent.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let _a = map(squad, (pl: Mut Player) -> pl.hp)
    let _b = map(hurt, (pl: Mut Player) -> pl.hp)
    let _c = map(iter(squad), (pl: Mut Player) -> pl.hp)
    let _d = map(iter(squad), (pl: Player) -> pl.hp)
    let _e = filter(iter(squad), (pl: Player) -> pl.hp > 1)
    let _f = reduce(iter(squad), 0, (acc: Int, pl: Player) -> acc + pl.hp)
}

//--- a_lent_element_is_not_answered_from_a_branch
// [proj-consume] An element answered from an `if`'s or a `when`'s branches
// or a block's tail is answered too.
struct Player canbe Mut { name: Str, hp: Int }

fn lmap<T, U>(list: List<T in ?root>, f: (x: T) -> U) -> Mut List<U> => list, f {
    let out = Mut List<U>()
    for x in list {
        add(out, f(x))
    }
    return out
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    let c = size(hurt) > 0
    //~ error[proj-consume:moved]
    let _v1 = lmap(hurt, (p) -> if c { p } else { p })
    //~ error[proj-consume:moved]
    let _v2 = lmap(hurt, (p) -> Player { p })
    //~ error[proj-consume:moved]
    let _v3 = map(hurt, (pl: Mut Player) -> if c { pl } else { pl })
    let _v4 = lmap(hurt, (p) -> if c { copy(p) } else { copy(p) })
    // [call-over] An `over` call's `else` block answers its tail.
    let k: Int | Str | None = 1
    //~ error[proj-consume:moved]
    let _v5 = lmap(hurt, (p) -> pass(k, p) over Int | Str else { p })
    let _v6 = lmap(hurt, (p) -> pass(k, p) over Int | Str else { copy(p) })
}

fn Int.pass(k: Int, p: Player) -> Int { return p.hp }
fn Str.pass(k: Str, p: Player) -> Int { return 0 }

type IntOrStr = Int | Str

//--- a_written_lambda_capturing_the_root_is_refused
// [proj-independent] [proj-type-var] A lambda whose written parameter
// type takes the projection is held to the projection's root, as an
// unwritten one is: removing from `squad` inside it is refused.
struct Player canbe Mut { name: Str, hp: Int }

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 }, Mut Player { name: "ada", hp: 1 })
    let hurt = filter(squad, (q) -> q.hp < 5)
    //~ error[proj-independent:shared]
    let _a = map(hurt, (pl: Mut Player) -> Int {
        let _g = remove_first(squad)
        return pl.hp
    })
}

//--- an_element_in_another_root_joins_the_list_elements
// [proj-type-var] [proj-generic-lend] A type variable a read-only list and
// a bare argument in another root bind joins their roots (read-only
// covariance: the list's elements fit the join), so `T` means one thing in
// the whole signature and the result its type names is in either. A write
// through the joined result is refused, it may be in either container; a
// change to either root reaches it; a writable list stays invariant.
struct Player canbe Mut { name: Str, hp: Int }

fn either<T>(list: List<T>, d: T) -> T in d => list, d {
    return d
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 })
    let bench = Mut List(Mut Player { name: "ada", hp: 1 })
    let views = filter(squad, (q) -> q.hp < 5)
    let b = get(bench, 0) ?: unreachable!()
    let e = either(views, b)
    //~ type[Mut Player in (squad | bench)]
    type?(e)
    //~ error[proj-handle:several-roots]
    e.hp = 3
    let _in = contains(views, b, eq = (x, y) -> x.name == y.name)
    //~ error[proj-handle:foreign-place]
    add(views, b)
}

//--- a_change_to_either_joined_root_reaches_the_result
// [proj-type-var] [fate-link] The joined result is in either root its type
// names: a change to the list's root ends it, as one to the argument's does.
struct Player canbe Mut { name: Str, hp: Int }

fn either<T>(list: List<T>, d: T) -> T in d => list, d {
    return d
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "bo", hp: 7 })
    let bench = Mut List(Mut Player { name: "ada", hp: 1 })
    let views = filter(squad, (q) -> q.hp < 5)
    let b = get(bench, 0) ?: unreachable!()
    let e = either(views, b)
    let _r = remove_first(squad)
    //~ error[fate-poison:shared-root]
    let _n = e.name
}

