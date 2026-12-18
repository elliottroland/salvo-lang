// [proj-mixed-eq] [proj-mixed] A mixed union (`Str in xs | Str`) bound
// to a type variable, run: where every occurrence of the variable is a
// top-level parameter (std's `eq`, filled for an implicit too) each
// argument is handed on as its arm's value (on Rust lent as a borrow of
// it), so a view and an owned value compare by what they hold; where the
// callee also holds the variable in a container (`contains`, `map`), or
// does not slot it, the variable is the union. Emit data
// `types/mixed_args.sv` (Rust) and `types/mixed_unions.sv` (Kotlin).

//--- a_generic_comparison_of_mixed_values_fills_its_eq
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool {
    return eq(a, b)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 1) ?: label(2)
    println(same(u, w))
    let o = get(xs, 7) ?: label(5)
    let p = get(xs, 8) ?: label(5)
    println(same(o, p))
    println(same(u, o))
    println(eq(u, w))
}
//= stdout
//= true
//= true
//= false
//= true

//--- a_view_and_an_owned_value_of_one_text_are_equal
// [proj-mixed-eq] Each arm compared as the `Str` it holds: a view of `"#3"`
// equals an owned `"#3"`.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool {
    return eq(a, b)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    println(same(u, w))
    println(eq(u, w))
    let ms = Mut List(get(xs, 1) ?: label(0))
    println(contains(ms, w))
    println(eq(u, label(3)))
    println(u == w)
    println(u != w)
}
//= stdout
//= true
//= true
//= true
//= true
//= true
//= false

//--- a_set_of_mixed_values_is_searched_by_value
// [proj-mixed-eq] A view of `"#3"` is found in a set holding an owned
// `"#3"`. Rust refuses it (`rs-generic-proj:shape`: the set keeps a
// `?hash` closure over the union; Rust emit data `types/mixed_args.sv`).
// BACKENDS: kotlin
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    let s = Mut Set(w)
    println(contains(s, u))
    println(contains(s, get(xs, 0) ?: label(4)))
}
//= stdout
//= true
//= false

//--- a_slot_over_the_union_answers_and_shows_it
// [proj-mixed] A callee whose fn value is over the mixed value (`?to_str`)
// or that answers the slot holds `T` as `Str in (xs | None)`.
// Rust: ROADMAP's open defect "`Cow` shapes rustc refuses".
// BACKENDS: kotlin
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn twin<T>(a: T in ?r, b: T in ?r, ?to_str: (T) -> Str) -> Str {
    return "${to_str(a)}/${to_str(b)}"
}

fn pick<T>(a: T in ?s, b: T in ?s) -> T in ?s {
    return b
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    println(twin(u, w, to_str = (x) -> "${x}"))
    println(twin(u, label(4), to_str = (x) -> "${x}"))
    println(twin(u, get(xs, 0) ?: unreachable!(), to_str = (x) -> "${x}"))
    let k = pick(u, w)
    println(k)
}
//= stdout
//= #3/#3
//= #3/#4
//= #3/a
//= #3

//--- a_list_of_mixed_values_is_searched_for_one
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ms = Mut List(get(xs, 0) ?: label(0))
    add(ms, label(3))
    let u = get(xs, 5) ?: label(3)
    println(contains(ms, u))
    let v = get(xs, 0) ?: label(3)
    println(contains(ms, v))
    println(contains(ms, get(xs, 0) ?: unreachable!() ::))
    println(contains(ms, label(3)))
    println(contains(ms, label(4)))
}
//= stdout
//= true
//= true
//= true
//= true
//= false

//--- a_mixed_value_is_shown_through_its_to_str
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn show<T>(x: T, ?to_str: (T) -> Str) [Console] -> None {
    println(to_str(x))
}

fn show_all<T>(xs: List<T>, ?to_str: (T) -> Str) [Console] -> None {
    for x in xs { println(to_str(x)) }
}

