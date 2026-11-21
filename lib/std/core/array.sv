// Arrays: fixed-size sequences, written `Array<T>`, and slices of them.
//
// An array is built once, with [array_of] or [array_by], and never grows or
// shrinks; its elements are read with `arr[i]` (from `0`) and walked with
// `for`, both built into the language. A `Mut Array<T>` may also have its
// elements replaced and rearranged (`arr[i] = v`, [swap], [sort],
// [reverse], [fill]), but still never resized: an array has no `add` and no
// `remove`. Arrays are also what a variadic parameter receives: a function
// declared `fn sum(...xs: Array<Int>)` gets its arguments as an array, and
// `sum(...arr)` passes one on.
//
// An array is also the type of a **slice**: a run of consecutive elements
// of an array or a list, seen as one value without copying it. The range
// step `arr[from..to]` and [slice] answer one, a projection of the place it
// views (`proj(xs) Array<T>`, or `proj(xs) Mut Array<T>` from a `Mut`
// root): `slice(xs)[i]` is the element `xs[from + i]` itself, a write
// through a `Mut` slice is a write to its root, and a function written over
// `Array<T>` takes a whole array, a slice of one, and a slice of a list
// alike.
//
// ```
// let squares = array_by(4, (i: Int) -> i * i)        // [0, 1, 4, 9]
// let names = array_of("ann", "bob")
// println("${size(names)} names, the first is ${names[0]}")
// for n in names {
//     println(n)                                       // ann, then bob
// }
// let third: Int? = get(squares, 2)                    // 4
// let tenth: Int? = get(squares, 9)                    // None
//
// let scores = Mut List(3, 9, 4, 7, 1)
// let middle = slice(scores, 1, 4)                     // [9, 4, 7], no copy
// sort(middle)                                         // scores: [3, 4, 7, 9, 1]
// ```
//
// **No literal.** There is no array literal: `List(1, 2)` builds a list,
// not an array, so [array_of] is the constructor.
//
// **A slice lives as long as its root keeps its shape.** Any change to the
// shape of the array or list a slice views (an `add`, a `remove`, a
// reassignment) ends the slice, as it ends every projection of the root;
// a write through it does not. Two slices into one root are assumed to
// overlap until a `Disjoint` test proves them apart.
//
// **Out of range is a trap.** A range step or [slice] whose bounds are not
// `0 <= from <= to <= size` stops the program, as a subscript out of range
// does: `salvo: index out of range at <module>:<line>:<col>`.
//
// **Arrays of linear values.** An array may hold linear values (values that
// must be used exactly once, such as open files), and then the array owes
// them. It can be measured and walked, but [get] and [first] are closed to
// it, since taking an element out would leave the array owing a value it no
// longer holds; [drain] is how such an array ends.
// @compilerrules [type-array, col-no-literal, linear-generics, place, col-slice]

// Builds an array from its arguments, in order.
//
// The elements are moved in, as into any constructor, so
// `array_of(...xs)` spends `xs`. The variadic parameter already *is* an
// array, so nothing is copied: the call answers it.
//
// ```
// let primes = array_of(2, 3, 5, 7)
// ```
// @compilerrules [fn-variadic, col-no-literal]
export intrinsic fn array_of<T canbe linear>(...elems: Array<proj(?root) T>) [] -> Mut Array<proj(?root) T> => !elems

// Builds an array of [size] elements, each made from its index by a
// function, which is called once per index, in order from `0`.
//
// ```
// let doubled = array_by(3, (i: Int) -> i * 2)        // [0, 2, 4]
// ```
//
// @param size  how many elements
// @param init  makes the element at an index; its effects are the call's
// @compilerrules [col-by]
export intrinsic fn array_by<T, [E]>(size: Int, init: (Int) [E] -> T) [E] -> Mut Array<T> => size, init

// The number of elements in an array.
export intrinsic fn size<T canbe linear>(array: Array<proj(?root) T>) [] -> Int => array

// The element at [index], or `None` when the index is out of range
// (negative, or not less than the size).
//
// The element is borrowed from the array, not copied.
export intrinsic fn get<T>(array: Array<proj(?root) T>, index: Int) [] -> (proj(array) proj(?root) T)? => array, index

// The first element of an array, borrowed from it, or `None` when it is
// empty.
export intrinsic fn first<T>(array: Array<proj(?root) T>) [] -> proj(array) proj(?root) T? => array

// A new iterator over an array's elements, front to back. The array is
// borrowed, not moved, and each element is borrowed from it.
//
// A `for` over an array needs no `iter`; pass `iter(arr)` where a function
// asks for an iterator, such as those in [std.core.seq].
//
// ```
// let xs = array_of(1, 2, 3, 4)
// let big = count(filtering(iter(xs), (x) -> x > 2))   // 2
// ```
// @compilerrules [iter-mint, proj-field, proj-infer]
export fn iter<T>(array: Array<proj(?root) T>) [] -> Mut ArrayIter<proj(?root) T>(array) => array {
    return Mut ArrayIter<proj(root) T> { items: array, at: 0 }
}

