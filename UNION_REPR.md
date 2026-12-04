# UNION_REPR.md: Phase 2 of the union tags work (representation, canonical order, wire, rows)

**Status: PARKED, not planned.** Phase 1 (UNION_TAGS.md: `::`, explicit widening, declared tags, the std migration to tags) lands first,
with tags kept as wrapper tags in today's positional unions. This document records what was decided and learned for Phase 2 so that
none of it is lost. When Phase 1 has landed, this becomes a plan in the form AGENTS.md prescribes ("Large changes: plan, review, then
build") and goes through its own review; the reviewers' findings below are the checklist for that plan. Background and the options
weighed are in UNION_VS_ENUM.md; the reasoning for the split is in UNION_TAGS.md section 14 (review rounds 1 to 5).

## 1. Scope

1. **A core layout API** for union types (runtime arms, in order, each with a tag name or canonical key), subsuming `literal.rs`
   `layout`/`to_runtime`, with the canonical key and the enum and class naming rules.
2. **Specialisation of generics over union arms**, replacing Rust's `[generic-union-span]` and giving Kotlin the same, so that
   `is T` on a variable arm is testable in Salvo on both backends (user, 2026-12).
3. **Rust representation**: one flat generated enum per union, variants named by tag, generated `From` per used (source, target)
   pair, lent form as the same enum at references, per-enum codecs, ABI factories and hand-written host files on named variants.
4. **Kotlin representation**: one generic class per tag shared by all unions, `object` for payload-less tags, a marker interface,
   a synthetic wrapper class per type-identified arm type; widening is the identity.
5. **Canonical order, wire and hash**: the wire tag byte becomes the canonical rank (tags by name, then type-identified arms by
   canonical key); the protocol hash includes tag names and the canonical order; actor message unions keep member order.
6. **Row variables**: bare `T` in a union is the rest of the arms, one or more (today's behaviour); `...T` becomes zero or more
   (today it is one or more: every existing site is re-read); an unannotated local gets an inference row variable that never leaves
   its function; written rows are closed; a row variable never unifies with an effect row.

## 2. Decisions taken (user, 2026-12)

- Flat generated enum per union on Rust (the nested `Coprod` form measures the same: equal size and a jump table at 16 arms on rustc
  1.98, arm64; a `repr(u8)` tag grew a 24-byte enum to 32), chosen for readable output, hand-written host files and control of tags.
- Kotlin changes too: a generic class per tag, a wrapper per type-identified arm type first; the arm's own class is a later optimisation.
- The wire tag byte becomes the canonical rank; host-file variant names change.
- Generics that test `is T` on a variable arm are specialised on both backends (a shared opt-in helper in `salvo-backend`).
- Bare `T` one or more; `...T` zero or more; rows closed when written; an inference row variable for an unannotated local.
- `?:` keeps the written arm order on the type and `cmp` stamps keep the stamp-site order, both separate from layout order.
- Nested tags are different types; claims live inside a tag (`NonEmpty Ok List` equals `Ok NonEmpty List`) and a nested tag drops
  completely where a plain payload is wanted (Phase 1 builds this).

## 3. Order of work and the packages as last drafted (UNION_TAGS.md revision 5)

Layout API (identity order) -> Rust specialisation (plain generics, then lent forms, fn values and effect members) -> Rust
representation -> Kotlin representation (parallel lane, own crate and generated files) -> canonical order, wire and hash -> row
variables -> retirement. The two representations come before the canonical order so that hand-written host files become
order-independent and are edited once.

## 4. Findings from the Phase 1 reviews that the Phase 2 plan must answer

- The emitters take union positions from the **type's written arm order**, not from the IR rank (Kotlin `union_arm`, `rewrap`; Rust
  `convert_union`, `narrow`, `held`; about 120 `value_arms()` sites, plus `PassDriver.emitted_arm`, `ArmTest::Arm(d.emitted_arm)`,
  `emitted_arm_ty` and the linear arm indices). Canonical order needs one core layout function both emitters call, with an identity
  order first and a byte-identical gate; a debug mode that shuffles the layout order is the decidable gate that nothing reads the
  written order.
- **Today's generated `UnionN` also emits the wire codec**, and hand-written host files and the generated ABI factories construct
  `Union7::U1(..)` by position (`lib/platform/std/fs/host.rs`, `net.rs`, the aws hosts, Kotlin hosts, `Generator.java`). A "positional
  shim" while enums become named is **not coherent**: the codec, the ABI factories and the hosts must move together or the order change
  must come after both representations. Decide how the pair of representation steps stays green.
- **Enum naming must keep `Ok | Err` and `Err | Ok` apart or identify them on purpose**: naming a Rust enum by the sorted arm-name
  list makes them one enum, which cannot keep a written-position wire byte; and an enum generic over the payloads of its tags only
  has **no lent form for type-identified arms** (today `Union2<&A, &B>`). Decide the lent form of a union of structs.
- **Arms that mention type variables** have no layout key: a bare variable arm has no arm of its own in a layout; a layout exists only
  over a type with its variables substituted. Rust's `[generic-union-span]` (nested positional shapes, `lend_nested`, `bind_type_vars`)
  runs `eq<T>(T?, ..)`, `hash<T>` and the `...T` tests today; specialisation must replace it before the representation changes, and
  must cover transitive specialisation through non-union generics, lent forms (`[rs-lent]`), generic fns passed as fn values, effect
  members and generic handlers, exported (ABI) generics, and **generic types with a bare variable arm** (`struct S<T> { x: T | Str }`).
  Synthesised calls (the `for` loop's `next`, forwarding closures; at least ten sites in `ir/build/body/exprs.rs`) have empty
  `type_args` and the emitter re-derives them with `bind_type_vars`: core must fill them. A recursive generic whose bindings grow is
  a codegen error. The `//~ emits:` lines of `union_spread.sv` (lines 12-13) change.
- **Kotlin erases `T`**: today positional `UnionN` carries what `is T` needs; Kotlin has a `span_nested_slot` carrier for variable-arm
  spans. Specialisation on Kotlin removes the need; the carrier is deleted when it lands.
- **The canonical key** is written from scratch (`typekey.rs` has only the declaration key): declaring module plus declared name with
  aliases followed, generic arguments in canonical form, a base's literals as one arm, `proj` arms by their base, claim qualifiers by
  name and constant arguments (never `ValueRef` roots), so `NonEmpty Str | Str` does not tie. The protocol hash ignores tag names today
  (`canonical_ty` hashes a `Qualified` as its base and a union in written order): tag names and the canonical order must enter it, or
  a rank byte can be decoded under the wrong tag.
- Shared core files (`abi.rs`, `wire.rs`, IR nodes) are edited in the layout package and the order package only, so the Rust and
  Kotlin lanes never edit the same core file. ABI descriptors gain the arm's name.
- Sizes: the Rust representation (generation, `From`, lent forms, codecs, ABI, hosts, regenerated platform and examples, about 53
  `Union\d<` emit assertions and the snapshots) and the Kotlin one are each too large for one agent run; both split into an emitter
  half and a codec, host and regeneration half. Package-11-style layout work touches about 123 sites and is its own package.
- Rows over the wire need only the hash; the row package's entry needs both representations and the specialiser.

## 5. Open questions for the user when this plan is written

1. May the wire byte become the canonical rank in the same packages that introduce named enums and classes, instead of waiting for
   the order package? (The alternative is an enum per written order until `A | B` is `B | A` is decided.)
2. Do lent unions of type-identified arms stay supported (a union of two structs lent as a union of their references)?
3. Must `struct S<T> { x: T | Str }` work on Rust, or may Rust refuse it with a codegen error?
4. Is `A | B` the same type as `B | A` once layouts are canonical (today `List<A | B>` and `List<B | A>` differ)?
5. Is the wire byte of every plain union (`Int | Str`) allowed to change, not only of tagged ones (type-identified arms are ordered by
   canonical key)?

## 6. Appendix: the Phase 2 packages as last drafted (UNION_TAGS.md revision 5)

Kept so that nothing is lost. **They are a draft, not a plan**: round 5 found them NOT YET (section 4 lists why). Package numbers are
those of revision 5; "package 15" there is the canonical-order package and "package 16" the row-variable package. Cross-references to
earlier packages (6a, 8, 9, 10, the `site_of` map, the claims-inside-a-tag model) are to Phase 1.

#### Package 11: core layout API, canonical key and naming (identity order)
- *Entry:* package 10.
- *Changes:* core gains the **layout** of a union type (section 5), subsuming `literal.rs` `layout`/`to_runtime`; in this package the
  order is **identity** (written order). Core also gains the **canonical key** of an arm and the **enum-naming rule**, as pure
  functions, so that packages 13 and 14 name variants, classes and enums with their final spelling:
  - the key of a type-identified arm: declaring module plus declared name with aliases followed, generic arguments in canonical form, a
    base's literals as one arm, `proj` arms by their base, claim qualifiers by name and constant arguments (never `ValueRef` roots), so
    `NonEmpty Str | Str` does not tie; the key of a tag arm is the tag's declaring module and name;
  - a variant (Rust) or wrapper class (Kotlin) is named by the tag, or by the sanitised key with a short hash suffix on collision, never
    by a position;
  - **the Rust enum for a union is named by the sorted list of its arm names** (tags by name, then keys), truncated to a readable prefix
    with a hash of the full list, and is generic over the payload types of its tags only; a union with no tag (seven structs) is one such
    enum with concrete variants; `Ok Int | Err Str | Foo` is one enum with a tag `Ok`, a tag `Err` and a type-identified `Foo`.
  The checker's users (check.rs:6462, 6625, 38890, 38895), both emitters, the IR dump, `emitted_arm_ty`/`PassDriver.emitted_arm` and the
  linear arm indices call the layout for every position; the IR carries the tag name beside the position; **the ABI descriptors
  (`abi::Factory`, `BoundaryCheck::Union`) gain the arm's name** (core edits to `abi.rs`, `wire.rs` and the IR nodes are made here and in
  package 15 only, so packages 13 and 14 never edit the same core file); the arm map of package 1a is in written-order indices
  translated through the layout. The hand-built union path strings go through one helper per emitter.
- *Acceptance:* `crates/salvo-core/tests/layout_tests.rs` (new: `Ok Int | Err Int`, an alias, a generic instantiated arm, literals, a
  `proj` arm, nested groups, `NonEmpty Str | Str`) and `crates/salvo-core/tests/key_tests.rs` (new: the key and enum name of each shape,
  stable across modules and aliases, a collision case); a **named list of position sites** (the notes, checked by a grep gate that no
  site outside the list calls `value_arms()` for position).
- *Exit gate:* generated code byte-identical to package 10.

#### Package 12a: Rust specialisation of plain generics over union arms
- *Entry:* package 11.
- *Changes:* the **specialiser's logic lives in `salvo-backend` as an opt-in helper** (per `[backend-core-layers]`: core states the
  bindings, a backend chooses to specialise), and the Rust backend calls it here (the Kotlin backend calls it in package 14b); it
  specialises a generic whose parameter mentions a union with a variable arm, per concrete bindings; it **replaces `[generic-union-span]`** for non-lent cases (nested positional shapes,
  `bind_type_vars`) so the emitted code mentions only concrete unions; **transitive specialisation** (a generic `f<T>(x: T)` that calls
  `eq(x, x)`, called at `T = A | B`, is specialised too) and generic exported (ABI) functions are covered; the key is (function,
  bindings of the arm-bearing variables); copies are deduplicated; a **recursive generic whose bindings grow is a codegen error**
  (`[backend-never-wrong]`), not a silent stop. Core change: calls the IR gives no type arguments (`for` loop `next`, forwarding
  closures, exprs.rs:230, 773, 1043, 1121 and the others the notes list) (at least ten sites; the notes list them) get their `type_args` filled from the checker's substitution, so the pass never re-derives
  types; the bindings of ordinary calls already exist (`CalleeKind::Fn.type_args`, IR `Call`/`MemberCall`).
