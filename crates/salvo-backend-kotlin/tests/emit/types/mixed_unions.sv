// [proj-mixed] A value borrowed on one path and owned on another (`Str in
// (xs | None)`) is a projection, and a projection on the JVM is the value
// itself: the mixed value is a `String`, compared and handed on as one.

//--- a_mixed_value_is_its_value
// [proj-mixed-eq] A view of `"#3"` equals an owned `"#3"`: both are the
// `String`, so std's `eq` and the fill for `same`'s `?eq` compare strings.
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
    //~ emits: salvo.std.core.console.println__T_(__handle__2_, ((u) == (w)),
    println(eq(u, w))
    //~ emits: salvo.main.same(u, w, { __a0_, __a1_ -> ((__a0_) == (__a1_)) })
    println(same(u, w))
    let ms = Mut List(get(xs, 1) ?: label(0))
    //~ emits: salvo.std.core.list.contains(ms, w,
    println(contains(ms, w))
}
