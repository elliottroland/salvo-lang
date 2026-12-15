// [proj-body-roots] A type written in a body names its roots as a
// signature's does: a `let` annotation, a constructor's type argument and
// a lambda's parameter, written without them, are refused. Written with them, they are the local's type.
struct Cell canbe Mut { v: Int }

struct Window<T>(d) {
    cells: Mut List<T> in d,
    from: Int
}

fn window<T>(cells: Mut List<T>, from: Int) -> Window<T>(cells) {
    return Window { cells: cells, from: from }
}

fn main() -> None {
    let xs = List("a", "b")
    //~ error[proj-type:rootless]
    let _us = Mut List<Str in _>()
    //~ error[proj-type:rootless]
    let _vs: Mut List<Str in _> = Mut List()
    //~ error[proj-type:rootless]
    let _its = Mut List<Mut ListIter<Str>>()
    //~ error[proj-type:rootless]
    let _ws = Mut List<Window<Mut Cell>>()
    // Its initializer's roots are shown where they are known.
    //~ error[proj-type:rootless]
    let _p: Mut ListIter<Str>? = iter(xs)
    //~ error[proj-type:rootless]
    let _l = List<Str in _>(get(xs, 0) ?: unreachable!())
    //~ error[proj-type:rootless]
    let _f = (s: Str in _) -> size(s)
    //~ error[proj-type:rootless]
    let _r = () -> Str in _ { return get(xs, 0) ?: unreachable!() }
    // A fn type's parameter names its roots too.
    //~ error[proj-type:rootless]
    let _k: (Str in _) -> Bool = longer
    // A type already refused is not refused again.
    //~ error[name-resolve:unknown-type]
    let _e: Mut List<Nope in _> = Mut List()
}

fn longer(s: Str) -> Bool {
    return size(s) > 1
}

// (A projection cannot be sent anyway: the reply is a second refusal.)
fn replied() [spawn] -> Int {
    //~ error[proj-type:rootless]
    //~ error[proj-send:view]
    let r = waitfor out: Reply<Mut List<Str in _>> { send(out, Mut List()) }
    return size(r)
}

// A type test asks about a type, not a place: it names no roots. (Its subject is a join of a place and
// an `Int`, which no declaration holds, so the join is refused.)
fn tested(xs: List<Str>) -> Int => xs {
    //~ error[union-join:none]
    let o = get(xs, 0) ?: 0
    if o is Str in _ {
        return size(o)
    }
    return 0
}

// Written with their roots, they are what they say.
fn rooted() -> None {
    let xs = List("a", "b")
    let ys = List("c")
    let us = Mut List<Str in xs>()
    add(us, get(xs, 0) ?: unreachable!())
    //~ type[Mut NonEmpty List<Str in xs>]
    type?(us)
    //~ error[proj-type:root-mismatch]
    add(us, get(ys, 0) ?: unreachable!())
    let both: Mut List<Str in (xs | ys)> = Mut List()
    add(both, get(xs, 0) ?: unreachable!())
    add(both, get(ys, 0) ?: unreachable!())
    let its = Mut List<Mut ListIter<Str>(xs)>()
    add(its, iter(xs))
    let cells = Mut List(Mut Cell { v: 1 })
    let ws = Mut List<Window<Mut Cell>(cells)>()
    add(ws, window(cells, 0))
    //~ type[Mut NonEmpty List<Window<Mut Cell>(cells)>]
    type?(ws)
    let _p: Mut ListIter<Str>(xs)? = iter(xs)
    //~ type[Mut ListIter<Str>(xs)?]
    type?(_p)
    let f = (s: Str in xs) -> size(s)
    let _n = size(both) + size(its) + f(get(xs, 0) ?: unreachable!())
    // A struct literal's own roots are what its fields give.
    let _w = Window { cells: cells, from: 0 }
    //~ type[Window<Mut Cell>(cells)]
    type?(_w)
}

// An inferred local is unaffected: its initializer fixes its roots.
fn inferred(ws: List<Str>) -> None => ws {
    let b = filter(ws, (s) -> size(s) > 0)
    // A call given nothing assigned to it holds nothing of its own: it is
    // in the roots the local's type says.
    b = Mut List()
    //~ type[Mut List<Str in ws>]
    type?(b)
    let _n = size(b)
}

// A call given no argument but a receiver holds what the receiver does: an
// inferred local cannot be given another root's.
fn copied(ys: List<Str>, zs: Mut List<Str>) -> None => ys {
    let b = filter(ys, (s) -> size(s) > 0)
    let c = filter(zs, (s) -> size(s) > 0)
    //~ error[var-no-widen:roots]
    b = c.copy()
    let _n = size(b)
}

// A struct field's default is a body's too.
struct Scorer(r) {
    text: Str in r,
    //~ error[proj-type:rootless]
    score: (s: Str in r) -> Int = (s: Str in _) -> size(s)
}

// A handler state field's initializer is a body's: its written types name
// their roots too.
effect Counter {
    fn count() -> Int
    fn again() -> Int
}

handler Seen() for Counter {
    state {
        //~ error[proj-type:rootless]
        seen = Mut List<Str in _>()
    }

    fn count() -> Int {
        return size(seen)
    }

    fn again() -> Int {
        return size(seen)
    }
}

//--- a_type_test_over_a_declared_union_names_no_roots
// [union-join] A type test asks about a type, not a place: over a join a declaration over the
// root holds, it names the arm, and a root only if it must.
type Got(l) = Text (Str in l) | Num Int

fn tested_in_a_declared_union(xs: List<Str>) -> Int => xs {
    let o = if size(xs) > 1 { get(xs, 0) ?: unreachable!() } else { 0 }
    if o is Text in _ {
        return 1
    }
    let same = get(xs, 0) ?: "none"
    return size(same)
}