- *Acceptance:* std's `eq<T>(T?, ..)` and `hash<T>` at a union; the `...T` run-data tests; `crates/salvo-backend-rust/tests/emit/types/
  specialised_unions.sv` (new: plain, transitive, exported, recursive-growing refused). **Expected golden changes, named in advance:**
  the `//~ emits:` lines of `crates/salvo-backend-rust/tests/emit/unions/union_spread.sv` (lines 12-13, the generic nested-slot output)
  and any golden of a generic over a variable-arm union; the agent lists others and stops.
- *Exit:* green; copies per program on std and compile time recorded (section 10).

#### Package 12b: specialisation of lent forms, fn values and effect members
- *Entry:* package 12a.
- *Changes:* the pass also covers lent call sites and results (`lent_arg`, `lend_nested`, `Ref<'a_, T>`, `Lent::shorten`, `LentMut::reborrow`
  of unions of lent arms, `[rs-lent]`), generic fns passed as fn values, effect member calls and generic handlers (`Measure<A, B>` with
  `x: T | S`, BACKEND_SPEC.rust.md:2955), and implicit forwarding lambdas; `[generic-union-span]` is deleted from the emitter and
  BACKEND_SPEC.rust.md.
- *Acceptance:* `.../emit/types/specialised_lent.sv` (new: one case each for the forms above); every Rust run-data test of the
  `union-span-generics` area unchanged in output.
