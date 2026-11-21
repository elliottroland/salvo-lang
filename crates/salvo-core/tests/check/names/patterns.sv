// [var-let-destructure] A `for` head takes every pattern a `let` takes, through
// the same checker code (`pattern_bindings`): the same bindings at the same
// types, and the same diagnostics. Each form below is written twice, once in
// `lets` and once in `fors`, with the element type the `let`'s value type.
// A generic struct's fields bind at its type arguments.

//--- let_and_for_share_patterns
struct Row { name: Str, score: Int }
struct Pair<A, B> { first: A, second: B }

fn lets(m: Map<Str, Int>) [Console] -> Str {
    let (a, b) = (1, "x")
    //~ type[Int]
    type?(a)
    //~ type[Str]
    type?(b)
    let ((c, _), d) = ((1, 2.5), true)
    //~ type[Int]
    type?(c)
    //~ type[Bool]
    type?(d)
    let { name, score: s } = Row { name: "x", score: 1 }
    //~ type[Str]
    type?(name)
    //~ type[Int]
    type?(s)
    let { first, second: _ } = Pair<Str, Int> { first: "y", second: 2 }
    //~ type[Str]
    type?(first)
    let (i, { first: f, second }) = (0, Pair<Int, (Int, Bool)> { first: 1, second: (2, true) })
    //~ type[Int]
    type?(i)
    //~ type[Int]
    type?(f)
    //~ type[(Int, Bool)]
    type?(second)
    // A field takes any pattern after its `:`, nested either way.
    let { first: (j, _), second: { name: inner, score: _ } } = Pair<(Int, Bool), Row> { first: (3, true), second: Row { name: "z", score: 4 } }
    //~ type[Int]
    type?(j)
    //~ type[Str]
    type?(inner)
    let ({ first: { first: deep } }, k) = (Pair<Pair<Int, Str>, Int> { first: Pair<Int, Str> { first: 5, second: "w" }, second: 6 }, 7)
    //~ type[Int]
    type?(deep)
    //~ type[Int]
    type?(k)
    let out = "${a}${b}${c}${d}${name}${s}${first}${i}${f}${second.0}${j}${inner}${deep}${k}"
    for e in m {
        let { key, value: v } = e
        //~ type[proj(m) Str]
        type?(key)
        //~ type[Int]
        type?(v)
        println("${key}${v}")
    }
    return out
}

fn fors(m: Map<Str, Int>) [Console] -> None {
    for (a, b) in List((1, "x")) {
        //~ type[Int]
        type?(a)
        //~ type[Str]
        type?(b)
        println("${a}${b}")
    }
    for ((c, _), d) in List(((1, 2.5), true)) {
        //~ type[Int]
        type?(c)
        //~ type[Bool]
        type?(d)
        println("${c}${d}")
    }
    for { name, score: s } in List(Row { name: "x", score: 1 }) {
        //~ type[Str]
        type?(name)
        //~ type[Int]
        type?(s)
        println("${name}${s}")
    }
    for { first, second: _ } in List(Pair<Str, Int> { first: "y", second: 2 }) {
        //~ type[Str]
        type?(first)
        println(first)
    }
    for (i, { first: f, second }) in List((0, Pair<Int, (Int, Bool)> { first: 1, second: (2, true) })) {
        //~ type[Int]
        type?(i)
        //~ type[Int]
        type?(f)
        //~ type[(Int, Bool)]
        type?(second)
        println("${i}${f}${second.0}")
    }
    for { key, value: v } in m {
        //~ type[proj(m) Str]
        type?(key)
        //~ type[Int]
        type?(v)
        println("${key}${v}")
    }
    for { first: (j, _), second: { name: inner, score: _ } } in List(Pair<(Int, Bool), Row> { first: (3, true), second: Row { name: "z", score: 4 } }) {
        //~ type[Int]
        type?(j)
        //~ type[Str]
        type?(inner)
        println("${j}${inner}")
    }
    for ({ first: { first: deep } }, k) in List((Pair<Pair<Int, Str>, Int> { first: Pair<Int, Str> { first: 5, second: "w" }, second: 6 }, 7)) {
        //~ type[Int]
        type?(deep)
        //~ type[Int]
        type?(k)
        println("${deep}${k}")
    }
}

