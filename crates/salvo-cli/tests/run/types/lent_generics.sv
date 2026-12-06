// [rs-lent] Generic code lends its type variables' values without copying
// them: a kept `T` arrives on Rust as `crate::lent::Ref<'_, T>` (a
// writable one as `Mut<'_, T>`), whatever the call binds `T` to. Each
// program here is one of the census's shapes; both backends print the
// same. Emitted text: `salvo-backend-rust/tests/emit/functions/lent_generics.sv`.

//--- pair_binds_a_union_from_a_lent_wider_union
// `pair<AB, C>` at a lent `A | B | C`: `T` is a union, lent arm by arm.
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }
type AB = A | B

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn f(v: AB) -> Int {
    return when v {
        is A { v.n }
        is B { size(v.s) }
    }
}

fn g(v: C) -> Int {
    return v.n * 100
}

fn wide(u: A | B | C) -> Int => u {
    return pair<AB, C>(u)
}

fn main() [use] -> None {
    use StdConsole()
    println("${wide(A { n: 1 })} ${wide(B { s: "abc" })} ${wide(C { n: 2 })}")
}

type AnyABC = A | B | C
//= stdout
//= 1 3 200

//--- pair_binds_a_union_from_an_owned_local
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn f(v: A | B) -> Int {
    return when v {
        is A { v.n }
        is B { size(v.s) }
    }
}

fn g(v: C) -> Int {
    return v.n * 100
}

fn main() [use] -> None {
    use StdConsole()
    let u: A | B | C = B { s: "hello" }
    println("${pair<A | B, C>(u)}")
    // The local is still there: it was lent, not moved or copied.
    let w = u
    println("${pair<A | B, C>(w)}")
}

type AnyABC = A | B | C
//= stdout
//= 5
//= 5

//--- pair_binds_a_single_arm
struct A { n: Int }
struct B { s: Str }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn f(v: A) -> Int {
    return v.n
}

fn g(v: B) -> Int {
    return size(v.s)
}

fn main() [use] -> None {
    use StdConsole()
    let u: A | B = A { n: 7 }
    let v: A | B = B { s: "xy" }
    println("${pair<A, B>(u)} ${pair<A, B>(v)}")
}

type AOrB = A | B
//= stdout
//= 7 2

//--- a_generic_answers_a_lent_element_at_a_union
// `head_of` answers its list's element in place; at a union `T` the answer
// is the element, read where it stands.
struct A { n: Int }
struct B { s: Str }

fn head_of<T>(xs: List<T>) -> T in xs => xs {
    return get(xs, 0) ?: unreachable!()
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List<A | B>(B { s: "abc" }, A { n: 4 })
    let v = head_of(xs)
    when v {
        is A { println("A ${v.n}") }
        is B { println("B ${v.s}") }
    }
}

type AOrB = A | B
//= stdout
//= B abc

//--- keep_one_own_one
// `a` is lent and only read; `b` is taken and handed back: nothing copies.
struct P { name: Str }

fn keep_or_take<T>(a: T, b: T, ?weigh: (v: T) -> Int) [Console] -> T => !b {
    println("${weigh(a)}")
    return b
}

fn weigh(p: P) -> Int {
    return size(p.name)
}

fn main() [use] -> None {
    use StdConsole()
    let a = P { name: "abc" }
    let b = P { name: "z" }
    let c = keep_or_take(a, b)
    println("${a.name} ${c.name}")
}
//= stdout
//= 3
//= abc z

//--- copy_of_a_lent_value_is_its_own
// BACKENDS: rust
// `copy` of a lent `T` is `T::own` (Kotlin has no copy plan for a type
// variable yet, ROADMAP).
struct P { name: Str }

fn keep_first<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) -> List<T> {
    let out = Mut List<T>()
    if !eq(a, b) {
        add(out, copy(b))
    }
    return out
}

fn eq(x: P, y: P) -> Bool {
    return x.name == y.name
}

fn main() [use] -> None {
    use StdConsole()
    let a = P { name: "a" }
    let b = P { name: "b" }
    let kept = keep_first(a, b)
    println("${size(kept)} ${a.name} ${b.name}")
    for p in kept {
        println(p.name)
    }
    println("${size(keep_first(a, a))}")
}
//= stdout
//= 1 a b
//= b
//= 0

//--- nested_generics_pass_a_lent_value_down
// A generic body passes its lent `T` on to another generic, and calls
// `pair<X, Y>` at its own variables.
struct A { n: Int }
struct B { s: Str }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn twice<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return one(x) + one(x)
}

fn one<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return h(x)
}

fn outer<X, Y>(x: X | Y, ?f: (v: X) -> Int, ?g: (v: Y) -> Int) -> Int => x {
    return pair<X, Y>(x) + 1
}

fn h(v: A) -> Int {
    return v.n
}

fn f(v: A) -> Int {
    return v.n
}

fn g(v: B) -> Int {
    return size(v.s)
}

fn main() [use] -> None {
    use StdConsole()
    let a = A { n: 21 }
    let u: A | B = B { s: "four" }
    println("${twice(a)} ${outer<A, B>(u)} ${a.n}")
}

type AOrB = A | B
//= stdout
//= 42 5 21

