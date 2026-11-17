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

// Both opt-ins, each its own `canbe`.
fn both<T canbe linear canbe proj>(xs: List<T>) -> Int => xs {
    return size(xs)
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
