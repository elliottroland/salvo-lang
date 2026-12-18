// [type-union-open-never] A tag applied with no expected type, whose union has arguments the
// payload does not fix, is the one-arm subset of the union with `Never` for each of them
// (an empty row for a row parameter). It widens through the ordinary union conversion; a
// generic parameter it meets takes `Never` as the bottom of a join; a local's type never widens.

//--- the_inferred_type_of_a_tag
type Either<A, B> = Left A | Right B

fn main() -> None {
    let _e = Err "hello"
    type!(_e: Result<Never, Str>.Err)
    let _o = Ok 3
    type!(_o: Result<Int, Never>.Ok)
    // A row that holds nothing is the same type as the one left out.
    type!(_o: Result<Int>.Ok)
    let _r = Right "r"
    type!(_r: Either<Never, Str>.Right)
    let _l = Left 1
    type!(_l: Either<Int, Never>.Left)
}

//--- the_value_widens_where_a_type_is_written
type Either<A, B> = Left A | Right B

fn fail() -> Result<Int, Str> {
    let e = Err "a"
    return e
}

fn succeed() -> Result<Int, Str> {
    let o = Ok 3
    return o
}

fn takes(r: Result<Int, Str>) -> Int => r {
    return 1
}

fn either(e: Either<Int, Str>) -> Int => e {
    return 1
}

fn main() -> None {
    let _a: Result<Int, Str> = fail()
    let _b: Result<Int, Str> = succeed()
    let e = Err "x"
    let _n = takes(e)
    let _m = either(Right "y")
    let w = Right "z"
    let _k: Either<Int, Str> = w
    let _q: Either<Str, Str> = Left "s"
}

//--- a_wrong_widening_is_still_refused
fn takes(r: Result<Int, Str>) -> Int => r {
    return 1
}

fn main() -> None {
    let e = Err 3
    //~ error[call-resolve:no-overload]
    let _n = takes(e)
}

//--- a_generic_parameter_takes_never_alone
fn takes<T>(r: Result<T, Str>) -> Int => r {
    return 1
}

fn unwrap<T>(r: Result<T, Str>) -> T => r {
    return when r {
        is Ok v { v }
        is Err _ { unreachable!() }
    }
}

fn main() -> None {
    let _a = takes(Err "x")
    let _d = unwrap(Err "x")
    type!(_d: Never)
}

//--- never_is_the_bottom_of_a_join_in_either_order
fn or_else<T>(r: Result<T, Str>, d: T) -> T => r, !d {
    return when r {
        is Ok v { v }
        is Err _ { d }
    }
}

fn or_first<T>(d: T, r: Result<T, Str>) -> T => !d, r {
    return when r {
        is Ok v { v }
        is Err _ { d }
    }
}

fn main() -> None {
    let _a = or_else(Err "x", 3)
    type!(_a: Int)
    let _b = or_first(3, Err "x")
    type!(_b: Int)
    let _c = or_else(Ok 4, 3)
    type!(_c: Int)
}

//--- a_payload_of_several_parts
struct Point {
    x: Int
    y: Int
}

type Shape<A, B> = Dot Point | Pair (Int, Str) | Other A | More B

fn main() -> None {
    let d = Dot Point { x: 1, y: 2 }
    type!(d: Shape<Never, Never>.Dot)
    let _p = Pair((1, "a"))
    type!(_p: Shape<Never, Never>.Pair)
    let _o = Other "s"
    type!(_o: Shape<Str, Never>.Other)
    let _w: Shape<Str, Bool> = d
}

//--- a_payload_with_an_open_type_of_its_own_is_still_open
// The payload's own type is what is undetermined: nothing says the element type.
type Box<T> = Full List<T> | Empty

fn main() -> None {
    //~ error[call-type-args:cannot-infer]
    let _l = Full List()
    let _n = Empty
    let _k: Box<Int> = Empty
    let _j: Box<Int> = Full List(1)
}

//--- a_local_does_not_widen
fn main() -> None {
    let e = Err "a"
    //~ error[var-no-widen:open-arm]
    e = Ok 3
    let _f = e
}

//--- the_annotation_holds_either_arm
fn main() -> None {
    let e: Result<Int, Str> = Err "a"
    e = Ok 3
    let _f = e
}

//--- an_expected_type_still_decides
type Outcome<T, E> = Fine T | Broke E

fn make() -> Outcome<Int, Str> {
    return Fine 3
}

fn main() -> None {
    let _r: Outcome<Int, Str> = Broke "no"
    type!(_r: Outcome<Int, Str>)
    let _s = make()
}

//--- the_same_arm_with_another_payload_is_a_plain_mismatch
fn main() -> None {
    let o = Ok 3
    // The annotation that holds both arms would not make `Ok "s"` fit.
    //~ error[var-no-widen:assign-mismatch]
    o = Ok "s"
    let _p = o
}

//--- a_generic_that_returns_its_parameter
fn id<T>(x: T) -> T => !x {
    return x
}

fn pick<T>(a: T, b: T, first: Bool) -> T => !a, !b {
    return if first { a } else { b }
}

fn main() -> None {
    let _r: Result<Int, Str> = id(Ok 3)
    let _s: Result<Int, Str> = pick(Ok 1, Err "x", false)
    let _t = id(Err "x")
    type!(_t: Result<Never, Str>.Err)
    // Two different arms in one generic's parameter have no join without a written type,
    // as two written one-arm subsets have none.
    //~ error[call-resolve:no-overload]
    let _u = pick(Ok 1, Err "x", true)
}
