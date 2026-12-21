// [ctor-sugar] A type-call's callee is a structure: qualifiers in written
// order, then the owner as a dotted path. `Foo_Bar(1)` and `Foo Bar(1)` are
// different callees, and a type in a type position is a different node from
// the call.
fn calls(xs: List<Int>) [] -> Int {
    let a = Mut Shapes.Pool(1)
    let b = Shapes.Pool<Int>()
    let c = Mut NonEmpty List(1)
    let d = Foo_Bar(1)
    let e = Foo Bar(1)
    let f: Mut Shapes.Pool<Int> = a
    let g = Heap<Int>(Int.cmp)
    return 0
}
