// [rs-lent] Generic code takes its type variables' values in their lent
// form, `crate::lent::Ref<'_, T>` (`Mut<'_, T>` written), bounded
// `crate::lent::Own`, and lends each argument without copying it. Run data:
// `salvo-cli/tests/run/types/lent_generics.sv`.

//--- a_lent_value_is_passed_down_as_it_is
// A generic body hands its lent `T` on unchanged, and an implicit over `T`
// takes it the same way.
struct A { n: Int }

//~ emits: pub fn twice<'i_, T: crate::lent::Own + 'i_>(mut x: crate::lent::Ref<'_, T>, h: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> i32 {
//~|     return i32::wrapping_add(crate::one::<T>(x, &mut *h), crate::one::<T>(x, &mut *h));
//~ !emits: clone()
fn twice<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return one(x) + one(x)
}

//~ emits: return h(x);
fn one<T>(x: T, ?h: (v: T) -> Int) -> Int => x {
    return h(x)
}

fn h(v: A) -> Int {
    return v.n
}

fn main() [use] -> None {
    use StdConsole()
    println("${twice(A { n: 2 })}")
}

//--- a_kept_list_element_is_lent_to_an_implicit
// An element of a kept `List<T>` is lent from its borrow.
struct P { name: Str }

//~ emits: weigh(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x)))
//~ !emits: clone()
fn longest<T>(xs: List<T>, ?weigh: (x: T) -> Int) -> Int => xs {
    let best = 0
    for x in xs {
        let w = weigh(x)
        if w > best {
            best = w
        }
    }
    return best
}

fn weigh(p: P) -> Int {
    return size(p.name)
}

fn main() [use] -> None {
    use StdConsole()
    println("${longest(List(P { name: "ab" }))}")
}

//--- copy_of_a_lent_value_is_own
// `copy` of a lent `T` is its `Own::own`; the value taken (`!b`) stays `T`.
struct P { name: Str }

//~ emits: pub fn keep_or_take<'i_, T: crate::lent::Own + 'i_>(console_: &crate::std_core_console::Console, mut a: crate::lent::Ref<'_, T>, mut b: T, weigh: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> T {
fn keep_or_take<T>(a: T, b: T, ?weigh: (v: T) -> Int) [Console] -> T => !b {
    println("${weigh(a)}")
    return b
}

//~ emits: crate::std_core_list::add_platform_::<T>(&mut out, <T as crate::lent::Own>::own(b));
fn keep_copy<T>(a: T, b: T) -> List<T> {
    let out = Mut List<T>()
    add(out, copy(b))
    return out
}

fn weigh(p: P) -> Int {
    return size(p.name)
}

fn main() [use] -> None {
    use StdConsole()
    let a = P { name: "abc" }
    let c = keep_or_take(a, P { name: "z" })
    println("${size(keep_copy(a, c))}")
}

//--- a_mut_t_is_lent_mutably_and_reborrowed
// [rs-lent] A writable `T` is `Mut<'_, T>`, bounded `LentMut`, and each use
// reborrows it (`Mut` is no `Copy`).
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }

//~ emits: pub fn touch<'i_, T: crate::lent::Own + crate::lent::LentMut + 'i_>(mut v: crate::lent::Mut<'_, T>, f: &'i_ mut dyn FnMut(crate::lent::Mut<'_, T>)) {
//~|     f(<T as crate::lent::LentMut>::reborrow(&mut v));
//~|     f(<T as crate::lent::LentMut>::reborrow(&mut v));
fn touch<T>(v: Mut T, f: (x: Mut T) -> None) -> None {
    f(v)
    f(v)
}

fn poke(x: MAB) -> None {
    when x {
        is A x_a { add(x_a.xs, 9) }
        is B x_b { x_b.name = "poked" }
    }
}

// The narrowed arm is lent where it stands: no copy of the `A` (the arm matched again where it is lent).
//~ emits: crate::touch::<crate::A>(&mut (*match &mut u { crate::MAbc__Lent::A(__v_) => &mut **__v_, _ => unreachable!() }), &mut |mut x| {
//~ !emits: clone()
fn wide(u: MAbc) -> None {
    if u is A | B {
        touch(u, (x) -> poke(x)) over *
    }
}

fn main() -> None {
    let m: MAbc = Mut A { xs: Mut List(1, 2) }
    wide(m)
}

type AnyABC = A | B | C
type MAB = Mut A | Mut B
type MAbc = Mut A | Mut B | Mut C

//--- a_read_before_a_later_argument_writes_it_is_refused
// [rs-mut-arg-hoist] A lent `T` read while a later argument writes its root:
// a copy would be a snapshot on Rust and the live list on Kotlin.
fn grow(xs: Mut List<Int>) -> Int {
    add(xs, 1)
    return size(xs)
}

fn show<T>(x: T, n: Int, ?sz: (v: T) -> Int) -> Int {
    return sz(x) * 10 + n
}

fn sz(xs: List<Int>) -> Int {
    return size(xs)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2)
    //~ refused[rs-mut-arg-hoist:read-then-mutated]
    println("${show(xs, grow(xs))}")
}

//--- a_mut_t_argument_is_lent_after_the_call_beside_it
// The call writing the same place runs first; the `Mut T` is then lent where
// it stands, never copied.
struct P canbe Mut { xs: Mut List<Int> }

fn bump(p: Mut P) -> Int {
    add(p.xs, 1)
    return size(p.xs)
}

fn g<T>(x: Mut T, n: Int, f: (v: Mut T) -> None) -> None {
    f(x)
}

fn main() -> None {
    let a = Mut P { xs: Mut List<Int>() }
    //~ emits: { let __arg1__ = crate::bump(&mut a); crate::g::<crate::P>(&mut a, __arg1__, &mut |mut v| {
    //~ !emits: clone()
    g(a, bump(a), (v) -> { add(v.xs, 7) })
}


//--- a_mut_union_of_a_variable_is_lent_after_the_call_beside_it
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

fn main() -> None {
    let e: Either<P> = Left(Mut P { xs: Mut List<Int>() })
    //~ emits: { let __arg1__ = crate::bump(match &mut e { crate::Either::Left(__v_) => crate::Either__Lent::Left(__v_), crate::Either::Right(__v_) => crate::Either__Lent::Right(__v_) }); crate::q::<crate::P>(match &mut e { crate::Either::Left(__v_) => crate::Either__Lent::Left(__v_), crate::Either::Right(__v_) => crate::Either__Lent::Right(__v_) }, __arg1__, &mut |mut v| {
    //~ !emits: clone()
    q(e, bump(e), (v) -> { add(v.xs, 7) })
}

//--- a_read_only_projection_binding_lends_as_itself
// [rs-generic-proj] `T = Player in squad`, read-only, is `T = &Player`, and
// `Ref<'_, &Player>` is the `&Player` itself: the caller's borrow is passed
// as it is (not `&b`, a `&&Player`), and the callbacks take `&Player`.
struct Player { name: Str, hp: Int }

fn two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int {
    let n = f(x)
    for y in xs { n = n + f(y) }
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let squad = List(Player { name: "a", hp: 1 }, Player { name: "b", hp: 9 }, Player { name: "c", hp: 2 })
    let fine = filter(squad, (p) -> p.hp < 5)
    let b = get(squad, 1) ?: unreachable!()
    //~ emits: crate::two::<&crate::Player>(&fine, b, &mut |mut p| -> i32 {
    //~ !emits: &b,
    println(two(fine, b, (p) -> p.hp))
}
