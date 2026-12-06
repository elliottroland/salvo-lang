// [type-widen] [qual-retype] A union of `Mut` or borrowed arms is a place:
// a `::` on it only re-lends it into a wider union of the same kind of
// arms, every arm entering its own, and copies nothing. Without the `::`
// the call is `type-widen:explicit`, as any union widening is; a `::` that
// would convert the place (a collapse, merged arms, a reshape) is
// `qual-retype:place-union`.

//--- a_mut_union_re_lends_into_a_wider_one_with_a_double_colon
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }

fn grow3(v: Mut A | Mut B | Mut C) [] -> None {}
fn grow_opt(v: (Mut A | Mut B)?) [] -> None {}

fn lends(v: Mut A | Mut B) [] -> None {
    grow3(v ::)
    grow_opt(v ::)
}

fn written(v: Mut A | Mut B) [] -> None {
    grow3(v :: Mut A | Mut B | Mut C)
    // A local bound to the re-lend shares `v`'s fate, as one bound from a `Mut`
    // struct does.
    let w = v :: Mut A | Mut B | Mut C
    //~ error[fate-derived-readonly:shares-fate]
    grow3(w)
}

fn narrowed(u: Mut A | Mut B | Mut C) [] -> None {
    if u is Mut A | Mut B {
        grow3(u ::)
    }
}

type AnyABC = A | B | C

//--- without_a_double_colon_the_re_lend_is_refused
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }

fn grow3(v: Mut A | Mut B | Mut C) [] -> None {}
fn grow_opt(v: (Mut A | Mut B)?) [] -> None {}

fn lends(v: Mut A | Mut B) [] -> None {
    //~ error[type-widen:explicit]
    grow3(v)
    //~ error[type-widen:explicit]
    grow_opt(v)
}

fn narrowed(u: Mut A | Mut B | Mut C) [] -> None {
    if u is Mut A | Mut B {
        //~ error[type-widen:explicit]
        grow3(u)
    }
}

type AnyABC = A | B | C

//--- a_double_colon_that_would_convert_a_place_is_refused
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
struct C canbe Mut { b: Bool }

fn takes_a_or_b(v: A | B) [] -> None {}
fn merged(v: Mut A | Mut B | Mut C) [] -> None {}

fn conversions(v: Mut A | Mut B, w: Mut A | Mut B | Mut C) [] -> None {
    // Dropping `Mut` would copy the place.
    //~ error[qual-retype:place-union]
    takes_a_or_b(v ::)
    // A narrowing is not a re-lend either.
    //~ error[qual-retype:place-union]
    let _n = w :: Mut A | Mut B
}

type AnyABC = A | B | C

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

fn grow_opt(v: (Mut A | Mut B)?) [] -> None {}
fn mixed(v: Mut A | Mut B | Str) [] -> None {}
fn merged(v: Mut A | Mut B | C) [] -> None {}

fn changes(v: Mut A | Mut B, o: Mut A | None, w: Mut A | Mut B | Mut C) [] -> None {
    // An owned arm added to a lent union, and an owned target for a lent arm.
    //~ error[qual-retype:place-union]
    mixed(v ::)
    //~ error[qual-retype:place-union]
    merged(w ::)
    // `None` kept, an arm added, `None` added.
    let _o = o :: Mut A | Mut B | None
    grow_opt(v ::)
}

type AnyABC = A | B | C
type AnyABStr = Mut A | Mut B | Str
type OwnedC = Mut A | Mut B | C

//--- a_lend_keeps_the_claims_of_its_arms
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { n: Int }

fn grow2(v: Mut NonEmpty List<Int> | Mut B) [] -> None {}
fn plain(v: Mut List<Int> | Mut B | Mut A) [] -> None {}

fn lends(v: Mut NonEmpty List<Int> | Mut B) [] -> None {
    // Writing through a wider union would not keep the `NonEmpty` claim.
    //~ error[qual-retype:place-union]
    plain(v ::)
}

type AnyListBA = List<Int> | B | A
