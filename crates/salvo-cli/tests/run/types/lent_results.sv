// [rs-lent] A generic fn answering a value it was lent (`-> T in ?r` over
// parameters `T in ?r`, no locator) answers its lent form on Rust,
// `crate::lent::Ref<'a_, T>`, and the caller holds the answer as a kept
// parameter of the bound type is held: nothing is copied to answer it. A
// lent value of one lifetime handed to a slot or local of another is
// shortened (`Lent::shorten`). Both backends print the same. Emitted text:
// `salvo-backend-rust/tests/emit/functions/lent_results.sv`.

//--- a_lent_result_at_a_struct_a_union_and_a_string
// `pick` at `T = A`, `A | B` and `Str`, over owned locals: the answer is a
// borrow of one of them, read and passed on.
struct A { n: Int }
struct B { s: Str }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn show(v: A | B) -> Str {
    return when v {
        is A v_a { "A${v_a.n}" }
        is B v_b { "B${v_b.s}" }
    }
}

fn shows(v: Str) -> Str => v {
    return "<${v}>"
}

fn sa(v: A) -> Int => v {
    return v.n
}

fn main() [use] -> None {
    use StdConsole()
    let x = A { n: 5 }
    let y = A { n: 6 }
    let q = pick(x, y, true)
    println("${q.n} ${sa(q)}")
    let k: A | B = A { n: 4 }
    let l: A | B = B { s: "qq" }
    let r = pick(k, l, false)
    println(show(r))
    let s1 = "one"
    let s2 = "two"
    let t = pick(s1, s2, false)
    println("${shows(t)} ${size(t)}")
    // Passed on directly, and kept by a list (which owns its copy).
    println("${sa(pick(x, y, false))} ${show(pick(k, l, true))} ${shows(pick(s1, s2, true))}")
    let held = Mut List<A | B>()
    add(held, pick(k, l, false))
    println("${size(held)} ${show(k)} ${show(l)}")
}

type AOrB = A | B
//= stdout
//= 5 5
//= Bqq
//= <two> 3
//= 6 A4 <one>
//= 1 A4 Bqq

//--- a_lent_result_of_elements_and_a_locator
// Elements of lists (`T` bound to the projection), and a user locator
// `head` answering a place of its list, at a union, a struct and `Str`.
struct A { n: Int }
struct B { s: Str }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn head<T>(xs: List<T>) -> T in xs => xs {
    return get(xs, 0) ?: unreachable!()
}

fn show(v: A | B) -> Str {
    return when v {
        is A v_a { "A${v_a.n}" }
        is B v_b { "B${v_b.s}" }
    }
}

fn shows(v: Str) -> Str => v {
    return "<${v}>"
}

fn sa(v: A) -> Int => v {
    return v.n
}

fn main() [use] -> None {
    use StdConsole()
    let us: List<A | B> = List<A | B>(B { s: "x" }, A { n: 2 })
    let u0 = get(us, 0) ?: return
    let u1 = get(us, 1) ?: return
    let pu = pick(u0, u1, false)
    println("${show(pu)} ${show(head(us))}")
    let xs = List(A { n: 7 }, A { n: 8 })
    let e0 = get(xs, 0) ?: return
    let e1 = get(xs, 1) ?: return
    println("${sa(pick(e0, e1, false))} ${head(xs).n}")
    let ss = List("one", "two")
    let s0 = get(ss, 0) ?: return
    let s1 = get(ss, 1) ?: return
    println("${shows(pick(s0, s1, true))} ${shows(head(ss))}")
}

type AOrB = A | B
//= stdout
//= A2 Bx
//= 8 7
//= <one> <one>

//--- a_lent_result_inside_generic_bodies
// A generic body calling `pick` at its own `T` holds the answer lent and
// hands it to an implicit; one answering `pick`'s answer passes it on.
// Each lent parameter is shortened to the one lifetime `pick` takes.
struct A { n: Int }
struct B { s: Str }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn outer<T>(a: T in ?r, b: T in ?r) -> T in ?r {
    return pick(a, b, true)
}

fn measure<T>(a: T, b: T, ?sz: (v: T) -> Int) -> Int => a, b {
    let p = pick(a, b, false)
    return sz(p) + sz(pick(a, b, true))
}

