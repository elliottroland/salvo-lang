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
    let out = "${a}${b}${c}${d}${name}${s}${first}${i}${f}${second.0}"
    for e in entries(m) {
        let { key, value: v } = e
        //~ type[proj Str]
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
    for { key, value: v } in entries(m) {
        //~ type[proj Str]
        type?(key)
        //~ type[Int]
        type?(v)
        println("${key}${v}")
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
    return a + b + c + d + nope + size(name) + first + second + e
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
}
