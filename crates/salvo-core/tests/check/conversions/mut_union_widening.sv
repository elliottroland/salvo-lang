// [type-widen] [qual-retype] A union declared with `Mut` arms holds its arms as
// places: a subset of it widens into a wider subset of the same union only by
// re-lending it with `::` (every arm entering its own, nothing copied), and
// without the `::` the call is `type-widen:explicit`. A `::` that would convert
// the place into another union (a collapse, merged arms, a reshape, dropping
// `Mut`) is `qual-retype:place-union`.

//--- a_declared_mut_union_widens_within_its_ceiling
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }
type MAbc = Mut A | Mut B | Mut C

fn grow3(v: MAbc) [] -> None {}
fn grow_opt(v: MAbc.A | B) [] -> None {}

fn lends(v: MAbc.A | B) [] -> None {
    //~ error[type-widen:explicit]
    grow3(v)
    grow3(v ::)
    grow_opt(v)
}

fn narrowed(u: MAbc) [] -> None {
    if u is A | B {
        //~ error[type-widen:explicit]
        grow3(u)
        grow3(u ::)
        grow_opt(u)
    }
}

//--- a_double_colon_that_would_convert_a_place_is_refused
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }
type MAbc = Mut A | Mut B | Mut C
type AB = A | B

fn takes_a_or_b(v: AB) [] -> None {}

fn conversions(v: MAbc.A | B) [] -> None {
    // Dropping `Mut` would copy the place.
    //~ error[qual-retype:place-union]
    takes_a_or_b(v ::)
}

//--- a_union_of_borrowed_arms
// [union-root] A `Text(xs)` is a `Str` borrowed from `xs` or an owned one.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn takes(v: Text(?l)?, xs: List<Str>) [] -> Int {
    return 1
}

fn lends(xs: List<Str>) [] -> Int {
    let u: Text(xs) = Owned label(1)
    //~ error[type-widen:explicit]
    let _a = takes(u, xs)
    return takes(u ::, xs)
}

//--- a_place_changes_that_are_not_a_re_lend_are_refused
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }
type MAbc = Mut A | Mut B | Mut C
type MABStr = Mut A | Mut B | Str

fn mixed(v: MABStr) [] -> None {}

fn changes(w: MAbc) [] -> None {
    // Another union's arms are no re-lend of this one's.
    //~ error[call-resolve:no-overload]
    mixed(w ::)
}