//--- a_mut_t_at_a_union_narrowed_from_a_wider_mut_union
// A writable `T` given the narrowed `Mut A | Mut B` of a `Mut A | Mut B |
// Mut C`: the call is made per arm (`T = A`, `T = B`), each lent `Mut`, and
// the write reaches the original.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn touch<T>(v: Mut T, f: (x: Mut T) -> None) -> None {
    f(v)
    f(v)
}

fn poke(x: Mut A | Mut B) -> None {
    when x {
        is A { add(x.xs, 9) }
        is B { x.name = "${x.name}!" }
    }
}

fn wide(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        touch(u, (x) -> poke(x)) over *
    }
}

fn main() [use] -> None {
    use StdConsole()
    let m: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1, 2) }
    wide(m)
    if m is A {
        println("${size(m.xs)}")
    }
    let n: Mut A | Mut B | Mut C = Mut B { name: "b" }
    wide(n)
    if n is B {
        println(n.name)
    }
}
//= stdout
//= 4
//= b!!

//--- a_stored_implicit_called_several_times
// An implicit over `T` is called once per element and again at the end.
struct P { name: Str }

fn longest<T>(xs: List<T>, ?weigh: (x: T) -> Int) -> Int => xs {
    let best = 0
    for x in xs {
        let w = weigh(x)
        if w > best {
            best = w
        }
    }
    let first = get(xs, 0) ?: return best
    return best * 10 + weigh(first)
}

fn weigh(p: P) -> Int {
    return size(p.name)
}

fn main() [use] -> None {
    use StdConsole()
    let ps = List(P { name: "ab" }, P { name: "abcd" }, P { name: "c" })
    println("${longest(ps)}")
}
//= stdout
//= 42

//--- a_narrowed_name_at_a_generic_slot
// A name narrowed to `A | B` is lent to `pair<T, S>` at `T = A`, `S = B` as
// the union of borrows it holds, not copied.
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn f(v: A) -> Int {
    return v.n
}

fn g(v: B) -> Int {
    return size(v.s)
}

fn wide(u: A | B | C) -> Int => u {
    if u is A | B {
        return pair(u)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println("${wide(A { n: 6 })} ${wide(B { s: "abc" })} ${wide(C { n: 1 })}")
}

type AnyABC = A | B | C
//= stdout
//= 6 3 0

//--- a_mut_t_argument_beside_a_call_that_writes_it
// The `Mut T` argument is lent where it stands, after the call beside it
// has run: both writes reach `a`.
struct P canbe Mut { xs: Mut List<Int> }

fn bump(p: Mut P) -> Int {
    add(p.xs, 1)
    return size(p.xs)
}

fn g<T>(x: Mut T, n: Int, f: (v: Mut T) -> None) -> None {
    f(x)
}

fn main() [use] -> None {
    use StdConsole()
    let a = Mut P { xs: Mut List<Int>() }
    g(a, bump(a), (v) -> { add(v.xs, 7) })
    println("${size(a.xs)}")
}
//= stdout
//= 2

//--- an_explicit_copy_of_a_mut_t_is_a_snapshot
// BACKENDS: rust
// `copy` of a `Mut T` asks for the snapshot: the write after it reaches
// the original only (Kotlin has no copy plan for a type variable yet).
struct P canbe Mut { xs: Mut List<Int> }

fn snap<T>(v: Mut T, f: (x: Mut T) -> None) -> T {
    let s = copy(v)
    f(v)
    return s
}

fn main() [use] -> None {
    use StdConsole()
    let a = Mut P { xs: Mut List(1) }
    let s = snap(a, (x) -> { add(x.xs, 2) })
    println("${size(s.xs)} ${size(a.xs)}")
}
//= stdout
//= 1 2

//--- a_caller_with_the_callees_variable_names_swapped
struct A { n: Int }
struct B { s: Str }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn swapped<S, T>(x: S | T, ?f: (v: S) -> Int, ?g: (v: T) -> Int) -> Int => x {
    return pair<S, T>(x) + 100
}

fn f(v: A) -> Int {
    return v.n
}

fn g(v: B) -> Int {
    return size(v.s)
}

fn main() [use] -> None {
    use StdConsole()
    let u: A | B = B { s: "abcd" }
    println("${swapped<A, B>(u)}")
}

type AOrB = A | B
//= stdout
//= 104

//--- another_name_for_a_lent_value
// `let y = x` over a lent `T` is the lent value again, lent on as it is.
struct P { name: Str }

fn one<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return h(x)
}

fn twice<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    let y = x
    return one(y) + one(x)
}

fn h(p: P) -> Int {
    return size(p.name)
}

fn main() [use] -> None {
    use StdConsole()
    println("${twice(P { name: "abc" })}")
}
//= stdout
//= 6


//--- a_mut_union_of_a_variable_beside_a_call_that_writes_it
// A `Mut T | Mut Str` parameter is lent mutably too: the call beside it runs
// first, then the place is lent where it stands.
struct P canbe Mut { xs: Mut List<Int> }

fn bump(p: Mut P) -> Int {
    add(p.xs, 1)
    return size(p.xs)
}

fn q<T>(x: Mut T | Mut Str, n: Int, f: (v: Mut T) -> None) -> None {
    if x is Mut T {
        f(x)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a = Mut P { xs: Mut List<Int>() }
    q(a, bump(a), (v) -> { add(v.xs, 7) })
    println("${size(a.xs)}")
}
//= stdout
//= 2