fn sz(v: A | B) -> Int {
    return when v {
        is A v_a { v_a.n }
        is B v_b { size(v_b.s) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let k: A | B = A { n: 4 }
    let l: A | B = B { s: "qqq" }
    println("${measure(k, l)} ${sz(outer(k, l))}")
    let x = A { n: 1 }
    let y = A { n: 20 }
    println("${measure(x, y, sz = (v) -> v.n)}")
}

type AOrB = A | B
//= stdout
//= 7 4
//= 21

//--- a_local_seeded_from_a_parameter_is_shortened
// `best` starts as one lent parameter and is assigned others: it holds
// the lent form, each value shortened to its lifetime, none copied.
struct A { n: Int }
struct B { s: Str }

fn pick_best<T>(a: T, b: T, c: T, ?better: (x: T, y: T) -> Bool, ?sz: (v: T) -> Int) -> Int => a, b, c {
    let best = a
    if better(b, best) {
        best = b
    }
    if better(c, best) {
        best = c
    }
    return sz(best)
}

fn sz(v: A | B) -> Int {
    return when v {
        is A v_a { v_a.n }
        is B v_b { size(v_b.s) }
    }
}

fn better(x: A | B, y: A | B) -> Bool {
    return sz(x) > sz(y)
}

fn main() [use] -> None {
    use StdConsole()
    let k: A | B = A { n: 4 }
    let l: A | B = B { s: "qqqqq" }
    let m: A | B = A { n: 3 }
    println("${pick_best(k, l, m)} ${pick_best(m, k, m)}")
}

type AOrB = A | B
//= stdout
//= 5 4

//--- a_host_is_handed_a_lent_value_from_a_generic_body
// std's hosts take a kept `T` in its lent form, so a generic body hands
// them its own lent value as it is (`contains`, `contains_key`, and
// `binary_search`'s host search at a union).
struct A { n: Int }
struct B { s: Str }

fn hash(a: A) -> Long { return hash(a.n) }
fn eq(a: A, b: A) -> Bool { return a.n == b.n }
fn cmp(a: A, b: A) -> Int { return a.n - b.n }

fn key(v: A | B) -> Int {
    return when v {
        is A v_a { v_a.n }
        is B v_b { size(v_b.s) }
    }
}

fn by(x: A | B, y: A | B) -> Int { return key(x) - key(y) }

fn has<T !canbe Mut>(s: Set<T>(?hash, ?eq), x: T) -> Bool => s, x {
    return contains(s, x)
}

fn rank<T !canbe Mut>(xs: SortedSet<T>(?cmp), x: T) -> Bool => xs, x {
    return contains(xs, x)
}

fn look<K !canbe Mut, V>(m: Map<K, V>(?hash, ?eq), k: K) -> Bool => m, k {
    return contains_key(m, k)
}

fn main() [use] -> None {
    use StdConsole()
    let s = Set("a", "b")
    println("${has(s, "a")} ${has(s, "z")}")
    let u = Set(A { n: 1 }, A { n: 2 })
    let k = A { n: 2 }
    println("${has(u, k)} ${has(u, A { n: 3 })}")
    let o = SortedSet(A { n: 5 }, A { n: 6 })
    println("${rank(o, k)} ${rank(o, A { n: 6 })}")
    let m = Map((A { n: 7 }, 1), (A { n: 8 }, 2))
    println("${look(m, A { n: 8 })} ${look(m, k)}")
    let xs = sort(List<A | B>(B { s: "bbb" }, A { n: 1 }, A { n: 2 }), cmp = by)
    let kb: A | B = B { s: "bbb" }
    let ka: A | B = A { n: 9 }
    println("${binary_search(xs, kb) ?: -1} ${binary_search(xs, ka) ?: -1}")
}

type AOrB = A | B
//= stdout
//= true false
//= true false
//= false true
//= true false
//= 2 -1

//--- a_lent_result_as_a_fn_value_and_through_one_source
// `pick` handed where a fn answering an owned `A` is wanted answers the
// copy there; `id` borrows one source, and its answer is shortened where it
// meets another lifetime (a reassigned local, `pick`'s shared slot). The
// callers come first, and `bigger` calls a lambda of its own.
struct A { n: Int }

fn main() [use] -> None {
    use StdConsole()
    let x = A { n: 5 }
    let y = A { n: 6 }
    println("${choose(x, y, pick)} ${single(x, y, sz = sa)} ${bigger(x, y, sz = sa).n}")
}

fn choose(x: A, y: A, f: (a: A, b: A, c: Bool) -> A) -> Int => x, y {
    let r = f(x, y, true)
    return r.n
}

fn single<T>(a: T, b: T, ?sz: (v: T) -> Int) -> Int => a, b {
    let best = a
    if sz(b) > sz(best) {
        best = id(b)
    }
    return sz(pick(id(a), b, false)) + sz(best)
}

fn bigger<T>(a: T in ?r, b: T in ?r, ?sz: (v: T) -> Int) -> T in ?r {
    let twice = (v: T) -> Int {
        return sz(v) * 2
    }
    if twice(a) > twice(b) {
        return a
    }
    return b
}

fn id<T>(a: T in ?r) -> T in ?r {
    return a
}

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn sa(v: A) -> Int => v {
    return v.n
}
//= stdout
//= 5 12 6

//--- a_lent_result_at_a_writable_binding_is_read_where_it_stands
// `pick` at `T = Mut A` over writable locals: the answer, only read, is a
// borrow of `x` (no copy that a later write to `x` would leave behind).
struct A canbe Mut { n: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn main() [use] -> None {
    use StdConsole()
    let x = Mut A { n: 1 }
    let y = Mut A { n: 3 }
    let q = pick(x, y, true)
    println("${q.n}")
    x.n = 2
    println("${x.n}")
}
//= stdout
//= 1
//= 2

//--- a_lent_results_source_written_in_another_branch_arm
// `pick` at `T = Mut A`: the answer, held as a borrow of `x` on Rust, is read
// before `x` is written, or in another branch arm than the write, so it
// renders (a write while it is still read is refused, `rs-lent:written-source`).
struct A canbe Mut { n: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn main() [use] -> None {
    use StdConsole()
    let x = Mut A { n: 1 }
    let y = Mut A { n: 3 }
    let q = pick(x, y, true)
    println("${q.n}")
    x.n = 2
    println("${x.n}")
    let r = pick(x, y, false)
    if r.n > 0 {
        x.n = 4
    }
    let s = pick(x, y, true)
    if x.n > 3 {
        println("${s.n}")
    } else {
        x.n = 5
    }
    println("${x.n}")
}
//= stdout
//= 1
//= 2
//= 4
//= 4

//--- a_lent_results_source_written_in_an_arm_that_leaves
// The arm writing `x` returns, so it reaches no later read of `t`: it renders.
struct A canbe Mut { n: Int }

fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a
    }
    return b
}

fn early(k: Int) [Console] -> None {
    let x = Mut A { n: k }
    let y = Mut A { n: 3 }
    let t = pick(x, y, true)
    if x.n > 9 {
        x.n = 0
        println("left ${x.n}")
        return
    }
    println("${t.n}")
}

fn main() [use] -> None {
    use StdConsole()
    early(1)
    early(10)
}
//= stdout
//= 1
//= left 0
