// [option-arms] [option] `T?` nests: `Int??` is `Option<Option<Int>>`, with the values
// `None`, `Some None` and `Some (Some 3)`. `x is None` is the outer `None`, `x is Some None`
// the inner one, and `x is Int` reaches through both levels. std's `flat` takes a level off.
// The checker keeps the levels apart everywhere a flat view would merge them: a join, a
// conversion, a call, a generic `T?` at an optional `T`. (Code generation refuses a nested
// optional on Rust until N13c; Kotlin runs them: `run/named_unions/nested_option.sv`.)

//--- the_values_of_a_nested_optional
fn f(x: Int?) [] -> Int => x {
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = Some(Some 3)
    let d: Int?? = 3
    let e: Int?? = Some x
    //~ type[Int??]
    type?(e)
    let _s = Some None
    //~ type[None?]
    type?(_s)
    let _all = List<Int??>(a, b, c, d, e)
    return 0
}

//--- none_is_the_outer_level_and_some_none_the_inner
fn f(x: Int??) [] -> Int => x {
    if x is None {
        //~ type[None]
        type?(x)
        return 0
    }
    //~ type[Option.Some (Int?)]
    type?(x)
    return 1
}

fn g(x: Int??) [] -> Int => x {
    if x is Some None {
        // Read as `None`, the value would be the outer `None` wherever it is lifted back: the
        // side holding `Some None` keeps the declared type.
        //~ type[Int??]
        type?(x)
        return 0
    }
    // The inner `None` is out, the outer one is still there: the declared type is kept.
    //~ type[Int??]
    type?(x)
    return 1
}

fn h(x: Int??) [] -> Int => x {
    if x is Int x_int {
        //~ type[Option.Some Int]
        type?(x)
        return x_int
    }
    if x is Some {
        //~ type[Option.Some (Int?)]
        type?(x)
        return 2
    }
    return 3
}

fn j(x: Int??) [] -> Int => x {
    if x is Some Int {
        //~ type[Option.Some Int]
        type?(x)
        return 1
    }
    return 0
}

fn k(x: Number??) [] -> Int => x {
    if x is Int {
        //~ type[Option.Some Number.Int]
        type?(x)
        return 0
    }
    if x is Some Long {
        //~ type[Option.Some Number.Long]
        type?(x)
        return 1
    }
    return 2
}

//--- a_check_no_level_holds_is_refused
fn f(x: Int??) [] -> Int => x {
    //~ error[is-union:no-arm-matches]
    if x is Str {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    if x is Some Str {
        return 1
    }
    return 0
}

fn g(x: Int?) [] -> Int => x {
    //~ error[is-union:no-arm-matches]
    if x is Some None {
        return 1
    }
    return 0
}

//--- a_nested_optional_is_not_its_payload
fn one(x: Int?) [] -> Int => x { return 0 }

fn two(x: Int??) [] -> Int => x { return 0 }

fn f(a: Int??, b: Int?) [] -> Int => a, b {
    //~ error[call-resolve:no-overload]
    let _x = one(a)
    //~ error[var-let-infer:annotation-mismatch]
    let _z: Int? = a
    //~ error[var-let-infer:annotation-mismatch]
    let _u: List<Int?> = List<Int??>()
    // A value of the payload lifts into `Some`.
    return two(b) + two(None) + two(3)
}

//~ error[fn-syntax:return-mismatch]
fn r(a: Int??) [] -> Int? => !a { return a }

//--- joins_keep_both_levels
fn f(c: Bool, a: Int??, b: Int?) [] -> Int => a, b {
    let _j = if c { a } else { None }
    //~ type[Int??]
    type?(_j)
    let _k = if c { a } else { b }
    //~ type[Int??]
    type?(_k)
    let _o = if c { a } else { 3 }
    //~ type[Int??]
    type?(_o)
    // `None` beside a one-level optional is that optional's own.
    let _m = if c { b } else { None }
    //~ type[Int?]
    type?(_m)
    let _s = if c { Some None } else { None }
    //~ type[None?]
    type?(_s)
    return 0
}

fn g(a: Int??, c: Bool) [] -> Int => a {
    if c {
        if a is None {
            return 0
        }
    }
    // One path took the outer `None` out and the other did not.
    //~ type[Int??]
    type?(a)
    return 1
}

//--- picks_remove_the_outer_none
fn f(a: Int??) [] -> Int => a {
    let _q = a ?: 3
    //~ type[Int?]
    type?(_q)
    let _r = a ?: None
    //~ type[Int?]
    type?(_r)
    return (a ?: None) ?: 4
}

//--- flat_takes_one_level_off
fn f(a: Int??, xs: List<Int?>) [] -> Int => a, xs {
    let one = flat(a)
    //~ type[Int?]
    type?(one)
    // `get` answers a `T?`, at `T = Int?` an `Int??`.
    let at = flat(copy(xs.get(0)))
    //~ type[Int?]
    type?(at)
    return (one ?: 0) + (at ?: 0)
}

//--- a_generic_optional_at_an_optional_type
fn id<T>(x: T?) [] -> T? => !x { return x }

fn wrap<T>(x: T) [] -> T? => !x { return x }

fn absent<T>(x: T?) [] -> Bool => x { return x is None }

fn f(a: Int??, b: Int?, xs: List<Int?>) [] -> Int => a, b, xs {
    let _r = id(a)
    //~ type[Int??]
    type?(_r)
    let w = wrap(b)
    //~ type[Int??]
    type?(w)
    let _i = id(b)
    //~ type[Int?]
    type?(_i)
    let _g = copy(xs.get(0))
    //~ type[Int??]
    type?(_g)
    let _gone = absent(a) || absent(w)
    return 0
}