// The iterator [iter] answers over an array: the array, borrowed, and the
// position of the next element.
//
// It is the array form of [std.core.list]'s [ListIter].
// @compilerrules [iter-protocol, iter-for-native]
export struct ArrayIter<T>(l) : Next<self, proj(l) T> canbe Mut {
    // The array being walked, borrowed.
    // @compilerrules [proj-field]
    items: proj(l) Array<T>
    // The index of the next element to emit.
    at: Int
}

// Advances the iterator: the element at its position, or the end of the
// array.
export fn next<T>(p: Mut ArrayIter<proj(?root) T>(?l)) [] -> Emitted (proj(?l) proj(?root) T) | Finished => p: Mut {
    // The backends keep their native loop for a `for` over an array; this
    // shape is what combinators see [iter-for-native].
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 1
    return emitted(elem)
}

// Consumes an array and hands each element to [each], in order. This is how
// an array of linear values ends when its elements go separate ways, such as
// closing every file in it.
//
// It is a function rather than a `for` because a loop can stop early, and
// the elements it did not reach would then be owed by nobody: [drain]
// always reaches all of them.
//
// ```
// fn print_all(...xs: Array<Int>) [Console] -> None => !xs {
//     drain(xs, (x: Int) -> println("${x}"))
// }
// ```
//
// @param items  the array, moved into the call
// @param each   consumes one element; its effects are the call's
// @compilerrules [linear-container, fn-effects]
export fn drain<T canbe linear, [E]>(items: Array<T>, each: (x: T) [E] -> None) -> None
=> !items, each =>[each] !x {
    let list = Mut List<T>()
    list.append(items)
    drain(list, each)
}

// The run of an array's elements from one index up to (not including)
// another: what the range step `array[from..to]` means.
//
// The answer is a projection of the run, not a copy: its element `i` is the
// array's element `from + i`. Bounds outside `0 <= from <= to <= size` trap.
// The step is spelled `array[from..to]`; [slice] is the same as a function.
//
// ```
// let xs = array_of(1, 2, 3, 4)
// let mid = xs[1..3]                                   // [2, 3]
// ```
// @compilerrules [place, col-slice, col-index-trap]
export intrinsic fn range_step<T>(array: Array<proj(?root) T>, from: Int, to: Int) [] -> proj(array) Array<proj(?root) T> => array, from, to

// [range_step] over a `Mut` array: the run may be written through.
//
// ```
// let xs = array_of(1, 2, 3, 4)
// let tail = xs[2..4]
// tail[0] = 9                                          // xs: [1, 2, 9, 4]
// ```
// @compilerrules [place, col-slice, col-index-trap]
export intrinsic fn range_step<T>(array: Mut Array<proj(?root) T>, from: Int, to: Int) [] -> proj(array) Mut Array<proj(?root) T> => array, from, to

// A slice of an array: the elements from one index up to (not including)
// another, viewed in place, as `array[from..to]` is.
//
// Bounds outside `0 <= from <= to <= size` trap.
//
// ```
// let xs = array_of(5, 6, 7)
// let front = slice(xs, 0, 2)                          // [5, 6]
// ```
// @compilerrules [col-slice]
export fn slice<T>(array: Array<proj(?root) T>, from: Int, to: Int) [] -> proj(array) Array<proj(?root) T> => array, from, to {
    return array[from..to]
}

// [slice] over a `Mut` array: the slice may be written through.
export fn slice<T>(array: Mut Array<proj(?root) T>, from: Int, to: Int) [] -> proj(array) Mut Array<proj(?root) T> => array, from, to {
    return array[from..to]
}

// The whole array as a slice: what a function over a slice is handed to
// work on every element.
export fn slice<T>(array: Array<proj(?root) T>) [] -> proj(array) Array<proj(?root) T> => array {
    return array[0..size(array)]
}

// [slice] of the whole of a `Mut` array, which may be written through.
export fn slice<T>(array: Mut Array<proj(?root) T>) [] -> proj(array) Mut Array<proj(?root) T> => array {
    return array[0..size(array)]
}

// Whether two slices share no element: the test `Disjoint` runs for array
// slices.
//
// Two slices of one array or list are disjoint when their ranges do not
// overlap; an empty slice overlaps nothing; slices of different roots never
// overlap. Proving two `Mut` slices disjoint is what lets a program write
// through both.
//
// ```
// let xs = array_of(1, 2, 3, 4, 5)
// let a = xs[0..3]
// let b = xs[3..5]
// let c = xs[2..4]
// println(disjoint(a, b))                              // true
// println(disjoint(a, c))                              // false: they share xs[2]
// ```
// @compilerrules [proj-disjoint, col-slice]
export intrinsic fn disjoint<T>(a: Array<T>, b: Array<T>) [] -> Bool => a, b

