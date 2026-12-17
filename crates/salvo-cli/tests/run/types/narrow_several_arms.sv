// [rs-opt-borrow] [rs-union-convert] [rs-narrow-mut] A union narrowed to
// several of its arms, and a kept union re-wrapped into a wider kept slot.
// Kotlin re-wraps the same objects; on Rust the narrowed name is a union of
// borrows of the arms it keeps, so a write through it reaches the original
// and nothing is copied.

//--- a_write_through_a_union_narrowed_to_several_arms_reaches_the_original
// [rs-narrow-mut] Each writer narrows `MAbc` (or an optional `MAbc?`, a
// union declared with `Mut` arms) to `MAbc.A | B` and lends the result: to
// `grow`, from a kept parameter, from an `is` test and from a `when` head,
// from an optional, and from an owned local; re-wrapped into the wider
// `grow3`. Each adds one element. (A local bound from the union shares
// its fate and is read-only, as one bound from a `Mut` struct is.)
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn grow(v: MAbc.(A | B)) -> None {
    when v {
        is A v_a { add(v_a.xs, 9) }
        is B { }
    }
}

fn wide_mut(u: MAbc) -> None {
    if u is A | B {
        grow(u)
    }
}

fn when_mut(u: MAbc) -> None {
    when u {
        is A | B { grow(u) }
        is C { }
    }
}

fn opt_mut(o: MAbc?) -> None {
    if o is A | B {
        grow(o)
        grow(o)
    }
}

fn grow3(v: MAbc) -> None {
    when v {
        is A v_a { add(v_a.xs, 7) }
        is B { }
        is C { }
    }
}

fn rewrap_mut(u: MAbc) -> None {
    if u is A | B {
        grow3(u ::)
    }
}

fn twice(u: MAbc) -> None {
    if u is A | B {
        when u {
            is A u_a { add(u_a.xs, 5) }
            is B { }
        }
    }
}

fn main() [use] {
    use StdConsole()
    let m: MAbc = Mut A { xs: Mut List(1) }
    wide_mut(m)
    when_mut(m)
    if m is A | B {
        grow(m)
    }
    twice(m)
    rewrap_mut(m)
    if m is A | B {
        grow3(m ::)
    }
    if m is A m_a {
        println("narrowed: ${size(m_a.xs)}")
    }
    let n: MAbc? = Mut A { xs: Mut List(1) }
    opt_mut(n)
    if n is A n_a {
        println("optional: ${size(n_a.xs)}")
    }
    let b: MAbc = Mut B { name: "b" }
    wide_mut(b)
    if b is B b_b {
        println("other arm: ${b_b.name}")
    }
}

type AnyABC = A | B | C
type MAbc = Mut A | Mut B | Mut C
//= stdout
//= narrowed: 7
//= optional: 3
//= other arm: b

//--- a_union_narrowed_to_several_arms_is_read_where_it_stands
// [rs-opt-borrow] Read-only narrowings to several arms: a kept parameter, an
// owned local, a borrowed `for` element (through `when`), an optional, a
// field of a kept struct, unions with a string and a scalar arm, and one a
// closure captures (a local one, and one stored in a struct, which owns a
// copy on Rust).
struct A { xs: List<Int> }
struct B { name: Str }
struct C { n: Int }
type AB = A | B
struct Holder { u: A | B | C }
struct Probe { f: () -> Int }

fn show(v: AB) -> Int {
    return when v {
        is A v_a { size(v_a.xs) }
        is B { 1 }
    }
}

fn show_sub(v: AnyABC.(A | B)) -> Int {
    return when v {
        is A v_a2 { size(v_a2.xs) }
        is B { 1 }
    }
}

fn wide(u: A | B | C) -> Int {
    if u is A | B {
        return show_sub(u)
    }
    return 0
}

fn opt(o: AB?) -> Int {
    if o is Some o_some {
        return show(o_some)
    }
    return 0
}

fn each(xs: List<A | B | C>) -> Int {
    let n = 0
    for v in xs {
        when v {
            is A | B { n = n + show_sub(v) }
            is C { }
        }
    }
    return n
}

fn field(h: Holder) -> Int {
    if h.u is A | B {
        return show_sub(h.u)
    }
    return 0
}

fn sa(v: Str | A) -> Str {
    return when v {
        is Str v_str { copy(v_str) }
        is A { "an A" }
    }
}

fn strs(u: Str | A | Int) -> Str {
    if u is Str | A {
        return sa(u)
    }
    return "an Int"
}

fn ia(v: AnyIntAB.(Int | A)) -> Int {
    return when v {
        is Int v_int { v_int }
        is A { 20 }
    }
}

fn ints(u: Int | A | B) -> Int {
    if u is Int | A {
        return ia(u)
    }
    return 0
}

