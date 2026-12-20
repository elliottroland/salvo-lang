// [option-arms] `Option` is std's named union `type Option<T>(s) = Some (T in s) ?| None`, and
// `T?` is its sugar: `Int?` is `Option<Int>`, the root left out (or `None`), and `(Str in xs)?`
// is `Option<Str>(xs)`. `Some` stays the name of the arm, for construction and for tests (`Some
// None`, `is Some`). `None` is read by the expected type: `Option`'s arm, or the void value
// (`Ok None` into `Result<None, E>`). [fn-overload-rank] A plain value that reaches a named
// union and an `Option` by a conversion each is ambiguous between them; the payload's own type
// still beats its optional.

//--- t_question_is_option_by_its_name
fn f(a: Int?, b: Option<Int>, c: Option<Int>(None)) [] -> Int => a, b, c {
    type!(b: Int?)
    type!(c: Int?)
    type!(a: Option<Int>)
    //~ type[Int?]
    type?(b)
    return 0
}

//--- a_rooted_option_is_an_optional_of_the_projection
fn f(xs: List<Str>) [] -> Int => xs {
    let p: Option<Str>(xs) = get(xs, 0)
    //~ type[(Str in xs)?]
    type?(p)
    type!(p: (Str in xs)?)
    return size(p ?: "")
}

fn g(xs: List<Str>) [] -> Option<Str>(xs) => xs {
    return get(xs, 1)
}

fn h(xs: List<Str>) [] -> (Str in xs)? => xs {
    return g(xs)
}

//--- a_value_that_may_be_owned_is_no_option
// `Str in (xs | None)` is a `Str` that may be owned: never absent, so not an `Option`.
fn f(xs: List<Str>) [] -> Int => xs {
    let q: Str in (xs | None) = get(xs, 0) ?: "x"
    //~ error[proj-root-slot:mismatch]
    let _o: Option<Str>(xs) = q
    return size(q)
}

//--- some_stays_the_arm_name
fn f(x: Int??) [] -> Int => x {
    let a: Int?? = Some None
    let b: Int?? = Some(Some 3)
    if x is Some None {
        return 0
    }
    if x is Some {
        //~ type[Option.Some (Int?)]
        type?(x)
        return 1
    }
    let _all = List<Int??>(a, b)
    return 2
}

//--- none_is_read_by_the_expected_type
fn void_ok() [] -> Result<None, Str> {
    let r: Result<None, Str> = Ok None
    //~ type[Result<None, Str>]
    type?(r)
    return r
}

fn inner_none() [] -> Int?? {
    // The inner level: `Option.None` held by the outer `Some`.
    let x: Int?? = Some None
    //~ type[Int??]
    type?(x)
    return x
}

fn outer_none() [] -> Int?? {
    return None
}

//--- a_union_and_an_optional_are_ambiguous_for_a_plain_value
type Number = Int | Long

fn Number.f(n: Number) [] -> Int => n {
    return 1
}

fn f(n: Int?) [] -> Int => n {
    return 2
}

fn Int.g(n: Int) [] -> Int => n {
    return 1
}

fn g(n: Int?) [] -> Int => n {
    return 2
}

fn calls() [] -> Int {
    //~ error[fn-overload-ambiguous:call]
    let a = f(1)
    let b = g(1)
    //~ type[Int]
    type?(b)
    return a + b
}

//--- an_option_root_is_checked_as_written
fn f(xs: List<Str>, ys: List<Str>) [] -> Int => xs, ys {
    //~ error[qual-depend:no-value-args]
    let _p: Option<Str>(xs, ys) = get(xs, 0)
    //~ error[proj-root-slot:not-a-value]
    let _q: Option<Str>(zz) = get(xs, 0)
    return 0
}
