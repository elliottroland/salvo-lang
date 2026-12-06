// [rs-lent] Generic code takes its type variables' values in their lent
// form, `crate::lent::Ref<'_, T>` (`Mut<'_, T>` written), bounded
// `crate::lent::Own`, and lends each argument without copying it. Run data:
// `salvo-cli/tests/run/types/lent_generics.sv`.

//--- a_union_bound_arm_is_lent_nested
// [generic-union-span] `pair<AB, C>` at a lent `A | B | C`: the slot is
// `Union2<Ref<'_, T>, Ref<'_, S>>`, so at `T = AB` it is
// `Union2<Union2<&A, &B>, &C>`, and the lent arms are moved into it.
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }

//~ emits: pub fn pair<'i_, 'u0_, T: crate::lent::Own + 'i_, S: crate::lent::Own + 'i_>(mut x: crate::unions::Union2<crate::lent::Ref<'u0_, T>, crate::lent::Ref<'u0_, S>>, f: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32, g: &'i_ mut dyn FnMut(crate::lent::Ref<'_, S>) -> i32) -> i32 {
//~ !emits: clone()
fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn f(v: AB) -> Int {
    return 1
}

fn g(v: C) -> Int {
    return v.n
}

//~ emits: crate::pair::<crate::unions::Union2<crate::A, crate::B>, crate::C>(match u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(crate::unions::Union2::U1(__v_)), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U1(crate::unions::Union2::U2(__v_)), crate::unions::Union3::U3(__v_) => crate::unions::Union2::U2(__v_) }
fn wide(u: A | B | C) -> Int => u {
    return pair<AB, C>(u)
}

fn main() [use] -> None {
    use StdConsole()
    let u: A | B | C = A { n: 1 }
    println("${wide(u)}")
    // An owned local is lent where it stands.
    //~ emits: crate::pair::<crate::unions::Union2<crate::A, crate::B>, crate::C>(match (&u).as_ref() {
    println("${pair<AB, C>(u)}")
}

type AnyABC = A | B | C
type AB = A | B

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

fn poke(x: Mut A | Mut B) -> None {
    when x {
        is A { add(x.xs, 9) }
        is B { x.name = "poked" }
    }
}

// The narrowed arm is lent where it stands: no copy of the `A`.
//~ emits: crate::touch::<crate::A>(&mut *u__3_, &mut |mut x| {
//~ !emits: clone()
fn wide(u: Mut A | Mut B | Mut C) -> None {
    if u is Mut A | Mut B {
        touch(u, (x) -> poke(x)) over *
    }
}

fn main() -> None {
    let m: Mut A | Mut B | Mut C = Mut A { xs: Mut List(1, 2) }
    wide(m)
}

//--- a_narrowed_name_is_lent_to_a_generic_slot
// The union of borrows a narrowing holds is the slot's lent form at `T = A`,
// `S = B`: passed as it is.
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

//~ emits: return crate::pair::<crate::A, crate::B>((match u { crate::unions::Union3::U1(__v_) => crate::unions::Union2::U1(__v_), crate::unions::Union3::U2(__v_) => crate::unions::Union2::U2(__v_), crate::unions::Union3::U3(__v_) => unreachable!("salvo: unreachable union arm"), #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") }), &mut |__a0_: &crate::A| crate::f(__a0_), &mut |__a0_: &crate::B| crate::g(__a0_));
//~ !emits: clone()
fn wide(u: A | B | C) -> Int => u {
    if u is A | B {
        return pair(u)
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println("${wide(A { n: 6 })}")
}

type AnyABC = A | B | C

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

fn bump(p: Mut P) -> Int {
    add(p.xs, 1)
    return size(p.xs)
}

fn q<T>(x: Mut T | Mut Str, n: Int, f: (v: Mut T) -> None) -> None {
    if x is Mut T {
        f(x)
    }
}

fn main() -> None {
    let a = Mut P { xs: Mut List<Int>() }
    //~ emits: { let __arg1__ = crate::bump(&mut a); crate::q::<crate::P>(crate::unions::Union2::U1(&mut a), __arg1__, &mut |mut v| {
    //~ !emits: clone()
    q(a, bump(a), (v) -> { add(v.xs, 7) })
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
