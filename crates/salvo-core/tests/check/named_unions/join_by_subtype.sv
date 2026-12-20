// [type-union-join] Values that meet one type join by the subtype order: arm subsets of one union to
// the smallest subset holding both, each type argument the join of theirs (`Never` the bottom), a
// payload to the larger of two payloads one of which holds the other; the same join for a type
// variable bound by several arguments, `if`/`when` branches, `?:` and a list's elements.

//--- arm_subsets_join_to_their_union
type V = Good Int | Bad Str | Ugly

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn pick3<T>(a: T, b: T, c: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    let _p = pick(Ok 1, Err "x", c)
    type!(_p: Result<Int, Str>)
    let _q = pick(Err "x", Ok 1, c)
    type!(_q: Result<Int, Str>)
    let _r = if c { Ok 1 } else { Err "x" }
    type!(_r: Result<Int, Str>)
    let _l = List(Ok 1, Err "x")
    type!(_l: NonEmpty List<Result<Int, Str>>)
    let g: V.Good = Good 1
    let b: V.Bad = Bad "x"
    let u: V.Ugly = Ugly
    let _gb = pick(g, b, c)
    type!(_gb: V.(Good | Bad))
    let _bg = if c { b } else { g }
    type!(_bg: V.(Good | Bad))
    let w: V = g
    let _gw = pick(g, w, c)
    type!(_gw: V)
    let _wg = pick(w, g, c)
    type!(_wg: V)
    let _t1 = pick3(u, b, g, c)
    type!(_t1: V)
    let _t2 = pick3(g, u, b, c)
    type!(_t2: V)
    let _t3 = pick3(Ok 1, Err "x", Ok 2, c)
    type!(_t3: Result<Int, Str>)
    let _t4 = pick3(Err "x", Ok 1, Err "y", c)
    type!(_t4: Result<Int, Str>)
    let _tags = pick(Good 1, Bad "x", c)
    type!(_tags: V.(Good | Bad))
    let o = ok_or(c)
    let _elvis = o ?: Err "x"
    type!(_elvis: Result<Int, Str>)
    let r = pick(Ok 1, Err "x", c)
    let _w = when r {
        is Ok k { Ok k }
        is Err { Err 3 }
    }
    type!(_w: Result<Int, Int>)
}

fn ok_or(c: Bool) -> Result<Int, Never>.Ok? {
    return if c { Ok 1 } else { None }
}

//--- payloads_join_to_the_larger
type E = Empty | Bad { pos: Int }

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn res(s: Str) -> Result<Int, E> {
    return Ok(s.size())
}

fn main() -> None {
    let c = true
    let e: E = Empty
    let _ee = if c { Empty } else { e }
    type!(_ee: E)
    let _r = if c { Err(Empty) } else { res("a") }
    type!(_r: Result<Int, E>)
    let _p = pick(res("a"), Err(Empty), c)
    type!(_p: Result<Int, E>)
    let _two = if c { Err(Empty) } else { Err(Bad { pos: 1 }) }
    type!(_two: Result<Never, E>.Err)
    let _picked = pick(Err(Empty), Err(Bad { pos: 1 }), c)
    type!(_picked: Result<Never, E>.Err)
    let _l = List(Err(Empty), Ok 2, Err(Bad { pos: 3 }))
    type!(_l: NonEmpty List<Result<Int, E>>)
}

//--- an_expected_type_checks_each_branch
import std/throw/

type E = Empty | Bad { pos: Int }

fn inner(s: Str) [Throw<E>] -> Int {
    return s.size()
}

fn res(s: Str) -> Result<Int, E> {
    return Ok(s.size())
}

fn main() -> None {
    let s = "abc"
    let _a: Result<Int, E> = if s.size() == 0 { Err(Empty) } else { try { inner(s) } }
    let _b: Result<Int, E> = if s.size() == 0 { res(s) } else { Err(Empty) }
    let _c = if s.size() == 0 { Err(Empty) } else { try { inner(s) } }
    type!(_c: Result<Int, E>)
}

//--- no_common_supertype_stays_refused
type V = Good Int | Bad Str
type W = Good2 Int | Bad2 Str

fn pick<T>(a: T, b: T, first: Bool) -> T {
    return if first { a } else { b }
}

fn main() -> None {
    let c = true
    //~ error[call-resolve:no-overload]
    let _p = pick(Ok 1, Ok "s", c)
    //~ error[type-union:tag-payload-conflict]
    let _i = if c { Ok 1 } else { Ok "s" }
    //~ error[ctor-sugar:no-fit]
    let _l = List(Ok 1, Ok "s")
    let v: V.Good = Good 1
    let w: W.Bad2 = Bad2 "x"
    //~ error[call-resolve:no-overload]
    let _vw = pick(v, w, c)
    //~ error[union-join:none]
    let _iw = if c { v } else { w }
}

//--- a_local_still_never_widens
fn main() -> None {
    let e = Err "a"
    //~ error[var-no-widen:open-arm]
    e = Ok 3
    let _f = e
}

//--- rows_and_multi_arm_payloads
type E = Empty | Bad { pos: Int }
type A = A1 Int
type B = B1 Int
type C = C1 Int

fn res(s: Str) -> Result<Int, E> {
    return Ok(s.size())
}

fn ra(c: Bool) -> Result<Int, A> {
    return Ok 1
}

fn rb(c: Bool) -> Result<Int, B> {
    return Ok 2
}

fn rc(c: Bool) -> Result<Int, C> {
    return Err(C1 3)
}

fn str_res(c: Bool) -> Result<Int, Str> {
    return Ok 4
}

fn which<T>(a: T, b: T) -> Str {
    return "generic"
}

fn Result.which(a: Result<Int, Str>, b: Result<Int, Str>) -> Str {
    return "concrete"
}

fn main() -> None {
    let c = true
    let x: Result<Int, E.Empty> = Err(Empty)
    let _j = if c { x } else { res("a") }
    type!(_j: Result<Int, E>)
    let _r3 = if c { ra(c) } elif c { rb(c) } else { rc(c) }
    type!(_r3: Result<Int, A | B | C>)
    let _r4 = if c { rc(c) } elif c { ra(c) } else { rb(c) }
    type!(_r4: Result<Int, A | B | C>)
    let _w = which(Ok 1, Err "x")
    //~ error[type-union:tag-payload-conflict]
    let _m: Result<Int, E> = if c { Err(Empty) } else { str_res(c) }
}
