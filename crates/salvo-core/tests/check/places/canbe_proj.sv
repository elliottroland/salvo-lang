// [proj-type-var] [proj-generic-lend] [proj-send] A type parameter binds
// a projection the function holds (inside a `List<T>`, in its result) with
// or without a slot over it, and one passed to a bare kept `x: T` is lent
// for the call. The Rust backend's handling of the unslotted ones is in its
// emit data `types/generic_proj.sv`.

//--- the_call_rule
fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn keep_views<T>(xs: List<T in ?root>) -> Int => xs {
    return 0
}

fn show<T>(x: T, ?to_str: (T) -> Str) [Console] -> None => x {
    println(to_str(x))
}

fn first_of<T>(xs: List<T>) -> T? => xs {
    return None
}

fn calls() [Console] -> None {
    let words = Mut List("a", "bbbb", "cccc")
    let long = filter(words, (w) -> size(w) > 3)
    println(keep(long))
    println(keep_views(long))
    // A list of owned values needs no opt-in.
    println(keep(words))
    // Lent to a bare kept `T`: `T = Str`.
    show(get(words, 0) ?: unreachable!())
    // A `T` only in the result binds it too.
    let _f = first_of(long)
}

//--- the_body_rules
// The body is checked as if `T` may be a projection: it may store a `T`
// where a `T` goes and hand it to any generic, but not send it to an actor.
fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn wrap<T>(x: T in ?root) -> Mut List<T in ?root> => !x {
    let out = Mut List<T in root>()
    add(out, x)
    return out
}

fn pass_on<T>(xs: List<T in ?root>) -> Int => xs {
    return keep(xs)
}

fn answer<T>(out: Reply<T in ?root>, x: T in ?root) -> None => !out, !x {
    //~ error[proj-send:view]
    send(out, x)
}

// Both opt-ins, one `canbe` joined by `|`, in either order.
fn both<T canbe linear>(xs: List<T in ?root>) -> Int => xs {
    return size(xs)
}

fn both_again<T canbe linear>(xs: List<T in ?root>) -> Int => xs {
    return size(xs)
}

fn both_calls() -> Int {
    let words = Mut List("a", "bbbb")
    let long = filter(words, (w) -> size(w) > 3)
    return both(long) + both_again(long)
}

//--- a_view_sent_to_an_actor
// [proj-send] A list of projections copied is still a list of views of the
// sender's values: it cannot be sent.
fn main() [use, spawn] -> None {
    use StdConsole()
    let words = Mut List("apple", "pear")
    let long = filter(words, (w) -> size(w) > 3)
    //~ error[proj-send:view]
    let r = waitfor out: Reply<Mut List<Str in words>> { send(out, copy(long)) }
    println(size(r))
}

//--- a_view_struct_binds_a_type_variable
// A view struct, one with roots or `proj` fields, is a projection of what
// it looks into, and a type variable binds it as it binds a projection.
struct Pair<A, B>(r) {
    first: A in r,
    second: B in r
}

struct Window<T>(d) {
    deque: Mut List<T> in d,
    from: Int
}

fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn keep_views<T>(xs: List<T in ?root>) -> Int => xs {
    return 0
}

fn calls(words: List<Str>, cells: Mut List<Int>) -> Int => words, cells: Mut {
    let p = Pair { first: get(words, 0) ?: unreachable!(), second: get(words, 1) ?: unreachable!() }
    let ps = List(p)
    let a = keep(ps)
    let b = keep_views(ps)
    let w = Window { deque: cells, from: 0 }
    let ws = List(w)
    let c = keep(ws)
    return a + b + c
}