- *Exit:* green.

#### Package 13a: Rust enums, conversions and lent forms
- *Entry:* package 12b. Owns the Rust emitter and `crates/salvo-backend-rust/tests`.
- *Changes:* the arity-keyed generation (`union_sizes`, `generate_unions_file`, `union_lent_impls`) is replaced by one enum per union
  (naming rule of package 11), generic over the payloads of its tags, **variants named as package 11 says** (written order, until
  package 15); `convert_union` becomes a generated `From` per used (source, target) pair, once; the lent form is the same enum at
  references; `None` stays `Option`; a lone tagged value is its payload; the emitter's positional sites (about 59 `value_arms()` in
  `body.rs`, the others in the named list of package 11) switch to variants; `rs-*` rules and BACKEND_SPEC.rust.md for these. The wire
  codecs, ABI factories and host files are **not** touched here: the enum keeps `From`/`TryFrom`-style shims to the positional shape
  only inside `lib/platform` glue that package 13b regenerates, and no shim survives the package pair.
- *Acceptance:* the Rust golden and run-data suites with the platform glue still positional through the shim;
  `crates/salvo-backend-rust/tests/emit/types/tag_sets.sv` (new); `run/tags/*` on Rust; `size_of` and `Option` niche measurements
  recorded in section 10. About 53 `Union\d<` emit assertions and the insta snapshots are updated and reviewed.
