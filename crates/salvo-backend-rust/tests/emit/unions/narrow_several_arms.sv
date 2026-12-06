// [rs-opt-borrow] [rs-union-convert] [rs-narrow-mut] A union narrowed to
// several of its arms is a union of borrows of the arms it keeps, and a kept
// union re-wrapped into a wider kept slot is built from the value where it
// stands: no arm is cloned, and a `Mut` one is reborrowed so writes reach
// the original. What the programs do is run data
// (`salvo-cli/tests/run/types/narrow_several_arms.sv`).

//--- a_narrowing_to_several_arms_lends_references
//~ !emits: .clone()
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn show(v: AB) -> Int {
    return when v {
        is A { size(v.xs) }
        is B { 1 }
    }
}

fn grow(v: Mut (AnyABC.A | B)) -> None {
    when v {
        is A { add(v.xs, 9) }
        is B { }
    }
}

// A kept parameter: its shared borrows moved into the narrower union.
fn wide(u: A | B | C) -> Int {
    //~ emits: return crate::show((match u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U2(__v_), crate::unions::Union3::U3(__v_) => unreachable!("salvo: unreachable union arm"),
    if u is A | B {
        return show(u ::)
    }
    return 0
}

fn grow3(v: Mut A | Mut B | Mut C) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { }
        is C { }
    }
}

// Re-wrapped into a wider `Mut` slot of its own ceiling: reborrowed at the
// ceiling's positions, never copied.
fn rewrap_mut(u: Mut A | Mut B | Mut C) -> None {
    //~ emits: crate::grow3(match &mut u { crate::unions::Union3::U1(__v_) => crate::unions::Union3::U1(&mut **__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union3::U2(&mut **__v_),
    if u is Mut A | Mut B {
        grow3(u ::)
    }
}

// A `Mut` kept parameter narrowed to a subset of its ceiling: each `&mut`
// reborrowed out of it where it stands.
fn wide_mut(u: Mut A | Mut B | Mut C) -> None {
    //~ emits: crate::grow(match &mut u { crate::unions::Union3::U1(__v_) => crate::unions::Union3::U1(&mut **__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union3::U2(&mut **__v_),
    if u is Mut A | Mut B {
        grow(u)
    }
}

fn main() [use] {
    use StdConsole()
    // An owned local: matched by reference, `&mut` where it is written.
    //~ emits: crate::show((match &u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U2(__v_), crate::unions::Union3::U3(__v_) => unreachable!("salvo: unreachable union arm"),
    //~ emits: crate::grow((&mut m).as_mut());
    let u: A | B | C = A { xs: Mut List(1) }
    if u is A | B {
        println("${show(u ::)}")
    }
    let m: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1) }
    if m is Mut A | Mut B {
        grow(m)
    }
}

type AnyABC = A | B | C
type AB = A | B

//--- a_kept_union_re_wraps_into_a_wider_kept_slot_in_place
//~ !emits: .clone()
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }

fn show3(v: A | B | C) -> Int {
    return 3
}

// From a kept parameter: its references moved.
fn pass(v: AB) -> Int {
    //~ emits: return crate::show3((match v { crate::unions::Union2::U1(__v_) => crate::unions::Union3::U1(__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union3::U2(__v_),
    return show3(v ::)
}

fn main() [use] {
    use StdConsole()
    // From an owned local: borrowed where it stands.
    //~ emits: crate::show3((match &w { crate::unions::Union2::U1(__v_) => crate::unions::Union3::U1(__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union3::U2(__v_),
    let w: AB = B { s: "w" }
    println("${show3(w ::)}")
}

type AnyABC = A | B | C
type AB = A | B

//--- an_owned_copy_of_mut_arms_held_as_borrows_is_refused
// [rs-opt-borrow] `o ?: …` makes a `Mut P | Mut Q` out of the narrowed `o`, a
// union of borrows of the caller's arms. A write through it is refused by the
// checker on every backend, as through a local bound from a `Mut` struct: a
// copy would take `bump`'s write away from the caller's value.
struct P canbe Mut { n: Int }
struct Q canbe Mut { m: Int }

fn bump(v: Mut P | Mut Q) -> None {
    when v {
        is P { v.n = 9 }
        is Q { }
    }
}

fn pick(o: Mut P | Mut Q | None) -> None {
    let v = o ?: Mut Q { m: 1 }
    //~ refused[fate-derived-readonly:shares-fate]
    bump(v)
}

fn main() [use] {
    let n: Mut P | Mut Q | None = Mut P { n: 1 }
    pick(n)
}

type POrQ = P | Q

//--- a_reassigned_copy_of_a_narrowing_written_through_is_refused
// [rs-opt-borrow] `w` is bound from `u`'s `Mut` arms and reassigned: a write
// through it is refused by the checker on every backend (a copy would take the
// write away from the caller's value).
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn grow(v: Mut A | Mut B) -> None {
    when v {
        is A { add(v.xs, 9) }
        is B { }
    }
}

fn f(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        let w = u
        //~ refused[fate-derived-readonly:shares-fate]
        grow(w)
        w = Mut B { name: "x" }
    }
}

fn main() [use] {
    let m: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1) }
    f(m)
}

type AnyABC = A | B | C

//--- a_mut_union_with_a_variable_arm_is_refused
// [rs-narrow-mut] A `Mut` on a union with a type variable's arm, lent where its
// variable is bound: the arm is not held as a borrow, and a copy would lose the
// write (the generic union's own enum is the plan's N13a2).
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
type Three<T> = Gen T | IsA A | IsB B

fn grow2<T>(v: Mut Three<T>, ?f: (x: Mut T) -> None) -> None {
    when v {
        is IsA { add(v.xs, 9) }
        is Gen { f(v) }
        is IsB { }
    }
}

fn gen<T>(u: Mut Three<T>, ?f: (x: Mut T) -> None) -> None {
    if u is Gen | IsA {
        grow2(u ::)
    }
}

fn bumpb(b: Mut B) -> None {
    b.name = "${b.name}!"
}

fn main() [use] {
    let t: Mut Three<B> = Gen(Mut B { name: "x" })
    //~ refused[rs-opt-borrow:cannot-lend]
    gen(t, f = bumpb)
}
