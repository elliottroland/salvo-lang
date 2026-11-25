// [proj-root-none] A struct root that holds no place is an explicit `None`
// root: a literal whose root is given only Copy scalars or owned
// temporaries, a spread of such a value, and what is destructured from one. A field projecting a `None` root holds its value
// owned (`proj(None) T` is `T`), read as a place in the struct.
struct Pair<A, B>(a, b) { first: proj(a) A, second: proj(b) B }
struct Mixed(r) { elem: proj(r) Str | Str }
struct Cursor(s) { str: proj(s) Str, pos: Int }
struct Maybe(r) { v: proj(r) Str? }
struct Holder(r) { elem: proj(r) Str }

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
    let _i = Mixed { elem: label(5) }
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
    //~ type[proj(d) Str]
    type?(d.str)
    let { str: _str } = d
    //~ type[proj(d) Str]
    type?(_str)
    let _e = Cursor { ...d, pos: 3 }
    //~ type[Cursor(None)]
    type?(_e)
    // A branch may yield a local: what it puts in the root is its type's.
    let _b = Holder { elem: if c { s } else { t } }
    //~ type[Holder(s | t)]
    type?(_b)
    // A `None` root holds no place: a value holding one does not fit it.
    //~ error[proj-root-slot:mismatch]
    let _h: Holder(None) = Holder { elem: s }
}