- *Exit:* green.

#### Package 13b: Rust codecs, ABI, hosts and regeneration
- *Entry:* package 13a.
- *Changes:* per-enum codecs (tag byte unchanged: the written position, until package 15); ABI factories (`abi::Factory`, decls.rs:969)
  and `BoundaryCheck::Union` (decls.rs:2170) use the arm names package 11 added; the hand-written Rust host files (fs, net, aws) use
  named variants; `lib/platform/**/*.rs` and `examples/**/rust` regenerated; the shim of 13a removed.
- *Acceptance:* the Rust golden and run-data suites including fs, net and aws; `the_checked_in_host_project_is_current`.
- *Exit:* green; Rust examples regenerated.

#### Package 14a: Kotlin classes and wrappers
- *Entry:* package 12b (and the decision on `is T`, 12b.13); may run in parallel with packages 13a and 13b in its own worktree. Owns the
  Kotlin emitter and `crates/salvo-backend-kotlin/tests`.
- *Changes:* one generic class per tag (`Ok<out T>(val value: T)`), `object` for payload-less tags, a marker interface for unions, a
  synthetic wrapper per type-identified arm type (named by package 11); a union value is the arm instance, so a widening is the
  identity; `union_arm`, `rewrap`, `test_code`, `narrow_code`, `mixed_value` rewritten; `None` stays nullability; the existing
  `span_nested_slot` carrier for variable-arm spans is removed once 14b lands; `kt-*` rules and BACKEND_SPEC.kotlin.md for these.
