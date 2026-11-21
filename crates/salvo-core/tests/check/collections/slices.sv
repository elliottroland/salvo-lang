// [col-slice] [place] [type-array] A slice is a projection of a run of an
// array: the range step `arr[a..b]` and `slice`, read-only from a plain
// root and writable from a `Mut` one, never resized, poisoned by a shape
// change of its root, and two of them proven apart before both are written.

//--- the_range_step_is_typed_by_its_root
fn main() -> None {
    let fixed: Array<Int> = array_of(1, 2, 3, 4)
    let a = fixed[1..3]
    //~ type[proj(fixed) Array<Int>]
    type?(a)
    let live = array_of(1, 2, 3, 4)
    let b = live[1..3]
    b[0] = 9
    //~ error[type-array:immutable-write]
    a[0] = 9
    let xs = Mut List(1, 2, 3)
    let c = slice(xs, 0, 2)
    sort(c)
    c[1] = 0
    let ys = List(1, 2, 3)
    let d = slice(ys)
    //~ type[proj(ys) Array<Int>]
    type?(d)
    let _n = size(d)
    //~ error[col-index-resolve:not-indexable]
    let _e = xs[0..1]
}

//--- a_slice_is_never_resized
fn main() -> None {
    let xs = Mut List(1, 2, 3)
    let s = slice(xs, 0, 2)
    //~ error[call-resolve:no-overload]
    add(s, 4)
}

//--- a_shape_change_of_the_root_poisons_a_slice
fn main() -> None {
    let xs = Mut List(3, 1, 2)
    let s = slice(xs, 0, 2)
    sort(s)
    add(xs, 4)
    //~ error[fate-poison:shared-root]
    sort(s)
}

//--- two_slices_are_written_in_turn_only_once_proven_apart
fn main() -> None {
    let xs = array_of(1, 2, 3, 4)
    let a = xs[0..2]
    let b = xs[2..4]
    fill(a, 0)
    //~ error[fate-poison:shared-root]
    fill(b, 1)
    let c = xs[0..2]
    let d = xs[2..4]
    if d is Disjoint(c) {
        fill(c, 0)
        fill(d, 1)
    }
    let e = xs[0..2]
    let f = xs[2..4]
    assert!(f is Disjoint(e))
    fill(e, 0)
    fill(f, 1)
}
