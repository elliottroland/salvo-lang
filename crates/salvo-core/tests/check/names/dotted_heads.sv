// [fn-dotted-head] A function is declared in a namespace by a dotted head,
// `fn List.pick`, the same declaration the block form `namespace List { fn
// pick }` makes: the name the head spells is the full name a call writes.

fn List.pick(xs: List<Int>, i: Int) -> Int? {
    return None
}

// The namespace is the claim's, beside the std qualifier of its name.
fn Idx.pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return i + 1
}

fn checked(xs: List<Int>, i: Int) [] -> Int? {
    return xs.pick(i)
}

fn precise_bare(xs: List<Int>, i: Idx(xs) Int) [] -> Int {
    return pick(xs, i)
}

fn precise_dot(xs: List<Int>, i: Idx(xs) Int) [] -> Int {
    return xs.pick(i)
}

fn forced(xs: List<Int>, i: Int) [] -> Int? {
    return List.pick(xs, i)
}

fn forced_claim(xs: List<Int>, i: Idx(xs) Int) [] -> Int {
    return Idx.pick(xs, i)
}

// Either nesting order, written in the head.
struct Pt {
    x: Int
}

fn Pt.Idx.at(p: Pt, i: Idx(p) Int) -> Int {
    return i + 1
}

fn type_outside(p: Pt, i: Idx(p) Int) [] -> Int {
    return Pt.Idx.at(p, i)
}

struct Pt2 {
    x: Int
}

fn Idx.Pt2.at(p: Pt2, i: Idx(p) Int) -> Int {
    return i + 1
}

fn claim_outside(p: Pt2, i: Idx(p) Int) [] -> Int {
    return Idx.Pt2.at(p, i)
}

fn short_tail(p: Pt2, i: Idx(p) Int) [] -> Int {
    return Pt2.at(p, i)
}

// A dotted head inside a namespace block is relative to the block: `Inner` is
// read in `Outer` first.
namespace Outer {
    struct Inner {
        n: Int
    }

    fn Inner.make(n: Int) -> Int {
        return n
    }
}

fn composed(n: Int) [] -> Int {
    return Outer.Inner.make(n)
}

// A head with parameters, written as any function.
struct Box {
    n: Int
}

fn Box.wrap(value: Int) -> Int {
    return value
}

fn wrapped() [] -> Int {
    return Box.wrap(3)
}

//--- a dotted head never names a namespace block
namespace Mixed {
    fn one(n: Int) -> Int {
        return n
    }
}

//~ error[fn-dotted-head:namespace-block]
fn Mixed.two(n: Int) -> Int {
    return n + 2
}

//--- a head whose first segment names nothing is refused
//~ error[fn-dotted-head:unresolved]
fn Nothing.f(n: Int) -> Int {
    return n
}

//--- a dotted head is not for a body
struct Holder {
    //~ error[fn-dotted-head:in-body]
    fn Inner.make(n: Int) -> Int {
        return n
    }
}

//--- an effect member takes a plain name
effect Counter {
    //~ error[fn-dotted-head:in-body]
    fn Net.bump(n: Int) -> Int
}

//--- a handler method may be written in its effect's namespace
effect Closer {
    fn close(n: Int) -> Int
}

handler Shut() for Closer {
    fn Closer.close(n: Int) -> Int {
        return n
    }
}

//--- an iter fn takes a dotted head
struct Countdown {
    from: Int
}

iter fn Countdown.iter(c: Countdown) -> Int {
    state CountdownIter {
        at: Int = c.from
    }
    if at <= 0 {
        return None
    }
    at = at - 1
    return at
}

fn total(c: Countdown) [] -> Int {
    for _i in Countdown.iter(c) {
    }
    return 0
}
