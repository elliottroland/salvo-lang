// [proj-first-write] A type written in a body without its roots (a local's
// annotation, a constructor's type argument) takes them from the local's
// first write, as an inferred local takes them from its initializer; a
// later write into another root is refused, saying which annotation takes
// both.
struct Cell canbe Mut { v: Int }

struct Window<T>(d) {
    cells: proj(d) Mut List<T>,
    from: Int
}

fn window<T>(cells: Mut List<T>, from: Int) -> Window<T>(cells) {
    return Window { cells: cells, from: from }
}

fn main(c: Bool) -> None {
    let xs = List("a", "b")
    let ys = List("c")
    let us = Mut List<proj Str>()
    add(us, get(xs, 0) ?: unreachable!())
    //~ type[Mut NonEmpty List<proj(xs) Str>]
    type?(us)
    //~ error[var-no-widen:roots]
    add(us, get(ys, 0) ?: unreachable!())
    let vs: Mut List<proj Str> = Mut List()
    add(vs, get(xs, 1) ?: unreachable!())
    //~ type[Mut NonEmpty List<proj(xs) Str>]
    type?(vs)
    let its = Mut List<Mut ListIter<Str>>()
    add(its, iter(xs))
    //~ type[Mut NonEmpty List<Mut ListIter<Str>(xs)>]
    type?(its)
    let both: Mut List<proj(xs | ys) Str> = Mut List()
    add(both, get(xs, 0) ?: unreachable!())
    add(both, get(ys, 0) ?: unreachable!())
    let cells = Mut List(Mut Cell { v: 1 })
    let ws = Mut List<Window<Mut Cell>>()
    add(ws, window(cells, 0))
    //~ type[Mut NonEmpty List<Window<Mut Cell>(cells)>]
    type?(ws)
    // A write that binds nothing at the local leaves its roots open.
    let os = Mut List<proj Str>()
    // What is found in it before then is in it.
    let _f = remove_first(os)
    //~ type[proj(os) Str?]
    type?(_f)
    add(os, get(ys, 0) ?: unreachable!())
    //~ type[Mut NonEmpty List<proj(ys) Str>]
    type?(os)
    // The first write fixes the roots on every path after it.
    let bs = Mut List<proj Str>()
    if c {
        add(bs, get(xs, 0) ?: unreachable!())
    } else {
        //~ error[var-no-widen:roots]
        add(bs, get(ys, 0) ?: unreachable!())
    }
    //~ type[Mut List<proj(xs) Str>]
    type?(bs)
    let ls = Mut List<proj Str>()
    for x in xs {
        add(ls, get(ys, 0) ?: unreachable!())
        //~ error[var-no-widen:roots]
        add(ls, x)
    }
    let ls2 = Mut List<proj Str>()
    for x in xs {
        add(ls2, x)
    }
    //~ error[var-no-widen:roots]
    add(ls2, get(ys, 0) ?: unreachable!())
    let is2 = Mut List<proj Str>()
    if c {
        add(is2, get(xs, 0) ?: unreachable!())
    }
    //~ error[var-no-widen:roots]
    add(is2, get(ys, 0) ?: unreachable!())
}

// An annotation leaving its roots off takes them from its initializer,
// where that says them: the initializer is its first write.
fn annotated() -> None {
    let base = List(1, 2)
    let other = List(3)
    let p: Mut ListIter<Int>? = iter(base)
    //~ type[Mut ListIter<Int>(base)?]
    type?(p)
    //~ error[var-no-widen:roots]
    p = iter(other)
    if p is Mut ListIter<Int> {
        //~ type[Mut ListIter<Int>(base)]
        type?(p)
        let _n = next(p)
    }
    // Written roots are kept; only the unsaid ones are the initializer's.
    let xs = List("a")
    let ys = List("b")
    let zs = List("c")
    let _t: (proj(xs | ys) Str, proj Str) = (get(xs, 0) ?: unreachable!(), get(zs, 0) ?: unreachable!())
    //~ type[(proj(xs | ys) Str, proj(zs) Str)]
    type?(_t)
    let _o: (proj Str)? = get(xs, 0)
    //~ type[(proj(xs) Str)?]
    type?(_o)
    let _y = size(ys)
}

// A call given nothing assigned to a local holds nothing of its own: it is
// in the roots the local's type says.
fn reassigned(ws: List<Str>) -> None => ws {
    let b = filter(ws, (s) -> size(s) > 0)
    b = Mut List()
    //~ type[Mut List<proj(ws) Str>]
    type?(b)
    let _n = size(b)
}

// What is found in an open local is ended by its first write.
fn found_before(ys: List<Str>) -> None => ys {
    let os = Mut List<proj Str>()
    let f = remove_first(os)
    add(os, get(ys, 0) ?: unreachable!())
    //~ error[fate-poison:shared-root]
    let _g = f
}

// Only a call that finds nothing elsewhere: a value a fn value gives is not
// taken to be in the open local.
fn pick_or<T>(xs: Mut List<T>, f: () -> T) -> T => xs, f {
    return remove_first(xs) ?: f()
}

// What such a call answers is in the roots its type says: a change there
// reaches it.
fn found_elsewhere_changed() -> None {
    let ys = Mut List("a")
    let os = Mut List<proj Str>()
    let r = pick_or(os, () -> get(ys, 0) ?: unreachable!())
    add(ys, "b")
    //~ error[fate-poison:shared-root]
    let _q = r
}

fn found_elsewhere(ys: List<Str>, zs: Mut List<Str>) -> None => ys {
    let os = Mut List<proj Str>()
    let _r = pick_or(os, () -> get(ys, 0) ?: unreachable!())
    // `os`'s first write is this call, which binds `T` from the fn value's
    // result: `os` is a `Mut List<proj(ys) Str>`, and so is what it answers.
    //~ type[proj(ys) Str]
    type?(_r)
    let b = filter(ys, (s) -> size(s) > 0)
    let _n = size(b)
    let c = filter(zs, (s) -> size(s) > 0)
    // A call given no argument but a receiver holds what the receiver does.
    //~ error[var-no-widen:roots]
    b = c.copy()
    // Over an open local too: the copy is in `os` (what is found in it).
    // Nothing writes `os2`, but its one read is the error below: one
    // mistake, one diagnostic.
    let os2 = Mut List<proj Str>()
    //~ error[var-no-widen:roots]
    b = os2.copy()
}
