# RUST_RENDERING.md — Rust rendering for roots in types and generics over projections (WP-J0)

The design note WP-J builds from (ROOTS_BUILD_PLAN.md WP-J0), reviewed in
five rounds to agreement (2026-11-21). It retires with WP-J: its rules go to
BACKEND_SPEC.rust.md and docs/compiler/Projection-Rendering.md (slice J8),
its record to COMPLETED.md, and the file is deleted.

# WP-J0 — Rust rendering of per-slot roots and of generics over projections

## Revision 5 changes (the orchestrator, review round 4)

- **R4-B1**: C4 rule 1 covers **any owned value [proj-mixed] gives no
  owner**, not only a computed one: a captured or named owned value answered
  by a lambda at a slot the call binds to a root (`h3(a, (p) -> d)`, written
  and read-only) and a body's `return d` of a consumed owned `d: T` at `->
  proj(?s) T` (`h5`) are refused too. The refusal sits **at the answer**
  (the lambda's body, the `return`), not at a binding, so
  `println(h3(a, (p) -> copy(p)).hp)` is refused in the statement. §2.3's
  "everything that reaches such a slot is then one of the call's places"
  holds once C4 refuses these.
- **R4-N1**: the justification is [proj-mixed], [proj-readonly-return] and
  [proj-root-slot] (a slot binds the join of its occurrences, `None` adding
  nothing; an owned value in a result needs an owner), not
  `proj-anywhere:temporary` (which limits a temporary view's binding, at
  the `let`). C4's check is tagged with those labels.

## Revision 4 changes

Against review round 3 (`notes/WP-J0-review.md`, "## Round 3"), with the
orchestrator's decisions. Every program named below was run through
`target/debug/salvo` at HEAD `8258c565` (analyze, Kotlin run, Rust emit),
and the shapes marked "(rustc, revision 4)" compiled and ran under rustc
1.98, in `tmp/j0f/` (deleted). The "Revision 3 changes" and "Revision 2
changes" sections below are the record of earlier rounds; where they
disagree with the body (the `rs-slot-root:copied` fixpoint, WP-C4 "before
WP-S"), the body as revised here holds.

**Blocking**

- **R3-B1** (§2.3, §0, §8, §9.1, §9.3, §10's J3/J5 rows, WP-C4, transitional
  list): option (a). **WP-C4 lands before J3** (checker-only; it may run
  beside J1/J2; J3's entry gate requires it). C4's rule 1 is widened from
  `copy` to **any owned value [proj-mixed] gives no owner** answered or stored where the type
  says `proj(…) T` or at a writable result, lambdas included, as
  LANGUAGE_SPEC.md [proj-mixed] states (`proj-type:owned-value`). Its
  acceptance adds `h2`'s `return f(x)` and `h3(a, (p) -> copy(p))`
  (refused), with `h3(a, (p) -> p)` accepted. Reproduced: both programs
  check at HEAD and print `1` on Kotlin (the write `w.hp = 50` reaches a
  copy), and Rust refuses both with `rs-canbe-proj:answers-projection`.
  - **J3 builds no `copied_slots` fixpoint and no `rs-slot-root:copied`**:
    §2.3's B5 subsection now says why neither is needed (no accepted
    program makes an element from a rootless `proj(?r) T`). The emit-data
    `pick` with `return copy(a)` (`position_lists.sv:250`) no longer checks
    once C4 lands, so C4 moves it to check data.
  - **J3 keeps `rs-canbe-proj:answers-projection`, narrowed** to a call
    whose callee answers its top-level slot's `proj(?r) T`, given a
    projection, **with a fn value over `T` among the arguments**, until J5
    renders call-site callbacks. Without that, J3 would turn HEAD's refusal
    of `h3(a, (p) -> p)` into a rustc failure. It is on the transitional
    list (narrowed by J3, removed by J5). J3's emit data asserts it on
    `h3(a, (p) -> p)` (written and read-only forms). The natural-bodied
    `pick` case (`position_lists.sv:272`) flips to `emits:`.
  - **J5's run data adds `h3(a, (p) -> p)`** on both backends: the written
    form prints `50`, the read-only form `2`. **(rustc, revision 4)**:
    `h3::<usize>(&a, &mut |p: &usize| -> usize { *p })`, then `squad[w].hp
    = 50`, prints `50`; `h3::<&Player>(&&squad[1], &mut |p: &&Player| ->
    &Player { *p })` prints `2`.
  - **Found while checking: the lambda rule needs care.** std's `map`
    answers `f: (T) -> proj(?u) U`, and `map(names, (n) -> "${n}!")` checks
    and must keep checking. So C4's rule for a lambda's owned answer at a
    fn type's `proj(?s) T` result is "refused when the call binds `?s` to a
    root through another occurrence" (`h3`'s `x`). Where the answer is
    what binds the slot (`map`'s `?u := None`), it stays free. The call
    rule for arguments already works this way: `pick(a, Mut Player {…},
    true)` was cited as precedent here (wrongly: R4-N1; the rule is
    [proj-mixed] with [proj-root-slot]'s join). The map call is in C4's
    acceptance as still checking.

**Non-blocking**

- **R3-N1** (§1.2, spec draft, §7 clause 3, risk 6, summary): "a fn with one
  group" now reads "a fn with **one group that takes a parameter**", and
  "several groups" reads "several groups that take a parameter". So
  `map_to`'s and `map`'s parameterless `?u` groups do not make them
  two-group fns, and `seq_surface.sv:19` keeps `&mut`.
- **R3-N2** (WP-C4 rule 2): the parameter form is a **lambda parameter**,
  with a repro: `let heal = (h: Mut List<proj(squad) Mut Player>) ->
  size(h)` then `heal(hurt)` (`hurt = filter(squad, …)`) is
  "`call-resolve:fn-value-arg-mismatch`: `heal` takes `Mut List<proj(squad)
  Mut Player>` here, found `Mut List<proj(squad) Mut Player>`". A
  **declared** fn parameter `fn count(squad: List<Mut Player>, hurt: Mut
  List<proj(squad) Mut Player>) -> Int` given `hurt` already checks at HEAD,
  so it goes into the acceptance as staying accepted.
- **The conditional question about `let xs: List<Int> = Mut List(1, 2)`** is
  deleted from "Questions for the user". The reviewer showed it is not a
  language call ([var-drop-assign]). WP-C4 rule 2 instead says: stop and ask
  if the fix changes which annotations are accepted beyond the
  writable-element comparison.

---

## Revision 3 changes

Against review round 2 (`notes/WP-J0-review.md`, "## Round 2"). Every
program named as checked was run through `target/debug/salvo` at HEAD
`8258c565` (analyze, Kotlin run, Rust emit), and every shape marked
"(rustc, revision 3)" compiled and ran under rustc, in `tmp/j0d/` (deleted).

**Blocking**

- **R2-B1** (§1.2, spec draft, §1.1 case 2, §0, risk 6, J3): which fn types
  take a group's root is now **today's rule for a fn with one group**:
  every fn type mentioning any non-effect type variable of the fn takes it,
  `&mut` when any writes through a bare lent-`Mut` parameter over one
  (`fn_ty_takes_bundle`/`bundle_vars_of`, `fn_ty_bundle_mut`, bundle.rs
  78–116). That covers every std fn and every golden, so `count`'s `?iter`
  (`inferred_lend.sv:42`, `:53`) keeps its root and `map_to`'s `?add`
  (`seq_surface.sv:19`) keeps `&mut`, and J3's rename-only gate holds.
  **Per-group mention applies only to a fn with several groups**; the one in
  the tree is emit data `sequences.sv:260`'s `two<I, J, T, U>`, whose call
  stays `rs-iter-place:call`; J3 adds a declaration-only case for it. The
  transitional bundle is **keyed by `bundled_struct`'s predicate**
  (bundle.rs:33, std's adaptors and user structs alike): a fn taking or
  answering such a struct keeps `__B_`, every other bundled fn gets
  `__R{k}_`. §7 clause 3 counts the call's hidden roots as arguments.
- **R2-B2** (§2.1 rules 1 and 3, spec draft, J5): a position-valued argument
  (a handle, a writable projection local, a `for` element held as a
  position) at a read-only bare occurrence **adapts**: the path type beside
  another path candidate, otherwise materialized as `&X`. `two(hurt, h, (p)
  -> p.hp)` checks and prints `12` on Kotlin; **(rustc, revision 3)**
  `two::<usize>(&hurt, &h, &mut |p: &usize| squad[*p].hp)` prints `12`. It
  joins J5's run data. **`two-reps` stays, no longer defensive**, for a
  borrow beside positions, with two checking examples: `inner2` (a
  parameter `p: proj(?r) Mut Player`, which Rust holds as `&mut Player`,
  given to `bw<T>(xs: List<Mut T>, x: T, …)` beside `ps: List<proj(?r) Mut
  Player>`: no conversion exists) and `inner` (the read-only `two(ps, p,
  …)`: a conversion exists, copying `ps` into a list of borrows, not built
  in J). Neither can be called (the independence rule), but both bodies are
  emitted; Kotlin runs a program declaring them.
- **R2-B3** (§2.3, spec draft, J3, §10) *(superseded in revision 4: WP-C4
  lands before J3, so the fixpoint and `rs-slot-root:copied` below are not
  built)*: "copies a rootless slot" is now a
  **least fixpoint over calls**: a slot is copied when the body's call to
  std's `copy` binds `copy`'s `?root` to it (and its group takes no root),
  or any call binds a copied slot of the callee to it. The refusal fires
  only where a copied slot is bound to a real root. It lives in the **Rust
  backend** (`Shared::copied_slots`, beside the groups in
  `ir_emit/slots.rs`, computed like `send.rs` `compute`): its inputs are
  Rust choices (which groups take a root, `T` as the representation) that
  Kotlin, whose `T` is the element, never asks; the Salvo fact under it,
  an owned copy is not a place, is the checker's, and WP-C4 (new) enforces
  it and retires the refusal. Verified: `helper`/`pick` and the generic
  caller `outer` check, Kotlin refuses them at emit, Rust at HEAD refuses
  them only through `rs-canbe-proj:answers-projection`, which J3 retires;
  under the rule all three slots are copied and both calls in `main` are
  refused. A scan of every `.sv` in the tree finds one fn copying a
  top-level slotted parameter (the emit-data `pick`, already refused), so no
  green program changes. J3's emit data adds the program.

**Non-blocking**

- **R2-N1** (§3.1): the read-only answering lambda is built in its argument
  as `&mut { let __r = &squad; move |p: &usize| &__r[*p].name }`, after the
  hoisted arguments. **(rustc, revision 3)**: beside a hoisted `grow(&mut
  squad)`, `lmap::<usize, &String>` prints `["a", "c"]`.
- **R2-N2** (§2.3, §10): `set_hp(h, (x) -> { x.hp = 66 })` reproduced: it
  prints `66` on Kotlin and fails rustc at HEAD with no refusal
  (`set_hp::<&crate::Player>(&mut squad[__h1__], …)`, E0308). **(rustc,
  revision 3)**: `set_hp::<usize>(&mut h, &mut |x: &mut usize| { squad[*x].hp
  = 66; })` prints `66`. Added to J5's run data, and to §10 as an open
  defect for ROADMAP until J5. Between J3 and J5 it stays as at HEAD.
- **R2-N3** (§2.1, §2.2, J3, J5): `pick::<usize>` comes from `slot_rep`
  answering a `ref` type argument and a new `ModuleEmitter::type_arg`
  rendering a `ref` as its path type. That `ty` change moves from J5 to J3,
  scoped to turbofish type arguments; no golden turbofish spells a `ref`
  today.
- **R2-N4** (§3.1): a lent place with a computed step (an array index that
  is not a local, parameter or literal) has the step hoisted into a
  temporary in source order, and is lent through it.

**Checker defects and owners** (§9.3's new table, §10's WP-C4)

1. Unslotted iterator consumer "no matching overload" → **WP-S**, named in
   WP-S's entry gate as a precondition.
2. Owned `T` accepted at `proj(?r) T`, with R2-B3's transitive case → **WP-C4**
   (proposed), a ROADMAP item until it lands; it retires
   `rs-slot-root:copied`.
3. The `__pick{N}_` internal error (`proj-root-subst:uncovered`) → a ROADMAP
   open-defect entry under the `?:` picks/joins lowering, outside this
   build.
4. A body cannot spell a struct root as its own slot → **WP-S**'s checker
   piece, named in its entry gate.
5. The `ref`/`proj` spelling (§9.3 item 3; three repros reproduced again) →
   **WP-C4**, before WP-S.

WP-C4 ("checker fixes before S", §10) holds 2 and 5, with acceptance named
in advance; it may run beside the J lane and must land before WP-S.

---

## Revision 2 changes

Against review round 1 (`notes/WP-J0-review.md`). Every program named as
checked was run through `target/debug/salvo` (analyze, Kotlin run, Rust emit)
and every Rust shape marked "(rustc, revision 2)" compiled and ran under
rustc 1.98, in `tmp/j0b/` (deleted).

**Blocking**

- **B1** (§2.1): a free `T`'s Rust type is read from the arguments holding it
  and from the signature's occurrences, not from the binding alone. An
  occurrence the signature writes `Mut` (`List<Mut T>`, `(x: Mut T)`), or a
  result the caller writes through, forces the path type; the binding's own
  `Mut` does not. Two representations at once are refused,
  `rs-generic-proj:two-reps` (new, defensive). `bump(hurt, …)` over
  `List<Mut T>` renders as `bump::<usize>` (rustc: `101 9 102`, as Kotlin);
  `rs-pos-list`'s relaxation covers `List<Mut v>`. J5 acceptance adds it.
- **B2** (§3.1, §7 clause 3, risk 5): at a call with a root-capturing fn
  value, every argument that is not a lent place, a literal or a lambda is
  evaluated into a temporary in source order (through [rs-mut-arg-hoist]'s
  `call_args_with`), and the lambdas and wrappers are built last. A computed
  fn value is evaluated in its place; only its wrapper is built last. Both of
  the reviewer's E0502 programs render (rustc: `3`, `4`, as Kotlin). An
  argument whose *value* borrows the root stays clause 3's refusal.
- **B3** (§1.1, spec draft): a group takes a parameter only when values under
  it reach the body held (rebindable list elements with all of
  `rooted_vars`' exclusions, iterator emissions with `bundled_fn`'s, a
  struct's fn field, concrete positions). A top-level lent `proj(?r) T`
  takes none, so `eq`, the keyed containers' and map's fns keep today's
  parameters and J3's rename-only gate holds by construction. Grouping moved
  to the Rust backend (`ir_emit/slots.rs`, N9).
- **B4** (§2.3, new subsection): a top-level slot with a bare `T` beside it.
  Read-only: `T` is the borrow `&X`, the bare argument is passed as `&&X`,
  callbacks take `&&X`, no root (rustc: `hp_or` prints `9`, and `5` for a
  missing index). A bare `T` beside a position, or consumed, answered or held:
  `rs-slot-root:element` (new). Writable with no bare `T`: §3 callbacks over
  the position. `hp_or` and `hp_take` (consumed) added to J3.
- **B5** (§2.3) *(superseded in revision 4: the checker refuses these
  programs, WP-C4, before J3)*: `rs-slot-root:copied` (new) refuses a call binding a
  projection to a body that `copy`s a rootless slotted `proj(?r) T`; the
  emit-data case stays refused under the new id, with a message that does not
  claim Kotlin runs it (N14). The checker hole is checker defect 2 (§9.3).
- **B6** (§6.2, spec draft): rule 2's borrow view covers top-level lent
  `proj(?r) T` / `T?` only, and only when every occurrence of the variable is
  top-level lent. A container, writable or consumed occurrence makes the
  variable the union for the whole callee, as the checker's `bind_arm_slots`
  lets the container decide; a callback over it is a callback over the union,
  so `map(ms, (v) -> v)` keeps rendering. `rs-mixed-arg:arms` narrows to a
  writable top-level occurrence given a single arm. Found while checking:
  `contains(ms, u)` fails E0282 at HEAD (Kotlin `true`), the same fill defect
  as `same(u, w)`; added to J6.
- **B7** (§7, §10, §9.3): the plan's unslotted-`filter`-over-`iter(squad)`
  case and `kept-callback` case (i) are replaced with reachable list forms:
  `keep_if(hurt, …)`, `sum_rootless(iter(xs))`, and (i) `each_with(hurt, (p) ->
  { p.hp = 1 }, first)`. (iii) and (iv) now name verified programs
  (`keeper(hurt, …)`, `shower(hurt)`). Case (ii) is unreachable at HEAD (the
  checker's independence rule refuses all three shapes tried) and stays
  defensive. The "no matching overload" defect is checker defect 1, proposed
  for WP-S (or a small checker fix opening J5).

**Non-blocking**

- **N1** (§1.4, §2.2, J1): `RootBinding.shown` is kept, renamed `held_roots`,
  with a Salvo-meaning doc; `slot_rep` reads it.
- **N2** (§4.2, J4): `Proj`/`ProjMut`/`Path` for `usize` into `VecDeque<E>`
  added (rustc, with `Placed` over a deque of owned elements and of
  positions); "a map slot" dropped.
- **N3** (§4.2, spec draft): never write a bound on a place type.
- **N4** (§4.3, J4): a caller's unbounded variable passes `Owned`, a bounded
  one its own `M` (rustc); the bound is not transitive.
- **N5** (§4.3): in J only unslotted variables take `Placed`.
- **N6** (§4.3, J6): `second(ms)` over mixed values added to J6.
- **N7** (§3.1, risk 1, J5): a whole-value assignment to a lambda parameter
  over a position is a rebinding of a local copy (rustc: `hurt` unchanged).
- **N8** (§7): a directly rendered lambda captures the root only when its
  body uses its parameter over `v`; wrappers always capture. The reviewer's
  `judge(hurt, squad, (q) -> size(q) < 2)` is refused by the checker at HEAD
  (independence), so it is not used as the example.
- **N9** (§0, §1.1, §1.4): grouping lives in the Rust backend; `sig` keeps
  per-signature Salvo facts.
- **N10** (§7, J5): `canbe_proj.sv:5` drops its backend label; J5 greps core
  for `rs-generic-proj`.
- **N11** (§4.3, §10): the two-marker set and `Lent`'s deferral are recorded
  as a plan deviation; `Lent` is on the transitional list.
- **N12** (J1): the `sig` tests stay as regression tests over named std
  signatures.
- **N13** (§9.3): the internal error is checker defect 3; B7's and B5's are
  defects 1 and 2.
- **N14** (§2.3): fixed with B5's new message.

The slicing table (§10) is rewritten with these cases, each slice's flipped
run data, and the plan deviations.

---

Design note for WP-J of ROOTS_BUILD_PLAN.md (revision 9), written before any
code, for review to agreement. It turns ROOTS_IN_TYPES.md §5.7 into
renderings a builder can implement: the Rust shapes, the emitter functions
that change, and the slices that land green one at a time.

State read: HEAD `8258c565` (WP-L), the binary built from it. The Rust shapes
below marked **(rustc)** were compiled and run with rustc 1.98 on hand-written
files (inlined here; the scratch files under `tmp/j0/` and, for revision 2,
`tmp/j0b/` are deleted). Shapes not marked are described, not yet compiled.

Draft BACKEND_SPEC.rust.md text is marked **Spec draft**. It is written
against the rule labels the build will use: [rs-slot-root] (new: replaces
[rs-root-bundle] for fns), [rs-place] (new: the place trait),
[rs-generic-proj] (narrowed), [rs-canbe-proj] (re-stated over slots),
[rs-mixed-arg] (new).

New Rust ids this note introduces, all Rust-only (Kotlin runs every program
they refuse):
`rs-slot-root:two-roots`, `rs-slot-root:shared` (§1.3),
`rs-slot-root:element` (§2.3, B4),
`rs-generic-proj:two-reps` (§2.1, B1, R2-B2: a borrow beside positions),
`rs-generic-proj:kept-callback` (§7), `rs-mixed-arg:arms` (§6). Narrowed:
`rs-canbe-proj:answers-projection` (J3: only a call with a fn value over
the slot's `T`, §2.3, R3-B1). Retired: `rs-canbe-proj:answers-projection`
(J5), `rs-generic-proj:unsupported` (J5). Not built (revision 4):
`rs-slot-root:copied`, since WP-C4's checker fix lands before J3 (§2.3).

---

## 0. What the backend has today, and what each part becomes

| Today (file: function) | What it does | In WP-J |
|---|---|---|
| `salvo-backend/src/present.rs`: `present_slots_as_opt_in`, run by `rust/ir_emit/mod.rs:78`, `kotlin/ir_emit/mod.rs:46`, `kotlin/ir_emit/skeletons.rs:37` | Takes slots out of the IR's types (`types::unslot`), names `Ty::RootParam` roots again (`types::fn_roots_named`), and sets a slotted variable's type argument to the projection its slot bound (`present_calls`, from `RootBinding.shown`/`.arms`) | **Deleted** (J2). Kotlin reads the IR link-blind. The Rust backend computes the third part itself (`Shared::slot_rep`, §2.2), from `RootBinding.held_roots` (today's `shown`, renamed and documented as a Salvo fact, §1.4) |
| `TypeParam.canbe_proj` (`ir/nodes.rs:155`, set by `ir/build/decls.rs` `slotted_type_params`) | "a slot is written over this variable" | **Removed** (J1): `salvo_core::ir::sig::slot_over(fd, var)`, read off the signature's types |
| `rooted.rs`: `rooted_vars`, `over_elements`, `rebind_callback` ([rs-canbe-proj]) | A slotted `T` held as a list's element takes `__R{k}_`, `__E{k}_`, `__r{k}_`; its callbacks over the element are rebound in the body | **Kept**, keyed by **slot group** instead of by variable (J3); read from slot types; its exclusions become the group rule's (§1.1) |
| `bundle.rs` ([rs-root-bundle]): `bundled_fn`, `bundle_vars_of`, `fn_ty_takes_bundle`, `bundle_arg_here`, … | A generic fn stepping an iterator takes one `__b_: &__B_`, handed to every callback | **Replaced for fns** by one hidden root per slot group, same shape (J3); a fn with one group that takes a parameter keeps today's fn-type rule exactly (§1.2, R2-B1, R3-N1). **Kept, as `__B_`, for every struct `bundled_struct` matches** (bundle.rs:33: a generic struct with a step field over one of its type parameters; std's adaptors, and a user struct of that shape alike) **and every fn taking or answering one** (`names_bundled`: the adaptors' `filtering`/`next`/`detach`, a user fn over such a struct) until WP-S |
| `rooted.rs`: `bind_pos_list_params` ([rs-pos-list] `__pr{i}_`), `decls.rs` `bind_view_params` ([rs-view] `__vr{k}_`) | A concrete-element slot whose values are positions takes its root | **Kept**; the parameter is found from the slot in the type (J1/J3), not from `is_pos_list` alone |
| `rooted.rs`: `host_positions`, `wrap_host_callbacks` ([rs-host-wrap]) | Callbacks given to a host fn over positions are wrapped at the call | **Kept until WP-I**; the template for §3's call-site callbacks |
| `generic_proj.rs`: `generic_proj_unsupported` (`rs-generic-proj:unsupported`) | Refuses what the retired `proj-type-var:rooted`/`held` refused | **Replaced** by `generic_proj_kept_callback` (`rs-generic-proj:kept-callback`, §7) (J5) |
| `body.rs` ~5730: `rs-canbe-proj:answers-projection` | Refuses `pick` given projections (the presented `T = &X`) | **Narrowed** (J3): the natural-bodied `pick` renders (§2.3); a call whose callee answers its slot's `proj(?r) T` and is given a fn value over `T` stays refused (`h3(a, (p) -> p)`) until J5 renders call-site callbacks, then **retired** (J5). A body making an owned value at `proj(?r) T` (`return copy(a)`) is refused by the checker (WP-C4, before J3), so no Rust id replaces it |
| `body.rs` ~5795: `rs-pos-list:unsupported` "given to a callback that answers a projection of its element" (`map(hurt, (p) -> p)`) | | **Stays** until WP-S (§8's `map(hurt, (p) -> p)` row) |
| `runtime/seq.rs`: `Proj`, `ProjMut`, `Path`, `impl<E> Proj<(), E> for E` | Rooted bodies read an element through its root | `Proj`/`ProjMut` **kept** for declared slots' rebinding; **new** `Placed<M>` with markers `Owned`, `Stored` (§4); **new** `Proj`/`ProjMut`/`Path` impls for `usize` into `VecDeque<E>` (§4.2, N2) |
| (none) | | **New** `ir_emit/slots.rs` (Rust backend): slot groups and which group takes a hidden root (§1.1). Grouping is a Rust rendering choice, so it is not in core (N9) |

The rule that orders everything below (design §5.3): **a generic body never
resolves a `T`**. Only fn values read through a `T` that is a projection, and
they are built where `T` is concrete: at the call site (§3), or by a body that
declares the root and hands it on (§1).

---

## 1. One hidden root per slot

### 1.1 Which slots, grouped

The IR's types carry the slots after J2 (no presentation): `Ty::RootSlot(s)`
in a `Qual.links` link (`proj(?s) T`), in `Named.roots` (`Cursor(?c)`), and in
`Ty::RootedVar { name, slot }` (`It(?i)`). `types::slots_over_vars` already
finds the ones sitting directly over a variable.

**A slot lying within another gets none** (the user's rule, 2026-11-20). Read
structurally, at the declaration, from point 15 ("that `e` lies within `i`
follows from `next` having one parameter"). Slot `?b` lies within slot `?a`
when:

1. **a chain**: `proj(?a) proj(?b) T` (`ListIter`'s `next` answers `proj(?l)
   proj(?root) T`); or
2. **a struct root over its arguments**: `S<…proj(?b) T…>(?a)`; or
3. **a step over a rooted variable**: `It(?a)` beside a group or callback
   answering `Emitted proj(?b) T | Finished` over `It` (`?Next<It, proj(?e)
   T>`), which is how std's consumers write it.

The slots fall into **groups** (the transitive closure of "lies within"). The
grouping and the choice of which group takes a parameter live in the Rust
backend (a new `ir_emit/slots.rs`, `ModuleEmitter::slot_groups(fd)`), not in
`salvo_core::ir::sig` (N9): "lies within" is used only to choose Rust hidden
parameters, and a garbage-collected backend would never ask. The per-slot
facts it reads (which slots a signature has, what each sits over) are core's
`types::slots_over_vars` and `sig::slot_over` (§1.4).

**A group takes a parameter only when values under it reach the body held**
(revision 2, B3): when the body holds the group's values somewhere its own
code must resolve them, as opposed to receiving one lent at the top level. A
`proj(?r) T` (or `T?`) at a **top-level lent parameter** is a borrow on Rust
whatever it is given (Projection-Rendering.md), or the position itself
(§2.3), so it needs no root even when a fn type of the signature takes a `T`
(`eq<T>(a: proj(?root) T?, b: proj(?root) T?, ?eq: (T, T) -> Bool)` keeps
today's `eq__TOpt_TOpt_<T: Clone>(a: &Option<T>, b: &Option<T>, eq: &mut dyn
FnMut(&T, &T) -> bool)`, with no root). Exactly these cases take one, each
with **today's predicate carried over unchanged, keyed by group**:

1. **A list slot over a variable** (`list: List<proj(?root) T>`, today's
   `rooted.rs` `rooted_vars`): a parameter holds the variable as a `List`
   element (`list_elem`), and all of `rooted_vars`' exclusions hold: the fn
   is `FnKind::Plain` with a body, not a locator, stores no callbacks
   (`stores_callbacks_pub`), is not erased, has no position-list parameter;
   every callback over the variable is rebindable (takes it bare and lent,
   answers no `T`, is not kept, once or consumed); and a writing callback is
   the only one over it. A fn failing an exclusion gets no group parameter,
   as it gets no root today.
2. **An iterator group** (today's `bundle.rs` `bundled_fn`): a step parameter
   (`(s: Mut It) -> Emitted proj(?e) T | Finished`, `is_step`) mentions a
   slotted variable, or a parameter or the result names a bundled struct; and
   `bundled_fn`'s exclusions hold (not a locator, platform, intrinsic or
   erased fn; not already a list slot's case). A fn that takes or answers a
   struct `bundled_struct` matches (bundle.rs:33, which reads the struct's
   shape, not its module: std's adaptors and a user struct with a step field
   over its type parameters alike) keeps the transitional bundle under its
   old name, `__B_`/`__b_`, in J (R2-B1): the transitional bundle is keyed
   by that predicate, not by "std's adaptors". Every other bundled fn's
   group renders as `__R{k}_`/`__r{k}_`.
3. **A struct field over a declared root** (§5.2): a parameter's struct type
   has a fn-typed field taking a value under the group.
4. **A concrete slot whose values are positions the body resolves**
   (`ps: List<proj(?r) Mut Player>`, a writable view `c: Cursor(?c)`): today's
   [rs-pos-list] and [rs-view] cases, found from the slot.

Elements of other containers (`Set<proj(?root) T>(?hash, ?eq)`, a map's keys
and values, a deque's elements) take no group parameter, **as today**:
`rooted_vars` reads `List` elements only (`list_elem`). So map's `to_str`,
`eq` and `hash` (`map.sv` ~362–421, `?to_str: (v: V) -> Str` over `proj(?v)
V`) keep today's parameters, and a call giving one positions it cannot
resolve stays refused as today ([rs-pos-list]); the set constructors are
`platform fn`s and keep [rs-host-wrap] until WP-I. A container type's
binders (`(?hash, ?eq)`) are not fn types the body calls with held values. A
slot that only a result names
(`map`'s `proj(?u) U`) gets none: nothing in the body resolves it, and the
callback that answers it is the caller's.

Because each case is today's predicate, in std after J this gives exactly
today's parameters, by construction: one group for every consumer of an
iterator (`{?i, ?e}`: `map`, `filter`, `reduce`, `to_list`, `count`,
`each_mut`, `map_to`, `filter_to`), one per list slot (`{?root}`: list
`map`/`filter`/`reduce`), and none for `ListIter`'s `next`, `iter`, `copy`,
`remove_first`, `eq`, `pick`-shaped fns or the keyed containers' fns. (The
fns over a bundled struct keep `__B_` until WP-S, case 2.) J3's gate (Rust
goldens change by the rename only) checks it.

What a **top-level slot over a variable** with no group parameter means for
the rest of the signature (a bare `T` beside it, callbacks over `T`) is
§2.3.

### 1.2 The declaration

Group `k` renders as a type parameter `__R{k}_: ?Sized` and a value parameter
`__r{k}_: &__R{k}_`, after every declared and implicit parameter, in group
order (the slots' first occurrence in the signature).

**Which fn types take a group's root, and `&mut`** (revision 3, R2-B1). A
list group keeps `rooted_vars`' per-variable rule (each list group is one
variable; its callbacks over that variable are rebound, `Rooted.mutable`
when one writes). For the handed-root shape (iterator groups):

- **A fn with one group that takes a parameter** (every std fn and every
  golden; revision 4, R3-N1: §1.1 puts every slot in a group, and a group
  that takes no parameter does not count, so `map_to`'s `?u` in `?add:
  (dest: Mut D, elem: proj(?u) U)` and the iterator `map`'s `?u`, groups of
  their own that a result or a callback names, leave both fns one-group)
  keeps today's rule
  exactly: **every fn type of the signature mentioning any non-effect type
  variable of the fn** takes the root (`fn_ty_takes_bundle` over
  `bundle_vars_of`, bundle.rs:105–116), whether or not that variable is
  under the group, and the root is `&mut` when **any** fn type writes
  through a bare lent-`Mut` parameter over one of those variables
  (`fn_ty_bundle_mut`/`bundled_fn_mut`, bundle.rs:78–92). So `count`'s
  `?iter: (c: C, k: K) -> Mut It(?i)` keeps `&__R0_`
  (`implicits/inferred_lend.sv:42`, `:53`) and `map_to`'s `?add: (dest: Mut
  D, elem: proj(?u) U)` keeps `&mut __R0_` and makes the root `&mut`
  (`iteration/seq_surface.sv:19`), as today, and J3's rename-only gate
  holds.
- **A fn with several groups that take a parameter** (no std fn; in the
  tree, only emit data
  `iteration/sequences.sv:260`'s `two<I, J, T, U>`, whose call is refused,
  below): a fn type takes the root of **each group whose variables it
  mentions** (a variable is under a group when one of the group's slots sits
  over it: `I(?i)`, `proj(?e) Mut T` put `I` and `T` under `{?i, ?e}`), in
  group order, and that root is `&mut` when the fn type writes through a
  bare lent-`Mut` parameter over one of that group's variables. A fn type
  mentioning only variables under no group that takes a parameter takes
  none: what it is handed is
  rootless or, bound to a projection at the call, a §3 call-site callback
  over a captured root. `two`'s declaration then renders `f: &mut dyn
  FnMut(&mut T, &mut __R0_)`, the `I` step `… &__R0_`, the `J` step `…
  &__R1_`, `__r0_: &mut __R0_, __r1_: &__R1_`. Its call stays
  `rs-iter-place:call` in J (`walk_call` builds one walk of positions per
  call; the reason "takes a second walk of writable places (two roots in
  one bundle)", rooted.rs:942, loses its parenthetical).

The per-group rule for several groups is the narrower one on purpose: with
one root per group, handing a fn type a root it never resolves would make it
borrow that root for nothing, and two groups' roots handed to one closure
are two borrows that `rs-slot-root:shared` would then have to refuse.

- **A list slot over a variable** (`list: List<proj(?root) T>`) keeps
  [rs-canbe-proj]'s rendering: `proj(?root) T` is the Rust `T` (the call's
  representation), bare `T` beside it is the element `__E{k}_`, the bound is
  `T: crate::seq::Proj<__R{k}_, __E{k}_>` (`ProjMut` when mutable), and each
  callback over the element is **rebound on entry** (`rooted.rs`
  `rebind_callback`). Unchanged text, so std's list fns keep their goldens.
- **An iterator group** (`{?i, ?e}`) keeps [rs-root-bundle]'s shape with the
  bundle renamed: the fn types the rule above picks take the group's root
  last (`next: &mut dyn FnMut(&E, &mut It, &__R0_) -> …`), and each call of
  one hands it on (`next(e_, &mut *it, &*__r0_)`). Today's `__B_`/`__b_`
  become `__R0_`/`__r0_` (and `__R1_`… for a second group), except in fns
  over a bundled struct (§1.1 case 2). A
  slotted fn-type parameter `keep: (x: proj(?l) T) -> Bool` is **handed** the
  root this way, never capturing it: that is the "takes the root as a
  parameter instead of capturing it" of WP-J's bullet.
- **A concrete slot** (`ps: List<proj(?r) Mut Player>`) keeps `__pr{i}_`/
  `__vr{k}_` with the concrete root type (`rooted.rs` `pos_list_root`,
  `Vec<E>`); found from the slot, so a read-only `List<proj(?r) Str>` (borrows,
  nothing to resolve) takes none, as today.

**Spec draft [rs-slot-root].** *A fn takes one hidden root per slot group.
Slots that lie within one another (a chain, a struct's root over its type
arguments, a step over a rooted variable) are one group. A group takes a
parameter `__r{k}_: &__R{k}_` (`&mut` when a fn type of the signature writes
through it) only when values under it reach the body held: as a list's
elements whose callbacks can be rebound, as an iterator's emissions, in a
struct's fn-typed field, or as positions of a concrete element the body
resolves. A slot at a top-level lent parameter takes none: its value is a
borrow, or the position itself. In a fn with one group that takes a
parameter, every fn type
mentioning a type variable of the fn takes the group's root last (`&mut`
when any of them writes through one); in a fn with several such groups, a
fn type takes the root of each of them whose variables it mentions. The
body hands a root on
at every call of a fn type taking it. Fns taking or answering a struct that
keeps a step over its type parameters keep the transitional bundle
[rs-root-bundle] until std's adaptors are rooted.
The caller passes, per group, the root its positions are in, or `()` when
the values under it hold no positions.*

### 1.3 The call

From the call's `root_bindings` (slot → link) and the arguments, per group of
the callee:

1. The group's root is the root of its **innermost** slot bound to a real root
   (collapse, design §3.1): `iter(hurt)` binds `?i := hurt`, `?e := squad`,
   and the root is `squad`; `iter(squad)` binds both to `squad`.
2. It is passed (`ModuleEmitter::root_arg`, `&squad` / `&mut squad`) only when
   the values under the group are **positions at this call**: a list of
   positions (`pos_list_arg`, `temp_pos_list`, `call_pos_root`), a walk of
   positions (`walk_call`, `walk_positions`), a handle (`position_in`). Otherwise
   `&()` / `&mut ()`. These are today's three sources, unchanged; only the
   key changes (group instead of variable or bundle).
3. A body passing values under its own group to a callee's group hands its own
   root on (`&*__r0_`, `&mut *__r0_`), as the bundle does today
   (`bundle_arg_here`), mapped through the `root_bindings` link
   (`RootSlot(own slot)`).
4. The closures the caller writes for the callee's fn types (lambdas,
   wrapped named fns and locals, `?Next` fills) take the group's root and
   resolve positions in it (`render_walk_call` today). Unchanged.

**Refused at the call** (new defensive ids; the checker's independence rules
should already refuse each, so no program in the tree reaches them):

- `rs-slot-root:two-roots`: one group needs two different real roots (a
  view struct held as positions over `hurt` whose elements are in `squad`, so
  the step needs `hurt` and the elements `squad`). std's `ListIter` borrows
  what it walks, so its own root never needs passing.
- `rs-slot-root:shared`: two groups need one root and one of them `&mut`
  (rustc would refuse the two borrows).

### 1.4 What happens to the `FnDecl`/`Field` facts

All are read off the IR's types after J1. They become functions in a new
`salvo_core::ir::sig` module (core: each is a Salvo fact about one signature,
which slot sits over what and which parameter a result is lent from; the
grouping of slots is not, and stays in the Rust backend, §1.1), and the
fields are deleted:

| Field | Derivation from the IR types | Readers switched |
|---|---|---|
| `TypeParam.canbe_proj` | `sig::slot_over(fd, var)`: a `proj(?s) var` link or `var` is a `RootedVar` (`types::slots_over_vars`) | `generic_proj.rs`, `bundle.rs`, `rooted.rs`, `decls.rs` ~1189/~1279 (`own_proj`), `paths.rs` ~259, `body.rs` ~5735 |
| `ret_roots` | already `result_root_params(name_root_params(ret))` (`ir/build/decls.rs` ~705): moved as is | `views.rs` ~606, ~1354 |
| `ref_anchors` | a parameter whose projection qual has a link naming another parameter (`proj(c) Mut T` → `(a, c)`) | `body.rs` ~4228, ~5855; `decls.rs` ~1363; `refs.rs` ~163; Kotlin `mod.rs:2138` |
| `view_anchors` | a parameter whose `Named.roots` link names another parameter (`w: Window<T>(d)`) | `decls.rs` ~1437, `views.rs` ~179, ~829, ~849, `paths.rs` ~272 |
| `borrows` | the parameters `roots_of(ret)` names, plus the parameters writing a slot `ret` names (`roots::root_params`'s rule, on `Ty`) | `refs.rs` `lend_index`, `mod.rs` ~742, `views.rs` ~632, ~732, ~1357, `decls.rs` `ret_lifetime` |
| `Field.root_slots` | the field type's links (and held structs' `roots`) naming the struct's declared roots, by index | `views.rs` ~73, `generic_proj.rs` ~66, ~93 |

`borrows` today also takes `Checked::fn_lends` and deduction targets
(`ir/build/decls.rs` ~616–656). Since WP-F a result names its roots, so the
two should agree; J1's gate checks it (byte-identical output). **If they
disagree anywhere, `borrows` stays a field** and the disagreement is recorded,
rather than changing what a result is lent from inside a rendering package.

`hands_out_places` stays (WP-G's signature fact). `RootBinding.arms` stays (a
Salvo fact: the slot was bound arm by arm, Q-G8), read by §6.

**`RootBinding.shown` is kept, renamed `held_roots`** (revision 2, N1). It
cannot be both deleted and reproduced: `present_calls` reads
`link_roots(&b.shown)` (present.rs:95), not `b.link`, and the two differ
(`contains(hurt, b)`: `link` is `b`'s, `shown` is `hurt`'s `squad`). It is
computed by the checker (`check.rs`, where `RootBinding` is built), and it
is a Salvo fact: *the roots the values under the slot live in*, read from the
slot's occurrences inside containers' type arguments where it has any, else
`link`'s. So it stays in core under that name and doc (the doc at
`ir/nodes.rs` `RootBinding` loses "the presentation pass shows a backend"),
and `Shared::slot_rep` (§2.2) reads it. Recomputing it in the backend from
the arguments' types was the alternative; it duplicates a checker
derivation for no gain, and J2's byte-identical gate would have to prove the
two agree.

---

## 2. A type variable bound to a projection

### 2.1 Unslotted `T`: the projection's representation

A type variable no slot touches is bound by the call's `type_args`
(`T := proj(squad) Mut Player`). Rust's `T` is **how the caller holds a value
of that type**, so a generic body passes, stores and returns it as any `T`.

**It is read off the substituted occurrences, not off the binding alone**
(revision 2, B1). The checker splits a writable element's `Mut` off into the
signature's occurrence: `fn bump<T>(xs: Mut List<Mut T>, f: (x: Mut T) ->
None)` called `bump(hurt, (x) -> { x.hp = x.hp + 100 })` binds `T :=
proj(squad) Player`, read-only, while `hurt` is `Vec<usize>`. std's
`update(list: List<Mut T>, …)` is written the same way (design §5.4 rule 2).
So the emitter (`Shared::free_rep(callee, var, binding, args) -> Ty`, in
`generic_proj.rs`) decides per variable:

1. **Each argument whose parameter type mentions `v` gives a candidate**: the
   argument's Rust type matched against the parameter's shape (`hurt:
   Vec<usize>` at `List<T>` or `List<Mut T>` gives `usize`; `long:
   Vec<&String>` at `List<T>` gives `&String`; a read-only projection held
   as a borrow at a bare `x: T` gives `&X`; a handle at a bare `x: Mut T`
   gives its path type).
   **A position-valued argument at a read-only occurrence adapts**
   (revision 3, R2-B2): a handle, a writable projection local or a `for`
   element held as a position, at a read-only bare `x: T` (or `T?`), gives
   no fixed candidate. It takes the **path type** when another candidate is
   the path type (another argument holds `v` as positions, or an occurrence
   is writable, rule 2), and is passed as the position (`&h`); otherwise it
   is **materialized as `&X`** (`&&squad[h]`, §2.3's read-only borrow). A
   list of positions does not adapt: it always gives the path type (making
   it a list of borrows would copy it).
   `two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int` called `two(hurt,
   h, (p) -> p.hp)`, with `h = get(squad, 1) ?: unreachable!()`, checks and
   prints `12` on Kotlin; `hurt` gives `usize`, so `h` adapts to it.
   **(rustc, revision 3)**: `two::<usize>(&hurt, &h, &mut |p: &usize|
   squad[*p].hp)` prints `12`. The materialized form (`&&squad[h]` at `x:
   T`, the callback over `&&Player`, `T = &Player`) compiled and ran in the
   same file, as for `hp_or` (§2.3).
2. **A writable occurrence** admits only the path type: `T` is the
   position. An occurrence is writable when **the signature writes the
   `Mut`** (`Mut T`, `T` under a `Mut` element such as `List<Mut T>`, a fn
   type's `(x: Mut T)`), or when the call's **result** holds `T` and its type
   at the call is a writable projection the caller may write through. The
   binding's own `Mut` does not make a parameter occurrence writable: a lent
   `x: T` is read-only whatever `T` is bound to (the checker types `hp_or`'s
   lambda parameter `proj(squad) Player` under `T := Mut Player`, §2.3).
3. **The candidates must agree.** After rule 1's adaptation, what is left
   is a **borrow** (a value Rust holds as `&X` or `&mut X`, which no
   conversion turns into a position) beside the path type, or beside a list
   of positions. Such a call is refused: `rs-generic-proj:two-reps`
   (revision 3, R2-B2: no longer defensive, both shapes below check at HEAD
   and Kotlin runs the programs). A **parameter** `p: proj(?r) Mut Player`
   is a borrow on Rust (`inner(p: &mut crate::Player, ps: &mut Vec<usize>,
   __pr1_: &mut Vec<crate::Player>)` at HEAD), so in its body:
   ```salvo
   fn bw<T>(xs: List<Mut T>, x: T, f: (y: Mut T, z: T) -> None) -> None { for y in xs { f(y, x) } }
   fn two<T>(xs: List<T>, x: T, f: (y: T) -> Int) -> Int { … }
   fn inner2(p: proj(?r) Mut Player, ps: List<proj(?r) Mut Player>) -> None {
       bw(ps, p, (y, z) -> { y.hp = z.hp })      // writable `List<Mut T>` forces the path; `p` is `&mut Player`
   }
   fn inner(p: proj(?r) Mut Player, ps: List<proj(?r) Mut Player>) -> Int {
       return two(ps, p, (q) -> q.hp)            // read-only: positions beside a borrow
   }
   ```
   Both check (`T := proj Player`, `T := proj Mut Player`). `inner2` has no
   conversion at all. `inner` has one, making `ps` a list of borrows
   (`ps.iter().map(|i| &__pr1_[*i]).collect::<Vec<&Player>>()`, then `T =
   &Player`), which costs a copy of the list and is not built in J; it is
   the refinement to add if a program needs it. Neither fn can be called
   (the checker's independence rule refuses `inner(h, hurt)`: "this
   argument is rooted in `squad`, which `p` takes mutably"), but their bodies
   are emitted, so a program that only declares them is refused on Rust
   and runs on Kotlin (it printed `2` with a `main` calling neither). That
   is the loud choice [backend-never-wrong]. Converting the borrow back to a
   position (`seq::index_in`, a search) was the alternative; it costs a
   scan per element and fails where the borrow is not in the root.
4. **With no argument holding `v`** (it occurs only in fn types or the
   result), the binding decides, by the table below, a writable occurrence
   again forcing the path type.

| Representation | Rust `T` | Example |
|---|---|---|
| a position (an argument holding positions, a `ref`, a writable `proj(c) Mut X`, or any binding at a writable occurrence) | its path type: `usize` into a list, a deque, `(usize, usize)` for a run, a `__Proj_…` enum (`paths.rs` `handle_path_ty`) | `count_owned::<usize>(&hurt)`, `bump::<usize>(&mut hurt, …)` |
| a read-only borrow (`proj(c) X` held as `&X`, `X` not a Copy scalar) | `&X` (`decls.rs` `ty`'s `proj` arm, `unsized_ty`) | `count_owned::<&String>(&long)` |
| a Copy scalar's projection | the scalar (`proj` is dropped, types.rs `qualify`) | |
| a view struct with roots | the struct's own Rust type (`ListIter<'_, i32>`, a writable view's positions struct) | `sum_rootless::<ListIter<'_, i32>>` |
| a mixed union | §6 | |

