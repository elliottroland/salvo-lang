// Mixed unions (`proj(xs) Str | Str`): a view's arm and an owned arm of one
// type, compared and handed on as the value their arm holds.

//--- a_mixed_value_at_an_element_variable_is_its_arms_value
// [kt-mixed-arg] [proj-mixed-eq] std's `eq` binds `T := Str`: each mixed
// argument is passed as its arm's value, so a view of `"#3"` equals an
// owned `"#3"`; the fill for `same`'s `?eq` does the same inside.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool {
    return eq(a, b)
}

fn pick(xs: List<Str>, i: Int) -> proj(xs) Str | Str | None => xs {
    if i > 5 { return None }
    return get(xs, i) ?: label(i)
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    //~ emits: salvo.std.core.basic.eq__TOpt_TOpt_((((u) as salvo.Union2<*, *>).value as String), (((w) as salvo.Union2<*, *>).value as String),
    println(eq(u, w))
    //~ emits: salvo.main.same(u, w, fun(__i0_: salvo.Union2<String, String>, __i1_: salvo.Union2<String, String>): Boolean {
    //~|         return salvo.std.core.basic.eq__TOpt_TOpt_((((__i0_) as salvo.Union2<*, *>).value as String), (((__i1_) as salvo.Union2<*, *>).value as String),
    println(same(u, w))
    //~ emits: salvo.std.core.basic.eq__TOpt_TOpt_((((o) as salvo.Union2<*, *>?)?.value as String?),
    let o = pick(xs, 0)
    println(eq(o, pick(xs, 9)))
}

//--- a_mixed_value_at_a_union_variable_keeps_its_wrapper
// [kt-mixed-arg] `contains<Str | Str>` and `twin`, whose `?to_str` is
// filled over the union, hold `T` as the union: the wrapper is passed.
fn label(n: Int) [] -> Str {
    return "#${n}"
}

fn twin<T>(a: proj(?r) T, b: proj(?r) T, ?to_str: (T) -> Str) -> Str {
    return "${to_str(a)}/${to_str(b)}"
}

fn main() [use] {
    use StdConsole()
    let xs = List("a", "#3")
    let u = get(xs, 1) ?: label(1)
    let w = get(xs, 5) ?: label(3)
    let ms: Mut List<proj(xs) Str | Str> = Mut List()
    add(ms, get(xs, 1) ?: unreachable!())
    //~ emits: salvo.std.core.list.contains(ms, w,
    println(contains(ms, w))
    //~ emits: salvo.main.twin(u, w,
    println(twin(u, w))
}