//--- a_t_met_only_through_implicits_binds_a_projection
// A `T` that only an implicit parameter mentions binds a projection, as
// any `T` does.
fn total<C, It, T>(c: C, ?iter: (c: C) -> Mut It(?i), ?Next<It, T>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn total_views<C, It, T>(c: C, ?iter: (c: C) -> Mut It(?i), ?Next<It, T in ?e>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn calls(words: Mut List<Str>) -> Int => words: Mut {
    let long = filter(words, (w) -> size(w) > 3)
    let a = total(long)
    // The iterator `?iter` mints over an owned list is a view of it too.
    let b = total(words)
    return a + b + total_views(long) + total_views(words)
}

//--- a_second_canbe_is_a_parse_error
// Several opt-ins are one `canbe`: a second `canbe` does not parse.
//~ error[syntax-expected:token]
fn both<T canbe linear canbe Mut>(xs: List<T>) -> Int => xs {
    return size(xs)
}

//--- a_bare_callback_gets_its_argument_as_it_is
// [fn-callback-as-is] A callback parameter written as a bare `T` is handed
// what `T` is bound to, as it is: a place (`hurt`'s positions) or a `Mut`
// element, either of which a lambda may write through. `T := Player`, with
// no `Mut`, is read-only there as anywhere.
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T in ?root>, f: (x: T) -> None) -> None => xs {
    for x in xs {
        f(x)
    }
}

fn heal(p: Mut Player) -> None => p: Mut {
    p.hp = 9
}

fn calls(squad: Mut List<Mut Player>, lists: Mut List<Mut List<Int>>, plain: Mut List<Player>) -> None => squad: Mut, lists: Mut, plain: Mut {
    let hurt = filter(squad, (p) -> p.hp < 3)
    each(hurt, (p) -> { p.hp = 9 })
    each(hurt, (p) -> heal(p))
    each(hurt, heal)
    each(squad, (p) -> { p.hp = 9 })
    each(squad, heal)
    each(lists, (l) -> { add(l, 2) })
    each(hurt, (p) -> { let _n = p.hp })
    //~ error[struct-mut:immutable-field-assign]
    each(plain, (p) -> { p.hp = 9 })
}

//--- a_writing_callback_writes_its_root
// [fn-callback-as-is] [fate-poison] A callback over a bare `T` that writes
// through its argument writes what `T` is bound to: the root of the places
// in `hurt`, or the list's own `Mut` elements. A value read from that root
// across the call falls, as across a write through one of its elements; the
// list of positions handed to the call, whose root's shape it keeps, stands;
// a callback that only reads changes nothing.
struct Player canbe Mut { hp: Int }

fn each<T>(xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn peek(xs: List<Mut Player>) -> Player in xs {
    return get(xs, 0) ?: unreachable!()
}

fn bump(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 1
}

fn over_places(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    let hurt = filter(squad, (p) -> p.hp < 5)
    each(hurt, (p) -> { p.hp = 10 })
    //~ error[fate-poison:shared-root]
    return first.hp + size(hurt)
}

fn over_elements(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    each(squad, bump)
    //~ error[fate-poison:shared-root]
    return size(hurt)
}

fn reading(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    each(squad, (p) -> { let _n = p.hp })
    return first.hp
}

// A root the list's annotation names is found by its name.
fn written_root(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    let hurt: Mut List<Mut Player in squad> = filter(squad, (p) -> p.hp < 5)
    each(hurt, (p) -> { p.hp = 10 })
    //~ error[fate-poison:shared-root]
    return first.hp + size(hurt)
}

fn by_call(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    let hurt = filter(squad, (p) -> p.hp < 5)
    each(hurt, (p) -> bump(p))
    //~ error[fate-poison:shared-root]
    return first.hp
}

fn by_name(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    let hurt = filter(squad, (p) -> p.hp < 5)
    each(hurt, bump)
    //~ error[fate-poison:shared-root]
    return first.hp
}

fn nested(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    let hurt = filter(squad, (p) -> p.hp < 5)
    each(hurt, (p) -> {
        let set = (n: Int) -> { p.hp = n }
        set(3)
    })
    //~ error[fate-poison:shared-root]
    return first.hp
}

fn each_apart<T>(xs: List<T in ?root>, f: (x: T) -> None) -> None => xs {
    for x in xs {
        f(x)
    }
}

fn slot_apart(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let first = peek(squad)
    let hurt = filter(squad, (p) -> p.hp < 5)
    each_apart(hurt, (p) -> { p.hp = 10 })
    //~ error[fate-poison:shared-root]
    return first.hp
}

fn each_last<T>(f: (x: T) -> None, xs: List<T>) -> None {
    for x in xs {
        f(x)
    }
}

fn each_beside<T, U>(ys: List<U>, xs: List<T>, f: (x: T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

// The list handed over is the one over `T`, wherever it is in the
// signature; another list of `squad`'s elements falls.
fn handed_last(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 5)
    each_last((p) -> { p.hp = 10 }, hurt)
    return size(hurt)
}

fn beside(squad: Mut List<Mut Player>) -> Int => squad: Mut {
    let views = filter(squad, (p) -> p.hp > 0)
    let hurt = filter(squad, (p) -> p.hp < 5)
    each_beside(views, hurt, (p) -> { p.hp = 10 })
    //~ error[fate-poison:shared-root]
    return size(views) + size(hurt)
}

//--- a_bare_callback_over_a_join_only_reads
// [fn-callback-as-is] [proj-root-slot] Handed `T` as it is, a callback over
// two sources is given a projection into both, which is read, never written
// through: it is no place, for a lambda and for a fn whose parameter writes.
struct Player canbe Mut { hp: Int }

fn both<C, It, T>(a: C, b: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => a, b, f {
    let sum = 0
    for x in a {
        sum = sum + f(x)
    }
    for y in b {
        sum = sum + f(y)
    }
    return sum
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 })
    let other = Mut List(Mut Player { hp: 2 })
    let _r = both(squad, other, (p) -> p.hp)
    let _w = both(squad, other, (p) -> {
        //~ error[proj-handle:several-roots]
        p.hp = 5
        return p.hp
    })
    //~ error[call-resolve:no-overload]
    let _f = both(squad, other, zero_hp)
}

fn zero_hp(p: Mut Player) -> Int => p: Mut {
    p.hp = 0
    return 1
}

//--- a_mut_callback_writes_at_a_place_and_at_a_mut_element
// [proj-generic-lend] [fn-erased-variance] `f: (x: Mut T)` takes a writing
// lambda where `T` is a place (`Mut T` is that place) and where `T` is a
// `Mut` element type (`Mut T` is `Mut Player`, not `Mut Mut Player`).
struct Player canbe Mut { hp: Int }

fn each_mut<T>(xs: Mut List<T in ?root>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs {
        f(x)
    }
}

fn calls(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 3)
    each_mut(hurt, (p) -> { p.hp = 9 })
    each_mut(squad, (p) -> { p.hp = p.hp + 1 })
}

//--- an_accumulator_may_be_written
// [fn-callback-as-is] `reduce`'s accumulator is handed to its callback as it
// is, the caller's own `init`: a lambda may write a `Mut` one.
fn sum_into(xs: List<Int>) -> Int {
    let out = reduce(xs, Mut List<Int>(), (acc, x) -> {
        add(acc, x)
        return acc
    })
    return size(out)
}

//--- mut_t_never_widens_its_binding
// [fn-erased-variance] `Mut T` at a `T` bound to `Mut Player` takes a
// `Mut Player`, not a plain one.
struct Player canbe Mut { hp: Int }

fn both<T>(a: T, b: Mut T) -> None => a, b: Mut {
}

fn calls() -> None {
    let m = Mut Player { hp: 1 }
    let p = Player { hp: 2 }
    //~ error[call-resolve:no-overload]
    both(m, p)
}

//--- a_mut_callback_needs_writable_elements
// [proj-generic-lend] A `(x: Mut T)` callback the callee hands its `T`
// elements to writes them: refused where `T` is bound to a type with no
// `Mut` (a `Mut List<Player>`'s players are not writable in place, the
// container's `Mut` is its shape's), fine at `Mut Player`, at a place, and
// where the container itself says `Mut T`.
struct Player canbe Mut { hp: Int }

fn each_mut<T>(xs: Mut List<T in ?root>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs {
        f(x)
    }
}

fn each_live<T>(xs: List<Mut T>, f: (x: Mut T) -> None) -> None {
    for x in xs {
        f(x)
    }
}

fn apply<T>(x: Mut T, f: (x: Mut T) -> None) -> None => x: Mut {
    f(x)
}

fn main() -> None {
    let plain: Mut List<Player> = Mut List(Player { hp: 1 })
    //~ error[proj-generic-lend:not-writable]
    each_mut(plain, (p) -> { p.hp = 7 })
    let live: Mut List<Mut Player> = Mut List(Mut Player { hp: 1 })
    each_mut(live, (p) -> { p.hp = 7 })
    each_live(live, (p) -> { p.hp = 8 })
    let hurt = filter(live, (p) -> p.hp > 5)
    each_mut(hurt, (p) -> { p.hp = 9 })
    let one = Mut Player { hp: 2 }
    apply(one, (p) -> { p.hp = 3 })
}

//--- canbe_proj_is_no_opt_in
// [proj-type-var] A type variable binds any type, so there is no `canbe
// proj` to write: a signature sharing a place names a root slot instead.
//~ error[proj-type-var:canbe-proj]
fn keep<T canbe proj>(xs: List<T>) -> Int => xs {
    return size(xs)
}

//--- a_projection_type_names_its_root
// [proj-root-slot] Every projection type in a signature names its root: a
// parameter, a struct's root, or a slot `?r` bound at the call.
struct Player canbe Mut { hp: Int }

//~ error[proj-type:rootless]
fn heal(p: Mut Player in _) -> None => p: Mut {
    p.hp = 1
}

//~ error[proj-type:rootless]
fn names(xs: List<Str in _>) -> Int => xs {
    return size(xs)
}

//--- a_root_slot_is_written_only_in_a_signature
// [proj-body-roots] Refused by the syntax, the slot leaves a rootless type
// the checker does not refuse again, a constructor's and a handler state
// initializer's included.
fn main() -> None {
    let xs = List("a")
    //~ error[proj-root-slot:outside-signature]
    let v: Str in ?r = get(xs, 0) ?: ""
    let _n = size(v)
    //~ error[proj-root-slot:outside-signature]
    let _us = Mut List<Str in ?r>()
}

effect Counter {
    fn count() -> Int
}

handler Seen() for Counter {
    state {
        //~ error[proj-root-slot:outside-signature]
        seen = Mut List<Str in ?r>()
    }

    fn count() -> Int {
        return size(seen)
    }
}

//--- a_root_slot_binds_none_or_a_root
// [proj-root-slot] One signature serves an owned list (the slot binds
// `None`) and a list of places (it binds `squad`); `T in None` is `T`.
// [proj-chain] `get(hurt, 0)` collapses to a projection into `squad`, so a
// change to `hurt` leaves it standing, and a change to `squad` does not.
struct Player canbe Mut { hp: Int }

fn total<T>(list: List<T in ?root>, f: (x: T) -> Int) -> Int => list {
    let n = 0
    for x in list {
        n = n + f(x)
    }
    return n
}

fn plain(x: Int in None) -> Int {
    return x
}

fn main() -> None {
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 2 })
    let hurt = filter(squad, (p) -> p.hp < 2)
    let _a = total(hurt, (p) -> p.hp)
    let names = List("a", "bb")
    let _b = total(names, (s) -> size(s)) + plain(1)
    let p = get(hurt, 0) ?: return
    let _gone = remove_first(hurt)
    p.hp = 7
    add(squad, Mut Player { hp: 3 })
    //~ error[fate-poison:shared-root]
    p.hp = 8
}
