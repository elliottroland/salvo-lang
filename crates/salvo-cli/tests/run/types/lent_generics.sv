// [rs-lent] Generic code lends its type variables' values without copying
// them: a kept `T` arrives on Rust as `crate::lent::Ref<'_, T>` (a
// writable one as `Mut<'_, T>`), whatever the call binds `T` to. Each
// program here is one of the census's shapes; both backends print the
// same. Emitted text: `salvo-backend-rust/tests/emit/functions/lent_generics.sv`.

//--- pair_binds_a_union_from_a_lent_wider_union
// `pair<AB, C>` at a lent `Either<AB, C>`: `T` is a named union, lent arm by arm (red on Rust
// until a named union nested in another is lent, ROADMAP 0cp).
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }
type AB = A | B
type Either<T, S> = Left T | Right S

fn pair<T, S>(x: Either<T, S>, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is Left x_left { f(x_left) }
        is Right x_right { g(x_right) }
    }
}

fn f(v: AB) -> Int {
    return when v {
        is A v_a { v_a.n }
        is B v_b { size(v_b.s) }
    }
}

fn g(v: C) -> Int {
    return v.n * 100
}

fn wide(u: Either<AB, C>) -> Int => u {
    return pair<AB, C>(u)
}

fn main() [use] -> None {
    use StdConsole()
    println("${wide(Left(A { n: 1 }))} ${wide(Left(B { s: "abc" }))} ${wide(Right(C { n: 2 }))}")
}

//= stdout
//= 1 3 200

//--- pair_lends_an_owned_local
// An owned local is lent to `pair<A, C>`, not moved or copied: it is there to lend again.
struct A { n: Int }
struct C { n: Int }
type Either<T, S> = Left T | Right S

fn pair<T, S>(x: Either<T, S>, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is Left x_left { f(x_left) }
        is Right x_right { g(x_right) }
    }
}

fn f(v: A) -> Int {
    return v.n
}

fn g(v: C) -> Int {
    return v.n * 100
}

fn main() [use] -> None {
    use StdConsole()
    let u: Either<A, C> = Left(A { n: 5 })
    println("${pair<A, C>(u)}")
    let w = u
    println("${pair<A, C>(w)}")
}
//= stdout
//= 5
//= 5

//--- pair_binds_a_single_arm
struct A { n: Int }
struct B { s: Str }
type Either<T, S> = Left T | Right S

fn pair<T, S>(x: Either<T, S>, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is Left x_left { f(x_left) }
        is Right x_right { g(x_right) }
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
    let u: Either<A, B> = Left(A { n: 7 })
    let v: Either<A, B> = Right(B { s: "xy" })
    println("${pair<A, B>(u)} ${pair<A, B>(v)}")
}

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
type Either<T, S> = Left T | Right S

fn pair<T, S>(x: Either<T, S>, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is Left x_left { f(x_left) }
        is Right x_right { g(x_right) }
    }
}

fn twice<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return one(x) + one(x)
}

fn one<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return h(x)
}

fn outer<X, Y>(x: Either<X, Y>, ?f: (v: X) -> Int, ?g: (v: Y) -> Int) -> Int => x {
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
    let u: Either<A, B> = Right(B { s: "four" })
    println("${twice(a)} ${outer<A, B>(u)} ${a.n}")
}

//= stdout
//= 42 5 21

//--- a_mut_t_at_a_union_narrowed_from_a_wider_mut_union
// A writable `T` given the narrowed `MAbc.A | B` of a `MAbc` (a union declared
// with `Mut` arms): the call is made per arm (`T = A`, `T = B`), each lent `Mut`, and
// the write reaches the original.
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

fn touch<T>(v: Mut T, f: (x: Mut T) -> None) -> None {
    f(v)
    f(v)
}

fn poke(x: MAbc.(A | B)) -> None {
    when x {
        is A x_a { add(x_a.xs, 9) }
        is B x_b { x_b.name = "${x_b.name}!" }
    }
}

fn wide(u: MAbc) -> None {
    if u is A | B {
        touch(u, (x) -> poke(x)) over *
    }
}

fn main() [use] -> None {
    use StdConsole()
    let m: MAbc = Mut A { xs: Mut List(1, 2) }
    wide(m)
    if m is A m_a {
        println("${size(m_a.xs)}")
    }
    let n: MAbc = Mut B { name: "b" }
    wide(n)
    if n is B n_b {
        println(n_b.name)
    }
}

type AnyABC = A | B | C
type MAbc = Mut A | Mut B | Mut C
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
type Either<T, S> = Left T | Right S

fn pair<T, S>(x: Either<T, S>, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is Left x_left { f(x_left) }
        is Right x_right { g(x_right) }
    }
}

fn swapped<S, T>(x: Either<S, T>, ?f: (v: S) -> Int, ?g: (v: T) -> Int) -> Int => x {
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
    let u: Either<A, B> = Right(B { s: "abcd" })
    println("${swapped<A, B>(u)}")
}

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
// An `Either<T>` parameter with a `Mut` arm is lent mutably too: the call beside it runs
// first, then the place is lent where it stands.
struct P canbe Mut { xs: Mut List<Int> }
type Either<T> = Left Mut T | Right Str

fn bump(e: Either<P>) -> Int {
    if e is Left e_left {
        add(e_left.xs, 1)
        return size(e_left.xs)
    }
    return 0
}

fn q<T>(x: Either<T>, n: Int, f: (v: Mut T) -> None) -> None {
    if x is Left x_left {
        f(x_left)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let e: Either<P> = Left(Mut P { xs: Mut List<Int>() })
    q(e, bump(e), (v) -> { add(v.xs, 7) })
    if e is Left e_left {
        println("${size(e_left.xs)}")
    }
}
//= stdout
//= 2
