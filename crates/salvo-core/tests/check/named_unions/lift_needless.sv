// [union-lift] [union-lift-needless] Wrapping a value into an arm and widening a subset or a free
// union are implicit, so a bare `::` that does only that is a warning; `::` stays for what is not
// implicit (re-wrapping the arms of one declared union as another's).

//--- a_wrap_is_implicit_so_a_bare_retype_converts_nothing
type IntOrStr = Int | Str

fn take(v: IntOrStr) -> Int { return 1 }

fn calls(n: Int) -> Int {
    let a = take(3)
    let b = take(n)
    //~ warning[union-lift:needless]
    let c = take(n ::)
    //~ warning[union-lift:needless]
    return a + b + c + take("x" ::)
}

//--- a_subset_widens_and_wraps_implicitly
type Number = Int | Long | Double
type Three = Int | Str | Bool

fn num(n: Number) -> Int { return 1 }
fn opt(n: Number?) -> Int { return 2 }
fn wide(v: Three) -> Int { return 3 }

fn calls(a: Int | Long, b: Int | Str, k: Int) -> Int {
    return num(a) + opt(a) + wide(b) + wide(k)
}

//--- a_rewrap_between_declared_unions_is_written
type Integral = Int | Long
type Wide = Int | Long | Double

fn wide(w: Wide) -> Int { return 1 }

fn calls(i: Integral) -> Int {
    //~ error[call-resolve:no-overload]
    let _a = wide(i)
    return wide(i ::)
}

//--- a_retype_of_a_place_union_copies_and_is_kept
type Number = Int | Long | Double

fn widen(x: Int | Long) -> Number {
    return x ::
}

//--- a_retype_of_a_place_that_moves_is_kept
// `s ::` copies the `Str` where the bare `s` would move it: no warning.
type IntOrStr = Int | Str

fn keep(v: IntOrStr) [] -> IntOrStr => !v { return v }
fn wrap(s: Str) [] -> IntOrStr {
    return s ::
}

fn uses(s: Str) [] -> Str => !s {
    let _u = keep(s ::)
    return s
}

//--- an_exact_match_is_the_argument_s_own_type
// [fn-overload-exact] `Any` is no exact match: `Int?` and a union beat it as before. A generic
// candidate is no exact one either, so the ordinary ranking puts `pick(Code)` first.
type IntOrStr = Int | Str
type Code = "A" | Other Str

fn Any.show(v: Any) [] -> Str { return "any" }
fn show(v: Int?) [] -> Int { return 1 }
fn Any.show2(v: Any) [] -> Str { return "any" }
fn IntOrStr.show2(v: IntOrStr) [] -> Int { return 1 }
fn pick<T>(v: T) [] -> Str { return "generic" }
fn Code.pick(c: Code) [] -> Int { return 1 }
fn three() [] -> Int { return 3 }

fn uses(s: Str) [] -> None {
    let _a = show(three())
    //~ type[Int]
    type?(_a)
    let _b = show2(three())
    //~ type[Int]
    type?(_b)
    let _c = pick(s)
    //~ type[Int]
    type?(_c)
}

//--- a_row_rebuild_yields_to_a_candidate_that_fits_without
// [fn-overload-exact] The generic `row` takes the value as it is, so it wins over the one that
// would rebuild the row, as before the rebuild became implicit at a call.
struct A {}
struct B {}
type Outcome<T, ...E> = Done T ?| Fail ...E

fn row<T>(x: T) [] -> Str => !x { return "generic" }
fn Outcome.row(x: Outcome<Int, A | B>) [] -> Int => !x { return 1 }
fn wide(x: Outcome<Int, A | B>) [] -> Int => !x { return 1 }

fn uses(r: Outcome<Int, A>, q: Outcome<Int, A>) [] -> None => !r, !q {
    let _a = row(r)
    //~ type[Str]
    type?(_a)
    let _b = wide(q)
}
