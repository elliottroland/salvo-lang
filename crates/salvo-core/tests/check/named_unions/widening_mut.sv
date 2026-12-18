// [union-widen] A subset widens into a wider subset of its ceiling by
// itself, by value. A place does not: a subset of a union declared with `Mut`
// arms widens only by re-lending it with `::`, and what is written through a
// `Mut` container of a subset is invariant, so it does not widen at all.

//--- a_subset_widens_by_value
struct A { n: Int }
struct B { s: Str }
struct C {}
type AnyABC = A | B | C

fn wide(v: A | B | C) [] -> Int { return 1 }

fn by_value(u: A | B) [] -> Int {
    let w: A | B | C = C {}
    w = u
    return wide(u) + wide(u ::) + wide(w)
}

//--- a_mut_subset_does_not_widen_by_itself
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }
type MAnyABC = Mut A | Mut B | Mut C

fn grow(v: MAnyABC) [] -> None {}

fn lends(v: MAnyABC.(A | B)) [] -> None {
    //~ error[type-widen:explicit]
    grow(v)
    grow(v ::)
}

//--- a_container_under_mut_is_invariant
fn grow(xs: Mut List<Number>) [] -> None {}

fn pass(xs: Mut List<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs)
}
