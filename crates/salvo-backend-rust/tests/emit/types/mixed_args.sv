// [rs-mixed-arg] A slot bound arm by arm over a mixed union, at a callee
// whose variable occurs only at top-level lent parameters, renders the
// variable as the borrowed element and lends each argument as a borrow of
// its arm's value; a callee holding the variable in a container takes the
// union. Run data: `types/mixed_unions.sv`.

//--- a_top_level_slot_lends_each_arm_as_the_element
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ emits: crate::std_core_union::eq::<&str>(Some(match &u { crate::unions::Union2::U1(__a_) => *__a_, crate::unions::Union2::U2(__a_) => __a_.as_str() }), Some(match &w {
    println(eq(u, w))
}

//--- an_implicit_fill_over_the_union_lends_each_arm_as_the_element
// The fill `?eq` takes (std's `eq`) is called over the union `same` is
// given: each argument a borrow of its arm's value.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool {
    return eq(a, b)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ emits: crate::same::<crate::unions::Union2<&str, String>>(match &(u) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(&**__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(&**__v_) }, match &(w) {
    //~ emits: &mut |mut __i0_, mut __i1_| -> bool {
    //~|         crate::std_core_union::eq::<&str>(Some(match __i0_ { crate::unions::Union2::U1(__a_) => __a_, crate::unions::Union2::U2(__a_) => __a_ }), Some(match __i1_ { crate::unions::Union2::U1(__a_) => __a_, crate::unions::Union2::U2(__a_) => __a_ }), &mut |__a0_: &str, __a1_: &str| (&__a0_[..] == &__a1_[..]))
    println(same(u, w))
}

//--- a_container_beside_the_slot_takes_the_union
// `contains` holds `T` in its list: `T` is the union for the whole callee,
// a single arm's value wrapped into its arm. Its `?Eq<T>` fill's parameters
// are written without the arms' projections (`Str | Str`), so each arm is
// borrowed in a form that takes either.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let ms = Mut List(get(xs, 0) ?: label(0))
    let u = get(xs, 5) ?: label(3)
    //~ emits: crate::std_core_list::contains::<crate::unions::Union2<&str, String>>(&ms, match &(u) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(&**__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(&**__v_) },
    //~ emits: crate::std_core_union::eq::<&str>(Some(match __i0_ { crate::unions::Union2::U1(__a_) => __a_, crate::unions::Union2::U2(__a_) => __a_ }),
    println(contains(ms, u))
    //~ emits: crate::std_core_list::contains::<crate::unions::Union2<&str, String>>(&ms, crate::unions::Union2::U2(&crate::label(4i32)),
    println(contains(ms, label(4) ::))
}

//--- an_unslotted_variable_bound_to_a_mixed_union_is_the_union
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn count_all<T>(xs: List<T>) -> Int {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let ms = Mut List(get(xs, 9) ?: label(3))
    //~ emits: crate::count_all::<crate::unions::Union2<&str, String>>(&ms)
    println(count_all(ms))
}

//--- an_optional_mixed_value_keeps_its_none
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "b")
    let c = size(xs) > 5
    let o = if c { None } else { get(xs, 0) ?: label(0) }
    let none = if !c { None } else { get(xs, 9) ?: label(9) }
    //~ emits: crate::std_core_union::eq::<crate::unions::Union2<&str, String>>(match &(o) { Some(crate::unions::Union2::U1(__v_)) => Some(crate::unions::Union2::U1(&**__v_)), Some(crate::unions::Union2::U2(__v_)) => Some(crate::unions::Union2::U2(&**__v_)), None => None }
    println(eq(o, none))
}

//--- a_fn_value_over_the_union_keeps_the_union
// `?to_str` is filled over the union (each arm dispatched), so `T` is the
// union for the whole callee and each argument is lent as it.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn twin<T>(a: T in ?r, b: T in ?r, ?to_str: (T) -> Str) -> Str {
    return "${to_str(a)}/${to_str(b)}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ emits: crate::twin::<crate::unions::Union2<&str, String>>(match &(u) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(&**__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(&**__v_) }, match &(w) {
    println(twin(u, w, to_str = (x) -> "${x}"))
    //~ emits: crate::twin::<crate::unions::Union2<&str, String>>(match &(u) { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(&**__v_), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(&**__v_) }, crate::unions::Union2::U2(&crate::label(4i32)),
    println(twin(u, label(4), to_str = (x) -> "${x}"))
}

//--- a_bare_variable_beside_a_slot_bound_arm_by_arm_is_refused
// No rendering lends the union and its arms' element together.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn hp_or<T>(a: (T in ?r)?, d: T, f: (x: T) -> Int) -> Int {
    if a is None { return f(d) }
    return f(a)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ refused[rs-mixed-arg:arms]
    println(hp_or(u, w, (p) -> size(p) over *))
}

//--- a_mixed_value_at_an_optional_slot_over_the_union_is_refused
// `?eq` is filled over the union, so `T` is the union, and `b: in ?r
// T?` would need it copied into an option.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn longer<T>(a: T in ?r, b: (T in ?r)?, ?eq: (T, T) -> Bool) -> Bool {
    return eq(a, b)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ refused[rs-mixed-arg:arms]
    println(longer(u, w ::))
}

//--- a_set_of_mixed_values_is_refused
// [rs-generic-proj] `Mut Set(w)` keeps `?hash`, a closure over the union
// that reaches `xs`, past the call (the Kotlin backend runs it: run data
// `types/mixed_unions.sv`).
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ refused[rs-generic-proj:shape]
    let s = Mut Set(w)
    println(contains(s, u))
}
