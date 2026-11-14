// [op-safe-nav-arms] [op-safe-nav] [op-elvis-last] What a `?.` gives when its
// link is dispatched arm by arm: the join of the arms' results, in kept-arm
// order, with the last arm passed through.

namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

struct A { x: Int }
struct B { x: Str }

fn f(a: A) [] -> Int {
    return a.x
}

fn f(b: B) [] -> Str {
    return b.x.copy()
}

fn same(a: A) [] -> Int {
    return 1
}

fn same(b: B) [] -> Int {
    return 2
}

fn g(n: Int) [] -> Int {
    return n
}

fn g(s: Str) [] -> Bool {
    return s.size() > 0
}

fn label(n: Int) [] -> Str {
    return "n${n}"
}

// A union-wide callee is preferred over the per-arm ones: unchanged
// behaviour wins.
fn size(v: A | B) [] -> Int {
    return 0
}

fn size(a: A) [] -> Str {
    return "a"
}

fn size(b: B) [] -> Str {
    return "b"
}

fn show(n: Json.Num) [] -> Str {
    return "num"
}

fn show(t: Json.Text) [] -> Str {
    return "text"
}

fn show(z: Json.Null) [] -> Str {
    return "null"
}

// Per-arm results join in kept-arm order; equal results are one arm.
fn results(ab: A | B | None) [] -> None {
    let _r = ab?.f()
    //~ type[Int | Str | None]
    type?(_r)
    let _s = ab?.same()
    //~ type[Int?]
    type?(_s)
    let _w = ab?.size()
    //~ type[Int?]
    type?(_w)
}

// A field every kept struct declares is read on each, whatever its types.
fn fields(ab: A | B | None) [] -> None {
    let _x = ab?.x
    //~ type[Int | Str | None]
    type?(_x)
}

// Without `None` the last written arm passes through, and a result equal to
// it is not added again.
fn no_none(s: A | B | Str) [] -> None {
    let _r = s?.f()
    //~ type[Int | Str]
    type?(_r)
}

// A chain's second link keeps the first's result but its last arm.
fn chains(ab: A | B | None) [] -> None {
    let _t = ab?.f()?.g()
    //~ type[Int | Bool | None]
    type?(_t)
    let _u = ab?.same()?.label()
    //~ type[Str?]
    type?(_u)
}

fn h(a: A, v: Int | Str | None) [] -> Int {
    return a.x
}

fn h(b: B, v: Int | Str | None) [] -> Str {
    return b.x.copy()
}

// A dispatched link inside another's arguments has copies of its own under
// each of the outer link's arms.
fn nested(ab: A | B | None, cd: A | B | None) [] -> None {
    let _n = ab?.h(cd?.f())
    //~ type[Int | Str | None]
    type?(_n)
}

// A named union in an optional: the kept arms are its arms, one overload
// each.
fn json(j: Json?) [] -> None {
    let _d = j?.show()
    //~ type[Str?]
    type?(_d)
}
