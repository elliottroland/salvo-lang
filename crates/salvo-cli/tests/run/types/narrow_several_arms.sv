// [rs-opt-borrow] [rs-union-convert] [rs-narrow-mut] A union narrowed to
// several of its arms, and a kept union re-wrapped into a wider kept slot.
// Kotlin re-wraps the same objects; on Rust the narrowed name is a union of
// borrows of the arms it keeps, so a write through it reaches the original
// and nothing is copied.

//--- a_write_through_a_union_narrowed_to_several_arms_reaches_the_original
// [rs-narrow-mut] Each writer narrows `Mut A | Mut B | Mut C` (or an
// optional `Mut A | Mut B`) to `Mut A | Mut B` and lends the result: to
// `grow`, from a kept parameter, from an `is` test and from a `when` head,
// from an optional, and from an owned local; re-wrapped into the wider
// `grow3`; and through another name, `let w = u`. Each adds one element.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn grow(v: Mut A | Mut B) -> None {
    when v {
        is A { add(v.xs, 9) }
        is B { }
    }
}

fn wide_mut(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        grow(u)
    }
}

fn when_mut(u: Mut A | Mut B | Mut C) -> None {
    when u {
        is Mut A | Mut B { grow(u) }
        is C { }
    }
}

fn opt_mut(o: Mut A | Mut B | None) -> None {
    if o !is None {
        grow(o)
        grow(o)
    }
}

fn grow3(v: Mut A | Mut B | Mut C) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { }
        is C { }
    }
}

fn rewrap_mut(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        grow3(u ::)
    }
}

fn alias_mut(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        let w = u
        grow(w)
    }
}

fn twice(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        when u {
            is A { add(u.xs, 5) }
            is B { }
        }
    }
}

fn main() [use] {
    use StdConsole()
    let m: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1) }
    wide_mut(m)
    when_mut(m)
    if m is Mut A | Mut B {
        grow(m)
    }
    twice(m)
    rewrap_mut(m)
    alias_mut(m)
    if m is Mut A | Mut B {
        grow3(m ::)
    }
    if m is Mut A | Mut B {
        let w = m
        grow(w)
    }
    if m is A {
        println("narrowed: ${size(m.xs)}")
    }
    let n: Mut A | Mut B | None = Mut A { xs: Mut List(1) }
    opt_mut(n)
    if n is A {
        println("optional: ${size(n.xs)}")
    }
    let b: Mut A | Mut B | Mut C = Mut B { name: "b" }
    wide_mut(b)
    if b is B {
        println("other arm: ${b.name}")
    }
}
//= stdout
//= narrowed: 9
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
        is A { size(v.xs) }
        is B { 1 }
    }
}

fn wide(u: A | B | C) -> Int {
    if u is A | B {
        return show(u ::)
    }
    return 0
}

fn opt(o: AB?) -> Int {
    if o !is None {
        return show(o)
    }
    return 0
}

fn each(xs: List<A | B | C>) -> Int {
    let n = 0
    for v in xs {
        when v {
            is A | B { n = n + show(v) }
            is C { }
        }
    }
    return n
}

fn field(h: Holder) -> Int {
    if h.u is A | B {
        return show(h.u ::)
    }
    return 0
}

fn sa(v: Str | A) -> Str {
    return when v {
        is Str { v }
        is A { "an A" }
    }
}

fn strs(u: Str | A | Int) -> Str {
    if u is Str | A {
        return sa(u)
    }
    return "an Int"
}

fn ia(v: AnyIntAB.Int | A) -> Int {
    return when v {
        is Int { v }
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
        let f = () -> show(u ::)
        return f()
    }
    return 0
}

fn stored(u: A | B | C) -> Int {
    if u is A | B {
        let p = Probe { f: () -> show(u ::) }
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
        println("local: ${show(u ::)}")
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
        let p = Probe { f: () -> show(u ::) }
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
// [rs-union-convert] [rs-opt-borrow] `A | B` handed to a kept `A | B | C`:
// from a kept parameter (struct arms, a named union, `Mut` arms), from an
// owned local, and from a narrowing.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { s: Str }
struct C canbe Mut { n: Int }
type AB = A | B

fn take(v: A | B | C) -> Str {
    return when v {
        is A { "A${size(v.xs)}" }
        is B { "B${v.s}" }
        is C { "C" }
    }
}

fn pass(v: AB.A | B) -> Str {
    return take(v ::)
}

fn pass_named(v: AB) -> Str {
    return take(v ::)
}

fn grow3(v: Mut A | Mut B | Mut C) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { }
        is C { }
    }
}

fn pass_mut(v: Mut A | Mut B) -> None {
    grow3(v ::)
}

fn main() [use] {
    use StdConsole()
    println("${pass(A { xs: Mut List(1) })} ${pass(B { s: "b" })} ${pass_named(B { s: "n" })}")
    let w: AB.A | B = B { s: "w" }
    println("local: ${take(w ::)}")
    let u: A | B | C = A { xs: Mut List(1, 2) }
    if u is A | B {
        println("narrowed: ${take(u ::)}")
    }
    let m: Mut A | Mut B = Mut A { xs: Mut List(1) }
    pass_mut(m)
    if m is A {
        println("written: ${size(m.xs)}")
    }
}

type AnyABC = A | B | C
//= stdout
//= A1 Bb Bn
//= local: Bw
//= narrowed: A2
//= written: 2
