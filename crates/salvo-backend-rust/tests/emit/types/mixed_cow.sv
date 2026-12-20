// [rs-proj-mixed] A value borrowed on one path and owned on another (`Str in
// (xs | None)`) is a `std::borrow::Cow`: `Borrowed` where the path gave a
// view, `Owned` where it gave an owned value, lent as the `&T` it holds.
// Run data: `types/mixed_unions.sv`.

//--- a_pick_with_a_computed_default_is_a_cow
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn take(s: Str) [] -> Int {
    return size(s)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    //~ emits: let mut u: std::borrow::Cow<'_, str> = {
    //~ emits: std::borrow::Cow::Borrowed(__kept1_)
    //~ emits: std::borrow::Cow::Owned(crate::label(1i32))
    let u = get(xs, 1) ?: label(1)
    //~ emits: crate::take(&*u)
    println(take(u))
}

//--- a_list_of_mixed_values_holds_cows
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("a", "#3")
    let w = get(xs, 5) ?: label(3)
    //~ emits: let mut ms = crate::std_core_list::List_Mut_new::<std::borrow::Cow<'_, str>>({
    let ms = Mut List(get(xs, 1) ?: label(0))
    //~ emits: crate::std_core_list::add_platform_(&mut ms, std::borrow::Cow::Owned(crate::label(4i32)));
    add(ms, label(4))
    //~ emits: crate::std_core_list::contains::<std::borrow::Cow<'_, str>>(&ms, &*w,
    println(contains(ms, w))
}

//--- a_set_of_mixed_values_is_refused
// [rs-generic-proj] `Mut Set(w)` keeps `?hash`, a closure over the value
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
