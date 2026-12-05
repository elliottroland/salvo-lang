// [qual-retype] `::` with a written type converts the value to it, and the
// bare `x ::` to the type its position expects: a union widens into a larger
// one, collapses into a type each of its arms fits, and a value enters a
// union it fits. A container, a union of places, arms with no home and a
// bare type variable are refused, and so is a statement that would convert.

//--- conversions_to_a_written_or_an_expected_type
struct Timeout {}

fn read() [] -> Ok Int | Err Str { return ok(1) }
fn both() [] -> Ok Int | Err Int { return ok(1) }

fn wide(x: Ok Int | Err Str | Timeout) [] -> Int { return 1 }
fn takes(n: Int) [] -> Int { return n }

fn widens() [] -> Ok Int | Err Str | Timeout {
    let r = read()
    // A typed `let`, a call argument, a typed local and a return.
    let w: Ok Int | Err Str | Timeout = r ::
    //~ type[Ok Int | Err Str | Timeout]
    type?(w)
    let _t = wide(r ::) + wide(w)
    // The local reads as the value written, as after any assignment.
    let _l: Ok Int | Err Str | Timeout = Timeout {}
    _l = r ::
    //~ type[Ok Int | Err Str]
    type?(_l)
    // A written union type.
    let _v = r :: Ok Int | Err Str | Timeout
    //~ type[Ok Int | Err Str | Timeout]
    type?(_v)
    return r ::
}

fn collapses() [] -> Int {
    let n: Int = both() ::
    //~ type[Int]
    type?(n)
    let m = both() :: Int
    //~ type[Int]
    type?(m)
    return n + m + takes(both() ::)
}

fn enters() [] -> Int | Str {
    let _u = 3 :: Int | Str
    //~ type[Int | Str]
    type?(_u)
    return 4 ::
}

//--- the_subject_type_ranks_the_overloads
struct A {}
struct B {}
struct C {}

fn f(x: A | B) [] -> Int { return 1 }
fn f(x: A | B | C) [] -> Str { return "c" }

fn ab() [] -> A | B { return A {} }
fn abc() [] -> A | B | C { return C {} }

fn picks() [] -> None {
    let _i = f(ab() ::)
    //~ type[Int]
    type?(_i)
    let _s = f(abc() ::)
    //~ type[Str]
    type?(_s)
}

//--- a_generic_expected_type
// The bare form at `eq<T>(a: T?, b: T?)`: the call binds `T`.
fn same(o: Int?, p: Int?) [] -> Bool {
    return eq(o ::, p)
}

fn kept<T>(x: T?) [] -> T? {
    return x ::
}

// A value that fits its variable target needs nothing said of its arms.
fn wrap<T>(x: T) [] -> T? {
    return x ::
}

// A bare `T?` that nothing binds says nothing of its arms.
fn unbound<T>(x: Int | Str) [] -> T? {
    //~ error[qual-retype:type-variable-target]
    return x ::
}

//--- what_a_conversion_refuses
struct Timeout {}

fn read() [] -> Ok Int | Err Str { return ok(1) }

fn refused(xs: List<Int>, ys: List<Ok Int | Err Str>) [] -> None {
    let r = read()
    //~ error[qual-retype:no-expected]
    let _z = r ::
    //~ error[qual-retype:missing-arms]
    let _m: Ok Int | Timeout = r ::
    //~ error[qual-retype:missing-arms]
    let _k = r :: Ok Int
    // Qualifiers must be proven: a keep list, never a conversion.
    //~ error[qual-retype:not-carried]
    let _l = xs :: NonEmpty List<Int>
    //~ error[qual-retype:container]
    let _c = ys :: List<Ok Int | Err Str | Timeout>
    //~ error[qual-retype:no-conversion]
    let _s = 3 :: Str
    // One mistake in the names, one diagnostic.
    //~ error[qual-value-arg:type-arg-count]
    let _x = 3 :: List
    //~ error[name-resolve:unknown-type]
    let _u = xs :: Bogus List<Int>
    //~ error[name-resolve:unknown-type]
    let _w = r :: Bogus Int | Err Str
    // A keep list's base without its type arguments is refused, which
    // `[qual-retype]` allows (ROADMAP: open defect).
    //~ error[qual-value-arg:type-arg-count]
    //~ error[qual-retype:not-carried]
    let _n = xs :: NonEmpty List
}

fn places(u: Mut List<Int> | Str) [] -> None => u {
    //~ error[qual-retype:place-union]
    let _q = u :: Mut List<Int> | Str | Int
}

fn statements() [] -> None {
    let r = read()
    //~ error[qual-retype:stmt-conversion]
    r ::= Ok Int | Err Str | Timeout
    //~ error[qual-retype:stmt-conversion]
    r ::=
    // An assignment converts where `::=` cannot.
    let _w: Ok Int | Err Str | Timeout = Timeout {}
    _w = r ::
    //~ type[Ok Int | Err Str]
    type?(_w)
}
