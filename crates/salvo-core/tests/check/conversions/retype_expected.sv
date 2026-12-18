// [qual-retype] `::` with a written type converts the value to it, and the
// bare `x ::` to the type its position expects: a union widens into a larger
// one, and a value enters a union it fits [union-convert]; a union does not
// give its payload to a type that is no union. A container, a union of places, arms with no home and a
// bare type variable are refused. The statement `place ::= L` is in
// retype_statement.sv.

//--- conversions_to_a_written_or_an_expected_type
// Two provenance claims of this file: std's `Ok Int | Err Str` is `Result<Int, Str>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
struct Timeout {}
// Claimed arms are bare-type arms; the sets are held by declarations of those arms
// (`Good Int | Bad Str` as a subset of `Waited`).
type Waited = Good Int | Bad Str | Timeout
type Both = GoodInt (Good Int) | BadInt (Bad Int)

fn read() [] -> Good Int | Bad Str { return good(1) }
fn both() [] -> Both { return GoodInt(good(1)) }

fn wide(x: Good Int | Bad Str | Timeout) [] -> Int { return 1 }
fn takes(n: Int) [] -> Int { return n }

fn widens() [] -> Good Int | Bad Str | Timeout {
    let r = read()
    // A typed `let`, a call argument, a typed local and a return.
    let w: Good Int | Bad Str | Timeout = r ::
    //~ type[Good Int | Bad Str | Timeout]
    type?(w)
    let _t = wide(r ::) + wide(w)
    // The local reads as the value written, as after any assignment.
    let _l: Good Int | Bad Str | Timeout = Timeout {}
    _l = r ::
    //~ type[Good Int | Bad Str]
    type?(_l)
    // A written union type.
    let _v = r :: Good Int | Bad Str | Timeout
    //~ type[Good Int | Bad Str | Timeout]
    type?(_v)
    return r ::
}

fn no_collapse() [] -> Int {
    //~ error[qual-retype:missing-arms]
    let n: Int = both() ::
    //~ error[qual-retype:missing-arms]
    let m = both() :: Int
    //~ error[type-union:no-whole]
    return n + m + takes(both() ::)
}

fn enters() [] -> Int | Str {
    let _u = 3 :: Int | Str
    //~ type[Int | Str]
    type?(_u)
    return 4
}

type IntOrStr = Int | Str

//--- the_subject_type_ranks_the_overloads
struct A {}
struct B {}
struct C {}

// One overload per union instance: `f(A | B)` beside `f(A | B | C)` would be two on `AnyABC`
// [fn-overload-same-union], so the second takes the payload.
fn f(x: A | B) [] -> Int { return 1 }
fn f(x: C) [] -> Str { return "c" }

fn ab() [] -> A | B { return A {} }

fn picks() [] -> None {
    let _i = f(ab())
    //~ type[Int]
    type?(_i)
    let _s = f(C {})
    //~ type[Str]
    type?(_s)
}

type AnyABC = A | B | C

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

type IntOrStr = Int | Str

//--- what_a_conversion_refuses
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
struct Timeout {}
type Waited = Good Int | Bad Str | Timeout

fn read() [] -> Result<Int, Str> { return Ok(1) }

fn refused(xs: List<Int>, ys: List<Result<Int, Str>>) [] -> None {
    let r = read()
    //~ error[qual-retype:no-expected]
    let _z = r ::
    //~ error[qual-retype:missing-arms]
    let _m: Result<Int> = r ::
    //~ error[qual-retype:missing-arms]
    let _k = r :: Result<Int, Timeout>
    // Qualifiers must be proven: a keep list, never a conversion.
    //~ error[qual-retype:not-carried]
    let _l = xs :: NonEmpty List<Int>
    //~ error[qual-retype:container]
    let _c = ys :: List<Good Int | Bad Str | Timeout>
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

type AnyListStrInt = Mut List<Int> | Str | Int

