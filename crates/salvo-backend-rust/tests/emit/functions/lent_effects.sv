// [rs-lent] [rs-effects] An effect member's parameter over the effect's
// variables is their lent form in the effect's traits and handle, which
// bound a variable `LentMut` where a member lends it mutably; a call lends
// its argument at the instance's arguments, as a generic fn's call does.
// [rs-array] A writable run of a list bound to a variable the callee holds
// only lent is spelled `SalvoArray<X>`; anywhere else it is refused. Run
// data: `salvo-cli/tests/run/types/lent_effects.sv`, `lent_arrays.sv`.

//--- an_effect_member_over_a_union_lends_at_the_instance
struct A { n: Int }
struct B { s: Str }

type Either<T, S> = Left T | Right S

// [rs-union-enum] A union of the effect's variables is a generic enum, kept as its borrow.
//~ emits: fn measure(&self, x: &crate::Either<T, S>) -> i32;
//~ emits: pub trait __Stateless_Measure_<T: 'static + crate::lent::Lent, S: 'static + crate::lent::Lent>: Send + Sync {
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

//~ emits: .measure(&b)
fn main() [use] -> None {
    use StdConsole()
    use Sizes()
    let b: Either<A, B> = Right(B { s: "four" })
    println("${measure<A, B>(b)}")
}

//--- an_effect_member_taking_mut_t_bounds_its_variable_lent_mut
struct P canbe Mut { n: Int }

//~ emits: pub trait __Stateless_Poke_<T: 'static + crate::lent::LentMut>: Send + Sync {
//~ emits: pub trait __Stateful_Poke_<T: 'static + crate::lent::LentMut>: Send {
//~ emits: pub struct Poke<T: 'static + crate::lent::LentMut> {
//~ emits: crate::lent::lent_by_clone!([T: 'static + crate::lent::LentMut] Poke<T>);
effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
}

handler Poker for Poke<P> {
    fn poke(x: Mut P) -> None {
        x.n += 1
    }
}

//~ emits: pub fn twice<T: crate::lent::Own + crate::lent::LentMut>(poke_: &crate::Poke<T>, mut x: crate::lent::Mut<'_, T>) {
fn twice<T>(x: Mut T) [Poke<T>] -> None => x: Mut {
    poke<T>(x)
    poke<T>(x)
}

//~ emits: .poke(&mut p);
fn main() [use] -> None {
    use StdConsole()
    use Poker()
    let p = Mut P { n: 1 }
    poke<P>(p)
    twice<P>(p)
    println("${p.n}")
}

//--- a_generic_handler_of_an_effect_lending_mutably_bounds_its_variable
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
}

//~ emits: impl<X: crate::lent::Own + crate::lent::LentMut + Send + Sync + 'static> crate::__Stateless_Poke_<X> for Twice<X> {
handler Twice<X> for Poke<X> {
    fn poke(x: Mut X) -> None {
        touch(x)
    }
}

fn touch<T>(x: Mut T) -> None => x: Mut {
}

fn main() [use] -> None {
    use StdConsole()
    use Twice<P>()
    let p = Mut P { n: 1 }
    poke<P>(p)
    println("${p.n}")
}

//--- a_generic_handler_depending_on_an_effect_lending_mutably_bounds_its_variable
// Only the dependency names `X`: the face does not.
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: Mut T) -> None => x: Mut
}

effect Tick {
    fn tick() -> Int
}

handler Poker for Poke<P> {
    fn poke(x: Mut P) -> None {
        x.n += 1
    }
}

//~ emits: pub struct Relay<X: crate::lent::Own + crate::lent::LentMut + Send + Sync + 'static> {
handler Relay<X> [Poke<X>] for Tick {
    fn tick() -> Int {
        return 1
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Poker()
    use Relay<P>()
    println("${tick()}")
}

//--- a_writable_union_of_lent_arms_is_reborrowed_each_time
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
type Either<T, S> = Left Mut T | Right Mut S

effect Grow<T, S> {
    fn grow(x: Either<T, S>) -> None => x: Mut
}

handler Grower for Grow<A, B> {
    //~ emits: let mut x = x;
    fn grow(x: Either<A, B>) -> None {
        when x {
            is Left x_left { x_left.n += 1 }
            is Right x_right { x_right.s = "${x_right.s}!" }
        }
    }
}

//~ emits 2: grow(match &mut x { crate::Either__Lent::Left(__v_) => crate::Either__Lent::Left(<T as crate::lent::LentMut>::reborrow(__v_)), crate::Either__Lent::Right(__v_) => crate::Either__Lent::Right(<S as crate::lent::LentMut>::reborrow(__v_)) });
fn grow_twice<T, S>(x: Either<T, S>) [Grow<T, S>] -> None {
    grow<T, S>(x)
    grow<T, S>(x)
}

fn main() [use] -> None {
    use StdConsole()
    use Grower()
    let w: Either<A, B> = Left(Mut A { n: 1 })
    grow_twice<A, B>(w)
    when w {
        is Left w_left { println("${w_left.n}") }
        is Right w_right { println(w_right.s) }
    }
}

//--- a_writable_run_binds_a_variable_held_only_lent
fn poke<T>(x: Mut T, ?f: (v: Mut T) -> None) -> None => x: Mut {
    f(x)
}

fn measure<T>(x: T, ?f: (v: T) -> Int) -> Int => x {
    return f(x)
}

fn bump(v: Mut Array<Int>) -> None {
    v[0] += 10
}

fn asize(v: Array<Int>) -> Int {
    return size(v)
}

//~ emits: crate::poke::<crate::lent::SalvoArray<i32>>(
//~ emits: crate::measure::<&[i32]>(
//~ !emits: clone()
fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2, 3, 4)
    poke(slice(xs, 2, 4), f = bump)
    println("${measure(slice(xs, 1, 3), f = asize)}")
}

//--- a_writable_run_bound_to_a_variable_answered_by_value_is_refused
// `poke_list` answers a `List<T>`, which would hold owned arrays: the run
// cannot be one without a copy.
fn poke_list<T>(x: Mut T, ?f: (v: Mut T) -> None) -> List<T> => x: Mut {
    f(x)
    return List<T>()
}

fn bump(v: Mut Array<Int>) -> None {
    v[0] += 10
}

//~ refused[rs-lent:writable-run]
fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2, 3, 4)
    let _ = poke_list(slice(xs, 2, 4), f = bump)
    println("${xs}")
}
