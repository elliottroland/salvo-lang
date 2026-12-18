// [rs-lent] [rs-effects] An effect member over its own type variables takes
// them in their lent forms, as a generic fn's parameter does: `x: Either<T, S>` is
// `Union2<Ref<'_, T>, Ref<'_, S>>` in the effect's traits, which at
// `Measure<A, B>` is the handler's `Union2<&A, &B>`, and `x: Mut T` is
// `Mut<'_, T>`, which bounds `T` `LentMut` in the traits and the handle.
// Nothing is copied to lend. Both backends print the same. Emitted text:
// `salvo-backend-rust/tests/emit/functions/lent_effects.sv`.

//--- an_effect_member_over_a_union_of_its_variables
// `measure<A, B>` lends its argument at the handler's arguments.
struct A { n: Int }
struct B { s: Str }
type Either<T, S> = Left T | Right S

effect Measure<T, S> {
    fn measure(x: Either<T, S>) -> Int => x
}

handler Sizes for Measure<A, B> {
    fn measure(x: Either<A, B>) -> Int {
        return when x {
            is Left a { a.n }
            is Right b { size(b.s) }
        }
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Sizes()
    println("${measure<A, B>(Right(B { s: "four" }))}")
    println("${measure<A, B>(Left(A { n: 7 }))}")
}
//= stdout
//= 4
//= 7

//--- an_effect_member_over_a_union_of_writable_arms
// A `MEither<T, S>` member (a union declared with `Mut` arms), given a
// `MEither<A, B>` directly and through generic fns that pass it on twice (each
// reborrowed).
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
type Either<T, S> = Left T | Right S
type MEither<T, S> = First Mut T | Second Mut S

effect Measure<T, S> {
    fn measure(x: Either<T, S>) -> Int => x
    fn grow(x: MEither<T, S>) -> None => x: Mut
}

handler Sizes for Measure<A, B> {
    fn measure(x: Either<A, B>) -> Int {
        return when x {
            is Left a { a.n }
            is Right b { size(b.s) }
        }
    }
    fn grow(x: MEither<A, B>) -> None {
        when x {
            is First x_first { x_first.n += 1 }
            is Second x_second { x_second.s = "${x_second.s}!" }
        }
    }
}

fn through<T, S>(x: Either<T, S>) [Measure<T, S>] -> Int => x {
    return measure<T, S>(x) * 10
}

fn grow_twice<T, S>(x: MEither<T, S>) [Measure<T, S>] -> None {
    grow<T, S>(x)
    grow<T, S>(x)
}

fn show(x: MEither<A, B>) -> Str {
    return when x {
        is First x_first { "${x_first.n}" }
        is Second x_second { x_second.s }
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Sizes()
    let u: Either<A, B> = Right(B { s: "four" })
    println("${measure<A, B>(u)} ${through<A, B>(u)}")
    let w: MEither<A, B> = First(Mut A { n: 1 })
    grow<A, B>(w)
    grow_twice<A, B>(w)
    println(show(w))
    let v: MEither<A, B> = Second(Mut B { s: "hi" })
    grow_twice<A, B>(v)
    println(show(v))
}

//= stdout
//= 4 40
//= 4
//= hi!!

//--- a_generic_passes_a_writable_union_of_its_variables_on_twice
// The same reborrow at a generic fn's call, without an effect.
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
type Either<T, S> = First Mut T | Second Mut S

fn grow<T, S>(x: Either<T, S>, ?f: (v: Mut T) -> None, ?g: (v: Mut S) -> None) -> None {
    when x {
        is First x_first { f(x_first) }
        is Second x_second { g(x_second) }
    }
}

fn grow_twice<T, S>(x: Either<T, S>, ?f: (v: Mut T) -> None, ?g: (v: Mut S) -> None) -> None {
    grow(x)
    grow(x)
}

fn ga(v: Mut A) -> None {
    v.n += 1
}

fn gb(v: Mut B) -> None {
    v.s = "${v.s}!"
}

fn main() [use] -> None {
    use StdConsole()
    let w: Either<A, B> = First(Mut A { n: 1 })
    grow_twice<A, B>(w, f = ga, g = gb)
    when w {
        is First w_first { println("${w_first.n}") }
        is Second w_second { println(w_second.s) }
    }
}
//= stdout
//= 3

//--- an_effect_member_taking_mut_t
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
}

handler Poker for Poke<P> {
    fn poke(x: Mut P) -> None {
        x.n += 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Poker()
    let p = Mut P { n: 1 }
    poke<P>(p)
    println("${p.n}")
}
//= stdout
//= 2

//--- a_stateful_handler_writes_through_a_mut_t
// The write is the caller's after each call: directly, from a generic fn
// over `[Poke<T>]`, and through a member's fn-typed parameter.
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
    fn each(x: Mut T, f: (v: Mut T) -> None) -> None => x: Mut, f
}

handler Counter for Poke<P> {
    state { count: Int = 0 }
    fn poke(x: Mut P) -> None {
        count += 1
        x.n += count
    }
    fn each(x: Mut P, f: (v: Mut P) -> None) -> None {
        f(x)
        f(x)
    }
}

fn twice<T>(x: Mut T) [Poke<T>] -> None => x: Mut {
    poke<T>(x)
    poke<T>(x)
}

fn inc(v: Mut P) -> None {
    v.n += 100
}

fn main() [use] -> None {
    use StdConsole()
    use Counter()
    let p = Mut P { n: 1 }
    poke<P>(p)
    println("${p.n}")
    twice<P>(p)
    println("${p.n}")
    each<P>(p, inc)
    println("${p.n}")
}
//= stdout
//= 2
//= 7
//= 207

//--- a_generic_handler_of_an_effect_lending_mutably
// `Twice<X>` implements `Poke<X>`, whose member lends `X` mutably: the
// handler bounds `X` as the effect's traits do.
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
}

handler Twice<X> for Poke<X> {
    fn poke(x: Mut X) -> None {
        touch(x)
        touch(x)
    }
}

fn touch<T>(x: Mut T) -> None => x: Mut {
}

handler Poker for Poke<P> {
    fn poke(x: Mut P) -> None {
        x.n += 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    let p = Mut P { n: 1 }
    {
        use Twice<P>()
        poke<P>(p)
    }
    use Poker()
    poke<P>(p)
    println("${p.n}")
}
//= stdout
//= 2

//--- a_generic_handler_depending_on_an_effect_lending_mutably
// `Relay<X>` depends on `Poke<X>`, whose member lends `X` mutably.
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
}

effect Bump<T> {
    fn bump(x: Mut T) -> None => x: Mut
}

handler Poker for Poke<P> {
    fn poke(x: Mut P) -> None {
        x.n += 1
    }
}

handler Relay<X> [Poke<X>] for Bump<X> {
    fn bump(x: Mut X) -> None {
        poke<X>(x)
        poke<X>(x)
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Poker()
    use Relay<P>()
    let p = Mut P { n: 1 }
    bump<P>(p)
    println("${p.n}")
}
//= stdout
//= 3
