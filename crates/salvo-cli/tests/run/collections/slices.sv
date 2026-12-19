// [col-slice] [place] [proj-disjoint] Slices of arrays and lists on both
// backends: reads, writes through a `Mut` slice, in-place `sort`, `reverse`,
// `fill` and `swap` changing the root, a recursive merge sort over the two
// halves `split_at` answers, proven disjoint, its clamping of an index outside the array, `Disjoint` on overlapping and separate slices,
// and a slice of a list passed where an `Array<T>` is expected.

//--- slices_view_and_change_their_root
struct P canbe Mut { hp: Int }

fn merge(xs: Mut Array<Int>, mid: Int) -> None => xs: Mut {
    let tmp = copy(xs)
    let i = 0
    let j = mid
    let k = 0
    while k < size(xs) {
        if j >= size(tmp) || (i < mid && tmp[i] <= tmp[j]) {
            xs[k] = tmp[i]
            i = i + 1
        } else {
            xs[k] = tmp[j]
            j = j + 1
        }
        k = k + 1
    }
}

fn merge_sort(xs: Mut Array<Int>) -> None => xs: Mut {
    if size(xs) < 2 {
        return
    }
    let mid = size(xs) / 2
    let { left, right } = split_at(xs, mid)
    merge_sort(left)
    merge_sort(right)
    merge(xs, mid)
}

fn total(xs: Array<Int>) -> Int {
    let t = 0
    for x in xs {
        t = t + x
    }
    return t
}

fn main() [use] {
    use StdConsole()
    let scores = Mut List(5, 2, 9, 1, 7, 3)
    merge_sort(slice_all(scores))
    println(to_str(scores))
    println(total(slice(scores, 1, 3)))
    let a = array_of(1, 2, 3, 4, 5)
    println(disjoint(a[0..3], a[3..5]))
    println(disjoint(a[0..3], a[2..4]))
    println(disjoint(a[1..1], a[0..5]))
    println(disjoint(a[0..2], array_of(1, 2)))
    reverse(a[1..4])
    println(to_str(a))
    fill(a[0..2], 0)
    println(to_str(a))
    swap(a, 0, 4)
    println(to_str(a))
    let ps = array_of(Mut P { hp: 1 }, Mut P { hp: 2 })
    fill(ps, Mut P { hp: 3 })
    ps[0].hp = 9
    println(ps[1].hp)
    let inner = a[1..5]
    let deeper = inner[1..3]
    deeper[0] = 42
    println(to_str(a))
    println(size(deeper))
}
//= stdout
//= [1, 2, 3, 5, 7, 9]
//= 5
//= true
//= false
//= true
//= true
//= [1, 4, 3, 2, 5]
//= [0, 0, 3, 2, 5]
//= [5, 0, 3, 2, 0]
//= 3
//= [5, 0, 42, 2, 0]
//= 2

//--- a_range_out_of_bounds_traps
fn main() [use] {
    use StdConsole()
    let xs = array_of(1, 2, 3)
    let n = size(xs) + 1
    let s = xs[1..n]
    println(size(s))
}
//= trap index out of range at main:5:13

//--- a_reversed_range_traps
fn main() [use] {
    use StdConsole()
    let xs = Mut List(1, 2, 3)
    let s = slice(xs, 2, 1)
    println(size(s))
}
//= trap index out of range at main:4:13

//--- split_at_clamps_an_index_outside_the_array
// [col-slice] [proj-disjoint] `split_at` takes any `Int`: at 0 or at the
// size one half is empty, and a negative index or one past the end is
// clamped to those, so both halves stay writable at once.
fn show(xs: Mut Array<Int>, at: Int) [Console] -> None => xs: Mut {
    let { left, right } = split_at(xs, at)
    fill(left, 0)
    fill(right, 1)
    println("${at}: ${size(left)} ${size(right)} ${to_str(xs)}")
}

fn main() [use] {
    use StdConsole()
    let xs = array_of(5, 6, 7)
    show(xs, 0)
    show(xs, size(xs))
    show(xs, -2)
    show(xs, 9)
    show(xs, 1)
}
//= stdout
//= 0: 0 3 [1, 1, 1]
//= 3: 3 0 [0, 0, 0]
//= -2: 0 3 [1, 1, 1]
//= 9: 3 0 [0, 0, 0]
//= 1: 1 2 [0, 1, 1]

//--- both_fields_of_a_split_at_one_call
// [fate-elem-distinct] [qual-depend-field] A `Split`'s halves read as fields
// at one call: the sibling claim proves them apart, and both are written.
fn both(a: Mut Array<Int>, b: Mut Array<Int>) -> None => a: Mut, b: Mut {
    fill(a, 0)
    fill(b, 1)
}

fn main() [use] {
    use StdConsole()
    let xs = array_of(5, 6, 7, 8, 9)
    let s = split_at(xs, 2)
    both(s.left, s.right)
    println(to_str(xs))
}
//= stdout
//= [0, 0, 1, 1, 1]
