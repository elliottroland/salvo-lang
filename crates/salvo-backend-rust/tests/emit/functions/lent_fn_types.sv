// [rs-lent] [rs-fn-field] [rs-opt-borrow] A fn type takes each kept
// parameter in its lent form at every position (a parameter, a struct's
// field, a list's element, a local, a kept closure), as a fn of that type
// takes it, so a fn value passes where a fn of its type is expected
// without a copy. Run data: `salvo-cli/tests/run/types/lent_fn_types.sv`.

//--- a_union_fn_type_is_its_union_of_borrows
// `(v: AB) -> Int` is `Fn(Union2<&A, &B>)`, as `fab` takes it: the
// adapters forward the union of borrows as it is.
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }

//~ emits: pub f: std::sync::Arc<dyn Fn(crate::unions::Union2<&crate::A, &crate::B>) -> i32 + Send + Sync>,
struct Holder { f: (v: AB) -> Int }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

fn fab(v: AB) -> Int {
    return when v {
        is A { v.n }
        is B { size(v.s) }
    }
}

fn g(v: C) -> Int {
    return v.n * 100
}

//~ emits: let mut h = |__a0_: crate::unions::Union2<&crate::A, &crate::B>| crate::fab(__a0_);
//~ emits: let mut hold: crate::Holder = crate::Holder { f: std::sync::Arc::new(move |__a0_: crate::unions::Union2<&crate::A, &crate::B>| crate::fab(__a0_)) };
//~ emits: let mut fs = crate::std_core_list::List__T_TArray_::<std::sync::Arc<dyn Fn(crate::unions::Union2<&crate::A, &crate::B>) -> i32 + Send + Sync>>(std::sync::Arc::new(h), crate::lent::SalvoArray(vec![]));
//~ emits: &mut |__a0_: crate::unions::Union2<&crate::A, &crate::B>| (hold.f)(__a0_)
//~ emits: &mut |__a0_: crate::unions::Union2<&crate::A, &crate::B>| (k)(__a0_)
//~ !emits: clone()
//~ !emits: .as_ref())
fn main() [use] -> None {
    use StdConsole()
    let u: A | B | C = B { s: "hello" }
    let h: (v: AB) -> Int = fab
    println("${pair<AB, C>(u, f = h)}")
    let hold = Holder { f: fab }
    println("${pair<AB, C>(u, f = hold.f)}")
    let fs = List(copy(h))
    for k in fs {
        println("${pair<AB, C>(u, f = k)}")
    }
}

type AnyABC = A | B | C
type AB = A | B

//--- a_fn_over_a_union_of_variables_takes_the_arms_lent_forms
// `?f: (v: T | S)` is `FnMut(Union2<Ref<'_, T>, Ref<'_, S>>)`, forwarded as
// it is to a slot bound to `T | S`; the union parameter's lent arms share
// one lifetime, so they regroup into the nested slot.
struct A { n: Int }
struct B { s: Str }
struct C { n: Int }

fn pair<T, S>(x: T | S, ?f: (v: T) -> Int, ?g: (v: S) -> Int) -> Int => x {
    return when x {
        is T { f(x) }
        is S { g(x) }
    }
}

//~ emits: pub fn outer<'i_, 'u0_, T: crate::lent::Own + 'i_, S: crate::lent::Own + 'i_, U: crate::lent::Own + 'i_>(mut x: crate::unions::Union3<crate::lent::Ref<'u0_, T>, crate::lent::Ref<'u0_, S>, crate::lent::Ref<'u0_, U>>, f: &'i_ mut dyn FnMut(crate::unions::Union2<crate::lent::Ref<'_, T>, crate::lent::Ref<'_, S>>) -> i32, g: &'i_ mut dyn FnMut(crate::lent::Ref<'_, U>) -> i32) -> i32 {
//~ emits: , &mut *f, &mut *g);
//~ !emits: clone()
fn outer<T, S, U>(x: T | S | U, ?f: (v: T | S) -> Int, ?g: (v: U) -> Int) -> Int => x {
    return pair<T | S, U>(x)
}

fn f(v: AB) -> Int {
    return 1
}

fn g(v: C) -> Int {
    return v.n
}

