# Salvo Rust Backend Spec — Labeled Rules

The Rust interpretation of [LANGUAGE_SPEC.md](LANGUAGE_SPEC.md). Load this
file (only) when working on the Rust backend
(`crates/salvo-backend-rust`, `lib/std/**/*.rust.sv`).

Conventions:

* Rules repeated from LANGUAGE_SPEC.md keep their label; the sub-bullets
  here are the *Rust-specific* decisions, additive to the core rule.
* New Rust-only rules are prefixed `rs-`. Like all rule labels, they are
  referenced from code and tests (`grep -rn '\[rs-borrows\]'`).
* rustc is the safety net: generated code that violates these rules fails
  to *compile*, never silently misbehaves at runtime
  ([backend-never-wrong]).

* [rs-ir] **The Rust emitter reads the IR** (IR record), and only the IR
  (`crates/salvo-backend-rust/src/ir_emit/`: `mod.rs` for the program and
  names, `decls.rs` for declarations, `body.rs` for statements and
  expressions, `actors.rs` for the actor machinery, `skeleton.rs` for host
  skeletons). Its ownership decisions come from what the IR records: each
  parameter's and argument's **pass mode** (moved, lent, lent mutably), the
  **consume marks** on reads, **`proj` types**, a fn's **`holds`/`borrows`**
  facts, and **alias groups**. The AST is consulted only for intrinsic
  lowering, keyed by the declaration the checker resolved
  ([platform-intrinsic-fn]). What the emitter itself decides is representation and
  Rust idiom: the union enums and `Option`, references for `proj` values
  and lent parameters, a `.clone()` where a non-consuming read needs a value
  of its own, the effect handle, and the spelling below.
  * **Every path is fully qualified**: `crate::<mounted module>::Name`, or
    `crate::Name` for the crate-root module, at declarations' mentions, calls
    and constructions alike [rs-imports].
  * **Copy scalars** (`Int`, `Long`, `Float`, `Double`, `Bool`, `Char`,
    `Byte`, and an actor `Eff`) are passed by value; an owned parameter is
    bound `mut x: T`.
  * **Locals are annotated**: `let mut x: T = …;` (a borrow-mode local may
    leave the type to inference, [rs-borrow-locals]). Generated temporaries
    are `__<role>_<N>`, numbered per fn: `__pass__3_`/`__step__4_`/`__emitted__5_`
    (a `for` over a pass), `__nn__3_`/`__some__4_` (`!`), `__safe__N_`, `__elv__N_`,
    `__old__N_`, `__spread__N_`, `__subject__N_`, `__narrowed__N_`, `__loop__N_`,
    `__elem__N_`, `__tmpN__`, `__argN_`/`__partN__`, `__hN__`/`__lN__`/`__cN_`/`__pmN__`
    (element handles), `__use__N_`/`__handle__N_` (a `use`).
  * **Literals carry their type**: `1i32`, `5i64`, `2.5f64`, `0.5f32`;
    a string literal is `String::from("…")`.

## Assertions

* [assert-trap] [rs-assert-trap] A failed assertion is a **panic** whose message
  is Salvo's. `assert!(c, m)` is `if !((c)) { panic!("salvo: {} at <module>:<line>:<col>", m) };`
  and `unreachable!(m)` is the `panic!` alone (a literal message is spliced into
  the format string: `panic!("salvo: never at main:23:16")`), which types as `!`
  and so stands wherever a value is expected. The message composition sits
  *inside* the panic, so a written message is built only when the assertion
  fails.
  * `expr ?: unreachable!()` is a block that tests, panics and answers the payload:

    ```rust
    {
        let mut __nn_3: Option<&crate::Fighter> = crate::named(&roster, &__tmp1);
        if __nn_3.is_none() {
            panic!("salvo: value is absent at main:192:15");
        } else {
            let mut __some_4 = __nn_3.unwrap();
            __some_4
        }
    }
    ```

    The block is a `let`'s value or an argument as it stands. A handle
    answered by a locator ([rs-elem-mut]) traps with `.expect("salvo: value is absent at …")`
    on the locator instead — same text, same timing.
  * The location is the **module path**, not the file name — a file's display
    name depends on the loader, and emitted output must not.
* [col-index-trap] [rs-index-trap] An array subscript indexes by
  `crate::index::SalvoIx(i as usize, "<module>:<line>:<col>")`, whose
  `Index`/`IndexMut` impls on `Vec<T>` and `[T]` check the position and panic with the
  Salvo text (`runtime/index.rs`, mounted when a program subscripts). A
  negative index becomes a huge position, out of range too. `Vec`'s own
  impl is generic over `SliceIndex`, which `SalvoIx` does not implement, so
  coherence lets both stand; a `&Vec`/`&mut Vec`, an owned array
  (`SalvoArray`, [rs-array]) and a borrowed one (`&[T]`) reach it by auto-deref.
  A split borrow of two handles into one array compares and splits by the
  positions (`usize::from`), and two `SalvoIx` are equal by position.
* [rs-index-hoist] **An index assignment whose index reads the indexed
  place's root computes the index first** (Q3b-5, 2026-11-17): `IndexMut`
  borrows the container `&mut` before its index expression runs, so
  `d.items[(d.head + 1) % size(d.items)].v = 9` was E0502. The emitter
  (`hoist_root_indices`) binds the value, then every index step of the
  place, to locals ahead of the write, in Rust's assignment order (value
  first): `{ let __asg2__ = 9i32; let __ix1__ = …(d.items.len() as i32)…; d.items[crate::index::SalvoIx(((__ix1__) as usize), "…")].v = __asg2__; }`.
  An index that does not read the root is written in place, as before.
* [rs-opt-borrow] `expr ?: unreachable!()` on an owned `Option` held by a **local** reads it
  *through a borrow*: the block binds `let mut __nn_ = &x;` and
  `let mut __some_ = __nn_.as_ref().unwrap();`, and answers `__some_` where the
  position borrows, `__some_.clone()` only where it owns. Where the position
  mutates it binds `let mut __nn_ = &mut x;` and
  `let mut __some_ = __nn_.as_mut().unwrap();`, and answers `&mut *__some_`. A
  Copy payload unwraps directly (`__nn_.unwrap()`, a value in every position),
  and so does an `Option<&T>` operand, whose payload already *is* the borrow.
  Two `!`s on one local are therefore two reads, as the checker treats them —
  reading an optional is free.
* [rs-read-mode] Whether a read answers a borrow or a value is the
  **position's** question: a lent position (`&T`) takes the place or the
  reference it already is, a mutably lent one `&mut`, and only a moved
  position or a value one (an operator operand, an owned field) takes a
  value — a Copy scalar by copy, anything else by `.clone()` unless the IR
  marks the read a consume, in which case it is the move. So a clone happens
  only where the program needs a value of its own and did not give one up
  ([copy-opt-in]).
  * An argument to an **intrinsic** takes its mode from the *intrinsic's own
    declaration*, through the pass mode the IR gives that parameter, not from
    the position the call sits in: kept is a read, consumed (`=> !elem`) a
    value, and a `Mut` parameter is the place the lowering writes through.
  * [rs-narrow-mut] `x ?: unreachable!()` in a **mutably lent** position reaches the payload
    mutably (`&mut x` … `as_mut().unwrap()` … `&mut *__some_`), so
    `add(xs ?: unreachable!(), 3)` appends to `xs` itself. (A clone there would compile and
    append to the clone, the [backend-never-wrong] failure this rule exists
    for.)
  * A **narrowed** read obeys the position the same way
    ([rs-union-enums]): the narrowed local is a reference into the storage
    (`let mut __narrowed__4_ = b.label.as_ref().unwrap();`), passed as it stands
    to a `&T` parameter (`crate::len_of(__narrowed__4_)`) and cloned where a
    value is needed. A **Copy** payload is copied out of the representation
    (`n.unwrap()`, `*__v_`), free, and a value everywhere.
  * An interpolated part is a value (`format!` arguments are borrowed by the
    macro either way): a native part is the place, a non-native one the
    `to_str` call [rs-interp-to-str].

## Output layout

* [rs-crate] The output is a single-binary Rust crate compiled straight
  from the emitted files (`rustc --edition 2021 main.rs`). The module
  declaring `fn main` becomes the crate root; it starts with the crate
  attributes (`#![allow(...)]` for cosmetic lints the generator does not
  fight: `non_snake_case`, `unused_parens`, `unused_mut`, `unused_braces`,
  `unused_assignments` — a comptime copy that declares `let short: Char? =
  None` and then assigns it the field's short name is ordinary Salvo,
  2026-10-20 — ...) and one `#[path = "..."] pub mod <mangled>;` declaration per other
  emitted file.
  For a library compile (no `main`), a synthetic `lib.rs` carries the
  attributes and mod declarations.
  * A Salvo module `std/core/console` emits to `std/core/console.rs` and mounts
    as `pub mod std_core_console` (path parts joined with `_`): Rust module
    paths are flat, and generated code names its items
    `crate::std_core_console::println__Str_`.
  * The free unions' enums live in `free_unions.rs`, mounted as `pub mod free_unions;`
    [rs-free-enum] (there is no positional `UnionN` and no `unions` module any more,
    [rs-union-positional]), and the
    float-text helpers in `strings.rs` [rs-float-text], each emitted only
    when the program needs it. Iteration needs no runtime file: it emits
    inline pass drives [rs-iter-pass].
* [rs-imports] **Generated code names everything by its full path**
  (`crate::geometry::area(…)`, `crate::Fighter { … }` for the crate root), so
  no call, type or construction depends on an import. The `use` items a file
  does carry are **for host files**: a host file mounted for a module does
  `use crate::<module>::*`, and expects the names that module's declarations
  mention to be in scope through it. So each emitted module gets one
  `use crate::<mod>::<Name>;` per name its text mentions as
  `crate::<mod>::<Name>` from exactly one foreign module — not names it
  declares itself, not `__`-prefixed ones, and not the runtime modules
  (`free_unions`, `lent`, `scheduler`, `wire`, `seq`, `strings`, `index`,
  `hosttime`, `hoststreams`) or host modules (`platform_*`). The runtime files carry no
  `use crate::…` at all. An aliased Salvo import changes nothing in the
  output: a call names the declaration's path, not the alias.
  Intrinsic lowerings name everything by absolute path [platform-intrinsic-fn].
  * Every emitted item (fn, struct, trait, impl fn, enum) is `pub`, and so
    are a struct's fields, so any module can reach them by path. A
    handler's fields stay private (except `__mailbox_capacity_`,
    [rs-mailbox]): only its own impls read them.
* [rs-member-name] **An effect member named like a std trait method is spelled
  `__m_<name>`.** A member is called through a handle's `Arc` or lock guard,
  and method syntax finds the wrapper's own `Drop::drop`, `Clone::clone`,
  `Into::into` and the like first (`h.lock().unwrap().drop(n)` is E0040).
  `member_ident` spells every member's trait method, handle forwarder and
  call, a platform effect's host trait included (`drop`, `clone`, `clone_from`,
  `clone_into`, `into`, `try_into`, `as_ref`, `as_mut`, `to_owned`: the list
  is `STD_TRAIT_METHODS`, the prelude's methods that apply to an `Arc` or a
  guard); other names go through `rs_ident`.
* [name-reserved] **Every name the compiler makes ends in `_`** (user
  decision 2026-11-13), so none is a name the program wrote: `rs_local`
  spells an IR local the compiler made with `salvo_backend::names::ir_local`
  (`v~2` is `v__2_`, `__first~1` is `__first__1_`; a fixed one, `__a0_`, as
  it is), and the emitter's own temporaries are `salvo_backend::names::temp`
  (`__arg3__`, `__h1__`, ending in `__`, so they meet neither). Its fixed
  names carry the `_` where they are made: locals and fields (`__v_`, `__m_`,
  `__addr_`, `__parked_`, `__dep0_`), lifetimes (`'a_`, `'s_`, a held
  view's `'h0_`, where a parameter's `'x` could otherwise meet one), the
  `try` block labels (`'try1_`), and items (`__Stateless_E_`,
  `__Stateful_E_`, `__Msg_E_`, `__Actor_H_`, `__Proj_A__B_`, a qualifier's
  `Small_holds_` and `Small_qualifies_`, the runtime's `__Wire_` trait with
  `__enc_`/`__dec_`). A raw identifier
  (`r#match`) cannot meet a source name either. A keyword that cannot be raw
  (`self`, `Self`, `super`, `crate`) is renamed `__self_`: a name the
  compiler makes, and not `super_`, which an effect `Super`'s parameter is.
  A module's mounted name (`std_core_console`) is deconflicted by appending
  `_` until unique, which the rule keeps apart from any module path.
* [rs-entry] `fn main() [use]` emits as Rust `pub fn main()` with no effect
  parameters. The CLI reports the crate-root file as the entry point.
  * [cli-args] The entry is **unchanged** by the `Args` effect: `HostArgs`
    reads `std::env::args().skip(1)` directly (argv is reachable from
    anywhere on Rust), so there is no entry-signature change and no runtime
    holder, unlike the JVM. Std ships the host impl at
    `lib/platform/std/args.rs`.
* [rs-build] **`salvo build` persists a native binary** at `<out>/<name>`
  [cli-build]. The same `rustc` (or `cargo`, with crates declared) build as
  `program_command`, but the finished binary lands in the lasting `out`
  directory rather than the scratch target's `.salvo_bin` — a `cargo` build
  compiles into the scratch bin dir and the binary is then copied out. No
  launcher is needed: a Rust binary is self-contained.
* [backend-companion] Companion `.rs` files are copied verbatim and
  mounted like generated modules. A companion must not collide with a
  generated file.

## Type mappings

* [op-elvis] [rs-elvis] `subject ?: rhs` is a `when` by the time a backend
  sees it [when-lowered], rendered as any two-arm switch with an `else` is:
  an `if` on the kept arms' test [op-elvis-last], the picked value when it
  holds and `rhs` when it does not. A place subject is tested where it is; any other is
  bound once to the lowering's temporary, out of which the picked value
  moves:

  ```rust
  {
      let mut __pick10: Option<i32> = search(list, elem);
      if __pick10.is_some() {
          let mut __pick10_1 = __pick10.unwrap();
          __pick10_1
      } else {
          return None;
      }
  }
  ```

  The picked arm is read as a narrowed read [rs-read-mode]. An `if` rather
  than `unwrap_or_else` because the right side may be an **escape**: a
  `return` inside a closure returns from the closure [expr-escape]. A pick
  that **widens** its result wraps the picked value into the join union
  [type-rewrap].
* [op-safe-nav] [rs-safe-nav] `base?.link` is a lowered `when`, a
  short-circuiting block ([op-safe-nav], [when-lowered]). When every link is a
  **field** read, the Rust backend renders it as an
  `.and_then(..)`/`.map(..)` combinator chain
  (`base.and_then(|x| x.inner.clone()).map(|y| y.nanos)`): an already-optional
  link chains with `and_then`, a plain-value link with `map`, and each link's
  field read reuses the ordinary read path so the clone/copy/borrow decision is
  the emitter's own ([rs-read-mode]). The closure parameter *is* the link's
  `nav` local, bound owned — `and_then` on an owned `Option<T>` gives `T` and on
  an `Option<&T>` gives `&T`, and a non-consuming field read clones/copies
  through either. A **call** link (a Salvo dot call is a free function, which a
  combinator closure would have to wrap) and any non-field link fall back to the
  generic block — a `let`, an `if is_none() { None }`, and the link on the
  narrowed receiver in the `else`, lifted with `Some(..)`. Both forms are
  correct on every shape ([backend-never-wrong]); the chain is the idiomatic
  rendering of the common case. So does a receiver
  stored as a wrapper of several value arms ([op-safe-nav]): an
  `Option<Free_…<…>>` has no field to chain to.
* [expr-safe-pipe] The null-safe pipe `?>` lowers to the same reconstruction
  block as `?.`, but its present arm wraps an arbitrary pipe expression, not a
  `SafeNav`-justified field read, so the combinator-chain matcher never fires:
  `?>` always renders as the generic short-circuiting block (`let`, an
  `if is_none() { None }`, the right side on the narrowed value lifted with
  `Some(..)`) — correct output, carrying no backend rule of its own.
* [type-basic] Internal types map natively: `Str`→`String`, `Int`→`i32`,
  `Long`→`i64`, `Float`→`f32`, `Double`→`f64`, `Bool`→`bool`,
  `Char`→`char`, `Byte`→`u8`, `None`→`()`, `Never`→`()` (a platform
  signature's result is the exception, [rs-platform-never]). (The language
  docs' original `u64` for `Long` was a spec bug — `Long` is signed; fixed
  during M8.) `Any` has no Rust mapping: a value of it reaching emission is a
  codegen error ([backend-never-wrong]).
  * [type-byte] [type-bytes] `Byte`→`u8`, and **`Bytes` is std's platform
    type over `Vec<u8>`** (`std/core/bytes` re-exports the host's
    `pub type Bytes = Vec<u8>;`, [rs-platform-type]): unboxed, with `Mut`
    erasing as it does for every other type here [type-canbe-mut]. The
    buffer class Kotlin has to ship ([kt-bytes]) is simply what this backend
    gets from `Vec`. `to_byte`/`to_int` are `as` casts with the **source type
    named** (`(((x) as i32) as u8)`), so a literal operand keeps its own type
    rather than taking the cast's.
* [op-promote] Rust has no mixed-width operators (`i32 + i64` is E0277),
  so a checker-recorded promotion casts the operand **as a whole**:
  `i64::wrapping_add(x, ((i32::wrapping_mul(n, 2i32)) as i64))`,
  `(((n) as i64) < x)` — the parentheses matter, since `as` binds tighter
  than every arithmetic operator. Targets are `i64` and `f64` only (widening
  goes up within a class).
* [rs-op-wrap] [op-wrap] Integer `+`/`-`/`*`/`/`/`%` on `Int`, `Long` and
  `Byte` render as `i32::wrapping_add(a, b)` (and `i64::`/`u8::`,
  `wrapping_sub`, `wrapping_mul`, `wrapping_div`, `wrapping_rem`), negation
  as `i32::wrapping_neg(x)` (a literal too: `-1` is
  `i32::wrapping_neg(1i32)`), and a step as `x = i32::wrapping_add(x, 1i32)`:
  the function form, because a method on a bare literal is E0689. A borrowed
  scalar operand is dereferenced first [rs-cmp-deref]. `bit_ushr` casts
  through the signed type before the unsigned one
  (`(u32::wrapping_shr(((x) as i32) as u32, (n) as u32) as i32)`).
  * [op-arith] An arithmetic operator is this spelling exactly when the
    checker resolved it to std's intrinsic `plus`/`minus`/`times`/`divide` at
    a basic type — the IR's `Op` — and the call otherwise (`crate::plus(&a,
    &b)` for a struct's, the parameter for an enclosing `?plus`; B3.3e). The
    intrinsics themselves, written out or passed as a value, are the same
    text (`i32::wrapping_add(a, b)`, `((a) + (b))` for the floats).
* [rs-pow] [op-pow] `**` is always std's `pow` lowered as an intrinsic, keyed
  `base^exponent` (two overloads share a `Double` base). Each operand is
  evaluated once, in order, into a block local:
  `({ let __b: i32 = a; let __e: i32 = n; if __e < 0 { panic!(…) }
  i32::wrapping_pow(__b, __e as u32) })` for `Int ** Int` (`i64` for `Long **
  Int`) — `wrapping_pow` is the low bits of the exact power, which is what
  the JVM's wrapping multiplication gives; `Double ** Int` is repeated
  squaring written out (`__e_.unsigned_abs()`, the reciprocal for a negative
  exponent), in the order the Kotlin spelling uses, so the bits agree;
  `Double ** Double` is `f64::powf(a, b)`, the host's.
* [type-lit-adopt] Every numeric literal renders at its **checked** type, suffixed
  (`1i32`, `1i64`, `3f64`, `0.5f32`) — an unsuffixed literal included, at its
  default type [type-lit-numeric] — so nothing is left to rustc's literal
  inference. [op-convert] lowers to `as` casts (`((x) as i64)`), whose
  semantics match Kotlin's `toX()` pairwise (saturating float→int,
  low-32-bits `i64`→`i32`).
* [effect-at] Erased: the IR's call names the effect instance it resolved
  to, and emission is the ordinary member dispatch through that handle.
* [fn-overload-at] The caller-side override of overload
  resolution is **erased**: the IR's call names the declaration, and the
  emitted path is that declaration's own name [rs-fn-mangling], so Rust has
  nothing to re-resolve.
* [rs-shadowed-call] A call that reaches past a **local of the same name**
  (`module/f(...)`, a call whose arguments do not fit an implicit of its name
  [implicit-resolve-body], an interpolation's `to_str` inside a fn with an
  implicit `to_str`) needs nothing of its own: every call to a declaration is
  spelled as a path (`crate::<mounted module>::f(...)`, `crate::f(...)` for
  the crate root), and a path never resolves to a local. Rust puts functions
  and locals in one value namespace, so a bare name would be the local
  (E0618); the Kotlin backend qualifies every declared call for the same
  reason (a fn-typed local's `invoke`, or a class member, takes a bare
  Kotlin call; its spec, 2026-10-27).
  A call *through* a local (a fn value, an implicit) is the bare name.
* [rs-seq] std's sequence functions [seq-iterator]: the `List` fast paths
  are std functions (2026-10-04, [platform-value-type]): `map` and `reduce`
  are Salvo loops (`crate::std_core_seq::map__List_Fn_::<i32, i32, ()>(&(), &xs, …)`), and
  so is `filter` since 2026-11-17 (Q3b-1), answering a borrow of each kept element
  (`Vec<&'a T>`, [rs-proj-generic]); since WP-S2 none of the three writes a
  root slot, so a list of projections binds their `T` to the projection,
  with callbacks built at the call [rs-generic-proj] (before, they were
  slotted fns emitted in one shape, [rs-canbe-proj]). Their fn-typed
  parameters render as `&mut dyn FnMut(&T) -> U` [rs-fn-param-convention],
  which is what gives a lambda argument its parameter types: the lambda is
  written untyped (`&mut |mut n| -> i32 { i32::wrapping_mul(*n, 2i32) }`)
  and rustc takes the types from the coercion. A **named fn** argument wraps
  in an adapter closure with typed parameters [fn-contract]
  (`&mut |__a0_: &i32| crate::double(*__a0_)`), since a fn item's own
  convention is by value. `runtime/seq.rs` holds only `salvo_pair_mut`
  [rs-elem-mut].
* [implicit-intrinsic] An `intrinsic fn` filling an implicit parameter is
  passed as an adapter closure whose body is the intrinsic's *lowering*
  (`&mut |__a0_: &String, __a1_: &String| (&__a0_[..] == &__a1_[..])` for `eq` on
  `Str`). A resolved *declared* fn's adapter forwards each argument in that
  fn's own pass mode [rs-borrows] — a kept struct parameter is `&T`, a
  consumed one is cloned out of the borrow.
* [rs-mut-str] `Str` and `Mut Str` are **both** `String`: mutability lives
  in the binding and the reference [type-canbe-mut], so a `Mut` drop
  renders nothing at all [str-drop-mut].
  * The string operations are std's **platform fns**
    (`lib/platform/std/core/string.rs`), called through their wrappers like any
    other: `crate::std_core_string::size_platform(&s)`,
    `crate::std_core_string::index_of_platform(&hay, &ll)`,
    `crate::std_core_string::set_platform(&mut b, 0i32, 'H')`; a `Mut Str`
    parameter is `&mut String` and passes on as `&mut *s`.
  * String indexes are **characters**, not bytes: the host's `size` counts
    `chars()`, and `index_of`/`substr`/`set` convert. (Kotlin counts UTF-16
    code units — the divergence `size` already had.)
  * `Mut Str(...parts)` is a Salvo fn over an array of strings
    (`crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![pa.clone()]))`): its variadic
    position consumes, so a part the caller keeps is cloned into the vector
    [fn-variadic].
  * `strings.rs` holds only the float-text helpers [rs-float-text].
* [kt-none-unit]-equivalent: `None` as a return type is `()` (omitted);
  `None` as a union arm is `Option` [rs-option].
* [option-arms] std's `Option<T>(s)` (a named union since N17f slice 3) is Rust's `Option`,
  marked by its declaration (`IrUnion::option`); its root parameter is the payload's
  (`Option<Str>(xs)` is the `Option` of the borrowed element).
  * A borrowed binder of the `Some` of an optional whose payload is a declared union (`is Some u` on a lent
    `AB?`) borrows the payload's enum where it stands: `match &o { Some(__v_) => __v_, None => unreachable!() }`
    (`&mut` for a written one; a mutable binder of a read-only root is `rs_narrow_mut_read_only_arm`).
* [rs-option] `T?` maps to `Option<T>`: `None`→`None`, `is None`→
  `.is_none()`, `x ?: unreachable!()`→ the test-and-unwrap block [rs-assert-trap]. Optionals
  are *physical* in Rust, so the checker's `WrapOption` coercion emits
  `Some(code)` [type-nullable] (Kotlin ignores the same coercion).
* [type-array] `Array<T>` maps to `crate::lent::SalvoArray<T>` [rs-array]; `array_of` emits
  `crate::lent::SalvoArray(vec![...])` and
  `array_by(n, f)` an iterator-map-collect over a block binding the pack, the
  size and the callback
  (`{ let __e_ = &(()); let __n_ = 3i32; let mut __f_ = |__e0_: &(), mut k: i32| -> i32 { … }; (0..(__n_)).map(|__i_| __f_(__e_, __i_)).collect::<crate::lent::SalvoArray<_>>() }`,
  [col-by] [effect-var]); indexing casts the `i32` index (`v[(i) as usize]`).
* [rs-array] **An array is a Rust type of its own** (user decision 2026-11-29,
  the lent form's question 7, COMPLETED.md "Design record: the lent form";
  built 2026-12-02): `pub struct SalvoArray<T>(pub
  Vec<T>)` in `runtime/lent.rs`, so it is part of every program and of the
  ABI crate as `crate::lent::SalvoArray`, with no runtime file or reserved
  module name of its own. Its lent forms are a slice, `&[T]` and `&mut [T]`,
  where a list's are `&Vec<T>` and `&mut Vec<T>`: an array may be a run of a
  list or of another array ([col-slice]), with no `Vec` of its own to
  borrow, and a `Mut List` must be `&mut Vec<T>`, since adding an element
  needs the `Vec`. With one Rust type for both, a generic at `T = Array<X>`
  could not lend a kept array (`Ref<'_, Vec<X>>` is `&Vec<X>`, the caller
  holds `&[X]`).
  * Building one from a `Vec` moves it (`SalvoArray(vec![..])`, a variadic
    tail's `SalvoArray(__v_)`); `From` converts both ways and `FromIterator`
    collects one. `Clone`, `Eq`, `Ord`, `Hash` and `Default` are derived and
    `Debug` prints the `Vec`; the wire codes it as the `Vec` it holds.
  * **It reads as its slice** (`Deref<Target = [T]>`, `DerefMut`), which the
    emitted code relies on: `xs.len()`, `xs.iter()`, `xs.get(i)`,
    `xs.first()`, the subscript `xs[SalvoIx(..)]` and the run `&xs[a..b]` /
    `&mut (xs)[..]` (the `swap` and `sort_in_place` intrinsics) all reach
    `[T]`'s by auto-deref, and an owned array passed where a kept one is
    expected (`&a` at a `&[T]` parameter, `&mut a` at `&mut [T]`) by deref
    coercion. `IntoIterator` (owned, `&`, `&mut`) serves `for` and `extend`.
  * **A run of a list bound to a type variable** (2026-12-02): the checker
    binds `T` to the run's read-only type (`Array<X> in xs`), spelled
    `&[X]`, which is right for a kept `T` (`Ref<'_, &[X]>` is `&[X]`). A
    writable run at a `Mut T` (`poke(slice(xs, 2, 4), f = bump)`) is `&mut
    xs[a..b]`, which no `Mut<'_, &[X]>` is: where the callee holds `T` only
    lent (every parameter mentioning it, implicits and fn types' parameters
    included, is its lent form, and no result names it;
    `ModuleEmitter::var_lent_use`), `T` is spelled `SalvoArray<X>`, whose
    `Mut` form is the run where it stands. Elsewhere the callee could take
    or answer a `T` by value, which would need an owned array, so the call
    is refused (`rs-lent:writable-run`) rather than copied.
  * Its lent impls: `Ref<'a, SalvoArray<T>>` is `&'a [T]`, `Mut<'a, _>` is
    `&'a mut [T]`, `Own` (`T: Clone`) is `SalvoArray(r.to_vec())`, the copy
    `copy` of a kept array writes (`crate::lent::SalvoArray((v).to_vec())`).
    A closure built for a slot bound to `Array<X>` takes `&[X]` / `&mut [X]`
    (`lent_arrival`), so `measure::<SalvoArray<i32>>(a, &mut |v: &[i32]|
    asize(v))` lends the caller's `a: &[i32]` and copies nothing.
  * A read-only run of a list or an array bound to a type variable stays a
    projection binding (`T = &[X]`, [rs-generic-proj]), lent as itself.
  * Host fns taking an array take `crate::lent::SalvoArray<T>` (std's `append`,
    `deque_from`, `Map`, `Set`, `SortedSet`, `SortedMap` and their `Mut`
    forms); host helpers that build a collection from host code
    (`canonical_map` and its kin) keep a `Vec`.
* [rs-iter-pass] Iteration is **passes all the way down** [iter-protocol]:
  there is no iterator type and no runtime support module for one. A pass is a
  plain struct, `next` is a plain function, and a `for` over one is a `loop`
  that calls `next` once per turn, tests the arm, and binds the element — an
  inlined call per element, no allocation, no trait object:

  ```rust
  loop {
      let mut __step_7: Option<i32> = crate::next__Halving(&mut __pass_6);
      if __step_7.is_some() {
          let mut __emitted_8 = __step_7.unwrap();
          let mut n: i32 = __emitted_8;
          …
      } else {
          break;
      };
  }
  ```

  A named pass is driven where it lives (`next(&mut *p)` for a `Mut`
  parameter, `next(&mut q)` for a local) and is left where the loop stopped.
  * [iter-fn] An `iter fn` is desugared before emission into that same shape: a
    struct named by its `state` block holding the parameters plus the `state`
    fields (`Halving`), a minter, and the body as the `next`. The backend has no rule of its own for
    the form.
  * A `for` over a **container** calls its `iter` once before the loop
    (`let mut __pass__9_: crate::BagIter<'_> = crate::iter(&bag);`)
    and drives the result [iter-mint]; the intrinsic containers keep their
    native loop instead [iter-for-native]: `for mut n in xs.iter().copied()`
    over Copy elements, `for mut f in roster.iter()` over a borrowed list,
    `.into_iter()` when the loop consumes it, `.iter().cloned()` when an owned
    element is needed from a kept one, `s.chars()` over a `Str`.
  * [iter-for] The driving `next` and the minting `iter` are the calls `for`
    names, lowered from the checker's call facts at the subject (B3.3d): to the
    declaration, through the fn's own `?next` (`next(&mut __pass_)` on the
    closure parameter), or to an effect's member on its handle. No turbofish is
    written on them: the loop is this backend's spelling of `next(iter(c))`,
    and rustc infers the type arguments from the iterator. The native loop
    above is used only where both calls went to declarations.
  * An **effectful `next`** takes its handles as leading arguments, threaded
    into every turn of the loop from the scope the `for` is written in
    (`crate::next__Fibs_(&__handle__2_, &mut __pass__12_)`, [fn-effects]).
  * [linear-group] A pass with a `close` is **not** released by the loop: the
    program's own `close(p)` after the loop is the discharge (no implicit
    discharge sites, [iter-drive-in-place]), so the loop emits nothing extra.
  * [rs-fn-field] A fn-typed **field** is `std::sync::Arc<dyn Fn… + Send +
    Sync>`, which is what lets a composed pass store its source's `next`; a fn
    that stores a callback therefore takes it owned, as
    `impl Fn(…) + Send + Sync + 'static`.

* [rs-implicit-turbofish] A **generic call that fills implicit parameters**
  spells out its type arguments
  (`crate::std_core_seq::map_to::<Vec<i32>, crate::Countdown, i32, i32>(…)`).
  Each implicit arrives as an adapter *closure* whose parameter types Rust
  infers from the callee's bound, so with the callee's generics still open
  there is nothing to infer them from and inference stalls (E0282) on
  closures waiting for the answer the call itself would have given.
  * An implicit's fn type renders its parameters through the **contract**
    [fn-contract]: a kept `Mut` position is `&mut T`, a kept non-Copy one
    `&T`, a consumed or Copy one by value
    (`add: &mut dyn FnMut(&mut D, U)`), and a kept type variable or union
    its lent form ([rs-lent] "Fn types").
  * An implicit a callee **keeps** follows the same convention a written stored
    callback does [rs-fn-field]: owned `impl Fn(…) + Send + Sync + 'static` in
    the signature, `Arc`-held once stored, and passed by a `move` adapter at
    the call site.
* [rs-none-unit] `None` is Rust's `()`, and a fn returning it has no return
  type — so `return None` emits a **bare** `return;`. The test is the *fn's*
  rendered return type, not the value's: `return None` in an
  `Option`-returning fn is `return None;` and correct. The literal is dropped
  rather than evaluated; any other `None`-typed value runs for its effects
  first.
* [type-tuple] Tuples map to native Rust tuples (any size).
* [rs-lazy-adaptor] [seq-lazy] **A struct over an iterator** (2026-10-03):
  a struct's type parameters carry `Clone` but not `'static`, since a lazy
  adaptor is instantiated at a pass that borrows its source
  (`Taking<ListIter<'s, T>, &T>`); a fn field's callback is `'static` by its
  own bound, which is all the struct needs. A fn that hands back such a struct
  takes its callbacks owned as `impl Fn(…) + Send + Sync + 'static` (the
  `Arc<dyn Fn + Send + Sync>` field's bounds), and that includes the fns an
  implicit group spreads (`?Next<It, T>`'s `next`):
  `pub fn taking<It: Clone, T: Clone>(mut it: It, mut n: i32, next: impl Fn(&mut It) -> … + Send + Sync + 'static) -> crate::std_core_seq::Taking<It, T>`.
* [rs-fn-field] A **function in a struct field** is
  `std::sync::Arc<dyn Fn(A) -> R + Send + Sync>`:
  * `Fn`, not `FnMut`, because it is reached through a shared `Arc`; `Send +
    Sync` because a struct may cross a spawn, and a Salvo lambda captures by
    value, so every value the program can build satisfies them;
  * its kept parameters are their lent forms, as at every position of a fn
    type ([rs-lent], 2026-12-02): `(v: A | B) -> Int` is `Fn(Free_AB<&A, &B>)
    -> i32`, `(x: T) -> Int` `Fn(crate::lent::Ref<'_, T>) -> i32`, `(x: Mut
    T)` `Fn(crate::lent::Mut<'_, T>)`. A struct whose fn field lends a type
    parameter bounds it by the lent form (`pub struct Weigher<T:
    crate::lent::Lent>`, `LentMut` for a `Mut<'_, T>`; through another
    struct's field too, `ModuleEmitter::struct_lent_bounds`, to a fixpoint
    over structs naming one another), and so do its
    lent macro line, its `Debug` and its codec; a fn naming a struct that
    needs `LentMut` of a variable bounds it so. A handler's constructor fn
    parameter (a `Box<dyn Fn>` field) is lent the same way, and the handler
    bounds a variable it lends mutably `crate::lent::LentMut` beside `Own +
    Send + Sync + 'static`. A bundled struct's fn fields
    ([rs-root-bundle]) take plain borrows (`&T`), as the bundled walks hand
    them;
  * a **store** wraps in `std::sync::Arc::new(…)`, in a struct literal and in
    an inlined default alike — a named fn through a `move` adapter
    (`f: std::sync::Arc::new(move |__a0_: i32| crate::twice(__a0_))`), a
    stored parameter as it is (`std::sync::Arc::new(f)`);
  * the struct gets `#[derive(Clone)]` and a **hand-written `Debug`** that
    prints the callback as `<fn>` (`.field("f", &"<fn>")`), since `dyn Fn`
    has no `Debug`;
  * a read is an ordinary place read (`let mut g = d.f.clone();`, an `Arc`
    bump), and `h.f(e)` is a member call [fn-member-call]: the IR reads the
    field into a local and calls that, so it is emitted as `let g = h.f`
    then `g(e)`;
  * **a fn value a fn returns** is stored the same way (2026-10-14, found
    with ROADMAP 0y): `-> std::sync::Arc<dyn Fn(&str) -> bool + Send +
    Sync>`, and `return long` wraps
    (`return std::sync::Arc::new(move |__a0_: &str| crate::long(__a0_));`).
    An `Arc` does not coerce to a `&mut dyn FnMut`, so one passed to a
    fn-typed parameter — a field, a call's result, a local bound from
    either — is called through a closure typed by the instantiated slot:
    `&mut |__a0_: &str| (p.keep)(__a0_)`,
    `&mut { let __f_ = crate::picker(); move |__a0_: &str| __f_(__a0_) }`
    (bound once, so the call is evaluated once), `&mut |__a0_: &str| (k)(__a0_)`;
  * **a fn parameter handed on to a keeper** is kept too (WP-X): a fn
    whose body gives one of its fn parameters to a callee that keeps its
    callbacks, to a consumed parameter not typed as a fn (a bare `T`, which
    stores it: `add(out, () -> to_str(x))`), or to a `return` through a
    local bound to it (`let g = f; return g`), takes its callbacks owned
    (`decls::hands_on_a_fn_param`, beside `returns_a_fn_param`), so `stash`
    and `caller(g) => !g { let k = keeper(g) … }` render;
  * **a kept closure assigning a capture is refused**
    (`rs-fn-field:writes-capture`, WP-X): the closure owns copies of its
    captures, so `keeper((x) -> { c = c + x; return c })` would write a copy
    of `c` (rustc's E0594 before). The Kotlin backend runs it. A body the
    runtime keeps as a `Box<dyn FnMut>` ([runtime-kept-fn], `body_of`) is
    not concerned;
  * **a closure handed round a call cycle of kept callbacks is refused**
    (`rs-fn-field:recursive-callback`, WP-X2): a fn value built at a call
    (a lambda, or a named fn, passed as a closure) from a fn generic over
    its types or taking a fn parameter (a kept one is an `impl Fn`, a lent
    one an `&mut impl FnMut`), to a fn-typed parameter of a callee keeping its
    callbacks that calls the fn back (`a` calls `b((x) -> x * 2, 0)`, `b`
    hands its `g` to `a`; `decls::refuse_recursive_callback`): the
    closure's type is one of the caller's instantiation, so each round
    instantiates the pair at a new closure type and rustc stops at its
    recursion limit. A callback the caller was given is handed on as it is
    and renders. The Kotlin backend runs it. Rendering such callbacks as
    `Arc<dyn Fn + Send + Sync>` would end it;
  * **a fn value at a bare type variable** (`add(fs, () -> "x")` at `T :=
    () -> Str`) is the `Arc` the variable is instantiated at
    (`std::sync::Arc::new(move || -> String { … })`, lent as `&Arc…`), and
    a lambda so stored counts as kept for [rs-fn-field-send] whatever the
    callee (a platform fn's parameters too);
  * what this buys: a **hand-written composed pass** (a struct storing its
    source *and* its callback) builds on both targets, so composing iterators
    is available to anyone rather than only to generated std code.
* [rs-fn-field-send] **A generic fn whose kept closure captures a value of
  its type parameter's type bounds that parameter `Send + Sync + 'static`**
  (2026-11-05, found designing property tests: `fn gen<T>(list: NonEmpty
  List<T>) -> Gen<Idx(list) Int>` was E0277). A closure is *kept* when it is
  a struct literal's field, a fn's returned fn value, or a lambda passed to a
  callee parameter it moves; its captures must meet the `Arc<dyn Fn + Send +
  Sync>` / `impl Fn + Send + Sync + 'static` bounds [rs-fn-field].
  * **It propagates**: a generic caller passing a type that mentions its own
    parameters to such a fn bounds those parameters too, so `fn first<T>(l:
    NonEmpty List<T>) -> … { return gen(l) }` compiles with no closure of its
    own. Computed once per program, to a fixpoint over the IR, before
    emission (`ir_emit/send.rs`); a call's argument and result types say
    which caller parameters are involved, conservatively.
  * Only those parameters: a generic fn whose closures are all passed to
    `&mut dyn FnMut` slots is unchanged, so a borrow (`T in _`) still
    instantiates it.
* [backend-never-wrong] A **`fns` group in a struct field** is still a
  codegen error: a bundle of functions has no single type to store. The
  checker refuses it first [group-not-a-value]; the backend keeps its own
  guard, and the diagnostic names what does work — an implicit parameter, or
  a `fns` group in a signature [implicit-group].
* [rs-tuple-index] A tuple index ([expr-tuple-index]) is Rust's own
  positional field: `t.0` emits as `t.0`, nesting included (`t.1.0`).
  Reads clone like any other projection in a value position, and a narrowed
  element unwraps as a field does
  (`let mut __narrowed__3_ = maybe.0.as_ref().unwrap();`, [flow-place]
  [rs-option]).
* [type-str] Strings are `String` (owned). Plain string literals emit
  `String::from("...")`; interpolation emits `format!("{}...", args)`, and a
  string of literal parts only folds to one `String::from`.
* [name-dot] Namespaced names *flatten*, their segments joined with `_`: `Environment.Id` emits as
  `Environment_Id`, in declarations, references and mangled overload names alike (`rs_ident` is the single funnel,
  and a dot cannot reach it from any other kind of Salvo name — dots are invalid in Rust identifiers). Kotlin spells
  a namespaced fn the same way (`List_get`), so a `platform fn` has one host name on both backends.
  * Joining with `_` keeps `A.bc` and `Ab.c` apart (`A_bc`, `Ab_c`), which concatenation merged. What it cannot keep
    apart is a segment that holds an `_` itself: `A_b.c` and `A.b_c` are both `A_b_c`, and a type `Environment_Id`
    meets `Environment.Id`. The language-level collision ban covers the joined spelling (`name-dot:flattened-collision`),
    beside the concatenated one that overload mangling uses [fn-emit-name]; run data `names/flatten_distinct.sv`.
  * A nested `pub mod Environment` was rejected: Rust puts modules and
    structs in one *type namespace*, so it collides with
    `pub struct Environment` (E0428 — "`Environment` must be defined only
    once in the type namespace of this module") whenever a struct shares
    the namespace's name. Flattening is what makes the language-level
    collision ban load-bearing [name-dot].
  * **Any depth, every kind** [mod-namespace]: the same flattening carries a
    `namespace X { … }` to any depth (`Outer.Inner.Thing` → `Outer_Inner_Thing`)
    and a namespaced free fn (`Outer.Inner.make` → `Outer_Inner_make`, declaration and call) — no nesting, no
    Rust `mod`, just the flat name. So the Rust backend needs nothing namespace-specific; the IR's dotted names
    flatten as they always have.
  * **A host function is named by that flat name**: `platform fn List.get` is `List_get` in
    `platform/std/core/list.rs`, and `constructor fn Map.Mut.new` is `Map_Mut_new`.
* [rs-intrinsic-key] An `intrinsic fn` is lowered by the arm of `intrinsics::fn_call` that names its **full flat name**
  and the base type of its first parameter (`("Int.plus", Some("Int"))`, `("List.Mut.new_empty", None)`); there is
  no fallback to the base name. Two tests per backend pin it: `intrinsic_keys_unique` (no two std declarations share a
  key, but the one arm std's `encode` and `decode` have in two modules) and `intrinsic_keys_complete` (every
  non-comptime `intrinsic fn` of std has an arm, but the few the emitter lowers before the table is asked).
* [type-alias] Aliases are expanded before rendering: the emitter renders the
  IR's types through the alias table (`unalias`), so an alias never reaches
  the output by name.
* [qual-erasure] Qualifiers erase from emitted types; what survives is
  arm choice, casts, predicate calls, mangled names — and the borrow
  modes that `Mut` implies [rs-borrows].
  * **Refinements [qual-refn] reach output only through that list**, and
    notably *not* through the borrow modes: a refinement may only name
    *state* qualifiers, so it can never grant or revoke `Mut` and can never
    change a parameter's mode. It adds no call and no check either — a
    refined claim is trusted, so no `qualifies` call is emitted where one
    applies. Nothing to lower.
* [type-canbe-mut] Rust maps `Mut T` to the *same* type as `T` — there is
  no per-type `Mut` mapping at all: mutability is expressed in bindings and
  references (`let mut`, `&mut`) [rs-borrows], not in the type. Struct `Mut`
  works the same way (all struct fields are plain fields; assignability is
  enforced by the checker).

## Ownership and borrowing [rs-borrows]

The central design (per docs/language/Deductions-and-Ownership.md): the
checker's deductions ([deduce-syntax] [deduce-infer]) are the ownership
contract, and the IR carries them as **pass modes** on every parameter and
argument and **consume marks** on every read [rs-ir]. Salvo source has no
references; the Rust backend spells the modes mechanically:

* **Parameter modes** (decided by core, [fn-param-mode]; this is their Rust
  spelling):
  * *moved* (`=> !p`, or inferred so) → **by value**, bound `mut p: T`. The
    checker guarantees the caller no longer uses the argument, so the move
    is always legal.
  * *lent mutably* (kept, and the type carries `Mut`, or its elements do:
    `List<Mut T>` lends mutable handles; or it holds a field declared `Mut`
    that the fn writes into [struct-field-canbe-mut] [rs-mut-field]) →
    **`&mut T`** (`pub fn fill(list: &mut Vec<i32>, mut n: i32)`).
  * *lent* (kept without `Mut`) → **`&T`** (`pub fn read(list: &Vec<i32>) -> i32`).
    A lent array is `&[T]` and a lent string `&str` (below).
  * **Copy exception:** parameters of Copy scalar types (`Int`, `Long`,
    `Float`, `Double`, `Bool`, `Char`, `Byte`, an actor `Eff`) are always
    passed by value, qualified or not (`Idx(list) Int` is `mut i: i32`) — a
    borrow would be noise, and copying preserves the semantics of both kept
    and moved deductions.
  * Variadic parameters are owned arrays, `crate::lent::SalvoArray<T>` (the
    caller assembles a fresh vector at the call site) [fn-variadic] [rs-array].
  * Qualifier `qualifies` fns and handler members follow the same modes
    (`pub fn Surname__Person_qualifies(person: &crate::Person) -> bool`,
    `pub fn Positive__Int_qualifies(mut int: i32) -> bool`); effect members
    follow their written clause [rs-effects].
* **Argument rendering.** Each argument follows its parameter's mode:
  * moved position → a value (see below): an owned local moves (`crate::consume(items)`);
  * `&T` position → `&place` (`crate::read(&items)`); a binding that already
    is a reference passes as it is (`crate::std_core_list::size_platform::<i32>(xs)`),
    and a `&mut` one reborrows shared (`&*squad`);
  * `&mut T` position → `&mut place` (`crate::fill(&mut items, 3i32)`); a
    `&mut` binding reborrows (`&mut *xs`);
  * a non-place argument in a borrowed position is borrowed where it stands
    (`&String::from("good")`, `&format!(…)`), or bound first when the result
    keeps the borrow [rs-loop-temp].
* **Values.** A position that needs a value of its own gets one:
  * an owned local moves where the IR marks the read a consume, and clones
    otherwise (`(s).clone()` for a `copy`, [rs-copy]); a Copy scalar copies;
  * a field or element read of a non-Copy type clones
    (`(ada.name).clone()`) — moving out of a place behind a (possible)
    reference is not legal. Exception [fate-move-mode]: a consuming read of
    an owned root's projection is a real partial move (`crate::eat(p.tags);`,
    `let mut name: String = person.name;`);
  * call results, literals, and constructed values are already owned.
  * Assignment targets, `is` subjects, and borrowed positions use the place
    itself (no clone).
  * **Borrow-mode bindings borrow [rs-borrow-locals]:** a `let` of a *pure
    place* (a local, or a field/tuple-index chain off one) that is never
    reassigned, mutated through, captured or consumed binds a reference:
    `let mut n = &person.name;`, `let mut zs = &xs;` (`&mut place` when the
    binding is in the place's alias group and the program mutates through
    it). Reads thread through it like any reference binding: bare in a
    borrowed position, `*n` for a Copy scalar, cloned where a value is
    needed. A `for` over a pure place iterates *by reference*
    (`for mut person in persons.iter()`) and the loop variable is a
    reference binding — no collection clone. Everything else (reassigned
    names, coerced values, union payloads) takes its own value, which is
    sound by restriction: the checker poisons a binding before any write
    the borrow would outlive [fate-poison], so legality aligns with NLL.
    * **A local bound to a place is a view of it** [proj-local] (U2,
      2026-11-26): the IR binds `held(read o.customer)` at the view type
      `Str in o`, and `let_stmt_plain` binds a borrow of the place, `let
      mut who: &str = &o.customer;`, whether reassigned or not (what is
      assigned is a projection, a literal, or a named value lent). A view
      written into (a writable view `Mut Player in t`, or one written
      through a `Mut` field it holds) is the place itself, a handle
      re-rendered at each use (`bind_element`, [rs-loc]), so a read of `t`
      between two writes through `q` borrows nothing; a reassigned or
      captured such view is refused (`rs_path_element_rebound`). A captured
      read-only view is left unannotated (`&String`), so a kept closure's
      `.clone()` of it is the owned value, which `borrow` lends as `&n`
      inside the closure (`Kind::Owned` over a projection type).
    * **Field-disjoint borrows need nothing extra**
      [fate-field-disjoint]: the checker lets `let n = p.name` stay live
      across a mutation of `p.tags`, and that emits as a real borrow held
      across `&mut p.tags` (`let mut n = &p.name;` …
      `crate::std_core_list::add_platform::<String>(&mut p.tags, …)`), which
      rustc accepts because they are disjoint fields of one local. The
      **move** half matches too [fate-partial-move]: a moved projection
      emits as a real partial move of the field and a later reassignment as
      rustc's reinitialization.
  * **Lambdas emit plain (borrowing) closures [fate-lambda]**, passed as
    `&mut |…| …` to a lent fn parameter: captures are rustc borrow-captures,
    which alias — the same semantics as Kotlin's lexical capture. A closure
    is poisoned by a root mutation (its borrows end before the mutation
    under NLL) and mutated captures are consumed at creation. A closure
    filling a `once` or a stored position is a `move` closure
    (`crate::once_it(move |mut a: i32| -> i32 { a })`) [fn-once]
    [rs-fn-field].
  * **Move-mode bindings move [fate-move-mode]:** a binding whose read the
    IR marks consuming emits the place itself — a real move, partial for
    projections — and a consuming `for` iterates *by value*
    (`for mut person in persons.into_iter()`). This is what makes inferred
    consuming pipelines zero-clone end to end.
* **Local bindings.** Every `let` emits `let mut` with the type written
  (`let mut n: i32 = …;`; the crate-root `#![allow(unused_mut)]` silences
  the cosmetic lint): Salvo mutability (assignment, `++`, `Mut` methods,
  `&mut` argument positions) is otherwise undecidable locally. A borrow-mode
  local, a fn value and a binding whose type holds a nested projection leave
  the type to rustc (except a split view's, below, when it names no type
  variable).
* [rs-repoint] [fate-link] **A re-pointed view gets a Rust variable per live
  range** (2026-10-14, ROADMAP 0v). Salvo lets a local holding a view (any
  type with a borrow in it: `List<Str in _>`, `Str in _`, a borrowing struct
  such as `ListIter<'_, T>`) be assigned a view of another source, its links
  following the assignment; Rust gives a variable one type and so one
  lifetime, and every borrow ever stored in it is held while the variable is
  live — a first binding of a local that dies early and a later one of a
  parameter that is returned cannot share it (E0515), nor can the first
  source be written while the second binding is in use (E0502). So where the
  old value is dead, the assignment starts a new variable of the same name
  (`ir_emit/repoint.rs`, a backward liveness over the statement tree):
  * a plain `out = e` becomes the shadowing
    `let mut out: Vec<&str> = e;` when the value it stores is read only
    inside the block it sits in — always in the block that declares `out`;
    inside an arm that returns it; inside a loop body that writes it before
    any read each turn;
  * a statement that re-points the local somewhere inside it, where the old
    value is dead and nothing written in it leaves the enclosing block (an
    `if` whose arms all re-point it, a `loop` that does before its `break`),
    is preceded by `let mut out: Vec<&str>;`, and its arms assign that;
  * a value that flows out of its arm or loop (`if c { out = … }` with `out`
    read after) stays an assignment to the one variable: its sources are
    then live together anyway, which is what the checker's links say.
  The split locals are annotated when their type names no type variable,
  since the later assignment no longer constrains the first variable. Not
  split: a local a lambda or a `replyto` captures (a capture would keep
  seeing the old binding) and an element handle (a position, [rs-elem-mut]).
  The analysis is conservative where it is unsure (a mention inside an
  expression reads; a `when` may fall through; a loop may stop before it
  writes), so a missed split leaves the one variable rather than a wrong one.
  Since an unannotated local's type fixes its roots at its initializer
  ([var-no-widen]), a re-point to another root needs a written type that
  names both (`let s: Str in (mine | ws)`); a container of views takes one
  too ([var-local-widen]: `let out: List<Str in (mine | ws)> = filter(mine,
  keep)`, then `out = filter(ws, keep)`), and is then one `Vec<&str>` whose
  borrows come from both roots, which rustc unifies to the shorter of their
  lifetimes (both live parameters, or a local declared before the `let`).
  A named local bound so (`let wide: List<Str in (mine | ws)> = narrow`)
  renders as the same binding without the annotation does: a shared-fate
  binding of a `Vec<&str>`, `narrow.clone()`, which copies the
  references, not the strings.
  Chosen over an owned copy at the borrowing assignment, which would be a
  hidden clone and cannot be returned as a view, and over typing the variable
  from all its bindings, which cannot shorten the lifetime one variable holds.
* **Lifetimes.** Struct fields are owned and — with the exceptions of
  [rs-proj] — results are owned, so functions are lifetime-elision-friendly.
  A derived-return fn returns `&T` / `Option<&T>` [proj-readonly-return];
  elision covers the single-reference-parameter case
  (`pub fn window(roster: &Vec<crate::Fighter>) -> crate::Window<'_>`), and
  with more reference parameters a `'a` is named on the lent parameters and
  the return
  (`pub fn named<'a>(roster: &'a Vec<crate::Fighter>, name: &str) -> Option<&'a crate::Fighter>`).
  Return values render as borrows (`return Some(f);` for a by-reference loop
  variable, the reference itself for an already-`&` binding,
  pass-through for forwarded derived calls).
* **Generic bounds.** A generic parameter is bounded `crate::lent::Own`
  (`<T: crate::lent::Own>`, which implies `Clone`), since a value position
  may copy a value of generic type and a kept one is held in its lent form
  [rs-lent] — `crate::lent::Lent` on a `canbe Linear` parameter and on a
  std platform wrapper (`pub fn get_platform<T: crate::lent::Lent>(…)`),
  which never copies. Structs
  `#[derive(Clone, Debug, PartialEq)]` — `PartialEq` unconditionally, since
  it costs nothing where Salvo refuses `==` anyway [col-equality] — and
  nothing else: no `Eq`, `Hash` or `Ord`, since a `List<Point>` or
  `(Int, Point)` key goes through Salvo's list and tuple `eq`/`hash`/`cmp`
  to the element's Salvo fn [col-hashed-ordered]. A struct with a fn-typed
  field derives only `Clone`: `Arc<dyn Fn>` has neither `Debug` nor
  equality [rs-fn-field]. Generated union enums derive
  `Clone, Debug, PartialEq` (conditional on their payloads, as derives are),
  so a struct holding one can derive its own.
* Deliberate simplicity, accepted costs: a lent argument is never moved even
  when it would be its last use (a clone happens instead where a value is
  needed); rustc's borrow checker remains the final authority — a program
  that emits but does not borrow-check is a compiler bug, not a user error.

### Projections [rs-proj]

The `proj` rules of LANGUAGE_SPEC.md ([proj-type] [proj-readonly-return]
[proj-anywhere] [proj-readonly] [proj-field] [proj-infer] [iter-yield-proj])
are the one place Salvo's source states a borrow, and this backend has
**one rendering rule**: `X in _` *is* `&X` (2026-09-12, following
[proj-type]) — at whatever depth the projection sits: a union arm
(`Option<&str>`, `Free_AB<&str, String>`), a type argument (`Vec<&str>`), a struct
field, a parameter, a return. Under a named lifetime context it is
`&'s X` / `&'a X`. Everything below is the machinery that names the
lifetimes and adapts call sites; nothing here clones. Two exceptions to
the blanket rule:

* A Copy scalar's `proj` never reaches the emitter — the checker erases
  it ([proj-type], [copy-scalar-free]).
* [rs-str-borrow] **A read-only borrow of a string is `&str`** (2026-11-17,
  Q6 of the scopes-and-projections design record (COMPLETED.md), with [str-slice]): a kept `Str` parameter, a
  `Str in _` result, local, list element (`Vec<&str>`) or union arm
  (`Option<&str>`, `Free_AB<i32, &str>`), and a fn type's lent `Str`
  parameter (`&mut dyn FnMut(&str)`), so an owned `String` and a slice of
  one (`substr`'s `&s[a..b]`, the host turning character indices into byte
  offsets) pass alike. A `Mut Str` stays `String`, lent `&mut String`, since
  it may grow. The host's string functions take `&str` (`lib/platform/std/
  core/string.rs`, the effect traits' members, the filesystem host). What
  changes with it:
  * **Copying one is `.to_string()`**: `copy` of a borrowed string, a read
    of a kept parameter or a `Str in _` field into an owned slot, an owned
    copy of a union arm (`.clone()` of a `&str` is the reference).
  * **A kept `T` at `T = Str` is `&str`** ([rs-lent]: a kept `T` is
    `Ref<'_, T>`, and `Ref<'_, String>` is `&str`), so a `&str` argument at
    such a slot (a kept `Str` parameter passed to `bigger<T>(a: T, b: T)`, a
    map key) is passed as it is, with no copy. A lent result (`-> T in ?r`,
    [rs-lent] "Lent results") answers `Ref<'_, String>`, the `&str` itself.
    A generic result `T` declared a borrow (`&T`) is re-borrowed as
    `&str` at the call (`String::as_str`, `.map(String::as_str)`, arm by
    arm, `.into_iter().map(String::as_str).collect()` for a `Vec`). At `T =
    Str in _` the lent form is the borrow itself (`Ref<'_, &str>` is
    `&str`): an owned argument is lent as `&(x)[..]`, a literal as
    `"def"`.
  * An owned string arm lent into a kept union is `String::as_str(__v_)`
    (which also settles a union arm the source never builds), or `&**__v_`
    where the source holds it borrowed already; an owned optional is lent
    with `.as_deref()`.
* [rs-proj-position] **A read that stands only by per-position or per-arm
  poisoning needs its value held as positions** (Q5, 2026-11-17,
  [fate-position]; per arm since R2, [fate-mixed-arm]; refined R3,
  2026-11-18): a value borrowing several roots (`zip`'s `Vec<(&'a T, &'a
  U)>`, a `Pair<'s_, T, U>`) or a mixed one (`Free_AB<&str, String>`) has one
  lifetime for all of them, so after a change to one root rustc refuses any
  later read of it, at whatever position. The flow pass names the locals
  read so (`Decision::spared_locals`); each binding of one is held as
  positions [rs-proj-partial] (or is a borrow read out of a position, `let
  name = first.0`, a borrow of that root alone), and a fn where one is not
  is `rs-proj-position:unsupported` (`fn_decl_mode`; a handler member and
  an `init` are refused whenever they hold such a read, `decl`). Kotlin
  runs them all.
* [rs-proj-partial] **A local that stays partly usable after a change to one
  of its roots is held as positions** (user decision K1 (a) and K4 (C),
  2026-11-18; built R3): each read-only projection in it is a
  `crate::seq::At<B>`, `Ix(usize)` (the element's index in its list root)
  or `Const(&'static B)` (a literal), re-resolved at each read,
  `at.of(&root)` (`B` is `str` for a string, read in a `&[String]` through
  `Borrow`). The root is the backend's to know, never the position's: the
  local's binding names it (`FnState::partials`, by each position's root as
  Rust text), so a change to another root leaves the position readable. A
  local is held so where the flow pass needs it, or where a local it needs
  is read out of it (`need_positions`, through the bindings' fate links),
  and where its value is one of:
  * **a mixed pick over a list locator** (`get(xs, i) ?: label(n)`): a
    `Free_AB<At<str>, String>`, the projection arm `At::Ix` of the locator's
    index, the owned arm the value (`partial_pick`);
  * **a tuple of picks or literals** (`(get(xs, 0) ?: unreachable!(),
    get(ys, 0) ?: "none")`): `(At<str>, At<str>)` (`proj_position`);
  * **a call answering a tuple of projections, a struct whose fields
    project several roots, or a list of such tuples** (`pair_up(xs, ys)`,
    `zip(names, tags)`, `partial_call`): the call's borrows become positions
    in the roots the binding's links name at each position (`[.0]`,
    `[.first]`, `[[?], .1]`), by address (`crate::seq::index_in(&root, e)`,
    no element read) or, for a string, by identity
    (`crate::seq::index_of::<str, _>`), and the call's borrows end with the
    statement: `{ let __r_ = crate::pair_up::<String, String>(&xs, &ys);
    (At::<str>::Ix(index_of::<str, _>(&xs, __r_.first)), …) }`, a list
    mapped element by element. A struct is held as the tuple of its
    projection fields' positions, read by field name;
  * **a pick out of a list held so** (`get(pairs, 1) ?: unreachable!()`):
    the element, a tuple of positions in the list's roots
    (`partial_list_pick`); and a **`for` element** over one, or over a call
    answering a list of tuples (converted first, `partial_for`).
  Reads: a narrowing to the projection arm is `match &p { V1(__v_) =>
  __v_.of(&xs), … }`, a borrow of `xs` alone; to another arm, the value it
  holds; a tag test reads the tag; a tuple element or field `t.1.of(&ys)`.
  Values crossing a fn boundary are unchanged: a fn's parameters and
  results keep their borrow rendering, so the conversion happens where the
  local is bound. The cost: a read is an index check, a conversion from a
  call one address computation per position (a scan of the list for a
  string, which is O(n)).
  * **Refused** (`rs-proj-partial:unsupported`): such a local used whole (it
    is read by narrowing it or by its elements), narrowed to more than one
    arm, or an element of one indexed. A spared local whose value is none
    of the shapes above (a tuple of projection locals, `(a, b)`; a pick
    straight out of a call's list; a value of a reader that answers no
    list element) leaves its fn refused ([rs-proj-position]).
* [rs-proj-mixed] **A projection owned on some path is a `Cow`** (user,
  2026-12, fifty-third batch Q72 (b), [proj-mixed]): `Str in (xs | None)`
  is `std::borrow::Cow<'_, str>` (`decls.rs` `ty`, `body.rs`
  `mixed_proj`), `Cow<'_, P>` over a struct. A view entering it is
  `Cow::Borrowed(v)` and an owned value `Cow::Owned(v)` (`value_into`,
  `held`, a call answering a borrow included; a named place the program
  goes on using is cloned into it, `cow_owned`, since the checker leaves
  the name where it is; so is a named `Cow` given to another `Cow`, a
  field written `T in (r | None)` among them, `value_into`); where a view is wanted it
  is lent as `&*v` (`borrow`, `value_into`, `mixed_source`). A type
  variable bound to it is lent as the `&T` it holds (`lent_arrival`,
  `lent_arg_at`; the runtime's `LentAt`/`Lent`/`Own` impls for
  `Cow<'x, X>` in `runtime/lent.rs`, `Own::own` the `Cow::Owned` copy), an
  optional one as `(&o).as_deref()`. A read-only join naming a value
  (`Str in (xs | d)`, [proj-mixed]) is no `Cow` but a plain borrow of
  either; answered whole where the result is a `Cow` and it names a local
  of the fn's own, it is typed as the result (`retype_join`), so its named
  path enters as `Cow::Owned` of the local; held in a local first and then
  answered, it is `rs-proj-mixed:named-local` (the `&str` says not which
  root it borrows). Generated code for these values
  changed from the old `Free_AB<&str, String>` (behaviour unchanged, run
  data `types/mixed_unions.sv`, emit data `types/mixed_cow.sv`). Four
  shapes rustc still refuses are ROADMAP's open defect "`Cow` shapes rustc
  refuses"; their run cases are Kotlin-only. An owned optional or
  union named into a field of borrowed arms (`Maybe { v: f }` for `v:
  (Str in a)?`) is lent arm by arm (`(&f).as_deref()`, `value_into`).
  Held as positions where a read needs it [rs-proj-partial].
* [rs-binder-path] **A binder of a `Mut` arm written through is a path into its subject, the
  arm matched again at each use** ([binder-projection] in LANGUAGE_SPEC.md; `SStep::Arm`,
  `ir_emit/paths.rs`). `if s is Circle c { c.r = c.r + 1; show(s); c.r = c.r + 1 }` on a lent
  `Shapes` renders each use of `c` as `(*match &mut s { Shapes__Lent::Circle(__v_) => &mut
  **__v_, _ => unreachable!() }).r`, the way a handle's path is rendered at each use
  [rs-proj-held], so no `&mut` of `s` is held across `show(s)` (a held `if let Circle(c) = &mut
  s` is E0499). A narrowing of the same subject to a `Mut` arm after the binder (the read of `s`
  as the arm, until the view is removed) is a path too (`FnState::arm_binder_roots`). The
  `unreachable!()` arm is reached only if the subject changed arm while the binder lived, which
  the poison rule forbids [fate-poison]. The same path is a binder over an owned local or a
  consumed parameter that is written through or lent `Mut` and never moved (`writes_arm_binder`):
  `let a: Shapes = …; if a is Circle c { c.r = 2; show(a); c.r = 3 }` compiles; a binder that is
  moved keeps the move of the payload out of the subject. An `Option` subject's arm is `Some(__v_)`
  (`&mut *__v_`); a chain binder's outer arms are their own narrowings, the last one the path.
  A read-only binder (a plain arm's, or a union payload's) whose payload has a `Mut` part (a `Mut`
  field, a `Mut` arm of the payload union) is a path too when that part is written through or lent
  `Mut` (`writes_arm_binder_inside`, `FnState::lent_inside`): `if u is C c { add(c.xs, 1) }` with
  `C { xs: Mut List<Int> }` writes into `u`, and an alias narrowing of a `Mut` arm of such a
  payload reborrows `&mut`. A binder of a union payload handed to a parameter of the same enum
  is the borrow itself (`same_enum_borrowed`: no arm-by-arm lend into the enum). So is a
  read-only binder whose arm holds `Mut` elements over storage that may be written (a `lent_mut`
  parameter, an owned local), since a walk of it writes in place: `if v is Good g { for p in g {
  p.n += 10 } }` on a `Verdict<List<Mut P>>` walks `(&mut (*match &mut (*v) { Verdict::Good(__v_)
  => __v_, … })).iter_mut()`, as the narrowed name did; a `for` whose element is `Mut` and is
  written uses the list it walks mutably (`narrowed_mut`).
  Not built, and refused loudly where reached: a subject read as positions.
* [rs-proj-held] **A writable projection owned on some path is a
  `crate::seq::Held`** (user, 2026-12, fifty-fifth batch Q81 (b),
  [proj-mixed]; N17b-4): `Mut Player in (squad | None)` held in a local is
  `crate::seq::Held<P, Player>` (`runtime/seq.rs`), `At(p)` a position of
  the container's path type `P`, `Name(k)` the `k`th named value its holder
  names, and `Own(v)` a value of its own. A borrowed path's value enters it
  as `Held::At(position)`, an owned one as `Held::Own(value)`, and a path
  naming a value (N17b-5, [proj-mixed]: `get(squad, 9) ?: o` is `Mut Player
  in (squad | o)`, `held_mixed` admits a `ref` link of several roots) as
  `Held::Name(k)`, the place's code recorded in `FnState::held_names`
  (`value_into`, `held_position`, `held_name_root`), each path's position
  in the same container (`FnState::held_prefix`; `held_container` skips the
  named roots). The local is bound as a
  handle whose last step is `SStep::Held` (`held_let`), so **every use
  matches it**: `(*match __h_ { crate::seq::Held::At(__p_) => &mut
  squad[__p_].hp, crate::seq::Held::Name(0) => &mut o.hp,
  crate::seq::Held::Name(_) => unreachable!(), crate::seq::Held::Own(ref
  mut __v_) => &mut (*__v_).hp })` (`render_path`; the named arms come from
  `SStep::Held`'s list, empty for a `Held` a call answered), the position
  resolved against the container as it is at that use (a change to the
  container's shape poisons the value, so the position never meets a moved
  element), the named value borrowed only for that use, so the program reads
  `o` between uses and no borrow of it outlives a statement (moving or
  reassigning `o` poisons the value in the checker), and the owned value
  written in place, never copied. The named value is "the borrow of a named
  local" re-resolved as a position is, rather than a `&mut o` stored in the
  `Held`, which rustc would hold across every read of `o` while the value
  lives (E0502). Not held, it is a `&mut` (or `&`) borrow of the same
  match over a temporary `Held` of the statement (`held_temp`): `heal(&mut
  (*match (…) { … }))`. A locator declared `-> Mut T in (c | None)` answers
  the `Held` (`loc_expr`, its result `crate::seq::Held<P, T>` in
  `decls.rs`), a held local returned moved, a `Name` of the locator's own
  local turned into `Own` of it as it leaves (`match __h_ {
  crate::seq::Held::Name(0) => crate::seq::Held::Own(fallback), __h2_ =>
  __h2_ }`, `held_names_owned`, for a held local and for a join returned
  whole; a name that is a parameter or a field path is `rs-proj-held:shape`,
  as a field of the anchor answered as a value is: no position names it);
  its caller binds the answer as a held local, or binds it for
  one use (`anchor_handle`). A temporary `Held` given to a slot parameter
  the callee writes through (`bump(get(squad, 9) ?: o)` for `p: Mut Player
  in (?r | None)`) is lent as at a plain `Mut` slot (`arg_rendered`). Another name for
  a held local is the same binding.
  * **A generic call joining one container's positions and named values at a
    top-level slot** (`pick(p, d, c)` over `T in ?r`, sixty-fifth batch,
    N17d-3) is made at `T = crate::seq::Held<P, std::convert::Infallible>`,
    the `Held` with no value of its own, which is `Copy` and lent as itself
    (`lent_by_value!` in `runtime/seq.rs`): each slot argument enters it as
    a `?:` join's paths do (`At(position)`, `Name(k)`, `top_slot_args` under
    `FnState::held_call`, the turbofish from `type_arg`), and the answer
    becomes the local's `Held` through `crate::seq::held_widen`, so a read
    and a write alike match it at each use. Refused
    (`rs-proj-held:shape`): a callee with a fn-typed parameter over its type
    variables, which would hand the callback the `Held` where it reads a
    place. Emit data `types/held.sv`
    `a_slot_join_with_a_named_value_is_handed_the_held`, `…_at_a_callee_with_a_callback_is_refused`.
  * **Refused** (`rs-proj-held:shape`): a held local assigned whole or
    captured by a lambda, one given to another holder while its name stays
    in use (or while it names a value, outside a locator's answer), one held inside another
    value (a tag's payload, a union's arm, a tuple), a struct's field of this type (its root is a slot of the
    struct, whose container type the declaration does not know, so there is
    no position type), a `Placed` locator answering one, a value whose
    borrowed paths name different containers. A list of them is refused as
    every list of writable projections built by `add` is
    ([rs-pos-list]). `rs-proj-held:position`: one used where a position
    is wanted (a locator call read as a plain position). Kotlin runs all of
    them (run data `types/mixed_writable.sv`, emit data `types/held.sv`).
* [rs-proj-named] **A named value a read-only projection slot holds is
  borrowed where it is** (2026-11-18, R3, [proj-mixed]: the name is a root
  of the slot): `add(views, d)` is `add_platform_(&mut views, &(&d)[..])`
  (a string is lent as the `&str` a list of string projections holds; an
  empty one is annotated `Vec<&str>` so a `for` element's `&String` is
  lent so too), `let v: Str in (xs | d) = d` is `let mut v: &str =
  &(&d)[..]`, and a named mixed value
  is lent arm by arm, `(match &e { Free_AB::V1(__a_) => *__a_,
  Free_AB::V2(__a_) => __a_.as_str() })` (`held`). A string literal is a
  `&'static str`. Nothing is owned by a slot, so there is no `Slot` and no
  hidden owner (the Q1b/Q3b-2 `crate::seq::Slot`, its `Holds` reader and
  the per-site owner are retired; COMPLETED.md, R3).
* [rs-proj-generic] **An empty list of borrows of a type variable says so**
  (WP-X): `let out = Mut List<T in root & list>()` is `let mut out:
  Vec<&T> = vec![];`, as an empty list of string projections is
  `Vec<&str>`; unannotated, a read of its elements beside the variable's
  own values (`cmp(y, x)`) made rustc infer `Vec<T>` (E0308). std's
  `filter` bodies gain the annotation.
* [rs-proj-generic] **A string projection rendered `&str` given to a
  generic `T in _` field at `T = Str`** (`Pair { first: get(xs, 0) ?:
  unreachable!(), … }` over `List<Str>`, the field a `&'s_ String`) is
  `rs-proj-generic:str-field` (2026-11-17, Q3b-2; was rustc's E0308): a
  `&str` cannot become a `&String`. An element a `for` binds over a
  `List<Str>` is a `&String` already and renders. Kotlin runs both.
* [rs-proj-generic] **A Copy scalar given to a generic `T in _` field**
  (the field a `&'s_ T`, [copy-scalar-free]; R3, 2026-11-18, replacing the
  `Slot` field): a literal is a constant (`&5i32`), a place is borrowed (a
  local of the body only outside a value returned), and a pick out of a
  list borrows the element picked, `{ match get_platform_(xs, 0i32) {
  Some(__l1__) => &xs[__l1__], None => … } }` (`pick_borrow`), so the
  struct may be returned. Any other scalar (computed, `size(xs) + 1`) would
  be a borrow of a temporary: `rs-proj-generic:scalar-field`. Kotlin runs
  it.
* [rs-proj-generic] `T in _` over a **bare generic parameter at its
  definition site**, with no lifetime context, renders owned `T`: a generic
  body treats `T` uniformly, and whether a use borrows is the
  instantiation's fact — the caller substitutes `T = Str in _` (rendering
  `&str`) and the turbofish retag spells it [rs-proj-arm]. Rendering `&T`
  at the definition would borrow for every instantiation, owned ones
  included. (Inside a borrowing struct or its `next`, where `'s` is in
  scope, a generic projection *does* render `&'s T` — the struct's own
  borrow.)
  * **Except over a variable a source parameter holds** (2026-10-14,
    ROADMAP 0v): in `filter<T>(list: List<T>, …) -> Mut List<T in list>` the borrow is the definition's — every element of the
    lent list is borrowed, whatever `T` is — so the nested `T in _` renders
    `&'a T` in the signature (`-> Vec<&'a T>`) and at the call, matching what
    the same Salvo type is everywhere else (`Vec<&str>`, the call's
    `Vec<&String>` mapped through `String::as_str` at `T = Str`
    [rs-str-borrow]). A Copy element,
    whose `proj` the checker erases, is copied out at the call
    (`filter__List_Fn_::<i32, (), (), _>(&(), &xs, …, &()).into_iter().copied().collect::<Vec<_>>()`).
    Before, the fast path answered owned clones while its type said view,
    so its result could not be returned as, or passed to, a
    `List<Str in _>` (E0308).
  * [rs-proj-flat] **A borrow of a borrowed instantiation is copied flat**
    (2026-10-27, ROADMAP 0z): a callee whose result is `T in _` over a
    variable it renders `&'a T` (`get`, `last`, `first`, a pass's `next`)
    answers `&&str` when the call instantiates `T = Str in _` (a
    `List<Str in _>`), where the Salvo type is `Str in _` (`Str in _ & _`
    is `Str in _`, [proj-type]). A shared reference is `Copy`, so the call
    copies the outer one out, as it copies a Copy element:
    `get_platform(&vs, 0i32).copied()`, `(*first::<&str>(&vs))`, and a
    `next`'s optional (`next__ListIter_(&mut p).copied()`). The call's
    instantiation is its type arguments, or, where the IR states none (a
    `for` loop's `next`, a forwarding closure's call, a `?Next` adapter),
    what its arguments' types bind the variables to, as rustc infers them
    (`Mut ListIter<T>` at `Mut ListIter<Str in _>`: `T = Str in _`). A
    position's instantiation is not flattened. Before, every such read of a view
    list's element was E0308 on Rust (Kotlin has no references to nest).

* [rs-qualified-scalar] A **qualified scalar** parameter (`index: Idx(list)
  Int`) is a Copy scalar like any other: passed by value (`mut index: i32`),
  a `platform fn` wrapper hands it to the host as it is, and a dependent
  qualifier's predicate takes it by value too
  (`crate::std_core_index::Idx__Int_qualifies(i, &squad, …)`). A slot argument
  that is a `&mut` binding reborrows as shared (`&*heap`), which keeps a
  generic slot (`Idx`'s `c: C`) from binding to the `&mut` itself
  ([col-idx]).
* [proj-readonly-return] A wholesale projection returns `&T`, `Option<&T>` or
  a union with a `&T` arm. One reference parameter: lifetime elision. More:
  `'a` is named on **every** source parameter and the return
  (`pub fn longest<'a>(a: &'a String, b: &'a String) -> &'a String`), and
  only there — a lent parameter the result does not borrow keeps an elided
  lifetime. Implicit parameters count: one rendered `&mut dyn FnMut` is a
  second reference, so `top(r: Ranked<T>(?cmp)) -> (T in r)?`, whose
  binder is captured from `r`'s type [cmp-binder], names `'a`. A returned
  projection of a pass parameter that is itself a borrowing struct names the
  *struct's* source lifetime instead
  (`pub fn peek<'a>(w: &crate::Window<'a>) -> Option<&'a crate::Fighter>`,
  [rs-proj-struct]), so the reborrow of the parameter is free for the next
  turn.
* [rs-opt-borrow] A local bound from an optional projection (`let h =
  first(xs)`) holds `Option<&T>`; a later narrowing unwraps the reference
  (`let mut head_3 = head.unwrap();`) rather than cloning the reference
  itself, and a value position clones through it (`(head_3).clone()`).
  * **A Copy scalar's optional borrow is copied at the source**: the call is
    `get_platform::<i32>(&xs, 0i32).copied()`, so the local, the `?:` subject
    and the `is` subject are an owned `Option<i32>` and unwrap with
    `.unwrap()`. Likewise an optional borrow of a Copy scalar flowing into an
    owned `T?` (an argument to an `Int?` parameter, an annotated
    `let v: Int? = get(xs, i)`, a `copy(get(xs, i))`) is `(…).copied()` /
    `.cloned()`.
  * [op-elvis] The same rule for the **`?:` read** and for an `is` binding over
    an optional borrow: a non-place subject is bound first
    (`let mut __subject__13_: Option<&str> = …;` before the `if`,
    [rs-is-hoist]), the binding is `let mut s = __subject__13_.unwrap();`, and a
    value position clones through it (`(s).clone()`); a `proj`-typed result
    keeps the borrow (`let mut h: &str = { let mut __elv__14_: Option<&str> = …; … __some__17_ };`).
  * **A borrow *of* an optional** (`&Option<T>`, the total `get` over a
    `List<T?>`, checker type `(T in xs)?`) is narrowed through
    `s.as_ref().unwrap()`, a `&T`.
  * [proj-type] [fate-lambda-view] An unwrap whose own checker type is a
    projection stays the reference — no clone, no deref: a lambda tail
    `get(all, i) ?: unreachable!()` typed `Str in _` yields `&str` into the closure's
    return (`&mut |mut i| -> &str { … }`, `Vec<&str>` at the call),
    and an interpolated `first(names) ?: unreachable!()` displays through the reference. Any
    position that truly needs ownership was checker-refused without `copy`
    before emission.
  * A Copy scalar read out of a reference binding (a lambda parameter
    under the `FnMut(&T)` convention [rs-fn-param-convention]) renders as a
    *value* wherever a value is needed (`*n`, `*__a1_`): in operators, in
    casts, and in an argument to a by-value parameter.
  * An intrinsic argument whose parameter the declaration **consumes**
    (`=> !value` — `send`, `add`, `insert_sorted_by`, `put`,
    `reduce`'s seed) is a **value**, not a place: the lowering takes
    ownership, so the same rendering an ordinary consuming call gets applies
    (a real partial move stays a move [fate-move-mode], a read the caller
    keeps clones). The checker refuses the shape that would need a move out
    of a handler's own field ([effect-state-store]'s read direction).
* [rs-proj-struct] A struct with a `proj` field — or an owned field whose
  type has one, transitively — is a **borrowing struct**:
  `pub struct ListIter<'s, T> { pub items: &'s Vec<T>, pub at: i32 }`, with
  `<'s>` on owned view-typed fields; every mention elides
  (`crate::std_core_list::ListIter<'_, T>`); a struct literal borrows into its
  `proj` fields (`crate::BagIter { bag: &bag, at: 0i32 }`,
  or the reference itself when the source already is one:
  `crate::Window { roster: roster, at: 0i32 }`); it is returned *by value*
  (the struct carries the lifetime, no `&` wraps it).
* [rs-proj-lends] The lifetime a view carries reaches the parameters it
  borrows [proj-infer]: with one reference parameter elision ties them;
  with more, `'a` is named on every lent parameter the result borrows and
  on the return. A lent parameter that is **itself a borrowing struct**
  defeats elision even alone — `p: &mut ListEnumYield<'_, T>` has two
  input lifetimes — so `'a` is named there too, and it tags the struct's
  **inner** (source) lifetime, never the `&mut`: the returned view borrows
  the iterator's *source*, so the reborrow of `p` stays free for the next
  turn, exactly as [rs-proj-struct] ties a derived return. [rs-fn-lend] A **lent
  implicit position** (`?iter: (c: C) -> Mut It`, lent by inference
  [proj-infer-fn-type]) renders
  `&'c C` under a lifetime named on the enclosing fn's kept parameter — the
  result's type (`It`) is fixed at the call site, so the borrow it holds
  cannot be a fresh per-call one — and **each** such lent parameter gets a
  lifetime of its own:
  `pub fn count<'i_, 'k, 'c, C: crate::lent::Own + 'i_, K: crate::lent::Own + 'i_, It: crate::lent::Own + 'i_, T: crate::lent::Own, __R0_>(mut c: crate::lent::Ref<'c, C>, mut k: crate::lent::Ref<'k, K>, iter: &'i_ mut dyn FnMut(crate::lent::Ref<'c, C>, crate::lent::Ref<'k, K>, &__R0_) -> It, …)`
  (the tie names the lent form's lifetime as it names a borrow's,
  [rs-lent]).
  The enclosing fn must keep the parameter (a consumed one has nothing a
  view could outlive — reported). Re-pointing entries
  (`v.items: in other`) tie a lifetime on the target struct and the
  source parameters, and the assignment renders as a borrow. Parameters
  whose types name one another as a read-only projection's root (a
  writable one is a position [rs-path]) share a lifetime,
  one per group they form (`params_rooted_in`, named `'r<first index>_`):
  `fn into(mine: List<Str>, h: Mut List<List<Str in mine>>)` is `pub fn
  into<'r0_>(mine: &'r0_ Vec<String>, h: &mut Vec<Vec<&'r0_ str>>)` (W3;
  it was E0106). A group holding a handle parameter, a re-pointing
  entry's parameter or one the result borrows keeps the lifetime those
  give it; a claim (`i: Idx(xs) Int`) ties nothing.
* [rs-proj-arm] A union with a `proj` arm is an ordinary instantiation of
  the shared enum with a reference arm (`Free_AB<&'s T, String>`); an
  optional one is `Option<&'s T>`. At a
  call filling `?Next<It, T>` from a borrowing `next`, the element generic
  is **retagged** to `&T` in the turbofish
  (`crate::std_core_seq::filter::<crate::std_core_list::ListIter<'_, crate::Fighter>, &crate::Fighter>(…)`)
  — unless the substituted type already carries the projection
  (`T = Str in _` renders `&str` on its own [proj-type]). User callbacks
  at a retagged position arrive one reference deeper and peel it
  (`let f = *f;` at the top of a lambda); resolved implicit adapters clone a
  retagged position out where the callee owns it, and `copy` at a retagged
  position is the identity. A concrete Copy element (`?Next<It, Int>`) is
  copied out by an adapter instead:
  `&mut |__a0_: &mut crate::std_core_list::ListIter<'_, i32>| crate::std_core_list::next__ListIter_(&mut *__a0_).copied()`.
  A value of a `proj`-arm union flowing into a position written as the
  owned union is adapted arm by arm the same way for Copy payloads, and is
  a codegen error otherwise (a hidden clone this backend refuses).
  * **A fn value at a retagged position is adapted** (2026-10-14, ROADMAP
    0y): a parameter, a local bound from a lambda or a named fn, a field
    read, a forwarded implicit or a call's result keeps its own convention
    (`&mut dyn FnMut(&str)`) where the slot is one reference deeper
    (`&mut dyn FnMut(&&str)`, E0308), so it is wrapped in a closure that
    peels the extra reference, as a lambda does, and converts each other
    argument from the slot's pass mode to the value's own
    [rs-fn-param-convention]: `&mut |__a0_: &&str| keep(*__a0_)`,
    `&mut |__a0_: &i32, __a1_: &&str| f((*__a0_).clone(), *__a1_)`, and
    `&mut |__a0_: &&T| keep(*__a0_)` in a generic body. A position is
    retagged where the slot as instantiated (`call_subst`) is `proj` and
    the value's own parameter is not (`fn_adapter` in `ir_emit/body.rs`).
    Into a slot of the value's own convention the value passes as it is
    (`&mut *keep`).
  * **A kept owned parameter at a borrowed slot** [fn-kept-borrow]
    (2026-10-27, user decision 2026-10-14): a written `longer(s: Str)` at
    `any(vs, …)` over a `List<Str in _>` (`T = &str`, the slot
    `&mut dyn FnMut(&&str)`) is the same adaptation — a named fn's
    forwarding closure peels the element (`&mut |__a0: &&str| { let
    __a0 = *__a0; crate::longer(__a0) }`), a forwarded parameter goes
    through `fn_adapter` (`&mut |__a0_: &&str| keep(*__a0_)`). A slot
    whose parameter is *written* `Str in _` passes the borrow by value
    (`&str`), which is what the kept parameter takes, so the closure
    passes it on as it is (`|__a0_: &str| crate::longer(__a0_)`, not
    `&__a0_`). An **owned argument at a kept slot the call instantiates as a
    borrow** — the key of a `Map<Str in _, V>`'s `get`, `contains` of a
    `Set<Str in _>` (`key: &K`, `K = &str`) — is lent twice:
    `get_platform(&m, &"def", …)` (a literal is a `&str` already). std's resolved `hash`,
    `eq`, `cmp`, `to_str` of `Str` at those slots use the adapters the
    resolved implicits already had.
* [rs-elem-mut] [proj-handle] **Mutable element handles** (P-3 + P-9, user
  decisions 2026-09-24) are **positions**, never a bound `&mut`:
  * A **statement-scoped** handle — `bump(get(es, 0) ?: unreachable!())` in a `&mut`
    position — materializes the element for that one call: the locator's path
    is bound, then resolved into a borrow,
    `{ let __h1__: Option<usize> = crate::std_core_list::get_platform_(&es, 0i32); … &mut es[__h2__] }`
    inside the `!` block [rs-assert-trap]. The read borrow of the search
    ends before the write borrow begins, and the `&mut` lives exactly as
    long as the call.
  * A **bound** handle is its path [rs-path]:
    `let __h2__: usize = crate::std_core_list::get_platform_(&squad, 0i32).expect("salvo: value is absent at main:231:16");`
    — the presence check traps at the locator, matching Kotlin's `!!` timing —
    and every use re-materializes the place: `squad[__h2__].hp = …`,
    `crate::bump(&mut xs[__h1__]);`, `squad[__h3__].name.clone()` in a value
    position. Deliberately not a bound `&mut`: Salvo's poison discipline
    permits reads of the container between uses of the handle
    (`let mut n: i32 = crate::std_core_list::size_platform::<crate::Fighter>(&squad);`
    between two writes through `__h2__`), which a live `&mut` binding would make
    E0502 — the same alignment argument as [rs-borrow-locals], resolved the
    other way. The total locator answers `usize` directly
    (`let __h11__: usize = crate::std_core_list::get(&squad, i);`).
  * [rs-pick-handle] **An element picked with an escape** (WP-E1,
    2026-11-24): `let p = get(squad, 0) ?: return 0` (or `continue`,
    `break`, `throw`; any right side that diverges) is a bound handle
    too, the escape where the locator answers none:
    `let __h1__: Option<usize> = crate::std_core_list::get_platform_(&*squad, 0i32);`
    then `let __h3__: usize = match __h1__ { Some(__l2__) => __l2__, None => { return 0i32; } };`,
    the place re-rendered at each use as above, so `size(squad)` between
    two uses compiles. Until WP-E1 the pick's block answered `&mut
    squad[__h2__]`, bound as a `&mut` local even where only read, which
    rustc refused (E0502) beside any other use of `squad`. A pick lent
    to a read-only parameter, `same(get(hurt, 0) ?: return false,
    get(hurt, 1) ?: return false)`, is a shared borrow of its element
    (`{ let __h1__ = …; let __l3__ = match __h1__ { … }; &hurt[__l3__] }`),
    so one call takes two (it was two `&mut`, E0499). With a default
    that is not an element (`get(squad, i) ?: d`) the pick is a union
    whose projection arm is `&T`, and the element is borrowed shared
    into it (`Free_AB::V1(&squad[__h2__])`), never `&mut`; with another
    element as default (`get(squad, i) ?: get(squad, 0) ?: return 0`,
    which the checker lets only be read) both are borrowed shared
    (`Some(&squad[__h2__])`). Generally a place handed to a slot holding
    read-only projections (rendered `&T`) is borrowed shared there
    (`value_into`), whatever `Mut` its element carries. Only a pick whose
    found arm keeps every present arm of the subject is a handle (the path
    answers any element there is). A pick used as another locator's
    container (`get((get(teams, i) ?: return 0).members, 1)`) is bound
    once in the call's `pre`, and the outer call is lent that path
    (`get_platform_(&teams[__q3__].members, 1i32)`), so the inner index is
    evaluated once (it was twice, with `?: unreachable!()` too).
  * **A `for`'s writable element whose body names the list too** (P2a,
    2026-11-21): `for x in squad { bump(squad, x) }` or `{ x.hp =
    size(squad) }` would hold `iter_mut()`'s borrow against the body's
    own use of `squad` (E0502), so the loop goes by position, `for __li_
    in 0..squad.len()`, and the element is the path `squad[__li_]`, a
    bound handle as above (an anchored parameter takes its position). A
    refusal of an anchored argument (`proj-anchor:not-into-anchor`) is
    reported at the argument.
  * **A name bound to an array element** (P4a, 2026-11-17, closing a
    silent divergence: it was a `.clone()`), `let h = a[1]` or `let g =
    a[i].inner` or `let w = h.inner` under a bound handle, that is written
    through or lent `Mut` is its position too: each index bound once to a
    `usize`, checked there against its container
    (`let __h1__: usize = { let __i_ = crate::index::SalvoIx(…); let _ = &a[__i_]; __i_.0 };`),
    and the place re-rendered at each use (`a[__h1__].hp = 5i32;`). Read
    only, it stays a copy of the element. Such a name that is also
    reassigned or captured by a lambda is refused (`rs-path:element-rebound`).
  * A kept parameter whose **elements** carry `Mut` (`List<Mut T>`,
    `Array<Mut T>`, and since P4a any type instantiated at a `Mut` type
    argument, such as a program's `ArrayList<Mut Player>`) renders
    `&mut`: the container lends mutable handles, so
    the write must reach the caller's storage through it even though no
    structural mutation is permitted.
  * A **proven-distinct pair in one call** ([fate-elem-distinct], two bound
    handles under a `Disjoint` claim [proj-disjoint]) splits where the two
    paths diverge [rs-path] and the call takes the two `&mut` halves: one
    `crate::seq::salvo_pair_mut` (a `split_at_mut`, [rs-runtime-source]) at a
    list position, `Map::pair_mut` at a map slot, plain disjoint `&mut`s at
    different fields; paths that never diverge trap (the claim ruled it out):
    `{ let (__pm9__, __pm10__) = if __h5__ != __h6__ { let (__u7__, __w8__) = crate::seq::salvo_pair_mut(&mut squad[..], __h5__, __h6__).expect("salvo: value is absent"); (&mut (*__u7__), &mut (*__w8__)) } else { panic!("salvo: two handles to one element at main:12:5") }; crate::duel(__pm9__, __pm10__) };`.
    The trap carries the call's location (P5c-2b; `salvo_split_ranges`
    takes it too), and the Kotlin backend checks the same pair before the
    call and stops with the same text ([proj-disjoint]).
    The form is a block expression, so it stands in a value position as
    well as a statement.
  * `Disjoint`'s test for an element, `std/core/ref`'s intrinsic
    `disjoint(a, b)`, is `!std::ptr::eq(a, b)` on the two materialized
    references (the `qualifies` callback's `&T` parameters, unchanged).
  * Kotlin needs none of this — objects alias natively, so the handle is the
    element reference.
* [rs-callback-as-is] [fn-callback-as-is] **A bare-`T` callback writing an
  owned `Mut` element is refused** (`rs-callback-as-is:owned-element`):
  `each(squad, (p) -> { p.hp = 9 })` or `each(squad, bump)` with `fn
  each<T>(xs: List<T>, f: (x: T) -> None)` at `T := Mut Player`. The
  generic `each` is one Rust function, `xs: &Vec<T>` and `f: &mut impl
  FnMut(&T)`, so no `&mut` reaches the element; lending `xs` mutably per
  instantiation would need a second rendering of `each`. Checked where the
  lambda's parameter arrives `&` and its body writes through it
  (`writes_param`), and where a fn value's parameter is lent mutably at a
  slot that lends `&` (`fn_value`, `fn_adapter`). Over positions (`each(hurt,
  …)`) the write renders (above, [rs-canbe-proj]). Kotlin runs both,
  sharing the element.
* [rs-option-nested] **A nested optional is `Option<Option<T>>`** (N13c): `Int??` is `Option<Option<i32>>`, built level by level
  (`Some None` is `Some(None)`, `Some 3` is `Some(Some(3))`), and the payload of a `None?` is the unit (`Option<()>`).

* [rs-mut-field] [struct-field-canbe-mut] **A `Mut` field written through a
  read-only value** (user decision 2026-11-26) is reached the way a `Mut`
  element of a read-only list is, by `&mut`:
  * **A parameter** whose type holds a field declared `Mut` (at any depth,
    through fields, type arguments, optionals, unions and tuples; not a
    view's projection field) is lent mutably when the fn writes into it: a
    field assignment below it or a local bound from it, or it (or a place
    below it) handed to a parameter lent mutably, to a fixed point over the
    program's calls (`ir::mut_fields::promote`, core: it is the Salvo fact
    "the callee changes it in place"). `fn poke(t: Team) { t.p.hp = 7 }` is
    `pub fn poke(t: &mut crate::Team)`, `fn pass_on(t: Team) { poke(t) }`
    passes `&mut *t`; a fn that only reads such a parameter keeps `&T`. The
    write decides, not the type alone: a container a program writes itself
    (`struct ArrayList<T> { items: Mut Array<T>, … }`) is read through most
    of its fns, and lending those `&mut` would make every read a mutable
    borrow.
  * **A declared union whose arm holds `Mut` elements below its tag**
    (`Verdict<List<Mut P>>`, also nested in another union's arm or under an
    optional) counts as holding such a field: its parameter is lent `&mut
    Enum` when the fn writes into an arm or walks the arm's `Mut` elements,
    itself or through a callee, and its callers lend `&mut`; a binding of it
    handed to a writer is the place (`let w = v` is `&mut *v`), or refused
    (`rs-mut-field:copied-binding`) where it cannot be; a fn value of it
    under a read-only fn type is `rs-mut-field:fn-value`. A structural
    union keeps its own lent form [rs-union-enum].
  * **`Mut` elements a value owns** count as such a field too: a `List<Mut
    P>` (any type argument of a container std declares no struct for), a
    tuple or array position `Mut P`, and a struct's type argument where a
    field the struct owns holds that type variable (`Box<Mut P>` for
    `struct Box<E> { item: E }`; not `Window<Mut Cell>(d)`, whose only
    field of `T` is a view). So `fn via(v: List<Mut P>) { let w = v;
    inc_all(w) }` lends `v` mutably and binds `let mut w = &mut *v;`, where
    it once cloned the list and the write missed the caller. A struct field
    of such a union (`struct H { v: Verdict<List<Mut P>> }`) is reached the
    same way.
  * **A `for` over a list** whose elements hold such a field and are written
    into (`for t in ts { t.p.hp = 5 }`, or handed to a writer) walks it
    `iter_mut()`; where the body names the list too (`t.p.hp = size(ts)`),
    or writes the list in place (`for x in ts { each_team(ts) }`), it walks
    it by position, the element the path `ts[__li]`, as a loop over `Mut`
    elements does [rs-path].
  * **What a body writes into** is core's `FnDecl::writes`: the locals
    assigned below, or handed (or a place below them) to a parameter that
    writes (a fn's or an effect member's lent mutably, a fn value's `Mut`
    one), closed back along the bindings (`let`, `for`, aliases,
    narrowings), so `let u = l; poke(u.a)` writes `u` and `l`.
  * **A local bound from a place** and written into through such a field
    (`let u = t` then `u.p.hp = 12`) is the place, `&mut` ([rs-borrow-locals]
    with the writes allowed; a `Mut` struct bound at its plain type, `let
    frozen: Bag = c`, too). A binding of a place holding such a field that
    cannot be the place (`let u = if c { t } else { s }`; a captured,
    consumed or reassigned binding; an indexed element; a local assigned
    whole from it, `u = t`) would be a copy,
    and is refused (`rs-mut-field:copied-binding`) when it or the place it
    reads is written in the body: `let v = t` captured by a lambda while
    `poke(t)` writes `t` would print the old value. A copy nothing writes
    is left a copy (it cannot be told apart).
  * **A union built from a place holding `Mut` elements** (`let v:
    Verdict<List<Mut P>> = Good ps`) shares them on Kotlin; on Rust its arm
    would be a copy of `ps`, so the owned arm is refused
    (`rs-mut-field:copied-union`) wherever the union is built by value (a
    binding, an assignment, a result), unless the place is a local the body
    uses only there (no other read, write, alias or narrowing of it), once,
    outside any loop or lambda, which leaves no other name to see the
    difference. Built in place (`Good(Mut List(…))`), copied
    (`Good(copy(ps))`), moved (a struct literal's field) or passed where it is
    used (`bump(Good ps)`, lent from the place), it is emitted. A narrowing to
    such an arm that is reassigned whole is a copy, and refused
    (`rs-narrow-mut:reassigned-alias`).
  * **A write through a local bound as a read-only borrow**: an element a
    lookup found (`let t = get(ts, 0) ?: …` over a `List<Team>`, whose
    element type has no `Mut` and so is lent read-only) or the arm of an
    optional parameter narrowed (`if o is Team`), or a handler member's
    parameter (members are not promoted), or a lambda parameter lent
    read-only, is refused (`rs-mut-field:shared-borrow`), and so is such a
    local handed to a parameter that writes (`poke(t)`): nothing `&mut`
    reaches the field there. Kotlin runs both, sharing the object.
  * **Two names for one place, or a borrow across a write**, in one
    block, its value counted as its last statement (`mut_field_overlaps`,
    run over every block of a fn before its body is rendered,
    `begin_writes`): a local bound as the place `&mut`
    (above) while the place is named again before the local's last use
    (`let u = t; u.p.hp = 1; println(t.p.hp); u.p.hp = 2`, or `both(t, u)`)
    is refused (`rs-mut-field:aliased`); a read-only borrow of a place
    (`let q = t.p`, or a binding whose type is a projection of it, `let x =
    get(ts, 0) ?: …`) still used after a statement that writes the place or a
    place it overlaps (`poke(t)`; a write of a disjoint field, `t.tags`
    beside `let n = t.name`, is fine) is refused
    (`rs-mut-field:borrow-live`). A view bound to the place it reads
    (`held(read t.cells)`, `let k: in t = t.cells`) borrows that place, not
    the wider root its type names, so a write of a sibling field (`t.name
    = …`) while `k` is live renders (W3); a write of the field itself
    through `t` ends `k` in the checker ([deduce-field], H4), so it never
    reaches this check. A closure bound in the block borrows its
    captures for as long as it is used (`let h = () -> t.p.hp; poke(t);
    h()` is `borrow-live`, and so is `let q = t.p; let h = () -> q.hp`
    across `poke(t)`), and one that writes a capture is `aliased` where the
    capture is named while it is in use. Rust would report E0499/E0502;
    Kotlin runs both, sharing the object.
  * **A promoted fn as a fn value** whose fn type's parameter is read-only
    (`apply(t, poke)` with `f: (x: Team) -> None`) is refused
    (`rs-mut-field:fn-value`): the fn takes `&mut Team`, the type `&Team`.
  * **A kept closure** (stored, or moved in) capturing a value holding such
    a field that the fn writes into, in the closure or out of it (`Job {
    run: () -> { poke(t) } }`; `let j = Job { run: () -> t.p.hp }` then
    `poke(t)`), is refused (`rs-mut-field:kept-closure`): it owns a clone of
    the capture, and a write in place would reach one of the two. (An
    assignment to a capture is `rs-fn-field:writes-capture` already.)
* [rs-cmp-deref] **A borrowed Copy scalar is copied out where an operator
  takes it**: Rust implements neither `&i32 == i32` nor `&i32 < i32`
  (E0277), and `i32::wrapping_add(&i32, …)` has no impl either, so a lending
  call's scalar result is dereferenced as an operand. Since `get` is a
  locator (P3), its scalar is read through its position, which is a copy
  already: `if ({ let __l1__ = crate::std_core_list::get(&xs, i); xs[__l1__] } == 20i32)`.
  Non-Copy operands are not touched (a deref there would move out of a
  borrow). Kotlin has no references and needs nothing.
* [rs-view] **A view's field over its whole root resolves to the place**:
  where the root is a reference parameter (`fn viewed(x: Mut P)`, `let v =
  view(x)`, `status(v.p)`), the field is `(*x)`, so a read lends `&*x`, not
  the reference itself (`&*&mut x`, rustc's E0596 before; WP-X,
  `paths::render_path`).
* [rs-view] **A writable view is its positions, with the root alongside**
  (P5c-2b, 2026-11-17, [proj-root-slot]; Projection-Rendering.md,
  Projections.md "What the backends do"; `ir_emit/views.rs`). A struct
  with a `Mut X in d` field stores, for that field, the path from the
  view's root to the field's place, never a borrow: the root is taken to be
  of the field's own type (one root per root slot, below), so the path is
  `()` for the whole root
  (`Window<T>`'s `deque`) and `(usize, usize)` for a run of an array root
  (`Split<T>`'s halves) [rs-path]; read-only and owned fields render as
  before, and a `__of_: PhantomData<fn() -> (T, …)>` field keeps the type
  parameters the positions do not mention:
  `pub struct Window<T> { pub deque: (), pub from: i32, pub len: i32, pub __of_: std::marker::PhantomData<fn() -> (T,)> }`.
  * **A copy of a view looks where the view looks** [proj-copy-view]
    (WP-F-late's FL4e): `copy(w)`'s positions are `w`'s, cloned, and its
    roots are `w`'s (`view_root_of`), so a copy of a writable view writes
    through the root passed alongside, as `w` does (before, the copy's root
    was not known and the program was refused).
  * **A view over several root slots takes a root for each** (Q3b-6,
    2026-11-17, [proj-root-slot]): `struct Mixed<T>(d, a) { deque: Mut Deque<T> in d, extra: Mut Array<T> in a }` is one root of each
    slot's own type (`salvo_core::ir::sig::field_root_slots` says which
    slot a field, or each root of a view it holds, looks into), so roots of two types and
    several roots of one type render alike: each view binding holds one
    handle per slot, a fn taking the view takes one hidden root per slot
    (`__vr0_`, then `__vr0_1_`), and a call answering one resolves each
    slot at the argument its result names there (`ir::sig::ret_roots`, `->
    Mixed<T>(d, a)`):
    `pub fn shift(m: &crate::Mixed<i32>, __vr0_: &mut crate::Deque<i32>, __vr0_1_: &mut [i32])`,
    called `crate::shift(&m, &mut q, &mut a)`. Within one slot the fields
    must share a type: a slot over a `Deque` and its `items` is refused.
  * **A view over a field of its root passes that field** (Q3b-6): the
    hidden root has the writable fields' type, so a view over `o.inner` is
    rooted at `o.inner` and the caller passes `&mut o.inner`. A literal
    knows it from its fields; a fn answering one (`inner_window(o) ->
    Window<T>(o)` returning `Window { deque: o.inner }`) says it by the
    field path every return takes below the parameter its result names (a
    literal's fields read off it by fields alone, or a call answering such
    a view), read off the IR before emission (`compute_view_ret_steps`,
    since a caller may be emitted first); each return is checked against
    it, so a return it misreads is refused, never rendered:
    `let w = inner_window(o); bump(w)` is `crate::bump(&w, &mut o.inner)`.
  * **A view carries its path where its fn's returns take different ways**
    (R5, 2026-11-18, the user's K3): a view struct some fn answers over a
    field of its root (the parameter the slot names is not of the root's
    type) gets a `pub __root{k}_: crate::seq::Root` per root slot, the path
    from that parameter to the root erased to its positions (an enum
    path's variant, then each position; any two compare equal, since it is
    how the view was answered, not what it views). Each return writes it,
    `{ let mut __r = …; __r.__root0_ = (crate::__Proj_Outer_T___Deque_T__::V0).__root(); __r }`
    (a literal's own `Root::NONE` stands where the path has no positions),
    and a call whose returns do not agree on one path of fields (`if c {
    return Window { deque: o.a } } return Window { deque: o.b }`, or
    `Window { deque: s.ds[i] }`) is resolved below its argument through
    it, read off the name the view is bound to:
    `crate::bump(&w, &mut (*match crate::__Proj_Outer_T___Deque_T__::__from_root(w.__root0_) { … }))`.
    A fn value answering such a view (`via(o, inner_window)`) is read the
    same way, so a fn whose returns agree on a path of fields may be one
    too. A path enum used so gets `__root`/`__from_root`; two enums of one
    shape (`Outer<T>`'s and `Outer<Int>`'s) erase alike. Where the
    returns agree on a path of fields the caller still uses that path, so
    such a view may be given straight to a call.
  * **A fn taking a view takes its root alongside**, one hidden parameter
    per view parameter (and root slot) after the declared ones, `&` in a locator and where
    the fn does not write through the view, `&mut` where it does: lent
    mutably, written through in the body, or handed (itself, a field, an
    element, a narrowing, or a view, struct or list made from it) to a call
    that writes through what it receives —
    a fixpoint over calls (`compute_view_writes`), since a view's type
    arguments need not say so (`Run<Int>` over a `Mut Array<Int>`). An
    array root is the unsized `[T]`. The view itself is read (`&V`) unless
    its type is `Mut`: writing through it changes the root, not its
    positions:
    `pub fn fill_with(w: &crate::Window<crate::Cell>, mut n: i32, __vr0_: &mut crate::Deque<crate::Cell>)`.
  * **A view parameter anchored by its struct root** (`w: Window<T>(d)`,
    [proj-anchor]; Q3b-3, 2026-11-17) looks into the parameter `d` itself:
    `d` is its root, nothing comes alongside, and a view computed in the
    call is computed first (with every argument before it, keeping the
    order), so `d`'s `&mut` is the call's only borrow:
    `{ let __arg1__ = crate::window::<i32>(&mut q); let __va2__ = &__arg1__; crate::bump(&mut q, __va2__) }`.
    **An anchor that holds the root** (`o: Mut Outer<Int>` anchoring `w:
    Window<Int>(o)`, given a window over `o.b`; R5, 2026-11-18, the user's
    K3) passes the path from the anchor to the view's root as data, as a
    locator answers one: a hidden `__vp{i}_{k}_` of the (anchor type, root
    type) pair's path type [rs-path] follows the declared parameters, and
    the callee resolves the view at the anchor through it
    (`pub fn bump_at(o: &mut crate::Outer<i32>, w: &crate::Window<i32>, __vp1_0_: crate::__Proj_Outer_Int___Deque_Int__)`,
    called `crate::bump_at(&mut o, &w, crate::__Proj_Outer_Int___Deque_Int__::V1)`).
    A path with one shape and no positions passes nothing; an array
    subscript on the way is checked at its own line, ahead of the call. An
    anchor of a type parameter's type holding the root is refused.
  * **A value holding views is a view of their root** (Q3b-3): a struct
    with a field of a view type (`struct Halves<T>(d) { a: Window<T>(d),
    b: Window<T>(d) }`), an optional view and a list or array of views are
    plain data (the views' positions), rendered as usual
    (`pub a: crate::Window<T>`, `Vec<crate::Window<T>>`), and take the root
    alongside where they are parameters; a field read, a `for` element, a
    narrowing and a pick out of one (`get(ws, i)`) are views of the same
    root, and a path through a held view resolves at the root
    (`h.b.deque.items[0]` is `__vr0_.items[0]`). The literal or
    constructor that makes one must give it views of one root; a call
    answering one looks into the parameters its result borrows; a view
    stored into a bound list of views (`add(ws, v)`, `ws[i] = v`) must look
    into the list's root.
  * **A view of a view** (`window_of(w, 1, 2) -> Window<T>(w)`, Q3b-3) is
    positions in the first view's root: the fn takes that root alongside
    and its result is checked against it; the caller resolves the result at
    the argument view's root. Runs compose: a run of a run of an array root
    is one run of it (`compose_ranges`).
    A use of a writable field resolves against the root
    (`w.deque.items[slot]` is `__vr0_.items[slot]`), and so does a handle a
    locator over the view answers (`get(w, i)`'s path is in the view; the
    caller's handle resolves through the view to its root, `q.items[__h1__]`).
  * **A fn answering a view answers positions in the parameter its result's
    root names** (`-> Window<T>(d)`, the fn's one `borrows` entry); the
    literal's writable field values are handles into that root, less the
    field's own shape (`(__h1__.0, __h1__.1)` is written `__h1__`; the whole
    of an array root is `(0usize, xs.len())`). At the call, the view's root
    is the argument at that parameter: `let back = window(q, 0, 3)` binds
    `back` to `q`, and `fill_with(back, 10)` is
    `crate::fill_with(&mut back, 10i32, &mut q)`.
  * **Destructuring** binds each writable field as a handle into the root
    (`let { left, right } = split_at(xs, at)`: `left` is
    `xs[__d.left.0..__d.left.1]`), so two handles at one call split as any
    two do: `salvo_pair_mut` / `salvo_split_ranges`, which check the two
    positions and trap on overlap. Two handles answered through two views of
    one root compare at the root.
  * `b is Disjoint(a)` over views whose type declares its `disjoint` calls
    that fn directly (`crate::disjoint(&left, &right, &q, &q)`), so each
    view's root comes alongside; std's identity test takes the views as
    plain values.
  * **A fn value taking a view takes its root alongside** (Q3b-4,
    2026-11-17), as locator closures take their anchor ([rs-loc] "Fn
    values"): a fn type gains one `&mut` root per view parameter (or list
    or optional of views) after its declared ones, `&mut` always since a
    fn value may write through any view it is given (so a view handed to a
    fn value's call counts as written in `compute_view_writes`):
    `f: &mut dyn FnMut(&crate::Window<crate::Cell>, &mut crate::Deque<crate::Cell>)`,
    called `f(w, &mut *__vr0_)`. A lambda binds the root to a fresh
    parameter (`&mut |mut v, __lvr1__| { crate::fill(v, 7i32, &mut *__lvr1__) }`),
    a named fn is forwarded with it (`|__a0_: &…, __vr0_: &mut …| crate::fill3(__a0_, &mut *__vr0_)`),
    and an adapter passes it through; a generic callee's slot is read at
    the call's instantiation. A lambda argument that reaches a root the
    same call lends alongside `&mut` (the root, a view or a handle into
    it) is refused, since the root would be borrowed twice
    (`check_root_captures`). Since R4 (2026-11-18) the checker refuses it
    first beside a view that can write the root (`proj-independent:shared`:
    a writable view takes its root mutably), so the Rust refusal is a
    defensive one there.
  * **A fn value answering a view** answers positions in the one parameter
    its result looks into (the one its contract lends, or its one borrowed
    parameter; `fn_ty_view_result_param`): the call's view looks into the
    argument there (`let w = mk(d)` binds `w` to `d`), and a lambda's
    result is checked to look into that parameter, whole. **Over several
    roots** (J7) each root slot looks into the parameter the fn type's
    result names for it (`(a: Mut Array<Int>, b: Mut Array<Int>) ->
    Pair<Int, Int>(a, b)`, [fn-type-roots]; `fn_ty_view_result_params`),
    as `ret_roots` reads a declared fn's: `let p = mk(ys, xs)` binds `p`'s
    slots to `ys` and `xs`, and a view carrying its path carries one
    `crate::seq::Root` per slot (`__root0_`, `__root1_`;
    `fn_ty_root_pairs`), read off the value where it is called. A slot
    naming no borrowed parameter, or one holding a view, is still refused.
    A lambda answering a view carrying its path is refused (its result
    must look into its parameters whole), over one root or several.
  * **A fn type answering a struct holding projections over several
    borrowed parameters** is higher-ranked (Q3b-4): one lifetime ties every
    borrowed parameter and the result,
    `&mut dyn for<'__l> FnMut(&'__l Vec<crate::Num>, &'__l Vec<crate::Num>) -> crate::Pair<'__l, crate::Num, crate::Num>`
    (it was refused, since `dyn FnMut(&A, &B) -> S<'_>` names no lifetime).
  * **A join answering a view** (a pick with a default out of a list of
    views, `get(ws, 0) ?: unreachable!()`; Q3b-4) looks into the root every
    path that answers looks into, through the join's own bindings; a path
    that never answers adds none. **A list or optional of views held in a
    struct's field** (`struct Bag<T>(d) { ws: List<Window<T>(d)> }`) makes
    the struct a view of the same root, as a held view does; a `for` over
    the field binds each element there.
  * (A view stored into, or written over an element of, a container of
    views over another root is refused by the checker since C2's third
    part, `proj-type:root-mismatch` [proj-type], on every backend.)
  * **Refused** (`rs-view:unsupported`, each naming what it is): a view
    whose writable fields (or held views) over one root slot differ in
    type, whose writable field looks into several slots, which has a slot
    no writable field looks into, whose
    writable field's type is a type parameter, or which also holds a
    read-only projection; a view whose root is not known where it is used
    (computed by anything but a call answering it, a literal, a list or
    optional made of views, a join of those, a field read, a `for` or a
    narrowing), a view reassigned, a view over one root answered over
    more than one parameter (by a fn or a fn value), a list of views (or a
    literal) over two roots, a view returned that does not look into the places its
    result's roots name (each parameter whole, or a place below a
    parameter not of the root's type; a literal over the result's
    parameters the other way round is the checker's
    `fn-syntax:return-mismatch` since WP-F's slice F2a), a view carrying its path (its fn's
    returns take no one path of fields) given to a call where it is
    answered, or held in a list or optional, before it is bound, a fn
    carrying its path taken as a fn value whose type reaches the root
    another way (a generic fn's pair numbers its ways without a field of a
    type parameter that the instantiated pair counts), a carried path of
    more than 8 positions, a
    view given to a parameter anchored in its root whose roots are not
    known there (or that is computed in the call and needs a path), a view
    anchored in a parameter of a type parameter's type that holds its
    root, a view over several roots
    answered by a fn value whose type's result names no borrowed
    parameter (none a view) for each root slot, a view of a view over several roots (which of them it
    looks into is not known), two roots of one view given one root and
    written, and a lambda reaching a
    root its call lends alongside `&mut`. Kotlin runs all of them as
    object identities. Two views of one root at one call where either can
    write it are the checker's since 2026-11-18 (`proj-independent:two-views`,
    [proj-independent]) unless anchored together, and anchored views take
    the root once (`crate::swap_in(&mut xs, &a, &b)`), so `view_root_arg`'s
    refusal of them stays only as a defensive one.
  * **A view's writable field at a call** (`both(s.left, s.right)`, R4) is
    a handle into the view's root, as a destructured half is: two of them
    split as two handles do (`salvo_split_ranges`).
* [rs-pos-list] **A list-of-places parameter rooted in another parameter
  takes no hidden root** (WP-X): `count(squad: List<Mut Player>, hurt: Mut
  List<Mut Player in squad>)` resolves `hurt`'s positions in `squad`
  itself, and a call passes `squad` once (`count(&mut squad, &mut hurt)`;
  it passed `&mut squad` twice, rustc's E0499; `rooted::pos_list_param_root`).
* [rs-pos-list] **A list of writable projections is a list of positions**
  (P4b, 2026-11-17, [proj-type-arg]): `List<Mut X in xs>` renders
  `Vec<usize>`, the indices of the elements in the list root `xs`, never
  `Vec<&mut X>` (which no second use of `xs` could coexist with). A local
  bound from a call answering one (std's `filter` over a `List<Mut T>`,
  whose host `filter_positions` answers the indices) remembers the handle
  of the call's root argument, and a `for` over it binds each element as a
  handle into that root: `for p in hurt { p.hp = 10 }` is `for __pi in
  0..hurt.len() { squad[hurt[__pi]].hp = 10; }`. What the backend does not
  render yet is refused (`rs-pos-list:unsupported`): a list of positions
  built in Salvo (`let out: Mut List<Mut X in xs> = Mut List()`), bound
  from anything but such a call, or used other than as a `for`'s subject
  or `size`'s argument (P5a, 2026-11-17; passing the list to a fn is built
  since Q3b-1, `enumerate(hurt)` and `contains(hurt, p)` since Q3b-4,
  [rs-canbe-proj]). An element the `for` binds is a handle, and may be passed on.
  `get(hurt, i)` (P5c-2b) is the position the list holds at `i`, a handle
  into the root: `let __h1__: usize =
  crate::std_core_list::get_platform_(&hurt, i).map(|__k_|
  hurt[__k_]).expect(…)`, then `squad[__h1__].hp = 20`.
  * **A locator over a list of positions is read off its signature**, never
    its name (WP-M2, 2026-11-24; `ModuleEmitter::locator`,
    `paths::answers_own_element`). A `Placed` locator whose variable only
    its anchor mentions answers the stored position itself
    (`crate::std_core_list::last::<_, crate::seq::Stored>(&hurt)`; std's
    `first`, `last` and the proven `get` are such locators). Any other
    locator whose anchor is an unslotted `List<T>`, whose result is a place
    of that `T` in it (`(T in list)?`, one index into the list), and whose
    other parameters do not mention `T` answers an index into the positions,
    mapped to the position stored there (`.map(|__k_| hurt[__k_])`, or
    `hurt[…]` when total): std's platform `get` is the one that reaches it,
    a Salvo-bodied locator of that shape being `Placed`. Anything else over
    positions is refused (`rs-pos-list:unsupported`): a slotted anchor
    (`List<T in ?root>`, emit data `platform/missing_host.sv`), or a
    callback over `T`, which would be handed the position for the element
    (`types/free_callbacks.sv`).
  * Since R8 (2026-11-18) `get(hurt, i)`, `size(hurt)` and the `Idx` form
    are std's platform `get`, `size` and `get_at` at `T = Mut
    Player in squad` [platform-proj]: the backend never calls the host's `get` over
    positions; `size` is rendered as any call
    (`crate::std_core_list::size_platform_(&hurt)`: the list of positions is
    as long as the list of places).
    `i is Idx(hurt)` passes the positions as they are (`Idx`'s `qualifies`
    only measures its container: `Idx__Int_qualifies_(i, &hurt, &mut |c|
    (c.len() as i32))`).
  * **Passed on** (Q3b-1, 2026-11-17): a list of positions travels with its
    root. A parameter that is a list of places in the caller's root (`ps:
    List<Mut Player in _>`, [proj-type-arg-param]) takes that root as a
    hidden parameter after the declared ones and the view roots, lent
    `&mut`, and resolves each element against it
    (`ModuleEmitter::bind_pos_list_params`):
    `pub fn heal_all(ps: &mut Vec<usize>, __pr0_: &mut Vec<crate::main::Player>)`,
    `for p in ps { p.hp = 10 }` is `__pr0_[ps[__pi1__]].hp = 10i32`, and
    the call is `crate::main::heal_all(&mut hurt, &mut *squad)`. Given to a
    fn over a slotted `List<T in ?root>`, the list passes as its positions and its
    root [rs-canbe-proj]. A list answered by such a call over a list of
    positions (`filter(hurt, keep)`) is rooted where the argument's
    positions are (`pos_list_let`). A list of positions read anywhere else,
    or passed to a parameter that takes no root, is refused
    (`rs-pos-list:unsupported`), but for a `List<T>` or `List<Mut T>`
    parameter of a type variable no slot is written over (since WP-J5a:
    the list passes as it is, `T` is the position, and the callbacks over
    `T` capture the root at the call, [rs-generic-proj]); a list built in Salvo outside a `canbe
    proj` body (`let out: Mut List<Mut X in xs> = Mut List()`) still is. A struct
    with a field holding a list of positions (`items: Mut List<Mut
    Player in e>`) is refused at the struct (`ModuleEmitter::struct_decl`, WP-C4,
    2026-11-23): it would need its root beside it, which no struct carries
    yet, and rendered as `Vec<usize>` its lifetime went unused (E0392); a
    lambda parameter of that type, given a list, is refused at the call. A rooted fn given a list of positions and a callback that answers a
    projection of its element (`map(hurt, (p) -> p)`) is refused too
    (`rs-pos-list:unsupported`, WP-C2's second part, 2026-11-21): the
    rebinding closure would hand back a borrow it cannot name a lifetime
    for, which rustc refused ("lifetime may not live long enough") once
    slots reached the checker's types; a callback answering an owned value
    (`(p) -> copy(p.name)`) is rendered. When WP-S writes std's `map`
    without its slot, the call becomes a call-site callback over the
    position [rs-generic-proj], as a user-written unslotted `lmap(hurt,
    (p) -> p)` already is.
  * **To a platform function** (WP-I, [rs-host-abi]): as to a Salvo fn
    of its signature, unslotted with call-site callbacks, slotted with the
    group's root alongside.
  * **Answered by a call** inside another call (`sort(filter(squad, …))`): the
    inner call's positions are rooted where its own argument's are
    (`ModuleEmitter::call_pos_root`, recursive; `temp_pos_list` registers
    them for the outer call), so the outer call passes them on as it would a
    local list of positions.
  * The positions are indices into a list of the element: the root's type
    is `Vec<E>` (`rooted::pos_list_root`), and the runtime implements the
    position traits for `usize` into any `Vec<E>` once
    (`impl<E> crate::seq::Path<Vec<E>, E> for usize`), so `proj_impls` no
    longer emits those pairs.
* [rs-host-abi] **A platform fn gets the Rust ABI a Salvo fn of its
  signature gets, and its host is trusted** (WP-I, user 2026-11-21,
  [platform-proj]; it replaced P6's call-site wrapping of host callbacks,
  `host_positions`/`wrap_host_callbacks`, and `rs-pos-list:host`,
  `rs-generic-proj:host`). A call of one is rendered by the rules a call of
  a Salvo fn is (`ModuleEmitter::call`'s `FnRef::Decl` arm makes no
  exception but for intrinsics, which are lowered in place), and its
  wrapper (`name_platform_`) is declared as the Salvo fn would be and hands
  every parameter, the hidden ones after the declared ones, to the host
  (`platform_fn_body`):
  * **Unslotted** (std's, since WP-S, and most): a variable bound to
    places is the position over a list of positions (`T = usize`), the
    borrow over read-only places, and each callback over it is built at
    the call over the caller's root [rs-generic-proj]. So the host's
    signature is what it would be over owned values: `pub fn
    heaviest<'i, T: Clone + crate::lent::Lent + 'i>(xs: &Vec<T>, weight: &'i mut
    dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> Option<T>` (the callback
    over the element takes its lent form [rs-lent]). A bare `T` (or `T?`) result over positions is one of them:
    the caller binds it as a handle into their root (`let __h3__:
    Option<usize> = crate::heaviest_platform_(&hurt, &mut |f| …)`, then
    `squad[__h5__]`; `ModuleEmitter::answers_free_position`, the `locator`
    arm it opens, `FreePlan::ret_pos`), which Salvo fns get too
    (`remove_first(hurt)`).
  * **Slotted** (`List<T in ?root>`): rooted as a Salvo fn is
    [rs-canbe-proj], the group's root last, `T: Proj<R, E>` (`ProjMut` and
    `&mut R` with a writing callback) and the callbacks over the element
    `E`: `pub fn tally_by<T: Clone + crate::seq::Proj<R, E>, R: ?Sized, E:
    ?Sized>(xs: &Vec<T>, weight: &mut dyn FnMut(&E) -> i32, root: &R) ->
    i32`. A group whose writing callback stands beside another takes no
    root, so a list of positions given to it is `rs-pos-list:unsupported`,
    as for a Salvo fn.
  * **Bounds**: a type parameter is bound as a Salvo fn's is (`Clone`, none
    for `canbe linear`: linearity is erased in Rust, so a program's `canbe
    linear` host `T` may be bound to a borrow and is handed one), except
    std's runtime's (`std/runtime`'s `erase`, `Slot<T>`, held across
    threads), `Send + 'static` (`Shared::host_static`, user decision 5.i,
    2026-11-24, WP-I2). A borrow bound to one of those cannot cross:
    `rs-host-abi:static` (Kotlin runs it), reachable only from std, since
    `std/runtime` is std's own [mod-std-internal]. A host that erases its
    `T` (`Box<dyn Any>`) is therefore std's runtime's alone.
  * **Locators** answer what the backend answers for a Salvo locator of
    their signature (`platform_loc_body` hands the host's answer on): over a
    list of a concrete element, the index (`Option<usize>`); over a
    `List<T>` or `Deque<T>`, the `Placed` place (`T::place_in(xs, i)`,
    `Placed<M>` [rs-place]), which over a list of places is the stored
    position; into a struct, its path, the tuple of the dynamic steps or,
    where there are several ways, the generated enum, one variant per way
    named after the field path (`__Proj_Team__Fighter_::Captain`,
    `Bench(usize)`; `paths::variant_name`, every way present since a host
    has no body); into a `Map` or a `SortedMap`, the entry's slot (`usize`,
    the value read `map[slot]` through the host type's `Index<usize>`, the
    key, read-only, `map.slot_key(slot)`: [rs-path]'s `Slot` and `Key`
    steps). std's locators follow the same rule (user decision 5.ii (b),
    2026-11-24, WP-I2; their hosts are hand-written in
    `lib/platform/std/core/{list,deque,map,sorted}.rs`): a list's and a
    deque's `get` answer `Option<T::Place<usize>>` and `get_at`
    `T::Place<usize>`; the map's `get` and the sorted map's answer
    `Option<usize>`, `get_present` `usize`; the walks' `key_at`/`value_at`
    the slot of the key and of the value. A read-only projection of a value
    that is no type variable (`-> Str in b`, std's `substr`) is a
    borrow.
  * **Handle parameters** (`a: Mut Fighter in t` [proj-anchor]) are
    handed to the host as a Salvo fn takes them, the path in their
    container under the parameter's own name: the index into a list, the
    generated path enum into a struct (`a: crate::__Proj_Team__Fighter_`).
  * **Refused**: a projection of a concrete type inside a parameter's type
    (`xs: List<Player in ?r>`), in a platform fn or a member of an
    effect a platform handler serves, `rs-host-abi:concrete-element` at the
    declaration: over an owned list it would be borrows and over places
    positions, two ABIs for one host fn (the generic rendering, `T:
    Proj<R, Player>`, is left for after the roots-in-types build; Kotlin
    runs it).
  * **The stub writer** (`skeleton.rs`) copies the wrapper's signature, so
    a stub has this ABI; the hidden root is named after its slot (`root`,
    `team`), its type `R` and the element `E` (numbered with several
    groups), a `Placed` marker `M`, and a locator answering a path enum
    says its ways in a comment. `salvo platform generate` never overwrites
    a host file; std's host files are written by hand.
  * **Platform-handler members** follow the same rules; on Rust no member
    signature changes (a generic member is refused for every handler, and
    a list of positions given to a member is `rs-pos-list:unsupported`).
  * Kotlin is unchanged: the element is the reference and no root crosses.
* [rs-iter-place] **A walk whose places are written steps through positions
  in its source** (explicit-roots run, P4, 2026-11-21; before it, from P5,
  every such write was `rs-iter-place:unsupported`). std's iterator structs
  declare a root (`ListIter<T>(l)`) and their `next` answers a projection
  into it, which the checker makes a place when the element type carries
  `Mut` ([iter-yield-proj]). On Rust the struct holds `&'s Vec<T>` and
  `next` answers `&'s T`, so a walk is read through its borrow; where the
  elements are written, the walk is over positions instead, the root kept
  outside (`ModuleEmitter::positioned_walks`, `positioned_let`,
  `ir_emit/rooted.rs`):
  * **Its step is read off the IR, not a name** [iter-hands-out]: a walk's
    step is a fn answering an optional `T?` (`bundle::is_step_result`) whose
    `FnDecl::hands_out_places` is its one written parameter, of a type
    generic in what it walks (`ListIter<T>`, `Filtering<It, T>`), past an
    effect pack that does not mention what it walks
    (`rooted::steps_positions`), so it steps a walk of positions as it
    steps one of elements: std's `next`s, and a step of the
    program's own over a list's walk (`skip_one(p: Mut
    ListIter<T in ?root>(?l)) -> (T in ?root & ?l)?`, or `here`, which
    answers the element at the position without advancing it), called as
    it is (`crate::skip_one(&mut it)`) [iter-option]. A step at one element
    type (`ListIter<Mut Player>`) is not handed positions: its walk keeps
    the borrow. A place answered by any fn handing out places
    whose walk is not held as positions is read through the walk's borrow
    (`iter_places`), a write through it refused, whatever the fn is called.
    **An effect member's step** (`Member::hands_out_places`, D4,
    2026-11-26) is called through its handler, which steps a walk of
    elements: a member is never handed positions (a member generic in what
    it walks is not dispatched at all on Rust), so what it hands out is
    read through the walk's borrow and a write through it is
    `rs-iter-place:unsupported`; the Kotlin backend runs it.
  * **Its walk is read off its maker's signature, not a name** (WP-M,
    2026-11-24; `ModuleEmitter::walk_maker`): a fn of one lent parameter, a
    list of a type parameter's elements (`list: List<T in ?root>`),
    answering a struct of one root, that list, over the same type parameter
    (`-> Mut ListIter<T in ?root>(list)`), whose fields either view the
    list (`items: List<T> in l`: with `T` opaque, the list itself) or are
    scalars (`at: Int`). Generic in what it walks, it walks positions as it
    walks elements: a walk of the program's own of that shape
    (`walk<T>(list: List<T in ?root>) -> Mut Walk<T in ?root>(list)`). The parameter is lent read-only, the view fields are read-only
    (a borrow on Rust), and the fn is rooted over its list's elements
    [rs-canbe-proj], so its call is `walk::<_, (), _>(&squad, &())`. **The
    unslotted maker** (WP-S2r, 2026-11-24) is recognised by the same rule:
    `iter<T>(list: List<T>) -> Mut ListIter<T>(list)`, no slot over `T` and
    no hidden root, called with the list alone, `uiter(&squad)` and
    `uiter::<usize>(&hurt)` over a list of positions ([rs-generic-proj]: its
    `T` is what the caller holds, the positions included). std's `iter`,
    `reversed`, `enumerate` and `enumerate_rev` are written so since WP-S2.
  * **A bound walk** (a `for`'s pass or a `let`) of such a maker's call over
    writable places, read only as a step's argument, whose steps are only
    tested and narrowed and whose elements are only read through, passed to
    calls, bound to other names and, somewhere, written (a field assigned,
    or lent to a `Mut` parameter), is held as positions; a walk of a list
    of positions [rs-pos-list] is held as positions even when only read (a
    borrow of that list would read positions). **Nothing is copied** (the
    user, 2026-11-20: no O(n) copy):
    * **Over a list it owns the elements of**, the walk is made over the
      list and held **detached** from it (`ModuleEmitter::walk_source`,
      `rooted::Detach`): its view fields point at an empty list of the
      element type bound first (`crate::seq::nil_of`, no allocation), its
      scalars kept, and each index on the way to the list evaluated once,
      there (`let __wi1__ = crate::index::SalvoIx(…);`), since every step
      and element resolves the list again: `let __nil1__ = crate::seq::nil_of(&squad); let mut
      __pass__1_ = { let __w_ = crate::std_core_list::iter::<crate::Player,
      (), _>(&squad, &()); crate::std_core_list::ListIter { items:
      &__nil1__, at: __w_.at } };`. Each step makes the struct again over
      the list for that step only, steps it, writes its scalars back, and
      answers the position of the borrow the step answered
      (`crate::seq::index_in`, from the two addresses; no element is read):
      `let mut __step__2_ = { let mut __w_ = crate::std_core_list::ListIter
      { items: &squad, at: __pass__1_.at }; let __s_ =
      crate::std_core_list::next__ListIter_(&mut __w_); __pass__1_.at =
      __w_.at; match __s_ { U1(__e_) => U1(crate::seq::index_in(&squad,
      __e_)), U2(__f_) => U2(__f_) } };` (`ModuleEmitter::step_through`).
      The step is whichever the walk is stepped by, std's or the program's
      own, so how it moves through the list stays its own. A step answering
      anything but a projection over a detached walk is
      `rs-iter-place:unsupported`.
    * **Over a list of positions** the walk is made over that list as it
      is, at `T = usize` (`iter::<usize, (), _>(&hurt, &())`, rooted where
      its positions are), and each step copies the position it answers out
      (`U1(__e_) => U1(*__e_)`); a step answering a view holding positions
      (`enumerate`'s `Enumerated { index, elem }`) is answered as it is, and
      the narrowed pair is bound as a view whose `elem` resolves at the
      root (`squad[(*e.elem)].hp`; another name for it too), so its fields
      are read through it; passed whole the pair would hand a position
      where an element is meant, and the walk is not held as positions
      (then refused as a list of positions held inside a value,
      `rs-canbe-proj:unsupported`).
    * **One element shape**: every step of a walk of positions answers a
      position by value, and the narrowed element is a handle into the root
      at it: `squad[__emitted__3_].hp = 3i32`. The checker refuses a shape
      change of the list while the walk lives ([fate-poison]), so the
      positions stay valid.
  * **A walk handed to an unslotted consumer** (WP-S2r, 2026-11-24): a
    `?Next` consumer with no slot over its element (`map<It, T, U>(it: Mut
    It, f: (T) -> U, ?Next<It, T>)`) binds `T` to what the walk hands out,
    and its generic body never resolves it, so the walk's elements are
    held as the walk holds them and everything over them is built at the
    call ([rs-generic-proj], `ModuleEmitter::free_plan`, `fill_walk`):
    * **a walk of a list of positions** (`uiter(hurt)`, or a bound walk of
      one held as positions) is made over the positions (`uiter::<usize>(&hurt)`),
      `T` is the position (`usize`, its root the positions' root), each
      `?Next` fill steps the walk and copies the position out (`&mut
      |__p0_, __p1_| { let __s_ = crate::next(&mut (*__p1_)); match __s_ {
      U1(__e_) => U1(*__e_), U2(__f_) => U2(__f_) } }`), the walk's own type
      argument is left to rustc (`_`), and each callback over `T` is built
      at the call over the position, capturing the root (`each(uiter(hurt),
      (p) -> { p.hp = 1 })` writes `squad`: the walk borrows `hurt`, the
      callback `squad`). A result that is a list of `T` is the positions,
      in the root the binding names;
    * **a walk of a list of its own elements** (`uiter(squad)`) is held as a
      borrow of the list, and `T` is the borrow of each element (`&Player`),
      as for any free variable held as a borrow. A callback writing through
      `T` is refused (`rs-generic-proj:shape`, and the walk's
      `rs-iter-place:unsupported`): the walk and the callback would both
      reach the list, one writing, which is the sharing a slot over `T`
      says (design §5.4 rule 2: std's `each_mut` keeps `?e`);
    * **a walk of positions whose root is not known at the call** (a
      temporary, as `ufirst(uiter(hurt)) ?: …` makes) is
      `rs-generic-proj:shape`.
  * **A walk handed to a bundled fn whose callback writes its elements**
    (std's `each_mut(iter(squad), f)`; `ModuleEmitter::walk_call`), and
    **an adaptor over such a walk** (`for p in filtering(iter(squad), keep)
    { p.hp = 10 }`, `taking`, chains of them, `each_mut(filtering(…), f)`;
    P4b, 2026-11-21), are over positions too, with the root as the call's
    bundle [rs-root-bundle]: each callback over the elements is bound
    first, typed over the element, and handed on inside a closure that
    resolves each position in the bundle it is handed (`resolve_ref` for
    `(x: T)`, `resolve` for `(x: Mut T)`); each `?Next` fill becomes a
    closure over the positions' iterator, handing the bundle on to a
    bundled `next`; the root is passed once, last, `&squad` or `&mut
    squad` as the callee lends its bundle; the type arguments are left to
    rustc:
    `let __wcb2__: &mut dyn FnMut(&(), &mut crate::Player) = &mut |…| …;
    let __wv_ = crate::std_core_seq::each_mut(&(), &mut { let __w_ = crate::std_core_list::iter::<_, (), _>(&squad, &()); … },
    &mut |__f0_, __x0_, __b_| __wcb2__(__f0_, crate::seq::Path::resolve(&*__x0_, &mut *__b_)),
    &mut |__p0_, __p1_, __b_| { let mut __w_ = crate::std_core_list::ListIter { items: &*__b_, at: (*__p1_).at }; … }, &mut squad); __wv_`
    (a fill stepping a detached walk makes it again over the bundle, which
    is the walked list, as a bound step does over the list).
    A stored callback (an adaptor's `keep`) is moved into its wrapper,
    `move |__f0_, __x0_, __b_| __wcb2__(__f0_, crate::seq::Path::resolve_ref(&*__x0_, &*__b_))`;
    a bound adaptor's steps are `next__Filtering_(&(), &mut __pass__1_,
    &squad)`, and its element a handle (`squad[__emitted__3_].hp`). Since
    no callback holds the root, several callbacks over the elements and an
    adaptor's own `keep` beside the caller's writes need nothing more. A
    walk bound first (`let it = iter(squad); each_mut(it, f)`) is handed on
    as it is. The call is a statement of its own inside its block (`let
    __wv_ = …; __wv_`), so an adaptor temporary is dropped before the
    positions it borrows. A shape the wrapper cannot render is
    `rs-iter-place:call`, naming why: a kept (runtime) or `once` callback,
    a callback answering an element, the walk or an element in another
    parameter, a second walk of writable places, a step that is no walk's
    step (above), a callback reading the walked list itself, or a
    result holding them other than an adaptor. An adaptor answering values
    of its own (`mapping`) is no positioned adaptor: its walk keeps its
    borrow. The pass of a `for` over an adaptor is dropped as the loop
    ends (`std::mem::drop(__pass__1_);`): the adaptor's stored callbacks have drop
    glue, which would otherwise hold a borrowed walk to the end of the
    scope. For the same reason a bound adaptor nothing in the fn names
    again (`let f2 = filtering(iter(squad), …)`, unused) is dropped right
    after its `let` (WP-X; rustc's E0502 at a later write to `squad`
    before; `FnState::named`).
  * **Not built** (still `rs-iter-place:unsupported`, Kotlin runs them): a
    walk used any other way than above (given to an adaptor after being
    bound, returned, captured) keeps its borrow, and a write through it is
    refused. A read-only adaptor walk reads the source's `&T`, and a
    closure forwarding an adaptor's `next` leaves the borrows its parameter
    type holds as type arguments to inference (`&mut Filtering<ListIter<'_,
    String>, _, (), ()>`, `infer_nested_borrows`).
* [rs-slot-root] **A list of projections of a concrete type is a list of
  borrows** (`xs: List<Fighter in ?r>` is `&Vec<&Fighter>`): a list
  `filter` answered over a read-only list is one, an owned list is not, so
  a call giving one an owned list is refused (`rs-slot-root:concrete-element`,
  WP-X; rustc's E0308 before), a Copy element (`List<Int in ?r>`, held
  by value) excepted. The Kotlin backend runs it. Rendering it (`T:
  Proj<R, Fighter>`, the user's answer for hosts) is not built.
* [rs-slot-root] **A fn takes one hidden root per slot group** (WP-J3,
  2026-11-23; COMPLETED.md's "Design record: Rust rendering of roots in
  types" §1; `ir_emit/slots.rs` `slot_groups`,
  `ir_emit/bundle.rs` `hidden_roots`). Slots that lie within one another (a
  chain `T in ?root & ?l`, a struct's root over its type arguments
  `ListIter<T in ?root>(?l)`, a step over a rooted variable `It(?i)`
  answering `(T in ?e)?`) are one group. A group takes a
  parameter `__r{k}_: &__R{k}_` (`&mut` when a fn type of the signature
  writes through it) only when values under it reach the body held: as a
  list's elements whose callbacks can be rebound ([rs-canbe-proj], one
  group per list variable), or as an iterator's emissions. A slot at a
  top-level lent parameter takes none: its value is a borrow, or the
  position itself (below). A concrete slot whose values are positions keeps
  the root it had before groups ([rs-pos-list]'s `__pr{i}_`, [rs-view]'s
  `__vr{k}_`). **A struct handing its declared roots** (one no field holds
  as data, named only in its fn-typed fields' types or as an `It(i)`'s own
  roots [proj-struct-rooted-field]; `ir_emit/slots.rs` `handed_roots`)
  with a fn field over its type parameters takes one root group, its roots
  lying within one another through the step: `Filtering<It, T, E, __R0_>`,
  each fn field taking `&__R0_` last, and every fn taking or answering one
  takes `__R0_`/`__r0_` (`next__Filtering_<It, T, E, __R0_>(e_: &E, t: &mut
  Filtering<It, T, E, __R0_>, __r0_: &__R0_)`), handing it to the field
  calls. A type variable right under a handed root (`Filtering`'s `T` under
  `e`, in its fields' `T in e`) stands for the elements'
  representation, as one under a fn's own slot does: `T in e` and a
  member's `T in ?e` are the variable, a result projecting only into
  handed roots borrows no parameter (`FnDecl::borrows` cleared), a struct
  type whose handed root is bound to places spells its type argument as
  the projection the root binds (`Filtering<ListIter<…>(hurt), Mut
  Player>(hurt, squad)` is `Filtering<_, usize, (), Vec<Player>>`; a
  rootless instance, a temporary's walk, as a projection of no root), and
  the predicates of [rs-generic-proj] count it as slotted
  (`Slotted::handed_vars`, `ModuleEmitter::slot_over_var`). `Mapping`'s
  `U` under its own root `u` (WP-S5) is one too: a call putting `u` in the
  elements' root (the identity mapping, `Mapping<…, Mut Player, Mut
  Player>(squad, squad, squad)`, `answers_source_places`) with a lambda
  answering its plain parameter (`answers_its_element`) hands `mapping` a
  closure answering the position it is handed (`move |__f0_, __x0_:
  &usize, __b_| *__x0_`), the lambda reading and doing nothing; another
  answer in that root, or a root reached through a path, is
  `rs-iter-place:call`; a call putting the handed roots in different
  places (a mapping answering places of another list) hands them as one
  bundle of several roots ([rs-root-bundle], "Several roots in it"). A struct with
  a fn-typed field over a declared root that it also holds as data renders
  as a borrowing struct (`Gate<'s_, T>`). In a fn with
  one group that takes a parameter, every fn type mentioning a type
  variable of the fn takes the group's root last (`&mut` when any of them
  writes through one), as the bundle did; in a fn with several such groups,
  a fn type takes the root of each of them whose variables it mentions
  (`two<I, J, T, U>`: `f: &mut dyn FnMut(&mut T, &mut __R0_)`, the `I` step
  `… &__R0_`, the `J` step `… &__R1_`). The body hands a root on at every
  call of a fn type taking it. The caller passes, per
  group, the root its positions are in, or `()` when the values under it
  hold no positions; the closures it writes for the callee take the root as
  `__b_`.
  * Refused at the call: `rs-slot-root:two-roots`, one group whose
    positions are in two roots (`heal_both(hurt, tired, g)`, two lists of
    one rooted variable filtered from `squad` and `team`: resolving both in
    one root would write the wrong element); `rs-slot-root:shared`, two
    groups handed one root, one of them `&mut` (`zip_heal(hurt, fine, f)`
    with both lists filtered from `squad`, which rustc would refuse as two
    borrows); `rs-root-bundle:unsupported`, a call of a fn with several
    groups that take a root (a walk of places included, unless already
    `rs-iter-place:call`), and a call of a bundled fn from such a fn's
    body, since the closures a call builds take one root.
  * **A slot over a variable at a top-level lent parameter takes no root**
    (`ir_emit/slots.rs` `top_slots`, `top_rep`, `top_slot_args`; the Rust
    rendering record §2.3): a slot written right over the variable, every occurrence of which
    outside fn types is a lent parameter's or the result's top (`a: T in ?r`, `(T in ?r)?`, `-> T in ?r`), in a fn no list or iterator group
    of which holds the variable. Bound to a projection, the variable is the
    **borrow** `&X` when every occurrence is read-only: a projection argument
    at the slot or at a bare `d: T` is lent as the borrow (its lent form,
    [rs-lent]: `Ref<'_, &X>` is `&X`), an owned one borrowed, callbacks take
    `&X`, the type argument is spelled `&X` (`pick::<&crate::Player>(a, b,
    c)`, `hp_or::<&crate::Player>(…, &crate::Player { … }, …)`). It is the **position** when one is
    writable (a `Mut` the signature writes over it, a callback writing
    through it, or the result written through at the call): each argument
    at the slot is passed as the position of the handle it is, all in one
    container (`__h3__`, the position's lent form, by value), the type argument spelled
    as its path type (`ModuleEmitter::type_arg`: `pick::<usize>`; no other
    `ref` type argument changes), and the `let` naming the result binds a
    handle into that container (`let __h5__: usize = pick::<usize>(…);`
    then `squad[__h5__].hp = 9`). Nothing a body answers at such a slot is
    owned (the checker refuses an owned value there, [proj-mixed]), so the
    variable's representation is the value handed back. Refused:
    `rs-slot-root:element`, a bare `T` beside a position, or consumed,
    answered or held (`hp_take(…)` with `=> !d`), or a union of the slot
    and the bare variable (`-> T in ?s | T`, in the result or a fn type's,
    WP-X2: the variable held as the projection would make the owned arm a
    borrow too, rustc's E0308); `rs-slot-root:position`,
    a written slot whose argument is not held as a position (an element
    taken with `?:` and a default that is not an element, a union), or
    whose result no `let` binds; one taken with `get` and `is`, or with
    `?:` and an escape [rs-pick-handle], is a position. A fn
    value over a written slot's `T` is a call-site callback over the
    position, built as for a free variable [rs-generic-proj]
    (`set_hp::<usize>(&mut { __h2__ }, &mut |x| { let mut x: usize = *x;
    squad[x].hp = 66i32; })`), a callee answering the slot's projection
    included (`h3::<usize>(&__h1__, &mut |p| -> usize { let mut p: usize =
    *p; p })`); over a read-only one, the fn value takes the borrow
    (`h3::<&crate::Player>(&x, &mut |p| -> &crate::Player { … })`).
    Bound to owned temporaries (`?r := None`), the variable is the owned
    type, as any generic call.
* [rs-root-bundle] **A generic fn over an iterator, and a struct handing
  its roots, take them as one root** (explicit-roots run, P4b, 2026-11-21;
  reduced by WP-S3, 2026-11-24, when std's adaptors declared their roots;
  `ir_emit/bundle.rs`). *The bundle is a group root [rs-slot-root],
  `__R0_`/`__r0_` in a declaration and `__b_` in the closures a caller
  writes. Which structs take one is read off their declarations (a struct
  handing its roots, `bundled_struct`), no longer off their shape: a struct
  declaring no roots that keeps a step over its type parameters takes none,
  and a call keeping a fn value over a type variable bound to the caller's
  places through it is `rs-generic-proj:shape`.* A Salvo fn with a body that takes an iterator's
  step over a type parameter written with a slot (a `?Next<It, T in ?e>` or any callback answering a step's `T?`), or takes or
  answers a struct handing its roots (std's adaptors `Mapping`, `Filtering`,
  `Taking`, `TakingWhile`, `Skipping`, `SkippingWhile`), is *bundled*: it
  takes a type parameter and a value parameter for the bundle, both last:
  its group root `__R0_` and `__r0_: &__R0_` (`filter__It_Fn_<'a_, It, T,
  E, __R0_>(…, __r0_: &__R0_)`, `filtering<It, T, E, __R0_>(…, __r0_:
  &__R0_)`), `&mut` when one of its callbacks writes through a type
  parameter, `(x: Mut T)`. A struct handing its roots takes `__R0_` after
  its own type parameters (`Filtering<It, T, E, __R0_>`). Inside a bundled declaration
  every fn type mentioning one of its type parameters takes the bundle
  last (`step: Arc<dyn Fn(&E, &mut It, &__R0_) -> …>`), and every call of
  such a callback or of another bundled fn hands it on (`step(e_, &mut
  t.src, &*__r0_)`), as the effect bundle is handed on. A caller outside a
  bundle passes `&()` (`&mut ()`), and the closures it writes for the
  callee's callbacks take the bundle and drop it: `filter__It_Fn_::<…, (),
  ()>(&(), &mut it, &mut |__fx0_, __a0_, __b_| …, &mut |__fx0_, __a0_,
  __b_| next__ListIter_(&mut *__a0_), &())`. A named fn or a local given
  where the slot takes the bundle is called through a closure that drops
  it. Platform fns take it as a Salvo fn of their signature would
  [rs-host-abi], and a list-rooted fn keeps its roots one per slot
  [rs-canbe-proj].
  * **A variable under a handed struct's root the call binds no slot
    for** (2026-12-02; `Shared::handed_reps`): a fn taking such a struct
    and a value of its element (`name_of(s: Swapping<It, T, U>(?i, ?e, ?u),
    x: T)`, whose result names no slot, so the checker binds `T := Player`)
    spells the variable as the struct's argument holds it (`Swapping<…,
    Player in squad, …>`: `T = &crate::Player`), a projection argument at
    a plain bare `x: T` is lent one deeper (`&p0`), and a closure for a
    plain slot `(x: T)` takes `&&Player`, whatever its own type says, as
    the struct's fn field does.
  * **Positions in it** [rs-iter-place]: where a walk over a list's
    writable places is held as positions, the bundle is that list itself
    (`__R0_ = Vec<Player>`, passed `&squad` / `&mut squad`), one root,
    passed once however many of the callee's slots bind it (an adaptor's
    `It(?i)` and its element's `T in ?e` both bind `squad`). The
    closures the caller writes resolve the positions in the bundle they are
    handed; a step borrows the root for the step only, so the loop body
    writes it between steps. A call handed two walks of writable places
    (two roots in one bundle) is refused, `rs-iter-place:call`.
  * **No selectors**: the bundle's layout is known only where it is made,
    and only the closures made there resolve positions through it; a
    generic body hands it on without reading it. Positions stay `usize`
    (no `Pos` newtype): no generic body resolves through `Proj` over the
    bundle, so a position's impls and an owned element's never meet.
  * **Several roots in it** (U7, 2026-11-26; the user's decision D7;
    `ir_emit/bundle.rs` `TupleBundle`, `call_tuple_bundle`): a struct
    handing its fns places of different roots (`mapping(iter(squad), (q)
    -> b0)` with `b0` in `bench` is a `Mapping<…>(squad, squad, bench)`, a
    struct of the program's own declaring roots alike) is given a bundle
    that is the tuple of those roots, chosen per call: sorted by name, so
    every call over the struct's type makes the same one, each root lent
    `&` (`__R0_ = (&Vec<Player>, &Vec<Player>)`, passed `&(&bench,
    &squad)`). The declarations are unchanged: a generic fn and the
    struct's own members take `__R0_` and hand it on as any bundle; the
    closures the caller writes for the struct's fns unpack it, each root
    they read (itself, or through a position) rebound from it (`let bench
    = __b_.0;`), so no closure captures a root; a read-only projection
    they capture (`b0`) is held as its position in its root, here and in
    the closure alike (`&bench[__h3__]`). A call among the arguments of
    one making it, or inside a closure handed it, takes the same bundle
    when its own roots are among it (a mapping over a mapping widens it to
    three roots); a call of a fn that takes no bundle (`count`) spells
    the struct's type with it, its fills capturing the roots by
    reference. The closures' annotations leave the bundle to inference
    (`__b_: &_`, a struct type holding it as `_`): an annotation's elided
    lifetimes would be the closure's own. The roots are only read: a
    writable place in another root is the checker's refusal (a producer's
    callback capturing `Mut` data, a write through "one of" two roots), so
    the tuple holds shared borrows.
  * Refused (`rs-root-bundle:unsupported`): a callback or bundled fn that
    writes through the elements, called where the bundle in scope is held
    read-only; a struct handing places of several roots made where
    another bundle is in scope (inside a generic fn, or inside a callback
    handed a bundle, which as a kept closure could not hold the roots), in
    a kept closure handed no bundle, over a parameter of a fn or handler
    member whose signature names roots (the struct may cross it, where the
    caller's names would order the tuple), beside a walk of positions, writing
    through its places, or passed as a local made over other roots; all
    reported once per fn. A struct whose roots are not all locals of the
    calling fn (a fn's own slots) takes the bundle in scope, and is refused
    as before where its handed roots differ. A read-only place a closure
    captures from a list outside the tuple is captured as before (a
    copy), and so is a place held as a position for the tuple when a
    closure handed none captures it (`(&bench[__h3__]).clone()`).
* [rs-generic-proj] **A type variable no slot is written over, bound to a
  projection, a value holding one or a type with roots, is rendered, and
  refused where the callee may keep a fn value over it past the call**
  (`rs-generic-proj:shape`, which absorbed `kept-callback` in WP-Q; WP-C3 of the roots-in-types build
  2026-11-21, [proj-type-var]; narrowed by WP-J5a and J5b, the Rust
  rendering record §2.1, §3, §7; `ir_emit/generic_proj.rs`). The
  predicates read the IR only: the callee's type parameters with no slot
  over them (`ir::sig::slot_over`; an effect member's own implicits
  counted by `ir::Member.implicit_params`), bound by the call's
  `type_args`. `Shared::generic_proj_vars` finds the variables the callee
  *holds* (in a value parameter's type other than bare, in the result, or
  in an implicit's type unless a value parameter is the bare variable)
  bound to a projection or a value holding one (a `proj`/`ref` qualifier
  outside a fn type, a struct with roots or a field holding one, or a
  slotted type variable of the enclosing fn), and those it does not hold
  bound to a type with roots. std's `send` of a reply is the checker's
  [proj-send].
  * **Refused, `rs-generic-proj:shape`** (`Shared::
    keeps_fn_over_call`, at fn calls and effect members alike; a kept
    closure is `'static`, `Arc<dyn Fn + Send + Sync>` or `impl Fn + Send +
    Sync + 'static` [rs-fn-field], so it cannot hold the caller's borrow), for any
    variable no slot touches bound to a projection or a type with roots,
    held or bare, read off the signature with struct types expanded to
    their fields (fn binders such as `Set<T>(?hash, ?eq)`, implicit
    parameters and groups count as fn types; a qualifier claim's binders,
    `Sorted<T>(?cmp)`, do not): (1) a fn type mentioning the variable in
    the result, a consumed parameter or a writable one (`keeper(hurt, (q)
    -> q.hp < 2)`, `shower(hurt)` keeping its `?to_str`); (2) the result
    or a writable parameter holding any fn type while an argument bound the
    variable at a consumed parameter (`later(get(xs, 0) ?: …)`,
    `stash(…)`); (3) a fn value built at the call capturing a root
    writably beside another argument or fn value that reaches it, or
    capturing a root another argument takes writably or consumes
    (`each_with(hurt, (p) -> { p.hp = 1 }, first)`, `first` lent as
    `&squad[0]`; `walk(iter(squad), () -> { h.hp = 3 })`, the view
    borrowing `squad`). An argument *reaches* a root when its Rust value
    borrows it (a place in it, a projection whose links name it, a view or
    a type with roots naming it, a lambda mentioning it); positions hold
    no borrow, and an owned value with effects is evaluated first. A
    lambda writes a root it captures when its body assigns through the
    capture or a local bound from it (a `for` over it, an alias, a `let`),
    lends one to a writer or calls one (the IR's `mut` capture of a handle
    alone is not a write); a fn value a `let` of the caller bound, passed
    or used inside a lambda of the call, is refused beside such a binding,
    its captures unread. *What a callback captures* (N8): a wrapper
    (a fn by name, a local, an implicit fill, a computed fn value) always
    captures the root, writably when its parameter over the variable is
    `Mut T`; a lambda only when its body uses that parameter (so
    `each_with(hurt, (p) -> { let _n = 1 }, first)` renders), and through
    its by-name captures of the root or a handle into it. The call
    renders nothing more once refused. *Since [fate-held]* (WP-Q) the
    checker refuses each of clause 3's programs first
    (`proj-independent:shared`: a fn value holding a root writably by its
    type or by what its body writes, beside an argument borrowing it), N8's
    ignoring lambda included (its type names `squad` writably). A lent
    Copy scalar read through the root beside a writing callback
    (`each_with(hurt, (p) -> { p.hp = 1 }, first.hp)`, which the checker
    accepts) is copied out first (`FreePlan::copied`: `{ let __arg4__ =
    squad[__h3__].hp; crate::each_with::<usize, i32>(&mut hurt, &mut |p| …,
    &__arg4__) }`), as Salvo evaluates arguments left to right. Clauses 1
    and 2 stay Rust refusals over the caller's places (`keeper(hurt, …)`,
    `later(get(xs, 0) ?: …)`, `stash(…)`, a rootless adaptor of the
    program's own over `iter(squad)`): the checker accepts them, and
    Kotlin runs them. Over owned values they render: a fn whose `return`
    mentions one of its fn parameters (returns it, or a lambda capturing or
    calling it, `decls::returns_a_fn_param`) takes its callbacks owned
    (`stores_callbacks`, as a fn handing back a struct with fn fields does;
    a lambda given one counts as kept for [rs-fn-field-send]), so `keeper(xs, f)` returns
    `Arc::new(f)` and `later(P {…})` builds its `move` closure over an owned
    `to_str`.
  * **A walk minted inside from a source the call gives** (WP-N, point
    17, [iter-group]; `free_plan`'s step fills, `itv_source`): a step fill
    over the variable whose walk no argument gives, minted by an `iter`
    fill `(C) -> Mut It` from the one parameter typed `C`. Read-only, the
    element is the borrow the caller's list lends (`total::<Vec<Player>,
    ListIter<'_, Player>, &Player>(&squad, …)`). Refused,
    `rs-generic-proj:shape`, when that source is a list of positions (the
    generic body would walk the positions themselves; emit data
    `iteration/sequences.sv#a_function_over_a_list_of_positions_is_refused`).
    A callback writing through the variable takes the path it took before
    (the checker asks for slots there: the slotted writer's body walk is
    `rs-iter-place:unsupported`, a walk minted inside holding a borrow of
    the source rather than positions). Two sources of one variable bind no
    places in the checker, and their unsaid writable element is
    `rs-generic-proj:shape` (`…#a_function_over_two_sources_is_refused`).
    Kotlin runs all of them.
  * **An owned list of `Mut` elements answered as positions** (WP-S2,
    `ModuleEmitter::own_pos_lists`): a call of an unslotted Salvo fn
    giving `list: List<T>` an owned local list whose result the checker
    types as a list of positions in it (`filter(squad, keep)` answering
    `Mut List<Mut Player in squad>`) passes the list as its own
    positions (`&(0..squad.len()).collect::<Vec<usize>>()`), so `T` is the
    position and the call renders as over a list of positions (call-site
    callbacks capturing `squad`), as the slotted form's hidden root did.
  * **Platform fns** are flagged as Salvo fns are, std's and a program's
    alike [rs-host-abi]; an intrinsic binding one is lowered in place, over
    what the caller holds.
  * **A variable only a step fill mentions** (`count`'s `T`) is the walk's
    own element, unflagged; **a read-only view** binding (a type with roots
    whose type arguments write no `Mut`, `ListIter<Str>(ws)`) is no
    capture conflict for a fn value beside it (a writer of its root is the
    checker's independence error); and for a read-only binding a
    container's fn binders (`Map<K, V>(?hash, ?eq)`, fills of named fns)
    are no kept fn value (WP-S2).
  * **Rendered as the caller holds it**: a read-only projection is the
    borrow (`count_owned::<&str>(&long)`, `first_of::<&str>(&long)`), a
    view or a type with roots the caller's own value, a mixed union the
    union [rs-mixed-arg]
    (`sum_rootless::<ListIter<'_, i32>>(&mut iter(&xs), …)`,
    `keep::<crate::Window<i32>>(&ws)`, `total(words)`), a slotted
    variable of the enclosing fn its own `T` (`return keep::<T>(xs)` in
    `pass_on`), whatever the parameter and result shapes.
  * **Refused, `rs-generic-proj:shape`**, where no rendering is given yet,
    naming the shape: a value holding writable projections without being
    one; and, for a variable
    held as positions, a parameter over it other than `List<T>`, `List<Mut
    T>`, a lent bare `T` or a step fill over a walk, a variadic one, a
    result other than a list of `T` or of its places (`List<T in xs>`)
    or a walk of its list (`T`, `T?`: `remove_first(hurt)`), positions
    into two containers, a handle at a read-only bare `T` beside no list
    of positions, a callee that is a locator, keeps its callbacks or takes
    a root group, a fn value consumed or over a non-bare `T`, a lambda
    answering anything but its own parameter or assigning its parameter
    anything but a handle into its container; and a variable bound to a
    walk's writable places with no argument giving their container; a
    `?Next` consumer given a walk of a list it owns whose callback writes
    the elements, or a walk of positions whose root is not known at the
    call ([rs-iter-place], emit data `types/generic_proj.sv`,
    `iteration/unslotted.sv`); and an owned place the checker joined with a
    projection at a bare `T` (Q-G1, `same(q, d)` binding `Player in (squad | d)`: the place would be lent as a borrow of a borrow; read off the
    argument's `Held { lent: true, composite: false }`, `body.rs`'s
    `FnRef::Decl` call).
  * **A platform fn** is rendered as a Salvo fn [rs-host-abi]; an
    intrinsic binding such a variable is lowered in place (the retired
    `rs-generic-proj:host` refused a platform fn's).
  * **The representation** is read off the arguments and the
    signature's occurrences, not the binding alone (the checker splits a
    written element's `Mut` off into the signature: `bump<T>(xs: Mut
    List<Mut T>, f: (x: Mut T) -> None)` binds `T := Player in squad`): the **position** (the path type, spelled `usize` in the
    turbofish) where an argument at a `List<T>` holds positions, the
    signature writes the variable (`Mut T`, `List<Mut T>`, a fn type's
    `(x: Mut T)`), or the call's result is a list of positions; then a
    handle at a bare `x: T` is passed as its position (`two::<usize>(&hurt,
    &__h1__, …)`), and all positions must be in one container.
    Otherwise the variable is what the caller holds (a borrow, as
    `count_owned::<&str>(&long)`), a projection argument at a bare lent
    `T` passed as the borrow it is ([rs-lent]: `Ref<'_, &X>` is `&X`, so
    `two::<&crate::Player>(&fine, b, …)`), and lent one deeper (`&b`) only at
    a bare `T` the callee holds as a plain borrow (`&T`: a bundled or rooted
    variable, [rs-lent] "Parameters"). A step fill over the variable gives it
    the representation of the walk it steps: the position in the root of
    a walk of a list of positions, the borrow for a walk of a list of
    its own elements ([rs-iter-place]). A result `List<T in xs>` over
    positions is a list of borrows of them, copied flat
    (`.into_iter().copied().collect::<Vec<usize>>()`). A variable no
    argument holds, bound to a writable projection or answered as
    positions, takes the position in the root its link names, or, with no
    link (`map(hurt, (p) -> p)`'s `U`, bound to a rootless projection), in
    the root of the position variable a callback answers it from. A borrow beside
    positions (a `p: Mut Player in ?r` parameter, a `&mut Player`,
    given beside a list of positions) is `rs-generic-proj:two-reps`.
  * **Call-site callbacks**: each fn value over a position variable is
    built at the call over the position, resolving it in its container:
    a lambda directly, each parameter over the variable a copy of the
    position bound as a handle (`&mut |q| { let q: usize = *q;
    squad[q].hp < 2i32 }`), answering a parameter as its position (`->
    usize`); a fn by name, a local or an implicit fill wrapped (`&mut
    |__x0_| (&mut |__a0_: &crate::Player| crate::label(__a0_))(&squad[*__x0_])`);
    a fn value computed by an expression evaluated in its place and
    wrapped. (A lambda's parameter is never assigned whole:
    [fn-param-const].) With callbacks, every
    other argument that is not effect-free (a literal, a lambda, a fn
    value, a place indexed by locals or literals) is evaluated first, in
    source order, into a temporary (`let __arg1__ = …size…(&squad);
    crate::each::<usize>(&mut hurt, &mut |p| …, __arg1__)`), so the
    closures over the root are built last. The refusals are `shape`'s,
    above.
  * A `Placed` locator over a list of positions spells `Stored`, and its
    result is a handle into the positions' root [rs-place].
* [rs-mixed-arg] (**Unreachable since [rs-proj-mixed]'s `Cow`**: no
  union has arms alike but for a projection any more, so `is_mixed` never
  holds; the code is ROADMAP's leftover to delete.) **A slot bound arm by arm over a mixed union whose
  variable occurs only at top-level lent parameters is passed as a borrow
  of each arm's value, the variable rendered as the borrowed element**
  (WP-J6 of the roots-in-types build, the Rust rendering record §6; [proj-root-slot]
  [proj-mixed]; `ir_emit/mixed.rs`, read at the call in `body.rs`'s
  `top_slots` loop). A mixed union is `Str in xs | Str`, arms alike but
  for a projection, `Free_AB<&str, String>` on Rust.
  * **Every occurrence top-level lent** (`T in ?r` or `(T in ?r)?`,
    read-only; `top_slots` with a read-only `top_rep`), no bare `T`
    beside it, none in the result, and every fn value over `T` given not
    over the union (a fn by name such as std's `std/core/string/eq`; a
    lambda or a fill the checker typed over the arms keeps the union,
    below; `ModuleEmitter::mixed_borrow`):
    `T` is the element as a projection of no root (`std_core_union::eq::<&str>`,
    `&crate::P` for a struct), and each argument that is a mixed union is
    lent first as the union (`mixed_params`) and then as its arm's value,
    `Some(…)` at an optional parameter, a `None` arm kept (a single arm's
    value is lent as the element, as at any `T := &B`): `&Some(match &u { Free_AB::V1(__a_) => *__a_,
    Free_AB::V2(__a_) => __a_.as_str() })`. Callbacks over
    `T` are over `&B` (`&mut |__a0_: &&str, __a1_: &&str| …`), which is
    what the checker's choice of `std/core/string/eq` for the inner `?eq`
    means. The arms are the binding's `arms`; where it records none (a
    top-level slot binds `T := Str`, `?r` to the projection arm's roots:
    `eq(u, w)`) or there is no binding (the call a fill for an implicit
    makes, `?eq` filled with std's `eq`, carries none, nor type arguments:
    then every variable of the callee must be such a slot), the argument
    at the slot gives them. A fill's parameters are written without the
    arms' projections (`Str | Str`, the call's type arguments erased), so
    each arm is borrowed in a form that takes either: `&__a_[..]` for a
    string, `{ let __r_: &crate::P = __a_; __r_ }` (a deref coercion)
    otherwise.
  * **An unslotted `T` or `T?`** (WP-S2, `ModuleEmitter::bare_mixed`):
    the same, where the call binds the variable to the element (`eq(u,
    w)` over `eq<T>(a: T?, b: T?)` at `T := Str in xs`, which the
    checker accepts a mixed argument at) or carries no binding (a fill,
    every variable such a one), every value parameter over it a lent `T` or
    `T?`, none in the result and no fn value over the union.
  * **A container, writable or consumed occurrence, a result over `T`,
    or a fn value over the union** (`contains`, `add`, `map` over a list
    of mixed values; `pick(u, w)` answering its slot; `twin(u, w, to_str =
    …)` whose `to_str` is a lambda over the union):
    the variable is the union for the whole callee, as the checker lets
    the container decide (`Shared::slot_reps` spells `arms`): a lone
    argument is lent as the union, a single arm's value wrapped into its
    arm (`contains::<Free_AB<&str, String>, …>(&ms,
    &Free_AB::V2(crate::label(4i32)), …)`); the `?Eq<T>`
    fill over the union calls std's `eq` by the first rule inside. An
    unslotted variable bound to a mixed union (`count_all<T>(xs:
    List<T>)` given `ms`) is the union too, as the caller holds it
    [rs-generic-proj]. A fn value over such a `T` is a fn value over the
    union, its parameters typed from the callee's turbofish.
  * **Refused, `rs-mixed-arg:arms`** (`mixed_union_refused`), at a
    top-level slot where the union is what renders: a bare lent `T`
    beside it (`hp_or(u, w, f)` with `hp_or<T>(a: (T in ?r)?, d: T, f:
    (x: T) -> Int)`: no rendering lends the union and its element
    together), a mixed value at an optional occurrence (`(T in ?r)?`
    would need the union copied into an option), a type argument that is
    not the union, and a writable occurrence (`Mut T in ?r`) given a
    single arm's value (a write through the wrapped arm would reach a
    temporary, not the place; defensive: the checker refuses writing
    through a `Mut` element of a mixed union, "no known place"). A
    consumed bare `T` stays `rs-slot-root:element`'s. Kotlin runs them.
* [rs-canbe-proj] **A fn over a root slot is emitted once, generic over how
  its elements are held** (user decision 2026-11-17, Q3b-1; Projections.md "What
  the backends do"; `ir_emit/rooted.rs`). Since 2026-11-18 (P1 of the
  explicit-roots run) the source writes a root slot, `xs: List<T in ?root>`, where it once wrote `T canbe proj`; the IR's signature says which type
  parameters are written with a slot (`salvo_core::ir::sig::slot_over`,
  read off its types since WP-J1: `It(?i)` counts; read through
  `slots::Slotted`, the signatures as they were before this backend read
  their slots), and this backend reads the slots (`ir_emit/slots.rs`,
  since WP-J2; before, the shared presentation pass did) in the shape it
  was written for: in a fn's own types a slot right over its type
  variable is the variable, any other slot leaves its link
  (`types::unslot`), and at a call a variable under the callee's slot is
  the projection the slot bound (`Shared::slot_reps`, from the binding's
  `held_roots`), so this rendering maps each slot
  onto the hidden root below (`None` is the root `()`, `impl<E> Proj<(),
  E> for E`), the root of the slot's group [rs-slot-root] (one group per
  list variable). Below, "a slotted type parameter" is one written under
  a slot. Each slotted type parameter
  that a list parameter holds as its element (`xs: List<T>`) is **rooted**:
  the fn takes type parameters `__R{k}_: ?Sized, __E{k}_: ?Sized`, the
  bound `T: crate::seq::Proj<__R{k}_, __E{k}_>` (`ProjMut` when a callback
  takes `x: Mut T`), and a hidden root `__r{k}_: &__R{k}_` (`&mut`) after
  every other parameter. Its callbacks over `T` take the element
  (`&mut dyn FnMut(&__E0_) -> String`), and the body rebinds each on entry
  to one over the representation, which resolves the argument against the
  root: `let to_str: &mut dyn FnMut(&T) -> String = &mut |__x0_|
  to_str(__x0_.elem(&*__r0_));`, so the rest of the body is emitted as for
  any generic and rustc monomorphizes it.
  * **The runtime** (`runtime/seq.rs`): `Proj<C, E>` (`elem(&'a self, &'a C)
    -> &'a E`, tied to the holder as well as the root, so a holder that owns
    its element answers through it), `ProjMut<C, E>:
    Proj<C, E>` (`elem_mut(&'a mut self, &'a mut C)`), and `Path<C, E>:
    ProjMut<C, E> + Copy + PartialEq` (`resolve`, `resolve_ref`,
    `resolve_split`, untied to the path, which is data) for positions [rs-path].
    An owned value or a borrow is its own element: `impl<E> Proj<(), E> for
    E` (and `ProjMut`), the borrow's `E` being `&X` itself. There is no
    separate `impl Proj<(), E> for &E`: the one reflexive impl keeps `E`
    inferable from `T` at a call (agent's call, ROADMAP §0ce).
  * **At a call**, each rooted parameter is spelled in the turbofish and its
    root passed: a list of positions passes `T = usize`, `__R = Vec<E>`, `__E
    = E` and its root (`crate::main::names::<usize,
    Vec<crate::main::Player>, crate::main::Player>(&hurt, …, &squad)`); a
    list of `Mut` elements whose places the result holds (`filter(squad,
    keep)`) passes as its own positions,
    `&(0..squad.len()).collect::<Vec<usize>>()` with `&squad` for root; any
    other list holds its elements itself (`R = ()`, `E = _`, root `&()`). A
    result `Vec<&usize>` of borrowed positions is copied flat
    (`.into_iter().copied().collect::<Vec<usize>>()`). A lambda parameter at
    a position arrives as the element (not peeled, `ir_emit/body.rs`
    `lambda`). Calls from one rooted body to another pass the trivial root:
    the callbacks were rebound already.
  * **Not rooted** (emitted as before): locators (they answer paths), a fn
    keeping its callbacks (`impl Fn`), an erased fn, and a `T` whose
    callbacks cannot be rebound (one answering `T`, taking it moved or as
    `T in _`, kept or `once`), or with a writing callback beside another
    over `T`. A list of positions reaches none of them.
  * **An element beside the list** (Q3b-4, 2026-11-17): a bare `T`
    parameter given a handle one index step below the list's root
    (`contains(hurt, p)`) is passed as that position, `&__h2__`, and read
    through the root as the list's elements are
    (`ModuleEmitter::position_in`).
  * **`for e in enumerate(hurt)`** (and `enumerate_rev`, Q3b-4) walks the
    list of positions with std's own walk and step, each pair holding a
    position, which every use of `e.elem` resolves at the root (the pair is
    bound as a view whose `elem` is held by reference; [rs-iter-place]):
    `let mut __pass__3_ = crate::std_core_list::enumerate::<usize,
    (), _>(&hurt, &()); … squad[(*e.elem)].hp …`.
  * **Refused** (`rs-canbe-proj:unsupported`, the call naming the callee):
    a list of positions given to a rooted fn whose result holds `T` other
    than as `List<T in list>`, except a walk maker's call bound as a walk
    of positions [rs-iter-place] (the positions would travel inside a value,
    with no root), so also a walk of positions whose `enumerate` pair is
    used whole rather than through its fields, and an element beside the
    list that is not a handle into its root. Kotlin runs all of them. A
    callback over the bare `T` (`f: (x: T)`) that writes through its
    parameter is handed the position as it is [fn-callback-as-is]: a
    lambda (`each(hurt, (p) -> { p.hp = 9 })`) resolves it against the
    root mutably, and a fn whose parameter writes (`each(hurt, bump)`,
    `bump(p: Mut Player)`) is wrapped and given `&mut squad[*x]`
    (`free_args`, `grant_mut`).
  * **A generic answering its lent bare `T`** (`fn pick<T>(a: T in ?r,
    b: T in ?r, first: Bool) -> T in ?r`, rendered `a: &T` and `-> T`)
    given projections renders since WP-J3 as a top-level slot
    [rs-slot-root] (`pick::<&X>(&&a, &&b, c)`, or `pick::<usize>(&h1, &h2,
    c)` written through), and since WP-J5b given a fn value over `T` as
    well (`h3(a, (p) -> p)` with `h3<T>(x: T in ?s, f: (y: T in ?s)
    -> T in ?s) -> T in ?s`, written or read only: the fn value is
    built at the call over the representation). A consumed `T` (std's
    `emitted`) is rendered as before.
  * **`copy` of a union whose arms are one type but for a projection**
    whose result collapses the arms lands each arm's copy in the result's
    arm it is alike to (`intrinsic_call`'s `copy`); a result arm matching
    none is `rs-ir:unsupported-node`. A value owned on some path (`Str in
    (xs | None)`, [proj-mixed]) is no union: its copy is the `Cow`'s owned
    value ([rs-proj-mixed]).
  * **A `for` element of a type parameter handed to a writing position**
    (`f(x)` with `f: (x: Mut T)`, or a parameter lent mutably) walks the
    list with `iter_mut()`, so a `Mut` element is `&mut` and a position
    resolves its root mutably through the `elem_mut` adapter; over a
    read-only `List<T>` that is `rs-canbe-proj:elem-written` (Kotlin runs
    it; ROADMAP §0ce). `body.rs`'s `hands_to_writer`. So is an element a
    handle took out of a read-only list parameter (`let x = get(xs, i)`)
    lent `&mut` (`f(x)` in `zip_heal(xs: List<T in ?a>, …)`, WP-X): the
    list is a `&Vec` (rustc's E0596 before; `borrow_mut`).
* [rs-path] **A handle is a storage path** (user decisions 2026-10-10,
  COMPLETED.md's "Design record: group borrowing"; `ir_emit/paths.rs`): a position (a writable
  `in c`, [proj-handle]) is the path from its container — field and tuple steps, list/deque/array
  indices, map *slots* — computed once at the locator by running the locator's
  body, and resolved at every use. The IR names each handle's container type
  on its position qualifier (dumped `proj<C>`; [proj-handle], `salvo_core::ir::build::refs`), and the
  path's type belongs to the (container type, element type) pair, read off
  the type definitions:
  * **one way** from container to element: the tuple of its dynamic
    positions — `usize` for a list or a map (slot), `()` for none — and a
    use is a plain place (`squad[__h2__]`, `a.b.c[__h1__]`, `l.teams[__h3__].roster[__q4__]`);
  * **a map's slot** (`Map` and `SortedMap`, both host types): `PStep::Slot`
    reaches the entry's value (`map[slot]`, the host type's `Index<usize>`),
    `PStep::Key` its key (`(*map.slot_key(slot))`, read-only: keys are
    `!canbe Mut`), the key's only where no place in the value has the
    element's type (WP-I2, 2026-11-24: so a `Map<Int, Int>`'s `Int` place
    stays the value's one way). A locator declared to answer a key's place
    (a generic host's `-> (K in m)?`), called where the instantiated
    map's value holds a place of the key's type, is refused at the call,
    `rs-path:key-place` (`ModuleEmitter::key_place_shifted`, at a locator
    call and where a named locator fills a fn-typed slot), never read as
    the value's. std's walks read the key's (`MapEntry`'s `key`) inside
    their own generic bodies;
  * **a range step** [col-slice] (2026-11-16): an `Array<E>` held in a
    `List<E>` or an `Array<E>` is a run of it, `PStep::Range`, a
    `(usize, usize)` of the run's bounds, used as `xs[__h1__.0..__h1__.1]`
    (`&mut` for a write, `&` for a read). The bounds are computed and
    checked once, at the locator (`crate::index::salvo_range`, the
    subscript's trap); a slice of a slice composes into one run of the root
    (`paths::compose_ranges`); two runs written at once split with
    `crate::index::salvo_split_ranges`, trapping where they overlap. A
    read-only slice is a borrow, `&[E]`, as any concrete read-only result
    is, and so is a writable one a call answers and the IR drops `Mut` from
    (`walk(slice_all(squad), …)` at a read-only `It`, WP-X): lent `&squad[…]`,
    so the turbofish's `&[E]` and a lambda reading `squad` beside it agree
    (rustc's E0308 before). **A borrowed array is `&[E]` / `&mut [E]`** wherever an array is
    borrowed (a kept parameter, a `Array<E> in _`, a fn type's parameter;
    `decls::unsized_ty`), so a whole array, a list and a run of either pass
    alike, and an owned copy of one is `crate::lent::SalvoArray((v).to_vec())`
    ([rs-array]). `b is Disjoint(a)` over arrays
    calls `crate::index::salvo_disjoint` on both, borrowed shared, rather
    than the generic `qualifies`, which would take each as a `&Vec`. So
    does a bound test over an array (`i is Idx(xs)`): a `qualifies` whose
    declaration is `index >= 0 && index < measure(c)` (`body.rs`
    `is_bound_test`, read off the qualifier's declaration, not its name;
    2026-11-26, D6) renders as that body over the run, the measure handed
    in called directly: `{ let __ix_: i32 = i; __ix_ >= 0 && __ix_ <
    (xs.len() as i32) }`. (`Disjoint` is compiler-known,
    `salvo_syntax::known::DISJOINT_QUALIFIER`, so its two tests stay keyed
    on it.)
  * **several ways** (an accessor that may answer from different fields): a
    generated `#[derive(Clone, Copy, PartialEq)] enum __Proj_<C>__<E>`, one
    variant per way holding its positions, declared in the container's
    module; a use resolves it with a `match` (`(*match __h1__ { V0(s, i) => &mut l.teams[s].roster[i], V1(i) => &mut l.bench[i] })`,
    `&` for a read);
  * **every path type resolves itself** (2026-10-10; renamed 2026-11-15;
    `Path` since 2026-11-17, Q3b-1, over `Proj`/`ProjMut` [rs-canbe-proj]):
    the runtime trait `crate::seq::Path<C, E>`, a projection into a `C`
    yielding an `E` — `resolve` (`&mut E`, for writing), `resolve_ref`
    (`&E`, for reading) and `resolve_split` (two *distinct* places as two
    `&mut E`, split where the paths diverge, `None` when they are one
    place) — is implemented for each concrete pair's path type, in the root
    module (`proj_impls`). No newtype wraps a one-position path: the
    trait's `C` parameter tells `impl Path<Vec<T>, T> for usize` from
    `impl Path<crate::Team, crate::Entity> for usize`. Concrete code still
    renders the resolution inline (the place above); code **generic over
    the container** resolves through the trait. In Rust, a
    position `in c` *is* the path into `C`;
  * **generic containers**: a fn whose handle sits in a type-parameter
    container (`fn bump<C>(c: C, a: Mut Player in c)`) takes the path as
    a type parameter of its own, `__Pk: crate::seq::Path<C, Player>`, and its handle parameter as `__c1: __Pk`; a locator over one
    (`borrow_via<C, L>(…, ?Get<C, L, Mut Player>)`) answers `Option<__Pk_>`.
    A call site's turbofish spells `_` for each path parameter, which the
    argument's concrete path type fills. A type-parameter container param
    the body mutates is lent mutably;
  * **a program's own container** (P4a, 2026-11-17) is read off its struct
    like any other: `(ArrayList<T>, T)` over `items: Mut Array<T>` is one
    `usize` (`impl crate::seq::Proj<crate::ArrayList<crate::Counter>,
    crate::Counter> for usize`, resolving `&mut c.items[(*self)]`), and a
    `HashMap` over `Mut ArrayList<Mut ArrayList<Mut Entry<K, V>>>` to its
    `V` is `(usize, usize)`. A locator body's field or index path off its
    anchor is the path value, each index checked at the locator's line. A
    range pair's `Proj` element is the unsized `[E]`;
  * a container that holds the element type in itself (a recursive type)
    has no finite path: a loud error naming it (ROADMAP, item 17).
* [rs-place] **A generic locator's place collapses where the call binds
  its `T`** (WP-J4, the Rust rendering record §4; `ir_emit/placed.rs`,
  `runtime/seq.rs`). A locator answering a place of its own `T` in one of
  its parameters (`fn second<T>(xs: List<T>) -> (T in xs)?`) holds it as
  `T::Place<P>` of the runtime trait `crate::seq::Placed<M>`, `P` the path
  into the parameter, `M` chosen at each call: `Owned` for an owned element
  (the place is the path), `Stored` for an element that is itself a place
  or a copy (a borrow, a position, a Copy scalar: the place is the
  element). So a place of a place collapses where the call binds `T`
  (design §3.1), and a chain of generics collapses there too
  (`all_places::<T::Place<usize>, Stored>`). A place borrows nothing (it is
  `Copy`, with no lifetime), so a body may write its container while it
  holds one.
  * **The declaration**: `pub fn second<T: crate::lent::Own +
    crate::seq::Placed<__M_>, __M_>(xs: &Vec<T>) -> Option<T::Place<usize>>`
    ([rs-lent]'s bound; a platform locator's `T` is `crate::lent::Lent`),
    each path the locator computes wrapped `T::place_in(&*xs, path)` (a
    search's `return Some(T::place_in(&*xs, __li1__))`). Which locators: a
    Salvo body over a `List<T>` or `Deque<T>` parameter (a qualified one
    too, `Heap List<T>`) answering a place of that bare `T`, with no slot
    written over `T` (std's `peek` ×2, the deque's `get`, `first`, `last`),
    or a platform fn of that signature, std's (the list's and deque's `get`
    and `get_at`, WP-I2) or a program's, whose host answers the place.
    Any other locator answers its path as before, which is the `Owned`
    reading of the same place. The calls read the same predicate; a
    declaration that could not take the bound is an internal error,
    `rs-place:declaration`, never a call spelling a marker its callee lacks.
  * **The call always spells the marker**, after `_` for each type
    argument (rustc fills them from the arguments): `Stored` for a Copy
    scalar, whose call answers the value with no locator step
    (`crate::second::<_, crate::seq::Stored>(&ints)`), but `Owned` where
    the caller borrows the place (a pick into a generic `T in _` field, a
    position held [rs-proj-partial]: `ModuleEmitter::index_locator`,
    `FnState::placed_path`); the calling
    locator's own `__M_` where it forwards a place of its own `T` in its
    anchor unchanged (`return crate::second::<_, __M_>(xs)`); `Owned`
    otherwise, a caller's unbounded variable and a fn value included, whose
    result is the path a locator's is (a handle, or materialized,
    [rs-loc]). The bound is not transitive: a fn takes it only by the rule
    above, never because it calls a `Placed` locator.
  * **A projection binding**: given a list of positions (WP-J5a), the
    call spells `Stored` and answers the stored position, which the caller
    holds as a handle into the positions' root (`let __h1__: usize =
    crate::second::<_, crate::seq::Stored>(&hurt).expect(…)`, then
    `squad[__h1__].hp = 7i32`; `ModuleEmitter::locator`). Read-only, it
    spells `Owned`: the place is in the list of borrows, materialized as
    `&long[i]` (`Stored` would answer the list's `&String` where the
    caller binds `&str`).
  * The emitter never writes a bound on a place type (`T::Place<P>:
    Placed<…>`): rustc prefers the where-clause, so the blanket impl's
    `Place` would stop normalizing (E0277).
  * A deque's position is its index: `Proj`/`ProjMut`/`Path<VecDeque<E>,
    E>` for `usize`, beside the list's [rs-path], and so is an array's
    (`Path<crate::lent::SalvoArray<E>, E>`, [rs-array]).
* [rs-loc] **Locators render as their path** (④a, 2026-09-24; re-based on
  [rs-path] and finished 2026-10-10 — "positions are preserved, never
  recovered"; refined by the user's Q2, 2026-11-15, docs/compiler/Projection-Rendering.md):
  **one face per fn, chosen by the declared result type**. A **locator** —
  a fn whose declared result is `Mut X in c`, or `T in c` over a type
  parameter (which a call may instantiate at a `Mut` type) — renders
  **only** as the fn answering its path, under its own name: no
  borrow-answering face beside it, no per-call-site choice, and no `__loc_`
  twin (`pub fn wounded(squad: &Vec<crate::Fighter>) -> Option<usize>`;
  std's `get`s are `get_platform_` for the optional form and `get` for the
  total one). A fn whose declared result is a concrete read-only `X in c` is a **reader** and answers a borrow. A reader is never turned into a
  locator: the checker refuses a position built from one [proj-handle], so
  no analysis has to recover a position from a borrow.
  * **A locator's result used as a borrow** — read in a value position,
    bound read-only, stored, passed to a reader — is materialized at the
    use: `&c[h]` (or `resolve_ref` through a generic path), `&mut` only
    where the element carries `Mut`, the bare element for a Copy scalar
    (`materialize`). A read of `get(names, 0)` on a `List<Str>` is `{ match
    crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&names,
    0i32) { Some(__l1__) => Some(&names[__l1__]), None => None } }`.
  * A locator answers **position data** — the path type [rs-path], optional
    exactly where the result is, so `!` keeps its message and timing. Its
    lent parameters drop to *read* mode (the search borrows nothing
    mutably), and it carries **no lifetimes** — its answer is owned data,
    which is what lets it pass through closures. std's `get` locators are
    **platform locators** whose host answers the position, as a program's
    does [rs-host-abi] (WP-I2; until then the backend wrote their bodies):
    `List`/`Deque`'s `get` and `get_at` are `Placed` locators [rs-place],
    and `Map`'s and `SortedMap`'s `get` answer the entry's slot
    (`get_present`, the slot the `KeyOf` claim proved present). On Kotlin
    the same primitives are the host's `get`: a projection is the
    element.
  * Body transform: return-path forwards take their callees' locators; an
    intrinsic without a locator form, or a return shape beyond the plain and
    optional element lend, is a reported error, never a silent read lowering
    [backend-never-wrong].
  * **Search loops**: inside a locator, a `for` goes through the walk's
    own maker and step, read off their signatures (WP-M2; no native
    indexed loop), and the position `return e` answers is recovered from
    the borrow the step handed out (`crate::seq::index_in`, from the
    element's address in the sequence the path type ends in): one shape of
    path type whose only index is its last step; any other is
    `rs-loc:returns-non-anchor-handle`. The subject is evaluated once; a
    subject indexed in place (`for e in t.lists[i]`) is not searched.
  * **Fn values**: a fn type whose return is a writable projection
    renders as a **locator closure** —
    `get: &mut dyn FnMut(&Vec<crate::Entity>, &L) -> Option<usize>`,
    read-mode parameters — and a lambda filling such a position emits in
    locator mode (`&mut |mut c, mut k| -> Option<usize> { crate::std_core_list::get_platform_(c, k) }`),
    a named locator as itself
    (`&mut |__a0_: &Vec<crate::Fighter>, __a1_: &i32| crate::std_core_list::get_platform_(__a0_, *__a1_)`).
    The call materializes the borrow:
    `match get(&*squad, l) { Some(__l1__) => Some(&mut squad[__l1__]), None => None }`.
    This is what lets a mutable handle cross a closure boundary at all; a
    `&mut`-returning `FnMut` would tie the borrow to the closure. The
    `?Get` idiom [col-locate] rides it, with implicit positions
    rendered the same way.
  * **Effect members** whose result is a writable projection are locators too, and render the same
    way (2026-10-10): **only** the path face, under the member's own name,
    on both traits and the handle —
    `fn lease(&mut self, es: &Vec<crate::Entity>) -> Option<usize>;` —
    the anchor lent for reading, the answer the path type, no lifetimes.
    The handle dispatches it through either arm, the lock's guard included:
    the result is owned data, never a borrow of handler state. Every call
    site goes through the locator: a handle bound from the member
    (`let e = lease(es) ?: unreachable!()`) is the path `lender.lease(&*es)`, resolved at each
    use, and a call in a value position resolves it once. A handler body
    delegating to a locator (`return pick(t, i)`) answers that locator's path. A
    `platform handler` cannot implement a member returning a position (a
    checker error, [proj-handle]); an actor's members cannot return one.
  * **Anchor chains** (2026-10-10): a handle parameter anchored at another
    handle parameter (`a: in al`, `al: in lib`) is a path in the root
    container through the anchor's path; a call computes it relative to
    the anchor's handle. An argument handle anywhere inside its container
    is a longer path of the container's path type, and `anchor_handle`
    reads one through a field of an inline handle (`(get(lib.albums,
    i) ?: unreachable!()).tracks`).
  * **A search through a walk** (P4a, 2026-11-17; through the walk's own
    steps since WP-M2, 2026-11-24, the user's call "we can always optimize
    later"; `body::note_loc_walk`, `body::bind_loc_step`): in a locator, a
    `for` that is no native loop (`for e in bucket` over a container of the
    program's own, or `for e in reversed(xs)`) renders through the walk its
    subject's `iter` makes and the walk's own `next`, whatever they are
    called: the maker is any fn of one parameter answering a walk rooted at
    it, the step any fn handing out places in its walk
    (`hands_out_places`). Each place a step hands out is recovered as its
    index in the sequence holding the walked place's elements, the one path
    the type definitions give from the subject's type to the element type
    ([rs-path]) when it ends at its only index (`crate::seq::index_in`, from
    the two addresses, O(1); no copy); the subject's handle, that path's
    fields and the index are the element's position, which a `return e`
    answers:
    `let mut __pass__2_ = crate::iter(&map.buckets.items[__h1__]); loop { … let __li2__ = crate::seq::index_in(&map.buckets.items[__h1__].items, __emitted__4_); … return Some((__h1__, __li2__)); … }`.
    So a container whose `iter` answers `reversed(list.items)` searches back
    to front, as on Kotlin. The subject is evaluated once: a name or a
    field path stands for its handle, and a locator's call (`for e in
    get(m.buckets, i) ?: unreachable!()`) is bound first, as `let bucket =
    …` would bind it. A walk over a list of positions is not searched so
    (its steps answer positions), and an element whose path has another
    shape (a container with two lists of its element type), a subject
    indexed in place (`t.lists[i]`), or a name bound to the element and
    assigned again or captured, is no position: answering it is refused
    (`rs-loc:returns-non-anchor-handle`).
  * **A local holding a position assigned whole is re-pointed**
    (2026-11-26, D12; `rs-loc:handle-rebound` before, WP-X2): the local
    is the position, and `best = x` with `x` another position in the same
    sequence (a walk's element, `for x in list`, or a handle bound over the
    same path) moves its index (`let mut __h3__: usize = …;` then `__h3__ =
    __li4__;`; `ModuleEmitter::repoint_position`), read-only or writable, since
    nothing borrows through it between uses. `largest` runs on both
    backends. A position assigned anything else (a value of no known
    position in that sequence, `best = get(list, 1) ?: return None`, or a
    captured local, or one a `let` gave a second name, `let first =
    best`, the same index) is still refused, `rs-loc:handle-rebound`: before
    WP-X2 it rendered as a write into the container (`list[__h3__] = x`,
    E0308).
  * **Anchored handle parameters** ([proj-anchor], 2026-10-08, replacing
    `canbe`'s covered positions): a parameter `a: Mut T in c` renders as a
    **`usize` position in its container parameter**, which the callee
    already takes —
    `pub fn strike(c: &mut Vec<crate::Fighter>, __c1_: usize, __c2_: usize)`
    — and the body indexes `c[__cN_]`. The call site computes the positions
    first (a bound handle's own path, or the locator's) and passes
    the container `&mut` once:
    `{ let __q7__ = crate::std_core_list::get_platform_(&squad, i).expect(…); let __c8__ = __q7__; …; crate::strike(&mut squad, __c8__, __c10__) };`.
    The parameter's type is the path type [rs-path] (`a: Mut Player in l`
    over a `League` takes `__c1_: crate::__Proj_League__Player_`), and an
    argument's path is taken relative to the container argument.
    Two `&mut` into one container cannot coexist, which is why sharing a
    container changes the *representation* rather than relaxing a check;
    aliasing is then exact (one storage), so the call behaves identically
    to Kotlin's native aliasing — including the case where both handles are
    the same element. The container may be a field path at the call:
    `crate::rotate(&mut team.members, __c11__, __c12__)`. Reported, loudly: an
    anchored argument whose position cannot be computed.
  * **Maps** (2026-10-08; WP-I2, 2026-11-24): `std/core/map`'s and
    `std/core/sorted`'s `get` are the by-key locators (platform fns whose
    host answers the position, [rs-host-abi]), and a map position is its
    entry's **slot** (in the map's insertion-ordered slab, the sorted map's
    key order; both host types implement `Index<usize>` / `IndexMut<usize>`
    over slots, `slot_key` for a key's place, [rs-path]'s `Slot` and `Key`
    steps), so `get`'s position is the host's `get(map, key, hash, eq)` and
    every list rendering above applies unchanged — a handle chains through
    a map (`get(get(m, k) ?: unreachable!(), i) ?: unreachable!()`). Slots
    are stable until an entry is added or removed, which poisons the
    handles [fate-poison].
  * **What remains cut, loud**: a lend whose anchor is not a plain place
    (a temporary has no storage to be a path into) and a recursive
    container. Kotlin: nothing — objects alias; parity pinned by the e2e
    cases.
* [rs-opt-borrow] **A kept union is a union of borrows** (user decisions
  2026-10-10, with [proj-opt-slot]): a kept parameter of a union type
  renders each non-`Copy` value arm borrowed and takes the union by value —
  `Option<&str>`, `Free_AB<&A, &B>`, `Free_AB<i32, &str>` (a `Copy`
  arm stays by value) — and a mutated one (`Mut T?`, a union declared with `Mut` arms, `type MAB = Mut A | Mut B`)
  borrows each arm mutably: `Option<&mut Entity>`, `Free_AB<&mut Vec<i32>,
  &str>` (a read-only string arm; a `Mut Str` arm is `&mut String`). Nothing needs the `&mut Option<T>`: a parameter is never
  reassigned [fn-param-const]. On fns, effect members and handler members
  alike; the parameter is re-typed inside the emitter
  (`Shared::unalias_params`, `borrowed_arms`), so the signature, the body
  and the call sites agree. A type-variable arm is taken in its lent form
  ([rs-lent]: `T | S` is `Free_AB<Ref<'_, T>, Ref<'_, S>>`); a union with a
  fn or nested-union arm keeps `&Free_…<…>`. A fn type's kept union
  parameter is the union of borrows too, wherever the fn type is written
  ([rs-lent] "Fn types": `(v: A | B) -> Int` is `Fn(Free_AB<&A, &B>)`), so a
  fn and a fn value of its type agree.
  * **Unions are `Copy`** where their payloads are (the derive is
    conditional), so a union of shared borrows is read any number of times;
    each a free-set enum has `as_ref` and `as_mut`, the union of borrows of itself.
  * **Arguments** (`lend_value`): the IR's `BorrowAs` says which arm lands
    where. An owned union lends whole with `(&x).as_ref()` (`as_mut`, and
    `.as_ref().map(|__u_| __u_.as_ref())` for an optional of one); an owned
    optional of one arm with `Option::as_ref`/`as_mut`; anything else is a
    per-arm `match` — `match &v { V1(__v_) => U1(&**__v), V2(__v_) =>
    V2(__v_) }` — by value when every arm is already a borrow, so a
    temporary may go. A union bound ahead of its call
    [rs-mut-arg-hoist] binds what owns its arms and lends from the binding
    (`hoist_lend`). `None` is `None`; a wrap into one arm wraps the borrow.
    A mutable binding is reborrowed (`&mut **__v_`, `.as_deref_mut()`), an
    optional handle walked mutably.
  * [when-proj-subject] **A borrowed union** (`(A | B) in _`, an
    `&Free_…<A, B>` — a `for` element, an entry's value) lends to a union of
    borrows as the owned union it refers to, `(v).as_ref()`: its arms are
    owned, so the per-arm `&**__v_` (which assumes `&Free_…<&A, &B>`) would
    dereference an `&A` twice. A `when` or `is` over one matches it in place
    (`match v { V1(__v_) => __v_, … }` binds `&A`), and a `?.` over a borrowed
    optional (`&Option<A>`) walks `(o).as_ref().map(…)` — a kept parameter,
    stored as `Option<&A>` already, walks `o.map(…)`.
  * **The body**: a read of the parameter is stored as the union of
    borrows even where the IR types it as the owned union (`storage_ty`):
    another name for it copies it, a narrowing takes the borrow its arm
    holds (`match x { V1(__v_) => __v_, … }`, `s.unwrap()`, a mutable one
    through `match &mut x` or `.as_deref_mut()`), and `copy` of it clones
    arm by arm (`.cloned()` for an optional of one). Another name that is
    **reassigned** later owns its value from the start — it is cloned arm by
    arm into the IR's owned union (`let mut k: Option<String> = match key {
    Some(__v) => Some(__v.clone()), None => None }`), since an owned value is
    stored in it [rs-borrow-locals] (2026-10-20, ROADMAP §2d item 11).
  * **A narrowing to several arms is a union of borrows too** (2026-11-29):
    `if u is A | B`, a `when` head `is A | B`, `if o !is None` on an `A | B |
    None`, and a `?:`'s kept arms bind the narrowed name as the union of
    borrows of the arms it keeps, held as a kept parameter of that type is.
    From a union of shared borrows the references move (`match u { V1(__v_) =>
    Free_AB::V1(__v_), …, V3(__v_) => unreachable!(…) }`); from one of `&mut`
    borrows each is reborrowed (`match &mut u { V1(__v_) =>
    Free_AB::V1(&mut **__v_), … }`), so a write through the narrowed name
    reaches the original; an owned or borrowed union (a local, a field, a
    `for` element) is matched by reference where it stands (`match &u { V1(__v_)
    => Free_AB::V1(__v_), … }`, `&mut u` when the narrowed name, or a narrowing
    of it, is lent `Mut` or written through). Nothing is copied
    (`ModuleEmitter::borrow_rewrap`; it was a deep copy, and for `Mut` arms a
    lost write). Exceptions: a narrowed name consumed from an owned root
    moves its arms; an `is` binding reassigned as a whole is its own copy, as
    for one arm [rs-narrow-mut]; and a narrowing a closure captures is an
    owned copy, since a kept closure owns its captures past the frame the
    borrows are of (`lends_narrow`; written through, it is refused).
    * A read of the narrowed name where the IR needs the owned union (a
      block's value bound as an owned `A | B`) copies it there, arm by arm, as a read of a kept parameter would;
      a copy of `Mut` arms is **refused** (`rs-opt-borrow:mut-copy`), since a
      write through it would not reach the original, and lending it mutably
      as the owned union, or binding it to a reassigned name that is then
      written through, is refused alike. A narrowing written through whose
      arms cannot be held as borrows (a fn, a nested union, a type variable)
      is refused (`rs-narrow-mut:sub-union`).
  * A single borrowed value (`X in _` into a kept `X`) is already `&X`:
    `salvo_core::ir::walk::unwrap_single_borrows` reduces its `BorrowAs` to the
    value (or a `DropMut`).
* [rs-lent] **Every type has a lent form** (user decisions 2026-11-29;
  COMPLETED.md "Design record: the lent form"): the shape a kept value of it takes, `Ref<'a, T>`, and a kept
  `Mut` one, `Mut<'a, T>`, named by the traits of `runtime/lent.rs`, which is
  part of every program as `crate::lent` (always, in the ABI crate too: every
  emitted type implements it). For a concrete type `Ref` normalizes to
  today's kept-parameter rendering, so it is [rs-opt-borrow] extended to type
  variables: `Ref<'a, Free_AB<A, B>>` is `Free_AB<&'a A, &'a B>`.
  * **The traits.** `LentAt<'a, _B = &'a Self>` (`type Ref: Copy`, `lend`),
    `Lent: for<'a> LentAt<'a>` (`shorten`, since a lent `T` is invariant in
    its lifetime), `Own: Lent + Clone` (`own`, what `copy` of a lent value
    becomes), `LentMutAt<'a, _B = &'a Self>` (`type Mut`, `lend_mut`) and
    `LentMut: Lent + for<'a> LentMutAt<'a>` (`reborrow`, `read`). The
    default parameter `_B` is never written: it puts `Self: 'a` inside the
    `for<'a>` binder, so an implicit over a lent `T` can be higher-ranked
    without `T: 'static` (a lifetime GAT could not).
  * **The impls.** Every declared type is lent as a borrow of the whole
    (`Ref` is `&'a X`, `Mut` is `&'a mut X`), through the path-scoped macros
    `crate::lent::lent_by_ref!` and `crate::lent::lent_by_clone!` (which adds
    `Own` by `clone`, `where Self: Clone`), written on the line after the
    declaration, over every type parameter (a borrowing struct's `'s_` and a
    bundle's `__R0_` included). Owned by `clone`: a struct, a generic struct,
    an effect handle, a stateless handler. Lent only: a `linear` struct, one
    holding something that cannot be cloned, a message or continuation enum,
    a stateful handler, a platform adapter. A
    path enum ([rs-path]) is `Copy` and lent as itself
    (`crate::lent::lent_by_value!`). Each a free-set enum lends, owns, lends
    mutably, reborrows and reads arm by arm (`unions/unionN.rs`). In
    `lent.rs`: the Copy scalars lent as themselves (`Mut` is `&'a mut i32`);
    `String` as `&'a str` (`Mut` `&'a mut String`, `own` `to_string`);
    `Vec<T>` and `VecDeque<T>` whole, as a kept `List` is (`&'a Vec<T>`);
    `SalvoArray<T>`, an `Array`, as a slice (`&'a [T]`, `Mut` `&'a mut [T]`,
    [rs-array]);
    tuples whole (`&'a (A, B)`, decision 8), to arity 12; `Option<T>` as
    `Option<Ref<'a, T>>`; `&'x X`, a read-only projection binding, as itself
    at its own lifetime; `Arc<F>`, a fn value, as `&'a Arc<F>`. The last
    two have no `LentMut`: a `Mut`-bounded type variable must not be one
    a fn value or a projection binding reaches. The
    scheduler's `SalvoReply` is lent (never owned), by a line the emitter
    appends to `scheduler.rs`.
  * **Platform types** are the host's, and some are aliases of Rust types
    (`List<T> = Vec<T>`, `Str = String`), so the emitter cannot write their
    impls: the contract asserted beside the re-export ([platform-type])
    includes `crate::lent::LentMut`, and `crate::lent::Own` unless the type is
    `linear`, and the host writes the macro line beside its definition
    (std's `Map`, `Set`, `SortedSet`, `SortedMap`, `Parker`, `Dyn`, `Body`,
    `Slot`, `HostIn`, `HostOut`). A host whose type is an alias of one
    `lent.rs` covers (`pub type Bytes = Vec<u8>;`) writes nothing: a second
    impl would be E0119. `salvo platform generate` writes it into
    a type's skeleton.
  * **Bounds** (2026-12-02, the lent form's packages 2 and 3): every type
    variable is bounded `crate::lent::Own` (`crate::lent::Lent` for `canbe
    linear`), plus `crate::lent::LentMut` where it is taken `Mut`; an effect
    trait's or handle's variable `'static + Lent`, `'static + LentMut` where
    a member takes it lent mutably (`fn poke(x: Mut T)`, a fn-typed
    parameter's `(v: Mut T)`; `effect_lent_bounds`), and a fn naming such a
    handle (`[Poke<T>]`) bounds its own variable `LentMut` too, as for a
    struct's fn fields; a handler's `Own + Send + Sync + 'static`, plus
    `LentMut` where its face or a dependency is such an effect at it
    (`handler Twice<X> for Poke<X>`) or a constructor fn parameter lends
    it mutably. A fn with a `&mut dyn FnMut` parameter over a lent form
    names one lifetime `'i_` for its fn parameters and bounds each
    variable `'i_`.
  * **Parameters.** A kept parameter whose type is a type variable is
    `crate::lent::Ref<'_, T>` by value (`Mut<'_, T>` lent mutably), a kept
    `T?` `Option<Ref<'_, T>>`, a kept `T | S` the union of the arms' lent
    forms. Exceptions that stay `&T` (`lent::fn_params`): a variable the fn
    holds rooted or bundled-slotted ([rs-canbe-proj], [rs-root-bundle]), a
    parameter handed as it is to a fn value read out of a struct with roots
    (a bundled struct's field, whose type keeps plain borrows;
    `plain_kept_params`, a fixpoint through the callees' plain parameters),
    a locator's anchor, and a container a path walks. One handed to any
    other held fn value (a field of a struct without roots, a local) is
    lent, since that fn type takes the lent forms (below).
  * A kept parameter that is a union of two or more lent arms names **one
    lifetime** for them (`x: Free_AB<Ref<'u0_, T>, Ref<'u0_, S>, Ref<'u0_,
    U>>`): a lent form is invariant in its lifetime, and regrouping the arms
    into a nested slot (`pair<T | S, U>(x)`) needs them alike.
  * **Fn types** (2026-12-02, the lent form's package 4): a kept parameter of a
    fn type is its kept form at **every** position (`ModuleEmitter::fn_ty_kept`):
    a fn-typed parameter or implicit (`&'i_ mut dyn FnMut(Ref<'_, T>) ->
    R`), a stored one (`Arc<dyn Fn(Ref<'_, T>) + Send + Sync>`, a struct's
    field, [rs-fn-field]), an owned one (`impl Fn(Ref<'_, T>) + Send + Sync
    + 'static`), a local fn value, and a concrete kept union (`(v: A | B) ->
    Int` is `FnMut(Free_AB<&A, &B>)`, a `T | S` `FnMut(Free_AB<Ref<'_, T>,
    Ref<'_, S>>)`), so a fn of that type fits it as it is and a held fn value
    passes where a fn of its type is expected with no copy. A `Mut`
    parameter is its lent-mutably form (`Mut<'_, T>`, `Free_AB<&mut A, &mut
    B>`). Plain borrows (`&T`) stay in a lending (locator) callback, over a
    rooted variable ([rs-canbe-proj]), and in a kept fn type handed a bundle
    of roots ([rs-root-bundle]: a bundled struct's field, a bundled fn's
    owned callback; `fn_ty_handed_roots`, `slot_handed_roots`).
  * **Closures and adapters** built for a fn type receive its parameters in
    the same forms, at concrete and generic sites, kept or not
    (`closure_params_at`'s `Arrival`): a `Ref<'_, i32>` arrives as an `i32`,
    a `Ref<'_, &str>` as the `&str`, a union of borrows as itself, so no `*`
    peels and no `.as_ref()`. A call through a held fn value (a local, a
    field, a handler's constructor parameter) hands its arguments in those
    forms. A kept closure's lent capture is its own copy (`Own::own`) and an
    owned value inside it; a captured union of lent arms is owned arm by arm
    (`match x { V1(__v_) => U1(<T as Own>::own(__v_)), … }`), and one with a
    plain borrow beside its lent arms is refused (`rs-lent:kept-capture`). A
    `Mut` arm makes a fn type's union parameter lent mutably (`(v: Mut A |
    Mut B)` is `Fn(Free_AB<&mut A, &mut B>)`), as a fn's parameter of that
    type is.
  * **Call sites** (`lent_arg`): an argument at a lent slot is lent at the
    call's instantiation: as a kept parameter of that concrete type
    (`Free_AB<&A, &B>`, `&str`, `i32`), or, at the caller's own variable, with
    `crate::lent::LentAt::lend(&*x)` (`LentMutAt::lend_mut(&mut *x)`), from
    a borrow through `crate::lent::Peel` (one or two `&` deep), and a held
    `Ref` passed on as it is. A variable bound to a union makes the slot
    nested ([generic-union-span]: `T | S` at `T = A | B` is
    `Free_AB<Free_AB<&A, &B>, &C>`): the argument is lent flat and each lent
    arm moved into its group (`lend_nested`). An optional slot nests the same
    way, its `None` beside the groups; `T?` at `T = A | B` is
    `Option<Free_AB<&A, &B>>`, the flat `A | B | None`'s kept form, so the
    flat lend is passed as it is, and a closure for a `(v: T?) -> R` slot
    takes that form (`lent_arrival`). A call the IR gives no type arguments
    (an implicit's forwarding lambda) binds a union pattern's one bare
    variable arm to the arms its other arms leave (`bind_type_vars`), as the
    checker did ([union-generic]). A span slot that is kept but not lent
    (`x: T | Box<C>`, a plain `&Free_AB<T, Box<C>>`) takes a borrow of the
    regrouped copy: the nested union owns its arms. A call of an effect member
    lends at the instance's arguments the same way (`Measure<A, B>`'s `x: T
    | S` takes `Free_AB<&A, &B>`), which is the handler's own parameter type
    once its trait's lent forms normalize. A union of lent arms lent
    mutably (`Mut T | Mut S`) is reborrowed arm by arm at every call
    (`match &mut x { V1(__v_) => U1(<T as LentMut>::reborrow(__v_)), … }`),
    and a handler member taking one rebinds it `mut`. Nothing is copied.
  * **Lent results** (2026-12-02, the lent form's prototype case 3): a fn
    answering a value it was lent, no locator (`fn pick<T>(a: T in ?r, b: T
    in ?r, first: Bool) -> T in ?r`), answers `crate::lent::Ref<'a_, T>`,
    the lent parameters the result's slots borrow at `'a_`
    (`ModuleEmitter::lent_result`), and returns them as they are. Only where
    every `return` answers a lent parameter of `T`, a local holding one, or
    a call answering such a result at `T`; a fn answering anything else (a
    fn value's result, `-> T in ?s | T`) keeps an owned `T`, `Own::own` of
    the lent value, as before. The caller holds the answer as a kept
    parameter of the bound type is held (`let q = pick(x, y, c)` at `T = A`
    is `&A`, at `A | B` `Free_AB<&A, &B>`, at `Str` `&str`, at its own `T` a
    `Ref<'_, T>`; `bind_kept_local`), hands it as it is to a slot keeping
    that type (`show(pick(k, l, c))`), and copies it only where an owned
    value is wanted (`add(list, pick(x, y, c))` is `<A as
    crate::lent::Own>::own(pick::<A>(…))`, the copy the callee used to make;
    so does a fn value of it where a fn answering an owned value is wanted).
    A binding to a projection or a `Copy` scalar is the value itself, as
    before. A copy at a binding carrying `Mut` (`T = Mut A` over writable
    locals, the answer written) is refused, `rs-lent:mut-result`: Kotlin's
    answer is the value itself, so a write through the copy or to its source
    would miss the other (it was copied silently before). A local holding
    the answer as a borrow of a source local that is written while the
    local is still read (`let q = pick(x, y, c)`, `x.n = 2`, then `q.n`) is
    refused, `rs-lent:written-source` (`ModuleEmitter::lent_written_sources`:
    a write in one statement of the rest of the let's block and a read of
    the local in a later one, a loop that writes it and reads the local,
    a branch by its conditions and then arm by arm, an arm that leaves
    reaching nothing after it; Kotlin's `q` is `x`, and the borrow cannot
    outlive the write). A call whose binding of the
    result's variable cannot be found is refused, `rs-lent:result-binding`.
  * **`Lent::shorten`** (decision 4): a lent form is invariant in its
    lifetime, and each kept parameter has its own. A call of a fn whose lent
    result borrows two or more parameters (one `'a_`) shortens each lent
    value it hands them (`pick::<T>(<T as crate::lent::Lent>::shorten(a),
    <T as crate::lent::Lent>::shorten(b), c)`, a call's answer among them),
    and a local bound and assigned only lent values of a type variable (`let
    best = a`, then `best = b` or `best = id(b)`; `lent_rebound_locals`)
    holds the lent form, each value shortened to its lifetime, where it was
    an owned copy.
  * **Bodies.** A lent parameter is stored as its lent form (`storage_ty`),
    passed on unchanged (`Ref` is `Copy`; another name for it, `let y = x`,
    is the `Ref` again), and a `Mut` one reborrowed at every use (`<T as
    LentMut>::reborrow(&mut v)`). `copy` of a lent value is `<T as
    Own>::own(v)`, of a `Mut` one `Own::own(LentMut::read(&v))` (the
    snapshot the program asked for); an implicit copy of a `Mut` lent value
    is refused (`rs-opt-borrow:mut-copy`). A kept closure capturing a lent
    value owns it (`Own::own`), as a kept closure owns every capture.
    [rs-mut-arg-hoist] counts a `Mut<'_, T>` parameter as lent mutably and a
    `Ref<'_, T>` one as lent (the re-typing passes both `Moved`), so a read
    of the place a later argument writes is refused or hoisted as for `&T`.
  * **Host fns** in `lib/platform/std/core/{list,map,set,sorted}.rs` take the
    lent forms where generic code lends to them: `HashFn`/`EqFn`/`CmpFn` take
    `Ref<'_, K>`, key parameters are `Ref<'_, K>` (map `get`, `get_present`,
    `remove`, `contains_key`; set `contains`, `remove`; sorted `contains`,
    `remove_elem`, `get`, `remove_key`, `contains_key`; list
    `search_sorted_by`), and the canonical maps go through the `*_by` entry
    points with native comparisons. Those are every std host fn whose Salvo
    signature keeps a bare type variable (audited 2026-12-02): the others
    take it by value (`add`, `put`, `replace`, `insert_sorted_by`, `slot_of`,
    `erase`) or keep only a container of it (`&Vec<T>`, `&Deque<T>`, as a
    kept `List` is). Private helpers keep `&T` behind a lending adapter at
    the boundary (`merge_sort`, `lower_bound`, `find_by`, `store_by`,
    `put_by`, `bisect_by`, `sorted_*_by`; the runtime's `salvo_sort_by`, which
    `sort_in_place` hands lending closures): no generic body calls them.
    `deque.rs` takes no kept type-variable parameter, so it is unchanged.
  * **Projection bindings** (2026-12-02, the lent form's package 6): a
    read-only projection binding (`T = Player in squad`, spelled `T =
    &'x X`, [rs-generic-proj]) is lent as itself (`Ref<'_, &'x X>` is `&'x
    X`): an argument at a lent bare `T` is the caller's borrow as it is, and
    closures for its fn types take `&X`. Position bindings (`usize`) are
    their own lent form. Two places keep plain borrows, and so `&&X` at such
    a binding: a kept fn type handed a bundle of roots ([rs-root-bundle]:
    `mapping`'s `f`, `|q: &&Player| { let q = *q; … }`), since the bundled
    walks hand `&T` and `&mut It` and lending there would change every std
    adaptor's struct and body; and a callback over a rooted variable's
    elements ([rs-canbe-proj], `elem(&*__r0_)`), whose element type is
    `?Sized` (`str`), for which there is no lent form, and whose `&E` is
    already the lent form of every element but a `Copy` scalar.
  * **Not yet** (ROADMAP §0cg): a lent result over `T?` (`-> (T in ?r)?`),
    a mixed one (`-> T in ?s | T`) and one answering a fn value's result keep
    the owned `T`; the last use of a `Mut` lent value reborrows rather than
    moves (harmless); a written source of a held lent answer is refused
    rather than rendered. `tests/lent_tests.rs` still drives the trait over
    an emitted program.
  * `lent` is a reserved module name, like `unions`: a project module of
    that name is mounted as `lent_`, and a top-level `lent.sv` collides with
    the runtime file ([backend-derived-names]).
* [rs-row-grow] **A call whose result row grows is rebuilt at the call.** A generic fn
  returning `Outcome<T, ...E | Timeout>` is one Rust fn, so its result is the nested
  `Free_AB<E, Timeout>`; at `E = A | B` the caller's type is the flat `Free_AB<A, B, Timeout>`.
  The call site rebuilds the value arm by arm (`convert_growth`: the same declared union is
  rebuilt per arm, a payload that differs by its own rebuild, a source arm that is a union
  spread across the target's arms). Where the call's own result still holds the row variable
  (inside a generic body: the `E | Timeout` of a call `g(r)`), the members cannot be told
  apart, and it is refused, `rs-row-grow:open`, as is a grown row below the top of a result type (`rs-row-grow:nested`); the Kotlin backend runs both. A fn value of a generic fn and a member with type parameters are refused by the checker, so a call is the one way to reach a growing fn.

* [rs-union-convert] **One primitive converts a value of any union type into
  any other** (`ModuleEmitter::convert_union`, 2026-10-12): a `match` that
  maps each source arm to a target arm. For an IR `Rewrap` the map is the
  core's [ir-coerce] [union-arm-entry] (`convert_union_by`, 2026-12): source
  arm `i` enters `arms[i]`, a reshape is a no-op only when the map is the
  identity (a tag swap, `Ok Int | Err Int` into `Err Int | Ok Int`, renders
  as the same `Free_AB<i32, i32>` and still swaps), and an arm with no entry
  takes one of the nested shapes below. A conversion this backend builds
  itself (a narrowing, a generic span, an owned copy) has no map and pairs by
  the same **arm identity** [type-union-arm-identity] — exact type, then
  `alike` (qualifiers and borrow erased). It subsumes every union reshape this backend emits: a permutation
  (`Str | Bool` → `Bool | Str`), a widen or narrow of arms, dropping or
  keeping `None`, owning a borrowed arm (`own = true` clones a `proj` payload
  into an owned slot — the former `own_borrowed_union`), and the flat↔nested
  spread of a union-spanning generic [generic-union-span] (the `...T` surface
  is retired, [union-generic]; this code is unreachable until N13b removes it). `rewrap` is
  `convert_union` with `own = false`. Three arm shapes beyond a plain
  one-to-one map: a source arm that is itself a bare union the target
  *spreads* (recurse), a target arm that is a bare union the source
  *collapses into* (wrap the payload into the inner union first), and no match
  (`unreachable!`). The checker never emits a nested union (`[type-union]`
  flattens), so the nested shape appears only at a generic call boundary,
  where the callee is monomorphised over `Free_AB<T, …>` with `T` one arm.
  * **A rebuild across ceilings** [union-convert] is `convert_union_by` over the core's
    map, by tag; where an arm's payload is rebuilt too (`Rewrap.inner`), the payload is
    converted in turn, one `match` down, inside the target arm (`convert_union_inner`).
  * **A source arm whose payload is `Never` holds no value** [type-union-open-never]: its
    `match` arm is `unreachable!`, whatever arm of the target it would enter (Rust spells `Never` as
    `()`, which `Ok(__v_)` of an `i32` payload refuses). A `Result<Never, Str>` into a `Result<Int, Str>`.
  * **A re-wrap into a wider kept slot is built in place** (2026-11-29): a
    `Rewrap` handed to a kept union parameter (`fn pass(v: A | B) { take(v)
    }` with `take(v: A | B | C)`, `v: AB` alike) builds the slot's union of
    borrows straight from the value (`borrow_rewrap`): a kept union of shared
    borrows moves its references (`match v { V1(__v_) => Free_AB::V1(__v_), …
    }`), a `Mut` one reborrows them (`match &mut v { V1(__v_) =>
    Free_AB::V1(&mut **__v_), … }`), an owned union is matched by reference
    (`match &w { … }`). It was the re-wrap of a clone, lent (`&(match v.clone()
    { … }).as_ref()`), which failed rustc from a kept source (E0308,
    `Free_AB<&&A, …>`). Arms land where the core's arm map says when the slot
    has the target's arms (`borrow_rewrap`'s `arms`); a `BorrowAs` (and a
    `Rewrap` lent into a field of borrowed arms) lends by the core's pairing
    (`BorrowArm.from_arm`, handed to `lend_union` through
    `FnState::borrow_pairs`) when the storage has the value's arms; otherwise by
    representation first, then by identity with borrow and `Mut` erased, so
    `Str | Str in xs` into `Str in ?root | Str` keeps each arm its own.
  * **A `None` re-wrapped is the target's `None`** (2026-11-13): a
    `Rewrap` of `MakeNone` into a union with a `None` arm is written
    `None`, not the reshape's `match None { Some(__v_) => … }`, where
    nothing tells rustc the source's payload type (E0282). The IR makes one
    for a `?.`'s absent arm, re-wrapped from the subject's `T?` into the
    call's optional result: `value?.to_json() ?: Json.Null {}` in a fn
    generic over `T?`, which Kotlin ran.
* Views of temporaries are refused by the checker [proj-anywhere]; the
  only thing this backend adds is that rustc would have said the same
  (E0716).
* [rs-float-text] **A float's text comes from the runtime helper, not
  `Display`** (built 2026-09-25). Salvo's rule is Kotlin's [interp-float],
  which Rust's `Display` matches in neither respect: it writes the number out
  in full (`100000000000000000000` for `1.0E20`) and drops the `.0` (`2` for
  `2.0`). `crate::strings::salvo_f64_text` and `salvo_f32_text` rearrange
  `{:e}`'s output — the same shortest round-tripping digits Kotlin's
  `toString` chooses, so only the arrangement differs — into the plain window
  or the scientific form, and answer `NaN` / `Infinity` / `-Infinity` for the
  specials. They take anything that borrows the float (`Borrow<f64>`).
  * Verified against Kotlin's own output on 33 values, including both
    threshold boundaries, the denormal minimum, `MAX`, `1e300`, `1e-300` and
    the f32 cases.
  * **One site**: the `to_str` intrinsic of `Double`/`Float`, which every
    path to text reaches — an interpolated part
    (`format!("{}", crate::strings::salvo_f64_text(d))`), and a container's
    or a struct's `to_str`, which are Salvo fns handed the element's `to_str`
    (`crate::std_core_list::to_str::<f64>(&xs, &mut |__a0_: &f64| crate::strings::salvo_f64_text(*__a0_))`).
* [rs-loop-temp] **A string literal a call's result keeps a borrow of is the
  `'static` literal** (WP-X): at a `Str` parameter the result's roots name
  (`substr("zz", 0, 1)`), the argument is `"zz"`, not `&String::from("zz")`,
  so a pick nested in another pick's default keeps no temporary (rustc's
  E0716 before, where the hoist below did not reach the inner pick).
* [rs-loop-temp] **A borrow of a temporary that outlives its statement is
  hoisted.** Inside a block expression's value (a pick's block,
  `println(substr("hello", 1, 3) ?: "")`) the hoisted temporary is an owner
  of the body, declared at its top and assigned there (`__tmp1__ =
  String::from("hello");`), since the block's value outlives the block
  (2026-11-17, Q3b-2; was E0597). One owner per site: a loop runs its site
  again and reassigns the owner, which rustc refuses while a local from
  outside the loop still borrows the previous value (E0506), so a loop
  (`loop` or `for`) whose body assigns a projection local declared outside
  it refuses such an owner, `rs-loop-temp:loop-owner` (R3, 2026-11-18, the
  guard ROADMAP §0ce agreed; `assigns_outer_proj`). Kotlin runs it. A `for` over a pass *binds* the pass, and a `let` can keep a
  borrow (a view, an optional projection), so a Rust temporary the value
  borrows would die at the end of the statement it was written in (E0716) —
  while the language allows the shape deliberately ("a view of a temporary
  may be *used* within its statement", [proj-anywhere], and a `for` is that
  use) and Kotlin's reference needs nothing. So the temporaries are bound to
  locals in front, which is rustc's own suggestion:
  `let mut __tmp1__ = crate::std_core_list::List__T_TArray_::<i32>(1i32, crate::lent::SalvoArray(vec![2i32]));`
  `let mut __pass__3_: crate::std_core_list::ListIter<'_, i32> = crate::std_core_list::iter::<i32>(&__tmp1__);`.
  * **Which temporaries**: every argument of the call that is **lent and not
    a place**, when the call's result holds a borrow, and those of a view
    the call moves into its result (`filtering(iter(List(…)), …)`'s list,
    P5b). An owned (consumed)
    position needs nothing — a moved value is not borrowed from anywhere —
    and a native container loop needs no hoist at all (the temporary lives
    to the end of the `for` statement there, which includes the body).
  * **A `copy` of a block-valued expression** (an `?:` pick, an `if` value)
    is applied to each non-diverging arm's value *inside* the block
    (`copy_into_tails`, 2026-10-14): `copy(get(make().items, 0) ?: unreachable!(…))`
    binds `make().items`' borrow in the pick's block, and a clone outside
    would reach it after the block drops it (E0597). Not for a union-typed
    block: an arm's value is wrapped into the union there, and a copy of the
    wrap alone leaves rustc no way to name the other arms (E0282).
* [rs-mut-arg-hoist] **A read before a mutation, in one expression** (built
  2026-09-25). Rust holds a read borrow for the whole expression it sits in,
  so a sibling that mutably borrows the same place collides with it —
  `format!("{} {}", b.n, bumped(&mut b))` and `label(&b.tag, bumped(&mut b))`
  are both E0502 — while the language only orders the two
  ([deduce-same-call]: arguments are evaluated left to right, and a read is
  not a consumption), and Kotlin runs them. So the reads are hoisted into
  `let`s in front of the expression, in the order the language already gives
  them:
  * **Interpolation**: when a part lends mutably, *every* non-literal part is
    evaluated into a temp, in order:
    `{ let __part3__ = b.n; let __part4__ = crate::bumped(&mut b); format!("1. {} {}", __part3__, __part4__) }`
    (and `{ let __part15__ = crate::bumped(&mut b); let __part16__ = b.n; format!(…) }`
    when the mutation comes first).
  * **Call arguments**: when an argument (or a call nested in one) lends a
    root mutably, each *other* argument that reads that root is evaluated
    into an `__argN_` first — by value for a moved or Copy position, as an
    owned copy lent for a lent one:
    `{ let __arg9__ = b.tag.clone(); let __arg10__ = crate::bumped(&mut b); crate::label(&__arg9__, __arg10__) }`.
    A statement-position call whose arguments needed this is the same block
    (`{ let __arg3__ = …; crate::std_core_console::println__Str_(&__handle__2_, &__arg3__) };`).
  * **A fresh value holding a `Mut` field lent mutably beside its source**
    (`both(t, copy(t))`, both parameters written into [rs-mut-field]) is
    bound first into a temporary of its own, lent `&mut __argN_`.
  * **One place lent mutably to two parameters** of a call (`both(t, t)`,
    `heal(xs, xs)` over two `List<Mut Player>` parameters: one path a
    prefix of the other) is refused (`rs-mut-arg-hoist:lent-mut-twice`):
    Rust cannot take two `&mut` of it, and Kotlin hands one object to both.
    Disjoint fields of one root (`f(a.x, a.y)`) are two places.
  * **What it will not do**: a read of **mutable data** before a later
    argument mutates it cannot be copied out of the way, because a snapshot
    on Rust against a live handle on Kotlin is exactly the divergence the
    rule exists to prevent. That shape is reported instead, naming the two
    things the program can say — `copy(place)` for the snapshot, or the
    mutating call in a statement of its own [backend-never-wrong].
  * **Cut**: the modes come from the callee's declaration, so a call through
    an **effect member or a fn value** plans nothing and keeps whatever rustc
    makes of it. Covered and proven-pair calls plan nothing either — they
    render their own positions and preamble, and leave no read borrow
    standing.
  * **A lambda argument is not a mutable lend of what its body lends**
    (found with effectful implicits, 2026-10-30, [effect-var]): its body runs
    later, over its own parameters, so the `next(&mut *__a0_)` in a `?Next`
    fill's adapter does not make `taking(iter(xs), 2, |…| …)` hoist
    `iter(xs)` — hoisted, the closure is bound ahead of the call and loses
    the slot type rustc infers its borrowed return's lifetime from
    ("lifetime may not live long enough").

## Unions [rs-union-enums]

* [rs-union-positional] **Every union is an enum; there is no positional `UnionN`** (N17b-3 S7,
  `ABI_REVISION` 2). A declared union is its own enum ([rs-union-enum]), a free set of members is
  one enum in the shared module ([rs-free-enum]), an actor's message set is its effect's message
  enum, and a free set holding borrows (`Mut List<Int> in _ | Str in _`, `Str in xs | Str`) is the
  enum of its bare members generic over its arms' types (`Free_List_Int_Str_…_B<&mut Vec<i32>,
  &str>`: the arm types are the instance's arguments, as a root-generic union's are). A union that
  reaches the emitter with none of these is an internal error, `rs-union-positional:no-enum`
  (`Shared::positional_union`, `ModuleEmitter::ty`), never a different spelling; the run data and
  the examples measure that no accepted program hits it. Where two named unions share a free
  set's arms, the set keeps its own enum (neither is what the arms are spelled as). Examples below
  write a free set's enum as `Free_AB<…>` with variants `V1`, `V2`, …; the generated names are
  the set's ([rs-free-enum]).
* [union-struct-arm] **A struct-like arm is the variant over its struct**: `Node(Tree_Node)` for `Node { left: Tree, … }`
  (the struct is the ordinary `struct Tree_Node`), boxed like a recursive arm where the struct holds the union
  again (`struct_holds`, `enums.rs`): `Node(Box<Tree_Node>)`. A Rust struct variant is a later representation
  change; nothing depends on the spelling.
* [rs-recursive-struct] **A struct that reaches itself through an optional is a boxed record**
  (2026-12-21, [type-no-cycle-optional]): a struct with a field `T?` whose payload lays the struct
  out inline again (`Shared::boxed_struct`: through struct fields, tuples, union arms and type
  arguments; a `Vec` or fn type indirects already) is declared as a record and an alias:
  ```rust
  pub struct LinkRec_ { pub value: i32, pub next: Option<crate::Link> }
  pub type Link = Box<LinkRec_>;
  ```
  Every use of the type names the alias, so a field, a parameter, an `Option<&Link>`, a clone, a
  narrowed read and a list of them need no site of their own: `Option<Link>` is `Option<Box<LinkRec_>>`
  everywhere, and a field read derefs through the box. Only the sites that name the record change: a
  literal is `Box::new(LinkRec_ { … })` (`construct`), and the derived `Clone`, `Debug` and `PartialEq`,
  `Debug` for opaque fields and the wire codec (`impl __Wire_ for LinkRec_`, and one for `Box<LinkRec_>` that
  delegates to it) are on the record. A struct of a mutual pair is boxed when one of its own optional fields reaches
  it, so `Dir { parent: File? }` over `File { dir: Dir }` boxes `Dir` only.
  * The record's `Drop` is iterative: each field that holds the struct again (`next`, `left`, `right`) is
    taken and queued, so a chain of 10^5 drops in a loop. A cycle through two structs drops one level
    per struct (so does a field such as `next: (Link, Int)?` that holds the struct behind a tuple), and the
    derived `Clone` and `PartialEq` recurse one frame per node, as does a generated
    stamp such as `Hashed<self> by auto/`.
  * A record with a `Drop` cannot have a field moved out of it, so a consuming read of a field of one (a
    spread, `{...link, value: 2}`) copies it (`out_of_boxed_record`): the copy of a `next` is a deep clone, and
    a field that cannot be cloned is a rustc error, not a move.
  * A host file builds one with `Box::new(LinkRec_ { … })`.
* [rs-union-recursive] **A recursive union's arms that hold it are boxed**
  (2026-12-31, N13c; [union-recursive]): a variant whose declared payload holds
  the union inline (directly, in a tuple, an optional or a struct's arguments;
  not in a `Vec` or a fn) holds the payload in a `Box`, so the enum has a size
  (`Enums::boxed`):
  ```rust
  pub enum Expr {
      Num(i32),
      Add(Box<(crate::Expr, crate::Expr)>),
      Neg(Box<crate::Expr>),
      Wrap(Box<Option<crate::Expr>>),
  }
  ```
  One box per arm, round the whole payload, rather than one per recursive
  position (`(Box<Expr>, Box<Expr>)`, `Option<Box<Expr>>`): the payload's type is
  then the IR's, so a narrowed name, a tuple read and an `Option` test need no
  deref of their own, and only the sites that build or open the variant change.
  Built with `Box::new` where an arm is made (`arm_built`: a union value, a value
  into a union) and opened through the box where a narrowing binds it
  (`narrow`: `&**__v_`, `&mut **__v_`, `*__v_` by the binding's shape); an ABI
  factory boxes too; the codec encodes what the
  box holds. Every other site that names a boxed variant with a payload
  (a rewrap, a growth, a conversion between unions) refuses,
  `rs-union-recursive:not-yet`, instead of emitting a variant without its box
  (`arm_path`; `arm_path_raw` is for the sites that handle it or read nothing,
  `P(_)`). A narrowing that an arm test justifies destructures even when the
  payload's type is the union's own (`Neg Expr`): read in place, it would be
  the whole value. The recursive reference inside the union's payloads is an
  instance whose view is its own name, an enum by key (`Enums::fits`), so its
  spelling never expands the view.
  A recursive union is never positional (its a free-set enum would not end): a lend
  that would make an instance `positional_only` leaves a recursive one its
  enum (`ir::unions::finish`), a self-reference left unexpanded in a view
  renders as the enum, and a recursive enum's host factory takes each arm's
  declared payload (2026-12-31, N14e).
* [rs-union-enum] **A named union is an enum of its own** when nothing
  makes it positional (2026-12, the named-unions design record N13a1): one `enum` per
  union declaration, declared in its module beside it, with a variant per
  arm named by the arm's tag and holding its payload (a payload-less tag
  holds its unit struct, named by the union that declares it, `Stops_Cancelled_`
  [tag-unit-name]), generic over the declaration's parameters, so
  every instance is one Rust type (`crate::std_core_result::Result<i32,
  String>`) and a subset is its ceiling's enum. The variants come from the
  IR's union tables (`Program::unions`, `IrUnion::declared`), and an IR type
  names the instance (`Ty::Inst`); `ir_emit/enums.rs` decides which.
  An actor effect's message set (`Inventory.Restock | Inventory.Report`,
  keyed `Inventory@message`) has no declaration: its enum is
  `Inventory__Message`, a variant per message holding the message's struct,
  declared beside the effect's `__Msg_` enum; a face's subset is that enum.
  A declaration with literal arms (`type Lit = "x" | "y" | Fst Int`) has a
  variant per *run-time* arm [type-union-arm-identity]: a base's literals
  are one variant, where the first of them is, named by the base (`Str`,
  numbered `Str_2` when another arm has that name) and holding it. A host
  boundary check names the arm by the enum's variant
  (`if let crate::Found::Str(s) = …`), and a host file spells the union
  as its enum (`fn find(&self, key: &str) -> crate::Found`).
  ```rust
  #[derive(Clone, Debug, PartialEq)]
  pub enum Shape {
      Circle(crate::Circle),
      Square(crate::Square),
  }
  crate::lent::lent_by_clone!([] Shape);
  ```
  * **An arm built into a generic parameter spells the arguments.**
    `Result::Ok(a)` handed to `to_str<T, E>` leaves rustc nothing to infer
    `E` from (E0283), so there it is `Result::<i32, String>::Ok(a)`. Only
    there: elsewhere the parameter's type infers them, and a written
    argument could disagree with a lent form (`Arm<String, i32>` where
    `&Arm<&str, i32>` is wanted).
  * **An enum is lent as a reference to it.** A union of borrows whose arms
    are one enum's, each read through a projection of one root (`Num Int |
    Word (Str in src) | Gap (Str in src)`, the borrowed form of `Cell`), is
    that enum borrowed (`Cell in src`) and spelled `&Cell`
    (`enums.rs` `lent_enum`, comparing arms apart from an instance's view, and
    only where exactly one enum has the arms); an enum with `Mut` arms is
    lent as its lent enum instead. A `Rewrap` of an enum into its own borrowed
    form is a borrow of the value, and an owned copy of the borrow is
    the enum's clone.
  * **Per declaration, the same in every program.** A declaration is an enum
    unless it is `Option` (Rust's own), or has tags that do not name distinct
    variants. Where a union has literal arms, a non-literal arm over the
    literals' base joins their variant when it is the only such arm (`"us" |
    Other Str | Code Int` is `enum { Other(String), Code(i32) }`); the
    grouping is `salvo_core::literal::runtime_groups`, the layout every phase
    shares. A root-generic union
    (`type Text(l) = View (Str in l) | Owned Str`, Q29) is an enum generic
    over its arms' types, `enum Text<A_arm0, A_arm1> { View(A_arm0),
    Owned(A_arm1) }`, whose instances name their payloads (`Text<&str,
    String>`, a struct holding one carrying the borrow's lifetime); lent
    whole as any enum is. A declaration with `Mut` arms (`Abc = Mut A | Mut B
    | Mut C`, std's `TakenIn`) is an enum of the owned payloads, and is *lent*
    as its **lent enum**, declared beside it: `enum Abc__Lent<T1, T2, T3> {
    A(T1), B(T2), C(T3) }` at the arms' borrows (`Abc__Lent<&mut A, &mut B,
    &mut C>`; `Enums::lent_of` recognises a union of borrows with the enum's
    arms, read through their qualifiers and tags, a declared parameter
    matching any type variable, and `positional_arm` spells its variants, so
    a free union with those arms is spelled the same; where two `Mut`-armed
    declarations have the same arms neither is chosen, and the union of
    borrows stays a positional a free-set enum): an arm's own borrow can be
    lent as the union, and a `&mut A` is no `&mut Abc`. An arm that is
    itself a `Mut`-armed enum is lent as that enum's lent enum
    (`Wide__Lent<Ab__Lent<&mut A, &mut B>, &mut Q>`), built from the caller's
    place (`Wide__Lent::W(Ab__Lent::A(&mut a))`), narrowed and relent by
    reborrowing each arm (`reborrow_lent`), so a write through the inner arm
    reaches the caller. A union parameter whose arm holds `Mut` elements
    (`Good List<Mut P> | Bad Str`) is lent mutably, as a plain `List<Mut P>`
    is, and a narrowing of an owned union to such an arm borrows `&mut`. A
    `Mut`-armed declaration that writes an arm as a projection itself stays
    positional, and a value that is not the enum itself, lent
    mutably as a whole one (its arms' borrows could not be kept), is refused
    (`rs-union-enum:mut-copy`): it would be lent as a copy. Nothing an instance or a program
    does decides it: a union reaching `Mut`, a lend, a `Mut List`, a host
    signature or a struct a host builds is an enum as well, and an instance
    whose argument is lent is the enum at a borrow (`Result<&mut Chunks,
    FsError>`). So every build and the host project's ABI files (ABI mode
    decides alike) spell one union one way, and a hand-written host file
    meets the generated enum by its variants (`FsError::NotFound(…)`,
    `Result::Ok(…)`, U11). A free union with concrete members is an enum of its member set
    ([rs-free-enum]).
  * **Derives, lent forms and codec as a struct's** [rs-lent] [rs-wire]:
    `Clone, Debug, PartialEq` unless an arm holds a fn or a host value,
    lent as a borrow of the whole (`lent_by_clone!`, `lent_by_ref!` when an
    arm cannot be cloned), and a codec when the wire runtime is mounted and
    every payload has one: one byte for the arm's index, then the payload,
    the positional union's format.
  * **A kept enum parameter is a borrow of it** (`x: &crate::Shape`), on
    fns, effect members and fn types alike, and a kept closure captures a
    copy (`let mut x = x.clone();`). A value that is not the enum (a union
    of borrows, a lent form, an optional of fewer arms) handed to one is
    copied into it, matched by reference arm by arm (`own_into_enum`), and
    the copy lent.
  * **Construction, tests, narrowings and conversions** spell the variant
    where a positional union spells `a free-set enum::Uk` (`ModuleEmitter::arm_path`):
    `crate::Shape::Circle(c)`, `matches!(s, crate::Shape::Square(_))`,
    `match &s { crate::Shape::Circle(__v_) => __v_, _ => unreachable!() }`;
    an optional enum is `Option<Enum>`. A conversion between an enum and a
    positional union of another ceiling is a `match` from one's variants to
    the other's arms by the IR's arm map, so the two representations meet
    by arm, both ways. A narrowing to the enum when it is one arm of the
    storage is that arm.
  * **A structural union with an enum's arms is that enum.** The checker
    reads a structural union and a named union of the same arms as one
    type, so no conversion stands where they meet; the emitter spells a
    structural union whose value arms are exactly one enum instance's, in
    its order, as that instance (`Enums::expand_others`). Positions agree,
    so the value is the same. Arms another instance also has (an enum's or
    a positional union's) are no enum's, and a host's bodiless fn keeps its
    written spelling.
  * **What only a positional union is built for** — unions of borrows of
    a free or legacy union, boundary checks — spells a free-set enum through
    `ModuleEmitter::positional_arm` (a `Mut`-armed enum's lent form spells
    its lent enum there). A
    read-only projection of an enum is a borrow of it, as a struct's is, and
    a mutable one `&mut` of it; a kept optional enum is `&Option<Enum>`, and
    at a kept `T?` its lent form `Option<&Enum>` (`LentAt::lend`), owned
    again (`Own::own`) where a fn takes the owned optional.
  * Std's named unions are enums in every program (`Number`, `Result`,
    `FsError`, `NetError`, `StreamError`, `ArgError`, `Work`, `WaitStep`,
    `PoolWork`, `Target`, `Entry`, `Token`, …), but for the declarations
    above; `Option` is Rust's own.
* [rs-fn-arm] **A fn value held in an arm is the `Arc<dyn Fn>` its variant stores**
  (`Verdict<() -> Int>`'s `Good`): building the arm passes the payload through `fn_arg` at the stored
  position and casts it to the arm's type, so a `let` with no annotation infers the trait object
  (`Verdict::Good(Arc::new(move || …) as Arc<dyn Fn() -> i32 + Send + Sync>)`). Emitter: `MakeUnion`
  in `ir_emit/body.rs`. Run data `named_unions/defects_n23f.sv`, `arm_conversions.sv`.
* [rs-message-union] **A `message[E]` is its effect's message enum, and `message[A, B]` a
  free enum with a member per protocol** [actor-message]: the synthesized named union has no
  declaration, so its instance is the effect's `<Effect>__Message` enum of the arm structs (a
  protocol of one send is the struct), and the free set of several protocols is the enum of
  [rs-free-enum] whose variants hold those enums (`Free_Inventory_Payments_…::Inventory(InventoryMessage)`). A `sent` over
  a set builds a message through each level.

* [rs-free-enum] **A free union is an enum of its member set** (2026-12, the named-unions design record
  N17b-1, the named-unions design record 6.3): one `enum` per distinct set of members, declared once in the
  shared module `free_unions` (`free_unions.rs`; `salvo/free_unions.sv.rs` in a host project's
  ABI files), so a set two modules (or std and a program) use is one Rust type. The enum is
  named from the canonical set (`Free_A_C_6cd877a9`: the members' names in canonical order;
  the hash of the members as written is appended whenever a name is mangled, shortened,
  module-keyed or two members share one), with a variant per member named by the member
  (`A(crate::lib::A)`). It is declared where the text first names it, which can name another.
  ```rust
  #[derive(Clone, Debug, PartialEq)]
  pub enum Free_A_C_6cd877a9 {
      A(crate::lib::A),
      C(crate::lib::C),
  }
  crate::lent::lent_by_clone!([] Free_A_C_6cd877a9);
  ```
  * **Which sets.** `ir_emit/enums.rs` reads the IR's free-union table
    (`Program::unions.free`): a set of two or more members that are concrete, owned and spelled
    with no lifetime (no `Mut` or projection, fn, literal or `Eff`, and no struct holding
    one) is an enum; a set holding a borrow is the enum generic over its arms' types (below),
    and any other set is the internal error of [rs-union-positional].
    A set naming type variables (a row that grows in a generic fn, `...E | Timeout`) is an
    enum generic over them in order of first appearance (`pub enum Free_E_Timeout<E> { E(E),
    Timeout(Timeout) }`, instances `Free_E_Timeout<X>`; its codec is bounded `E: Clone + 'static
    + __Wire_`). At a call that binds `E`, the caller's flat set is a different enum from the
    callee's, so the result is rebuilt arm by arm ([rs-row-grow]).
    A generic struct's own type parameters do not count against it (`Box<T> { value: T }`
    is a member as `Box<Int?>`; the arguments are checked where it is a member). A member that
    is an arm of a named union keeps its tag as a plain user qualifier (`Timeout | Good Int |
    Bad Int`), erased at run time, and its variant is named by the tag.
    A `Reply` (an actor message's answer, so every `message[E]` whose arm takes one) is an
    owned value and may be held: the enum then derives what `Reply` allows ([rs-host-fields]).
    `Enums::expand_others` writes a free union instance, and a structural union with exactly a
    set's members, as `Ty::Inst` of the enum's name, unless a named union instance has the same
    arms (that instance is what they are spelled as); a host's bodiless fn is spelled the same.
    A named instance whose tags are not its payloads' own (`Result<AB, C>`: `Ok`, `Err`) is not
    what a structural `AB | C` is spelled as: a structural union carries no tags, so where such
    an instance and a free set share the arms (a thrown `AB | C` beside a `Result<AB, C>`) it is
    the free set. A structural union of several arms (`ByA Idx(a.str) Int | ByB Idx(b.str) Int`, a
    thrown `Boom | Str`) is a structural set in the IR's tables (`ir::unions::note_tagged_set`),
    an enum like a free set's, except that a named instance with its arms always wins over it.
    The enum is an enum only while its view is its members (`Enums::fits`): a union of borrows
    that is no `Mut`-armed enum's lent form is the set's `_B` enum below.
  * **A set holding a borrow is generic over its arms' types.** `Mut List<Int> in _ | Str in _`,
    `Str in xs | Str` and `Mut ListIter<Int>(qs) | Int` are the enum of their members with the
    borrows taken off (`Free_List_Int_Str_…_B<A_0, A_1> { List_Int(A_0), Str(A_1) }`, derives
    without `Copy`), instantiated at the arms as written (`Free_…_B<&mut Vec<i32>, &str>`), as a
    root-generic union is; a member may be a struct with a lifetime, since the declaration never
    spells it. The IR's tables hold such a union as a structural set (`erase` notes every
    structural union of several arms that is no view, [ir-union-tables]); a `Mut`-armed enum's lent form keeps its lent enum
    (`Enums::lent_of` first).
  * **The named enum's machinery.** It is read as a named union that is not `Mut`-armed
    ([rs-union-enum]): `arm_path` spells `crate::free_unions::Free_A_C_6cd877a9::A`, a kept
    parameter is a borrow of the whole, a narrowing matches the variant, derives and lent forms
    are a named enum's (`Copy` as well when every member is `Copy`). The codec is the
    positional union's, byte for byte: the member's own name ([net-wire-format]
    [union-wire]), then the member, under the type name `(A|B)`, so a Kotlin peer reads it
    as before.
  * **Widening between sets is a rebuild** ([free-widen]): a `match` from one enum's variants
    to the other's by the IR's arm map, as between two named enums.
  * **A member that is a whole union of one arm** (`type Count = Num Int`) is its payload in the
    IR, marked with its declaration (`ir::unions::member_decl`): the member set is an enum when
    the payload may be a member, the variant named by the declaration (`Count(i32)`,
    `B1_Int(i32)`), and the codec writes the declaration's name, never the payload's (`rs-wire`).
  * **Nothing is positional** [rs-union-positional]: the declaration with a projection arm
    (`Text(l)`) is generic over its arms' types, a `Mut`-armed enum is lent as its lent enum, and a
    host factory builds its set's enum.
* [union-arm-reading] Rust: **a value of one arm is its union's enum.** Before emission the
  program's arm nodes are rewritten (`salvo_backend::arms::arm_nodes_as_narrowings`, called from
  `ir_emit::run`): an `UnwrapArm` becomes a `Switch` over the value whose one arm is a
  `Narrow` to the payload, so it is read by value, through `&`/`&mut` or through a recursive
  arm's box exactly as a narrowing is (the value bound to a temporary first unless it is a
  place), and the other arm traps; a `WrapArm` becomes the `MakeUnion` that builds the variant.
  The emitter therefore never meets an arm node. A place narrowed to the arm it is held at
  (`Justification::Held`) is a `match` on the place. A binder written by the program (`is Neg child`, `let Neg child = x`) bound a
  payload the program asked for (`Justification::Held { bound: true }`): it owes what the payload
  owes, and the subject stays whole. A read-only projection read built into an owned arm
  (`k3(k_json)` where `k_json` is a borrowed element) is cloned in the `MakeUnion`, since the
  variant owns its payload.
* [type-union-arm-identity] Arm indices from the IR map 1:1 onto the enum's
  variants (positional over the runtime union's non-`None` arms,
  qualifiers erased; literals collapse [type-literal]).
  * Wrap at boundaries: `Free_…::Vk(code)` — the other type
    parameters come from the annotated `let`, the parameter or the return
    type — wrapped in `Some(...)` when the target union has a `None` arm
    (`return Some(Free_AB::V2(String::from("one")));`).
  * **A narrowed read binds a local** at the top of the branch, named for the
    subject with a counter, reading the arm out of the storage by a `match`
    — a reference into it, or the value for a Copy payload:

    ```rust
    if matches!(result, Free_AB::V1(_)) {
        let mut result_1 = match &result { Free_AB::V1(__v) => *__v, _ => unreachable!() };
        …
    } else {
        let mut result_2 = match &result { Free_AB::V2(__v) => __v, _ => unreachable!() };
        …
    };
    ```

    A nullable repr's pattern carries the `Some` (`Some(Free_AB::V1(__v_))`).
    A narrowed **field** binds `__narrowed__N_`
    (`let mut __narrowed__4_ = match &h.result { Free_AB::V1(__v_) => *__v_, _ => unreachable!() };`)
    [flow-place]. Unlike Kotlin, Rust also unwraps a `T?` narrowed to its
    value arm: `let mut n_1 = n.unwrap();` for a Copy scalar,
    `let mut s = o.as_ref().unwrap();` otherwise — there is no smart cast to
    lean on. Reads of the narrowed name inside the branch are reads of that
    local, borrowed or cloned per position [rs-read-mode].
* [rs-narrow-chain] A narrowing **consumed through a narrowing of it** (`r~5`, the `Report`
  message, of `r~4`, the set a free union holds, of `m`) moves out of every level: each is
  matched by value (`match m { Free::Shop(__v_) => __v_, … }`), as a narrowing of a parameter
  consumed once is, so a linear arm is moved on and never cloned.
* [rs-narrow-mut] A **mutable** use of a narrowed place binds the local
  through the mutable form instead, so it is a `&mut` *into the storage*:
  `let mut p_3 = p.as_mut().unwrap();` for a nullable repr,
  `let mut q_4 = match &mut q { Free_AB::V1(__v_) => __v_, _ => unreachable!() };`
  for a wrapper arm, `match &mut e { Some(Free_AB::V1(__v_)) => __v_, … }`
  for the two composed, `__p_.inner.as_mut().unwrap()` for a field. Every
  site that mutates through the narrowing reads that binding: a `&mut`
  argument (`crate::std_core_list::add_platform::<i32>(&mut *a_5, 9i32)`), the
  base of an assignment target (`let mut r_5 = r.as_mut().unwrap();` then
  `r_5.at = 2i32;`), an intrinsic's `Mut` parameter, an arm's shadow
  [rs-widen-shadow], a handler's state field (`match &mut self.held { … }`).
  Assigning to the narrowed *variable* itself writes its storage, not
  through the narrowing.
  * **A narrowing written through is a mutable use** (2026-11-11): `p.n++`
    or `p.n = …` with `p` narrowed out of a `Mut Inner?` local binds
    `p.as_mut().unwrap()`, found by the body scan's projection writes
    (`written_through`). It was an `&`, which rustc refused. The scan also
    looks inside `Present` now, where an `if`'s tail step sits.
  * **An `is` binding reassigned as a whole is its own copy**
    (`let mut k = s.as_ref().unwrap().clone();`), so the write leaves the
    subject alone, as on Kotlin; through a borrow, the write would reach the
    subject (`*k = …`). A binding both reassigned and written through (or lent
    `Mut`) would have to be the copy and a borrow of the subject at once, so
    it is **refused** (`rs-narrow-mut:reassigned-alias`) [backend-never-wrong];
    Kotlin writes the subject's field and then rebinds.
  * **An owned parameter binds `mut` when `Mut` is reachable by peeling an
    arm** (`pub fn eat(mut o: …)`), or the peel cannot borrow it.
  * **The one refused shape** [backend-never-wrong]: a union-typed parameter
    the frame received **borrowed** (`fn f(o: Ok Mut List<Int> | Err Str)`
    is `&Free_AB<…>`) whose arm is mutated. There is no `&mut` to give and
    nothing can ask for one — a written `=> o: Mut` is refused, since the
    `Mut` is the arm's claim and not the parameter's — so it is **reported**
    ("read-only here … union arm"), naming the remedy (take the payload as
    its own `Mut List<T>` parameter and check the arm at the call site).
    Kotlin compiles and mutates the caller's value here, so this is a real
    divergence closed by restriction on one side; lifting it is a deduction
    question, open in ROADMAP.md.
  * **Why it is a rule and not an optimization**: a read form under a
    mutation is silently wrong. `&mut (p.as_ref().unwrap().clone())`
    compiles, and the mutation lands on the clone — an iterator driven
    through a narrowed handle re-emitted its first element for ever, while
    Kotlin (whose smart cast *is* the storage) advanced. It is the one
    [backend-never-wrong] violation this compiler has shipped (fixed
    2026-09-10); the tests assert the clone-then-mutate shapes appear
    nowhere.
  * `is` lowering ([is-narrowing]): single arm →
    `matches!(subj, Free_…::Vk(_))`; all arms →
    `subj.is_some()` when nullable, `true` otherwise; `is None` →
    `subj.is_none()`; nullable wrappers test `Some(Free_…::Vk(_))` patterns.
  * Re-wraps between reprs ([var-let-infer]): a `match` mapping arms by type
    equality — `(match x.clone() { Free_AB::V1(__v_) => Free_AB::V1(__v_), …, #[allow(unreachable_patterns)] _ => unreachable!("salvo: unreachable union arm") })`
    — with `None => None` when both sides are nullable.
* [when-union-subject] `when` over a subject lowers to the `if`/`else if`
  chain of its arms' tests, each branch opening with its narrowing binding as
  above. An exhaustive Salvo `when` with no written `else` arrives from the
  IR with an explicit `Else` arm ([ir-switch], an `Unreachable` trap), so
  every real arm gets its own `matches!` test and the chain ends in
  `else { panic!("salvo: unhandled union arm at …") }` [when-exhaustive];
  the trap is dead (the checker proved the arms total) but makes the
  exhaustiveness explicit rather than leaving the final arm an untested
  `else`. `if` is an expression, so `when`-as-value needs no extra lowering
  (`let mut w: i32 = if matches!(v, …) { … 1i32 } else if … { … } else { panic!(…) };`).
  The emitter's own `else { unreachable!() }` fallback remains only for a
  future else-less value-switch the IR does not close.
  * An `over` call ([call-over-cells]) arrives as a condition chain of
    `Test`s, the same `if`/`else if` chain; a leaf narrowed to one `Mut` arm
    reborrows it and one narrowed to several holds the arms as borrows
    ([rs-narrow-mut]), so no leaf clones its subject. An owned copy of such
    a narrowing after the call (`let v = u`, `v` reassigned, after `f(u)
    over MAB else { return }`) is `rs-opt-borrow:mut-copy`, as
    for any narrowing.

## Control flow

* [loop-do] [rs-do-while] Rust has no `do … while`, so a `do` loop is the
  IR's flag loop as it stands: `let mut __first__N_: bool = true;` and a
  `loop { if !(__first__N_) { if !(c) { break; } }; __first__N_ = false; … }`.
  `continue` reaches the test at the top. The emitter does not use
  `salvo_backend::do_while`; a `loop { body; if !c { break } }` would need
  every `continue` rewritten.
* [loop-while-value] [rs-loop-value] Rust `while`/`for` are statements, so a
  value-position loop lowers to a block expression with a
  `let mut __loop__N_: Option<T> = None;` result local assigned by the body's
  tail and by `break value`s (assign-then-`break`:
  `__loop__10_ = Some(x);` `break;`); an `else` uses a
  `let mut __ran__N_: bool = false;` flag tested after the loop
  (`if !(__ran__4_) { … }`). The block ends by binding its value,
  `let mut __loop_value__N_ = __loop__N_.unwrap();` when the checked join type
  has no `None` arm, `let mut __loop_value__N_ = __loop__N_;` when the join is
  itself optional, and answering it.
* [var-let-destructure] A **loop pattern** binds the element to an `__elem__N_`
  local and opens the body with one binding per name, read off it:
  `for mut __elem__3_ in rows.iter() { let mut k = &__elem__3_.0; let mut v: i32 = __elem__3_.1; … }`
  (`let mut who = &__elem__10_.name;` for a struct pattern). A non-Copy part is
  a reference binding [rs-borrow-locals] — the one shape that serves an owned
  element *and* a borrowed one — and a Copy part is copied out. A native Rust
  pattern in the header cannot do both: `mut k` opts out of match
  ergonomics, so it moves out of a shared reference (`E0507`). A name the
  body **assigns to** takes a value of its own (`let mut a: i32 = __elem__14_.0;`).
* [expr-if-else-none] `if` is an expression in both languages; a missing `else`
  on a value-position `if` emits `else { None }` (the branch values carry
  `WrapOption` coercions). Statement-position branches emit their tails as
  statements, and the `if` statement ends with `;`.
* [when-condition] [rs-when-cond] Rust has no subject-less `match`, so a
  subject-less `when` lowers to the `if`/`else if`/`else` chain it is
  (`if (n < 0i32) { … } else if ((n) == (0i32)) { … } else { … }`). The
  mandatory `else` makes the chain total, so nothing needs the `else { None }`
  filler of [expr-if-else-none] and no `unreachable!()` arm is generated.
* [loop-while-is] `while x is T n` is a `loop` that tests at the top and
  re-binds per iteration:
  `loop { if !(x.is_some()) { break; }; let mut n = x.unwrap(); … }`; a
  non-place subject is bound first, inside the loop [rs-is-hoist].
* [rs-inc-dec] Rust has neither `++` nor `--` [op-inc-dec], so both are
  blocks over a wrapping step [rs-op-wrap]:
  * postfix answers the old value:
    `{ let mut __old__5_: i32 = i; i = i32::wrapping_add(i, 1i32); __old__5_ }`
    (also the statement form, whose value is discarded);
  * prefix answers the new one: `{ i = i32::wrapping_add(i, 1i32); i }`.
* [rs-interp-to-str] A non-native interpolated value [interp-to-str] is
  wrapped in the `to_str` the checker resolved: an `intrinsic` one goes
  through its lowering (a float's [rs-float-text]), a declared one is an
  ordinary call on a borrow (`format!("{}", crate::to_str(&p))`). A derived
  struct [interp-struct] has a stamped Salvo `to_str` that appends its
  fields one by one (`format!("x: {}", value.x)`) — *not* `{:?}`, which would
  quote strings and so disagree with Kotlin. A container's is std's Salvo
  `to_str`, handed the element's
  (`crate::std_core_list::to_str::<String>(&names, &mut |__a0_: &String| format!("{}", __a0_))`).
* [qual-retype] [ir-retype] [rs-widen-shadow] A re-typing emits nothing of its own
  (qualifiers are erased, and so is `Mut` on this backend, so `IntoMut`
  [var-drop-assign] renders the value): the IR's `Retype` statement is
  spelled by `salvo_backend::retype::spell_as_narrowings`, as the `Narrow`
  of the local it binds where it binds one, and as nothing otherwise, so a
  `Mut` drop's `DropMut` step is the nothing every later read renders. A
  `::=` with a written type or the bare form is an assignment of the
  converted value, emitted as any assignment is: `s ::= Str` on a `s:
  NonEmpty Str | Str` is `s = Free_AB::V2((match s.clone() {
  … }))`, the collapse entering the union's `Str` arm. Where it *peels a wrapper arm* after
  an arm test (`if nested is Good { nested ::= -Good … }`), the branch opens with
  the test's ordinary narrowing binding of the subject
  (`let mut nested_7 = match &nested { Free_AB::V1(__v_) => __v_, _ => unreachable!() };`),
  a reference into the storage, so reads of the subject and any nested
  `when` see the inner value (`if matches!(nested_7, Free_AB::V1(_)) { … }`).
  * **When the peeled payload is mutated** the binding is the mutable form
    (`let mut c_9 = match &mut c { Free_AB::V1(__v_) => __v_, _ => unreachable!() };`),
    so a mutation inside the branch reaches the storage and survives the
    branch, as Kotlin's cast of the storage does. [rs-narrow-mut] carries
    the whole set of mutable sites and the one shape still refused.
  * A re-typed *projection* (`h.result ::= -Good` after `if h.result is Good`)
    tests the field in place (`if matches!(h.result, Free_AB::V1(_))`)
    and binds `__narrowed__N_` (or the re-typing's `__retyped__N_`) where the
    branch reads it [flow-place].
  * Without the narrowing the emitted code would compile and be **wrong**: a
    nested test would scrutinize the outer wrapper, whose arm 0 is the one
    the outer test already took, making the second inner branch dead code.
* [fn-effects] [rs-fn-effect-params] A fn type's effects are **leading
  `&E` handle parameters** of the closure [rs-handle]: `(s: Str)
  [Logger] -> Str` renders as
  `&mut dyn FnMut(&crate::Logger, &str) -> String`, a lambda takes the
  handle as its first parameter (`&mut |mut __leff0_, mut s| -> String { __leff0_.log(…); … }`),
  and the call passes the handle first. Nothing is captured, which is what
  lets the value cross a call that borrows the same effect value.
  * Inside a lambda body an effect resolves to the lambda's *own* parameter
    (`__leff0_`): a parameter shadows the enclosing fn's handle rather than
    capturing it.
  * [effect-member-overload] **An effect's member as a value** (an implicit
    it fills, or `E.m` written at a fn-typed position, R10 D3) is the one
    closure that captures a handle: the value carries its handler, so its
    type has no handle parameter, and the IR hands the emitter an ordinary
    `Lambda` calling the member through the captured instance —
    `crate::render(p, &mut |mut __m0_| -> String { fmt.to_str(__m0_) })`, with
    `fmt: &crate::Fmt` (or a `use`'s `__handle__N_`) borrowed by the closure.
    A handle is a shared `&E`, so the borrow coexists with the callee's own
    use of the same effect. Nothing Rust-specific was needed.
  * A **named fn** passed by value gets an adapter closure taking the
    *expected* handles and forwarding the ones it declares
    (`|__e0_: &crate::Logger, __a0_: &str| crate::shout(__e0_, __a0_)`) — a
    pure fn is handed them and ignores them
    (`|mut __fx0_, mut __a0_| -> String { crate::plain(__a0_) }`, the variance
    rule).
* [rs-exit-splice] **No code is owed at a block's exits** today, so nothing
  is spliced: the `defer` statement was removed from the language
  (2026-09-10), and a pass with a `close` is closed by the program itself
  [linear-group]. A release the program writes is ordinary code before the
  exit it guards, and a throw re-raised after it needs nothing
  (`crate::close_file(console, h);` then
  `let mut n: i32 = (match crate::parse(console, line) { … => return std::ops::ControlFlow::Break(crate::trace::Thrown { msg: __m_.msg, trace: __m_.trace.push(…) }) });`).
  Were the compiler to owe exit code again, Rust has no `finally` and a
  `Drop` guard cannot stand in (a release consumes its handle, so the guard
  would have to own it for the rest of the block): it would be emitted at
  every exit. The known divergence from Kotlin's `finally` lowering stands
  for such code (accepted, user decision 2026-09-04): a panic unwinds past
  it [kt-exit-finally].
* [throw] [rs-throw-controlflow] A fn declaring `[Throw<M>]` returns
  `std::ops::ControlFlow<crate::trace::Thrown<M>, T>` (`T` is `()` for a `None` fn) — the message
  and its trace [rs-trace-thrown] are `ControlFlow`'s `Break` payload, so the propagation falls out of
  the design rather than being imposed on it. `Throw` is filtered out of the
  effect *parameters* (it is a return shape, not a capability), and the
  effect declaration itself emits no trait: it has no handlers to implement.
  * `throw(m)` is `return std::ops::ControlFlow::Break(crate::trace::Thrown::start(m, ELEMENT));` — no
    handler, no dispatch, and one allocation, the trace's first node, on the failure path. `return v` becomes
    `return std::ops::ControlFlow::Continue(v);`, and a `None`-returning fn
    ends with `return std::ops::ControlFlow::Continue(());`.
  * A call that may throw is unwrapped by an explicit `match`, always:
    `(match crate::parse_port(config) { std::ops::ControlFlow::Continue(__v_) => __v_, std::ops::ControlFlow::Break(__m_) => return std::ops::ControlFlow::Break(crate::trace::Thrown { msg: __m_.msg, trace: __m_.trace.push(ELEMENT) }) })`.
    That is an *expression*, so it works in argument position with no
    hoisting, and the same shape serves inside a `try` (where the break
    arm transfers to the label) and where the message must be wrapped into
    a union arm.
  * [test-body-throw] A test body that throws more than `Failure` reaches the emitter as a `try`
    whose `Err` arm is switched over the row, each member thrown as a `Failure`: the nodes above,
    with no rule of the backend's own.
  * **A fn value that may throw** (its fn type declares `[Throw<M>]`,
    2026-10-20) is a `&mut dyn FnMut(…) -> std::ops::ControlFlow<crate::trace::Thrown<M>, T>`:
    `Throw` is filtered out of its effect parameters as from a fn's, a call
    of it takes the `match` form above (to the innermost `try`, or out of a
    fn that declares the throw), a lambda in such a slot answers
    `Continue(v)` and leaves with `Break(m)` on a throw, and a named fn
    passed into one is a forwarding closure answering its `ControlFlow`.
    A lambda whose slot cannot throw has no `Throw` to propagate.
  * [throw-row] **The break arm rebuilds the message into the landing row**
    (`propagate`, `into_union`): a member is wrapped into its arm of the caller's
    row, a smaller row is rewrapped member by member (`Free_AB<A, B>` into
    `Free_AB<A, B, C>`). A generic callee's row (`[Throw<...E>]`) is substituted at
    the call's type arguments first, so `__m_` is read as the row the call binds.
* [error-trace] [rs-trace-thrown] **A failure is a `crate::trace::Thrown<M>`**: the message
  (`msg`) and its `crate::trace::Trace` (`trace`), from the runtime file `trace.rs`, mounted with
  any program that throws or holds std's `Result`.
  * A `Trace` is `Option<Arc<Node>>`, newest element first: immutable, so `Clone` shares it and two
    copies that rethrow independently do not disturb each other. An element is the constant
    `&'static str` the compiler writes [error-trace-element] (`"called\u{1f}main:9:12\u{1f}main/load"`);
    a site costs no table and no object. `Drop` walks the list iteratively, so the trace of a deep
    recursion cannot overflow the stack.
  * `throw(m)` is `Thrown::start(m, ELEMENT)`; `throw(m, cause = r)` is
    `Thrown::start_with_cause(m, ELEMENT, &trace)`; `r ?: throw(_)` is
    `Thrown::continued(m, &trace, ELEMENT)` [error-trace-continue], where `trace` is the narrowing's
    trace local or the `Result`'s hidden field (`__trace_()`) [rs-trace-hidden-field]. A call's
    `Break` arm adds the call's element with one `.push(`; a `try`'s adds its `caught` element as it
    builds the `Err`. A throw or a call with no site (the test harness's own) keeps the trace as it is.
  * **The success path gains nothing**: the `Continue` arm of a call is the value, as before.
  * [error-trace-returned] [rs-trace-returned] **A returned `Result`** is
    `(<value>).returned_(ELEMENT)` (the IR's `Returned`), a method generated beside `with_trace_` that
    pushes the element onto the trace of an `Err` (an empty trace starts there) and leaves an `Ok` as it is.
  * **Size**: a throwing fn's `ControlFlow` grows by 8 bytes when the value is smaller than the
    message (`()` or an `Int` beside a `Str`), by 16 when both are small (an `Int` message), and not
    at all when the value is a `Result`, a list or any larger type (measured with `rustc -O`).
  * **Bounded** [error-trace-element]: a push beyond 64 elements rebuilds the outer part over the
    shared 16 innermost nodes (O(64) per push), counting the dropped elements; a chain of causes is
    stored flat, each cause's own elements with its causes stripped, the 16 newest kept and the rest
    counted. `Trace::parts` flattens a trace for std's reader (`error_trace_of_parts`, which builds
    the nested `ErrorTrace`), so the structs are built in Salvo, once for both backends
    [error-trace-read].
* [error-trace-store] [rs-trace-hidden-field] **The `Err` of std's `Result` holds the trace as a
  second field**: `Err(E, crate::trace::Trace)`, and no other enum has one.
  * `Trace`'s `PartialEq` is always true and its `Debug` prints nothing, so the derived equality,
    hashing, ordering and printing of `Result` ignore it.
  * A pattern that reads the payload skips it (`Err(__v_, ..)`); a test reads nothing of it. An `Err`
    written by hand, a factory's, a host file's (`Result::err(x)`, generated beside the enum) and a
    decoded one are built with `Trace::none()`.
  * **Carried** where an arm is rebuilt into another `Result` (a widening, a lent form, a copy, a
    generic instance's conversion): the source pattern binds `__tr_` and the target arm is built
    with `__tr_.clone()`. A narrowed `Err` used whole as its `Result` is rebuilt from the payload and
    given the trace the narrowing bound: `(<rebuilt>).with_trace_(<trace local>.clone())` (the IR's
    `CarryTrace`; `with_trace_` is generated beside `__trace_`). **Dropped** where the target is no `Result` (the free union `Ok T | Err E`).
  * **A narrowing that binds a trace** [error-trace-store] reads `(r).__trace_()` into its local on the
    line before the narrowing, which may move the payload out of `r`.
  * [error-trace-wire] The generated wire impl encodes the payload only and decodes an `Err` with no
    trace, so only a remote proxy (which encodes) drops it; an in-process send moves the value.
* [throw-try] [rs-try-label] `try { ... }` is a **labelled block**
  (`('tryN_: { ... })`), not a closure. A closure would have to capture the
  fn's effect parameters and any local the body mutates — an exclusivity
  trap; a labelled block captures nothing.
  * Every may-throw call in the body takes the `match` form above with the
    break arm leaving the label with the outcome's thrown arm
    (`break 'try1_ crate::std_core_result::Result::Err(__t_.msg, __t_.trace.push(CAUGHT))`, wrapped further
    when the thrown arm is itself a union: the member's variant inside `Err`).
    The body's tail is wrapped into the `Ok` arm (`Result::Ok(…)`); a body that
    always leaves still needs a value for the block, which the checker made
    `Ok None` [throw-try]. The outcome is std's `Result` enum
    [rs-union-enum]: its module is emitted with any program that holds a
    `Result`, even where only a `try` makes one.
  * Nesting needs no token: the label decides where a `break` lands
    (`'try3_` around `'try4_`), so an inner delimiter cannot swallow an
    outer throw [throw-try-innermost].

## Qualifiers

* [is-qualifies] Each predicate qualifier's `qualifies` fn emits as a
  top-level `pub fn Q__Subject_qualifies(...) -> bool` [rs-fn-mangling]; a
  predicate `is` check becomes a call (`if crate::Positive__Int_qualifies(n)`,
  multiple qualifiers `&&`-chain). Parameters follow the ordinary modes
  [rs-borrows] (`person: &crate::Person`, `mut int: i32`).
* [qual-field-override] Field-override accesses read the value out of
  the declared representation, bound once where the claim applies:
  `let mut __claimed__1_ = person.surname.as_ref().unwrap();` for a `T?` field
  claimed `T` (the cast-and-assert of [qual-field-override]; a wrong
  override panics on `unwrap`).
* [rs-fn-mangling] Rust has no overloading: every overload a module emits
  gets its own name by the shared rule [fn-emit-name] (`full_name__Person_`,
  `full_name__SurnamePerson_`, `next__Countdown_`), at its declaration and at
  every call. Kotlin follows the same rule for a different reason — it *has*
  overloading, and would resolve by its own lattice [kt-fn-mangling].
* [implicit-param] [implicit-resolve] An implicit parameter emits as an
  ordinary trailing parameter, rendered like any fn-typed one:
  `cmp: &mut dyn FnMut(&T, &T) -> i32` [fn-contract]. The call site passes
  what resolution found — a resolved default as an adapter closure with
  typed parameters (`&mut |__a0_: i32, __a1_: i32| crate::plus(__a0_, __a1_)`,
  since a fn item is not a closure), an intrinsic default as its lowering
  inside the adapter [implicit-intrinsic], a forwarded one as a reborrow
  (`&mut *cmp`), an override as the written value (adapted the same way
  when it names a fn).
  * A `fns` group emits nothing [implicit-group]: it never was a value, so
    there is no struct and nothing boxed; its members are trailing
    parameters like any implicit.
  * A **kept-`Mut`** parameter of an implicit position is rendered `&mut T`,
    and the adapter reborrows it into the callee
    (`&mut |__a0_: &mut Vec<i32>, __a1_: i32| crate::std_core_list::add_platform(&mut *__a0_, __a1_)`).
    A callee wanting `&T` takes the same value (`&mut T` coerces); one
    wanting it owned clones.
  * Every fn-typed parameter is `&mut dyn FnMut(..)` — **`dyn`,
    uniformly**: an effect member's fn parameters land in a trait used as
    `dyn` [rs-effects], where `impl Trait` in argument position would cost
    object safety, and forwarding has to compose in every direction (a
    member forwarding to a plain fn would otherwise hand a `dyn` value to an
    `impl` parameter). The cost is an indirect call, which every effect
    member call already pays.
  * A member's trait method, every handler's implementation of it, the
    handle's forwarding method and the generated host skeleton all render
    through the same member-parameter code, so they cannot disagree.
  * [effect-args-hoisted] An argument that calls a fn value or implicit the
    *same* call goes through is evaluated into an `__argN_` first, or the two
    `&mut` borrows of the closure overlap (`E0499`):
    `return { let __arg1__ = f(x); f(__arg1__) };`, and a recursive call
    forwarding its own implicit
    (`{ let __arg1__ = crate::sum(&crate::lent::SalvoArray(vec![1i32]), &mut *add); add({ … }, __arg1__) }`).
    Only that argument is hoisted, so it is evaluated ahead of the arguments
    written before it: an open divergence from left-to-right order when
    those have effects (`f(noisy(1), f(noisy(2), x))` prints `noisy 2`
    first here and `noisy 1` first on Kotlin).
* [effect-handler-generics] A generic handler is constructed **at** a type:
  the `use` binds the instance with its instantiation written,
  `let mut __use__1_: crate::Drop<i32> = crate::Drop::new();`, from the type
  arguments the checker resolved for the site — written even where rustc
  could infer them, since the case that needs them most (a handler with no
  constructor argument) leaves nothing to infer from. The handler's type
  parameters are bounded `T: crate::lent::Own + Send + Sync + 'static`,
  since the instance sits in an `Arc` [rs-handle].
  * A type parameter **no field mentions** gets a
    `__phantom_T_: std::marker::PhantomData<T>` field, initialized in `new`.
    A handler is a behaviour, and a generic one need hold nothing; Rust
    insists every parameter be used (`E0392`).
* [rs-fn-param-convention] A lambda passed into a fn-typed parameter binds
  its parameters the way the **callee's declared fn type** renders them,
  not the way the lambda's own annotation would: the callee fixes the
  calling convention, and its declaration is the only thing both sides can
  agree on. `f: (T) -> U` declares `FnMut(&T)` — a type variable is never
  known to be `Copy` — so even an annotated `(n: Int) -> …` lambda binds by
  reference. The lambda is emitted with **untyped** parameters
  (`&mut |mut n| -> i32 { i32::wrapping_mul(*n, 3i32) }`) and rustc takes
  their types from the `&mut dyn FnMut` it coerces to; a Copy scalar read
  out of one is dereferenced where a value is needed (`*n`).
  * **An implicit parameter's position follows the same rule.** A kept
    non-`Mut` position whose type is not a Copy scalar renders `&T`:
    `?Ordered<T>` is `&mut dyn FnMut(&T, &T) -> i32`, the body's `cmp(a, b)`
    passes the references, and the adapter that fills the position bridges
    to the resolved fn's own mode (cloning out of the borrow where that fn
    owns its parameter, which is free for a scalar):
    `crate::bigger::<String>(&(a).to_string(), &(b).to_string(), &mut |__a0_: &String, __a1_: &String| …)`
    (kept `Str` parameters are `&str`, which a `&T` at `T = Str` cannot
    take without a copy [rs-str-borrow]).
    The same bridging applies to a value written at the call site
    [implicit-override]: a named fn gets the adapter, a lambda binds its
    parameters under the position's convention.
* [rs-cmp-groups] [cmp-groups] The canonical comparison/equality/hashing
  implementations are the host's own operations. `cmp` is
  `(Ord::cmp(&(a), &(b)) as i32)` — `Ordering` is a fieldless `#[repr(i8)]`
  enum whose discriminants *are* the sign convention Salvo's `cmp` answers,
  so the cast is the whole lowering — written as a path call so it works
  whether the argument arrives owned or borrowed. A comparison operator
  never reaches these when it resolved to std's intrinsic `cmp`/`eq` at a
  basic type: the IR writes that as an `Op` [ir-op] [op-order], rendered
  `(a < b)`, `(n == 0i32)`. The selected declaration decides, not the operand
  types (B3.3c, R10 D1): `a < b` on two `Int`s through an enclosing `?cmp` is
  the call through the parameter, `(cmp(a, b) < 0i32)`. `eq` is `==` (`((n) == (0i32))`) where a call is
  written or passed as a value. A `Str` is compared and
  hashed as `str` (`(&a[..] == &b[..])`), which is byte-wise UTF-8 and
  therefore code-point order [kt-ordered] — no runtime helper needed on
  this side.
  * [obligation-by] A member **stamped** by a `by` clause is an ordinary Rust fn
    whose body is the unrolled Salvo: `pub fn eq__Point_Point(a: &crate::Point,
    b: &crate::Point) -> bool` compares `a.x` with `b.x`, then `a.y` with `b.y`.
    Calls, adapter closures and `cmp = Point.cmp` values all reach it as a
    named fn, so nothing in this backend learns the member was not written by
    hand — and it takes part in overload mangling like any other body-bearing
    fn. The identities of a `List` or a tuple [col-hashed-ordered] are Salvo
    (`eq`/`cmp` in `std/core/list` and `std/core/basic` [op-unique-shape],
    `hash` in `std/core/compare`), not lowerings; `mix_hash` is Salvo too.
  * [cmp-hash-values] `hash` is a block expression holding its own
    `std::hash::DefaultHasher`:
    `{ let mut __h_ = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(v), &mut __h_); (std::hash::Hasher::finish(&__h_) as i64) }`
    (`&s[..]` for a `Str`). One hasher per call, so a `hash` nested
    inside another one is still well-defined, and the value is this host's —
    Kotlin's `hashCode()` answers something else by design.

## Effects [rs-effects]

* [effect-decl] An effect emits two traits and a handle struct
  [rs-handle]: `__Stateless_E_` (`&self` members, `Send + Sync`) and
  `__Stateful_E_` (`&mut self` members, `Send`), which handlers implement, and
  `E`, which everything else receives. The throw effect is the exception:
  it emits nothing, since it has no handlers [rs-throw-controlflow].
* [effect-args-hoisted] Two effectful calls in one expression need no hoist:
  a handle parameter is a shared `&E`, so both borrow it at once
  (`crate::roll(&__handle__4_), crate::roll(&__handle__4_)`). The hoist that
  remains is the fn-value one in [implicit-param].
* [effect-handler] Handlers emit as `pub struct H<..> { ctor-params,
  state, __dep0, … }` + `impl H { pub fn new(ctor-params, deps) -> Self }`
  (state fields initialized from their declared defaults) +
  `impl crate::__Stateless_E_ for H` or `impl crate::__Stateful_E_ for H`.
  Handler member bodies access ctor params, state and dependencies through
  `self.` (`self.t = i32::wrapping_add(self.t, 1i32);`,
  `self.__dep0_.log(…)`). An `intrinsic handler`'s member bodies come from
  `intrinsics::handler_member` instead, same shape. A *dependency* is a
  `__depN_: E` handle field and a trailing `new` parameter — see
  [rs-handle].
* [kt-effect-params]-equivalent: a fn's effects become leading parameters
  `name: &E<...>` [rs-handle], each **named for the effect** (`console`,
  `logger`; a second instance of one effect `random__1`):
  `pub fn draw(random: &crate::Random<i32>, random__1: &crate::Random<String>) -> String`.
  Effect member calls dispatch through the parameter
  (`random.next_random()`, `logger.log(step)`), and callee dependencies
  thread as arguments — the parameter as it is, `&__handle__N_` for a handle
  `use`d in the current scope
  (`crate::draw(&__handle__4_, &__handle__6_, &__handle__2_);`).
  * [effect-var] **An effect variable is a type parameter** with the
    default `Clone` bound, and its one leading parameter is `e: &E`: `pub fn
    drain<T, E: Clone>(e: &E, items: crate::lent::SalvoArray<T>, each: &mut dyn FnMut(&E, T))`.
    A call names the pack type in the turbofish and passes the pack: `&()`
    for none, the handle for one, a tuple of handles (`&(console.clone(),
    tally.clone())`) for several. A closure's effect parameters are rendered
    at the slot with the call's substitution (`closure_params_at`), so `&E`
    there is the pack type; a lambda binds each effect out of its pack, and a
    pack adapter around a computed value is a `move` closure in a block that
    evaluates the value first (`fn_arg`). `eff[E]` of the fn's own variable
    renders as `E`, and `use` over it is the pack itself.
  * [deduce-syntax] **Effect member parameters follow the member's own
    written deduction clause**: consumed (`=> !s`) is by value, kept `Mut`
    is `&mut T`, kept plain is `&T`, Copy scalars and variadics by value
    (`fn log(&self, m: &str);`,
    `fn report(&self, what: String, done: crate::scheduler::SalvoReply);`).
    A member has no body to infer from, so [decl-explicit] makes the clause
    mention every non-Copy parameter — the clause *is* the contract. The
    trait methods, every handler's implementation, the handle's forwarding
    method and the argument rendering at call sites all read the IR's mode
    for that parameter, because a disagreement between any two of them is a
    rustc type error — and it is decided on the *effect's* parameter type,
    so a `T` position stays `&T` in a handler of `Store<Int>`. Member fns
    with their own generic parameters are a codegen error (`dyn` traits
    cannot have generic methods) [backend-never-wrong].
  * [effect-member-overload] **An overloaded member name is suffixed** by its
    parameter types [fn-emit-name] (`close__InStream_`, `close__OutStream_`) —
    Rust cannot overload a trait method at all. The name comes from
    `salvo_core::effect_member_name`, so the traits, every handler impl, the
    handle's forwarding method, the host skeletons and the call sites cannot
    disagree, and the Kotlin backend picks the same names. A call site emits
    the overload the checker resolved, as the IR records it.
* [effect-use] `use Handler(...)` binds the instance and then its handle:

  ```rust
  let mut __use_3: crate::TickingClock = crate::TickingClock::new();
  let __handle_4 = crate::Clock::locked(__use_3);
  ```

  (`shared` for a stateless handler), and the handle serves the effect for
  the rest of the scope [effect-scope]; ctor arguments are values (a `use`
  argument is a move, [deduce-infer]), and a generic handler's instantiation
  is the annotation [effect-handler-generics]. See [rs-handle].
* Which handle a call threads is the IR's: each effectful call names the
  effect instance it uses, already resolved to the parameter, the `use`
  local or the module-level `use` [rs-mod-use] in scope.

### Every binding is a handle [rs-handle]

One shape for every effect, keyed on statefulness and named after the effect
(user decisions 2026-09-28, ROADMAP §2b; COMPLETED.md's "One shape for
effects" keeps the history).

* **An effect emits two traits and a handle.** The traits are what handlers
  implement, and their names are the mangled ones; the handle **carries the
  effect's name** — it is what a reader of the output sees on every fn
  parameter, `use` binding and dependency field:

  ```rust
  pub trait __Stateless_Logger: Send + Sync { fn log(&self, m: &str); }
  pub trait __Stateful_Logger: Send          { fn log(&mut self, m: &str); }

  pub struct Logger { inner: __Inner_Logger }
  pub enum __Inner_Logger {
      Shared(std::sync::Arc<dyn __Stateless_Logger>),
      Locked(std::sync::Arc<std::sync::Mutex<dyn __Stateful_Logger>>),
  }
  impl Clone for Logger { … }                           // an `Arc` bump either way
  impl Logger {
      pub fn shared<__H: __Stateless_Logger + 'static>(inner: __H) -> Self { … }
      pub fn share_shared(inner: std::sync::Arc<dyn __Stateless_Logger>) -> Self { … }
      pub fn locked<__H: __Stateful_Logger + 'static>(inner: __H) -> Self { … }
      pub fn share_locked(inner: std::sync::Arc<std::sync::Mutex<dyn __Stateful_Logger>>) -> Self { … }
      pub fn log(&self, m: &str) {
          match &self.inner {
              __Inner_Logger::Shared(h) => h.log(m),
              __Inner_Logger::Locked(h) => h.lock().unwrap().log(m),
          }
      }
  }
  ```

  The handle's members are **inherent `&self` methods** dispatching on the
  arm, so a fn declaring `[E]` takes `e: &E` — a shared borrow, which also
  means two handles of one instance in one call never conflict. Generic
  exactly as the effect is (`pub struct Random<T: 'static>`); a generic
  instance's type arguments come from the binding's annotation
  [effect-handler-generics]. Emitted for **every** effect, actor effects
  included, used or not. Members with their own generics are skipped as the
  traits skip them. A mutable-lending member is dispatched through both arms
  [rs-loc]: it lends from a *parameter*, never from handler state, so the
  borrow outlives the guard legitimately.
* **Statefulness decides the arm** — `salvo_core::handler_is_stateful`, the
  one predicate both backends and the deadlock graph read, off the
  declaration: a `state` field; a member that mints a `replyto` (the parked
  table is state the mint writes); a fn-typed constructor parameter (a
  stored callback, and a lambda may mutate what it captured); a platform
  handler without `threadsafe`. An `intrinsic` handler is trusted stateless.
  The generated actor fields (`__addr_`, `__parked_`) do not count: the actor
  body owns the instance and writes them itself, so an actor handler with no
  state fields is `Shared` like any other. A **stateless** handler
  implements `__Stateless_E_` with `&self` members and is shared as
  `Arc<dyn …>` with no lock; a **stateful** one implements `__Stateful_E_`
  with `&mut self` and sits behind `Arc<Mutex<_>>`. Stateless by
  construction: the send stub `__Stub_E_` (so a send through a `use addr`
  binding blocks only on the mailbox, never on a lock another sender holds
  while blocked on that mailbox), the mixed handler's façade `__Fac_H_` (so a
  caller waiting on the servant holds nothing), intrinsic handlers,
  `threadsafe` hosts. A generic handler's parameters carry
  `crate::lent::Own + Send + Sync + 'static`, since the instance sits in an `Arc`;
  every Salvo type satisfies them (a `use` at the enclosing fn's type
  variable is refused, below; rustc's E0277 before, even at an owned `T`).
* [rs-handle] **A `use` of a handler at the enclosing fn's type variable is
  refused** (`rs-handle:generic-use`, WP-X): the handler's type arguments
  must be `Send + Sync + 'static`, which a generic body's `T` is not known to
  be (it may be a borrow of the caller's places). A handler whose generics
  are erased is not concerned; the Kotlin backend runs it.
* **A `use` is the handle**: the instance is bound, then wrapped —
  `let mut __use__1_: crate::std_core_console::__Platform_StdConsole_ = crate::std_core_console::__Platform_StdConsole_::new();`
  `let __handle__2_ = crate::std_core_console::Console::shared(__use__1_);` — and the
  handle is what everything downstream receives. A multi-face handler is one
  `Arc` (of a `Mutex` when stateful) and one handle per face:

  ```rust
  let __use_3 = std::sync::Arc::new(std::sync::Mutex::new(crate::std_fs_mem::MemFs::new()));
  let __handle_4 = crate::std_fs::Fs::share_locked(__use_3.clone());
  let __handle_5 = crate::std_stream::Streams::share_locked(__use_3.clone());
  ```

  so a **stateful multi-face handler is one lock behind several effect
  types**. A handler's `init` runs inside its `new`
  (`let mut __s_ = Self { … }; __s_.init(); __s_`), before the handle wraps it;
  an actor's is its first message instead [rs-actor]. A `use addr` of a
  plain effect binds the value (an `eff[E]` *is* `E`); of an actor effect,
  `crate::E::shared(crate::__Stub_E_::new(addr))`.
* **A fn declaring `[A, B]`** is `fn f(a: &A, b: &B, …)`, one parameter per
  effect in the order the IR lists the fn's effects — inherited effects
  (from fn-typed parameters, [fn-effects]) first, then the written list — and
  a call passes `&__handle__N_` for a local handle, `&self.__depN_` for a
  handler's dependency, the parameter itself for a parameter
  (`pub fn interception(logger: &crate::Logger, clock: &crate::Clock)`,
  called `crate::interception(&__handle__6_, &__handle__4_);`).
* **A dependent handler** ([effect-handler-deps]) holds one `__depN_: E<…>`
  field per declared dependency, in declaration order and whatever the
  dependency's kind — plain, actor effect (a handle over the send stub), or
  generic instance (`Store<i64>`, or `<T>` for a generic handler) — taken as
  trailing `new` parameters:

  ```rust
  pub struct Stamped { __dep0: crate::Logger, __dep1: crate::Clock }
  impl crate::__Stateless_Logger for Stamped {
      fn log(&self, m: &str) {
          self.__dep0.log(&format!("[t={}] {}", self.__dep1.now(), m));
      }
  }
  ```

  Members reach them through the handle's `&self` methods, so a
  **stateless** dependent handler stays stateless. A `use` clones the
  scope's handles into `new` (`crate::Stamped::new(logger.clone(), clock.clone())`)
  whether the effect arrived by a `use` in the same function or through the
  enclosing *signature* ([actor-spawn-inherit]: the parameter is the handle); a
  `with` item is a private instance behind its own handle
  (`crate::Stamped::new(__handle__6_.clone(), crate::Clock::shared(crate::FixedClock::new()))`,
  `locked` when stateful). **Interception** ([effect-intercept]) is the
  same shape: the previous handle is cloned into the interceptor before the
  new handle is bound
  (`let mut __use__1_: crate::Stamped = crate::Stamped::new(logger.clone(), clock.clone());`
  `let __handle__2_ = crate::Logger::shared(__use__1_);`), which is "binds
  strictly outward" in emission.
* **A spawn** hands the actor body the same struct: `__Actor_H_ { handler: H }`
  with the handler's fields the handles, `__dispatch_H_E_` calling
  `crate::__Stateless_E_::member(&mut *__handler_, …)` (or
  `crate::__Stateful_E_::…`, by the handler's statefulness) for every handler,
  dependent or not; the clause's items and the inherited dependencies are
  trailing `new` arguments exactly as at a `use`
  (`crate::Reporting::new(__handle__6_.clone())`). A **mixed spawn** answers
  `crate::E::shared(crate::__Fac_H_ { __addr_: __a_, … })`: the façade is
  stateless, so its wait on the servant holds no lock [rs-mixed].
* **A fn value with effects** is `&mut dyn FnMut(&A, …, args)`: a lambda
  takes each handle as a leading parameter, and the adapter for a named fn
  forwards it (`|__e0_: &crate::Logger, __a0_: &str| crate::shout(__e0_, __a0_)`),
  ignoring what the declaration does not need [fn-effects]. **A task body**
  takes its inherited effects as *owned* handles — cloned into a local before
  the `move` closure (`let __e0_ = console.clone();` …
  `std::boxed::Box::new(move |__v_| crate::report(&__e0_, …))`) — and clones
  them into nested mints.
* **`threadsafe platform handler`** ([platform-threadsafe]) is the declared
  statefulness of a host the compiler cannot see: a `threadsafe` host
  implements `EPlatformSync` with `&self` receivers and the `use` binds
  `crate::E::shared(__use__N_)` — rustc checks the half of the contract it
  can, since a field that is not `Sync` does not compile — and an undeclared
  host implements `EPlatform` with `&mut self` behind `crate::E::locked(…)`
  [rs-platform-handler]. `lib/platform/std/net.rs` (`HostTcpTransport`) is
  written in the first form.
* **Fn-typed constructor parameters** ([rs-fn-field]): a written fn-typed
  constructor parameter (`handler Derived(step: (n: Int) -> Int)`) is stored
  boxed — field `step: std::boxed::Box<dyn Fn(i32) -> i32 + Send + Sync>`,
  arriving as `step: impl Fn(i32) -> i32 + Send + Sync + 'static` and stored
  `std::boxed::Box::new(step)`, called `(self.step)(n)` — and makes the
  handler stateful. A Salvo lambda captures by value, so the bounds hold for
  every value the program can build, and the checker's "holds a function
  value" unsendability arm does not apply to handler state; it still applies
  to message payloads and task captures.
* **The handle is `Clone`, not `Copy`** — unlike the `usize` addr — and the
  checker treats every `Eff` as freely reusable, so a value read of a
  plain-effect addr **clones**. Both arms are `Send + Sync`, which is the
  sendability the checker promises at a spawn [actor-sendable].
* **Rust's `Mutex` is not reentrant, and that is unobservable**: a handler's
  bindings are fixed at construction and its dependencies bind strictly
  outward/earlier, so no path routes back into its own handle; sibling calls
  inside a handler are direct self calls under the one acquisition. A
  poisoned lock (`unwrap`) surfaces as a panic only after another member
  already panicked, which is the fault boundary's business.
* **`eff[E]` for a plain effect lowers to `E`** [actor-monitor-handler] (the type
  renderer branches on the effect's declared kind); an actor effect's addr stays `usize`. A
  generic plain effect's addr carries the instantiation (`eff[Random<Int>]`
  is `crate::Random<i32>`).

## Functions and calls

* [fn-uniform] A uniform call resolves to a declared fn, an effect member or
  a fn-typed local, and normalizes to `f(base, args)`. There is no
  method-call fallback: an unresolved name here is a *codegen error* naming
  an internal inconsistency, since the checker already rejects undeclared
  dot-calls ([call-resolve]).
* [fn-member-call] A member call through a fn-typed field is the computed
  callee `(x.f)(args)`: the IR binds the field read to a `__callee_` local and
  calls that (an `Arc` bump of the stored `dyn Fn` [rs-fn-field]). A member call on an `eff[E]` is the send.
* [fn-variadic] Non-spread trailing arguments collect into an array,
  `crate::lent::SalvoArray(vec![...])` [rs-array]
  (`crate::total(crate::lent::SalvoArray(vec![4i32, 5i32]))`); with a spread the vector is built in a
  block, each spread extending it with clones of its elements:
  `crate::total({ let mut __v_ = Vec::new(); __v_.push(1i32); __v_.extend(rest.iter().cloned()); crate::lent::SalvoArray(__v_) })`.
* [fn-lambda] Lambdas emit as closures with a written return type
  (`&mut |mut a, mut b| -> i32 { … }`); fn-typed parameters emit as
  `&mut dyn FnMut(A, ..) -> R` [fn-contract]. Lambda parameters take their
  mode from the position [rs-fn-param-convention]. A `return` inside a
  block-bodied lambda is the closure's own `return` (`&mut |mut n| -> i32 { if (n > 0i32) { return 1i32; }; return 2i32; }`).
* [platform-intrinsic-fn] Every std lowering lives in this crate's `intrinsics.rs`
  (`fn_call`), keyed by the checker-resolved declaration (name + first
  parameter's base type name, so `size(Str)` / `size(List<T>)` /
  `size(Array<T>)` are distinct entries). It is the one place the emitter reads
  the AST [rs-ir]. `copy` [rs-copy] is the exception: it dispatches on the
  argument's type, so the emitter lowers it itself. An intrinsic with no entry is a codegen error naming it.
  Most of std's surface is not intrinsic at all but **platform fns**,
  called through their wrappers (`crate::std_core_list::add_platform::<i32>(&mut xs, 3i32)`,
  [platform-fn]).
  * The arguments are rendered by the IR's pass mode for each parameter, as
    for any call [rs-read-mode]: a lent one as the place (or reference) the
    lowering borrows, a consumed one as a value, a variadic tail as values,
    since it lands inside `crate::lent::SalvoArray(vec![..])`.
  * Rust does not spell type arguments out the way Kotlin must: `vec![]`
    stays `vec![]`, since [call-type-args] guarantees the element type is
    either written or annotated, and both reach rustc through the rendered
    `let` annotation or parameter type. A lowering *is* handed the call's
    resolved type arguments for the rare construct that needs them spelled
    out.
  * Paths are absolute, so no lowering adds a `use` item.
* [rs-intrinsic-handler] An `intrinsic handler` is a struct + `new()` +
    trait impl, with member signatures from the *effect* declaration and bodies
    from `intrinsics::handler_member`.
* [rs-cargo] [platform-host-deps] **With crates declared, the program is a
  Cargo package.** `write_host_manifest` writes `Cargo.toml` beside the crate
  root: `[package] name = <entry module's last segment>`, `[[bin]] path =
  <crate root>`, an **empty `[workspace]`** — so a target directory nested
  inside another workspace (this repository's `examples/`) is its own root
  rather than an unlisted member cargo refuses — and `[dependencies]` rendered
  verbatim from the merged `HostDeps` (a table spec becomes a
  `[dependencies.<name>]` section; a `path` is already absolute).
  `program_command` then runs `cargo build --quiet --manifest-path … --target-dir
  <target>/.salvo_bin` — with the cargo `[rust] cargo` names [backend-host-tool] — and
  launches `.salvo_bin/debug/<name>`; `entry_hint`
  names the cargo command. With **no** crates declared nothing changes: bare
  `rustc`, no manifest — and a manifest this backend wrote earlier (recognised
  by its first line, `CARGO_HEADER`) is removed, a hand-written one left alone.
* [rs-platform-host] [platform-tree] [cli-platform] The host file for module
  `M` is `platform/<M>.rs`, mounted from the crate root as
  `#[path = "platform/<M>.rs"] pub mod platform_<M>;` — the module's own mod
  name with a `platform_` prefix, so a host and the module it implements for
  can never collide [rs-crate].
  * Every reference is a fully qualified `crate::…` path rather than an
    import: the host is a mounted module, and `<path>` is `crate` for the
    crate-root module and `crate::<mod_name>` otherwise. A host struct
    belonging to another module's host file is reached as
    `crate::platform_<N>::<E>Host`. `module_mod_names` is shared with
    `emit_program` so the skeleton and the mounting cannot disagree on a
    name.
* [rs-wire] [net-wire-format] The wire runtime is `runtime/wire.rs`, mounted as
  `crate::wire` when a codec is generated or `encode`/`decode` lowered: a
  `__Wire_` trait (`__enc_(&self, &mut Vec<u8>)`, `__dec(&mut __Reader) ->
  Option<Self>`) with impls for the scalars, `String`, `()`, `Vec<T>`
  (`List` **and** `Bytes` — one impl, since `u8` is one byte), an array
  (`SalvoArray<T>`, coded as its `Vec`, [rs-array]),
  `Option<T>`, and tuples to arity 8, each with `__name_()`, the name the type has as a member of a free union, and a union's `__arm_()`, the name of the arm a value holds, which the check of a subset reads [union-wire] (after a decode, a message parameter, a field, a `decode<T>` call (`.filter(..)`) and a host result (`BoundaryCheck::Wire`, panicking on a violation) all test the value with the same expression; a struct instance is walked by field name, `Allow::Struct`); `salvo_encode`/`salvo_decode` (the
  latter refusing trailing bytes). Unions get `impl<T1: __Wire, …> __Wire for
  a free-set enum` in the unions file when the wire is mounted. Every struct with a
  wire form gets `impl __Wire_ for S` beside it (generic ones conditional on
  `T: __Wire_`), every actor protocol with one gets `impl __Wire_ for __Msg_E_`
  plus `pub const __PROTO_E_: &str`. `encode(v)` lowers to
  `crate::wire::salvo_encode(&v)`, `decode<T>(b)` to
  `crate::wire::salvo_decode::<T>(&b)` with `T` from the call's checked type
  argument.
  * **A member that is a whole union of one arm is named by its declaration**
    [union-wire]: a payload-named codec would name an arm by `<T as __Wire_>::__name_()`, which for
    `type Count = Num Int` is `Int`, shared with `type Other = Num Int`; so such a set is a
    free enum ([rs-free-enum]) whose codec writes the declaration's key (`"Count§main"`,
    `format!("B1§main<{}>", ..)` over its arguments; `member_wire_name`). A wire struct's
    field, a union's payload, a message parameter and an `encode`/`decode` type reach such a set
    only as that enum: where two named unions have its arms (`type Both = Count | Other` and
    `type Also = Count | Other` beside a free `Count | Other`) the set keeps its own enum, so its
    members are still named by their declarations.
  * **A thrown one-arm member is passed on by its mark** [throw-row]: the IR marks the message
    (`erase_message`), and `into_union` takes the arm of the same member mark before an alike one, so a lone
    `Throw<Other>` or a generic callee bound to `Other` lands in `Count | Other`'s `Other` variant.
* [rs-wire] [net-addr-routable] The scheduler's wire section: `ActorState` gains
  `node`, `bits`, `remote: Option<RemoteRef>`, `credits`, `granted`, `decode:
  Option<MsgDecoder>`; `Sched` gains `node_id`, `hosted_nodes`, `proxies`,
  `routes` (node → encoded endpoint), `wires` (node → outbound hook),
  `exported_tasks`; `Target::Remote { node, kind, id, bits }` joins the reply
  targets, `Target::Task` holds its body behind `Arc<Mutex<Option<_>>>` (so a
  crossing token can move it into the exported table from a `&self` encoder)
  plus its answer's `ReplyDecoder`, and `Entry::ReplyRaw(slot, bytes)` carries
  a wire reply until the activation decodes it. `impl __Wire_ for usize` and
  `for SalvoReply` live in `wire.rs` and call the scheduler, so mounting one
  mounts the other. Generated code (all under `crate::scheduler::`):
  `salvo_spawn(pool, bound, body, crate::__DECODE_H_)`,
  `salvo_send_wire(addr, crate::__Msg_E_::Member(args), crate::__PROTO_E_)` for
  every send on a protocol with a wire form — the message unboxed, the runtime
  boxes it — and `salvo_send(addr, std::boxed::Box::new(msg))` otherwise (a
  private message), `salvo_reply_wire::<T>(tok, v)` for a `send(reply, v)`
  whose payload has one (`(tok).send(std::boxed::Box::new(v))` otherwise),
  `salvo_waiter_decoder(__wid_, dec)` after every `salvo_waiter()`,
  `salvo_mint_task(pool, body, dec)`; the actor body implements
  `decode_reply`, and a free
  `pub const __DECODE_H_: Option<crate::scheduler::MsgDecoder>` sits beside it
  (free, since a generic dependent body could not name an associated const;
  `None` when no protocol of the handler has a wire form).
  Frames staged under the lock go out through a thread-local outbox flushed
  after every release (`flush_out`), including in `run_job` for the credit a
  dequeue grants.
* [rs-wire] [effect-generic-decl] [actor-group] The emitter builds against
  the program with erased effect generics
  (`salvo_core::erase_effect_generics`): the type of an erased name renders
  without arguments, and a call to an erased fn takes no turbofish.
  `#![allow(…)]` carries `non_upper_case_globals` for the free
  `__DECODE_*`/`__PROTO_*` constants. Runtime: `salvo_pending(addr)` (queue depth
  locally, `granted` on a proxy; GRANT decrements it). [node-group] The
  group protocols are std's (2026-10-02, the runtime record): the runtime
  carries them as CONTROL frames (kind 4: to, from, channel, payload) to
  `Sched.controls[(node, channel)]`, registered by `salvo_watch_control`
  with a `ControlOf = fn(u64, Vec<u8>) -> SalvoMsg` builder, and keeps only
  `salvo_send_control`, `salvo_control_frame` (to 0, for a HELLO),
  `salvo_node_left`, `salvo_local_protocols` and the `peer_protocols` store
  (`salvo_set_peer_protocols`, `salvo_peer_protocol`). Intrinsics lowered: `protocol<E>()` — the `Protocol { name,
  hash }` literal from the per-protocol hash constant, for the written type
  argument at a direct call and for the **resolved position's** `E` when it
  fills an implicit `?protocol: () -> Protocol<E>` (the adapter is
  `&mut || crate::…::Protocol { name: "E".to_string(), hash: crate::__PROTO_E_.to_string() }`,
  a generic caller forwards `&mut *protocol`) [implicit-intrinsic] —
  `watch_control`, `send_control`,
  `control_frame`, `node_left`, `local_protocols`, `set_peer_protocols`,
  `peer_protocol`, `pending`, `node_of`, and `eq(Eff, Eff)` as `==` on the handle.
  `actor_group<E>` is ordinary Salvo since 2026-09-28 [actor-group] (two
  overloads, `actor_group__Addr_` and `actor_group__Str_Addr_` in the output).
* [rs-wire] [actor-router] Runtime: the views live in the routing service
  (`runtime.routing`'s `view_set`, `view_members` sorted by `(node, actor)`,
  `view_version`, `view_refresh`, `view_wait`); `salvo_key_hash` (FNV-1a 64
  over the wire bytes) stays host-side. Intrinsics: `view_set`,
  `view_members`, `view_version`, `view_refresh`, `view_wait`, `key_hash`
  (over `salvo_encode`). A router is the instantiation the IR built of a
  handler generic over its face [actor-router] (`Sharded__Inventory`),
  found by its module-keyed name (`generated_impl`, beside
  `generated_enum`). An erased effect's types render without arguments
  everywhere, dependencies and `use` bindings included. A `while` is a `loop`
  that tests first (`loop { if !(cond) { break; }; … }`), `while true`
  included.
* [rs-actor] [handler-init] `init` is an inherent `fn init(&mut self)`. On an
  actor handler it is one more private member, `__Priv_H_::Init`, dispatched
  by `__dispatch_priv_H_` (`__handler_.init();` in the `Init` arm): a spawn
  emits `crate::scheduler::salvo_send(__a_, std::boxed::Box::new(crate::…::__Priv_H_::Init));`
  right after `salvo_spawn` and before the addr is answered. On any other
  handler `new` runs it: `let mut __s_ = Self { … }; __s_.init(); __s_` — a
  dependent handler's dependencies are its own fields, so `init` is a plain
  method like every other member [rs-handle].
  `self` lowers to `self.__addr_.expect("an actor's own addr")` under each face
  it is read as (a tuple of them when several are kept); the
  `watch_control` intrinsic builds a `__Priv_{current handler}::Control`
  variant
  (`crate::scheduler::salvo_watch_control((channel).clone(), (sink).clone(), |__n_, __d_| std::boxed::Box::new(…::__Priv_H_::Control(… { id: __n_ as i64 }, __d_)))`),
  since a control frame's payload arrives as the handler's own private member.
* [rs-actor] [actor-private-send] A private send member is an **inherent
  method** on the handler struct (`impl H { fn k(…) }`) with owned
  parameters (its written clause is all-consumed); a `Mut` one is bound
  `mut t: T`, since the body writes the value it now owns
  [actor-effect-kind]. A face member's impl takes the trait's signature,
  which binds a consumed `Mut` parameter immutably, so its body opens with
  `let mut p = p;`. `__Priv_H_` is the
  handler-keyed enum of its private messages; `__Actor_H_::handle` tries it
  after the faces' enums, `__dispatch_priv_H_` calls the method, `resume`
  rebuilds a `__Priv_H_` for a continuation variant of `__Cont_H_` that names
  a private member, and `decode_reply` covers it by its answer type.
  `self.k(…)` evaluates the payload once and sends it or runs it inline,
  by whether `__addr_` is set:
  `{ let __s0_ = 1i32; match self.__addr_ { Some(__a_) => crate::scheduler::salvo_send(__a_, std::boxed::Box::new(crate::__Priv_Reporting_::Twice(__s0_))), None => self.twice(__s0_) } };`.
* [rs-abi] [platform-abi] **The Rust host crate** is `emit_abi`: the ordinary
  emission in ABI mode, with the crate layout the build has, so an
  implementation file's `crate::…` paths mean the same in both. Mod names are
  computed over the build's modules (so they are the build's), the entry
  module's kept declarations form the crate root `lib.sv.rs` as its whole file
  does in the build, every other kept module is mounted under its build name
  from `<module path>.sv.rs`, the runtime modules from `salvo/<name>.sv.rs`,
  and each project module with platform declarations has its implementation
  file mounted as `platform_<m>` from `<module path>.rs` — written before the
  skeleton exists, since a missing file is rustc's to report. A `use
  crate::<m>` naming a module the host crate does not mount is dropped.
  `Cargo.toml` names `lib.sv.rs` as the library, declares an empty
  `[workspace]` (so a root inside another workspace is not claimed by it),
  and lists the manifest's crates. Verified by rustc over a root alone
  (`the_host_project_compiles_on_its_own`) and `cargo check` on aws's root.
* [rs-host-abi] [platform-abi] **What host code may rely on**, in one place
  (the rules it summarizes are the ones cited):

  | Salvo | Rust, as host code sees it |
  |---|---|
  | module `a.b` | `crate::a_b` (items `pub`); its companion is `platform/a/b.rs` [rs-platform-host] |
  | `Int` `Long` `Float` `Double` `Bool` `Char` `Byte` | `i32` `i64` `f32` `f64` `bool` `char` `u8` [type-basic] |
  | `Str`, `Bytes` | `String`, `Vec<u8>` (`Mut` erases) |
  | a literal, a union of one base's literals | its base (`"A" \| "B" \| Other Str` is a `String`) [type-literal] |
  | `List<T>` | `Vec<T>` |
  | `Array<T>` | `crate::lent::SalvoArray<T>` (a newtype over `Vec<T>`, `.0`; reads as `[T]`); a kept one is `&[T]` [rs-array] |
  | `Map<K, V>`, `Set<T>` | `crate::std_core_map::Map` / `crate::std_core_set::Set` (std's host types, re-exported) — insertion-ordered; build the canonical one with `crate::platform_std_core_map::canonical_map(entries)` / `crate::platform_std_core_set::canonical_set(elems)` [rs-collections] [platform-check] |
  | `SortedSet<T>`, `SortedMap<K, V>` (canonical ordering) | `crate::std_core_sorted::SortedSet` / `SortedMap`; build one with `canonical_sorted_set` / `canonical_sorted_map` (Rust's `Ord`, which is Salvo's order for every type that may cross) [platform-check] |
  | `Deque<T>`, `Bytes` | `std::collections::VecDeque<T>`, `Vec<u8>` (std's host aliases) [rs-deque] [type-bytes] |
  | a union, to build | its factories: `FsError::not_found(…)`, `ReadToStr::ok(…)` [platform-factory] |
  | `T?` | `Option<T>` [rs-option] |
  | a union of *n* ≥ 2 runtime arms | its enum: a declared union's, a free set's (`crate::free_unions::Free_…`) or a message set's, a variant per runtime arm in order [type-union-arm-identity]; `Some(…)` around it when it has a `None` arm |
  | `struct S { f: T }` | `pub struct S { pub f: T }`, built with a literal of every field; a namespaced name `A.B` is `AB`; a field that is a Rust keyword is `r#f` |
  | `Checked<T>` | `crate::std_core_checked::Checked { value: T }` |
  | `Reply<T>` parameter | `crate::scheduler::SalvoReply`; `.hosted()` answers the `SalvoHostReply` whose `send(v)` may run on any thread, exactly once [platform-reply] |
  | `InStream` / `OutStream` | `crate::std_stream::InStream { handle: i64 }`; the table is Salvo (`runtime.streams`); host code reaches it through `crate::hoststreams::salvo_stream_register_in/out` and `salvo_stream_take_in` (an `Arc<Mutex<SalvoIn>>` reader) [stream-table] |
  | `platform handler H(p: T) for E` | `pub struct H` with `pub fn new(p: T) -> Self`, implementing `crate::<module of E>::EPlatformSync` (`&self`) when `threadsafe`, `EPlatform` (`&mut self`) otherwise [rs-platform-handler] |
  | a member parameter | kept non-`Copy`: `&T`; kept `Mut`: `&mut T`; consumed, or `Copy`: `T` [rs-borrows] |
  | a fn-typed parameter | lent: `&mut dyn FnMut(…)` (the wrapper hands it on as `&mut name`, which also fits a host's `&mut impl FnMut`); `once`: `impl FnOnce(…)`; **kept** (`=> !hook`) outside the runtime: the pointer `fn(…) -> R`, the call site's capture-free adapter coercing to it [platform-fn-value]; kept in the runtime: `Box<dyn FnOnce/FnMut + Send + 'static>` [runtime-kept-fn]; and a Salvo fn's `once` parameter it hands on to such a box is `impl FnOnce(…) + Send + 'static` (`forwards_to_kept`, 2026-11-05, for `trapped_by_once`) |

* [rs-mod-use] [mod-use] A module-level `use` emits accessor fns over
  `std::sync::OnceLock` statics: `pub fn __module_useN_() -> &'static T` for
  the instance (`T` is the `Arc`, or `Arc<Mutex<_>>` when stateful), and one
  `pub fn __module_useN_M_() -> &'static crate::m::E` per face, whose
  initializer wraps the instance in the effect's handle:

  ```rust
  pub fn __module_use0_0() -> &'static crate::std_runtime::RuntimeHost {
      static CELL: std::sync::OnceLock<crate::std_runtime::RuntimeHost> = std::sync::OnceLock::new();
      CELL.get_or_init(|| crate::std_runtime::RuntimeHost::share_shared(crate::std_runtime::__module_use0().clone()))
  }
  ```

  A call that uses the effect threads the accessor where a declared effect
  threads its parameter (`crate::std_runtime::__module_use1_0_().is_virtual()`).
* [rs-host-fields] A struct whose fields reach a host value — any platform
  type, or a `Reply` — derives what those support: no `Debug`/`PartialEq`
  (a hand-written `Debug` prints such a field as `<fn>`, as for a fn field),
  and no `Clone` at all when the value is linear (a linear platform type, a
  reply token). The test walks type arguments and named structs' fields.
* [rs-linear-move] A binding taking a linear payload out of one **arm of a
  union** held in a local (`while r is Full f`) moves it with a `match`, as
  the plain-optional shape moves with `unwrap` (`let mut next_1 = next.unwrap();`);
  so does a narrowed linear arm handed on, and destructuring a narrowed
  linear struct (`let {a, b} = x`).
* [rs-platform-type] [platform-type] The declaring module re-exports the
  host's struct — `pub use crate::platform_<m>::Name;` — so every mention is
  the ordinary path, beside a static assertion of the kind's contract
  (`const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own>() {} … }`,
  `+ Sync` for `threadsafe`, no `Clone` or `Own` for `linear`; the lent form
  is [rs-lent]'s), which makes a host
  type breaking it rustc's error at that line. The skeleton is `pub struct
  Name {}` with `#[derive(Clone)]` for the copyable kinds, and the
  `crate::lent::lent_by_clone!` (`lent_by_ref!` for `linear`) line.
  * [platform-iterable] A `for` over an `iterable platform type` is `for x in
    crate::platform_<m>::each(&xs)` (by reference), `each_mut(&mut xs)` when
    the body writes a field of the element, `into_each(xs)` for a move-mode
    loop over a container, and `each(&xs).map(|__x_| __x_.clone())` for any
    other by-value loop, including a value-position one. The contract asserts
    each signature at a sample instantiation (`i32` for every parameter).
    The locator variant's indexed loop [rs-loc] stays `List`'s.
* [rs-effects] [fn-contract] An effect member's fn-valued parameter is
  `&mut dyn FnMut(…)`, a `once` one included
  (`fn once_apply(&self, f: &mut dyn FnMut() -> i32) -> i32;`, called with
  `&mut || -> i32 { … }`): effect traits are used as `dyn`, and an `impl`
  parameter would make the trait not object-safe. A top-level fn takes a
  lent one as `&mut dyn FnMut` too, and a `once` one as `impl FnOnce`.
* [rs-platform-never] [platform-never] `Never` is `()` everywhere in Rust
  output except a platform signature's result: a `platform fn`, its wrapper
  and skeleton, and an `EPlatform`/`EPlatformSync` member are `-> !`. The
  adapter's impl of the effect's own trait keeps `-> ()` and forwards the
  host's `!`, which coerces.
* [rs-never-call] [type-any-never] **A call answering `Never` in value
  position is `{ call; unreachable!() }`** (2026-10-20, for `Process.exit`
  [cli-process]). By [rs-platform-never] only a platform signature is `-> !`;
  the program's own fns and effect traits answer `()`, so the bare call has
  the wrong type in an `if` arm, a `let` or a tail. The block has every
  type. In statement position the call stays bare, and `diverges` counts such
  a call as an escape, so a fn ending in one emits no `return`. The crate
  allows `unreachable_code`, which the `unreachable!()` after a host `!` would
  otherwise warn about.
* [rs-derived-names] [backend-derived-names] **The trait names Rust derives,
  against the program's types** (user decision 2026-11-14): a struct, union,
  effect, handler or platform type of module `M` named like a host trait of
  an effect `E` of `M` [rs-platform-handler] (`EPlatform` when a serialized
  platform handler implements `E`, `EPlatformSync` when a `threadsafe` one
  does) is `rs-derived-names:platform-trait` (rustc reported the name defined
  twice). Names compare as Rust spells them, so a namespace's members, which
  Rust flattens [name-dot], take part: `struct EnvCounterPlatform` meets
  effect `Env.Counter`'s trait. Refused before any module is emitted (`ir_emit/derived_names.rs`),
  at the type, with a note at the effect. A module emitted as a runtime file
  (`wire.rs`) is the shared `backend-derived-names:runtime-file` (before, the
  generic `backend-companion:duplicate-path`, which still catches two
  runtime files). Skeletons are not checked, as on Kotlin. Mounted module names are deconflicted by appending `_`,
  and generated names end in `_` [name-reserved], so neither can meet a
  program's.
* [rs-platform-factory] [platform-factory] A named union that is an enum
  [rs-union-enum] gets `impl FsError { pub fn not_found(value: NotFound) ->
  Self { crate::std_fs::FsError::NotFound(value) } … }` beside its variants; a
  positional one gets `pub type Name = Free_…<…>;` and the same impl, building
  `Free_…::Vk(value)` — an inherent impl on one instantiation of
  a crate-local type. A signature's union gets `pub struct ReadToStr;` with an
  `impl`, returning and building the enum when the signature's union is one
  (`Open::err(value: Problem) -> Result<String, Problem>`). Two positional
  named unions over the same instantiation with a shared arm name collide in
  rustc rather than silently.
* [rs-platform-check] [platform-check] **Collections** (D10 C1, C2): Rust's
  types promise insertion order and the ordering, so a plan's `Shape` nodes
  are dropped (`BoundaryCheck::without_shapes`); the hosts' `canonical_*`
  builders build each under the canonical identity, the only one a host may
  return.
* [rs-platform-check] [platform-check] A check renders as statements over a
  reference (`let __c_ = &__r_;`), panicking with `"salvo: … [platform-check]"`
  and the value's `{:?}`: closed literals as `matches!(v.as_str(), "a" | "b")`
  (or `*v` for numbers and `Bool`), a state qualifier as a call of its
  `qualifies` by crate path (`*v` for a Copy subject), elements through
  `.iter()`, a nullable value through `if let Some(..)`, a union arm through
  `if let Free_…::Vk(a) = v`. A reply is passed as
  `reply.checked(Arc::new(|any: &dyn Any| …))`, downcasting to the payload's
  Rust type; `SalvoReply`'s `check` runs in `send` and in
  `SalvoHostReply::send`.
* [rs-platform-handler] [platform-handler] Beside an effect `E` some reachable
  platform handler implements, `E`'s module emits the host-facing traits —
  `EPlatform: Send` (`&mut self`) when a serialized handler needs it,
  `EPlatformSync: Send + Sync` (`&self`) when a `threadsafe` one does — and
  the adapter `pub struct __Platform_E_<T>(pub T)`, with `impl<T: EPlatform>
  __Stateful_E` and `impl<T: EPlatformSync> __Stateless_E` forwarding each
  member [platform-abi]. A `platform handler H for E` in module `M` emits
  `pub type __Platform_H_ = <E path>::__Platform_E_<crate::platform_<M>::H>`
  with an inherent `new(p: T)` building the host struct (an inherent impl on
  one instantiation of a local type, so several handlers of one effect each
  have their own), and the `use` site constructs `<M path>::__Platform_H::
  new(args)`, wrapped in the effect's handle like any construction
  [rs-handle]: `let mut __use__3_: crate::__Platform_HostRawClock_ = crate::__Platform_HostRawClock_::new(35i32);`
  `let __handle__4_ = crate::RawClock::locked(__use__3_);`. `M` is the module
  that *declared* the handler. Emitted only when the host file exists (or
  in a host project).
  * The skeleton is `pub struct H { p: T, … }` with `impl H { pub fn new(p:
    T, …) -> Self }` and an impl with every member stubbed — of
    `<path>::EPlatform` (`&mut self`) for an undeclared handler, of
    `EPlatformSync` (`&self`) for a `threadsafe` one [platform-threadsafe] — named after
    the *handler*, and with a `new` because the `use` site calls one,
    exactly as it does for a generated handler struct.
  * A `use` whose declaring module has no host companion is a codegen error
    naming `salvo platform generate` [backend-never-wrong]; std's companion
    is shipped in `lib/platform/std/` rather than generated [platform-tree].
  * The skeleton opens with the **`use` lines its own signatures need**: the
    declaring module's items, `*` when a member's result is a
    union, the ordered collections when one appears, and the module of the
    effect being implemented when that is elsewhere. A host file is a module
    of the same crate, so without them the skeleton does not compile — which
    stayed invisible until a `platform handler` whose members trade in more
    than primitives arrived (`HostRawFs`, 2026-09-14).
  * **Sharing follows the declared contract** [platform-threadsafe]
    [rs-handle]: a `threadsafe` host implements `EPlatformSync` with `&self`
    receivers and its `use` binds `E::shared(__use__N_)` — no lock, and
    rustc refuses a host whose fields are not `Sync`; an undeclared host
    implements `EPlatform` with `&mut self` behind `E::locked(…)`, so a
    host that did not claim safety behaves identically on both backends and
    pays only the lock.
  * **The skeleton prints the contract** in both shapes: the threadsafe one
    opens with the signing comment and implements `<effect_path>::
    EPlatformSync` with `&self` receivers; the undeclared one says the
    compiler serializes the instance and implements `EPlatform` with
    `&mut self`. Regenerating after toggling the word changes the receivers.
* [rs-copy] `copy(x)` lowers to `(place).clone()` on the argument's place
  (`let mut t: String = (s).clone();`, `let mut q: crate::Person = (p).clone();`),
  whatever the binding's mode — every generated type derives or is `Clone`,
  and generic parameters carry a `Clone` bound; a narrowed name clones its
  narrowing binding; constructed values (call results, literals) pass
  through — they are already fresh, so `copy` is free on them.
* [struct-defaults] Rust has no default arguments: struct literals inline the
  declared default expressions for omitted fields at every literal site
  (`crate::P { name: String::from("a"), age: 3i32, nick: None }`), the
  struct named by its path [rs-default-path].
* [fn-contract] Fn-typed parameters emit `&mut dyn FnMut(…)` — the value is
  borrowed (closure double-use works; `FnMut` accepts handler-mutating
  closures), with argument types per the contract: kept non-Copy `&T`, kept
  `Mut` `&mut T`, moved or Copy by value. A call through a fn value renders
  its arguments per that contract (`f(x)`, `f(console, …)` with effects
  first); a lambda binds its parameters under it; a named fn passed by value
  wraps in an adapter closure with typed parameters bridging the contract's
  convention to the declaration's own modes
  (`&mut |__a0_: &Vec<crate::Person>| crate::count(__a0_)`,
  `&mut |__a0_: &i32| crate::double(*__a0_)`).
* [fn-once] `once` fn parameters emit `impl FnOnce(…)`
  (`pub fn once_it(f: impl FnOnce(i32) -> i32) -> i32`), and a lambda filling
  one is a `move` closure with typed parameters
  (`crate::once_it(move |mut a: i32| -> i32 { a })`). Calling the parameter
  is a plain call (the by-value `call_once` is implicit).
* [linear-static] Linearity is purely static — no `#[must_use]`, no `Drop`
  impls are generated, and a discharger's end emits nothing [linear-group]:
  the parameter goes out of scope as any owned value does.
* [struct-spread] `P {...p, f: v}` binds the base once and builds the literal
  field by field, moving the fields not written out of it:

  ```rust
  {
      let mut __spread_7: crate::P = <base>;
      crate::P { name: __spread_7.name, age: 9i32, nick: __spread_7.nick }
  }
  ```

  The base is a value — the move itself when the base is a bare local the
  checker consumes there (a consuming read [flow-use-after-move], so `let mut
  __spread_7: crate::P = p;`), else a clone — so the copy is deep where
  Kotlin's `.copy()` is shallow on `Mut` fields — which is
  unobservable, because the checker consumes the spread base
  [deduce-consume]. A written field that reads the base (`P {...p, name:
  p.name + "!"}`) is evaluated first into a temporary (`let mut __part_6 =
  …;`), ahead of the base's move: a literal reads before it stores. Several spreads each bind a base (`__spread_3`,
  `__spread__4_`), the later one supplying a field both have; a base no field
  is taken from is bound by reference (`let mut __spread__3_ = &p;`).

## Running the output [rs-run]

* [cli-run] [rs-run] `salvo run --backend rust` builds the crate root with
  `rustc --edition 2021 <target>/<root>.rs -o <target>/.salvo_bin/<name>`
  and runs the binary. One invocation is enough: the root reaches every
  other emitted module through its `mod` declarations [rs-crate].
  * The binary directory is dot-prefixed so a target nested in the source
    tree stays invisible to source discovery [mod-ignore].
  * **The chosen entry must reach the emitter**, because the crate root
    *is* the `main`-declaring module: with several candidates the emitter
    would otherwise pick the first it found, and building any other one
    leaves the `mod` declarations behind — rustc then reports unresolved
    imports for every module. This is why `Backend::emit` takes the
    entry.

* [rs-fn-mangling] [qual-overload] The same collision, one level up: two
  qualifiers may share a name over different subject types, and since
  qualifiers are erased [qual-erasure] both would emit `Q_qualifies`. The
  subject's base name disambiguates — `Filled__List_qualifies` — **always**
  since 2026-10-05 [fn-emit-name], so whether another module declares a
  qualifier of the name does not change this one's; a qualifier with a generic
  subject keeps `Q_qualifies`. The predicate call site resolves the
  same declaration from the subject in hand, so the two agree by construction.
  Kotlin needs no equivalent: the JVM overloads on the parameter type.

## Runtime modules [rs-runtime-source]

* [rs-runtime-source] Code the backend *ships* rather than generates lives in
  `runtime/*.rs`, included verbatim (`include_str!`) and written into a
  program's output only when it touches the feature. They are real source
  files, not string literals inside `emit.rs`, and
  `tests/runtime_tests.rs` compiles each one directly with `rustc`: a syntax
  error in one is then a failure in *that* module rather than in some
  unrelated end-to-end test, and a change to one reviews as code instead of
  as a diff of an escaped string.
  * Each must compile **warning-free as a library crate** — it is spliced
    into user output, where a warning is noise the user cannot fix.
  * The test's list of modules is what makes it complete rather than a
    sample, so a new runtime module belongs there the moment it exists.
  * Two exceptions ([rs-lent]): `lent.rs` is written into **every**
    program, and the test compiles it wrapped in `pub mod lent { … }`, since
    its macros name it as `$crate::lent`; and the emitted `scheduler.rs` is
    its source plus one line lending `SalvoReply`, kept out of the source
    (which compiles without `crate::lent`) and out of `lent.rs` (which is
    then the same text in every program).
* [rs-runtime-host] **The scheduler itself is Salvo** (2026-10-03,
  [runtime-sched]): std's `runtime` module and its services, emitted like any
  module. What Rust writes by hand is in std's platform root:
  `lib/platform/std/runtime.rs` (`HostRuntime`, `Parker` over
  `std::thread::park`, daemon threads, the fault boundary over
  `catch_unwind`, `Dyn` as `Box<dyn Any + Send>`, `Body`, `Slot`, the `here`
  thread-local) and `lib/platform/std/runtime/{routing,streams}.rs` (frame
  codecs, `HostIn` over `Box<dyn Read + Send>`). `runtime/scheduler.rs` is
  the entry points generated code calls (`salvo_spawn`, `salvo_send`,
  `SalvoReply`, …) as calls into the core, plus `scheduler::registry()`, the
  proxies the wire codecs read; about 590 lines, from 2,720 before the port.
  `runtime/hoststreams.rs` is host code's entry points into the stream table.
* [rs-deque] [col-deque] `Deque<T>` and `Mut Deque<T>` are
  `std::collections::VecDeque<T>` (std's host aliases them,
  `pub type Deque<T> = VecDeque<T>;`), and the surface is std's platform fns
  over it, called through their wrappers like any other
  (`crate::std_core_deque::size_platform::<i32>(&dq)`,
  `crate::std_core_deque::remove_first_platform::<i32>(&mut q)`;
  `Deque(1, 2)` is `crate::std_core_deque::Deque_new::<i32>(1i32, crate::lent::SalvoArray(vec![2i32]))`).
* [rs-collections] The keyed collections are **std's host types**
  (2026-10-06, ROADMAP §0j step 7): `Set<T>`/`Map<K, V>` in
  `lib/platform/std/core/{set,map}.rs`, an insertion-ordered slot vector of
  `(digest, entry)` with tombstones and a `HashMap<i64, Vec<usize>>` from a
  Salvo digest to its slots, compacted when the tombstones outgrow the live
  entries; the sorted pair a sorted `Vec` searched by a bisection written out
  to probe as the Kotlin one does (`sorted.rs`; until 2026-11-14
  `binary_search_by`, which meets a different tie under an ordering that is
  no total order, such as the floats' `cmp`). They render as ordinary platform types (`crate::std_core_set::Set`
  re-exported from the host file) and need no runtime module.
  * **Every operation takes the identity as trailing lent fn parameters**
    (`hash: &mut dyn FnMut(&T) -> i64, eq: &mut dyn FnMut(&T, &T) -> bool`,
    `cmp: &mut dyn FnMut(&T, &T) -> i32`) [platform-slots]: nothing is stored,
    so the old marker types (`__Hash_…`, `HostHash`), the value-keyed stores
    and the owned-`Arc` convention for a kept capability
    ([rs-stored-implicit], deleted) are gone. A Given intrinsic identity
    renders as its lowering inside the adapter [implicit-intrinsic].
  * `PartialEq` is order-blind (each entry found under its cached digest, by
    the elements' own `==`), `Debug`/`Display` print `{a, b}` / `{k: v}`;
    `canonical_hash`/`canonical_set`/`canonical_map`/`canonical_sorted_set`
    build the canonical case for host code.
  * [linear-container] `replace(key, value) -> Option<V>` and
    `into_values() -> Vec<V>` (what `drain(map, each)` walks) are the
    obligation surface.
* [rs-mailbox] [actor-mailbox] **The mailbox bound is a generated field on the
  handler**, `__mailbox_capacity_: i32`, initialised by `new` from the slot's
  expression — which is exactly where a state field's initialiser is computed,
  and the reason the slot's expressions are confined to constructor parameters:
  in `new`'s scope they are simply in scope.
  * A spawn therefore reads the bound **off the instance**, before it moves
    into the actor body:
    `({ let __h_ = crate::Reporting::new(__handle__6_.clone()); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::std_core_actor::pool(1i32), __cap_ as usize, std::boxed::Box::new(crate::__Actor_Reporting_::new(__h_)), crate::__DECODE_Reporting_); __a_ })`.
    The ordering is the point — the
    alternative (emitting the slot's expression at the spawn site) would need
    the constructor arguments in scope there, and would evaluate them twice.
* [rs-is-hoist] [is-bind-once] **A non-place `is` subject becomes a
  temporary**, read by both the test and the binding:
  `let mut __subject__13_: Option<&str> = …;` before an `if`, and inside the
  `loop` for a `while`:

  ```rust
  loop {
      let mut __subject_1: Option<i32> = crate::std_core_list::remove_first_platform::<i32>(&mut *xs);
      if !(__subject_1.is_some()) {
          break;
      };
      let mut n = __subject_1.unwrap();
      …
  }
  ```

  The IR binds the subject once, so the test, the binding and any nested
  read all name the same temporary.
* [rs-state-take] [linear-state] **Taking a container out of handler state is
  `std::mem::take`.** A field behind `&mut self` cannot be moved out (E0507),
  and cloning it would duplicate every obligation inside — so a consuming
  read of a state field (the IR's consume mark on a `self` place) renders as
  `std::mem::take(&mut self.waiting)`
  (`crate::std_core_list::drain::<crate::scheduler::SalvoReply>(std::mem::take(&mut self.waiting), …)`).
  That is also the honest semantics: the field is empty until the member puts
  something back, which [linear-state] requires it to do before returning.
  `mem::take` needs `Default`, which `Vec` has — and a *bare* obligation in
  state (whose type need not) is refused by the checker, so the emitter never
  meets one.
* [rs-linear-move] [linear-container] **A narrowed linear value is moved, not
  cloned.** A value read of a narrowed optional is otherwise a clone through
  the borrow (`x.as_ref().unwrap()` … `.clone()`),
  which for `remove_first(waiting)`'s `Option<SalvoReply>` would duplicate a
  one-shot token — and `SalvoReply` is deliberately not `Clone`, so it would
  not even compile. Where the IR marks the read of a linear value a consume,
  the plain-optional shape renders as
  `let mut next_1 = next.unwrap();`, moving the payload out; the checker has
  consumed the variable, so nothing reads it again. A narrowed *union arm*
  moves out with a `match` [rs-linear-move].
  * **The `is`-binding site too**: `remove_at(pending, i) is Reply<Fired>
    token` ([time-manual]'s deadline queue) binds by moving out of the `Option` (`.unwrap()` on the subject's temporary).
  * `drain(list, each)` and a map's `drain` are std Salvo over
    `remove_first`/`into_values`, so they need nothing of their own here.
* [rs-time] [time-types] **The clock readings are a runtime module of their
  own**, `runtime/hosttime.rs` [rs-runtime-source], holding
  `salvo_mono_nanos()` and `salvo_epoch_nanos()` — the whole of the host's
  contribution to std's time surface, since `Duration`, `Instant` and `Tick`
  are ordinary structs over one `i64` each and everything else about them is
  Salvo.
  * **The monotonic origin is process-wide**, a `OnceLock<Instant>` initialised
    by the first reading. It has to be somewhere: Rust's `Instant` is opaque
    and cannot be turned into a number, and an origin *per call site* would put
    two timelines in one program and make `between` answer nonsense.
  * `salvo_epoch_nanos()` answers a **negative** number before 1970 rather than
    saturating, matching the Kotlin side number for number.
  * **The file is named `hosttime.rs`, not `time.rs`** — deliberately, and the
    reason is a trap worth knowing: a runtime file and an emitted *std module*
    share one output namespace, so a module named `time` and a runtime file
    named `time.rs` write the same path, and the second silently clobbered the
    first (a duplicate `pub mod time;` and a pile of missing-symbol errors).
    The general hole is recorded in ROADMAP.
  * **It travels with the host stream table**: it is emitted wherever
    `hoststreams.rs` is, which ships wherever the scheduler or the wire does.
    `scheduler.rs` is a shim onto the runtime module's core (2026-10-03) and
    holds the `Eff`/`Reply` codecs, so `wire.rs` stands alone; the runtime
    tests compile it inside the files example's generated tree.
* [rs-time] [time-timer] **Deadlines are the runtime module's**, in Salvo
  (2026-10-02): the scheduler has no timer thread, and `HostRuntime.mono_nanos`
  reads `crate::hosttime::salvo_mono_nanos()`, the timeline `tick()` reports.
* [rs-default-path] **A struct literal's type is spelled so it resolves where
  it is written**: a field default is inlined at the outer literal, whose file
  need not import the type the default names — which every literal satisfies,
  since every struct is written through its path (`crate::m::S { … }`,
  [rs-imports]).
* [rs-fn-value-nested] **`f(f(x))` evaluates the inner call first**: a fn
  value is called through `&mut`, so an argument calling the same value
  borrows it twice (E0499); that argument goes into a local first —
  `{ let __arg1__ = f(x); f(__arg1__) }` — ahead of the arguments before it
  ([effect-args-hoisted] records the order this costs).
* **Generated code spells `std::boxed::Box`** (2026-10-04): a program's effect
  named `Box` made the generated `Box::new` resolve to its handle type.
* [rs-mailbox] A handler's `__mailbox_capacity_` field is **`pub`**
  (`pub __mailbox_capacity_: i32,`, initialised `__mailbox_capacity_: 4i32`): the
  spawn site need not be in the same module, and std's own `DefaultTimer` is
  spawned from user code [backend-never-wrong].
* [rs-mixed] **The mixed lowering** [actor-mixed-handler] (SH-1, built
  2026-09-19). A mixed handler splits into two generated types plus the
  servant's runtime parts:

  * **The handler struct is the servant alone**: state + ctor params + the
    actor fields (`__mailbox_capacity_`, `__addr_`, and `__parked_` when a
    send member could be a continuation target); `send fn` members are
    **inherent methods** (`fn advance(&mut self, out: crate::scheduler::SalvoReply)`;
    no trait declares them), their parameter modes from their own written
    all-consumed clause, so payloads are owned exactly as the message enum
    carries them. Sync members are not emitted here at all.
  * **`__Priv_H_` + `__Cont_H_` + `__Actor_H_`**: the servant's messages are the
    handler's private ones — `pub enum __Priv_CyclicRandom_ { Advance(crate::scheduler::SalvoReply) }`,
    one variant per `send fn` member — with the continuation enum and actor
    body beside them: `handle` downcasts `__Priv_H_` into `__dispatch_priv_H_`,
    which calls the inherent method (`__handler_.advance(out);`),
    and `resume` removes the parked continuation and calls the member with
    the downcast answer as its trailing argument [linear-defer].
  * **`__Fac_H_`**: `#[derive(Clone)]`, `pub __addr_: usize` plus the ctor
    params (owned), implementing each plain face's `__Stateless_E_` with the
    sync member bodies — emitted with the ordinary handler-member code (ctor
    params resolve as self fields; state never resolves, the checker confined
    it). A façade send evaluates its payload and sends unconditionally:
    `{ let __s0_ = got; crate::scheduler::salvo_send(self.__addr_, std::boxed::Box::new(crate::__Priv_CyclicRandom_::Advance(__s0_))) };`.
  * **A servant send** [actor-self-send] — a bare sibling call or `self.k(…)`
    in a send member — is the ordinary self-send [rs-actor]:
    `{ let __s0_ = out; match self.__addr_ { Some(__a_) => crate::scheduler::salvo_send(__a_, std::boxed::Box::new(crate::__Priv_Chain_::Relay(__s0_))), None => self.relay(__s0_) } };`.
    A façade `self.k(…)` lowers exactly as the bare façade send does.
  * **The mixed spawn** evaluates ctor args once (`let __c0_ = …;`), clones
    them into the handler, moves them into the façade, reads the mailbox
    bound off the instance, spawns `__Actor_H_`, and answers the façade
    behind the effect's handle, stateless so lock-free [rs-handle]:
    `({ let __c0_ = 12345i32; let __h_ = crate::CyclicRandom::new(__c0_.clone()); let __cap_ = __h_.__mailbox_capacity_; let __a_ = crate::scheduler::salvo_spawn(crate::scheduler::salvo_current_pool(), __cap_ as usize, std::boxed::Box::new(crate::__Actor_CyclicRandom_::new(__h_)), None); crate::Random::shared(crate::__Fac_CyclicRandom_ { __addr_: __a_, seed: __c0_ }) })`.
  * **Dependencies** (2026-10-20) are the servant's `__depN_` fields and
    trailing `new()` parameters, exactly as on any handler [rs-handle]; the
    spawn passes each dependency's value after the cloned ctor args
    (`crate::Counted::new(__c0_.clone(), __handle__2_.clone(), crate::Label::shared(crate::Hash::new()))`)
    and the façade struct has no field for them.

* [rs-actor] **Asynchronous effect handlers** lower to three generated
  pieces plus one shipped runtime module, `runtime/scheduler.rs`
  [rs-runtime-source] — emitted, and mounted as
  `#[path = "scheduler.rs"] pub mod scheduler;`, only into a program that
  spawns:
  * **The protocol's message enum**, `__Msg_E_`, in the effect's module: one
    variant per `send fn`, owning its payload (an IR `Decl::Enum`, rendered as
    a `pub enum` [rs-actor-ir]). It is the *effect's*,
    not a handler's, because a sender holds an `Eff` and knows only the effect
    it serves — the same reason an actor and a locally `use`d handler are
    interchangeable [actor-types].
  * **The actor body**, `__Actor_H_`, beside the handler: a struct owning the
    handler instance (`pub struct __Actor_Reporting_ { handler: Reporting }` —
    an actor's state *is* the handler's) implementing
    `crate::scheduler::SalvoActor`, whose `handle` writes `__addr_`, downcasts
    the message enum
    (`let msg = *msg.downcast::<crate::__Msg_Reporter_>().expect("message of this protocol");`)
    and dispatches it.
    * Member invocation lives in **one** place per protocol, a free function
      in the handler's module, `pub fn __dispatch_H_E_(__handler_: &mut crate::H, mut __msg_: crate::__Msg_E_)`
      (generated IR, not part of `__Actor_H_`). One arm per variant
      unpacks the payload and calls the member through its trait:
      `if matches!(__msg_, crate::__Msg_Reporter_::Report(..)) { let crate::__Msg_Reporter_::Report(what, done) = __msg_ else { unreachable!() }; crate::__Stateless_Reporter_::report(&mut *__handler_, what, done); }`.
      `handle` calls it as `crate::__dispatch_H_E_(&mut self.handler, msg)` and
      `resume` rebuilds a message for the same function.
  * **The parked-continuation table, and the address, live on the handler.** A
    handler of an `actor effect` carries two generated fields, whichever way it
    is bound — a handler is compiled once:
    * `__addr_: Option<usize>` — written by `handle`/`resume` from the
      activation's `SalvoCtx` before the member runs, and `None` when the
      instance was bound with `use` instead. That absence is the **self-send's
      discriminator** [actor-self-send].
    * `__parked_: HashMap<u64, __Cont_H_>` — slot → continuation, emitted when
      the protocol has any member that could be a target.

    They sit on the *handler* rather than on `__Actor_H_` because the **mint**
    happens in a member body, which holds `self` on the handler and cannot see
    the actor struct; `resume` reaches them through `self.handler` (user
    decision 2026-09-15, D5-b). The alternative — a table in the runtime —
    would have changed `SalvoActor::resume`'s decided signature, and the two
    runtimes are the most exactly-mirrored code in the phase.
  * [rs-handler-faces] **A method in an effect's namespace is picked per face.** [handler-member-ns] The trait impl of
    a face takes, for each member, the handler method whose head serves it (`handler_method_serves`: the base name
    agrees and a prefix names this face's effect), then the parameter match as before. Each trait impl keeps the
    trait member's name, so `A.close` and `B.close` are two methods of two impls and nothing in the generated text
    carries the head. A `send fn` member is picked the same way: the actor's and a mixed handler's own enums
    (`__Cont_H_`, `__Priv_H_`) name a member by `handler_member_key` of its written name (`Counter.bump` is
    `CounterBump`; a flat `bump` is `Bump`, as before), a parked continuation rebuilds the message of the first face that
    the member serves, and a flat `send fn` that serves a member of two faces is one continuation answering both. The
    message enums, codec names and protocol hashes are the effects' own and do not change.
  * **[effect-handler-multi] A handler of several effects is one actor with one
    dispatch function per protocol.** One `impl crate::__Stateful_E_ for H` (or
    `__Stateless_E_`) per face (a member that
    implements a same-named member of two faces appears in both impls — Rust
    cannot share a method between two traits, and the signatures are identical
    wherever that is legal, so the body is emitted twice rather than
    forwarded); one `__dispatch_H_<Effect>` function
    per face; and a
    `handle` that asks each protocol in turn —
    `match msg.downcast::<crate::__Msg_Timer_>() { Ok(__m_) => return …, Err(__m_) => __m_ }`
    hands the box back on a miss, which is what makes the chain possible,
    with `__Priv_H_` asked last when the handler has private members. `spawn`
    answers `(__a_, __a_)`: one scheduler index, one mailbox, one tuple element
    per face, so least authority costs nothing at run time.
    * A multi-face `use` is one `Arc<Mutex<H>>` and one handle per face
      [rs-handle], so a fn declaring `[A, B]` bound to one handler's two
      faces borrows two handles of one instance.
  * **The continuation enum**, `__Cont_H_` (an IR enum, rendered as a `pub enum`), emitted beside the **handler** whose
    members it names — the handler, not the effect, because a mint is lexical
    ([effect-handler-multi]: with several faces a handler's members come from
    several protocols, and `replyto` targets the *handler's*). Its variants are
    named after the effect member each one resumes: one variant per send member
    with at least one parameter, carrying that member's parameters **minus the
    trailing one**. The last parameter is the answer itself [actor-replyto],
    which arrives with the reply rather than being stored — so the variant tells
    `resume` both *which* member to call and *what type* to downcast the answer
    to (`Report(String)` for `report(what: Str, done: Reply<Int>)`; a member
    whose only parameter is the answer gets a unit variant, `Advance`). A
    parameterless member gets no variant: there is no answer for a token to
    carry.
  * **`resume`** writes `__addr_`, pops the slot
    (`let Some(__cont_) = self.handler.__parked_.remove(&slot) else { return; };`
    — a reply whose continuation is gone returns silently), matches the
    variant, downcasts `value` to the trailing parameter's type, and hands a
    rebuilt message to the dispatch function:
    `__Cont_Reporting_::Report(what) => crate::__dispatch_Reporting_Reporter_(&mut self.handler, crate::__Msg_Reporter_::Report(what, *value.downcast::<crate::scheduler::SalvoReply>().expect("the awaited answer")))`
    (a `__Priv_H_` to `__dispatch_priv_H_` for a private member).
  * **A dependent handler's child holds its handles** [rs-handle]: the
    dependency handles are the handler's own fields, so the actor body is the
    same struct for every handler (`__Actor_H_ { handler: H }`), and the spawn
    passes the clause's instances and the inherited handles as trailing `new`
    arguments — a construction behind its handle, a plain-effect addr as
    itself, an actor addr over its send stub — so a dependency can be a local
    handler in one program and an actor in the next with no change to the
    child.
  * **The three types erase to scheduler handles**: `eff[E]` and `Pool` are
    `usize` indices, `Reply<T>` is `crate::scheduler::SalvoReply`. Their Salvo
    type arguments have no rendering — the effect an addr serves and the payload
    a token carries are the checker's business, and the message enum is what
    carries payload types into an untyped (`Box<dyn Any + Send>`) runtime.
  * **The shipped runtime speaks the same word**: `salvo_send(addr, …)`,
    `SalvoCtx::addr`, and every internal index is an `addr`. It is emitted
    **into the user's program**, so it shows up in their stack traces beside
    their own code — which is exactly where a second name for one thing would
    cost, and where a real OS pid (a platform handler wrapping process
    management) could sit next to it.
  * **The forms** (runtime calls under `crate::scheduler::`): `spawn H(args) on P` →
    `({ let __h_ = crate::H::new(args); let __cap_ = __h_.__mailbox_capacity_; let __a_ = salvo_spawn(P, __cap_ as usize, std::boxed::Box::new(crate::__Actor_H_::new(__h_)), crate::__DECODE_H_); __a_ })`,
    whose value is the addr — the bound is read off the instance because it
    is the *handler's* [actor-mailbox], and a dependent handler's handles are
    trailing arguments of its own `new` [rs-handle];
    `addr.member(args)` →
    `salvo_send_wire(addr, crate::__Msg_E_::Member(args), crate::__PROTO_E_)`
    [rs-wire]; `waitfor out: Reply<T> { … }` → a block expression that mints
    a waiter, runs the block, then waits and downcasts to `T`:

    ```rust
    {
        let (mut done, __wid) = crate::scheduler::salvo_waiter();
        crate::scheduler::salvo_waiter_decoder(__wid, …);
        crate::scheduler::salvo_send_wire(r, crate::__Msg_Reporter::Report(String::from("inherited"), done), crate::__PROTO_Reporter);
        *crate::scheduler::salvo_wait(__wid).downcast::<i32>().expect("the awaited answer")
    }
    ```

    `send(r, v)` → `salvo_reply_wire::<T>(r, v)`, or
    `(r).send(std::boxed::Box::<T>::new(v))` for a payload with no wire form;
    `pool(n)` is std Salvo (`crate::std_core_actor::pool(1i32)`, over the runtime
    module); `thread()` → `salvo_thread()`; `watch` and `on_idle` are Salvo
    over `reply_token(r)` → `(r).take_local()` [runtime-handles].
  * **[actor-main-pool] An omitted `on` clause is `salvo_current_pool()`** — a
    thread-local read, so the placement a spawn inherits costs nothing and
    needs no signature. `main`'s thread answers pool 0, the pool it is the
    single worker of; a worker thread answers its own; and an activation
    answers the pool its actor runs on, which is what makes "run where the
    work that created you runs" true inside a member too.
  * **[waitfor-pump] `salvo_wait` serves while it waits.** The runtime's wait
    is a loop, not a condvar park: it runs deliverable work for *this thread's*
    pool — everything except activations of the actor doing the waiting — and
    only parks when there is none. That is what runs main-pool work at all
    (nothing else serves pool 0), and the pumped activation runs nested on the
    waiter's stack. `salvo_thread()` is `salvo_pool(1)`: `Dedicated` is erased
    like every qualifier [qual-erasure], and what it buys is static.
  * **[rs-task] A task mint is a scheduled closure, and nothing else.**
    `replyto k(caps) on P` where `k` is a free `send fn` [actor-free-send-fn] →
    `{ let __c0_ = …; crate::scheduler::salvo_mint_task(P, std::boxed::Box::new(move |__v_| crate::k(__c0_, …, *__v_.downcast::<Payload>().expect("the awaited answer"))), <decoder>) }`,
    with `crate::scheduler::salvo_current_pool()` for an omitted `on`
    [task-pool-inherit]. No continuation enum, no slot, no
    `__parked_` entry: the closure *is* the continuation, which is why a task
    needs no dispatcher. The captures are bound to `let`s **outside** the
    closure so they are the values as they were at the mint, and the closure is
    `move` so it owns them.
    * The `Box<dyn FnOnce(SalvoMsg) + Send>` this produces is *not* the
      [rs-fn-field] problem: that is a shared, many-shot `Arc<dyn Fn…>` field,
      while this is one-shot, moved once, and `Send`-checked — which is the
      representational fact that made lambdas-as-targets separable from
      [fate-lambda] and let this ship without it.
    * A free `send fn` itself needs no special emission: it is an ordinary
      `pub fn` whose parameters are all moved and which returns `()`.
  * **[actor-pool-fault-sink] `pool_with_sink(n, sink)`** →
    `crate::scheduler::salvo_pool_with_sink(((n) as usize), Some((((sink) as usize), |__reason_| std::boxed::Box::new(crate::std_core_actor::__Msg_Faults_::Faulted(crate::std_core_actor::Fault { reason: __reason_ })))))`. The runtime holds a `String` and cannot
    construct the `Faults` *message* (a generated enum no Salvo fn can name),
    so the *pool creation site* hands over the constructor.
  * **[actor-watch] [actor-on-idle] `Exit` and `Idle` are the scheduler's
    own**: it is Salvo and builds both (`erase(Exit { reason })`), so a
    watcher's payload is an ordinary answer and `watch`/`on_idle` hand it only
    the core's token. What the runtime adds
    for it is an accounting of *undischarged tokens*: `ActorState.owed` counts
    the tokens aimed at an actor, `PoolState.owed` those aimed at a task or held
    by a frame parked on that pool, and `SalvoReply.tracked` is what stops a
    token being counted twice — a delivery clears it, and so does handing the
    token to the scheduler (`watch`, `on_idle`), which is why a
    program idling with registrations outstanding reports zero. `fire_idle` runs
    where the scheduler runs dry: in `salvo_wait` *before* the deadlock report
    (firing a hook is progress, so the report is what firing nothing leaves) and
    in `worker` before it parks, which is what fires a hook registered by an
    actor while nobody is waiting.
  * **[waitfor-pump] The deadlock report reads a different predicate from the
    hook** (defect fixed 2026-09-18): `idle()` (`active == 0 && quiet()`) is the
    hook's; `stuck()` (`active == parked_frames && main_waits > 0 && quiet()`)
    is the report's. `parked_frames` counts frames sitting in `salvo_wait` —
    `Here::frame` is what tells an activation or task frame apart from `main`'s
    own thread — `main_waits` counts `main`'s own waits, and `quiet()` adds "no
    waiter is parked on a slot that already holds its value", which is the
    delivery-before-pickup window. `report_deadlock` names the actors parked in
    a wait (`WaiterState::parked`) beside the gated ones.
  * **`replyto k(caps)`** → a block that mints, parks and answers the token:
    `{ let (__r_, __s_) = crate::scheduler::salvo_mint(self.__addr_.expect("a parking handler runs as an actor")); self.__parked_.insert(__s_, __Cont_Reporting_::Reported(label.clone(), out)); __r_ }`.
    `replyto!` differs only in calling `salvo_mint_gated` — the gate is the
    runtime's business, not the emitter's. The `expect` cannot fire: a parking
    handler may only be spawned ([actor-replyto], checked), so its members run
    as activations and `__addr_` was written before the body did.
  * **`self.k(args)`** evaluates the arguments once and picks by `__addr_`:
    `{ let __s0_ = …; match self.__addr_ { Some(__a_) => <send of crate::__Msg_E_::K(__s0_)>, None => crate::__Stateful_E_::k(self, __s0_) } }`
    for a face member (the trait by the handler's statefulness), and the
    `__Priv_H_` form with the inherent call `self.k(__s0_)` for a private one
    [rs-actor]. One field, both readings [actor-self-send].
  * **The forwarding stub**, `__Stub_E_`, beside the effect: a generated IR
    handler (`stub`, constructor parameter `addr`) rendered by the ordinary
    handler path, `#[derive(Clone)] pub struct __Stub_E_ { addr: usize }` with
    `new(addr)`, implementing `__Stateless_E_` by sending
    (`crate::scheduler::salvo_send_wire(self.addr, crate::__Msg_Reporter_::Report(what, done), crate::__PROTO_Reporter_);`). `use addr` builds one and
    binds it behind the effect's handle exactly as a handler instance is
    bound [rs-handle]. That indifference is the point: a handler is compiled
    once and bound many ways [actor-use-addr]. A spawn clause's addr becomes
    the same stub, behind a handle in the child's fields.
  * [rs-actor-ir] **Which actor code is IR and which is the backend's**
    [actor-msg] [actor-dispatch]. The IR builder generates the enums
    (`Decl::Enum`: `__Msg_E_`, one variant per send member and carrying the
    protocol hash; `__Priv_H_`, `Init` plus one variant per private send fn;
    `__Cont_H_`), the dispatch functions (`__dispatch_H_E_`, `__dispatch_priv_H_`:
    a switch whose arms `Unpack` the variant and make a `HandlerCall` — a
    face member through its trait with UFCS, `init` and private sends as
    inherent methods) and the stub `__Stub_E_`; the backend renders them
    generically, enums at the end of their module. The backend keeps the
    `SalvoActor` body `__Actor_H_` (`handle`, `resume`, `decode_reply`,
    `__parked_`), the mixed façade `__Fac_H_`, the wire codecs and
    `__PROTO_E_` (`impl __Wire_ for __Msg_E_`), `__DECODE_H_`, and the rendering
    of spawn, send, `replyto` and `waitfor`.
  * **Still refused** (each a diagnostic, none silent): spawning a **generic**
    handler and a **generic effect** as a protocol.

  * `send(reply, v)` without a wire form boxes at the **payload's type**,
    `std::boxed::Box::<T>::new(v)` with `T` read off the token's checked
    payload, so a bare `None` is a typed `Option<T>` rather than an
    `Option<_>` rustc cannot infer.
## Deliberate cuts ([backend-never-wrong])

Reported as codegen errors, never silent wrong code:

* referencing the `Any` type (or any type inference left open) in emitted
  positions: "a value of type `…` reached rust code generation";
* effect member fns with their own generic parameters ("… cannot dispatch
  dynamically yet");
* a generic effect as an actor protocol, and spawning a generic handler;
* a `use` whose effect instance is still generic (an unresolved
  instantiation has no handle type to name, [rs-handle]);
* a mutable use of a value that is a temporary of its own expression;
* a lend or locator shape [rs-loc] cannot express (an intrinsic with no
  locator form, a mutable lend of a non-place);
* a read of mutable data before a later argument mutates it
  [rs-mut-arg-hoist];
* mutating a `Mut` arm of a union parameter received borrowed
  [rs-narrow-mut];
* an intrinsic fn or intrinsic handler with no Rust lowering.

Known acceptable divergences (documented, not errors): extra `.clone()`s
where Kotlin shares references; `Debug`/`Display` formatting of `Option`
values differs from Kotlin's `null` printing (the checker's narrowing rules
make user programs format only unwrapped values); a panic unwinds past code
Kotlin would run in a `finally` [rs-exit-splice].
