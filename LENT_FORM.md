# The lent form: kept generic values on Rust

A design document (2026-11-29), being built: packages 1–5 and 7 are done (see "Size"). The user approved the direction on 2026-11-28 ("Views look
good. Let's proceed with them. If they become too cumbersome we can always evolve them later"; the
backend already uses "view" for `[rs-view]`, so this is the **lent form**). It is the fix for the
class-B cases of [IMPLICIT_CLONING.md](IMPLICIT_CLONING.md), and the user's rule behind it is: "if a
parameter of type T is kept, and T ends up being a union, then we should treat that as every branch of
the union being kept." When it lands it retires into COMPLETED.md (a "Design record" section) and
BACKEND_SPEC.rust.md (`[rs-lent]`).

**The problem.** On Rust a kept parameter is a borrow, and a kept union is a union of borrows
(`Union2<&A, &B>`, `[rs-opt-borrow]`), so kept-ness already distributes over a union's arms. A kept `T`
in a generic body is `&T`, though, so a generic called at `T = A | B` needs an owned `Union2<A, B>` to
borrow. From a kept `Union3<&A, &B, &C>` there is none, and the call either fails rustc (today) or
needs a clone (the implicit copy the user wants gone).

**The idea.** Every type gets a *lent form*, the shape a kept value of it takes: `&A` for a struct,
`&str` for a `Str`, the value itself for a `Copy` scalar, `Union2<&A, &B>` for a union, `Option<&A>` for
an optional. A generic body holds a kept `T` as `Ref<'a, T>`; an owned `T` comes only from an explicit
`copy`, which becomes `T::own`. For a concrete type, `Ref` normalizes to exactly today's kept-parameter
rendering, so this extends `[rs-opt-borrow]` to type variables.

**Status.** A hand-written prototype (8 tests, stable rustc 1.98, no clone anywhere) is kept in the
gitignored `notes/lent-proto-files/` (`src/lib.rs`; `exp/` for the failing and passing probes). The
design questions in the section below carry the agent's recommendations, decided by the user on 2026-11-29 (section "Decisions").

**Terms.** *Kept* means a function does not consume a parameter; whether it may write is the type's
`Mut`, not kept-ness. The backend's names: a kept parameter without `Mut` is *lent* (`&T`, `Ref<'a, T>`
here), one with `Mut` (or `Mut` elements) is *lent mutably* (`&mut T`, `Mut<'a, T>` here).

## Verdict

The design holds on stable Rust. The trait cannot be the lifetime GAT from
the brief, though: it has to be a lifetime-parameterized trait with an
implied-bound default parameter. Nothing in cases 1–8 needs a clone. Four
rustc constraints shape what the emitter writes:

1. **GAT form fails under higher-ranked implicits.** With
   `type Ref<'a>: Copy where Self: 'a`, an implicit `&mut dyn FnMut(T::Ref<'_>)`
   is `dyn for<'b> FnMut(T::Ref<'b>)`. Proving that well-formed for every
   `'b` needs `T: 'b` for every `'b`, which means `T: 'static`. Errors seen
   (`errors-v1.txt`, `exp/g.rs`):
   - inside a generic body calling `pair::<Union2<X, Y>, C>(…)`:
     `` error: `X` does not live long enough `` (and the same for `Y`);
   - at `T = &'x A` (a [rs-generic-proj] projection binding):
     `error[E0521]: borrowed data escapes outside of function … argument requires that '1 must outlive 'static`.
   The fix is Sabrina Jewson's "better alternative to lifetime GATs":
   `trait LentAt<'a, _B = &'a Self>`. The default `&'a Self` puts
   `Self: 'a` inside the `for<'a>` binder. With it both failures compile
   (`exp/c.rs`, and `proj_binding` / `outer3` in the prototype).
