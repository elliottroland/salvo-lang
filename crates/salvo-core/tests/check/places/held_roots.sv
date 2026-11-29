// A fn value holds every place its type names and every place it captures,
// a holder of one holds what it holds, and a write to a held root ends the
// holder; reads share [fate-held] [fate-lambda-view] [proj-independent].

//--- a_writing_callback_beside_a_walk_of_its_root
// [fate-held] [proj-independent] An `each_mut` with no slot over its `T`:
// its callback holds `squad` writably beside the walk reading it. std's,
// slotted, hands the callback its root per call.
struct Player canbe Mut { name: Str, hp: Int }

fn my_each_mut<It, T>(it: Mut It, f: (x: Mut T) -> None, ?Next<It, Mut T>) -> None => it: Mut, f {
    for x in it {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 })
    //~ error[proj-independent:shared]
    my_each_mut(iter(squad), (p) -> { p.hp = 2 })
    each_mut(iter(squad), (p) -> { p.hp = 3 })
}

//--- a_rootless_adaptor_holds_its_source
// [fate-held] An adaptor of a program's own that declares no roots keeps fn
// values whose types name `squad`: a write through what it handed out ends
// it before its next step. Reads share, and std's rooted `filtering` is
// handed its roots per step.
struct Player canbe Mut { name: Str, hp: Int }

struct Sifting<It canbe linear, T, [E]> : Next<self, T, [E]> canbe Mut {
    src: It
    step: (s: Mut It) [E] -> Emitted T | Finished
    keep: (x: T) [E] -> Bool
}

fn next<It canbe linear, T, [E]>(t: Mut Sifting<It, T, [E]>) [E] -> Emitted T | Finished => t: Mut {
    let step = t.step
    let keep = t.keep
    let x = step(t.src)
    while x is Emitted {
        if keep(x) {
            return emitted(x)
        }
        x = step(t.src)
    }
    return finished()
}

fn sifting<It canbe linear, T, [E]>(it: It, keep: (x: T) [E] -> Bool, ?Next<It, T, [E]>) [] -> Mut Sifting<It, T, [E]> => !it, !keep {
    return Mut Sifting<It, T, [E]> { src: it, step: copy(next), keep: keep }
}

fn detach<It canbe linear, T, [E]>(it: Sifting<It, T, [E]>) [] -> It => !it {
    return it.src
}