//~ emits: &mut |__a0_: crate::unions::Union2<&crate::A, &crate::B>| crate::f(__a0_)
fn main() [use] -> None {
    use StdConsole()
    let u: A | B | C = A { n: 1 }
    println("${outer<A, B, C>(u)}")
}

type AnyABC = A | B | C
type AB = A | B

//--- a_stored_fn_field_over_a_variable_bounds_it
// A struct's fn field over `T` takes `Ref<'_, T>` (`Mut<'_, T>` written
// `Mut`), so the struct bounds `T` by the lent form.
struct P canbe Mut { n: Int }

//~ emits: pub struct Weigher<T: crate::lent::Lent> {
//~|     pub weigh: std::sync::Arc<dyn Fn(crate::lent::Ref<'_, T>) -> i32 + Send + Sync>,
//~ emits: crate::lent::lent_by_clone!([T: crate::lent::Lent] Weigher<T>);
struct Weigher<T> { weigh: (x: T) -> Int }

//~ emits: pub struct Toucher<T: crate::lent::LentMut> {
//~|     pub touch: std::sync::Arc<dyn Fn(crate::lent::Mut<'_, T>) + Send + Sync>,
struct Toucher<T> { touch: (x: Mut T) -> None }

fn size_of(s: Str) -> Int {
    return size(s)
}

fn bump(p: Mut P) -> None {
    p.n = p.n + 1
}

//~ emits: pub fn touch_twice<T: crate::lent::Own + crate::lent::LentMut>(
fn touch_twice<T>(x: Mut T, t: Toucher<T>) -> None => x: Mut, t {
    t.touch(x)
    t.touch(x)
}

//~ emits: crate::Weigher { weigh: std::sync::Arc::new(move |__a0_: &str| crate::size_of(__a0_)) };
//~ emits: crate::Toucher { touch: std::sync::Arc::new(move |__a0_: &mut crate::P| crate::bump(&mut *__a0_)) };
fn main() [use] -> None {
    use StdConsole()
    let w = Weigher<Str> { weigh: size_of }
    println("${w.weigh("abc")}")
    let p = Mut P { n: 1 }
    let t = Toucher<P> { touch: bump }
    touch_twice(p, t)
    println("${p.n}")
}

//--- bounds_reach_through_fields_and_a_kept_closure_owns_lent_arms
// A struct reached twice through fields bounds both variables; a fn naming
// a `Mut`-lending struct bounds its variable `LentMut`; `Mut A | Mut B` in
// a fn type is a union of `&mut` borrows; a kept closure's capture of a
// union of lent arms is its own, owned arm by arm.
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }

struct Weigher<T> { weigh: (x: T) -> Int }

//~ emits: pub struct Outer<T: crate::lent::Lent, U: crate::lent::Lent> {
struct Outer<T, U> { a: Weigher<T>, b: Weigher<U> }

struct Toucher<T> { touch: (x: Mut T) -> None }

//~ emits: pub fix: std::sync::Arc<dyn Fn(crate::unions::Union2<&mut crate::A, &mut crate::B>) + Send + Sync>,
struct Fixer { fix: (v: Mut A | Mut B) -> None }

fn fix(v: Mut A | Mut B) -> None {
    when v {
        is A { v.n = v.n + 100 }
        is B { v.s = "fixed" }
    }
}

fn wab(v: A | B) -> Int {
    return 1
}

//~ emits: pub fn holds<T: crate::lent::Own + crate::lent::LentMut>(t: &crate::Toucher<T>) -> i32 {
fn holds<T>(t: Toucher<T>) -> Int => t {
    return 1
}

fn count<T, U>(o: Outer<T, U>) -> Int => o {
    return 2
}

//~ emits: { let mut x: crate::unions::Union2<T, S> = match x { crate::unions::Union2::U1(__v_) => crate::unions::Union2::U1(<T as crate::lent::Own>::own(__v_)), crate::unions::Union2::U2(__v_) => crate::unions::Union2::U2(<S as crate::lent::Own>::own(__v_)) }; move || -> i32 {
fn stash2<T, S>(x: T | S, ?w: (v: T | S) -> Int) -> () -> Int => x {
    return () -> w(x)
}