2. **A borrowed `dyn` over a projection needs a named lifetime.** If
   `&mut dyn FnMut(Ref<'_, T>) -> i32` is written alone, rustc reports
   `error[E0311]: the parameter type T may not live long enough … so that the reference type &mut dyn for<'a> FnMut(<T as LentAt<'a>>::Ref) -> i32 does not outlive the data it points at`.
   This happens with either trait form. A plain `&T` inside the dyn gets an
   implied bound, but a projection does not. The fix is one lifetime `'i_`
   for the fn's implicit borrows plus `T: 'i_` on each variable they
   mention: `fn pair<'a, 'i_, T: Own + 'i_, S: Own + 'i_>(…, f: &'i_ mut dyn FnMut(Ref<'_, T>) -> i32, …)`.
   `&mut impl FnMut(Ref<'_, T>)` does not need it (`exp/d2.rs` `with_impl`).
3. **A lent `T` is invariant in its lifetime inside a generic body.** It is
   a projection, so it does not shrink the way `&T` does. When one slot
   receives lends of two lifetimes, the longer one must be shortened by
   hand with `T::shorten(x)`. Without it, a local `best` seeded from a
   parameter, or a call handing a parameter and a local's lend to one
   `'l`, fails with `error[E0597]: local does not live long enough … argument requires that local is borrowed for 'a`.
   Implicits whose parameters each have their own elided lifetime
   (`FnMut(Ref<'_, T>, Ref<'_, T>)`, e.g. `?eq`) mix lifetimes without
   `shorten` (`index_in_copy`).
4. **An implicit answering a kept `T` cannot be higher-ranked over a
   projection.** `dyn for<'l> FnMut(Ref<'l, T>, Ref<'l, T>) -> Ref<'l, T>`
   fails with `error[E0582]: binding for associated type Output references lifetime 'l, which does not appear in the trait input types`.
   Two shapes work. (a) Tie the result to the caller's named lifetime, as
   [rs-fn-lend]'s `self.f.tie` does today for `&T` (`choose_tied`). (b) Add
   a witness parameter `&'l ()` last (`choose`). The witness costs a
   `_: &()` parameter in every closure at the call site.

## The trait (exact code, `notes/lent-proto-files/src/lib.rs` `mod lent`)

```rust
pub trait LentAt<'a, _B = &'a Self> {
    type Ref: Copy;
    fn lend(&'a self) -> Self::Ref;
}
pub trait Lent: for<'a> LentAt<'a> {
    /// The same lent value at a shorter lifetime (a lent `T` is invariant).
    fn shorten<'b, 'a: 'b>(r: Ref<'a, Self>) -> Ref<'b, Self>;
}
pub type Ref<'a, T> = <T as LentAt<'a>>::Ref;

/// `copy`: where `T: Clone` is written today, `T: Own` is.
pub trait Own: Lent + Clone {
    fn own(r: Ref<'_, Self>) -> Self;
}

pub trait LentMutAt<'a, _B = &'a Self> {
    type Mut;
    fn lend_mut(&'a mut self) -> Self::Mut;
}
pub type Mut<'a, T> = <T as LentMutAt<'a>>::Mut;
pub trait LentMut: Lent + for<'a> LentMutAt<'a> {
    fn reborrow<'b, 'a: 'b>(m: &'b mut Mut<'a, Self>) -> Mut<'b, Self>;
    fn read<'b, 'a: 'b>(m: &'b Mut<'a, Self>) -> Ref<'b, Self>;
}
```

The impls are written by macros (`lent_by_ref!` for structs and host types,
`lent_by_value!` for Copy scalars) or by hand (String, `Option`, `UnionN`,
`&'x X`, `Arc<F>`):

| type | `Ref<'a, _>` | `Mut<'a, _>` | `own` |
|---|---|---|---|
| struct `A`, generic `Box2<T>`, linear `Lin` | `&'a A` | `&'a mut A` | `clone` (none for linear) |
| `String` | `&'a str` | `&'a mut String` | `to_string` |
| `i32`, `bool`, … (Copy scalars) | itself | `&'a mut i32` | identity |
| `Vec<T>`, `VecDeque<T>` | `&'a Vec<T>` (whole, as a kept `List` is today) | `&'a mut Vec<T>` | `clone` (`T: Clone`) |
| `Option<T>` | `Option<Ref<'a, T>>` | `Option<Mut<'a, T>>` | `map(own)` |
| `Union2<T1, T2>`, `Union3<…>` | `Union2<Ref<'a, T1>, Ref<'a, T2>>` | `Union2<Mut<'a, T1>, Mut<'a, T2>>` | per arm |
| `&'x X` (read-only projection binding) | `&'x X` (its own lifetime) | — | identity |
| `Arc<F>` (fn value) | `&'a Arc<F>` | — | `clone` |

A concrete instance normalizes to today's kept-parameter rendering. For
example, `Ref<'a, Union2<A, B>>` is `Union2<&'a A, &'a B>` and
`Ref<'a, Option<String>>` is `Option<&'a str>`. The lent form therefore
generalizes [rs-opt-borrow] to type variables and does not compete with it.

## Call-site shapes (as tested)

**2. `pair`**

```rust
pub fn pair<'a, 'i_, T: Own + 'i_, S: Own + 'i_>(
    x: Union2<Ref<'a, T>, Ref<'a, S>>,
    f: &'i_ mut dyn FnMut(Ref<'_, T>) -> i32,
    g: &'i_ mut dyn FnMut(Ref<'_, S>) -> i32) -> i32 {
    match x { Union2::U1(x__1_) => f(x__1_), Union2::U2(x__2_) => g(x__2_) }
}
// T = A | B, S = C, from a kept Union3<&A, &B, &C>: borrows moved, no clone
pair::<Union2<A, B>, C>(
    match u { Union3::U1(v) => Union2::U1(Union2::U1(v)), Union3::U2(v) => Union2::U1(Union2::U2(v)), Union3::U3(v) => Union2::U2(v) },
    &mut |__a0_: Union2<&A, &B>| show(__a0_), &mut |__a0_: &C| cint(__a0_))
// T = A, S = B from a kept Union2<&A, &B>: passed as is
pair::<A, B>(u, &mut |__a0_: &A| fa(__a0_), &mut |__a0_: &B| fb(__a0_))
// from an OWNED Union3<A, B, C> local: `match u.lend() { … }` (or `match &u { … }`); u stays owned
// T = &A (projection binding): pair::<&A, B>(Union2::U1(a), &mut |__a0_: &A| fa(__a0_), …) — no `&&A`
```

The closure for an implicit is annotated with the normalized lent form of
the binding. Today it is `&Union2<B, C>` followed by `.as_ref()`; with the
lent form it is `Union2<&B, &C>` and nothing else.

**3. Returning a kept `T`.** `pub fn first<'a, T: Own>(xs: &'a Vec<T>) -> Ref<'a, T> { xs[0].lend() }`.
At `T = Union2<A, B>` over a `Vec<Union2<A, B>>` it answers
`Union2<&A, &B>`, which goes straight to `show`.
`pick<'a, T>(a: Ref<'a, T>, b: Ref<'a, T>, c) -> Ref<'a, T>` also works.
Std's real `first` is a `Placed` locator (see the Placed section), so this
shape applies to non-locator results (`-> T in a, b`).

**4. Keep one `T`, own another, and `copy`.**
`keep_or_take<'a, 'i_, T: Own + 'i_>(a: Ref<'a, T>, b: T, h, …) -> T { h(a); h(b.lend()); b }`
works. The `canbe linear` variant uses `T: Lent` only. `copy(a)` becomes
`T::own(a)`, and `copy` of a list element becomes `T::own(xs[0].lend())`.

**5. Nested generics.**
- `outer` → `inner::<T>(x, &mut *f)`.
- A kept `T` passed where a kept `T?` is wanted is
  `inner::<Option<T>>(Some(x), &mut *f)`; it normalizes.
- `outer2<X, Y>` → `pair::<X, Y>(u, &mut *f, &mut *g)`.
- `outer3<X, Y>` binds pair's `T` to `Union2<X, Y>` inside a generic body
  and regroups `Union3<Ref<X>, Ref<Y>, &C>` by moving the lends.

The bounds propagate. `Union2<X, Y>: Own` follows from `X: Own, Y: Own`
through the impl, and `Ref<'b, Union2<X, Y>>` normalizes to
`Union2<Ref<'b, X>, Ref<'b, Y>>` in the generic body. An implicit spelled
with two binders (`dyn FnMut(Union2<Ref<'_, X>, Ref<'_, Y>>)`, or concrete
`dyn FnMut(Union2<&A, &B>)`) forwards as `&mut *f` where
`dyn for<'b> FnMut(Ref<'b, Union2<X, Y>>)` is wanted, because higher-ranked
trait-object subtyping accepts it (`exp/d2.rs` `fwd_generic`, `fwd_concrete`).

**6. `Mut T`.** A parallel `Mut<'a, T>` is required. `&mut T` cannot stay:
`grow_old::<Union2<A, B>>(n, …)` from a narrowed `Union2<&mut A, &mut B>`
is `error[E0308]: expected &mut Union2<A, B>, found Union2<&mut A, &mut B>`
(`exp/d.rs`), because there is no owned `Union2<A, B>` to borrow. With the
lent form:

```rust
pub fn grow<'a, 'i_, T: LentMut + 'i_>(mut v: Mut<'a, T>, f: &'i_ mut dyn FnMut(Mut<'_, T>)) {
    f(T::reborrow(&mut v));   // every use but the last reborrows
    f(v);
}
// wide_mut(u: Union3<&mut A, &mut B, &mut C>): narrowing MOVES the &mut arms
let u__1_: Union2<&mut A, &mut B> = match u { Union3::U1(v) => Union2::U1(v), Union3::U2(v) => Union2::U2(v), Union3::U3(_) => unreachable!() };
grow::<Union2<A, B>>(u__1_, &mut |__a0_: Union2<&mut A, &mut B>| grow_ab(__a0_));
// when u is used again: match &mut u { Union3::U1(v) => Union2::U1(&mut **v), … }
```

The tests check that the write reaches the original owned `Union3`
(`t6_mut`). They also cover reading through a mutable lend with
`T::read(&v)`, `Mut T?`, a list element (`xs[0].lend_mut()`), and a generic
body handing `Mut` down at `T = Union2<X, Y>`. Today's
`wide_mut`/`when_mut`/`opt_mut` write `Union2::U1((__v_).clone())` on an
`&mut A`, which clones the `A`, so the write is lost. That narrowing bug in
`convert_union` exists apart from the generic case.

**7. Trait objects and lifetimes.** The bodies tested:
- calls an implicit on its parameter, on a kept list's elements and on a
  local list's elements (`for<'b>` takes each);
- builds a local closure over the implicit plus a captured lent value and
  hands it down as another implicit;
- stores an implicit in `Arc<dyn Fn(Ref<'_, T>) -> i32 + Send + Sync>` and
  calls it twice.

All of these work once the trait shape and `'i_` from constraints 1 and 2
are in place. The struct field compiles without `T: 'static`
(`exp/e.rs`). Implicits answering a kept `T` are covered by constraint 4.

**8. `Copy`.** The trait requires `Ref: Copy`, and every impl satisfies it:
borrows, Copy scalars, and `Option`/`UnionN` of Copy (the derive is
conditional). `assert_copy::<Ref<'static, Union3<Box2<A>, Lin, i32>>>()`
holds, and so does the linear struct (`&Lin`). `twice` reads a lent value
twice with no clone. `Mut` is deliberately not Copy.

Also checked: a struct holding a lent `T` (`struct Held<'s, T: Lent> { v: Ref<'s, T> }`)
compiles. `==` on two lent values needs `where for<'x> Ref<'x, T>: PartialEq`
(`exp/d2.rs` `same`), which generic bodies avoid because they use `?eq`.

## Today's output, for contrast (`notes/lent-proto-files/sv-rs/main.rs`)

```rust
pub fn pair<T: Clone, S: Clone>(x: &Union2<T, S>, f: &mut dyn FnMut(&T) -> i32, g: &mut dyn FnMut(&S) -> i32) -> i32
// call: pair::<A, Union2<B, C>>((match u.clone() { … }), …)   → E0308 expected &Union2<A, Union2<B, C>>, found Union2<A, _>
// outer::<&A>(&xs[l], &mut |__a0_: &&A| { let __a0_ = *__a0_; fa(__a0_) })   → E0308 expected &&A, found &A
```

The lent form fixes both errors. The second becomes `outer::<&A>(&p, &mut |v: &A| fa(v))`
(`t5_nested`).

## Fit with `Placed` ([rs-place]) and [rs-generic-proj]

- **`Placed<M>`** (`ir_emit/placed.rs`, `runtime/seq.rs` ~240) decides how a
  locator answers a place of its `T`: a path for `Owned`, the element for
  `Stored`. The lent form decides how a kept `T` value is held. The two are
  independent, and a locator takes both bounds
  (`T: crate::lent::Own + crate::seq::Placed<__M_>`).
  - A caller resolving an `Owned` path gets `&xs[i]`, a borrowed
    `&UnionN<…>` ([when-proj-subject]). It lends that with `.lend()`
    (today `.as_ref()`).
  - Inside a `Placed` body, an element handed to an implicit becomes
    `T::read(c, &at).lend()`.
  - `Stored` at a Copy or `&X` binding agrees with the lent form: both
    `Ref<&X>` and `Ref<i32>` are the value itself.
  - Neither replaces the other. Places exist so a body can write its
    container while holding one, and a lend is a borrow.
- **[rs-generic-proj]** (`ir_emit/generic_proj.rs`):
  - **Read-only projection bindings** (`T = A in xs`, rendered `T = &'x A`)
    become simpler. `impl LentAt for &'x X { type Ref = &'x X }` lends the
    borrow at its own lifetime, so the `&&A` callbacks and the
    `let __a0_ = *__a0_` deref in `free_callbacks` go away. The implied-bound
    trick is what allows a non-`'static` `T` here (the GAT form failed with
    E0521).
  - **Position bindings** (`usize`, path structs) are Copy, so they lend as
    themselves. Nothing changes.
  - **The refusals** in `keeps_fn_over` (§7 clauses 1–2) are unaffected:
    they concern keeping fn values, not how a value is lent.
- **[rs-opt-borrow]** (`kept_union`, `borrowed_arms`): its exclusion
  "a union mentioning a type variable keeps `&UnionN<…>`" is exactly what
  the lent form removes. Its "a fn or nested-union arm" exclusion can also
  go: `Arc<F>` lends as `&Arc<F>`, and a nested union lends per arm.
- **One conflict.** A Salvo `Array<T>` and a `List<T>` are both `Vec<T>`.
  A kept Array is `&[T]` and a kept List is `&Vec<T>`, but `Ref<Vec<T>>`
  can only be one of them. I chose `&Vec<T>`. A kept `Array` handed to a
  generic at `T = Array<X>` then cannot be lent, since there is no `&Vec`
  behind a `&[T]`. Today's `&T` has the same problem, so this is not new.

## Decisions (the user, 2026-11-29)

The user accepted the recommendations of questions 1–6, 8 and 9 below ("I'm fine with all of these but
(7)"). For question 7 the user chose **a Rust type of its own for `Array`**, named **`SalvoArray`** ("like
we've done for SalvoMap and SalvoSet elsewhere"): a newtype over `Vec<T>` (converting a `Vec` into it is
free, where `into_boxed_slice` reallocates a `Vec` with spare capacity). Its lent forms differ from
`List`'s, which is why it needs its own type:

| | lent (`Ref`) | lent mutably (`Mut`) |
|---|---|---|
| `Array<X>` (`SalvoArray<X>`) | `&[X]` | `&mut [X]` |
| `List<X>` (`Vec<X>`) | `&Vec<X>` | `&mut Vec<X>` |

An array can be a run of a list or of another array (`xs[a..b]`, `[col-slice]`), so there may be no
`Vec` of its own to borrow, and a lent array is a slice; a `Mut List` must be `&mut Vec<X>`, since adding
an element needs the `Vec`. With one Rust type for both, a generic at `T = Array<X>` could not lend a kept
array (today it fails rustc E0308: `measure::<Vec<i32>>(a, …)` given `a: &[i32]`), and a lent-mutably `T`
could not serve both. It is its own package, after the core lent-form packages: every array host
function and the variadic boundary change type; lent parameters render as today. (On Rust std's map and
set types are `Map`/`Set` in `lib/platform/std/core/{map,set}.rs`; `SalvoMap`/`SalvoSet` are the Kotlin
host classes. `SalvoArray` follows the Kotlin naming.)

## Design questions for the user

1. **Trait spelling.**
   - (a) The `LentAt<'a, _B = &'a Self>` trait plus the alias trait `Lent`
     and the type aliases `crate::lent::Ref<'a, T>` / `Mut<'a, T>`.
   - (b) The lifetime GAT from the brief.

   (b) forces `T: 'static` on every higher-ranked implicit, which rules out
   projection bindings and borrowing structs.
   **Recommend (a).** It is the only shape that passed.
2. **Implicit borrows: `'i_` + `T: 'i_` on dyn, or `&mut impl FnMut`?**
   `impl` avoids `'i_` but monomorphizes each implicit. That multiplies
   code size and risks unbounded instantiation when a recursive generic
   fn passes a wrapping closure.
   **Recommend dyn + `'i_`:** one lifetime per fn, added only when an
   implicit mentions a type variable.
3. **Implicits answering a kept `T` (`?pick: (a: T, b: T) -> T in a, b`).**
   - (a) Tie to a named lifetime, as [rs-fn-lend] does today: not
     higher-ranked, so a body cannot hand it a local's lend.
   - (b) A witness `&'l ()` parameter: higher-ranked, but every closure
     gains a `_: &()` parameter.

   **Recommend (a)**, since it keeps today's behaviour. Use (b) only if a
   std body needs to pass locals.
4. **Where to spell `shorten`.**
   - (a) At every use of a lent parameter that flows into a local or into a
     call slot that shares a lifetime: needs a small analysis.
   - (b) On every read of a lent parameter of a type-variable type: always
     safe, since it is the identity and inference picks the lifetime, but
     noisy.
   - (c) Give each kept parameter its own lifetime unless the result
     borrows it, and shorten only at local bindings and assignments.

   **Recommend (c).** It mirrors `&T` elision, and the remaining sites are
   syntactic.
5. **Bound every type variable, or only those a fn keeps?** Every type that
   can bind `T` then needs impls: structs, enums, host/platform types,
   tuples, `TupleN`, borrowing structs (`'s_`), fn values, handles, `Dyn`,
   `Slot`.
   - (a) Always `Own` (`Lent` for `canbe linear`), replacing `Clone`.
   - (b) Only on variables kept somewhere, transitively.

   **Recommend (a).** It is simpler, and a missing impl is a loud E0277
   rather than wrong code.
6. **Concrete fn types with kept union parameters.** Today a fn value
   `(v: A | B) -> Int` is `FnMut(&Union2<A, B>)` while a fn of that type
   takes `Union2<&A, &B>`. A held fn value of this type cannot be passed
   to `pair<A | B, C>` as an implicit, because nothing converts
   `Union2<&A, &B>` back to `&Union2<A, B>` without a clone.
   **Recommend rendering a kept parameter in a fn type as its lent form
   everywhere** (fn types, struct fn fields, implicits), so fn types match
   fns.
7. **`Ref<Vec<T>>`: `&Vec<T>` or `&[T]`?** `&[T]` would also make kept
   Arrays lendable, but every kept-List fn passed as an implicit would
   break unless kept Lists render `&[T]` too, which is a larger change.
   **Recommend `&Vec<T>` now.** Record the Array asymmetry, which exists
   today.
8. **Kept tuples:** whole (`&(A, B)`, as today) or per element
   (`(Ref<A>, Ref<B>)`)? The user's rule is about unions only.
   **Recommend whole**, unless tuples of unions turn out to need the same
   no-clone regrouping.
9. **Does "a kept `T` bound to a union keeps every arm" belong in
   LANGUAGE_SPEC as a core rule?** Kotlin does nothing different, so by
   [backend-core-layers] it is a Rust spelling. **Recommend an `rs-lent`
   rule in BACKEND_SPEC.rust.md**, plus a sentence in the generics page
   stating the semantics (no implicit copy at a union binding).

## What the emitter change touches (estimate)

**Runtime**
- New `crates/salvo-backend-rust/runtime/lent.rs`: the trait,
  `lent_by_ref!`, `lent_by_value!`, and the impls for String, scalars,
  `Vec`/`VecDeque`, `Option`, `&X`, `Arc`.
- Mount it as `generate_seq_file` (`emit.rs:192`) mounts `seq.rs`. (Built
  without a `needs_lent` flag: it is part of every program, see package 1 below.)

**Unions**
- `emit.rs:217` `generate_unions_file`: per `UnionN`, emit
  `LentAt`/`Lent`/`Own`/`LentMutAt`/`LentMut` (about 60 lines per arity,
  generated).

**Per-type impls**
- `ir_emit/decls.rs:403` `struct_decl`: by-ref impls, including generic
  parameters and borrowing structs' `'s_`. A linear struct gets no `Own`.
- `ir_emit/actors.rs:92` `enum_decl`.
- `decls.rs:797` `platform_type`: an impl per host type, added to the
  asserted contract.
- Tuples (`tuples/TupleN.rs` and Rust 2- and 3-tuples).

**Bounds and signatures**
- `decls.rs:343` `generics` and `decls.rs:1370` `fn_decl_mode`:
  - `Clone` becomes `crate::lent::Own`, or `Lent` for `canbe linear`.
  - Add `'i_` and `T: 'i_`.
  - Platform `Send + 'static` bounds gain `Lent`.
- `decls.rs:231` `param_ty`: a kept or `Mut` parameter whose type mentions
  a type variable renders `crate::lent::Ref<'_, T>` / `Mut<'_, T>` by value.
- `ir_emit/mod.rs:654` `unalias_params`, `mod.rs:682` `kept_union` (drop
  the `mentions_var` and nested-union exclusions), and `mod.rs:1011`
  `borrowed_arms`: a type-variable arm becomes its lent form, which needs
  a new marker or rendering beside `proj`/`ref`.
- `decls.rs:251` `fn_ty`:
  - fn-type parameters in Lent or LentMut mode over type variables, and
    concrete kept unions (question 6);
  - the [rs-fn-lend] tie with `Ref`.
- `decls.rs:681` `ret_lifetime`: `-> T in …` (non-locator) answers
  `Ref<'a_, T>`.
- `decls.rs:70` `ty`: renders the lent form of a variable.

**Bodies** (`ir_emit/body.rs`, the largest part)
- `storage_ty` :5280: a kept type-variable parameter, and a generic result
  answering `Ref`, are stored as the lent form. A borrowed union can then
  be stored two ways, as `&UnionN` from a path/for element or as
  `UnionN<&…>` from a lend, and `storage_ty` must say which.
- `lend_value` :5301, `lend_value_of` :5344, `hoist_lend` :5385:
  `.lend()` / `.lend_mut()` for an owned value or an `&T`; a lent value
  passes through.
- `convert_union` :3686 / `rewrap` :3777: regroup lends by move, with no
  `.clone()` on borrow arms, which also fixes the lost-write bug.
- `copy` becomes `T::own`.
- Reborrow every non-last use of a `Mut` lent value (`T::reborrow(&mut v)`),
  and use `T::read` for reads through it.
- `shorten` per question 4.
- Implicit-argument closures are annotated with the normalized lent type.

**Generic projections and callbacks**
- `ir_emit/generic_proj.rs:577` `free_plan` / `:900` `free_callbacks`:
  drop the `&&X` deref for read-only projection bindings.
- `ir_emit/rooted.rs`, `slots.rs`, `bundle.rs`: callbacks over elements
  (`elem(&*__r_)`) gain `.lend()`. These need an audit; they already
  branch on `fn_ty_param_mode`.

**Host code**
- `lib/platform/std/core/{list,map,set,sorted,deque}.rs`: kept bare-`T`
  parameters become `Ref<'_, T>`, and the `cmp`/`eq`/`hash` types become
  `FnMut(Ref<'_, K>)`.
  - Examples: `list.rs:167` `search_sorted_by(elem: &T, cmp: FnMut(&T, &T))`,
    `map.rs:10` `HashFn`/`EqFn`, `map.rs:220` `get`, `:277` `contains_key`,
    sorted-set `contains`/`remove_elem`, map `remove_key`.
  - Each entry the host compares is lent with `k.lend()`.
  - About 10 std platform fns keep a bare type variable.
  - Then regenerate the ABI glue `lib/platform/**/*.sv.rs` (see the
    `regen-std-host-project` memory).

**Specs and tests**
- Specs: rewrite BACKEND_SPEC.rust.md [rs-opt-borrow], add [rs-lent], and
  touch [rs-generic-proj], [rs-place] and [rs-fn-lend].
- Goldens: every generic fn's bounds and kept parameters change. There
  are about 1,400 `: Clone`-bounded `pub fn`s across `examples/*/rust`
  and `lib/platform` (142 files), all mechanical.
- New run-data cases: the `pair`/`grow` programs (`notes/census-cases/copy-main.sv`).
- The Kotlin backend is untouched.

**Size:** a multi-package change under the AGENTS.md "Large changes"
procedure:
1. runtime and per-type impls, with byte-identical output apart from the
   added impls;
2. signatures and bounds (**done** 2026-12-02, with 3);
3. bodies (lend, convert, `own`, reborrow, `shorten`) (**done** 2026-12-02; `shorten` and the
   `-> T in x` result with package 5);
4. fn types (question 6) (**done** 2026-12-02);
5. host fns and glue regeneration (**done** 2026-12-02, with the deferred lent results);
6. the projection-binding cleanup;
7. `SalvoArray` (question 7's decision) (**done** 2026-12-02).

**Package 1: done** (2026-11-29; BACKEND_SPEC.rust.md [rs-lent]). What it built, and what packages 2–7
must know:
- `runtime/lent.rs` is **always** part of a program (and of the ABI crate), as `crate::lent`; a
  project module named `lent` is mounted as `lent_`.
- The macros are **path-scoped**, `crate::lent::lent_by_ref!` / `lent_by_clone!` / `lent_by_value!`
  (`pub(crate) use` in `lent.rs`), not `#[macro_export]`: the run data's batches rename each program's
  `crate::x` to `crate::pN::x` unless `x` is a shared module (`run_data.rs` `rs_rebase`), which a
  crate-root macro would not survive. `lent_by_clone!`'s `Own` is `where Self: Clone`, so a generic
  struct is `Own` exactly where it is `Clone`.
- The impls beyond the table above: tuples to arity 12 (whole, `&'a (A, B)`), `VecDeque` has `Own`,
  all Rust integer and float scalars, effect handles (`T: 'static`), handler structs (`Own` only for
  stateless ones), platform adapters, message/continuation enums (no `Own`), path enums (by value),
  and `SalvoReply` (lent, appended to the emitted `scheduler.rs` so `lent.rs` is identical across
  programs).
- **Platform types**: the host defines them and several are aliases (`List<T> = Vec<T>`, `Str =
  String`, `Bytes = Vec<u8>`), so the emitter cannot write their impls. The contract asserts
  `crate::lent::LentMut` (+ `crate::lent::Own` unless linear) and the host writes the macro line
  (std's hosts, the test hosts, and `salvo platform generate`'s skeletons do). A user host written
  before this package fails the contract until it adds the line.
- Nothing in a signature or body uses the trait yet; `tests/lent_tests.rs` drives it over an emitted
  program, which is the shape package 2's goldens should be checked against.

**Packages 2 and 3: done** (2026-12-02, one change; BACKEND_SPEC.rust.md [rs-lent] "Bounds" to
"Not yet"). What they built, and what packages 4–7 must know:
- Bounds `crate::lent::Own` (`Lent` for `canbe linear`, platform wrappers and effect traits), plus
  `LentMut` for a variable taken `Mut` (`FnState::lent_mut_vars`, filled while rendering types);
  `'i_` + `T: 'i_` on a fn whose `&mut dyn` parameter mentions a lent form.
- The marker is a `lent` qualifier on the parameter's type (`ir_emit/mod.rs` `LENT`, `is_lent`,
  `lent_of`, `lends_var`), put on by `Shared::kept_as` from `unalias_params` and stripped by
  `lent::unlent`; `ty()` renders it `Ref<'_, T>` / `Mut<'_, T>`. `ModuleEmitter::fn_params` is the
  one place that decides which parameters are lent (`ir_emit/lent.rs`): **not** a variable held
  rooted or bundled-slotted, a parameter handed as it is to a fn value the fn holds rather than
  was handed (`plain_kept_params`, a fixpoint over every body), a locator's anchor, a container a
  path walks. Those stay `&T`.
- Fn types: the lent forms only at parameter and local positions (`FnPos::Param`, `DynParam`,
  `Local`); a stored or owned fn type (`Arc<dyn Fn(&T)>`, a struct's field, a kept closure) keeps
  `&T`, because a kept fn value is no lent form and a struct's bounds would have to carry `Lent`
  (tried: it broke the rooted walks' closures). **Package 4** starts there.
- Call sites: `lent_arg` lends at the call's instantiation (concrete: as a kept parameter of that
  type; the caller's own variable: `LentAt::lend(&*x)`, `Peel` for a value one or two `&` deep, a
  held `Ref` passed on); `lend_value` instantiates a slot of lent arms (`lent_union_slot`) and a
  nested one (`lend_nested`: flat, then each arm moved into its group). A wrap's arm is the
  `MakeUnion`'s own index where the union has the slot's arity (identity over borrows that look
  alike picked the wrong arm).
- Closures built for a lent parameter receive the normalized lent form (`lent::Arrival`): a
  `Ref<'_, i32>` arrives as `i32`, a `Ref<'_, &str>` as `&str`; the old `let __a0_ = *__a0_;` peels
  are gone.
- Host fns: `map.rs`, `set.rs`, `sorted.rs` (`HashFn`/`EqFn`/`CmpFn` over `Ref<'_, K>`, key
  parameters `Ref<'_, K>`, the canonical maps through `store_by`/`put_by`/`sorted_*_by`), `list.rs`
  (`sort_by`, `insert_sorted_by`, `search_sorted_by`). `deque.rs` has no kept type-variable
  parameter and is unchanged. The run data's test hosts (`run/platform/boundary.sv`) follow.
- **Left, recorded in ROADMAP §0cg:** a generic result `-> T in x` that is no locator still answers
  an owned `T` (`Own::own` of the lent argument; every binding seen is a borrow or a position, so
  the copy is of a reference), not `Ref<'a_, T>` (point 4 / case 3); `Lent::shorten` is never
  emitted (no local binding or assignment needed it: `Ref` is `Copy` and the locals take the
  parameter's lifetime). Every use of a `Mut` reborrows, the last one too (harmless; a move would
  do). A `Mut T` at a union `T` is reached only through the checker's per-arm dispatch (`touch(u,
  …)` at `u: Mut A | Mut B` calls `touch::<A>` and `touch::<B>`); `Mut (A | B)` as one binding is
  not a Salvo type today (`Mut` does not apply to a union). A fn-typed parameter over a union of
  type variables (`?f: (v: T | S) -> R`) keeps `&UnionN<T, S>` (ROADMAP §0cg has the repro):
  package 4's fn-type work should take it with the arrivals and fn-value adapters together.

**Package 4: done** (2026-12-02; BACKEND_SPEC.rust.md [rs-lent] "Fn types", [rs-fn-field]). What it
built, and what packages 5–7 must know:
- A fn type's kept parameter is its kept form at every position (`ModuleEmitter::fn_ty_kept` in
  `ir_emit/lent.rs`, the one place, used by `fn_ty` and `closure_params_at`): `Shared::kept_as` of the
  parameter, so a bare variable is `Ref<'_, T>` / `Mut<'_, T>`, a union (concrete or of variables) its
  union of borrows. Plain borrows stay in a locator callback, over a rooted variable, and in a **kept**
  fn type handed a bundle of roots (a bundled struct's fields, a bundled fn's owned callbacks:
  `fn_ty_handed_roots` where the fn type is rendered, `slot_handed_roots` for a callee's slot,
  `FnState::slot_stored` for "kept"). A bundled fn's `&mut dyn` callbacks keep package 2's lent forms.
- Structs bound the variables their fn fields lend (`struct_lent_bounds`: every struct's, to a
  fixpoint, in `Shared::struct_lent`; transitive through struct fields): `T: crate::lent::Lent`, `LentMut` for a
  `Mut<'_, T>`, on the definition, the lent macro line, `Debug` and the codec; `ty()` marks a variable
  `lent_mut_vars` where it renders a struct needing `LentMut` of it, so fns naming the struct bound it.
  No std struct needed one (std's adaptors are bundled).
- A union parameter with two or more lent arms names one lifetime `'u{i}_` for them
  (`fn_decl_mode`): needed to regroup the arms into a nested slot (the §0cg defect, now fixed).
- Calls through a held fn value use its type's forms; a handler's constructor fn parameters are in
  `f.tys` now (they were called as `&T` from an unknown type), and a handler bounds a variable such a
  parameter lends mutably `LentMut`. A union with a `Mut` arm in a fn type is lent mutably
  (`fn_ty_param_mode` reads the arms' `Mut`, `elem_mut`), as a fn's parameter is. A kept closure's
  captured union of lent arms is owned arm by arm (`own_lent_union`); with a plain borrow beside
  them it is refused (`rs-lent:kept-capture`, new). A kept closure's lent captures are
  typed unlent inside it (the closure's `Own::own` copy), so `lent_storage` no longer special-cases
  kept closures and a kept closure's own lent parameters work.
- Left: `plain_kept_params` still keeps a parameter handed to a held fn value `&T` (correct, no
  copy; retiring it needs knowing which held fn values are a bundled struct's); the `-> T in x` result
  and `shorten` (point 4 of the brief) did not fall out and stay as package 3 recorded them. Golden
  diffs were one handler (`CyclicRandom`'s `copy`); no example's output changed.
- Found, older than package 4, recorded in ROADMAP §0cg: an effect member over a union of the
  effect's variables is refused (`rs-opt-borrow:cannot-lend`), and one taking `Mut T` fails rustc
  (the effect's traits bound `T` `Lent` only).

**Package 7: done** (2026-12-02; BACKEND_SPEC.rust.md [rs-array], [rs-lent]'s impls). What it built,
and what packages 5 and 6 must know:
- `pub struct SalvoArray<T>(pub Vec<T>)` is in `runtime/lent.rs` (`crate::lent::SalvoArray`): part
  of every program and of the ABI crate already, so no runtime file and no reserved module name
  were added. `Ty::Array` renders it (`decls.rs` `ty`); `unsized_ty` still renders a borrowed array
  `[T]`, so kept and `Mut` array parameters are unchanged (`&[T]`, `&mut [T]`).
- Its lent forms are `&'a [T]` / `&'a mut [T]`, `Own` is `SalvoArray(r.to_vec())` (`T: Clone`).
  A closure built for a slot bound to `Array<X>` takes `&[X]` / `&mut [X]` (`lent_arrival`), which
  fixes ROADMAP §0cg's defect: `measure(a, sz = asize)` at `T = Array<Int>` lends `a: &[i32]` as
  it is, from a kept array, an owned local and a variadic tail, and `Mut T` writes reach the array.
- The emitted code relies on `Deref<Target = [T]>` / `DerefMut`: `.len()`, `.iter()`, `.get()`,
  `.first()`, the `SalvoIx` subscript, runs `&xs[a..b]`, and deref coercion of `&a` / `&mut a` at a
  `&[T]` / `&mut [T]` parameter. `IntoIterator` (owned, `&`, `&mut`) serves `for` and `extend`.
- Constructors wrap their `Vec`: `array_of`, an array literal or variadic tail (`ExprKind::Array`,
  `SalvoArray(__v_)` for one with spreads), `array_by` (`collect::<SalvoArray<_>>()`), `copy` of an
  array. `wire.rs` codes it as its `Vec`.
- Host fns taking an array take `crate::lent::SalvoArray<T>`: `list.rs` `append`, `deque.rs`
  `deque_from`, `set.rs` `Set`/`Mut_Set`, `map.rs` `Map`/`Mut_Map`, `sorted.rs` `SortedSet`,
  `SortedMap` and their `Mut` forms (`canonical_*`, host-facing builders, keep `Vec`). A user's
  host written against `Vec<T>` for an array parameter fails rustc until it takes the new type.
- Left (older than this package, recorded in ROADMAP §0cg): a writable run of a list or array bound
  to a type variable (`poke(slice(xs, 2, 4), f = bump)` at `Mut T`) is spelled `T = &[X]` and fails
  rustc E0277 (`&[X]: LentMut`); a read-only run binds `T = &[X]` and runs. Binding such a run to
  `T = SalvoArray<X>` would lend it as `&mut xs[a..b]`, but breaks a callee taking a `T` by value,
  so it was left.

**The open defects of packages 2–4 and 7: fixed** (2026-12-02, after package 7; BACKEND_SPEC.rust.md
[rs-lent] "Bounds" and "Call sites", [rs-array] "A run of a list bound to a type variable"):
- an effect member over a union of the effect's variables (`measure(x: T | S)` at `Measure<A, B>`)
  lends at the instance's arguments, as a generic fn's call does (`Union2<&A, &B>`, no copy); a
  union of lent arms lent mutably (`Mut T | Mut S`) is reborrowed arm by arm at each call, for
  effect members and generic fns alike;
- an effect member taking `Mut T` bounds `T` `LentMut` in the effect's traits, handle and lent
  impl (`effect_lent_bounds`), and so does a fn naming the handle; the traits are `'static` like
  the handle;
- a writable run of a list bound to a `T` the callee holds only lent is spelled `T =
  SalvoArray<X>` (`&mut xs[a..b]` is its `Mut` form); otherwise the call is refused
  (`rs-lent:writable-run`). A read-only run keeps `T = &[X]`.

**Package 5: done** (2026-12-02, with what packages 2–4 deferred; BACKEND_SPEC.rust.md [rs-lent]
"Lent results", "`Lent::shorten`", "Parameters", "Host fns"). What it built, and what package 6 must
know:
- **Host fns.** The audit found every std host fn whose Salvo signature keeps a bare type variable
  already lent by package 2 (map, set, sorted's key fns, list's `search_sorted_by`); the rest take
  the value or a container of it. The private helpers behind the lending entry points keep `&T` (no
  generic body calls them). `salvo platform generate` had nothing to regenerate. Run data: a generic
  body hands its own lent value to `contains`, `contains_key` and `binary_search`'s host search.
- **Lent results (case 3).** `ModuleEmitter::lent_result` (`ir_emit/lent.rs`, cached in
  `Shared::lent_results`): a non-locator fn whose IR result is a bare `T` its slotted signature
  writes `T in ?r`, with lent parameters on that slot, answers `crate::lent::Ref<'a_, T>`, those
  parameters at `'a_`, when every `return` answers a lent value of `T` (a parameter, a local holding
  one, a call of such a fn at `T`); otherwise it keeps the owned `T` (no refusal, no new copy). A
  call (`lent_call_inst`) is held by a `let` as a kept parameter of the bound type
  (`bind_kept_local`), passed raw to a slot keeping that type (`lent_call_arg`), and otherwise owned
  at the call (`<X as Own>::own(call)`, the copy the callee made before). The `take_lent` flag
  (`FnState`) says a value is wanted lent; `call()` now wraps `call_inner`. At `T = A`, `A | B`,
  `Str` over owned locals the copies at each `return` are gone (run data `types/lent_results.sv`).
- **`shorten`.** A call of a fn whose lent result has two or more sources shortens each lent value
  it hands on, a held one or another call's answer (`FnState::shorten_lent`, `lend_to_var`,
  `lent_call_arg`); a local bound and assigned only lent
  values of a type variable (`lent_rebound_locals`) holds the lent form, every value shortened, where
  it was `Own::own` at the `let` and each assignment (the prototype's "local `best`").
- **`plain_kept_params`** now keeps a parameter `&T` only where it is handed to a fn value read out of
  a struct with roots (a bundled struct's field) or to a plain callee parameter; with it empty every
  test still passed, and the two parameters it held in the tests (`touch_twice`, `both`) are lent.
- **Left:** a lent result over `T?`, a mixed `-> T in ?s | T`, or answering a fn value's result
  (`h3`'s `return f(x)`) keeps the owned `T`; the last use of a `Mut` lent value still reborrows (a
  move needs a liveness pass over loops, branches and captures; cosmetic). No golden or example
  output changed (none declares such a fn).
