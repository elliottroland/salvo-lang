// [generic-canbe-proj] [proj-generic-lend] [proj-send] A type parameter
// stands for a projection only where it says `canbe proj`: a projection the
// function would hold (inside a `List<T>`, in its result) needs the opt-in,
// and one passed to a bare kept `x: T` is lent for the call.

//--- the_call_rule
fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn keep_views<T canbe proj>(xs: List<T>) -> Int => xs {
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
    //~ error[generic-canbe-proj:not-opted]
    println(keep(long))
    println(keep_views(long))
    // A list of owned values needs no opt-in.
    println(keep(words))
    // Lent to a bare kept `T`: `T = Str`.
    show(get(words, 0) ?: unreachable!())
    // A `T` only in the result is held too.
    //~ error[generic-canbe-proj:not-opted]
    let _f = first_of(long)
}

//--- the_body_rules
// The body is checked as if `T` may be a projection: it may store a `T`
// where a `T` goes, but not hand it to a generic that does not opt in, nor
// send it to an actor.
fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn wrap<T canbe proj>(x: T) -> Mut List<T> => !x {
    let out = Mut List<T>()
    add(out, x)
    return out
}

fn pass_on<T canbe proj>(xs: List<T>) -> Int => xs {
    //~ error[generic-canbe-proj:not-opted]
    return keep(xs)
}

fn answer<T canbe proj>(out: Reply<T>, x: T) -> None => !out, !x {
    //~ error[proj-send:view]
    send(out, x)
}

// Both opt-ins, one `canbe` joined by `|`, in either order.
fn both<T canbe linear | proj>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn both_again<T canbe proj | linear>(xs: List<T>) -> Int => xs {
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
    let r = waitfor out: Reply<Mut List<proj Str>> { send(out, copy(long)) }
    println(size(r))
}

//--- a_view_struct_needs_the_opt_in
// A view struct, one with roots or `proj` fields, is a projection of what
// it looks into: a generic holding one needs `canbe proj`, as for a bare
// projection.
struct Pair<A, B> {
    first: proj A,
    second: proj B
}

struct Window<T>(d) {
    deque: proj(d) Mut List<T>,
    from: Int
}

fn keep<T>(xs: List<T>) -> Int => xs {
    return 0
}

fn keep_views<T canbe proj>(xs: List<T>) -> Int => xs {
    return 0
}

fn calls(words: List<Str>, cells: Mut List<Int>) -> Int => words, cells: Mut {
    let p = Pair { first: get(words, 0) ?: unreachable!(), second: get(words, 1) ?: unreachable!() }
    let ps = List(p)
    //~ error[generic-canbe-proj:not-opted]
    let a = keep(ps)
    let b = keep_views(ps)
    let w = Window { deque: cells, from: 0 }
    let ws = List(w)
    //~ error[generic-canbe-proj:not-opted]
    let c = keep(ws)
    return a + b + c
}

//--- a_t_met_only_through_implicits_is_held
// A `T` that only an implicit parameter mentions is held too: the body
// could keep or send the `T` that `next()` answers.
fn total<C, It, T>(c: C, ?iter: (c: C) -> Mut It, ?Next<It, T>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn total_views<C, It canbe proj, T canbe proj>(c: C, ?iter: (c: C) -> Mut It, ?Next<It, T>) -> Int => c {
    let it = iter(c)
    let n = 0
    for _x in it { n = n + 1 }
    return n
}

fn calls(words: Mut List<Str>) -> Int => words: Mut {
    let long = filter(words, (w) -> size(w) > 3)
    //~ error[generic-canbe-proj:not-opted]
    let a = total(long)
    // The iterator `?iter` mints over an owned list is a view of it too.
    //~ error[generic-canbe-proj:not-opted]
    let b = total(words)
    return a + b + total_views(long) + total_views(words)
}

//--- a_second_canbe_is_a_parse_error
// Several opt-ins are one `canbe`: a second `canbe` does not parse.
//~ error[syntax-expected:token]
fn both<T canbe linear canbe proj>(xs: List<T>) -> Int => xs {
    return size(xs)
}

//--- a_bare_callback_lends_read_only
// [proj-generic-lend] A callback parameter written as a bare `T` lends its
// argument read-only, whatever `T` is bound to: a `Mut` element or a place.
// A lambda that writes through it needs `f: (x: Mut T)`.
struct Player canbe Mut { hp: Int }

fn each<T canbe proj>(xs: List<T>, f: (x: T) -> None) -> None => xs {
    for x in xs {
        f(x)
    }
}

fn heal(p: Mut Player) -> None => p: Mut {
    p.hp = 9
}

fn calls(squad: Mut List<Mut Player>, lists: Mut List<Mut List<Int>>) -> None => squad: Mut, lists: Mut {
    let hurt = filter(squad, (p) -> p.hp < 3)
    //~ error[proj-generic-lend:writing-callback]
    each(hurt, (p) -> { p.hp = 9 })
    //~ error[proj-generic-lend:writing-callback]
    each(hurt, (p) -> heal(p))
    //~ error[proj-generic-lend:writing-callback]
    each(squad, (p) -> { p.hp = 9 })
    //~ error[proj-generic-lend:writing-callback]
    each(lists, (l) -> { add(l, 2) })
    // Reading is what the position is for.
    each(hurt, (p) -> { let _n = p.hp })
    each(squad, (p) -> { let _n = p.hp })
}

//--- a_mut_callback_writes_at_a_place_and_at_a_mut_element
// [proj-generic-lend] [fn-erased-variance] `f: (x: Mut T)` takes a writing
// lambda where `T` is a place (`Mut T` is that place) and where `T` is a
// `Mut` element type (`Mut T` is `Mut Player`, not `Mut Mut Player`).
struct Player canbe Mut { hp: Int }

fn each_mut<T canbe proj>(xs: Mut List<T>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs {
        f(x)
    }
}

fn calls(squad: Mut List<Mut Player>) -> None => squad: Mut {
    let hurt = filter(squad, (p) -> p.hp < 3)
    each_mut(hurt, (p) -> { p.hp = 9 })
    each_mut(squad, (p) -> { p.hp = p.hp + 1 })
}

//--- an_accumulator_is_not_lent_read_only
// [proj-generic-lend] Only an element a callback is handed is lent
// read-only: `reduce`'s accumulator is the caller's own `init`, so a
// lambda may write a `Mut` one.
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

fn each_mut<T canbe proj>(xs: Mut List<T>, f: (x: Mut T) -> None) -> None => xs: Mut {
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