fn let_refusals() [] -> Int {
    //~ error[var-let-destructure:arity]
    let (a, b) = 7
    //~ error[var-let-destructure:arity]
    let (c, d) = (1, 2, 3)
    // [struct-field-resolve] A pattern's field is a field read: one the
    // struct does not declare is refused, and a pattern over what is not a
    // struct is refused once.
    //~ error[struct-field-resolve:no-field]
    let { nope, name } = Row { name: "x", score: 1 }
    //~ error[struct-field-resolve:not-a-struct]
    let { first, second } = 7
    //~ error[var-no-shadow:already-declared]
    let (e, e) = (1, 2)
    // A nested pattern is checked against its field's type, at any depth.
    //~ error[struct-field-resolve:no-field]
    let { second: { nope: g } } = Pair<Int, Row> { first: 1, second: Row { name: "x", score: 1 } }
    //~ error[var-let-destructure:arity]
    let { first: (h, i, j) } = Pair<(Int, Int), Int> { first: (1, 2), second: 3 }
    //~ error[struct-field-resolve:not-a-struct]
    let ({ first: { first: k } }, _) = (Pair<Int, Int> { first: 1, second: 2 }, 3)
    return a + b + c + d + nope + size(name) + first + second + e + g + h + i + j + k
}

// Every diagnostic must be annotated, so the one annotation above each
// two-field pattern over a non-struct shows it is refused once.
fn generic_refusals<T>(t: T, ts: List<T>) [Console] -> None => t, ts {
    //~ error[struct-field-resolve:type-param]
    let { a, b } = t
    println("${a}${b}")
    //~ error[struct-field-resolve:type-param]
    for { c, d } in ts {
        println("${c}${d}")
    }
}

fn for_refusals() [Console] -> None {
    //~ error[var-let-destructure:arity]
    for (a, b) in List(7) {
        println("${a}${b}")
    }
    //~ error[var-let-destructure:arity]
    for (c, d) in List((1, 2, 3)) {
        println("${c}${d}")
    }
    //~ error[struct-field-resolve:no-field]
    for { nope, name } in List(Row { name: "x", score: 1 }) {
        println("${nope}${name}")
    }
    //~ error[struct-field-resolve:not-a-struct]
    for { first, second } in List(7) {
        println("${first}${second}")
    }
    //~ error[var-no-shadow:already-declared]
    for (e, e) in List((1, 2)) {
        println("${e}")
    }
    //~ error[struct-field-resolve:no-field]
    for { second: { nope: g } } in List(Pair<Int, Row> { first: 1, second: Row { name: "x", score: 1 } }) {
        println("${g}")
    }
    //~ error[var-let-destructure:arity]
    for { first: (h, i, j) } in List(Pair<(Int, Int), Int> { first: (1, 2), second: 3 }) {
        println("${h}${i}${j}")
    }
    //~ error[struct-field-resolve:not-a-struct]
    for ({ first: { first: k } }, _) in List((Pair<Int, Int> { first: 1, second: 2 }, 3)) {
        println("${k}")
    }
}

//--- nested_patterns_own_what_flat_ones_do
// [var-let-destructure] [var-discard] [linear-obligation] A nested pattern
// moves the parts of an owned value as a flat one does, binds the parts of a
// borrowed one as reads of it, and a linear part bound to `_` at any depth
// is the leak error.
linear struct FileHandle { fd: Int }
linear struct Slot { handle: FileHandle, tag: Str }
linear struct Holder { slot: Slot, pos: (Int, Int) }

fn close(x: FileHandle) [] -> None => !x {}

fn drop_slot(s: Slot) [] -> None => !s {
    let { handle, tag: _ } = s
    close(handle)
}

fn drop_holder(h: Holder) [] -> None => !h {
    let { slot: { handle, tag: _ }, pos: _ } = h
    close(handle)
}

fn open() [] -> FileHandle {
    return FileHandle { fd: 1 }
}

fn holder() [] -> Holder {
    return Holder { slot: Slot { handle: open(), tag: "t" }, pos: (1, 2) }
}

fn moves_parts() [] -> Str {
    let { slot: { handle, tag }, pos: (_, y) } = holder()
    close(handle)
    return "${tag}${y}"
}

fn moves_parts_in_a_loop(hs: List<Holder>) [] -> None => !hs {
    for { slot: { handle, tag: _ }, pos: _ } in hs {
        close(handle)
    }
}

fn leaks_at_depth() [] -> Str {
    let h = holder()
    //~ error[ir-linear-check:leak-at-exit]
    let { slot: { handle: _, tag } } = h
    return tag
}

fn reads_a_borrow(h: proj(?root) Holder) [] -> Str {
    let { slot: { handle, tag }, pos: (x, _) } = h
    return "${tag}${handle.fd}${x}"
}

fn moves_out_of_a_borrow(h: proj(?root) Holder) [] -> None {
    let { slot: { handle } } = h
    //~ error[fate-derived-readonly:shares-fate]
    close(handle)
}
