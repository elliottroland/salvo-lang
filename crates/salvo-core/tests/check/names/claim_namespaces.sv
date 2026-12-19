// [ns-claim] A claim-refined overload lives in the namespace of its claim: the
// checked `List.pick` and the precise `Idx.pick` share a base name, a bare or
// dot call ranks across both and the index argument's claim decides, and the
// full name forces one. A qualifier is the namespace of its name, so its
// functions are dotted heads, and the type and claim namespaces nest either way.

namespace List {
    fn pick(xs: List<Int>, i: Int) -> Int? {
        return None
    }
}

namespace Idx {
    fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
        return i + 1
    }
}

// [ns-claim] The index is a plain `Int`: the checked fn answers.
fn checked(xs: List<Int>, i: Int) [] -> Int? {
    return xs.pick(i)
}

// [ns-claim] The index carries the claim: the precise fn is the more
// specific, as a bare call and as a dot call.
fn precise_bare(xs: List<Int>, i: Idx(xs) Int) [] -> Int {
    return pick(xs, i)
}

fn precise_dot(xs: List<Int>, i: Idx(xs) Int) [] -> Int {
    return xs.pick(i)
}

// [ns-claim] The full name forces one.
fn forced(xs: List<Int>, i: Int) [] -> Int? {
    return List.pick(xs, i)
}

// [ns-claim] A namespace beside the std qualifier of its name, and one beside
// a qualifier of this module.
struct Pt {
    x: Int
}

namespace NonEmpty {
    fn head(xs: NonEmpty List<Int>) -> Int {
        return 0
    }
}

fn nonempty_head(xs: NonEmpty List<Int>) [] -> Int {
    return NonEmpty.head(xs)
}

qualifier Even for Int {
    fn qualifies(n: Int) -> Bool {
        return n % 2 == 0
    }
}

fn Even.half(n: Int) -> Int {
    return n / 2
}

fn halved(n: Int) [] -> Int {
    return Even.half(n)
}

// [ns-claim] The type outside, the claim inside: `Pt.Idx.at`.
fn Pt.Idx.at(p: Pt, i: Idx(p) Int) -> Int {
    return i + 1
}

fn type_outside(p: Pt, i: Idx(p) Int) [] -> Int {
    return Pt.Idx.at(p, i)
}

// [ns-claim] The claim outside, the type inside: `Idx.Pt2.at`. Either order
// declares and calls; the short tail reaches it too.
struct Pt2 {
    x: Int
}

namespace Idx {
    namespace Pt2 {
        fn at(p: Pt2, i: Idx(p) Int) -> Int {
            return i + 1
        }
    }
}

fn claim_outside(p: Pt2, i: Idx(p) Int) [] -> Int {
    return Idx.Pt2.at(p, i)
}

fn short_tail(p: Pt2, i: Idx(p) Int) [] -> Int {
    return Pt2.at(p, i)
}

//--- a qualifier body and a dotted head of its name are one namespace
qualifier Odd for Int {
    fn qualifies(n: Int) -> Bool {
        return n % 2 == 1
    }

    fn twice(n: Int) -> Int {
        return n * 2
    }
}

//~ error[ns-claim:body-and-namespace]
fn Odd.twice(n: Int) -> Int {
    return n * 3
}

fn Odd.thrice(n: Int) -> Int {
    return n * 3
}

fn use_thrice(n: Int) [] -> Int {
    return Odd.thrice(n)
}

//--- a block of a qualifier's name is a second namespace of it
//~ error[name-kind:block]
qualifier Even2 for Int {
    fn qualifies(n: Int) -> Bool {
        return n % 2 == 0
    }
}

namespace Even2 {
    fn half(n: Int) -> Int {
        return n / 2
    }
}
