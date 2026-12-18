// [option-arms] [option] `T?` nests: `Int??` is `Option<Option<Int>>`, with the values
// `None`, `Some None` and `Some (Some 3)`. `x is None` is the outer `None`, `x is Some None`
// the inner one, and `x is Int` reaches through both levels. std's `flat` takes a level off. A
// name narrowed to `Some` is tested by the arms of the whole optional, never the payload's.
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

//--- a_narrowed_optional_tests_its_own_arms
// [option-arms] A name narrowed to `Some` is that arm of its optional, as a named union's known arm
// is: `is Some` names the arm (always true, no warning) and `is None` the outer `None` it is not.
// The payload's own arms are the chain `is Some None` / `is Some Some`, a binder, `flat`, or two
// `?:`.
fn f(o: Int??) [] -> Int => o {
    if o is Some {
        if o is Some {
            //~ type[Option.Some (Int?)]
            type?(o)
        }
        //~ error[is-union:no-arm-matches]
        if o is None {
            return 1
        }
        if o is Some None {
            return 2
        }
        //~ type[Option.Some Option.Some Int]
        type?(o)
        if o is Some Some n {
            return n
        }
    }
    return 0
}

fn g(o: Int??) [] -> Int => o {
    if o is Some {
        if o is Some Some {
            //~ type[Option.Some Option.Some Int]
            type?(o)
            return 1
        }
        //~ type[Option.Some None]
        type?(o)
        //~ error[is-union:no-arm-matches]
        if o is Some Some {
            return 2
        }
    }
    return 0
}

fn h(o: Int??) [] -> Int => o {
    if o is Some {
        let Some inner = o
        //~ type[Int?]
        type?(inner)
        let one = o.flat()
        //~ type[Int?]
        type?(one)
        if o is Some inner2 {
            return (inner ?: 0) + (inner2 ?: 0) + (one ?: 0)
        }
    }
    return (o ?: None) ?: 4
}

fn k(o: Int??) [] -> Int => o {
    if o !is Some {
        return 0
    }
    // The other side of an always-true test holds nothing.
    if o !is Some {
        return 1
    }
    //~ type[Option.Some (Int?)]
    type?(o)
    return (o ?: None) ?: 2
}

// A chain reaches as deep as it is written, one level per `Some`.
fn t(o: Int???) [] -> Int => o {
    if o is Some {
        if o is Some Some None {
            return 1
        }
        if o is Some None {
            return 2
        }
        //~ type[Option.Some (Option.Some (Int?))]
        type?(o)
        if o is Some Some Some {
            return 3
        }
    }
    return 0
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

//--- a_narrowed_optional_when_names_its_own_arms
// [when-own-arm] A `when` over a name narrowed to `Some` names the arms of the name's own union, as an `is`
// test does: `is Some` is the arm (its binder the payload), `is None` is not an arm it holds, and the
// payload's arms are the chain (`is Some None`, `is Some Some n`) or a type the payload holds
// (`is Int n`, as `o is Int` reaches through).
fn whole(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some s {
            //~ type[Int?]
            type?(s)
            s ?: 1
        }
    }
}

fn own_arm_only(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some s { s ?: 1 }
        //~ error[when-exhaustive:dead-branch]
        is None { 2 }
    }
}

fn payload_arms_are_not_the_arms(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    //~ error[when-exhaustive:missing-arms]
    return when o {
        is Int n { n }
        //~ error[when-exhaustive:dead-branch]
        is None { 2 }
    }
}

fn chains(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some Some n {
            //~ type[Int]
            type?(n)
            n
        }
        is Some None { 2 }
    }
}

fn a_type_head(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Int n { n }
        is Some None { 2 }
    }
}

fn the_name_stays_its_arm(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some Some _ {
            //~ type[Option.Some (Int?)]
            type?(o)
            1
        }
        is Some None { 2 }
    }
}

fn a_missing_chain(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    //~ error[when-exhaustive:missing-arms]
    return when o {
        is Some Some n { n }
    }
}

fn the_chain_twice(o: Int??) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some Some n { n }
        //~ error[when-exhaustive:dead-branch]
        is Some Some m { m }
        is Some None { 2 }
    }
}

fn a_deeper_subject(o: Int???) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some Some n { n ?: 5 }
        is Some None { 2 }
    }
}

fn a_deeper_chain(o: Int???) [] -> Int => o {
    if o is None {
        return 0
    }
    return when o {
        is Some Some Some n { n }
        is Some Some None { 2 }
        is Some None { 3 }
    }
}

//--- a_when_over_a_nested_optional_reaches_its_levels
// [when-chain] A `when` over a nested optional names the chain of `Some`s a test does, to the depth
// it is written, and is exhaustive over the chained arms.
fn two_levels(x: Int??) [] -> Int => x {
    return when x {
        is Some Some n {
            //~ type[Int]
            type?(n)
            n
        }
        is Some None { 1 }
        is None { 2 }
    }
}

fn two_levels_by_binder(x: Int??) [] -> Int => x {
    return when x {
        is Some inner { inner ?: 1 }
        is None { 2 }
    }
}

fn a_type_reaches(x: Int??) [] -> Int => x {
    return when x {
        is Int n { n }
        is Some None { 1 }
        is None { 2 }
    }
}

fn three_levels(x: Int???) [] -> Int => x {
    return when x {
        is Some Some Some n { n }
        is Some Some None { 1 }
        is Some None { 2 }
        is None { 3 }
    }
}

fn a_missing_inner_none(x: Int???) [] -> Int => x {
    //~ error[when-exhaustive:missing-arms]
    return when x {
        is Some Some Some n { n }
        is Some None { 2 }
        is None { 3 }
    }
}

fn a_missing_outer_none(x: Int??) [] -> Int => x {
    //~ error[when-exhaustive:missing-arms]
    return when x {
        is Some Some n { n }
        is Some None { 1 }
    }
}

fn a_head_twice(x: Int??) [] -> Int => x {
    return when x {
        is Some None { 1 }
        //~ error[when-exhaustive:dead-branch]
        is Some None { 2 }
        is Some Some n { n }
        is None { 3 }
    }
}

fn the_whole_arm_after_a_chain(x: Int??) [] -> Int => x {
    return when x {
        is Some Some n { n }
        is Some { 1 }
        is None { 2 }
    }
}

fn the_arm_whole_covers_its_chains(x: Int??) [] -> Int => x {
    return when x {
        is Some { 1 }
        //~ error[when-exhaustive:dead-branch]
        is Some None { 2 }
        is None { 3 }
    }
}

fn a_branch_names_the_level_it_narrows_to(x: Int??) [] -> Int => x {
    return when x {
        is Some Some n { n }
        is Some None {
            //~ type[Int??]
            type?(x)
            1
        }
        is None { 2 }
    }
}
