// [assign-tuple] A tuple of places is an assignment target: `(a, b) = (b,
// a)`, `(p.n, p.name) = f()`, the short form `p.(n, name) = …`, a nested
// tuple and a `_` slot as `let` destructuring takes them. The right side is
// any value of a tuple type of the target's shape; each place follows the
// rules of a single assignment to it.

struct P canbe Mut {
    n: Int
    name: Str
}

struct Q {
    n: Int
}

fn pair(k: Int) [] -> (Int, Str) => k {
    return (k, "p")
}

fn accepted(p: Mut P) [] -> None => p: Mut {
    let a = 1
    let b = 2
    (a, b) = (b, a)
    let s = "s"
    let t = "t"
    (s, t) = (t, s)
    (p.n, p.name) = pair(a)
    p.(n, name) = (b, "named")
    ((a, b), _) = ((1, 2), 3)
    (p.n, a) = (a, p.n)
    let xs = array_of(1, 2, 3)
    let i = 0
    let j = 1
    // Two subscripts that may name one element are written in order.
    (xs[i], xs[j]) = (xs[j], xs[i])
    (xs[0], xs[1]) = (xs[1], xs[0])
    let _r = "${a} ${b} ${s} ${t} ${xs[0]}"
}

// [var-drop-assign] Each place takes what a single assignment to it takes:
// a variable may drop its qualifiers.
fn a_variable_drops_qualifiers(s: Str) [] -> None => s {
    let i = 0 as! Idx(s)
    let n = 0
    (i, n) = (n, 5)
    let _r = i + n
}

// A subscript may read a field of a value the assignment writes another
// field of.
struct Buf canbe Mut {
    items: Mut Array<Int>
    at: Int
    count: Int
}

fn a_subscript_reading_another_field(b: Mut Buf) [] -> None => b: Mut {
    (b.items[b.at], b.count) = (1, 2)
}

fn a_subscript_reading_a_written_field(b: Mut Buf, other: Buf) [] -> None => b: Mut, !other {
    //~ error[assign-tuple:index-written]
    (b.items[b.at], b.at) = (1, 2)
    let xs = array_of(1, 2)
    let c = Mut Buf { items: array_of(1), at: 0, count: 0 }
    //~ error[assign-tuple:index-written]
    (xs[c.at + 1], c) = (1, other)
    //~ error[assign-tuple:overlap]
    (c, c.items[c.at]) = (Mut Buf { items: array_of(1), at: 0, count: 0 }, 1)
    let _r = "${xs[0]} ${c.at}"
}

fn refused(p: Mut P, q: Q, k: Int) [] -> None => p: Mut, q, k {
    let a = 1
    let xs = array_of(1, 2, 3)
    let i = 0
    let r = Mut P { n: 1, name: "" }
    //~ error[assign-tuple:overlap]
    (a, a) = (1, 2)
    //~ error[assign-tuple:overlap]
    (r, r.n) = (Mut P { n: 2, name: "" }, 1)
    //~ error[assign-tuple:overlap]
    (r.(n, name), r.n) = ((1, ""), 2)
    //~ error[assign-tuple:overlap]
    (xs[i], xs[i]) = (1, 2)
    //~ error[assign-tuple:overlap]
    (xs[0], xs[0]) = (1, 2)
    //~ error[assign-tuple:index-written]
    (xs[i], i) = (1, 2)
    //~ error[op-assign:not-a-place]
    (a, pair(1)) = (1, (1, ""))
    //~ error[assign-tuple:arity]
    (a, p.n) = (1, 2, 3)
    //~ error[assign-tuple:arity]
    (a, p.n) = 7
    //~ error[assign-tuple:arity]
    (a, (p.n, i)) = (1, 2)
    //~ error[var-no-widen:assign-mismatch]
    (a, p.name) = (1, 2)
    //~ error[fn-param-const:assigned]
    (a, k) = (1, 2)
    //~ error[struct-mut:immutable-field-assign]
    (a, q.n) = (1, 2)
    let _r = "${a} ${xs[0]} ${i} ${r.n}"
}

// [effect-state-store] A state field keeps what it is given: a value the
// right side does not write out is moved into the state as a whole.
effect Keep {
    fn keep(t: (Int, Str)) -> None => !t
    fn keep_twice(t: (Int, Str)) -> None => !t
}

handler Keeping() for Keep {
    state {
        count: Int = 0
        last: Str = ""
    }

    fn keep(t: (Int, Str)) -> None => !t {
        (count, last) = t
    }

    fn keep_twice(t: (Int, Str)) -> None => !t {
        (count, last) = t
        //~ error[flow-use-after-move:consumed]
        let _again = t
    }
}

//--- parse_refusals
// The parser's refusals of a tuple of places: the short form only on the
// left of `=`, of two or more field names, over a base it can repeat; no
// compound assignment.
struct P canbe Mut {
    a: Int
    b: Int
}

fn g() [] -> Mut P {
    return Mut P { a: 1, b: 2 }
}

fn f(p: Mut P, xs: Array<P>, k: Int) [] -> None => p: Mut, xs, k {
    let a = 1
    //~ error[assign-tuple:compound]
    (a, p.a) += (1, 2)
    //~ error[assign-tuple:short-path]
    p.(a.x, b) = (1, 2)
    //~ error[assign-tuple:short-one]
    p.(a) = 1
    //~ error[assign-tuple:short-base]
    g().(a, b) = (1, 2)
    //~ error[assign-tuple:short-base]
    xs[k + 1].(a, b) = (1, 2)
    //~ error[assign-tuple:short-not-target]
    let _r = p.(a, b)
    let _s = a
}