fn count_all<T>(xs: List<T>) -> Int {
    return size(xs)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let u = get(xs, 0) ?: label(1)
    let w = get(xs, 9) ?: label(2)
    show(u, to_str = (x) -> "${x}")
    show(w, to_str = (x) -> "${x}")
    let ms = Mut List(u)
    add(ms, w)
    show_all(ms, to_str = (x) -> "${x}")
    println(count_all(ms))
}
//= stdout
//= a
//= #2
//= a
//= #2
//= 2

//--- a_place_in_a_list_of_mixed_values_is_the_element
// [proj-mixed] `second`'s place of an element of a list of mixed values
// is read as the `Str in (xs | None)` it holds.
// Rust: ROADMAP's open defect "`Cow` shapes rustc refuses".
// BACKENDS: kotlin
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn second<T>(xs: List<T>) -> (T in xs)? => xs {
    return get(xs, 1)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let ms = Mut List(get(xs, 7) ?: label(3))
    add(ms, get(xs, 1) ?: unreachable!() ::)
    let s = second(ms) ?: label(7)
    println("${s}")
    add(ms, label(4))
    let t = second(ms)
    if t is Some t_some { println("${t_some}") } else { println("none") }
    let one = Mut List(get(xs, 9) ?: label(1))
    println("${second(one) ?: label(9)}")
}
//= stdout
//= b
//= b
//= #9

//--- mixed_values_of_a_struct_compare_by_its_eq
// [proj-mixed-eq] std's `eq` given the struct's `eq` compares the arms'
// values.
struct P { hp: Int }

fn eq(a: P, b: P) -> Bool {
    return a.hp == b.hp
}

fn mk(n: Int) -> P {
    return P { hp: n }
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool {
    return eq(a, b)
}

fn main() [use] {
    use StdConsole()
    let squad = List(P { hp: 1 }, P { hp: 2 })
    let u = get(squad, 1) ?: mk(1)
    let w = get(squad, 7) ?: mk(2)
    println(same(u, w))
    println(eq(u, w))
    let ms = Mut List(u)
    add(ms, mk(5))
    println(contains(ms, mk(5)))
    println(contains(ms, mk(6)))
}
//= stdout
//= true
//= true
//= true
//= false

//--- an_optional_mixed_value_compares_by_value
// [proj-mixed-eq] An optional mixed value compares by the value it holds.
// Rust: ROADMAP's open defect "`Cow` shapes rustc refuses".
// BACKENDS: kotlin
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let c = size(xs) > 5
    let o = if c { None } else { get(xs, 0) ?: label(0) }
    let none = if !c { None } else { get(xs, 0) ?: label(9) }
    let owned = if c { None } else { get(xs, 4) ?: label(4) }
    let again = if c { None } else { get(xs, 4) ?: label(4) }
    println(eq(o, none))
    println(eq(o, o))
    println(eq(owned, again))
}
//= stdout
//= false
//= true
//= true

//--- a_named_value_enters_a_value_owned_on_some_path_and_stays
// [proj-mixed] [rs-proj-mixed] A named value given to a `Str in (xs |
// None)` stays where it is: the name is read after it (on Rust, the `Cow`
// owns a copy).
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "b")
    let d = label(1)
    let w: Str in (xs | None) = d
    println(d)
    println(w)
    let c = size(xs) > 1
    let j = if c { get(xs, 0) ?: unreachable!() } else { d }
    println(j)
    println(d)
}
//= stdout
//= #1
//= #1
//= a
//= #1

//--- a_mixed_value_interpolates_and_is_given_to_a_call
// [proj-mixed] A value borrowed on one path and owned on another (`Str in
// (xs | None)`) is a `Str`: an interpolation prints it and a call taking a
// `Str` takes it.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn take(s: Str) [] -> Int {
    return size(s)
}

fn main() [use] {
    use StdConsole()
    let xs = List("abc", "d")
    let u = get(xs, 0) ?: label(1)
    let w = get(xs, 5) ?: label(22)
    println("${u} ${w}")
    println(take(u))
    println(take(w))
}
//= stdout
//= abc #22
//= 3
//= 3
