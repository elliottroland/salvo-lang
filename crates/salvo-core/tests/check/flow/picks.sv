// [op-elvis-last] [op-elvis] [op-safe-nav] [expr-safe-pipe] [when-lowered]
// What `?:`, `?.` and `?>` keep, step by step: every arm of the subject but
// the last, the last being `None` wherever it is written and the written
// last arm otherwise.

type Json = Num Int | Text Str | Null

struct A { x: Int }
struct B { x: Int }

fn both(v: A | B) [] -> Int {
    return when v {
        is A v_a { v_a.x }
        is B v_b { v_b.x + 1 }
    }
}

fn label(n: Int) [] -> Str {
    return "n${n}"
}

// `?:` over the two-arm shapes: a `T?` keeps `T`, an `Ok A | Err E` keeps
// `Ok A`.
fn pick_two(o: Int?, r: Result<Int, Str>) [] -> None {
    let _a = o ?: 0
    //~ type[Int]
    type?(_a)
    let _b = r ?: return
    //~ type[Int]
    type?(_b)
}

// `?:` over three arms, with and without `None`, and with `None` written
// first.
fn pick_three(t: Int | Str | None, u: Int | Str | Bool, n: None | Int | Str) [] -> None {
    let _c = t ?: 0
    //~ type[Int | Str]
    type?(_c)
    // [arm-marked] Without `None` the subject is a set of a union that marks no arm: refused.
    //~ error[arm-marked:none]
    let _d = u ?: "no"
    let _e = n ?: 1
    //~ type[Int | Str]
    type?(_e)
}

// A named union in an optional keeps every arm of the named union.
fn pick_json(j: Json?) [] -> None {
    let _f = j ?: Null
    //~ type[Json.Num | Json.Text | Json.Null]
    type?(_f)
}

// `_` in a `?:` right side is the last arm, tag and all; the kept side is the payload, so
// the two join where the annotation says.
fn placeholder(r: Result<Int, Str>) [] -> None {
    let _h: Result<Int, Str> = r ?: _
    //~ type[Result<Int, Str>]
    type?(_h)
}

// A leaving right side narrows the subject below to the kept arms.
fn narrowing_after(ab: A | B | None, u: Int | Str | Bool) [] -> None {
    let _m = ab ?: return
    //~ type[Option.Some AnyABStr.(A | B)]
    type?(ab)
    //~ error[arm-marked:none]
    let _k = u ?: return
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
    //~ error[arm-marked:none]
    let _w = s?.both()
}

// `?>` binds `_` to the kept arms and replaces them with the result.
fn safe_pipe(o: Int?, ab: A | B | None, s: A | B | Str) [] -> None {
    let _p = o ?> label(_)
    //~ type[Str?]
    type?(_p)
    let _q = ab ?> both(_)
    //~ type[Int?]
    type?(_q)
    //~ error[arm-marked:none]
    let _w = s ?> both(_)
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