`ModuleEmitter::ty` needs one change, **made in J3** (revision 3, R2-N3),
since J3's writable `pick` is the first call to spell a position as a type
argument: a `ref` type **in a call's type argument** renders its path type
(`paths.rs` `handle_path_ty`), not today's fallback `&mut X` (decls.rs
~156–171, "This fallback only fires where no locator site applies"). It is a
separate entry, `ModuleEmitter::type_arg`, used where a turbofish is
spelled, so the fallback elsewhere (`types/borrowed_slots.sv:115`'s
`Union2<&mut crate::A, &mut crate::B>`) is untouched. No golden turbofish
spells a `ref` today (`rg '::<[^>]*&mut ' lib/platform examples crates/*/tests`
finds none); the only ones that reach the fallback at HEAD are the broken
`hp_or::<&mut crate::Player>` (§2.3) and its kind. A lifetime in a turbofish
type is left elided (`&String`, `ListIter<'_, i32>`), which rustc infers.

The generic body is **not changed**: it never reads through `T` (§5.3), so
`fn count_owned<T: Clone>(xs: &Vec<T>) -> i32` serves `T = Player`, `usize` and
`&String` alike. **(rustc)** `count_owned::<usize>(&hurt)`,
`keep_if::<usize>(&hurt, &mut |p: &usize| squad[*p].hp < 2)`, and (revision 2)
`bump::<usize>(&mut hurt, &mut |x: &mut usize| { squad[*x].hp = squad[*x].hp
+ 100; })`, printing `101 9 102` as Kotlin does.