fn capture(u: A | B | C) -> Int {
    if u is A | B {
        let f = () -> show_sub(u)
        return f()
    }
    return 0
}

fn stored(u: A | B | C) -> Int {
    if u is A | B {
        let c = copy(u)
        let p = Probe { f: () -> show_sub(c) }
        let f = p.f
        return f()
    }
    return 0
}

fn main() [use] {
    use StdConsole()
    let u: A | B | C = A { xs: List(1, 2, 3) }
    println("parameter: ${wide(u)} ${wide(C { n: 1 })}")
    if u is A | B {
        println("local: ${show_sub(u)}")
    }
    println("after: ${wide(u)}")
    let o: AB? = B { name: "b" }
    println("optional: ${opt(o)} ${opt(None)}")
    println("each: ${each(List<A | B | C>(A { xs: List(1, 2) }, C { n: 1 }, B { name: "x" }))}")
    println("field: ${field(Holder { u: A { xs: List(1, 2, 3, 4) } })}")
    println("strings: ${strs("s")} ${strs(A { xs: List(1) })} ${strs(3)}")
    println("scalars: ${ints(4)} ${ints(A { xs: List(1) })} ${ints(B { name: "b" })}")
    println("captured: ${capture(A { xs: List(1, 2) })} ${stored(A { xs: List(1, 2, 3) })}")
    if u is A | B {
        let c = copy(u)
        let p = Probe { f: () -> show_sub(c) }
        let f = p.f
        println("stored local: ${f()}")
    }
}

type AnyABC = A | B | C
type AnyStrAInt = Str | A | Int
type AnyIntAB = Int | A | B
//= stdout
//= parameter: 3 0
//= local: 3
//= after: 3
//= optional: 1 0
//= each: 3
//= field: 4
//= strings: s an A an Int
//= scalars: 4 20 0
//= captured: 2 3
//= stored local: 3

//--- a_kept_union_re_wraps_into_a_wider_kept_parameter
// [rs-union-convert] [rs-opt-borrow] `ABC.A | B` handed to a kept `ABC`: from a kept
// parameter, from an owned local, and from a narrowing (a subset of its ceiling
// widens in place, with or without a redundant `::`), and a union of `Mut` arms.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { s: Str }
struct C canbe Mut { n: Int }
type ABC = A | B | C

fn take(v: ABC) -> Str {
    return when v {
        is A v_a { "A${size(v_a.xs)}" }
        is B v_b { "B${v_b.s}" }
        is C { "C" }
    }
}

fn pass(v: ABC.(A | B)) -> Str {
    return take(v)
}

fn grow3(v: MAbc) -> None {
    when v {
        is A v_a { add(v_a.xs, 7) }
        is B { }
        is C { }
    }
}

fn pass_mut(v: MAbc.(A | B)) -> None {
    grow3(v ::)
}

fn main() [use] {
    use StdConsole()
    println("${pass(A { xs: Mut List(1) })} ${pass(B { s: "b" })}")
    let w: ABC.(A | B) = B { s: "w" }
    println("local: ${take(w)}")
    let u: ABC = A { xs: Mut List(1, 2) }
    if u is A | B {
        println("narrowed: ${take(u ::)}")
    }
    let m: MAbc.(A | B) = Mut A { xs: Mut List(1) }
    pass_mut(m)
    if m is A m_a {
        println("written: ${size(m_a.xs)}")
    }
}

type MAbc = Mut A | Mut B | Mut C
//= stdout
//= A1 Bb
//= local: Bw
//= narrowed: A2
//= written: 2

//--- a_borrowed_union_narrowed_to_later_arms_is_its_subset
// [when-proj-subject] A borrowed union narrowed by `when` to several arms, in
// a branch and after one, is the subset of its union under the borrow, held
// in the union itself: arms after the first pass on at their own positions.
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }
type ABC = A | B | C

fn later(v: ABC.(B | C)) -> Str {
    return when v {
        is B v_b { v_b.s }
        is C v_c { "c${v_c.n}" }
    }
}

fn in_branch(xs: List<A | B | C>) -> Str {
    let out = ""
    for v in xs {
        when v {
            is B | C { out = "${out}${later(v)};" }
            is A { out = "${out}a${v.n};" }
        }
    }
    return out
}

fn after(v: ABC in ?root) -> Str {
    when v {
        is A { return "a${v.n}" }
        is B | C { }
    }
    return later(v)
}

fn main() [use] {
    use StdConsole()
    let xs = List<ABC>(A { n: 1 }, B { s: "b" }, C { n: 3 })
    println(in_branch(xs))
    for v in xs {
        println(after(v))
    }
}
//= stdout
//= a1;b;c3;
//= a1
//= b
//= c3
