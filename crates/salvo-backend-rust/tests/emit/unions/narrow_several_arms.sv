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

fn grow(v: MAbc.A | B) -> None {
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

fn grow3(v: MAbc) -> None {
    when v {
        is A { add(v.xs, 7) }
        is B { }
        is C { }
    }
}

// Re-wrapped into a wider `Mut` slot of its own ceiling: reborrowed at the
// ceiling's positions, never copied.
fn rewrap_mut(u: MAbc) -> None {
    //~ emits: crate::grow3(match &mut u { crate::unions::Union3::U1(__v_) => crate::unions::Union3::U1(&mut **__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union3::U2(&mut **__v_),
    if u is A | B {
        grow3(u ::)
    }
}

// A `Mut` kept parameter narrowed to a subset of its ceiling: each `&mut`
// reborrowed out of it where it stands.
fn wide_mut(u: MAbc) -> None {
    //~ emits: crate::grow(match &mut u { crate::unions::Union3::U1(__v_) => crate::unions::Union3::U1(&mut **__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union3::U2(&mut **__v_),
    if u is A | B {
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
    let m: MAbc = Mut A { xs: Mut List(1) }
    if m is A | B {
        grow(m)
    }
}

type AnyABC = A | B | C
type AB = A | B
type MAbc = Mut A | Mut B | Mut C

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
