// [op-elvis-last] [op-elvis] [op-safe-nav] [expr-safe-pipe] [when-lowered]
// What `?:`, `?.` and `?>` keep, step by step: every arm of the subject but
// the last, the last being `None` wherever it is written and the written
// last arm otherwise.

namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

struct A { x: Int }
struct B { x: Int }

fn both(v: A | B) [] -> Int {
    return when v {
        is A { v.x }
        is B { v.x + 1 }
    }
}

fn label(n: Int) [] -> Str {
    return "n${n}"
}

// `?:` over the two-arm shapes: a `T?` keeps `T`, an `Ok A | Err E` keeps
// `Ok A`.
fn pick_two(o: Int?, r: Ok Int | Err Str) [] -> None {
    let _a = o ?: 0
    //~ type[Int]
    type?(_a)
    let _b = r ?: return
    //~ type[Ok Int]
    type?(_b)
}

// `?:` over three arms, with and without `None`, and with `None` written
// first.
fn pick_three(t: Int | Str | None, u: Int | Str | Bool, n: None | Int | Str) [] -> None {
    let _c = t ?: 0
    //~ type[Int | Str]
    type?(_c)
    let _d = u ?: "no"
    //~ type[Int | Str]
    type?(_d)
    let _e = n ?: 1
    //~ type[Int | Str]
    type?(_e)
}

// A named union in an optional keeps every arm of the named union.
fn pick_json(j: Json?) [] -> None {
    let _f = j ?: Json.Null {}
    //~ type[Json.Num | Json.Text | Json.Null]
    type?(_f)
}

// `_` in a `?:` right side is the last arm.
fn placeholder(u: Int | Str | Bool, r: Ok Int | Err Str) [] -> None {
    let _g = u ?: _
    //~ type[Int | Str | Bool]
    type?(_g)
    let _h = r ?: _
    //~ type[Ok Int | Err Str]
    type?(_h)
}

// A leaving right side narrows the subject below to the kept arms.
fn narrowing_after(ab: A | B | None, u: Int | Str | Bool) [] -> None {
    let _m = ab ?: return
    //~ type[A | B]
    type?(ab)
    let _k = u ?: return
    //~ type[Int | Str]
    type?(u)
}

// `?.` applies the link to the kept arms as one value and passes the last
// arm through.
fn safe_nav(o: Int?, ab: A | B | None, s: A | B | Str) [] -> None {
    let _p = o?.label()
    //~ type[Str?]
    type?(_p)
    let _q = ab?.both()
    //~ type[Int?]
    type?(_q)
    let _w = s?.both()
    //~ type[Int | Str]
    type?(_w)
}

// `?>` binds `_` to the kept arms and replaces them with the result.
fn safe_pipe(o: Int?, ab: A | B | None, s: A | B | Str) [] -> None {
    let _p = o ?> label(_)
    //~ type[Str?]
    type?(_p)
    let _q = ab ?> both(_)
    //~ type[Int?]
    type?(_q)
    let _w = s ?> both(_)
    //~ type[Int | Str]
    type?(_w)
}

// A link on several kept arms that resolves on their union keeps its
// refusal's id; a field every kept struct declares is no field of the union
// ([union-refusal], `elvis/nav_arms.sv`).
fn several_arms(ab: A | B | None) [] -> None {
    //~ error[struct-field-resolve:not-a-struct]
    let _x = ab?.x
    //~ error[struct-field-resolve:not-a-struct]
    let _z = ab?.y
    //~ error[call-resolve:no-overload]
    let _y = ab?.label()
}

// The kept arms of a named union in an optional are that union, so a call
// link takes a fn over it.
fn describe(j: Json) [] -> Str {
    return when j {
        is Json.Num { "num" }
        is Json.Text { "text" }
        is Json.Null { "null" }
    }
}

fn named_union_link(j: Json?) [] -> None {
    let _d = j?.describe()
    //~ type[Str?]
    type?(_d)
}

type AnyIntStrBool = Int | Str | Bool
type AnyABStr = A | B | Str
