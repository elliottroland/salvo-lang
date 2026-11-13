// [assign-tuple] [ast-print] A tuple of places prints as written: the long
// form as a tuple, the short form `p.(a, b)` as a base and its field names,
// spaced as any tuple is; a line too wide breaks the right side.

fn swap(p: Mut Point, cursor: Mut Cursor) -> None {
    (p.x, p.y) = (p.y, p.x)
    p.(x, y) = (1, 2)
    cursor.(str, pos) = (
        a_rather_long_name_for_a_string_that_goes_on_and_on,
        0 as! Idx(a_rather_long_name_for_a_string_that_goes_on_and_on)
    )
    ((a, _), b) = ((1, 2), 3)
}
