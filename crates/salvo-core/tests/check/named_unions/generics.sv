// [union-generic] A generic `T` binds the subset of its ceiling that its arguments hold.
// The generic body cannot make a value of `T` outside it, so the subset is sound through
// any generic. Where the uses of `T` disagree, `T` is the smallest subset every value
// flowing in fits and it must fit every position `T` flows out to; where `T` is held
// invariant the two are the same subset.

//--- identity_binds_the_subset
fn same<T>(x: T) [] -> T => !x { return x }
fn f(n: Int | Long) [] -> Int | Long => !n {
    return same(n)
}


//--- the_subset_widens_into_a_larger_result
fn same<T>(x: T) [] -> T => !x { return x }
fn f(n: Int | Long) [] -> Int | Long | Double => !n {
    return same(n)
}


//--- identity_result_is_the_subset_not_the_ceiling
fn same<T>(x: T) [] -> T => !x { return x }
fn f(n: Int | Long) [] -> Number => !n {
    return same(n)
}


//--- a_function_taking_the_ceiling_widens_the_binding
fn apply<T>(x: T, f: (T) -> T) [] -> T => !x { return f(x) }
// `f`'s result flows into `T` and its parameter accepts any `Number`: `T` is `Number`.
fn f(n: Int | Long) [] -> Number => !n {
    let g = (m: Number) -> Number { return m }
    return apply(n, g)
}


//--- the_widened_binding_does_not_fit_the_subset_result
fn apply<T>(x: T, f: (T) -> T) [] -> T => !x { return f(x) }
fn f(n: Int | Long) [] -> Int | Long => !n {
    let g = (m: Number) -> Number { return m }
    //~ error[fn-syntax:return-mismatch]
    return apply(n, g)
}


//--- two_uses_join_into_the_smallest_subset
fn two<T>(x: T, y: T) [] -> T => !x, !y { return x }
fn f(a: Int | Long, b: Double) [] -> Int | Long | Double => !a {
    return two(a, b)
}


//--- two_uses_join_into_a_subset_of_two_subsets
fn two<T>(x: T, y: T) [] -> T => !x, !y { return x }
fn f(a: Int | Long, b: Long | Double) [] -> Int | Long | Double => !a, !b {
    return two(a, b)
}


//--- a_join_is_not_the_subset_of_either_use
fn two<T>(x: T, y: T) [] -> T => !x, !y { return x }
fn f(a: Int | Long, b: Double) [] -> Int | Long => !a {
    //~ error[fn-syntax:return-mismatch]
    return two(a, b)
}


//--- a_join_fits_the_ceiling
fn two<T>(x: T, y: T) [] -> T => !x, !y { return x }
fn f(a: Int | Long, b: Double) [] -> Number => !a {
    return two(a, b)
}


//--- an_invariant_position_needs_the_same_subset
fn grow<T>(xs: Mut List<T>, x: T) [] -> None => !x { xs.add(x) }
fn f(xs: Mut List<Int | Long>, n: Int | Long) [] -> None => !n {
    grow(xs, n)
}


//--- an_invariant_position_refuses_a_wider_value
fn grow<T>(xs: Mut List<T>, x: T) [] -> None => !x { xs.add(x) }
fn f(xs: Mut List<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    grow(xs, 2.5)
}


//--- an_invariant_position_refuses_the_ceiling
fn grow<T>(xs: Mut List<T>, x: T) [] -> None => !x { xs.add(x) }
fn f(xs: Mut List<Int | Long>, n: Number) [] -> None => !n {
    //~ error[call-resolve:no-overload]
    grow(xs, n)
}


//--- an_invariant_ceiling_takes_a_subset_value
fn grow<T>(xs: Mut List<T>, x: T) [] -> None => !x { xs.add(x) }
fn f(xs: Mut List<Number>, n: Int | Long) [] -> None => !n {
    grow(xs, n)
}


//--- a_read_only_container_binds_the_subset
fn count<T>(xs: List<T>) [] -> Int { return 0 }
fn f(xs: List<Int | Long>) [] -> Int {
    return count(xs)
}

//--- explicit_type_arguments_name_the_subset
fn same<T>(x: T) [] -> T => !x { return x }
fn f(n: Int | Long) [] -> Int | Long => !n {
    return same<Int | Long>(n)
}

//--- an_explicit_subset_refuses_a_wider_argument
fn same<T>(x: T) [] -> T => !x { return x }
fn f(n: Number) [] -> Int | Long => !n {
    //~ error[call-resolve:no-overload]
    return same<Int | Long>(n)
}

//--- the_span_spread_is_retired
//~ error[union-generic:spread-retired]
fn detach<T>(v: ...T | Str) [] -> Int { return 1 }

//--- a_generic_binds_a_one_arm_subset_itself
type Verdict = Good Int | Bad Str
fn same<T>(x: T) [] -> T => !x { return x }
fn f(x: Verdict.Good) [] -> Verdict.Good => !x {
    return same(x)
}

//--- two_one_arm_subsets_join_into_the_subset_of_both
type Verdict = Good Int | Bad Str
fn two<T>(x: T, y: T) [] -> T => !x, !y { return x }
fn f(x: Verdict.Good, y: Verdict.Bad) [] -> Verdict => !x, !y {
    return two(x, y)
}

//--- a_callback_parameter_is_contravariant
fn each<T>(xs: List<T>, f: (T) -> None) [] -> None {}
fn takes_int(n: Int) [] -> None {}
fn takes_number(n: Number) [] -> None {}

fn refused(xs: List<Int | Long>) [] -> None {
    //~ error[call-resolve:no-overload]
    each(xs, takes_int)
}

fn accepted(xs: List<Int | Long>) [] -> None {
    each(xs, takes_number)
}