fn writes(squad: Mut List<Mut Player>) -> None => squad: Mut {
    //~ error[fate-poison:loop-source]
    for p in sifting(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
}

fn reads(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let n = 0
    for p in sifting(iter(squad), (q) -> q.hp < 5) {
        n = n + p.hp
    }
    return n
}

fn rooted(squad: Mut List<Mut Player>) -> None => squad: Mut {
    for p in filtering(iter(squad), (q) -> q.hp < 5) {
        p.hp = 10
    }
}

//--- a_kept_callback_holds_the_places_its_type_names
// [fate-held] [proj-query] `keeper` answers the callback it was given, over
// `hurt`'s places in `squad`: the result holds `squad`, so a write to it
// ends the result, and a read beside it shares.
struct Player canbe Mut { name: Str, hp: Int }

fn keeper<T>(xs: List<T>, f: (x: T) -> Bool) -> (y: T) -> Bool => !f {
    return f
}

fn written() -> Bool {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let k = keeper(hurt, (q) -> q.hp < 2)
    //~ proj[squad at ? live]
    proj?(k)
    let h = get(hurt, 0) ?: unreachable!()
    h.hp = 3
    //~ error[fate-poison:shared-root]
    return k(h)
}

fn read() -> Bool {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let k = keeper(hurt, (q) -> q.hp < 2)
    let n = size(squad)
    return k(get(hurt, 0) ?: unreachable!()) && n > 0
}

//--- a_container_holds_what_a_stored_fn_value_holds
// [fate-held] A lambda capturing `xs`, added to a list bound before `xs`:
// the list holds `xs` from the `add` on.
fn main() -> Str {
    let fs = Mut List<() -> Str>()
    let xs = Mut List("a", "b")
    add(fs, () -> copy(get(xs, 0) ?: "none"))
    remove_first(xs)
    let out = ""
    //~ error[fate-poison:shared-root]
    for f in fs {
        out = f()
    }
    return out
}

// A write before the store ends nothing the list holds.
fn written_before() -> Str {
    let xs = Mut List("a", "b")
    let fs = Mut List<() -> Str>()
    remove_first(xs)
    add(fs, () -> copy(get(xs, 0) ?: "none"))
    let out = ""
    for f in fs {
        out = f()
    }
    return out
}

//--- a_struct_holds_what_its_fn_field_captures
// [fate-held] A struct literal storing a capturing lambda, written in place
// or bound first, holds what the lambda captures.
struct Thunk { f: () -> Str }

fn in_place() -> Str {
    let xs = Mut List("a", "b")
    let t = Thunk { f: () -> copy(get(xs, 0) ?: "none") }
    remove_first(xs)
    //~ error[fate-poison:shared-root]
    let f = t.f
    return f()
}

fn bound_first() -> Str {
    let xs = Mut List("a", "b")
    let g = () -> copy(get(xs, 0) ?: "none")
    let t = Thunk { f: g }
    remove_first(xs)
    //~ error[fate-poison:shared-root]
    let f = t.f
    return f()
}

fn read_beside() -> Str {
    let xs = Mut List("a", "b")
    let t = Thunk { f: () -> copy(get(xs, 0) ?: "none") }
    let n = size(xs)
    let f = t.f
    return "${f()}${n}"
}

//--- a_closure_stored_through_a_field_path
// [fate-held] `stash` stores a closure over its consumed `x` into
// `holder.thunks`: `holder` holds `ys`.
struct Player canbe Mut { name: Str, hp: Int }

struct Holder { thunks: Mut List<() -> Str> }

fn to_str(p: Player) -> Str => p {
    return p.name
}

fn stash<T>(x: T, out: Mut List<() -> Str>, ?to_str: (x: T) -> Str) -> None => !x, out: Mut {
    add(out, () -> to_str(x))
}

fn main() -> Str {
    let ys = Mut List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 2 })
    let holder = Holder { thunks: Mut List<() -> Str>() }
    stash(get(ys, 0) ?: unreachable!(), holder.thunks)
    remove_first(ys)
    let out = ""
    //~ error[fate-poison:shared-root]
    for t in holder.thunks {
        out = t()
    }
    return out
}

//--- a_use_holds_what_its_handler_holds
// [fate-held] A `use` holds what its handler's constructor arguments hold,
// and what a member that consumes its argument kept: a member call after a
// write to it is refused.
effect Log {
    fn keep(t: () -> Str) -> None => !t
    fn dump() -> Str
}

handler Keeper() for Log {
    state {
        thunks: Mut List<() -> Str> = Mut List<() -> Str>()
    }

    fn keep(t: () -> Str) -> None => !t {
        add(thunks, t)
    }

    fn dump() -> Str {
        let out = ""
        for t in thunks {
            out = "${out}${t()}"
        }
        return out
    }
}

handler Fixed(f: () -> Str) for Log {
    fn keep(t: () -> Str) -> None => !t {
    }

    fn dump() -> Str {
        return f()
    }
}

fn note<T>(xs: List<T>, ?to_str: (x: T) -> Str) [Log] -> None => !xs {
    keep(() -> to_str(get(xs, 0) ?: return "none"))
}

fn kept_through_a_member() [use] -> Str {
    use Keeper()
    let squad = Mut List("a", "b")
    keep(() -> copy(get(squad, 0) ?: "none"))
    remove_first(squad)
    //~ error[fate-poison:handler]
    return dump()
}

fn built_over() [use] -> Str {
    let xs = Mut List("a", "b")
    use Fixed(() -> copy(get(xs, 0) ?: "none"))
    remove_first(xs)
    //~ error[fate-poison:handler]
    return dump()
}

fn read_only() [use] -> Str {
    let xs = Mut List("a", "b")
    use Fixed(() -> copy(get(xs, 0) ?: "none"))
    let n = size(xs)
    return "${dump()}${n}"
}

fn written_before_the_member() [use] -> Str {
    let squad = Mut List("a", "b")
    use Keeper()
    remove_first(squad)
    keep(() -> copy(get(squad, 0) ?: "none"))
    return dump()
}

