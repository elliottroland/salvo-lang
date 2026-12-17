// [proj-query] [proj-assert] `proj?(place)` reports, per root of the
// value, where the value sits in it and whether it is live or poisoned
// there (`//~ proj[…]` asserts the report); `proj!(place: roots)` checks,
// when compiling, that the live roots are exactly those. Both are
// flow-neutral: not a read (a local only probed is unused), not a use of a
// poisoned value, and nothing at run time.

//--- live_then_poisoned
struct Player canbe Mut { name: Str, hp: Int }

fn hurt(squad: Mut List<Mut Player>) -> None {
    //~ warning[var-unused:never-used]
    let p = get(squad, 0) ?: return
    //~ proj[squad at [?] live]
    proj?(p)
    proj!(p: squad)
    add(squad, Mut Player { name: "Cy", hp: 1 })
    // Probing a poisoned value is not a use of it.
    //~ proj[squad at [?] poisoned by `add(squad, …)` at line 9]
    proj?(p)
    proj!(p: None)
    //~ error[proj-assert:mismatch]
    proj!(p: squad)
}

// An owned value has no roots; a field path is a place like any other.
fn owned(squad: Mut List<Mut Player>) -> None {
    //~ proj[None]
    proj?(squad)
    proj!(squad: None)
    let q = get(squad, 0) ?: return
    //~ proj[squad live]
    proj?(q.name)
    let _n = q.name
}

// A value moved is gone as a whole.
fn eat(_ps: Mut List<Mut Player>) -> None
=> !_ps {
}

fn moved() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 2 })
    eat(squad)
    //~ proj[moved at line 36]
    proj?(squad)
}

// The setter of a field writes through the value's root.
fn written(squad: Mut List<Mut Player>) -> None {
    let a = get(squad, 0) ?: return
    //~ warning[var-unused:never-used]
    let b = get(squad, 1) ?: return
    a.hp = 5
    //~ proj[squad at [?] poisoned by writing through `a` at line 46]
    proj?(b)
    let _a = a
}

fn main() -> None { }

//--- report_variants
// What each kind of event reads as, and the value's own state.
struct Player canbe Mut { name: Str, hp: Int }

fn eat(_ps: Mut List<Mut Player>) -> None
=> !_ps {
}

fn eat_one(_p: Mut Player) -> None
=> !_p {
}

fn eat_list(_l: Mut List<Int>) -> None
=> !_l {
}

fn moving() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 2 })
    let _p = get(squad, 0) ?: return
    eat(squad)
    //~ proj[squad at [?] poisoned by moving `squad` at line 19]
    proj?(_p)
}

fn reassigning() -> None {
    let squad = Mut List(Mut Player { name: "Ann", hp: 2 })
    let _p = get(squad, 0) ?: return
    squad = Mut List(Mut Player { name: "Bo", hp: 2 })
    //~ proj[squad at [?] poisoned by reassigning `squad` at line 27]
    proj?(_p)
    let _s = squad
}

// A field of a root: where the value sits in it.
fn field() -> None {
    let q = Mut Player { name: "Ann", hp: 2 }
    let n = q.name
    //~ proj[q at .name live]
    proj?(n)
    let _n = n
}

// A move-mode binding takes its root: the probe between the binding and
// the move that decides it changes neither.
fn taken(o: Mut Player?) -> None
=> !o {
    let m = o ?: unreachable!()
    //~ proj[None]
    proj?(m)
    eat_one(m)
    //~ proj[taken by `m` at line 46]
    proj?(o)
}

// An `is` binding is in its subject's root, as its type says.
fn binding(xs: List<Str>) -> None {
    let k = get(xs, 0)
    if k is Str s {
        //~ proj[xs at [?] live]
        proj?(s)
        let _t = s
    }
}

// A place moved out of a value: the value is gone, and so is the place.
fn partly() -> None {
    let t = (Mut List(1), Mut List(2))
    eat_list(t.0)
    //~ proj[`t.0` moved out at line 67]
    proj?(t)
    //~ proj[moved at line 67]
    proj?(t.0)
    //~ proj[None]
    proj?(t.1)
    //~ error[proj-assert:gone]
    proj!(t: None)
}

fn main() -> None { }

//--- per_position
// [fate-position] A value holding two roots at two positions: a change to
// one poisons its position only.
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

fn main() -> None {
    let names = Mut List("ada", "bo")
    let tags = Mut List("x", "y")
    for p in zip(names, tags) {
        //~ proj[names in .0 live, tags in .1 live]
        proj?(p)
        proj!(p: tags names)
        add(tags, "z")
        //~ proj[names in .0 live, tags in .1 poisoned by `add(tags, …)` at line 24]
        proj?(p)
        proj!(p: names)
        // At a position, the root covers the probed value.
        //~ proj[names live]
        proj?(p.0)
        let _n = p.0
    }
}

//--- a_mixed_value_is_poisoned_whole
// [proj-mixed] A value borrowed on one path and owned on another may be the
// borrow, so a change to its root poisons it.
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() -> None {
    let xs = Mut List("a", "b")
    let m = get(xs, 5) ?: label(1)
    //~ proj[xs at [?] live]
    proj?(m)
    add(xs, "c")
    //~ proj[xs at [?] poisoned by `add(xs, …)` at line 12]
    proj?(m)
    proj!(m: None)
    //~ warning[proj-mixed:always-true]
    if m is Str { }
}

//--- in_a_loop
// A probe in a loop reports the settled state: what a later turn of the
// loop sees.
struct P canbe Mut { hp: Int }

fn main() -> None {
    let xs = Mut List(Mut P { hp: 1 })
    //~ warning[var-unused:never-used]
    let h = get(xs, 0) ?: return
    let n = 0
    while n < 2 {
        //~ proj[xs at [?] poisoned by `add(xs, …)` at line 14]
        proj?(h)
        n++
        add(xs, Mut P { hp: 3 })
    }
}

//--- refusals
fn label(n: Int) -> Str {
    return "#${n}"
}

fn main() -> None {
    let xs = List("a", "b")
    //~ error[proj-query:not-a-place]
    proj?(get(xs, 0))
    //~ error[proj-assert:not-a-place]
    proj!(label(1): None)
    let _k = get(xs, 0) ?: "none"
    //~ error[proj-assert:unknown-root]
    proj!(_k: nobody)
    //~ error[proj-assert:message]
    proj!(_k: xs, "why")
    //~ error[proj-assert:comma]
    proj!(_k: xs, ys)
    //~ error[proj-assert:message]
    proj!(_k: xs, label(1))
}

//--- the_roots_are_the_types
// [proj-query] [proj-assert] The roots reported are the ones the value's
// type names: a parameter's projection is in the root its type writes,
// which no link reaches here (live: nothing can poison it in this body);
// a field read off a projection into a local is a projection of the same
// root [proj-local].
struct Player canbe Mut { name: Str, hp: Int }

fn param(xs: List<Str>, k: Str in xs) [] -> Int => xs, k {
    //~ proj[xs live]
    proj?(k)
    proj!(k: xs)
    //~ error[proj-assert:mismatch]
    proj!(k: None)
    return size(k)
}

fn field(squad: Mut List<Mut Player>) [] -> Int {
    let p = get(squad, 0) ?: return 0
    let n = p.name
    //~ proj[squad at .name[?] live]
    proj?(n)
    return size(n)
}

fn main() -> None { }
