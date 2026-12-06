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

fn grow(v: Mut A | Mut B) -> None {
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

// Re-wrapped into a wider `Mut` slot: reborrowed twice, never copied.
fn rewrap_mut(u: Mut A | Mut B | Mut C) -> None {
    //~ emits: let mut u__3_ = (match &mut u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(&mut **__v_),
    //~ emits: crate::grow3((match &mut u__3_ { crate::unions::Union2::U1(__v_) => crate::unions::Union3::U1(&mut **__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union3::U2(&mut **__v_),
    if u is Mut A | Mut B {
        grow3(u ::)
    }
}

// A `Mut` kept parameter: each `&mut` reborrowed out of it.
fn wide_mut(u: Mut A | Mut B | Mut C) -> None {
    //~ emits: let mut u__3_ = (match &mut u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(&mut **__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U2(&mut **__v_),
    if u is Mut A | Mut B {
        grow(u)
    }
}

fn main() [use] {
    use StdConsole()
    // An owned local: matched by reference, `&mut` where it is written.
    //~ emits: crate::show((match &u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U2(__v_), crate::unions::Union3::U3(__v_) => unreachable!("salvo: unreachable union arm"),
    //~ emits: let mut m__7_ = (match &mut m { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U2(__v_),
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
// [rs-opt-borrow] `o ?: …` makes an owned `Mut P | Mut Q` out of the
// narrowed `o`, a union of borrows of the caller's arms. A copy would take
// `bump`'s write away from the caller's value, which Kotlin writes.
struct P canbe Mut { n: Int }
struct Q canbe Mut { m: Int }

fn bump(v: Mut P | Mut Q) -> None {
    when v {
        is P { v.n = 9 }
        is Q { }
    }
}

fn pick(o: Mut P | Mut Q | None) -> None {
    //~ refused[rs-opt-borrow:mut-copy]
    let v = o ?: Mut Q { m: 1 }
    bump(v)
}

fn main() [use] {
    let n: Mut P | Mut Q | None = Mut P { n: 1 }
    pick(n)
}

//--- a_reassigned_copy_of_a_narrowing_written_through_is_refused
// [rs-opt-borrow] `w` is reassigned, so it owns its value from the start: a
// copy of `u`'s `Mut` arms, which `grow(w)` would write instead of the
// caller's value.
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
        //~ refused[rs-opt-borrow:mut-copy]
        let w = u
        grow(w)
        w = Mut B { name: "x" }
    }
}

fn main() [use] {
    let m: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1) }
    f(m)
}

//--- a_written_narrowing_with_an_arm_no_borrow_can_hold_is_refused
// [rs-narrow-mut] Narrowed to `Mut T | Mut A` and lent `Mut`: a type
// variable's arm is not held as a borrow, and a copy would lose the write.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }

fn grow2<T>(v: Mut T | Mut A, ?f: (x: Mut T) -> None) -> None {
    when v {
        is A { add(v.xs, 9) }
        is T { f(v) }
    }
}

fn gen<T>(u: Mut T | Mut A | Mut B, ?f: (x: Mut T) -> None) -> None {
    //~ refused[rs-narrow-mut:sub-union]
    if u is Mut T | Mut A {
        grow2(u)
    }
}

fn main() [use] {
}

//--- a_re_lend_bound_to_a_local_is_refused
// `::` re-lends the place into the wider union at a call; bound to a local, the
// Rust backend would have to hold a copy, so it refuses.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn grow3(v: Mut A | Mut B | Mut C) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { }
        is C { }
    }
}

fn bound(v: Mut A | Mut B) -> None {
    //~ refused[rs-mut-field:copied-binding]
    let w: Mut A | Mut B | Mut C = v ::
    grow3(w ::)
}