// A handler that keeps nothing (Console) holds nothing a call gave it.
fn shown(names: Mut List<Str>) [use] -> None => names: Mut {
    use StdConsole()
    show(names, get(names, 0) ?: "")
    add(names, "z")
    println("x")
}

fn show(xs: List<Str>, label: Str) [Console] -> None => xs {
    println("${size(xs)} ${label}")
}

// A lambda storing into the handler from its body: the `use` holds it from
// where the lambda is made.
fn kept_from_a_lambda() [use] -> Str {
    use Keeper()
    let squad = Mut List("a", "b")
    let s = () -> { keep(() -> copy(get(squad, 0) ?: "none")) }
    s()
    remove_first(squad)
    //~ error[fate-poison:handler]
    return dump()
}

fn kept_through_a_generic() [use] -> Str {
    use Keeper()
    let squad = Mut List("a", "b")
    note(filter(squad, (s) -> s != "x"))
    remove_first(squad)
    //~ error[fate-poison:handler]
    return dump()
}

//--- a_callback_writing_what_another_argument_reads
// [fate-held] [proj-independent] A fn value that writes a root (by its
// type, through a captured handle, a loop over a captured list, a let-bound
// lambda) beside another argument borrowing it shares it. Positions beside
// it (`hurt`) and a copied scalar do not borrow.
struct Player canbe Mut { name: Str, hp: Int }

fn each_with<T, U>(xs: Mut List<Mut T>, f: (x: Mut T) -> None, v: U) -> None {
    for x in xs {
        f(x)
    }
}

fn walk<It>(it: It, f: () -> None) -> None {
    f()
}

struct Calls {
    f: () -> None
}

fn look_with<T, U>(xs: List<T>, f: (x: T) -> Bool, v: U) -> Int {
    let n = 0
    for x in xs {
        if f(x) {
            n = n + 1
        }
    }
    return n
}

fn each_mut_list<T>(list: List<Mut T>, f: (x: Mut T) -> None) -> None => list, f {
    for x in list {
        f(x)
    }
}

fn main() -> None {
    let squad = Mut List(Mut Player { name: "a", hp: 1 }, Mut Player { name: "b", hp: 9 })
    let hurt = filter(squad, (p) -> p.hp < 5)
    let first = get(squad, 0) ?: unreachable!()
    //~ error[proj-independent:shared]
    each_with(hurt, (p) -> { p.hp = 1 }, first)
    // The callback's type names `squad` writably whether or not its body
    // writes.
    //~ error[proj-independent:shared]
    each_with(hurt, (p) -> { let _n = 1 }, first)
    each_with(hurt, (p) -> { p.hp = 2 }, 7)
    let h = get(squad, 1) ?: unreachable!()
    //~ error[proj-independent:shared]
    walk(iter(squad), () -> { h.hp = 3 })
    //~ error[proj-independent:shared]
    walk(iter(squad), () -> { for q in squad { q.hp = 3 } })
    let cb = () -> { h.hp = 4 }
    //~ error[proj-independent:shared]
    walk(iter(squad), cb)
    //~ error[proj-independent:shared]
    walk(iter(squad), () -> { cb() })
    let cb2 = cb
    //~ error[proj-independent:shared]
    walk(iter(squad), cb2)
    let s = Calls { f: () -> { h.hp = 5 } }
    //~ error[proj-independent:shared]
    walk(iter(squad), s.f)
    // A read-only callback writing by capture beside a borrow.
    let _n = look_with(hurt, (q) -> {
        h.hp = 3
        q.hp < 2
    //~ error[proj-independent:shared]
    }, first)
    walk(iter(squad), () -> { let _x = h.hp })
    //~ error[proj-independent:shared]
    each_mut_list(squad, (p) -> { p.hp = size(squad) })
    each_mut_list(squad, (p) -> { p.hp = 5 })
    // std's slotted `each_mut` hands the callback its element, not `squad`.
    //~ error[proj-independent:shared]
    each_mut(iter(squad), (p) -> { p.hp = size(squad) })
    each_mut(iter(squad), (p) -> { p.hp = 6 })
}