//~ emits: crate::Fixer { fix: std::sync::Arc::new(move |mut __a0_: crate::unions::Union2<&mut crate::A, &mut crate::B>| crate::fix(
fn main() [use] -> None {
    use StdConsole()
    let f = Fixer { fix: fix }
    let u: Mut A | Mut B = Mut B { s: "x" }
    f.fix(u)
    let k = stash2<A, B>(A { n: 9 }, w = wab)
    println("${k()}")
}

type AOrB = A | B

//--- a_handler_bounds_a_variable_its_constructor_fn_lends_mutably
struct P canbe Mut { n: Int }

effect Poke<T> {
    fn poke(x: T) -> Int => x
}

//~ emits: pub struct Poker<T: crate::lent::Own + crate::lent::LentMut + Send + Sync + 'static> {
//~|     touch: std::boxed::Box<dyn Fn(crate::lent::Mut<'_, T>) + Send + Sync>,
//~|     weigh: std::boxed::Box<dyn Fn(crate::lent::Ref<'_, T>) -> i32 + Send + Sync>,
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

//--- structs_naming_each_other_are_bounded_to_a_fixpoint
//~ emits: pub struct A<T: crate::lent::Lent, S: crate::lent::Lent> {
struct A<T, S> { f: List<B<S, T>>, k: (x: T) -> Int }
//~ emits: pub struct B<X: crate::lent::Lent, Y: crate::lent::Lent> {
struct B<X, Y> { g: List<A<X, Y>> }

fn sz(s: Str) -> Int {
    return size(s)
}

fn main() [use] -> None {
    use StdConsole()
    let a = A<Str, Int> { f: List<B<Int, Str>>(), k: sz }
    println("${a.k("abc")}")
}

//--- a_kept_closure_capturing_a_lent_arm_beside_a_borrow_is_refused
// `T | A` is lent as `Union2<Ref<'_, T>, &A>`: no `Own` copies the `&A`
// arm into the kept closure.
struct A { n: Int }

//~ refused[rs-lent:kept-capture]
fn mix<T>(x: T | A, ?w: (v: T | A) -> Int) -> () -> Int => x {
    return () -> w(x)
}

fn wai(v: Int | A) -> Int {
    return 1
}

fn main() [use] -> None {
    use StdConsole()
    let k = mix<Int>(3, w = wai)
    println("${k()}")
}

type IntOrA = Int | A

//--- a_parameter_handed_to_a_fields_fn_value_stays_lent
// A field's fn type takes its parameters' lent forms, so a parameter handed
// to it as it is is lent too (`Mut<'_, T>`, `Ref<'_, T>`), reborrowed or
// passed on: no plain `&T` is kept for it.
struct P canbe Mut { n: Int }

struct Toucher<T> { touch: (x: Mut T) -> None }

struct Weigher<T> { weigh: (x: T) -> Int }

fn bump(p: Mut P) -> None {
    p.n = p.n + 1
}

fn weight(p: P) -> Int {
    return p.n
}

//~ emits: pub fn touch_twice<T: crate::lent::Own + crate::lent::LentMut>(mut x: crate::lent::Mut<'_, T>, t: &crate::Toucher<T>) {
//~ emits: __callee__1_(<T as crate::lent::LentMut>::reborrow(&mut x))
//~ emits: __callee__2_(<T as crate::lent::LentMut>::reborrow(&mut x))
fn touch_twice<T>(x: Mut T, t: Toucher<T>) -> None => x: Mut, t {
    t.touch(x)
    t.touch(x)
}

//~ emits: pub fn weigh_twice<T: crate::lent::Own>(mut x: crate::lent::Ref<'_, T>, w: &crate::Weigher<T>) -> i32 {
//~ emits: __callee__2_(x)
fn weigh_twice<T>(x: T, w: Weigher<T>) -> Int => x, w {
    return w.weigh(x) + w.weigh(x)
}

fn main() [use] -> None {
    use StdConsole()
    let p = Mut P { n: 1 }
    touch_twice(p, Toucher<P> { touch: bump })
    println("${p.n} ${weigh_twice(p, Weigher<P> { weigh: weight })}")
}
