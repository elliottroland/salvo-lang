// [rs-lent] [rs-fn-field] A fn type takes each kept parameter in its lent
// form wherever it is written (a parameter, a struct's field, a list's
// element, a kept closure), as a fn of that type takes it: a fn value
// `(v: A | B) -> Int` is `Fn(Union2<&A, &B>)` on Rust, so it is passed
// where a fn of that type is expected without a copy. Both backends print
// the same. Emitted text: `salvo-backend-rust/tests/emit/functions/lent_fn_types.sv`.

//--- a_union_fn_value_held_three_ways_is_passed_to_a_generic
// The same fn value in a local, a struct's field and a list, each given to
// `apply<AB>` as its `?f`, then called directly.
struct A { n: Int }
struct B { s: Str }
type AB = A | B

struct Holder { f: (v: AB) -> Int }

fn apply<T>(x: T, ?f: (v: T) -> Int) -> Int => x {
    return f(x)
}

fn fab(v: AB) -> Int {
    return when v {
        is A v_a { v_a.n }
        is B v_b { size(v_b.s) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let u: AB = B { s: "hello" }
    let h: (v: AB) -> Int = fab
    println("${apply<AB>(u, f = h)}")
    let hold = Holder { f: fab }
    println("${apply<AB>(u, f = hold.f)}")
    let fs = List(copy(h))
    for k in fs {
        println("${apply<AB>(u, f = k)}")
    }
    println("${h(A { n: 7 })} ${hold.f(A { n: 8 })}")
}

//= stdout
//= 5
//= 5
//= 5
//= 7 8

//--- a_generic_forwards_a_fn_over_a_union_of_its_variables
// `?f: (v: Either<T, S>)` handed on to a slot bound to the union `Either<T, S>`: the fn
// takes the union of its arms' lent forms, and so does the slot.
struct A { n: Int }
struct B { s: Str }
type Either<T, S> = Left T | Right S

fn apply<X>(x: X, ?f: (v: X) -> Int) -> Int => x {
    return f(x)
}

fn outer<T, S>(x: Either<T, S>, ?f: (v: Either<T, S>) -> Int) -> Int => x {
    return apply<Either<T, S>>(x)
}

fn f(v: Either<A, B>) -> Int {
    return when v {
        is Left a { a.n }
        is Right b { size(b.s) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let u: Either<A, B> = Right(B { s: "hello" })
    let v: Either<A, B> = Left(A { n: 4 })
    println("${outer<A, B>(u)} ${outer<A, B>(v)}")
}
//= stdout
//= 5 4

//--- a_stored_fn_over_a_lent_variable
// A struct's fn field over its type variable, called on each element of a
// kept list, and a kept closure capturing a lent value (its own copy).
struct Weigher<T> { weigh: (x: T) -> Int }

fn size_of(s: Str) -> Int {
    return size(s)
}

fn total<T>(xs: List<T>, w: Weigher<T>) -> Int => xs, w {
    let t = 0
    for x in xs {
        t = t + w.weigh(x)
    }
    return t
}

fn stash<T>(x: T, ?weigh: (v: T) -> Int) -> () -> Int => x {
    return () -> weigh(x)
}

fn main() [use] -> None {
    use StdConsole()
    let w = Weigher<Str> { weigh: size_of }
    println("${total(List("ab", "cde"), w)}")
    let k = stash("hello", weigh = size_of)
    println("${k()} ${k()}")
}
//= stdout
//= 5
//= 5 5

//--- a_mut_parameter_in_a_stored_fn_type_writes_the_original
// `(p: Mut P)` in a field, concrete and over a type variable: each write
// reaches the caller's value.
struct P canbe Mut { n: Int }

struct Bumper { bump: (p: Mut P) -> None }

struct Toucher<T> { touch: (x: Mut T) -> None }

fn bump(p: Mut P) -> None {
    p.n = p.n + 1
}

fn touch_twice<T>(x: Mut T, t: Toucher<T>) -> None => x: Mut, t {
    t.touch(x)
    t.touch(x)
}

fn main() [use] -> None {
    use StdConsole()
    let b = Bumper { bump: bump }
    let p = Mut P { n: 1 }
    b.bump(p)
    b.bump(p)
    println("${p.n}")
    let t = Toucher<P> { touch: bump }
    touch_twice(p, t)
    println("${p.n}")
}
//= stdout
//= 3
//= 5

//--- struct_bounds_reach_through_fields_and_kept_unions_are_owned_by_kept_closures
// A struct holding two lent-bounded structs bounds both variables; a fn
// naming a `Mut`-lending struct bounds its variable `LentMut`; a `Mut A |
// Mut B` in a stored fn type writes the original; a kept closure capturing
// a union of lent arms owns it arm by arm.
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
type Either<T, S> = Left T | Right S

struct Weigher<T> { weigh: (x: T) -> Int }
struct Outer<T, U> { a: Weigher<T>, b: Weigher<U> }
struct Toucher<T> { touch: (x: Mut T) -> None }
struct Fixer { fix: (v: MAB) -> None }

fn size_of(s: Str) -> Int {
    return size(s)
}

fn twice_n(n: Int) -> Int {
    return n * 2
}

fn bump(a: Mut A) -> None {
    a.n = a.n + 1
}

fn fix(v: MAB) -> None {
    when v {
        is A v_a { v_a.n = v_a.n + 100 }
        is B v_b { v_b.s = "fixed" }
    }
}

fn both<T, U>(o: Outer<T, U>, x: T, y: U) -> Int => o, x, y {
    return o.a.weigh(x) + o.b.weigh(y)
}

fn holds<T>(t: Toucher<T>) -> Int => t {
    return 1
}

fn stash2<T, S>(x: Either<T, S>, ?w: (v: Either<T, S>) -> Int) -> () -> Int => x {
    return () -> w(x)
}

fn wab(v: MAB) -> Int {
    return when v {
        is A v_a { v_a.n }
        is B v_b { size(v_b.s) }
    }
}

fn weigh_either(v: Either<A, B>) -> Int {
    return when v {
        is Left a { a.n }
        is Right b { size(b.s) }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let o = Outer<Str, Int> { a: Weigher<Str> { weigh: size_of }, b: Weigher<Int> { weigh: twice_n } }
    println("${both(o, "abc", 4)}")
    let t = Toucher<A> { touch: bump }
    println("${holds(t)}")
    let f = Fixer { fix: fix }
    let u: MAB = Mut B { s: "x" }
    f.fix(u)
    let w: MAB = Mut A { n: 1 }
    f.fix(w)
    println("${wab(u)} ${wab(w)}")
    let first: Either<A, B> = Left(A { n: 9 })
    let k = stash2<A, B>(first, w = weigh_either)
    println("${k()} ${k()}")
}

type AOrB = A | B
type MAB = Mut A | Mut B
//= stdout
//= 11
//= 1
//= 5 101
//= 9 9

//--- a_handler_keeps_fns_over_its_lent_variable
// A handler's constructor fns over `T` are its fields in their lent forms:
// `(x: Mut T)` bounds `T` by `LentMut`, and `weigh` is called with a lent
// element.
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: T) -> Int => x
}

handler Poker<T>(?touch: (x: Mut T) -> None, ?weigh: (x: T) -> Int) for Poke<T> {
    fn poke(x: T) -> Int => x {
        return weigh(x)
    }
}

fn touch(p: Mut P) -> None {
    p.n = p.n + 5
}

fn weigh(p: P) -> Int {
    return p.n
}

fn main() [use] -> None {
    use StdConsole()
    use Poker<P>()
    let p = Mut P { n: 1 }
    touch(p)
    println("${poke<P>(p)}")
}
//= stdout
//= 6

//--- kept_closures_own_optional_and_mixed_lent_unions
// A kept closure's capture of `T?`, `Either<T, S>?` and `Either<T, Int>` is its own
// copy, each lent arm owned and a `Copy` arm as it is.
struct A { n: Int }
struct B { s: Str }
type Either<T, S> = Left T | Right S

fn opt<T>(x: T?, ?w: (v: T?) -> Int) -> () -> Int => x {
    return () -> w(x)
}

fn tri<T, S>(x: Either<T, S>?, ?w: (v: Either<T, S>?) -> Int) -> () -> Int => x {
    return () -> w(x)
}

fn withint<T>(x: Either<T, Int>, ?w: (v: Either<T, Int>) -> Int) -> () -> Int => x {
    return () -> w(x)
}

fn wa(v: A?) -> Int {
    return when v {
        is A v_a { v_a.n }
        is None { 0 }
    }
}

fn wab(v: Either<A, B>?) -> Int {
    return when v {
        is Left a { a.n }
        is Right b { size(b.s) }
        is None { -1 }
    }
}

fn wai(v: Either<A, Int>) -> Int {
    return when v {
        is Left a { a.n }
        is Right k { k * 10 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a = opt<A>(A { n: 3 }, w = wa)
    let b = opt<A>(None, w = wa)
    let c = tri<A, B>(Right(B { s: "four" }), w = wab)
    let d = tri<A, B>(None, w = wab)
    let e = withint<A>(Right(7), w = wai)
    let f = withint<A>(Left(A { n: 2 }), w = wai)
    println("${a()} ${a()} ${b()} ${c()} ${d()} ${e()} ${f()}")
}

//= stdout
//= 3 3 0 4 -1 70 2

//--- structs_naming_each_other_bound_every_lent_variable
// `A<T, S>` holds `B<S, T>`, which holds `A` again: the bounds are found
// to a fixpoint, `S` through `B`.
struct A<T, S> { f: List<B<S, T>>, k: (x: T) -> Int }
struct B<X, Y> { g: List<A<X, Y>> }

fn sz(s: Str) -> Int {
    return size(s)
}

fn main() [use] -> None {
    use StdConsole()
    let a = A<Str, Int> { f: List<B<Int, Str>>(), k: sz }
    println("${a.k("abc")}")
}
//= stdout
//= 3
