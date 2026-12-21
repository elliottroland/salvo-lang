// Overloads [kt-fn-mangling]: dispatch is the checker's, not Kotlin's.

//--- every_namespaced_function_gets_its_own_kotlin_name
// [kt-fn-mangling] [fn-unique] Every emitted function gets a
// unique Kotlin name (its namespace and base name), so Kotlin never re-resolves a call the checker
// already resolved. Sharing the name let Kotlin apply *its* lattice:
// `iter(list)` lowers to the identity, so the `List` overload's
// `twice(xs.iter(), f)` emitted `twice(xs, f)`, whose most specific
// Kotlin candidate is the `List` overload itself — an infinite recursion,
// with no diagnostic anywhere [backend-never-wrong].
// Two functions of one base name the *checker* tells apart by Salvo types — a pass and the
// `List` it walks — where the `List` function **delegates** to the pass one.
// (`OVERLOAD_DELEGATION` in codegen_tests.rs.)
//~ emits: fun ListIter_twice(p: salvo.std.core.list.ListIter<Int>
fn ListIter.twice(p: Mut ListIter<Int>(?l), f: (Int) -> Int) -> Mut List<Int> => p: Mut, f {
    return map(p, f)
}

//~ emits: fun List_twice(xs: List<Int>
fn List.twice(xs: List<Int>, f: (Int) -> Int) -> Mut List<Int> => f, !xs {
    // The delegation calls the *other* overload, by its own name.
    //~ emits: return salvo.main.ListIter_twice(
    return twice(iter(xs), f)
}

fn double(n: Int) -> Int {
    return n * 2
}

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2, 3)
    for v in xs.twice(double) {
        println("v=${v}")
    }
}

//--- scope_selectors_and_renames_are_erased
// [fn-overload-at] Neither override survives into the output:
// the calls emit the ordinary (mangled) names of the declarations the
// checker resolved.
// A program that overrides overload resolution both ways: a module-level
// `size` that shadows std's, `@module` to reach past it (and past a local of
// the same name), and a `rename` that gives one of two unrankable overloads
// a name of its own. Both are **compile-time only** — the checker records
// which declaration each call means and mangling keeps the target from
// re-resolving anything [kt-fn-mangling] — so the point of the pair is that
// the two backends produce the same answers from the same source.
// (`OVERLOAD_OVERRIDE_DEMO` in codegen_tests.rs.)
qualifier Even for Int {
    fn qualifies(n: Int) -> Bool { return n % 2 == 0 }
}

qualifier Small for Int {
    fn qualifies(n: Int) -> Bool { return n < 10 }
}

fn size<T>(list: List<T>) -> Str => list {
    return "mine"
}

fn Even.label(n: Even Int) -> Str => n {
    return "even"
}

fn Small.label(n: Small Int) -> Str => n {
    return "small"
}

// The two `label`s are unrankable — one qualifier each, and the *kind* of
// qualifier never ranks — so each lives in its qualifier's namespace and a
// call names it. No `@` reaches Kotlin.
//~ !emits: @

fn main() [use] {
    use StdConsole()
    let xs = List(1, 2, 3)
    // Two `size`s fit and neither is more specific, so each call names its
    // place [fn-overload-ambiguous].
    println(main/size(xs))
    // `core/list/size(xs)` is std's `size` — the mangled one, since this
    // program declares its own.
    //~ emits: "core: ${salvo.std.core.list.sizePlatform_(xs)}"
    println("core: ${core/list/size(xs)}")
    println("dot: ${xs.(core/list/size)()}")
    let n = 4
    if n is Even && n is Small {
        // Each is called by the name of its namespace.
        //~ emits: ${salvo.main.Even_label(n)} ${salvo.main.Small_label(n)}
        println("${Even.label(n)} ${Small.label(n)}")
    }
    // A local shadows every function of that name — `@` is the way out.
    let describe = "a local"
    println(describe)
    // A call reaching past a local of the same name names the declaration
    // by its package [kt-decl-call-qualified], as every declared call does:
    // a fn-typed local of the name would otherwise take it.
    //~ emits: , salvo.main.describe(7))
    println(main/describe(7))
}

fn describe(n: Int) -> Str {
    return "fn ${n}"
}
