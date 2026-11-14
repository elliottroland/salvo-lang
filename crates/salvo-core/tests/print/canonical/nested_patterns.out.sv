// [var-let-destructure] [ast-print] A pattern after a struct field's `:`
// prints as written, nested either way, spaced as any pattern is; a
// shorthand field stays alone and a rename keeps its name. Parsed only
// (`print_tests.rs`), never checked.
fn f(seg: Segment, pins: List<Pin>) {
    let { from: { x, y: _ }, to: { y }, label: l } = seg
    let (n, { first: { x: px }, second: (flag, _) }) = pair
    for { at: (r, c), name } in pins {
        println(name)
    }
}
