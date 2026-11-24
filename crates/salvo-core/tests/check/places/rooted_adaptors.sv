// [proj-struct-rooted-field] Adaptors declaring their sources' roots, the
// iterator's own apart from its elements' (`Filtering<It, T, [E]>(i, e)`):
// a field typed `It(i)`, fn fields over `proj(e) T`, members handed the
// roots per call.

struct Player canbe Mut { name: Str, hp: Int }

// The adaptor binds the source's two roots apart, with or without a
// callback: over a list of positions, the walk's own root is `hurt` and its
// elements' `squad`.
fn roots_kept_apart(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    let hurt = filter(squad, (q) -> q.hp < 5)
    let _s = skipping(iter(hurt), 1)
    //~ type[Mut Skipping<Mut ListIter<proj(squad) Mut Player>(hurt), Mut Player, []>(hurt, squad)]
    type?(_s)
    let f = filtering(iter(hurt), (q) -> q.hp > 1)
    //~ type[Mut Filtering<Mut ListIter<proj(squad) Mut Player>(hurt), Mut Player, []>(hurt, squad)]
    type?(f)
    for p in f {
        //~ type[proj(squad) Mut Player]
        type?(p)
        p.hp = 0
    }
}

// A write through the elements between steps leaves the adaptor standing:
// it holds no root, it is handed them.
fn written_between_steps(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    for p in taking(filtering(iter(squad), (q) -> q.hp < 5), 2) {
        p.hp = 10
    }
    for p in skipping_while(iter(squad), (q) -> q.hp < 5) {
        p.hp = 1
    }
}

// A change to the source's shape inside the loop is still the loop's
// error.
fn shape_changed_in_the_loop(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    //~ error[fate-poison:loop-source]
    for _p in filtering(iter(squad), (q) -> q.hp < 5) {
        add(squad, Mut Player { name: "z", hp: 1 })
    }
}

// [proj-struct-rooted-field] The identity mapping hands out the source's
// places: its result is in a root of its own (`Mapping<…>(i, e, u)`, `f`
// answering `proj(u) U`), handed per step as the elements' is, so a write
// through what it handed out leaves it standing.
fn identity_mapping(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    let m = mapping(iter(squad), (q) -> q)
    //~ type[Mut Mapping<Mut ListIter<Mut Player>(squad), Mut Player, Mut Player, []>(squad, squad, squad)]
    type?(m)
    for p in m {
        //~ type[proj(squad) Mut Player]
        type?(p)
        p.hp = 2
    }
    let hurt = filter(squad, (q) -> q.hp < 5)
    for p in mapping(iter(hurt), (q) -> q) {
        //~ type[proj(squad) Mut Player]
        type?(p)
        p.hp = 3
    }
    for p in filtering(mapping(iter(squad), (q) -> q), (q) -> q.hp > 1) {
        p.hp = 4
    }
}

// [proj-root-slot] A mapping answering a scalar or an owned value binds its
// result's root `None`: its elements are the loop's own.
fn mapping_owned_values(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    let m = mapping(iter(squad), (q) -> q.hp)
    //~ type[Mut Mapping<Mut ListIter<Mut Player>(squad), Mut Player, Int, []>(squad, squad, None)]
    type?(m)
    for _h in m {
        //~ type[Int]
        type?(_h)
    }
    for p in mapping(iter(squad), (q) -> copy(q)) {
        //~ type[Mut Player]
        type?(p)
        p.hp = 5
    }
}

// A change to the source's shape while the identity mapping hands out its
// places is still the loop's error.
fn identity_mapping_shape_changed(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    //~ error[fate-poison:loop-source]
    for _p in mapping(iter(squad), (q) -> q) {
        add(squad, Mut Player { name: "z", hp: 1 })
    }
}

// A program's own adaptor of the same shape.
struct Picking<It canbe linear, T, [E]>(i, e) : Next<self, proj(e) T, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> Emitted (proj(e) T) | Finished
    keep: (x: proj(e) T) [E] -> Bool
}

// A body answers what a fn field over the handed root answered: it is in
// the root the caller hands, not in `t`.
fn next<It canbe linear, T, [E]>(t: Mut Picking<It, T, [E]>(?i, ?e)) [E] -> Emitted (proj(?e) T) | Finished => t: Mut {
    let step = t.step
    let keep = t.keep
    let x = step(t.src)
    //~ type[proj(e) Emitted T | Finished]
    type?(x)
    while x is Emitted {
        if keep(x) {
            return emitted(x)
        }
        x = step(t.src)
    }
    return finished()
}

// A result's struct root slot is bound by a fn-typed parameter's slot, or
// an implicit group's.
fn picking<It canbe linear, T, [E]>(
    it: It(?i),
    keep: (x: proj(?e) T) [E] -> Bool,
    ?Next<It, proj(?e) T, [E]>
) [] -> Mut Picking<It, T, [E]>(?i, ?e) => !it, !keep {
    return Mut Picking<It, T, [E]>(i, e) { src: it, step: copy(next), keep: keep }
}

fn detach<It canbe linear, T, [E]>(it: Picking<It, T, [E]>(?i, ?e)) [] -> It(?i) => !it {
    return it.src
}

// What another adaptor's fn field answered is in that adaptor's roots, not
// the result's, even where its root is named like one of the fn's own
// slots.
fn next_of_the_other<It canbe linear, T, [E]>(a: Mut Picking<It, T, [E]>(?i, ?e), b: Mut Picking<It, T, [E]>(?j, ?f)) [E] -> Emitted (proj(?e) T) | Finished => a: Mut, b: Mut {
    let step = b.step
    let x = step(b.src)
    if x is Emitted {
        //~ error[type-union:no-arm]
        //~ error[proj-readonly-return:not-derived]
        return emitted(x)
    }
    return finished()
}

// Stepped by hand, an adaptor is still a view of its source's shape.
fn stepped_by_hand(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    let f = filtering(iter(squad), (q) -> q.hp < 5)
    let _x = next(f)
    add(squad, Mut Player { name: "z", hp: 1 })
    //~ error[fate-poison:shared-root]
    let _y = next(f)
}

fn own_adaptor(squad: Mut List<Mut Player>) [] -> None => squad: Mut {
    let hurt = filter(squad, (q) -> q.hp < 5)
    let k = picking(iter(hurt), (q) -> q.hp > 1)
    //~ type[Mut Picking<Mut ListIter<proj(squad) Mut Player>(hurt), Mut Player, []>(hurt, squad)]
    type?(k)
    for p in k {
        p.hp = 3
    }
}

// `It(i)` names a declared root of the struct, nothing else.
struct Bad<It>(i) {
    //~ error[qual-depend:no-value-args]
    src: It(j)
}
