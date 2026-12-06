// [union-refusal] [op-safe-nav] [op-elvis-last] What a `?.` gives when its
// link takes the kept arms whole: the link's result joined with `None`, the
// last arm passed through. A link with only a function per arm is refused
// (`elvis/nav_arms.sv`).

namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

struct A { x: Int }
struct B { x: Str }

fn label(n: Int) [] -> Str {
    return "n${n}"
}

fn size(v: A | B) [] -> Int {
    return 0
}

fn name(v: A | B) [] -> Str | Int {
    return 1
}

fn show(j: Json) [] -> Str {
    return "json"
}

fn h(v: A | B, n: Int?) [] -> Str {
    return "h"
}

fn results(ab: A | B | None) [] -> None {
    let _w = ab?.size()
    //~ type[Int?]
    type?(_w)
    let _n = ab?.name()
    //~ type[Int | Str | None]
    type?(_n)
}

// [union-set] Without `None` the subject is a set, whose arms keep no written
// order: the link is refused.
fn no_none(s: A | B | Str) [] -> None {
    //~ error[union-set:pick-not-yet]
    let _r = s?.size()
}

// A chain's second link keeps the first's result but its last arm.
fn chains(ab: A | B | None) [] -> None {
    let _u = ab?.size()?.label()
    //~ type[Str?]
    type?(_u)
}

// A link inside another's arguments is a whole-union call of its own.
fn nested(ab: A | B | None, cd: A | B | None) [] -> None {
    let _n = ab?.h(cd?.size())
    //~ type[Str?]
    type?(_n)
}

// A named union in an optional: the kept arms are its arms, one function
// for the whole.
fn json(j: Json?) [] -> None {
    let _d = j?.show()
    //~ type[Str?]
    type?(_d)
}

type StrOrInt = Str | Int
type AnyABStr = A | B | Str