`rs-pos-list`'s "passed to a parameter that does not take its root alongside"
is relaxed for `List<v>` **and `List<Mut v>`** parameters of an unslotted `v`
(§3.2): `bump(hurt, …)` hits it today, beside `rs-generic-proj:unsupported`.

Places of a `T` the body takes in its own parameters (`proj(xs) T`) are §4.

### 2.2 Slotted `T`: the representation from the slot's binding

Under a slot, `T` is the element (design §5.2), and the Rust `T` of
[rs-canbe-proj]/[rs-slot-root] is the representation of `proj(?s) T` at the
call. present.rs's `present_calls` computes it from `RootBinding.shown`/`kind`;
J2 moves that logic into the Rust backend as `Shared::slot_rep(callee, slot,
binding, type_arg) -> Ty`, reading `RootBinding.held_roots` (§1.4), used where
the turbofish is spelled. *(As built, J2: `Shared::slot_reps(callee,
type_args, bindings, own)` in `ir_emit/slots.rs`, applied to a call's type
arguments at the top of `call` and before `loc_call`, so every reader of
them sees the spelling; ROADMAP §0ce WP-J2's call 3.)* Its output is exactly what the presentation gave
(J2's gate is byte-identical). §2.3 adds what J3 changes in it for top-level
slots. It returns a Salvo `Ty` (the presented type argument, rendered by
`ModuleEmitter::type_arg`, §2.1), and in J3 it chooses that type's
qualifier by §2.3: `proj` (the borrow) where every occurrence is read-only,
`ref` (the position) where one is writable, the link kept. So the writable
`pick`'s `pick::<usize>` comes from `slot_rep` answering `ref(squad) Mut
Player` and `type_arg` rendering a `ref` as its path type (R2-N3); nothing
renders a position type argument by another route.

### 2.3 A slot at a top-level lent parameter: no root, `T` is the representation

This covers every slot over a variable that sits at a **top-level lent
parameter** (`proj(?r) T`, `proj(?r) T?`) and so takes no group parameter
(§1.1): `pick`, `eq`, and the shape of `hp_or` below (revision 2, B4).

#### `pick`: a body that resolves nothing

`fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T` has no
callbacks, so no group parameter (§1.1). Its Rust `T` is the representation of
`proj(?r) T`, and lent parameters are `&T`, the result `T` (cloned):
`pub fn pick<T: Clone>(a: &T, b: &T, first: bool) -> T`. The call passes each
argument in that representation. **(rustc)**:

```rust
let p: &Player = pick::<&Player>(&&squad[0], &&d, false);   // ?r := squad | d, read
let q: usize   = pick::<usize>(&h1, &h2, true);             // ?r := squad, written: squad[q].hp = 50
let o: Player  = pick::<Player>(&Player {…}, &Player {…}, true); // ?r := None (temporaries)
```

Today's failure (`rs-canbe-proj:answers-projection`) came from the presented
`T = &X` meeting arguments passed as `&X` rather than `&&X`. With the call
passing the representation it renders, and
`run/types/root_slots.sv#a_pick_with_its_natural_body_answers_its_arguments_places`
runs on both backends; the emit-data case
`handles/position_lists.sv#a_pick_with_its_natural_body_is_refused_too`
(l.272) becomes an `emits:` case. **The id is narrowed in J3, not retired**
(revision 4, R3-B1): it stays for a call whose callee answers its top-level
slot's `proj(?r) T`, is given a projection there, and is given **a fn value
whose type mentions `T`**. That is the first condition today's predicate
(`body.rs` ~5730: a slotted variable bound to a projection, a lent bare
parameter over it, the result the variable) already reads, plus "a fn
value argument over `T`". Such a call needs §3's call-site callbacks (or,
read-only, a callback over `&&X`, which J3 could render but does not split
off: one predicate is simpler, and J5 renders both). Without the narrowed
refusal J3 would turn HEAD's refusal of
```salvo
fn h3<T>(x: proj(?s) T, f: (y: proj(?s) T) -> proj(?s) T) -> proj(?s) T { return f(x) }
// main: let a = get(squad, 0) ?: unreachable!()
//       let w = h3(a, (p) -> p); w.hp = 50
```
into a rustc failure (HEAD renders the lambda `|mut p| -> <its answer
type> { … }` against `f: &mut dyn FnMut(&usize) -> usize`). Checked at HEAD:
the program checks, prints `50` on Kotlin, and Rust refuses it with this
id. J5 renders it and retires the id (§10). The message is reworded for the
narrowed case: "`{callee}` answers a projection of its type parameter
(`-> proj(?r) T`) and is given a projection and a fn value over `T` here,
which the Rust backend cannot render yet (the Kotlin backend runs it).
`copy(…)` the arguments, or pass the containers they are in". The IR's `ref` container for the call result
(`refs.rs` "the lent argument, for a call's result"; golden
`ir_pick_of_two_positions_in_one_container` shows `Player@main`) is read from
the result type's link instead (`squad`'s storage, `List<Mut Player>`): §6 row
"A call result's `ref` container …".

