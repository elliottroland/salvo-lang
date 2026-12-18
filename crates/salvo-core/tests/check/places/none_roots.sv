// [proj-root-none] A struct root that holds no place is an explicit `None`
// root: a literal whose root is given only Copy scalars or owned
// temporaries, a spread of such a value, and what is destructured from one. A field projecting a `None` root holds its value
// owned (`T in None` is `T`), read as a place in the struct.
struct Pair<A, B>(a, b) { first: A in a, second: B in b }
type Text(l) = View (Str in l) | Owned Str
struct Mixed(r) { elem: Text(r) }
struct Cursor(s) { str: Str in s, pos: Int }
struct Maybe(r) { v: (Str in r)? }
struct Holder(r) { elem: Str in r }

fn label(n: Int) -> Str {
    return "#${n}"
}

fn keep(xs: List<Str>) -> Pair<Str, Int>(xs, None) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: 3 }
}

fn main() -> None {
    let x = 1
    let y = 2
    let _p = Pair { first: x, second: y }
    //~ type[Pair<Int, Int>(None, None)]
    type?(_p)
    let _i = Mixed { elem: Owned label(5) }
    //~ type[Mixed(None)]
    type?(_i)
    let _n = Maybe { v: None }
    //~ type[Maybe(None)]
    type?(_n)
    let xs = List("a", "b")
    let _k = keep(xs)
    //~ type[Pair<Str, Int>(xs, None)]
    type?(_k)
    //~ type[Int]
    type?(_k.second)
    let _s: Pair<Str, Int>(xs, None) = Pair { first: get(xs, 1) ?: unreachable!(), second: 4 }
    //~ type[Pair<Str, Int>(xs, None)]
    type?(_s)
}

fn spreads(c: Bool) -> None {
    let s = "abc"
    let t = "def"
    let d = Cursor { str: "lit", pos: 0 }
    //~ type[Cursor(None)]
    type?(d)
    //~ type[Str in d]
    type?(d.str)
    let { str: _str } = d
    //~ type[Str in d]
    type?(_str)
    let _e = Cursor { ...d, pos: 3 }
    //~ type[Cursor(None)]
    type?(_e)
    // A branch may yield a local: what it puts in the root is its type's.
    let _b = Holder { elem: if c { s } else { t } }
    //~ type[Holder(s | t)]
    type?(_b)
    // Each tail puts its place in the root, an owned temporary none, and a
    // block's tail is its value's.
    let _b2 = Holder { elem: if c { s } else { label(1) } }
    //~ type[Holder(s)]
    type?(_b2)
    let _b3 = Holder { elem: { if c { s } else { t } } }
    //~ type[Holder(s | t)]
    type?(_b3)
    // A field destructured out of a value whose root is `None` is a place
    // in that value, as the field's read is.
    let e = Cursor { str: "lit", pos: 0 }
    let f = Cursor { str: "lat", pos: 1 }
    let { str: _x, pos: _ } = if c { e } else { f }
    //~ type[Str in (e | f)]
    type?(_x)
    // A tail that never yields puts nothing in the root.
    let _b4 = Holder { elem: if c { s } else { unreachable!() } }
    //~ type[Holder(s)]
    type?(_b4)
    // Out of a projection, the field is in what the projection is in, as
    // its read is.
    let cs = List(e, f)
    for g in cs {
        //~ type[Str in cs]
        type?(g.str)
        let { str: _y, pos: _ } = g
        //~ type[Str in cs]
        type?(_y)
    }
    // A `None` root holds no place: a value holding one does not fit it.
    //~ error[proj-root-slot:mismatch]
    let _h: Holder(None) = Holder { elem: s }
}