- *Acceptance:* the Kotlin golden and run-data suites with the codecs and hosts still positional through a shim removed in 14b;
  `crates/salvo-backend-kotlin/tests/emit/types/tag_classes.sv` (new); `run/tags/*` on Kotlin.
- *Exit:* green.

#### Package 14b: Kotlin codecs, hosts and specialisation
- *Entry:* package 14a.
- *Changes:* `UnionN.kt` and `UnionNCodec.kt` removed, codecs per tag (tag byte unchanged until 15); the Kotlin host files and
  `Generator.java`; `lib/platform/**/*.kt` and `examples/**/kotlin` regenerated. **Generic bodies that test `is T` on a variable arm**
  (`detach<T, C>(...T | Box2<C>)`, `T | S` exactly one each, a generic struct field `T | Str` at `T = Str`) are specialised on Kotlin
  through the `salvo-backend` helper of 12a, so erased `T` is never tested at run time (the default of 12b.13); if the user chooses the
  restriction instead, those cases are refusals on both backends.
- *Acceptance:* the Kotlin golden and run-data suites; `run/tags/specialised.sv` with the `detach`, `T | S` and generic-struct cases on
  both backends; `the_checked_in_host_project_is_current`.
- *Exit:* green; Kotlin examples regenerated.

#### Package 15: canonical order, wire and hash
- *Entry:* packages 13b and 14b.
- *Changes:* the layout order becomes canonical (tags by name, then type-identified arms by the key of package 11); `?:` and `cmp` read
  the written order (tests that they are unchanged); the **wire tag byte is the canonical rank** and the **protocol hash includes tag
  names and the canonical order** (`canonical_ty` wire.rs:383-390), with both codecs and the wire round-trip tests updated; actor
  message unions keep member order; `lib/platform/**` regenerated; `Generator.java` adapted. No enum, class or host file changes name
  or shape: only positions in codecs, ABI factories and the IR move. Whether `A | B` and `B | A` become one type is pending the user
  (12b.9).
- *Acceptance:* `.../check/tags/canonical_order.sv` (two programs spelling a union in different orders have equal layout, hash and
  bytes; `Good Int | Bar Int` and `Good Int | Bad Int` hash differently); `wire_tests` with named bytes; package 8's stamp test passes;
  **a debug mode that shuffles the layout order** (an environment variable): the run-data suites of both backends pass with it on
  (golden and emit tests are not part of the shuffled run); `the_checked_in_host_project_is_current`.
- *Exit:* green. Wire bytes change (decided).

#### Package 16: row variables
- *Entry:* packages 8, 12b, 13b and 14b (rows over the wire need 15 only for the hash). check.rs: serial.
- *Changes:* `...T` becomes zero-or-more; bare `T` keeps today's behaviour; **every existing `...T` site is listed and re-read**
  (`Ty::spread_marker` types.rs:645, `unify_union_arms` :40947, `unify_union_split` :41039, `validate_type` ids
  `type-union-spread:*` :29325-29365; tests and `Unions.md`); kinds (a row variable against a type variable); a row variable never
  unifies with an effect row; the inference row variable for an unannotated local (never escapes its function); written rows closed; a
  function over `Ok Int | ...T` accepts `Ok Int` alone. The helper of 12a/12b specialises row-polymorphic functions on both backends (key: function and
  row bindings; type arguments stay generic in Rust); package 16 is serial after 13b where it edits the Rust backend and after 14b where
  it edits the Kotlin backend.
- *Acceptance:* `.../check/tags/{rows,row_inference}.sv` (including a function generic over an effect row and an arm row),
  `.../run/tags/rows.sv` on both backends.
- *Exit:* green.

## 7. Where the record is

UNION_VS_ENUM.md (options, measurements, research), `notes/UT-map-backend.md` (the backend code map: arity-keyed generation, positional
strings, the wire, hosts, the std and test counts), `notes/UT-review-r1.md` to `UT-review-r5.md` (the findings above in full),
`notes/UNION_TAGS-rev3.md`, `-rev4.md`, `-rev5.md` (the Phase 2 packages as drafted in each revision, with their entry gates,
acceptance cases and golden diffs named).