#### A bare `T` and callbacks beside the slot (B4)

`fn hp_or<T>(a: proj(?r) T?, d: T, f: (x: T) -> Int) -> Int` called
`hp_or(get(squad, 1), Mut Player { hp: 5 }, (p) -> p.hp)` checks (`T := Mut
Player`, the slot `?r := squad`, the lambda's `p: proj(squad) Player`) and
prints `9` on Kotlin. Today Rust emits `hp_or::<&mut crate::Player>(…,
&crate::Player { hp: 5 }, &mut |mut p| …)` and fails rustc (E0277, E0308).
Under a slot a bare `T` is the element (design §5.2), so the general rule
for a top-level slot is, per call, from the occurrences of `T` (writable as
§2.1 rule 2 defines it: a `Mut` the signature writes, or a result the caller
may write through):

- **Read-only** (no writable occurrence, and nothing consumes, answers or
  stores a bare `T`): `T` is the **borrow** `&X`. The slot's argument is
  passed as a borrow (a locator result or a handle materialized read-only,
  `&Option<&X>` here), a lent bare `T` argument in that representation
  (`&&Player { hp: 5 }`), and callbacks over `T` take `&T` (`&&X`). No root
  is needed: every value is a borrow. **(rustc, revision 2)**:
  ```rust
  crate::hp_or::<&crate::Player>(
      &{ match get_platform_(&squad, 1i32) { Some(l) => Some(&squad[l]), None => None } },
      &&crate::Player { hp: 5i32 },
      &mut |p: &&crate::Player| -> i32 { p.hp })      // prints 9; with index 7, prints 5
  ```
- **Writable** (`T` is the position) **beside a bare `T` argument**, or a
  bare `T` **consumed, answered or held** (`=> !d`, `-> T`, stored in a
  list), whatever the occurrences: refused, `rs-slot-root:element`. A
  position cannot stand for an owned `Player { hp: 5 }`, and a borrow cannot
  be consumed or kept. Giving the group a root and the bare `T` the element
  `__E{k}_` (the rooted list fns' shape) is the alternative; it needs a
  caller-side root for an argument that is in no root, so it is left for
  WP-S if a program needs it.
- **Writable with no bare `T` argument** (`pick` whose result the caller
  writes, `w = pick(a, b, true); w.hp = 50`; `fn set_hp<T>(a: proj(?r) Mut T,
  f: (x: Mut T) -> None)`): `T` is the path type, the slot's arguments are
  passed as positions, and each callback is a §3 call-site callback over the
  position (the slot's binding names the root), as for an unslotted
  variable. `set_hp(h, (x) -> { x.hp = 66 })` checks and prints `66` on
  Kotlin; at HEAD it **fails rustc with no Rust refusal** (`set_hp::<&crate::Player>(&mut
  squad[__h1__], &mut |mut x| …)`, E0308, reproduced in revision 3), an
  open [backend-never-wrong] defect for ROADMAP until J5 renders it
  (R2-N2). **(rustc, revision 3)**: `set_hp::<usize>(&mut h, &mut |x: &mut
  usize| { squad[*x].hp = 66; })` prints `66`. The callbacks are J5's (§3),
  the path type argument J3's. In J3, a writable top-level slot whose call
  has a fn value over `T` is left as at HEAD: a callee answering `None`
  (`set_hp`) fails rustc E0308 (the ROADMAP defect), and a callee answering
  `proj(?r) T` (`h3`, above) stays refused by the narrowed
  `rs-canbe-proj:answers-projection` (R3-B1). J5 renders both.

All three apply where the slot is bound to a projection. Bound to owned
temporaries (`?r := None`), `T` is the owned type and the call renders as
any generic call does.

#### A body that makes the element from `proj(?r) T` (B5): the checker's, before J3

With no root, a body cannot produce the **element** (a bare `T`) from a
`proj(?r) T`: on Rust its `T` is the borrow or the position, so `copy(a)`
renders `a.clone()`, a copy of the *position*. Emit data
`handles/position_lists.sv#a_generic_answering_a_projection_of_its_type_parameter_is_refused`
(l.250) has `pick` return `copy(a)` as `proj(?r) T`, and the checker accepts
the writable form (`w = pick(a, b, true); w.hp = 50` over `Mut List<Mut
Player>`, `w: proj(squad) Mut Player`). Rendered, `w.hp = 50` would write
`squad[0]`, where `copy(a)` means a fresh element; Kotlin refuses it at emit
("cannot `copy` a value of type `T`"). So the program has no single
meaning [backend-never-wrong].

The same owned value reaches a slot's answer in more ways than a `copy` in
the body (review round 3, R3-B1), and each checks at HEAD:

```salvo
fn helper<T>(x: proj(?s) T) -> proj(?s) T { return copy(x) }          // through a callee: pick → helper
fn h2<T>(x: proj(?s) T, f: (y: T) -> T) -> proj(?s) T { return f(x) } // an owned `T` from a fn value
fn h3<T>(x: proj(?s) T, f: (y: proj(?s) T) -> proj(?s) T) -> proj(?s) T { return f(x) }
// main: a = get(squad, 0) ?: unreachable!()
//   let w = h2(a, (p) -> copy(p)); w.hp = 50
//   let w = h3(a, (p) -> copy(p)); w.hp = 50   // the copy is in a lambda built at the call
```

Kotlin runs both `h2` and `h3` and prints `1` (the write reaches a copy,
while the checker types `w` as `proj(squad) Mut Player`); Rust at HEAD
refuses both with `rs-canbe-proj:answers-projection`.

**Decision (revision 4, the orchestrator, adopting R3-B1's option (a)):
the checker refuses all of these, and WP-C4 lands before J3** (§10). They
are one checker defect (2, §9.3): LANGUAGE_SPEC.md [proj-mixed] already
says that a owned value with no owner given to a `proj(xs) T` slot or result is
`proj-type:owned-value`, and that a writable result answers places only.
C4 refuses `helper`'s and `pick`'s `return copy(…)` and `h2`'s `return
f(x)` in their bodies, and `h3`'s lambda answer `copy(p)` at the call,
where `?s` is already bound to `squad` through `x`. `h3(a, (p) -> p)` and
`pick`'s natural body still check.

**So J3 builds no Rust refusal for it.** Revision 3 planned
`rs-slot-root:copied` over a fixpoint of copied slots in the Rust backend
(`Shared::copied_slots`). Neither is needed. Once C4 has landed, no accepted
program makes an element from a rootless `proj(?r) T`: a body cannot answer
or store an owned value there, and a lambda cannot answer one at a slot the
call binds to a root. Everything that reaches such a slot is then one of
the call's places, so the representation `T` is the right value to hand
back. The fixpoint would also have missed `h3`, whose copy is in a lambda
built at the call, not in any fn body. The emit-data case at l.250 stops
checking when C4 lands, so C4 moves it to check data (§10). The bare `T`
that `h2` answers would otherwise have needed `rs-slot-root:element` to
count a fn type's result as "answered". C4 refuses it in `h2`'s body
instead, so `element` keeps the meaning given above.

**Spec draft [rs-slot-root], continued.** *A slot over a variable at a
top-level lent parameter takes no root. Its variable is the borrow `&X` when
every occurrence is read-only (a bare argument beside it is passed as that
borrow, callbacks take it), and the position when one is writable (callbacks
are then written at the call over the position); a bare argument beside a
position, or one consumed, answered or held, is refused
(`rs-slot-root:element`). Nothing a body answers at such a slot is owned
(the checker refuses an owned value there, [proj-mixed]), so the variable's
representation is the value handed back.*

---

## 3. Call-site callbacks

### 3.1 Which fn values

At a call that binds an **unslotted** variable `v` to a type whose
representation needs its root to be read (a position, or a struct holding
positions), every fn value argument whose type mentions `v` is rendered **over
the representation**, resolving against the root the binding names:

- **a lambda** is rendered directly, its parameter over `v` bound as a handle
  into the root (`rooted.rs` `bind_pos_elem`, which a positioned walk's
  element already uses): `(q) -> q.hp < 2` is
  `&mut |q: &usize| squad[*q].hp < 2i32`, `(p) -> p` is `|p: &usize| *p`,
  `(p) -> p.name` (read-only, answering a borrow) is built in its argument
  as a block capturing the root by a reference of its own, `&mut { let __r
  = &squad; move |p: &usize| &__r[*p].name }`, after the call's hoisted
  arguments (below; R2-N1: a `let __r = &squad` ahead of the call would be
  live across a hoisted `grow(&mut squad)`, rustc E0502). **(rustc,
  revision 3)**: `lmap::<usize, &String>(&hurt, &mut { let __r = &squad;
  move |p: &usize| &__r[*p].name }, __arg2_)` after `let __arg2_ =
  grow(&mut squad);` prints `["a", "c"]`;
- **a fn passed by name, a fn-typed local, an implicit fill** is wrapped:
  `&mut |__x0_: &usize| player_to_str(&squad[*__x0_])` (as
  `wrap_host_callbacks` does, with the root known at the call);
- **a fn value computed by an expression** is evaluated in its place in the
  argument order into a temporary, and only its wrapper is built last
  (below): `let __cb = pick_cb(3); … &mut { let __r = &xs; move |x: &usize|
  __cb(&__r[*x]) }`;
- a `(x: Mut T)` parameter captures the root `&mut`: `each::<usize>(&mut hurt,
  &mut |p: &mut usize| squad[*p].hp = 10)`.

**(rustc)** every shape above compiled and ran (cb.rs, place3.rs).

**Root-capturing fn values are built after the call's other arguments**
(revision 2, B2). A capture conflicts with any other argument *expression* of
the same call that reads or writes the root while producing an owned value,
which clause 3 (§7) does not see. At HEAD both of these check and run on
Kotlin, and fail rustc when the closure is built in place (E0502 both ways):

```salvo
println(each(hurt, (p) -> { p.hp = 10 }, size(squad)))   // a read of squad after the writing closure
println(keep_n(hurt2, (q) -> q.hp < 2, grow(squad)))     // a write of squad after the reading closure
```

So at a call with at least one root-capturing fn value, the call's arguments
are evaluated in source order into temporaries (`__arg{N}_`, through
`call_args_with`'s [rs-mut-arg-hoist] machinery, with each root-capturing fn
value counted as lending its root, mutably when it writes): every argument
that is **not** a lent place (`&hurt`, `&mut hurt`: naming a place has no
effect), a literal, or a lambda. A lent place whose path has a **computed
step** (an array index that is not a local, a parameter or a literal,
`&mut cells[next_slot()]`) is not effect-free: its computed steps are
evaluated into temporaries in source order like any other argument (`let
__arg0_ = next_slot(); … &mut cells[__arg0_ as usize]`), and the place is
lent through them (R2-N4); the emitter does this itself rather than
relying on the IR having bound such steps already. Then the lambdas and
wrappers are built in the argument list, which is safe because building a
closure has no effect, so the order of effects is the source order. **(rustc, revision 2)**, printing
`3` and `4` as Kotlin does:

```rust
let __arg2_ = squad.len() as i32;
println!("{}", each::<usize>(&mut hurt, &mut |p: &mut usize| { squad[*p].hp = 10; }, __arg2_));
let __arg2_ = grow(&mut squad);
println!("{}", keep_n::<usize>(&hurt2, &mut |q: &usize| squad[*q].hp < 2, __arg2_));
```

An argument whose Rust **value** borrows the root (a lent place in it, a
read-only projection of it) cannot be hoisted out of the way: it is still
lent when the closure runs. That is clause 3's refusal (§7), which stays.
The alternative to hoisting, extending clause 3 to "another argument
expression mentions the root", refuses programs that render easily.

**A whole-value assignment to a lambda's parameter is a rebinding** (N7). A
Salvo assignment to a projection local rebinds it (`p = v` in `put<T>(xs:
Mut List<Mut T>, v: Mut T)` leaves `xs` unchanged on Kotlin). A §3 lambda over
a position with a `Mut T` parameter receives `&mut usize` into the callee's
list, so `x = other` must render as a rebinding of a local copy (`let mut
x__1_: usize = *x; x__1_ = other;`), never `*x = other`, which would rewrite
the callee's stored position. **(rustc, revision 2)**: `hurt` stays `[0, 2]`.
Writes *through* the parameter (`x.hp = 1`) resolve against the root as
usual.

A binding whose representation is self-contained (a borrow `&X`, a Copy
scalar, an owned value, a borrowing struct) needs no capture: the lambda is
rendered over `&X` as any lambda is, with no wrapper.

**The root** is the type argument's link (`squad`), resolved to the
emitter's handle for that local (`self.f.handles`, `pos_lists`, a hidden root
`__r{k}_` of the enclosing fn when the link is its own slot). This needs the
IR's call `type_args` to name **IR locals**: today they come from
`self.ctx.ir_tys(type_args)` (`ir/build/body/exprs.rs` ~1090, ~1737, ~1829,
`type_args_of`) without `local_links`, so a shadowed or narrowed name would be
read wrong. J1 routes them through `Lower::local_links` (body.rs ~320), as
`root_bindings` already are (exprs.rs ~1433): the §6 row "IR links renamed to
IR local names only where `Lower::ty_of` reads a type". A link that names a
temporary is erased in the IR (`ir::build::erased::erase`, WP-F's F2c); for
that one the root is found through the argument chain (`call_pos_root`), as
for a list of positions answered by an inner call today, and where none is
found the call stays `rs-pos-list:unsupported`. So **the erasure stays**: a
borrow of a temporary needs no root, and a position into one is rooted by the
emitter's existing hoisting.

### 3.2 What it replaces

- For unslotted variables, nothing was rendered before (the interim
  refusal); §3 is new code beside [rs-host-wrap]'s.
- **Declared slots keep in-body rebinding** (rooted list fns, `rebind_callback`)
  or the handed root (iterator groups), as design §5.7 says: "today's in-body
  rebinding remains only for declared slots". The one case rebinding cannot
  render, a callback answering a projection of its element through a slotted
  `map` (`map(hurt, (p) -> p)`), renders once WP-S drops `map`'s slot and the
  call goes through §3 (§8's `map(hurt, (p) -> p)` row).
- `rs-pos-list`'s "passed to a parameter that does not take its root
  alongside" (`body.rs` ~5790) no longer fires for a list given to a
  `List<v>` or `List<Mut v>` parameter of an unslotted `v` bound to its
  elements: the list passes as it is (`&hurt`, `&mut hurt`), and the
  callbacks capture the root.

**Spec draft [rs-generic-proj].** *A type variable no slot touches, bound to
a projection, is bound on Rust to the projection's representation: a path, a
borrow, the scalar, or a view struct's type, as the arguments hold it; an
occurrence the signature writes `Mut` (or a result the caller writes through)
makes it the path; a single position at a read-only occurrence takes the path
beside positions and is otherwise passed as a borrow, and a borrow beside
positions is refused (`rs-generic-proj:two-reps`). A generic body passes it as any
`T`. Each fn value over it is rendered at the call over the representation and
resolves against the root the binding names, which it captures: a lambda with
its parameter bound as a handle into the root, any other fn value inside a
wrapper. The call's other arguments are evaluated first, in order, and the
capturing fn values built last. A callback the callee keeps cannot capture a
borrow, so such calls are refused: `rs-generic-proj:kept-callback`.*

---

## 4. Places of a `T` collapse at instantiation: the `Placed` trait

### 4.1 The problem

`fn second<T>(xs: List<T>) -> proj(xs) T?` renders as a locator answering a
path into `xs` (`Option<usize>`, [rs-loc]). At `T := proj(squad) Mut Player`
the result type collapses to `proj(squad) Mut Player`: the caller wants the
**stored** position (into `squad`), not a position into `hurt`. Today's `Proj`
cannot decide this: its `elem` needs the root the body does not have, and its
blanket `impl<E> Proj<(), E> for E` gives an owned element and a borrow the same
impl, where collapse must tell an owned element (place = a path into the
container) from a stored place (place = the element itself).

### 4.2 The trait **(rustc)**

```rust
// runtime/seq.rs
/// [rs-place] The marker for an element the container owns: its place is a path into the container.
pub struct Owned;
/// [rs-place] The marker for an element that is itself a place or a copy (a borrow `&X`, a position,
/// a Copy scalar): its place in the container collapses to the element.
pub struct Stored;

/// [rs-place] How a generic body holds a place of its `T` in one of its own parameters
/// (`proj(xs) T`), chosen at each call by the marker.
pub trait Placed<M>: Sized {
    type Place<P: Copy>: Copy;
    fn place_in<C: ?Sized, P: Path<C, Self>>(c: &C, p: P) -> Self::Place<P>;
    fn read<'b, C: ?Sized, P: Path<C, Self>>(c: &'b C, at: &'b Self::Place<P>) -> &'b Self;
    fn write<C: ?Sized, P: Path<C, Self>, R>(c: &mut C, at: Self::Place<P>, f: impl FnOnce(&mut Self) -> R) -> R;
}
impl<E> Placed<Owned> for E {
    type Place<P: Copy> = P;
    fn place_in<C: ?Sized, P: Path<C, E>>(_: &C, p: P) -> P { p }
    fn read<'b, C: ?Sized, P: Path<C, E>>(c: &'b C, at: &'b P) -> &'b E { at.resolve_ref(c) }
    fn write<C: ?Sized, P: Path<C, E>, R>(c: &mut C, at: P, f: impl FnOnce(&mut E) -> R) -> R { f(at.resolve(c)) }
}
impl<X: Copy> Placed<Stored> for X {
    type Place<P: Copy> = X;
    fn place_in<C: ?Sized, P: Path<C, X>>(c: &C, p: P) -> X { *p.resolve_ref(c) }
    fn read<'b, C: ?Sized, P: Path<C, X>>(_: &'b C, at: &'b X) -> &'b X { at }
    fn write<C: ?Sized, P: Path<C, X>, R>(_: &mut C, at: X, f: impl FnOnce(&mut X) -> R) -> R { let mut x = at; f(&mut x) }
}
```

`Path` is today's `crate::seq::Path<C, E>` ([rs-path]); the place is generic
over the path, so one trait serves a list (`usize`), a deque, and a
program's own container (a `__Proj_` enum) without a per-container trait.

**`Path` impls J4 adds** (N2). `Path` is implemented today only for `usize`
into `Vec<E>` (`runtime/seq.rs` ~184) and the generated `__Proj_` enums
(`paths.rs` ~1142). deque's `get`, `first` and `last` take `&VecDeque<T>`
(`lib/platform/std/core/deque.sv.rs:92–110`), so J4 adds `impl<E> Proj<VecDeque<E>,
E> for usize`, `ProjMut` and `Path` beside them. They are coherent with
`impl<E> Proj<(), E> for E`, since the `C`s differ. **(rustc, revision 2)**:
`dfirst::<Player, Owned>(&d)` answers `0` (`d[h].hp` is `4`), and
`dfirst::<usize, Stored>(&hd)` over a deque of positions answers the stored
position (`squad[p].hp = 7` writes `squad[2]`). (Revision 1's "a map slot"
is dropped: map's `get` is slotted, not a `Placed` fn.)

**No where-clause on a place type** (N3, verified by the reviewer with
rustc). A bound `T::Place<usize>: Placed<Stored>` in a generic body breaks
the collapse (E0277: rustc prefers the where-clause, so `<T::Place<usize> as
Placed<Stored>>::Place` no longer normalizes to `T::Place<usize>`); without
it the blanket impl normalizes. The emitter never writes such a bound, and
[rs-place] says so. Otherwise the reviewer's rustc run confirmed the shapes:
no overlap, `second::<Player, Owned>`, `second::<usize, Stored>` (the stored
position `2`), `second::<&String, Stored>`, a writing body holding a place
with `<usize, Stored>` and `<i32, Owned>`, and the collapse through
`all_places::<T::Place<usize>, Stored>(&ps)`.

**No overlap**: `Placed<Owned>` and `Placed<Stored>` are different traits to
coherence, so both blanket impls stand. A `Copy` type implements both, so the
marker cannot be inferred: **every call to a fn with a `Placed` bound spells
the marker** in its turbofish (`_` for the rest where the emitter leaves type
arguments to rustc, as walk calls do: `::<_, crate::seq::Stored>`).

**The three ways an element is held**, all **(rustc)** (placed.rs, place2.rs):

```rust
pub fn second<T: Placed<M>, M>(xs: &Vec<T>) -> Option<T::Place<usize>> {
    if xs.len() > 1 { Some(T::place_in(xs, 1usize)) } else { None }
}
let h: usize   = second::<Player, Owned>(&squad).unwrap();   // owned: a place in squad
let p: usize   = second::<usize, Stored>(&hurt).unwrap();    // a position: the stored one, in squad
let w: &String = first::<&String, Stored>(&ws).unwrap();     // a borrow: the borrow itself
let n: i32     = first::<i32, Stored>(&ns).unwrap();         // a Copy scalar: proj(ns) Int is Int
```

Inside a generic body a place is itself `Copy`, so handing places of `T` on to
another generic binds that one's variable to `T::Place<P>` with `Stored`, and
a chain collapses there too: `all_places::<T::Place<usize>, Stored>(&ps)`
answers places in the original container **(rustc)**.

A body that writes its container while it holds a place (`with_mut`-style:
`T::write(xs, at, f)` then `xs.push(…)`) compiles, because no marker's `Place`
borrows the container **(rustc)** (placemut.rs). This is why `Place<P>` has no
lifetime.

### 4.3 What the emitter does

- **Which variables take the bound**: an **unslotted** `T` (in J only
  unslotted variables get it, N5) such that the signature has a projection
  link naming a parameter whose type holds `T` as an element (`List<T>`,
  `Array<T>`, `Deque<T>`, a map's values, a struct field). std's: `heap.sv`
  `peek` (×2), `deque.sv` `get`, `first`, `last`. Slotted chains that rooted
  machinery already renders (`filter<T>(list: List<proj(?root) T>) -> Mut
  List<proj(list) proj(?root) T>`, answering `Vec<&'a T>` and copied flat by
  the caller) **keep that** in J; WP-S, which drops their slots, moves them to
  `Placed`.
- **Rendering**: `proj(p) T` in the body is `T::Place<Path>`, the path type of
  `(storage(p), T)` (`paths.rs`); a place of `T` built from `p` (a locator
  result, `p[i]`, a `for` element stored or returned) is wrapped
  `T::place_in(p, path)`; one handed to a callback over `T` is `T::read(p,
  &at)` (or `T::write`). The body has no other operation on it.
- **The marker at a call**: `Stored` when `T`'s binding is a projection (a
  borrow or a position) or a Copy scalar; `Owned` otherwise. An `Owned` place
  is a path, which the caller uses as a locator's result today (a handle, or
  materialized at a borrow use: `&c[h]`, [rs-loc]'s `materialize`, as
  `second(words)` does now). A `Stored` place is already in the caller's
  representation of the collapsed type (the stored position, the borrow, the
  scalar), so the call's result is bound as that type's value is, with no
  locator step: `ModuleEmitter::locator` must not treat such a call as one.
- **The marker when `T` is bound to the caller's own type variable** (N4):
  when the caller's variable has no `Placed` bound, the marker is `Owned`.
  That is always correct: such a body cannot answer a place of its own `T`
  (no link names it), so it only reads through the place it gets
  (**(rustc, revision 2)**: `second_then<T: Clone>` calling `second::<T,
  Owned>(xs)` then `f(&xs[p])`). When the caller's variable has the bound
  (it answers a place of its own `T` from the callee's), the caller passes
  its own marker (`second::<T, M>`, **(rustc, revision 2)**:
  `second_on::<usize, Stored>(&hurt)` answers the stored `2`). So the bound
  is not transitive: a caller takes it only by §4.3's first bullet, never
  because it calls a `Placed` fn.
- **A mixed union bound at a `Placed` fn** (N6): `second(ms)` over a
  `List<proj(xs) Str | Str>` spells `Owned` (the union is not `Copy`), and
  the place is a path into `ms`. The caller's collapsed type joins arm by
  arm into a read-only projection, so materializing it (`&ms[h]`, a
  `&Union2<&str, String>`) needs the per-arm conversion of §6 rule 2 into
  the caller's representation. It is one of J6's cases.
- **A third marker `Lent`** (place = `&'a E`, for an owned element in a
  read-only container, so a list of places is `Vec<&'a E>` as today's
  `filter(words, …)` answers) was compiled too (place1.rs, place2.rs). It is
  **not built in J**: J has no unslotted fn answering a list of places of an
  owned element. WP-S needs it when `filter`/`map` lose their slots; it is a
  second trait `PlacedRef<'a, M>` (the lifetime would otherwise make every
  place borrow its container, which breaks the writing body above:
  E0502 in placemut.rs's first version).
- **Plan deviation** (N11, for the orchestrator to record in the plan's
  status table): WP-J's bullet asks for "a marker for owned, borrowed and
  position elements". J builds two markers, folding borrowed and position
  elements into `Stored` (both are themselves places, and their place in a
  container collapses to the element), and defers `Lent` (the third shape,
  an owned element's place as a borrow) to WP-S. `Lent` is on the
  transitional list (§10).

**Spec draft [rs-place].** *A generic body holds a place of its `T` in one of
its own parameters (`proj(xs) T`) as `T::Place<P>` of the runtime trait
`Placed<M>`, `P` the path into the parameter, `M` chosen at each call: `Owned`
for an owned element (the place is the path), `Stored` for an element that is
itself a place or a copy (a borrow, a position, a Copy scalar: the place is
the element). So a place of a place collapses where the call binds `T`
(design §3.1). The call always spells `M`: `Owned` where the caller's own
variable has no `Placed` bound, the caller's own `M` where it has. The
emitter never writes a bound on a place type (`T::Place<P>: Placed<…>`),
which would stop the collapse normalizing.*

---

## 5. Roots handed to fn types and to struct fields

### 5.1 A fn-type parameter written with a signature slot

`fn count_where<T>(xs: List<proj(?l) T>, keep: (x: proj(?l) T) -> Bool)` is a
group `{?l}`. Today it renders through rebinding (`keep` rebound over `__r0_`,
checked at HEAD: `count_where::<usize, Vec<Player>, Player>(&hurt, …, &squad)`
runs). In a bundled-shape declaration (an iterator group) the fn type takes the
root: `keep: &mut dyn FnMut(&T, &__R0_) -> bool`, called `keep(x,
&*__r0_)`, the caller's closure `|p: &usize, __r: &Vec<Player>| __r[*p].hp ==
10` **(rustc)** (cb.rs). Either way the closure is handed the root per call and
captures nothing, so the caller may write the root between calls.

### 5.2 Fn-typed struct fields over a declared root

`struct Gate<T>(e) { items: List<proj(e) T>, keep: (x: proj(e) T) -> Bool }`:
the struct takes one Rust type parameter per **root group** (§1.1, applied to
the struct's declared roots: `Filtering<It, T>(i, e)` is one group, `e` lying
within `i` through `step`), each fn field taking the group's root last, and a
member fn over `Gate<T>(?e)` hands its own root to the field call
**(rustc)** (cb.rs):

```rust
pub struct Gate<T, __R0_: ?Sized> { pub items: Vec<T>, pub at: usize,
    pub keep: std::sync::Arc<dyn Fn(&T, &__R0_) -> bool + Send + Sync> }
pub fn next_gate<T: Clone, __R0_: ?Sized>(g: &mut Gate<T, __R0_>, __r0_: &__R0_) -> Option<T> { … (g.keep)(&x, &*__r0_) … }
let mut g: Gate<usize, Vec<Player>> = Gate { items: vec![0, 1, 2], at: 0,
    keep: Arc::new(|p: &usize, r: &Vec<Player>| r[*p].hp >= 9) };
while let Some(p) = next_gate(&mut g, &squad) { squad[p].hp += 1; }   // writes between steps
```

This is today's bundled struct with `__B_` renamed per group, so WP-S's
adaptors render as `Filtering<It, T, E, __R0_>`.

**The checker does not accept such a struct yet**, so J cannot run it end to
end. At HEAD (`tmp/j0/g`, now deleted):

- `fn gate<T>(items: Mut List<proj(?e) T>, keep: (x: proj(?e) T) -> Bool) ->
  Gate<T>(?e) => !items, !keep { return Gate<T>(e) { items: items, keep: keep }
  }` is refused: "expected return type `Gate<T>(?e)`, found `Gate<T>(e)`", and
  "it holds a borrow of `items` … name it as a root of the result". A body
  cannot spell a struct root as its own slot (WP-S's checker piece: "a struct
  field typed `It(l)` … and a fn-typed field whose parameter names the
  struct's root").
- `Gate<Mut Player>(squad) { items: hurt, … }` is refused by the `ref`/`proj`
  spelling defect (§9.3 item 3).

So **J builds the struct rendering (fields, type parameters, member calls)
only as far as Rust emit data can reach it, and WP-S runs it end to end** with
the adaptors (§9.3 checker defect 4; J3's acceptance). The reviewer
confirmed the emit-only path is reachable: `struct Gate<T>(e) { items:
List<proj(e) T>, at: Int, keep: (x: proj(e) T) -> Bool }` with a member
`next_gate<T>(g: Mut Gate<T>(?e))` calling `g.keep(x)` checks and emits today
(`pub struct Gate<'s_, T>`).

---

## 6. A mixed union bound to a type variable

### 6.1 What fails, at HEAD

- `map(ms, (v) -> v)` over `Mut List<proj(xs) Str | Str>` **runs on Rust at
  HEAD** (checked: prints `view a` / `own #3`). The run data
  `types/root_slots.sv#a_map_collects_mixed_values_arm_by_arm` is Kotlin-only
  only because of a stale comment, and flips in J1.
- `same(u, w)` with `fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool)` and
  `u, w: proj(xs) Str | Str` fails with E0282 at the implicit fill
  (`eq__TOpt_TOpt_(__i0_, __i1_, &mut |__a0_, __a1_| (&__a0_[..] ==
  &__a1_[..]))`). Typing the closure's parameters shows the defect underneath:
  E0308, `expected &Option<&str>, found &Union2<&str, String>`. The checker
  fills `?eq` with std's `eq<T>(a: proj(?root) T?, b: proj(?root) T?, ?eq: (T,
  T) -> Bool)` bound arm by arm (Q-G8: `T := Str`, `?root := xs | None`), and
  the emitter passes the union where that `eq` takes `Option<T>`.
- `contains(ms, u)` (std's `contains`, a container occurrence beside a
  top-level one) fails the same way, E0282 at the `?Eq<T>` fill; Kotlin
  prints `true` (revision 2). §6.2 rule 3.

### 6.2 The rendering **(rustc)** (mixed.rs)

1. **A bare `T` bound to a mixed union** (no slot) is the union's Rust type,
   `Union2<&str, String>`, as today. Its fn values are written at the call over
   the union (§3), **with their parameter types written out**
   (`body.rs` `lambda`'s `annotate` is false at a parameter position today,
   which is what leaves E0282): `|__i0_: &Union2<&str, String>, __i1_:
   &Union2<&str, String>| -> bool { … }`.
2. **A slot bound arm by arm over a mixed union** (`RootBinding.arms` is set)
   at a **top-level lent** parameter, `proj(?r) T` or `proj(?r) T?` and
   nothing else (never a lent list, never a field of a lent struct): the
   call lends each argument as a **borrow of its arm's value**, one
   representation for both arms (a projection arm is already a borrow; an
   owned arm is borrowed in place), so `T`'s Rust type is the borrowed
   element `&B`:
   ```rust
   let __a0_: Option<&str> = Some(match __i0_ { Union2::U1(s) => *s, Union2::U2(s) => &s[..] });
   eq__TOpt_TOpt_::<&str>(&__a0_, &__a1_, &mut |a: &&str, b: &&str| eq_str(a, b))
   ```
   Callbacks over `T` (the element, `T := Str` in the checker) are written over
   `&B`. This agrees with the checker's choice of `eq@std.core.string` for the
   inner `?eq`, which a `T := union` rendering would break.
3. **A slot bound arm by arm where the callee holds `T` in a container or
   takes it writable or consumed** (`add`, `remove_first`, `map` over a list
   of mixed values): `T` is the union, as the presentation pass shows it
   today (`RootBinding.arms` as the type argument), and those programs keep
   running. A fn value over that `T` is a fn value over the union, rendered
   as rule 1 says: `map(ms, (v) -> v)` (`map<T, U>(list: List<proj(?root)
   T>, f: (T) -> proj(?u) U)`) runs on Rust at HEAD as
   `map__List_Fn_::<Union2<&str, String>, Union2<&str, String>, …>` and keeps
   rendering (revision 2, B6). **The container decides for the whole
   callee**, as it does in the checker (`check.rs` `bind_arm_slots`: "an
   occurrence inside a container's type arguments … decides"): a top-level
   lent occurrence of the same variable then takes the union too, its
   argument lent as `&Union2<…>` (a union value as it is; a single arm's
   value wrapped into its arm, `&Union2::U2(label(3))`, as `add` does). So
   rule 2's borrow view applies only where **every** occurrence of the
   variable is top-level lent. `contains(ms, u)` (`contains<T>(list:
   List<proj(?root) T>, elem: proj(?root) T, ?Eq<T>)`) is this case: it
   checks and prints `true` on Kotlin, and fails rustc E0282 at HEAD
   (verified, revision 2) at its `?Eq<T>` fill, the same fill defect as
   `same(u, w)`; rule 1's typed fill parameters over the union, with rule 2
   inside the fill for std's `eq`, render it. It is one of J6's cases.
4. **Refused, `rs-mixed-arg:arms`**, only where the union representation
   cannot carry the meaning: a **writable** top-level occurrence (`proj(?r)
   Mut T`) given a single arm's value while the variable is the union (a
   write through `&mut Union2::U1(…)` would reach a temporary, not the
   place). A callback alone never triggers it. No program in the tree
   reaches it today; Kotlin runs it.

`intrinsic_call`'s `copy` of a mixed value (each arm into the result arm alike
to it) is the same per-arm conversion; the borrow view of rule 2 is its
read-only form, so both live in one helper (`ModuleEmitter::mixed_arg`).

**Spec draft [rs-mixed-arg].** *A slot bound arm by arm over a mixed union
(`proj(xs) Str | Str`) whose variable occurs only at top-level lent
parameters is passed as a borrow of each arm's value, the type variable
rendered as the borrowed element. Where the callee also holds the variable
in a container, writes or consumes it, the variable is the union for the
whole callee (a lone argument is lent as the union, a single arm wrapped
into its arm), and a writable top-level occurrence given a single arm is
refused. A fn value the call site writes over a union names its parameter
types.*

---

## 7. `rs-generic-proj:unsupported` narrowed to `rs-generic-proj:kept-callback`

Implemented as `Shared::generic_proj_kept_callback(sig, type_args, args) ->
Option<(var, Ty, Clause)>` in `generic_proj.rs`, replacing
`generic_proj_unsupported` at both call sites (`body.rs` ~5704 for fns and
intrinsics but `send`; ~2453 for effect members).

**The variables it considers**: each type parameter `v` of the callee, not an
effect variable, **no slot touching it** (`sig::slot_over` false), whose
`type_args` binding is or holds a projection or has roots
(`is_or_holds_projection` / `declares_roots`, kept as they are, `own_proj`
from the enclosing fn's slotted variables included). Clause 3 also covers
the §3 callbacks of a **top-level slot bound to positions** (§2.3's third
case), whose fn values capture the slot's root the same way.

**Signature expansion**: every struct type in the callee's parameter and
result types is expanded to its fields' types with its type arguments
substituted, recursively (a cycle guard by struct name, as
`holds_projection_in` has); fn binders (`Ty::FnName` arguments of a struct,
`Set<T>(?hash, ?eq)`), implicit parameters and group members count as fn
types; binders of a **qualifier claim** (`Sorted<T>(?cmp)`, a `Qual`'s args)
do not (review 9.3 N15).

**Refused** when, for some such `v`:

1. **A kept callback over `v`**: a fn type mentioning `v` occurs in the result
   type, in a consumed parameter (`PassMode::Moved`, `=> !p`), or in a writable
   one (`PassMode::LentMut`, `Mut`).
2. **A closure over what the call consumed**: the result type, or a writable
   parameter's type, contains any fn type, and an argument bound `v` at a
   consumed parameter (`later`, `stash`). From WP-S on, also at a lent bare
   one (Q-G1); not in J.
3. **A capture that meets another use of its root**, where *the fn values
   built at the call* are the §3 callbacks over `v` and the lambdas of the
   call with their by-name captures (IR `Capture { mutable }`), and *an
   argument reaches root `r`* when its Rust value **borrows** `r`: it is a
   place rooted at `r` (a read of `r` or a path below it), its type is a
   read-only projection or a borrowing struct with `r` among its roots, or it
   is such a fn value. **Positions do not reach their root**: they hold no
   borrow, so `each(hurt, (p) -> p.hp = 10)` renders (cb.rs). An argument
   whose *expression* reads or writes `r` but whose value is owned does not
   reach it either: it is evaluated before the fn values are built (§3.1,
   B2). The call is refused when a fn value built at the call captures `r`
   writably and another argument or fn value reaches `r`, or a fn value
   captures `r` and another argument takes `r` writably or consumes it.
   The call's **hidden roots** (§1.3: a group's `&squad` / `&mut squad`)
   are arguments here like any other: a group root passed `&mut squad`
   takes `squad` writably, so a §3 callback capturing `squad` beside it is
   refused (revision 3; it can only arise in a fn with several groups that
   take a parameter, where
   a fn type over a variable under no group is a §3 callback, §1.2).
   **What a §3 callback captures** (revision 2, N8): a **wrapper** (a fn
   passed by name, a local, an implicit fill, a computed fn value) always
   captures the binding's root, writably when its parameter over `v` is
   `Mut T`; rustc sees a capture whatever the wrapped fn does. A **directly
   rendered lambda** captures the root only when its body uses its
   parameter over `v` (each use resolves the handle in the root), writably
   when that parameter is `Mut T`; read from the lambda's IR body, beside
   its by-name `Capture`s. So a lambda that ignores its parameter, or uses
   it only through operations that need no element (`size(q)` over a `q`
   bound to a list), captures nothing and is not refused. This is still an
   over-approximation (a `Mut T` parameter only read counts as writing), and
   it is loud.

   **Reachability at HEAD** (revision 2): the first half is reachable:
   `each_with(hurt, (p) -> { p.hp = 1 }, first)` with `each_with<T, U>(xs:
   Mut List<Mut T>, f: (x: Mut T) -> None, v: U)` and `first = get(squad, 0)
   ?: unreachable!()` checks (`each_with@main<proj(squad) Player, Mut
   Player>`) and runs on Kotlin; on Rust the lambda captures `squad` `&mut`
   while `first` is lent as `&squad[0]`. The second half is **not**
   reachable by any shape tried: the checker's independence rule ("this
   argument is rooted in `squad`, which `ys` takes mutably in the same
   call") refuses `judge(hurt2, squad, (q) -> size(q) < 2)` (`x: T`
   consumed), `count_with(hurt, (q) -> q.hp < size(squad), squad)` (a lambda
   capturing `squad` by name beside `ys: Mut List<Mut Player>` given
   `squad`), and a `judge(h, squad, …)` over a handle (a projection cannot
   be consumed). The second half stays as a defensive check, so a checker
   change that let one through would be refused rather than meet rustc.

Everything else in a call binding `v` renders (§2–§4, §6). Platform fns keep
[rs-host-wrap] until WP-I. The effect-member case reads
`ir::Member.implicit_params` (new in J1, the §6 row from WP-C3's call 5).

The four acceptance cases of WP-J's bullet, made reachable (revision 2, B7;
the plan's (i), a user-written unslotted `each_mut` over `iter(squad)`,
cannot be written at HEAD, §9.3's checker defect 1):

- (i) **a writable callback beside a borrowing argument over the same root,
  through a list-based callee**: `each_with(hurt, (p) -> { p.hp = 1 },
  first)`, above. Clause 3, first half.
- (ii) **a read-only callback capturing a root another argument takes
  writably, `T` bound through a consumed argument**: unreachable at HEAD
  (the checker's independence rule, above). Not asserted in emit data; the
  orchestrator may drop it from the plan's list or keep it for when the
  checker lets one through. Clause 3, second half, stays defensive.
- (iii) **a generic body returning a closure over positions**: clause 1.
  `fn keeper<T>(xs: List<T>, f: (x: T) -> Bool) -> (y: T) -> Bool => !f {
  return f }` called `keeper(hurt, (q) -> q.hp < 2)` checks and prints
  `true` on Kotlin (verified, revision 2).
- (iv) **a kept implicit** (a stored `?to_str`): clause 1. `fn shower<T>(xs:
  List<T>, ?to_str: (x: T) -> Str) -> (x: T) -> Str => !to_str { return
  to_str }` called `shower(hurt)` (a user `to_str(p: Player)` in scope)
  checks and prints `c:2` on Kotlin (verified, revision 2).

Each is checked at the start of J5 with `salvo analyze`; a case the checker
refuses is replaced, and the replacement said in the slice's commit.

Message (`messages.rs`, beside `rs_generic_proj_unsupported` ~291, which goes):
"`{callee}`'s `{var}` is bound to `{ty}`, which reaches the caller's places,
and `{callee}` {keeps a fn value over it | may keep a closure over an argument
it consumes | is given a fn value that captures `{root}` beside another use of
it}: the Rust backend cannot render such a call yet (the Kotlin backend runs
it). `copy(…)` the value, or write a slot over `{var}` in `{callee}`'s
signature".

**The core test citing the old id** (N10):
`crates/salvo-core/tests/check/places/canbe_proj.sv:5` names
`rs-generic-proj:unsupported` in its preamble, and AGENTS.md forbids
backend-prefixed labels in core crates. J5 drops the label there rather than
renaming it: the comment points at the Rust emit data (`types/generic_proj.sv`)
instead ("the Rust backend's handling is in its emit data
`types/generic_proj.sv`"). J5's grep check is `rg -n 'rs-generic-proj'
crates/salvo-core crates/salvo-syntax` empty.

---

## 8. The other WP-J-owned items (ROADMAP §0ce, ROOTS_BUILD_PLAN.md §6)

| Item | Rendering or refusal in WP-J |
|---|---|
| §6: `RootBinding.arms` presented as the variable's type argument | Read by the Rust backend itself: §6 rule 3 (container/writable, deciding for the whole callee) or rule 2 (every occurrence top-level lent: borrow view). `shown` kept as `held_roots` (§1.4) |
| §6: `map(hurt, (p) -> p)` is `rs-pos-list:unsupported` | **Stays; the row moves to WP-S.** std's `map` is slotted, so its callback is rebound over the element (§3.2) and cannot hand back the position. When S writes `map<It, T, U>(it, f: (x: T) -> U)`, the call is §3's: `|p: &usize| *p` (cb.rs). Run data `types/root_slots.sv#a_map_collects_projections` flips in S. A J run-data case with a user-written unslotted `map` shows the rendering |
| §6: `pick` given projections, `rs-canbe-proj:answers-projection` | The natural body renders (§2.3); run data flips; the id is narrowed in J3 to a call with a fn value over `T` (`h3(a, (p) -> p)`) and retired in J5 (R3-B1). A body or lambda answering an owned value at `proj(?r) T` is the checker's `proj-type:owned-value` (WP-C4, before J3; revision 4), and a bare `T` beside a position-bound top-level slot is `rs-slot-root:element` (B4) |
| §6: a call result's `ref` container is its first lent argument's | `refs.rs` takes a call result's container from the result type's link (the root's storage), falling back to the lent argument where the type names no root; golden `ir_pick_of_two_positions_in_one_container` shows `List<Mut Player@main>` |
| §6: `rs-generic-proj:unsupported` | Narrowed, §7 |
| §6: the effect-member predicate counts implicits as values | `ir::Member.implicit_params` (core IR, J1) |
| §6: the presentation pass (three rows: opt-in shape, `fn_roots_named`, the pass itself) | Deleted (J2) |
| §6: a mixed union at a bare `T` fails rustc E0282 | §6 (`same(u, w)`, and `contains(ms, u)` found in revision 2) |
| §6: a write through a projection with several roots (`proj-handle:several-roots`), "WP-J (a "one of" position), if J builds one" | **Not built; the refusal stays** and the row goes to ROADMAP. A "one of" position needs a tag per value and a root per alternative (two hidden roots for one slot, which §1's one root per group excludes). Reads of a several-root projection are borrows on Rust and need nothing |
| §6: `TypeParam.canbe_proj` kept | Removed (J1) |
| §6: P4b's bundle kept for std's adaptors | Kept for `Mapping`, `Filtering`, `Taking`, `TakingWhile`, `Skipping`, `SkippingWhile` and the fns taking or answering them (`bundled_struct`, `names_bundled`); a group root and an adaptor's bundle are the same value, so a consumer's group closure hands it on unchanged |
| §6: representation decisions link-blind (`types::same_repr` sites; `key_display` in `paths.rs` `path_key`, `shapes`) | **All stay link-blind.** No Rust representation in J depends on which root a link names: position or borrow comes from the `proj`/`ref` qualifier and `Mut`, never from the link (no "one of" position, above). The review in J2 lists each site (IR builder `narrowed_local`, `retype_stmt` ×2, exprs ×3, `erased`, `actors`; Rust `body.rs` ×5, `paths.rs` ×7; Kotlin `mod.rs` ×4) with that one-line reason |
| §6: IR erasure drops a temporary's root | **Stays** (§3.1): a borrow of a temporary needs no root; a position into one is rooted through the argument chain |
| §6: `Ty::RootParam` named again by the presentation | Rust reads `RootParam` in fn types itself (J2); see the next row |
| §6: IR links renamed to IR locals only where `ty_of` reads | Extended to call `type_args` (J1, §3.1). Written types and declaration tables keep source spellings, which name parameters and slots only |
| ROADMAP (WP-E, ~2699): a fn value answering a view over two roots, `rs-view:unsupported` | Rendered (J7): a fn type's result `Pair<Int, Int>(RootParam 0, RootParam 1)` says each root slot looks into the argument at that index, as `ret_roots` says for a declared fn (`views.rs` ~606), and the fn value answers one `crate::seq::Root` per root slot (before J7 it carried one, `fn_ty_root_pair`), read where it is called. Run data `types/fn_type_roots.sv` flips. *As built: `fn_ty_view_result_params` and `fn_ty_root_pairs` (`views.rs`), over core's `ir::sig::fn_ty_ret_roots`* |
| ROADMAP C2 part 3: whether a read-only `proj(a) T` parameter over a list stays a position | **On Rust a parameter is a borrow** whatever it is given (Projection-Rendering.md "What the backend does today"), so Rust does not need `positions.rs` to mark it `ref`. Changing that is the `ref` spelling's question (§9.3 item 3), not J's |
| ROADMAP WP-E's call 7: `type!` of a fn type with a writable projection result never holds | The `ref` spelling (§9.3 item 3) |

---

## 9. Risks and open questions

### 9.1 Nothing here changes what Salvo means

Every rendering above is of a program the checker accepts today, and every
new refusal is a Rust-only backend id (`rs-slot-root:two-roots`, `:shared`,
`:element`, `rs-generic-proj:two-reps`, `:kept-callback`,
`rs-mixed-arg:arms`, and `rs-canbe-proj:answers-projection` narrowed) that
Kotlin runs. No WP-J slice changes the checker; the two checker fixes found
here are WP-C4 (§10), which runs beside J1/J2 and **lands before J3**
(revision 4), so J3 is built over a checker that refuses an owned value at
`proj(?r) T`. No question here goes to the user as a language call.

### 9.2 Risks

1. **The lambda over a representation** (§3.1) is the largest new emitter
   path: a lambda parameter bound as a handle (`bind_pos_elem`) inside a
   closure, its captures computed by rustc. Kinds (`Kind::Ref` vs position),
   `&&X` derefs for borrow bindings, and nested lambdas need care. A
   whole-value assignment to a parameter over a position must render as a
   rebinding of a local copy, never `*x = …` (§3.1, N7; a J5 run case).
   Mitigation: [rs-host-wrap]'s wrapper form is the fallback for any lambda
   whose body the direct form cannot render (bind the lambda over the
   element, wrap it), at the cost of not rendering a lambda answering its
   position.
2. **Golden churn in J4**: every unslotted `proj(p) T` fn gains `T:
   crate::seq::Placed<M>, M` and every call to one a marker. std's are five
   (`peek` ×2, deque `get`/`first`/`last`); user goldens with such fns churn
   too. Reviewed diff by diff.
3. **`borrows` derived from types may disagree** with `fn_lends` (§1.4): then
   it stays a field.
4. **Turbofish completeness**: a `Placed` callee must be called with its
   marker spelled, which rules out "type arguments left to rustc" for it
   (walk calls do that today): `_` placeholders keep them inferred. No bound
   is ever written on a place type (§4.2, N3).
5. **Captures and evaluation order** (§3.1, B2): the call's non-place
   arguments are hoisted in source order and the capturing fn values built
   last, so an argument expression reading or writing the root renders. An
   argument whose *value* borrows the root beside a writing capture is
   clause 3's refusal: a program the checker accepts with that shape
   (pre-WP-Q) is refused on Rust, loudly.
6. **J3's rename** touches every bundled fn in std's goldens (`__B_` →
   `__R0_`); a pure rename, reviewed as such. The group rule (§1.1) is
   today's two predicates keyed by group, and a fn with one group that takes
   a parameter keeps
   today's fn-type rule (§1.2, R2-B1), so any other golden change in J3 is a
   bug in the port, not an expected change. The one place the rules differ
   from today, a fn with several groups that take a parameter, has no golden
   (its only program,
   sequences.sv:260, is refused at the call); J3 adds a declaration-only
   case for it.
7. **The representation of a free `T`** (§2.1, B1) now depends on the
   arguments as well as the binding. A call where the candidates are
   computed wrong would turbofish a type the arguments do not have, which
   rustc catches (E0308) rather than mis-running; J5's emit data covers
   `List<T>`, `List<Mut T>`, a bare `x: T` and a fn-only occurrence.

### 9.3 Found while writing this (not WP-J's; for ROADMAP)

1. `same(u, w)`'s and `contains(ms, u)`'s E0282 is a representation mismatch
   underneath (§6.1), not only an inference failure. WP-J's (J6).
2. `map(ms, (v) -> v)` over a list of mixed values already runs on Rust
   (§6.1): stale `BACKENDS: kotlin` and comment in
   `run/types/root_slots.sv#a_map_collects_mixed_values_arm_by_arm`. WP-J's
   (J1 flips it).
3. **The `ref`/`proj` spelling refuses written types that print the same**:
   `let hurt: List<proj(squad) Mut Player> = filter(squad, (p) -> p.hp < 50)`
   is "expected `List<proj(squad) Mut Player>`, found `Mut List<proj(squad) Mut
   Player>`" (the read-only `List<proj(names) Str>` form is accepted), and
   `let h2: Mut List<proj(squad) Mut Player> = …` is "expected `Mut
   List<proj(squad) Mut Player>`, found `Mut List<proj(squad) Mut Player>`"
   (reproduced by the reviewer), and so is a struct field `items: Mut
   List<proj(e) T>` given `hurt`. The same cause as WP-A2's `type!` note and
   WP-E's call 7: a writable element is a `ref`, the written annotation a
   `proj`. It blocks writing a list of places in a struct field or a `let`
   annotation, and with checker defect 4 it blocks §5.2's end-to-end test.
   All three reproduced again in revision 3 (`tmp/j0d/sp`, deleted), with
   a struct `Hold(e) { items: Mut List<proj(e) Mut Player> }` built in `main`
   as `Hold(squad) { items: filter(squad, …) }`; `let short: List<proj(names)
   Str> = filter(names, …)` and `let xs: List<Int> = Mut List(1, 2)` check,
   so dropping the outer `Mut` in an annotation is accepted elsewhere (as
   [var-drop-assign] settles: `Mut` drops like any other qualifier) and the
   writable-element refusal is the defect. Revision 4 adds a lambda
   parameter repro (`let heal = (h: Mut List<proj(squad) Mut Player>) ->
   size(h)`, then `heal(hurt)`: "`heal` takes `Mut List<proj(squad) Mut
   Player>` here, found `Mut List<proj(squad) Mut Player>`"); a declared fn
   parameter of that type given `hurt` already checks. **Owner: the proposed WP-C4**
   (§10), a checker fix landing before J3 (revision 4): a written `proj(c) Mut X` element is
   compared with the inferred writable element as the same type, without
   retiring the `ref` spelling (that stays its own later work; J reads
   `ref` to choose position vs borrow, and retiring it inside J or C4 would
   double the risk).

#### Checker defects for ROADMAP

None is WP-J's to fix. All reproduced at HEAD `8258c565`. Owners as
revised in revision 3 (review round 2), for the orchestrator to write into
the plan and ROADMAP:

| Defect | Owner | Where it is written |
|---|---|---|
| 1. unslotted iterator consumer, "no matching overload" | **WP-S** | WP-S's entry gate names it as a precondition (S's unslotted consumers cannot check without it) |
| 2. an owned value accepted at `proj(?r) T`: a body's `copy`, a callee's (R2-B3), a fn value's owned `T` (`h2`), a lambda's answer (`h3`, R3-B1) | **WP-C4** (proposed, §10), **before J3** (revision 4) | a new ROADMAP item until C4 lands; J3's entry gate names C4 |
| 3. `__pick{N}_` internal error beside a real one | the `?:` picks/joins lowering, **not owned by this build** | a ROADMAP open-defect entry |
| 4. a body cannot spell a struct root as its own slot | **WP-S**'s checker piece (already planned) | WP-S's entry gate, beside defect 1 |
| §9.3 item 3: the `ref`/`proj` spelling refuses written types that print the same | **WP-C4**, before J3 (it rides with defect 2) | the same ROADMAP item as defect 2 until C4 lands |

1. **A user-written unslotted iterator consumer with a callback over
   non-scalar elements is "no matching overload"** (B7). `fn cw<It, T>(it: Mut
   It, keep: (T) -> Bool, ?Next<It, T>) -> Int => it: Mut, keep` called
   `cw(iter(squad), (q) -> q.hp < 5)` over `Mut List<Mut Player>` is "no
   matching overload for `cw(Mut ListIter<Mut Player>(squad), (proj Mut
   Player) -> Bool)`" (revision 2, reproduced). The reviewer found the same
   over `List<Str>`, with an annotated lambda parameter, and for `em(iter(squad),
   (q) -> { q.hp = 3 })` with `f: (x: Mut T) -> None`; over `List<Int>`, and
   callback-free (`count_all(iter(squad))`), it checks. It is free binding's
   checker side (WP-C3's area): `T` is not bound from the `?Next<It, T>`
   group before the lambda's parameter type is compared. **Owner: WP-S**,
   which rewrites every std iterator consumer to exactly this unslotted
   shape (`map<It, T, U>(it, f: (x: T) -> U)`) and cannot land without it.
   **WP-S's entry gate should name it** as a precondition: "a user-written
   unslotted `?Next` consumer with a callback over non-scalar elements
   checks (`cw(iter(squad), (q) -> q.hp < 5)`)", fixed as S's first piece
   or before S. J5 as revised does not depend on it; S then carries the
   plan's original `filter(iter(squad), …)` and `each_mut` cases (§7's (i)
   over a walk).
2. **An owned `T` returned or stored at `proj(?r) T` is accepted** (B5).
   `fn pick<T>(a: proj(?r) T, b: proj(?r) T, first: Bool) -> proj(?r) T {
   if first { return copy(a) } return copy(b) }`, then `w = pick(a, b,
   true); w.hp = 50` over a `Mut List<Mut Player>`, checks, with `w:
   proj(squad) Mut Player`: an owned copy passed off as a place in `squad`.
   It should be refused as `add` refuses an owned value into a list of
   positions. Kotlin refuses it at emit; Rust refuses it today only through
   `rs-canbe-proj:answers-projection`. R2-B3's transitive case (`helper`'s
   `return copy(x)`, reached through `pick` and `outer`) is the same defect:
   the checker refuses it at `helper`'s `return`. So is R3-B1's general form
   (§2.3): `h2`'s `return f(x)`, an owned `T` from a fn value, and `h3(a,
   (p) -> copy(p))`, a lambda answering an owned value at a slot the call
   binds to `squad` through `x`; both check and print `1` on Kotlin after
   `w.hp = 50`. LANGUAGE_SPEC.md [proj-mixed] already states the rule ("a
   owned value with no owner given to a `proj(xs) T` slot or result is
   `proj-type:owned-value`"; "a writable result answers places only").
   **Owner: the proposed WP-C4** (§10), a small checker fix that **lands
   before J3** (revision 4), so no Rust refusal is built for it; recorded as
   a ROADMAP item until it lands; no language change. WP-C and WP-G, the
   packages revision 2 named, have landed.
3. **An internal error beside the expected independence error** (N13).
   `judge(hurt2, squad, (q) -> (get(q, 0) ?: unreachable!()).hp < 2)`, with
   `judge<T>(x: T, ys: Mut List<Mut Player>, keep: (x: T) -> Bool) => !x`,
   reports "internal error: the type of `__pick1_` (proj(squad) Mut Player?)
   names the root `squad`, which its fate links do not reach" next to the
   independence error. One mistake should be one diagnostic
   [type-unknown-lenient]. The message is `proj-root-subst:uncovered`, a
   debug-build consistency check, on the `__pick{N}_` temporary the `?:`
   desugaring introduces (`salvo-syntax/src/desugar.rs` ~2051–2091). **Owner:
   the `?:` picks/joins lowering, not owned by this build**: a ROADMAP
   open-defect entry with this repro. Not urgent, the program is refused
   either way. (WP-F-late reworks the consistency check; whichever lands
   first reruns the repro.)
4. **A body cannot spell a struct root as its own slot**: `return
   Gate<T>(e) { … }` in a fn answering `Gate<T>(?e)` is "expected return
   type `Gate<T>(?e)`, found `Gate<T>(e)`" plus "it holds a borrow of
   `items` … name it as a root of the result" (§5.2; reproduced by the
   reviewer). **Owner: WP-S's checker piece** (already planned: "a struct
   field typed `It(l)` … and a fn-typed field whose parameter names the
   struct's root"); WP-S's entry gate names it beside defect 1, and §5.2's
   end-to-end case needs WP-C4's spelling fix as well.

### 9.4 Questions (for the reviewer; the orchestrator decides the plan edits)

All three were agreed in review round 1:

- **"A slot lying within another"** read as §1.1's three structural cases
  (chain, struct root over its arguments, step over a rooted variable).
  Agreed: it matches design §5.4's `?i`/`?e` split and avoids `:shared` on
  positions-held views.
- **§6 row `map(hurt, (p) -> p)` moves from WP-J to WP-S** (§8). Agreed: std's
  `map` is slotted and rebinds its callback over the element; J5's
  user-written unslotted `lmap(hurt, (p) -> p)` shows the rendering.
- **§5.2's struct fields**: built to emit data in J, run end to end in WP-S.
  Agreed; checker defect 4 and §9.3 item 3 are what WP-S needs first.

---

## 10. Slicing into green commits

Each slice: build warning-free, its acceptance tests, a reviewer pass of the
diff, one warm `cargo nextest run --no-fail-fast` green, spec/docs as listed,
COMPLETED.md entry. The plan's "one commit per package" becomes one commit
per slice here (WP-J is a lane of its own; the orchestrator approves the
split). Every Salvo program named below was checked with `salvo analyze` and
run on Kotlin at HEAD unless marked *(emit only)* or *(defensive)*.

| Slice | What | Gate | Acceptance (named in advance) | Run data flipped to both backends |
|---|---|---|---|---|
| **J1** Facts from types | `salvo_core::ir::sig` (`slot_over`, `ref_anchors`, `view_anchors`, `ret_roots`, `borrows`, `field_root_slots`); fields deleted (`borrows` kept if §1.4's check disagrees); `TypeParam.canbe_proj` gone; `ir::Member.implicit_params`; call `type_args` through `local_links`; `RootBinding.shown` renamed `held_roots` with a Salvo doc (§1.4, N1) | **Byte-identical** Rust and Kotlin goldens, `examples/*/{rust,kotlin}`, `lib/platform`; IR dump goldens may change only in `type_args` link spellings | `rg -n canbe_proj crates` empty; `rg -n '\.shown\b' crates` empty; **`sig` regression tests kept** (N12): a `salvo-core` test per `sig` fn over named std signatures (`filter`, `get`, `pick`, a view fn such as `window`, `ListIter`'s `next`) asserting the derived facts. While the fields still exist, the same tests also assert equality with them over all of std (that half goes with the fields); the Rust predicate reads `Member.implicit_params` | `types/root_slots.sv#a_map_collects_mixed_values_arm_by_arm` (runs at HEAD) |
| **J2** Presentation retired | Delete `present.rs` and its three calls; Kotlin reads links link-blind; Rust `Shared::slot_rep` (§2.2) reading `held_roots`, and reading `RootSlot`/`RootedVar`/`RootParam` where it read the unslotted types; the `same_repr`/`key_display` site review. *As built: the Rust reading is one step, `slots::read_slots` (`types::unslot` over the IR it emits), not a reading per site (208 generated files changed without it); ROADMAP §0ce WP-J2's call 1* | **Byte-identical** (as J1) | `rg present_slots_as_opt_in crates` empty; Kotlin goldens unchanged; every run-data program unchanged on both | none |
| **C4** *(not a J slice: main tree, checker only; may run beside J1/J2)* | WP-C4 (below): an owned value at `proj(…) T` or a writable result refused, lambdas included; the written writable-element annotation equal to the inferred one | WP-C4's gate (goldens byte-identical, the moved emit-data case aside) | WP-C4's acceptance (below) | WP-C4's rule-2 run data |
| **J3** Per-slot roots, top-level slots | `ir_emit/slots.rs`: slot groups and the group rule (§1.1, B3, N9); `__R{k}_`/`__r{k}_` per group for rooted and bundled fns, fns over a struct `bundled_struct` matches keeping `__B_` (§1.1 case 2, R2-B1); which fn types take a root: today's rule for one group that takes a parameter, per-group mention for several such groups (§1.2, R2-B1, R3-N1); call roots per group (§1.3); `rs-slot-root:two-roots`, `:shared`; top-level slots (§2.3): `pick`, the read-only borrow rendering beside a bare `T` (B4), `rs-slot-root:element`; no `rs-slot-root:copied` or copied-slot fixpoint (WP-C4 has refused its programs, §2.3, R3-B1); `slot_rep` choosing `proj`/`ref` and `ModuleEmitter::type_arg` rendering a `ref` type argument as its path type (§2.1, §2.2, R2-N3, moved from J5); `rs-canbe-proj:answers-projection` **narrowed** to a call whose callee answers its slot's `proj(?r) T` given a projection, with a fn value over `T` (§2.3, R3-B1), message reworded, BACKEND_SPEC.rust.md ~1603 and `run/types/root_slots.sv:114`'s comment updated; `refs.rs` result container from the link; struct root groups for user structs with fn fields (§5.2); *(from J2)* every reader J3 rewrites reads the slot types itself, and `slots::read_slots` shrinks with them (WP-J does not close with it left). *As built (two commits, J3a and J3b; ROADMAP §0ce "WP-J3's agent's calls" and "WP-J3 left"): §5.2's struct root groups and the shrinking of `read_slots` are **not built** (J3 reads slots through the kept slotted signatures), for the orchestrator to place; `rs-slot-root:two-roots` and `:shared` proved reachable (refused programs, not unit tests only); a written top-level slot needs handle arguments (`rs-slot-root:position`, new), so the run-data `pick` takes its elements with `get` and `is`* | **Entry: WP-C4 has landed** (revision 4, R3-B1). Rust goldens change by the rename only (reviewed); Kotlin byte-identical; `eq__TOpt_TOpt_` and the keyed containers' fns unchanged in `lib/platform`; `count`/`total` (`inferred_lend.sv:42`, `:53`) keep `iter`'s root and `map_to`'s `add` keeps `&mut` (`seq_surface.sv:19`), renamed only | Rust emit data: `each_mut(iter(squad), f)` (std's) emits `__r0_`; a fn over two lists of positions in two roots emits `__r0_` and `__r1_`; sequences.sv:260's two-group `two`, declared in a case of its own with no call, emits `f: &mut dyn FnMut(&mut T, &mut __R0_)`, the `I` step with `&__R0_`, the `J` step with `&__R1_`, and its existing call case stays `rs-iter-place:call`; `Gate<T, __R0_>` field and member call *(emit only, §5.2)*; `hp_take`, `hp_or` with `d: T` consumed (`=> !d`; checks and prints `9` on Kotlin), is `rs-slot-root:element`; `handles/position_lists.sv#a_pick_with_its_natural_body_is_refused_too` (l.272, read-only) becomes an `emits:` case of the borrow form (`pick::<&crate::Player>`); `h3(a, (p) -> p)` (`h3<T>(x: proj(?s) T, f: (y: proj(?s) T) -> proj(?s) T) -> proj(?s) T`), written (`w.hp = 50`) and read-only (`println(w.hp)`), each `//~ refused[rs-canbe-proj:answers-projection]`, the narrowed id (Rust refuses both at HEAD; neither may become a rustc failure); `hp_or` (a fn value over `T`, answering `Int`) is not refused by it; `two-roots`/`shared` *(defensive: unit tests of the predicate, no program reaches them)*. Run data: `hp_or(get(squad, 1), Mut Player { hp: 5 }, (p) -> p.hp)` prints `9`, and with index 7 prints `5` (B4); `zip_heal(hurt, tired, f)` over two lists of positions | `types/root_slots.sv#a_pick_with_its_natural_body_answers_its_arguments_places` (its `read` picks across two containers, read-only, so `T` is the borrow; its `write` picks within `squad` and writes `w.hp = 9`, so `T` is the position); the new `hp_or` cases |
| **J4** `Placed` | runtime `Placed`, `Owned`, `Stored` (§4.2); `Proj`/`ProjMut`/`Path` for `usize` into `VecDeque<E>` (N2); bound and rendering for unslotted `proj(p) T` (§4.3, unslotted only, N5); marker at every call, `Owned` or the caller's own `M` for a caller's variable (N4); no bound on place types (N3) | Rust goldens: bounds and markers only (reviewed); Kotlin byte-identical | runtime test in `runtime_tests.rs` (the element kinds; a deque of owned and of positions; the collapse through a nested generic; a writing body holding a place; a caller's unbounded variable passing `Owned`, a bounded one its `M`); Rust emit data: `peek(h)` over owned elements spells `Owned`; `second(ints)` over a `List<Int>` spells `Stored` and answers the value; deque `first(d)` spells its marker. Projection bindings stay refused until J5 | none (behaviour unchanged for owned calls) |
| **J5** Free binding renders | §2.1 representation from the arguments and occurrences (B1), a position at a read-only occurrence adapting (R2-B2), `rs-generic-proj:two-reps` for a borrow beside positions; §3 call-site callbacks with hoisted arguments (B2), computed place steps hoisted (R2-N4), read-only answering lambdas built in their argument (R2-N1) and parameter rebinding (N7); writable top-level slots' callbacks (§2.3's third case); `rs-pos-list` relaxed for unslotted `List<v>`/`List<Mut v>`; §7 `kept-callback` replaces `unsupported`, captures per N8; `rs-canbe-proj:answers-projection` retired (R3-B1: `h3`'s callbacks render here); `canbe_proj.sv:5`'s backend label dropped (N10). *As built (two commits, J5a and J5b; ROADMAP §0ce "WP-J5a's/J5b's agent's calls"): clauses 1 and 2 read every variable no slot touches, held or bare; what has no rendering is `rs-generic-proj:shape` or `:host`; read-only `first_of` renders as the borrow (`first_of::<&str>`)* | Kotlin byte-identical; Rust goldens unchanged except where a refusal became code | `rg -n 'rs-generic-proj' crates/salvo-core crates/salvo-syntax` empty; `rg -n 'answers-projection' crates BACKEND_SPEC.rust.md` empty, J3's two `h3` cases moved to run data. Rust emit data `types/generic_proj.sv` rewritten: `count_owned::<usize>(&long)`, `first_of::<usize>`, `sum_rootless::<ListIter<'_, i32>>`, `keep(ws)`, `total(words)`, `pass_on` (each now `emits:`); `bump::<usize>` for a `List<Mut T>` callee; `two::<usize>(&hurt, &h, …)` for a handle beside positions (R2-B2); `two-reps` for §2.1 rule 3's `inner2` (writable, no conversion) and `inner` (read-only, conversion not built), each a declaration-only program that checks; `kept-callback` for §7's (i) `each_with(hurt, (p) -> { p.hp = 1 }, first)`, (iii) `keeper(hurt, (q) -> q.hp < 2)`, (iv) `shower(hurt)`; (ii) *(defensive, unreachable at HEAD)*. Run data: `keep_if(hurt, (q) -> q.hp < 2)` (prints `1`); `bump(hurt, (x) -> { x.hp = x.hp + 100 })` (prints `101 9 102`, B1); `each(hurt, (p) -> { p.hp = 10 }, size(squad))` (prints `3`) and `keep_n(hurt2, (q) -> q.hp < 2, grow(squad))` (prints `4`) (B2); a lambda assigning its whole parameter leaves `hurt` unchanged (N7); `keep_if(hurt, below(2))`, a computed callback (prints `1`); `show_all(hurt, label)`, a named fn (prints `a:1c:2`); a user list-based `lmap(hurt, (p) -> p)` and `lmap(hurt, (p) -> p.name)` (print `2`, `2`); `two(hurt, h, (p) -> p.hp)` with `h = get(squad, 1) ?: unreachable!()` (prints `12`, R2-B2); `set_hp(h, (x) -> { x.hp = 66 })` with `set_hp<T>(a: proj(?r) Mut T, f: (x: Mut T) -> None)` (prints `66`; fails rustc at HEAD with no refusal, R2-N2); `h3(a, (p) -> p)` then `w.hp = 50` (prints `50`) and its read-only form `a = get(squad, 1) ?: unreachable!()`, `w = h3(a, (p) -> p)`, `println(w.hp)` (prints `2`), both checked and run on Kotlin at HEAD (R3-B1; **(rustc, revision 4)** `h3::<usize>(&a, &mut |p: &usize| -> usize { *p })` and `h3::<&Player>(&&squad[1], &mut |p: &&Player| -> &Player { *p })`) | `types/free_binding.sv` (`count_owned(hurt)`, `sum_rootless(iter(xs))`, `second(hurt)` then a write); the new cases |
| **J6** Mixed unions | §6 rules 1–4; typed parameters on fn values over a union; the container deciding for the whole callee; `rs-mixed-arg:arms` (writable top-level occurrence only, B6) | Rust goldens unchanged but for the mixed cases | run data: `same(u, w)` with `u, w: proj(xs) Str | Str` (prints `true` on both); `contains(ms, u)` (prints `true`); `show(u)` through `?to_str`; `second(ms)` over a `List<proj(xs) Str | Str>`, `Owned`, materialized per arm (N6); `map(ms, (v) -> v)` still runs (B6); Rust emit data: the borrow view `Some(match … )`, `rs-mixed-arg:arms` *(defensive)*. *As built (ROADMAP §0ce "WP-J6's agent's calls"): the arms read off the arguments where the binding records none or a fill has none; rule 1's written parameter types not needed; `second(ms)` already rendered; Kotlin compares the union's wrappers, so the view-against-owned cases run on Rust only ("WP-J6 left")* | `types/mixed_unions.sv` |
| **J7** Fn values answering views over two roots | §8's `RootParam` row: a `Root` per root slot in a fn value's answer; `rs-view:unsupported` for fn values narrowed | Rust goldens unchanged | Rust emit data `handles/views.sv#a_view_over_two_roots_answered_by_a_fn_value_is_refused` becomes an `emits:` case. *As built: renamed `…_looks_into_each_argument`, beside `…_carries_a_path_per_root` and `…_over_a_view_is_refused`; ROADMAP §0ce WP-J7's calls* | `types/fn_type_roots.sv#a_fn_value_answering_a_view_over_two_roots` |
| **J8** Docs | BACKEND_SPEC.rust.md: [rs-slot-root] (replaces [rs-root-bundle] for fns; the adaptor bundle a transitional paragraph; top-level slots), [rs-place], [rs-mixed-arg], [rs-generic-proj], [rs-canbe-proj] re-stated over slots; docs/compiler/Projection-Rendering.md "What the backend does today" (bundle paragraph → per-slot roots; generics over projections; `Placed`); Projections.md "What the backends do" (the bundle text, ~2470–2480) and "Iterating generically" (~2198–2257); ROADMAP/§6 rows; ROADMAP entries for §9.3's checker defects | — | `salvo docs` and `salvo analyze` in `lib/` clean | — |

J8's doc edits may instead ride with each slice (AGENTS.md wants a feature's
docs in its commit); listed apart here only so none is forgotten.

**Dependencies**: J1 → J2 → J3 → J4 → J5 → J6; J7 needs only J2. **WP-C4 →
J3** (revision 4, R3-B1): C4 is checker-only and J1/J2 backend-only, so C4
runs beside them on the main tree, and J3's entry gate requires it landed
(the lane rebases onto it before J3). J5 needs J4 (`second(hurt)` in
`free_binding.sv` collapses) and J3 (§2.3's top-level rule, which J5
extends to writable slots with callbacks). The lane rebases
onto main between slices, per the plan's §4.

**Transitional items J adds** (for the plan's transitional list): the
bundle `__B_` for fns over a struct `bundled_struct` matches (removed by S);
`rs-slot-root:two-roots`/`:shared` (defensive) and `:element` and
`rs-generic-proj:two-reps` (open, no remover yet; two-reps' read-only shape
has a known conversion, §2.1 rule 3); `rs-canbe-proj:answers-projection`
narrowed to a call with a fn value over the slot's `T` (`h3(a, (p) -> p)`;
narrowed by J3, removed by J5, R3-B1); `kept-callback` (removed by Q); the `Lent` marker not built (S builds it
with `filter`/`map` unslotted, N11); §5.2 not run end to end (S); the
writable top-level slot with a callback over `T` failing rustc between J3
and J5 (`set_hp`, as at HEAD; removed by J5).

**Open defect for ROADMAP until J5** (R2-N2): `set_hp(h, (x) -> { x.hp =
66 })` over `fn set_hp<T>(a: proj(?r) Mut T, f: (x: Mut T) -> None)` checks
and prints `66` on Kotlin, and at HEAD emits `set_hp::<&crate::Player>(&mut
squad[__h1__], &mut |mut x| …)`, which fails rustc (E0308, "expected `&mut
&Player`") with no Rust refusal. J5's run data carries it; its ROADMAP entry
goes when J5 lands.

**Plan deviations** for the status table: the marker set (`Owned`, `Stored`;
`Lent` deferred to S, §4.3, N11); the `map(hurt, (p) -> p)` row moved to S
(§8); the plan's J5 case `filter(iter(squad), …)` with an unslotted user
`filter` and its `kept-callback` case (i) over `iter(squad)` replaced by the
list forms above (B7); case (ii) not asserted (unreachable at HEAD, §7);
the `ty` change for a `ref` type argument moved from J5 to J3 (R2-N3); a new
package WP-C4 (below), landing before J3 (revision 4), which J3's entry
gate names; WP-S's entry gate naming checker defects 1 and 4; no
`rs-slot-root:copied` (revision 3's R2-B3 plan, withdrawn).

### WP-C4 — checker fixes before J3 (proposed, revision 3; placed before J3, revision 4)

Two checker defects found here, neither WP-J's, both small: a package of
their own on the main tree. C4 changes checker code only and J1/J2 touch
only the Rust backend, so **C4 runs beside J1 and J2 and must land before
J3**, whose entry gate names it (revision 4, the orchestrator's call on
R3-B1). No language change: each makes the checker apply a rule
LANGUAGE_SPEC.md already states.

1. **An owned value [proj-mixed] gives no owner is not a place** (checker defect 2, with R2-B3's
   transitive case and R3-B1's general form). Any owned value with no owner
   answered or stored where the type says `proj(…) T` (a fn's result, a
   `proj` slot such as a list of positions' element), or at a writable
   result (`-> proj(c) Mut X`, which answers places only), is
   `proj-type:owned-value`, **lambdas included**, as [proj-mixed] states.
   [proj-mixed]'s free values stay free: `None`, a literal in a read-only
   result, and an owned arm of a result union.
   - **In a body**: `return copy(a)`, and `return f(x)` where `f` answers
     a bare owned `T`, at `-> proj(?s) T`, are refused at the `return`.
   - **A lambda's answer at a fn type's `proj(?s) T` result** is refused
     when **the call binds `?s` to a root through another occurrence**
     (`h3`'s `x`): [proj-root-slot]'s join binds `?s := squad`, and the
     owned answer then has no owner in that result ([proj-mixed],
     [proj-readonly-return]); the check is tagged with those labels. The
     refusal sits at the answer, so `println(h3(a, (p) -> copy(p)).hp)` is
     refused in its statement. A captured or named owned value answered
     there (`h3(a, (p) -> d)`) is refused the same way.
     Where the answer is what binds the slot, it stays free: std's `map`
     takes `f: (T) -> proj(?u) U`, and `map(names, (n) -> "${n}!")` binds
     `?u := None` and must keep checking.
   - Where to start (not diagnosed): `Checker::check_derived_return_value`
     (check.rs ~16989, the `[proj-readonly-return] [proj-mixed]` owned-value
     branch ~17049–17075) and `owned_needs_owner` (~18162, which only
     considers a read-only slot) let these through for a slotted `proj(?s)
     T`; the lambda case is wherever a lambda's answer is compared with
     its fn type's result at a call.
   - Acceptance (check data, `crates/salvo-core/tests/check/places/`,
     annotated `//~ error[…]` where each is refused):
     - **refused**: the emit-data `pick` with `return copy(a)` /
       `return copy(b)` (moved here from Rust emit data
       `handles/position_lists.sv:250`, which no longer checks);
       `helper<T>(x: proj(?s) T) -> proj(?s) T { return copy(x) }` refused
       in `helper`, with `pick` and `outer` calling it raising nothing of
       their own; `h2<T>(x: proj(?s) T, f: (y: T) -> T) -> proj(?s) T {
       return f(x) }` refused at `return f(x)`; `h3<T>(x: proj(?s) T, f: (y:
       proj(?s) T) -> proj(?s) T) -> proj(?s) T { return f(x) }` called
       `h3(a, (p) -> copy(p))` with `a = get(squad, 0) ?: unreachable!()`,
       refused at the lambda's `copy(p)`, with and without a later `w.hp =
       50`, and in-statement (`println(h3(a, (p) -> copy(p)).hp)`);
       `h3(a, (p) -> d)` with a captured owned `d` (written and read-only),
       refused at the lambda's `d`; `fn h5<T>(x: proj(?s) T, d: T) ->
       proj(?s) T => !d { return d }`, refused at `return d`.
     - **still checks**: `h3(a, (p) -> p)` (written and read-only); a body
       returning its parameter itself (`return a`) and `pick`'s natural
       body; `copy<T>(value: proj(?root) T) -> T`; `map(names, (n) ->
       "${n}!")`; every std fn (`salvo analyze` in `lib/` clean).
   - A heuristic scan (one-line generic signatures answering `proj(?x) T`,
     every `.sv` under `lib/`, `crates/`, `examples/`) finds 14 such fns,
     none returning a fn value's owned result; the gate below is what
     proves no green program changes.
2. **A written writable-element annotation equals the inferred type**
   (§9.3 item 3). A written `proj(c) Mut X` element and the inferred
   writable element compare as the same type, in a `let` annotation, a
   **lambda parameter** and a struct field, without retiring the `ref`
   spelling.
   - Acceptance (check data, then run data on both backends): `let h2: Mut
     List<proj(squad) Mut Player> = filter(squad, …)`, `let hurt:
     List<proj(squad) Mut Player> = filter(squad, …)` (as the read-only
     `List<proj(names) Str>` form is accepted today), `Hold(squad) {
     items: filter(squad, …) }` for `struct Hold(e) { items: Mut
     List<proj(e) Mut Player> }`, and (revision 4, R3-N2) `let heal = (h:
     Mut List<proj(squad) Mut Player>) -> size(h)` then `heal(hurt)` with
     `hurt = filter(squad, (p) -> p.hp < 50)` (at HEAD
     `call-resolve:fn-value-arg-mismatch`, "takes `Mut List<proj(squad) Mut
     Player>` here, found `Mut List<proj(squad) Mut Player>`") check and
     print the same on both backends; a check-data test that no diagnostic
     prints the same type on both sides for these four. A declared fn
     parameter, `fn count(squad: List<Mut Player>, hurt: Mut
     List<proj(squad) Mut Player>) -> Int` given `hurt`, already checks at
     HEAD and stays in the data as accepted.
   - **Stop and ask the user if the fix changes which annotations are
     accepted beyond the writable-element comparison.**
   - WP-A2's `type!` note and WP-E's call 7 (a fn type with a writable
     projection result) are rechecked; they are fixed if they share the
     cause, and stay on ROADMAP otherwise.

Gate: Rust and Kotlin goldens, `examples/` and `lib/platform`
byte-identical (C4 changes which programs check, not what an accepted
program emits), the moved emit-data case aside; Rust emit data
`position_lists.sv:272` (the natural-bodied `pick`) still
`refused[rs-canbe-proj:answers-projection]` (J3 flips it); one warm `cargo
nextest run --no-fail-fast` green; LANGUAGE_SPEC.md's [proj-mixed] tagged
at the new checks, its text naming the lambda case, and COMPLETED.md
updated. Until C4 lands, both rules are one ROADMAP item naming C4 as
owner.

---

## Summary

- **Per-slot roots**: slots group where one lies within another (chain,
  struct root over its arguments, step over a rooted variable), computed in
  the Rust backend. A group takes a hidden `__r{k}_: &__R{k}_` only when
  values under it reach the body held (rebindable list elements, iterator
  emissions, a struct's fn field, concrete positions), with today's
  predicates carried over, so std's parameters are unchanged. Which fn
  types take a root: today's rule for a fn with one group that takes a
  parameter (every std fn), per-group mention for several such groups.
  Rooted list fns keep their rebinding,
  iterator fns keep the bundle's handed-root shape renamed per group, and
  fns over a struct `bundled_struct` matches keep `__B_` until WP-S.
  `TypeParam.canbe_proj`, `borrows`, `ref_anchors`, `view_anchors`,
  `ret_roots` and `Field.root_slots` are read off the IR's types and the
  fields go (`borrows` only if the check agrees); `RootBinding.shown` stays
  as `held_roots`.
- **Top-level slots** take no root: `T` is the borrow when every occurrence
  is read-only (a bare `T` beside it passed as that borrow), the position
  when one is writable; a bare `T` beside a position, or consumed or kept,
  is `rs-slot-root:element`. An owned value answered at such a slot (a
  body's `copy`, a fn value's owned `T`, a lambda's owned answer) is the
  checker's `proj-type:owned-value`, from WP-C4, which lands before J3, so
  the Rust backend builds no refusal for it. A call answering the slot's
  `proj(?r) T` with a fn value over `T` (`h3(a, (p) -> p)`) stays
  `rs-canbe-proj:answers-projection` from J3 until J5 renders it.
- **Unslotted `T` bound to a projection** is the representation the
  arguments hold, a writable occurrence forcing the position; a single
  position at a read-only occurrence adapts (the path beside positions, a
  borrow otherwise); a borrow beside positions is
  `rs-generic-proj:two-reps`. The generic body is unchanged.
- **Call-site callbacks**: lambdas rendered over the representation with
  their parameter a handle into the captured root, other fn values wrapped;
  the call's other arguments are evaluated first, in order, and capturing
  closures built last.
- **`Placed<M>`** (markers `Owned`, `Stored`) makes `proj(xs) T` collapse at
  instantiation, now with deque paths and the caller-variable marker rule.
  `Lent` waits for WP-S (a recorded plan deviation).
- **Mixed unions**: a bare `T` is the union with typed fill closures; a slot
  bound arm by arm whose variable occurs only at top-level lent parameters
  is passed as a borrow of each arm; a container occurrence makes it the
  union for the whole callee, so `map(ms, (v) -> v)` keeps rendering.
- **`kept-callback`**: §7's three clauses, "reaches" meaning "borrows on
  Rust", lambda captures read from the body.
- **Slicing**: J1 facts from types, J2 presentation retired (both
  byte-identical), J3 per-slot roots and top-level slots, J4 `Placed`, J5
  free binding, J6 mixed unions, J7 fn values answering two-root views, J8
  docs. WP-C4 (checker: an owned value at `proj(…) T` or a writable result,
  lambdas included; the writable-element spelling) runs on the main tree
  beside J1/J2 and lands before J3, whose entry gate names it.

## Questions for the user

None that change what Salvo means. Checker defect 2 (§9.3) refuses a
program the checker accepts today, but under an existing rule (an owned
value is not a place), so it is a defect fix, not a language call; so is
WP-C4's spelling fix, which makes a written writable-element annotation
behave as the read-only one already does. WP-C4's agent stops and asks the
user if its spelling fix changes which annotations are accepted beyond the
writable-element comparison (WP-C4 rule 2).

For the orchestrator (plan edits; 1–3 agreed by the reviewer in round 1, 4 from round 2, 5 decided after round 3):

1. §6's `map(hurt, (p) -> p)` row moves from WP-J to WP-S (§8).
2. §5.2's fn-typed struct fields over declared roots are built to emit data in
   WP-J and run end to end in WP-S.
3. The plan deviations listed in §10 (marker set; replaced J5 cases).
4. Owners (§9.3's table): defects 1 and 4 to WP-S, named in its entry
   gate; defect 2 and the `ref`/`proj` spelling to the new WP-C4 (§10),
   before J3; defect 3 to a ROADMAP open-defect entry under the `?:`
   picks/joins lowering, outside this build.
5. **Decided** (revision 4, R3-B1 option (a)): WP-C4 runs on the main tree
   beside J1/J2 and lands before J3; J3's entry gate names it, and the lane
   rebases onto it before J3. J3 builds no `rs-slot-root:copied`; it keeps
   `rs-canbe-proj:answers-projection` narrowed until J5 (transitional
   list).
