// [col-slice] [place] [proj-disjoint] Slices of arrays and lists on both
// backends: reads, writes through a `Mut` slice, in-place `sort`, `reverse`,
// `fill` and `swap` changing the root, a recursive merge sort over the two
// halves `split_at` answers, proven disjoint, `Disjoint` on overlapping and separate slices,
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
    if mid is Idx(xs) {
        let { left, right } = split_at(xs, mid)
        merge_sort(left)
        merge_sort(right)
    }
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
    merge_sort(slice(scores))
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