// Exchanges two elements of an array in place. Either index out of range
// traps.
//
// ```
// let xs = array_of(1, 2, 3)
// swap(xs, 0, 2)                                       // [3, 2, 1]
// ```
// @compilerrules [col-slice, col-index-trap]
export intrinsic fn swap<T>(array: Mut Array<T>, i: Int, j: Int) [] -> None => array: Mut, i, j

// Puts an array's elements in the order an ordering gives, in place.
//
// The ordering is the element type's `cmp`, found at the call site, or the
// one passed as `cmp = ...`. The sort is stable: equal elements keep their
// order, on both backends. On a slice it sorts that run of its root.
//
// ```
// let xs = Mut List(5, 3, 8, 1)
// sort(slice(xs, 0, 3))                                // xs: [3, 5, 8, 1]
// ```
// @compilerrules [col-slice, cmp-carry]
export fn sort<T>(array: Mut Array<T>, ?Ordered<T>) [] -> None => array: Mut {
    sort_in_place(array, cmp)
}

// The stable in-place sort [sort] binds its ordering for: no `intrinsic fn`
// takes an implicit.
intrinsic fn sort_in_place<T>(array: Mut Array<T>, cmp: (T, T) -> Int) [] -> None => array: Mut, cmp

// Reverses the order of an array's elements, in place.
//
// ```
// let xs = array_of(1, 2, 3)
// reverse(xs)                                          // [3, 2, 1]
// ```
// @compilerrules [col-slice]
export fn reverse<T>(array: Mut Array<T>) [] -> None => array: Mut {
    let i = 0
    let j = size(array) - 1
    while i < j {
        swap(array, i, j)
        i = i + 1
        j = j - 1
    }
}

// Replaces every element of an array with a copy of one value, in place.
//
// Each element is its own copy, made with the type's `copy` found at the
// call site, so filling an array of `Mut` structs gives it separate ones.
//
// ```
// let xs = array_of(1, 2, 3)
// fill(xs, 0)                                          // [0, 0, 0]
// ```
// @compilerrules [col-slice]
export fn fill<T>(array: Mut Array<T>, value: T, ?copy: (v: T) -> T) [] -> None => array: Mut, value {
    let i = 0
    while i < size(array) {
        array[i] = copy(value)
        i = i + 1
    }
}

// Two halves of one array, each a writable slice of it, proven not to
// overlap: what [split_at] answers.
//
// The type states the claim: `right` is `Disjoint(left)`, so both halves
// may be written at once, by turns or by one call, and destructuring keeps
// the claim between the names it binds. A `Split<T>(a)` looks into its root
// `a` for as long as it lives: a change to the shape of `a` ends it, and a
// write through either half is a write to `a`.
//
// ```
// let xs = array_of(4, 1, 3, 2)
// let { left, right } = split_at(xs, size(xs) / 2)
// sort(left)                                           // xs: [1, 4, 3, 2]
// sort(right)                                          // xs: [1, 4, 2, 3]
// ```
// @compilerrules [qual-depend-field, col-slice, proj-disjoint, proj-root-slot]
export struct Split<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

// Splits an array into the run before an index and the run from it on, as
// two writable slices proven apart.
//
// `left` is `xs[0..at]` and `right` is `xs[at..size(xs)]`, both views of
// `xs` with nothing copied. An index outside the array is clamped: a
// negative one splits at 0 and one past the end at `size(xs)`, so one half
// is empty, as `split_at(xs, 0)` and `split_at(xs, size(xs))` are.
//
// ```
// let xs = array_of(1, 2, 3, 4, 5)
// let { left, right } = split_at(xs, 2)                // right: Disjoint(left)
// fill(left, 0)                                        // xs: [0, 0, 3, 4, 5]
// reverse(right)                                       // xs: [0, 0, 5, 4, 3]
// ```
//
// @param at  where `right` starts, clamped to `0..size(xs)`
// @compilerrules [qual-depend-field, col-slice, proj-disjoint]
export fn split_at<T>(xs: Mut Array<T>, at: Int) [] -> Split<T>(xs) => xs: Mut {
    let cut = if at < 0 { 0 } elif at > size(xs) { size(xs) } else { at }
    let left = xs[0..cut]
    let right = xs[cut..size(xs)]
    assert!(right is Disjoint(left))
    return Split { left: left, right: right }
}

// The elements of an array as text, `[1, 2, 3]`, each written with its own
// type's `to_str`, found at the call site.
//
// ```
// println(to_str(array_of(1, 2, 3)))                   // [1, 2, 3]
// ```
// @compilerrules [interp-to-str]
export fn to_str<T>(array: Array<proj(?root) T>, ?to_str: (x: T) -> Str) [] -> Str => array {
    let out = Mut Str("[")
    let i = 0
    for x in array {
        if i > 0 {
            append(out, ", ")
        }
        append(out, to_str(x))
        i = i + 1
    }
    append(out, "]")
    return out
}
