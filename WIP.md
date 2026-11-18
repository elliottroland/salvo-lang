# WIP — the 2026-11-17 projections follow-up batch (working doc, resumable)

A live progress log for an unattended run. Read this first after any context
clearing, then AGENTS.md. Update the status table and the current step after
every sub-step. Retire this file as the run's last commit (see "Finishing").

## Status

| # | piece | status | commit |
|---|---|---|---|
| Q1a | `fns Get`; `Disjoint`'s compiler tests only (scalar and test-less types refused); `split_at(Int)` clamps; struct slots by fns group; a leading `.` always continues | done | `7f51c2c1`, `de63f8d1`, `4cd1293f` |
| Q1b | The semantic basis: owned values in read-only projection slots (locals, picks = defect 9b, lists, fields, arms; not linear), §0ca's owned arms; Rust's hoisted owner and `Slot` | done (Rust `Slot` moved to Q3b) | `d5e4f8c0`, `35d788f9` |
| Q2 | Checker leftovers: writable view field reads are places; the whole chain of views; an `if`-joined read-only result; roots on fn types; a written root on a parameter's struct is an anchor; parameters independent unless anchored (the call rule, its three defects, read-only anchors) | done | `55209f22`, `df4294f5`, `b860e169` |
| Q3a | `T canbe proj` (checker: body and call rules), std sweep, the platform rule, `get` over a list of positions in Salvo; **plus Q4's small fixes** | done | `ed417fd3` |
| Q3b-1 | Rust one-shape emission for `canbe proj` (hidden root, `Proj` with trivial impls); lists of positions passed to fns (`names(hurt)`, `heal_all(hurt)`) and `enumerate(hurt)`; one `filter` (Salvo-written; the `List<Mut T>` overload and `filter_positions` go; `filter` over a list of places); Q3a's leftovers (the call rule counts view structs; an `x: Mut T` callback test; agent's call 2's writable instantiation) | done (4(b), 4(c), `enumerate` left: §0ce) | `0a9aa292` |
| Q3b-2 | Rust `Slot` for lists/fields/arms holding a computed owned value (`rs-proj-slot:unsupported`); a computed owned value returned as a read-only result (`rs-proj-owner:unsupported`) | done (union/optional arms and untracked lists left: §0ce) | `ed9ed35e` |
| Q3b-3 | Rust views: a view of a view; a view in a struct, list or optional; a fn value or fn type taking/answering a view (incl. a borrowing struct over two parameters); views over several parameters or roots of two types; a view over a field of its root; a view parameter anchored by its struct root (`w: Window<T>(d)`); two views of one root at one call; **plus Q3b-1's `enumerate(hurt)`/`contains(hurt, p)` (`rs-canbe-proj:unsupported`) and Q3b-2's union/optional arm `Slot`** | done for cases 1–3 (4–8 → Q3b-4) | `34421931` |
| Q4 | Small fixes: hover shows struct roots; a view sent to an actor refused with an id; `Split` destructured in a `for` head; `//~ type[...]` spells positions | done in Q3a | (this commit) |
| Q3b-4 | Rust: Q3b-3's cases 4–8: fn values/types over views; several roots or roots of two types, a view over a field of its root; two views of one root at one call; `enumerate`/`contains` over a list of positions; an owned value in a union/optional projection arm; plus a pick with a default out of a list of views, a list of views held in a non-view struct | done for cases 1, 4, 6 (2, 3, 5 → Q3b-5) | `acb89702` |
| Q3b-5 | Rust: Q3b-4's cases 2 (several roots, roots of two types, a view over a field of its root), 3 (two views of one root written at one call), 5 (an owned value in a union/optional projection arm); plus the rustc-refused programs Q3b-4 found (an index assignment whose index reads the same container, E0502; a scalar pick stored in a generic `proj T` field and returned, E0515): fix or refuse | done for items 1, 4 (2 → Q3b-6; 3 needs core design, for the user) | `cbb765b6` |
| Q3b-6 | Rust: views over several root slots, roots of two types, or a field of their root (Q3b-5's item 2, plan in ROADMAP §0ce) | done (narrow refusals left, listed in Projections.md and §0ce) | `f6876112` |
| Q5 | Per-position poisoning (nested roots, struct roots per field); plus Q3b-6's checker defect (a parameter anchored by two struct roots, `p: Pair<Int, Int>(xs, ys)`, refused at the call) | done (Rust refuses what only the precision accepts: a lifetime per root is §0ce "Q5 left") | (this commit) |
| F | Fresh nextest, `modules/aws/check.sh`, demo probe, retire WIP.md | not started | |

**Current step:** Q5 committed. Next: F (fresh nextest, `modules/aws/check.sh`, demo probe, retire WIP.md). Rust's remaining narrow refusals (Q3b-6's list, Q5's per-root lifetimes, Projections.md's backends section) are left for the user's next batch.

**Context:** the user approved the whole design and `docs/language/Projections.md`
on 2026-11-17 ("this all looks good"), including the three readings (a
`platform handler` may implement a locator member whose root has a
concrete type; a `HashMap<K, V>(?Hashed<K>)` is used as `HashMap<K,
V>(?hash, ?eq)`; `get(hurt, i)` is a Salvo-written std overload), and
started the unattended run at HEAD `e161c3cf`. Projections.md is the
batch's acceptance text (committed with Q1a; later pieces keep it
accurate). Other pages are each piece's to update.

**Resume steps** (after a context clear, or when a sub-agent dies mid-task):
1. `git log --oneline -15`, `git status --short`. `demo/demo.sv`, `.vscode/`,
   `SLICES.md`, `DATA_STACKS.md`, `tmp-clean.log` are the user's: never
   stage, revert or edit.
2. Find the first piece not `done`. Uncommitted edits besides the user's
   files and this file/ROADMAP.md mean an interrupted sub-agent: re-delegate
   with a RESUME NOTICE listing the modified files (review, keep/finish/
   fix/drop, report). A sub-agent that stops with work *staged*: run the
   warm suite yourself, fix small failures, commit.
3. `df -h .`: under ~10 GiB free, empty `tmp/` (keep `tmp/timelog.txt`),
   `git worktree prune`, `rm -r target/base` if present.

## Standing rules for this run

The 2026-11-14 and 2026-11-15/17 runs' rules, unchanged:
- Delegate each piece to `gpu-coder` with a self-contained prompt (AGENTS.md,
  the decisions verbatim, files and rules to read, tests to add), and tell it
  to **commit each part as soon as it is green**.
- Explicit-path commits, short imperative messages, a warm `cargo nextest
  run --no-fail-fast` before each; fix every failure before re-running.
  Include this file, updated, in each commit (and ROADMAP.md's answers block
  with Q1's).
- After every commit empty `tmp/` except `tmp/timelog.txt`, prune
  worktrees, delete `target/base`.
- After any runtime or emitter change, regenerate `modules/aws` and run
  `modules/aws/check.sh` (the suite does not cover it).
- Language calls not settled below go to ROADMAP as DECISIONs, or "agent's
  call, to confirm" when blocking. Never push. Flag suite times over ~100s.

### Speed rules (user asked 2026-11-17, "should we batch more?")
Measured over Q1a–Q2 (254 min): reading 23%, suite 18%, sweeps/debug 14%,
targeted tests 10%, builds 9%, examples 7%, code edits ~13%. From Q3a on:
- **One commit per piece** (AGENTS.md's rule: a piece, not a step), so one
  warm nextest per piece, after the last part; targeted tests between.
- **One meaning sweep per piece, scoped**: only the programs the change can
  affect (grep for the construct), and only for checker changes that can
  refuse or retype existing programs. No sweep for Rust emission work: run
  data already compares every program's output on both backends.
- **Regenerate examples, platform glue and `modules/aws` once**, at the end
  of the piece, then `modules/aws/check.sh` once.
- **Prompts carry a code map** of the sites earlier pieces touched, so a
  sub-agent reads less; sub-agents report the sites they touched for the
  next prompt.
- Q4 merged into Q3a.

**Code map** (Q3a added: `check_proj_instantiation`, `ty_is_or_holds_projection`, `own_proj_generics` / `FnSig.proj_generics`, `check_platform_proj_roots`, `writable_proj_roots`, `check_platform_boundary`, `check_platform_handler`, `finish_member_call`, `type_annotation_verdicts`; `positions.rs` `lower_fn`, `lower_annotation`; `parser.rs` `parse_generics_all`; Rust `decls.rs` `decl`, `body.rs` `call`, `paths.rs` `locator`; `lsp.rs` `hover_at`, `struct_has_roots`. From the reports so far; `crates/salvo-core/src/check.rs`
unless noted): `check_independent_args`, `apply_call_contract`,
`select_overload` (unify loop), `param_anchors`, `fate_mutation_kind`,
`record_mutation`, `check_derived_return_value`, `check_elem_disjoint`,
`join_union` / `fold_owned_into_proj`, `note_stored`, `locates_in`,
`check_fn_body` (anchored links), `FateLink.views`; `ConvertStep::Held` /
`ExprKind::Held`; `crates/salvo-syntax/src/positions.rs` (positions,
`mark_held_positions`), `parser.rs` (`struct_root_names`,
`nested_proj_roots`); IR `crates/salvo-core/src/ir/{nodes,flow}.rs`,
`ir/build/decls.rs` (`FnDecl::view_anchors`, `ref_anchors`); Rust
`crates/salvo-backend-rust/src/ir_emit/{views,paths,body,decls,mod}.rs`
(`proj_impls`, `search_loop`, `bind_element`, `pos_list_let`,
`is_pos_list`), runtime `crates/salvo-backend-rust/runtime/seq.rs`
(`Proj`), `salvo_split_ranges`; Kotlin `salvo.salvoApart`; std
`lib/std/core/{list,seq,array,ref,map,deque}.sv`. From Q3a:
`check_proj_instantiation`, `ty_is_or_holds_projection`,
`own_proj_generics` / `FnSig.proj_generics`, `check_platform_proj_roots`
and the free `writable_proj_roots` (called from `check_platform_boundary`
and `check_platform_handler`), `finish_member_call` (host-served members),
`type_annotation_verdicts`; `positions.rs` (`lower_fn`: held positions in
parameters; `lower_annotation`, `Locals::visit_expr` for `type!`);
`parser.rs` `parse_generics_all` (repeated `canbe`); Rust
`ir_emit/decls.rs` `decl` (std fns over a list of positions emit no body),
`ir_emit/body.rs` `call` (`size(hurt)`), `ir_emit/paths.rs` `locator`
(`get(hurt, i)`); LSP `lsp.rs` `hover_at` / `struct_has_roots`; std
`list.sv`'s `get`/`size` over `List<proj Mut T>`.

## The pieces, with the user's decisions (2026-11-17)

ROADMAP §0cd's first block ("The user's answers of 2026-11-17") is the
authoritative text; summarized here.

### Q1 — the answers
- `fns Locator` → `fns Get<C, L, T> { fn get(c: C, l: L) -> proj(c) T? }`.
- **`Disjoint`'s tests are only the compiler's specific overloads**: remove
  std's generic `disjoint<T>(a: T, b: T)`; two intrinsics: element identity
  over *writable element projections of non-scalar types*, range
  non-overlap over arrays. Anything else (a view type) declares its own
  `disjoint`, found by the qualifier's `?disjoint`; a test with no fitting
  overload is an error (P5c-2a's "kept but spares nothing" goes; a scalar
  `Disjoint` is refused, §0by agreed). §0by option (a) agreed.
- `split_at(xs: Mut Array<T>, at: Int)`: no `Idx`; out-of-range `at` clamps,
  one half empty.
- A struct's fn slots may be declared by a fns group: `struct HashMap<K,
  V>(?Hashed<K>)`.
  The use form stays the members' names (`HashMap<K, V>(?hash, ?eq)`, as
  `Map` is written today); Projections.md writes it that way.
- §0ca (a): in a result union only projection arms must be derived.
- Defect 9b (ROADMAP item 9b): the join of `proj X` and `X` is `proj X`;
  on Rust a computed owned default must outlive the binding.
- **A leading `.` always continues an expression** (inside a scope or not):
  remove [expr-scope]'s indentation rule (`Parser::column_of` use); update
  [expr-scope], [expr-wrap], Control-Flow.md's scope section, the
  `scopes` print fixture and corpus; consider a note on a failing
  continuation `.name` inside a scope naming the remedy (write the subject).

### Q2 — checker leftovers (§0cd)
- A field read of a writable view field (`sort(s.left)`, `w.deque`) is a
  place (a field step off a place, [place]); a write through it is a
  mutation of the view's root.
- A position records its whole chain of views, so a `Disjoint` about a
  sub-view is seen.
- A read-only projection result answered by an `if` expression is a borrow
  of both roots (accepted).
- Roots on fn types become their lends, as for fns.
- A written root on a parameter's struct (`w: Window<T>(d)`, `d` another
  parameter) is an anchor, as `a: proj(d) Mut T` is ([proj-anchor]).
- **Parameters are independent unless anchored** (user, 2026-11-17): in a
  signature, a parameter with no root is independent of the others, and the
  caller guarantees it. The call rule to build: an argument rooted in `r`
  is refused when another, unanchored parameter of the same call receives
  `r` mutably or consumes it (a lambda capturing `r` mutably counts).
  Read-only aliasing (both parameters only read) stays legal. Three defects
  found probing it (2026-11-17), all to fix here:
  - `fn f2(list: Mut List<Str>, t: Str)` called `f2(ws, get(ws, 0) ?:
    unreachable!())` is accepted; rustc refuses it (E0502) and Kotlin prints
    the removed element (an expired projection read).
  - The generic `fn f<T>(list: Mut List<T>, t: T, ?to_str)` refuses `f(ws,
    get(ws, 0)…)` by accident (`T` bound from `t`'s projection, making
    `list` a `Mut List<proj Str>`; the message is about something else), and
    the same wrongly refuses `f(ys, get(xs, 0)…)` over two lists.
  - The read-only anchor `t: proj(list) Str` is refused at the call (anchors
    exist only for writable positions), and reading `t` after
    `remove_first(list)` in the body is not reported. Both must work: the
    anchor is how a signature says "`t` may be in `list`".
- **The semantic basis** (user agreed, 2026-11-17): a read-only `proj X` is
  a value of `X` that may only be read and is usable only while its root
  keeps its shape; a program cannot tell it from a copy. So `X <: proj X`,
  in storage as in arguments (an owned value in a projection slot is owned
  by the slot), except for linear `X` (an owned linear value fits only as a
  kept argument). A writable `proj(c) Mut X` is a place: no subtyping with
  an owned `Mut X`; they meet only by lending at a kept parameter. Rules
  that came from Rust's representation and go under it: [proj-local]'s
  "a borrow or an owner for its whole life", defect 9b, the refusal to
  store an owned value into a `List<proj T>`; §0ca falls out. Rust then
  represents read-only slots that are sometimes owned: a hoisted owner for
  locals (statically known per path, no tag); for lists, fields and union
  arms into which both kinds flow, a runtime `Slot<'a, E> { Owned(E),
  Borrowed(&'a E) }` element type implementing `Proj<(), E>` (not Rust's
  `Cow`, which needs `ToOwned`); plain `&E` / `E` where only one kind flows
  in. A writable slot is never mixed (an owned value is not a place).

### Q3 — `canbe proj`, platform functions, and the root alongside on Rust
- **Generics opt in to projections with `T canbe proj`** (user,
  2026-11-17), as to linear values with `canbe linear`. One opt-in covers
  read-only and writable projections. The body is checked once as if `T`
  may be a projection: it may read, pass on and store a `T` where a `T` goes
  (a `List<T>`, a `T` field, the result; a value holding it is a view of
  the caller's root); it may not put a `T` into a slot that is not
  `T`-typed or send one to an actor; it never writes through a `T` itself
  but may pass one to an `x: Mut T` callback. Without the opt-in, a
  projection cannot instantiate `T`, except that a projection passed to a
  bare kept `x: T` is lent for the call with `T` bound to the projected type
  (a kept `T` and a `proj T` are one thing). Types already opt in: struct
  root slots, the intrinsic containers.
- **Rust emission of a `canbe proj` function: one shape** (user,
  2026-11-17): emitted once, with a hidden root parameter (`()` for owned
  values and borrows) and element access through the runtime `Proj<R, E>`
  trait, given trivial impls for owned `E` and for `&E` beside the existing
  position impls; rustc monomorphizes. Functions without the opt-in keep
  today's emission. Non-generic parameters that read a list of projections
  are rendered through the same trait, so a mixed (`Slot`) list and a plain
  one both fit.
- **std sweep**: `canbe proj` on the generics that should accept views
  (`map`, `filter`, `reduce`, `iter`, `size`, `to_str`, `eq`, `hash`, …).
- **Platform functions** (user, 2026-11-17: "This rule makes sense"): a
  projection written explicitly in a platform signature is fine, read-only
  or writable, since the declared type fixes one shape per backend and
  `salvo platform generate` writes the host stub for it; a writable
  projection's root must have a concrete type (`-> proj(c) Mut T` with `c:
  C` a type parameter is an error at the declaration). `canbe proj` on a
  platform function's type parameter admits **read-only projections only**:
  a writable projection never instantiates a platform type parameter where
  it would be held (inside an argument or in the result; error at the
  call); a bare kept `T` is still lent. Same for `platform effect` members
  and `platform handler`s. Nothing here is std-only.
  - Consequence (agent's reading, to confirm): a `platform handler` may now
    implement a locator member whose root has a concrete type (today
    [proj-handle] refuses every one). Projections.md says so.
  - std consequence (agent's call, to confirm): `get(hurt, i)` on a list of
    positions (P5c-2b's emitter special case) becomes a Salvo-written std
    overload answering the element, a position into the root, since the
    platform `get<T>` cannot take writable positions held in its argument.
    std's platform `get`/`get_at`/`get_present`/`slice`/`filter_positions`
    stay platform functions (explicit `proj` over concrete containers).
- **The root alongside on Rust** for everything Projections.md now says
  works: lists of positions passed to functions (incl. `heal_all(ps:
  List<proj Mut Player>)`, a parameter whose elements are places in the
  caller's root, root elided) and `enumerate`; §0cd item 5's
  `rs-view:unsupported` cases (a view of a view; a view in a struct, list
  or optional; a fn value taking a view; views over several parameters or
  roots of two types; a view over a field of its root); two views of one
  root at one call (split the root along their runs). The "What Rust does
  not render yet" section is gone from Projections.md.
- **One `filter`** (option (2)): `filter<T canbe proj, [E]>(list: List<T>,
  keep) -> Mut List<proj(list) T>`, a list of places at `T = Mut X`; the
  `List<Mut T>` overload and `filter_positions` go (or `filter_positions`
  stays as the platform half, if `filter` itself stays platform: decide by
  what the one-shape emission needs).

### Q4 — small fixes
- Hover shows a local's roots on a struct type.
- A view sent to an actor: probe, refuse with an id.
- A test destructuring a `Split` in a `for` head.
- A `//~ type[...]` annotation can spell a position.

### Q5 — per-position poisoning
After Q1–Q4 (user): a change to `ys` poisons the `.1` of each pair of a
`zip` result and leaves `.0` readable; a struct root poisons per field.
Projections.md already says so (rewritten 2026-11-17).

### Confirmed agent's calls (§0cd, 2026-11-17, "most" agreed)
Roots first in a struct's parentheses, all or none; the type does not
carry its roots; a view's limits reuse the borrow ids; only a `Disjoint`
about the sibling itself exempts a `proj Mut` sibling; `unproven-claim`
for every unproven sibling claim; `assert!`'s "the value"; a destructured
writable field's borrow is the root's data; a view's root has its writable
fields' type (superseded by Q3's generic roots). **Exceptions the user
names go here.**

## Finishing (F)
1. `SALVO_E2E_FRESH=1 cargo nextest run --no-fail-fast`.
2. Regenerate `modules/aws`, run `modules/aws/check.sh`.
3. Probe a copy of `demo/` (`salvo analyze`); report.
4. Retire this file: record to COMPLETED.md, rules to LANGUAGE_SPEC.md,
   open items to ROADMAP.md; delete WIP.md.
5. Final report: commits, DECISIONs and agent's calls raised, suite times.

## Progress log
- 2026-11-17: Q5 committed (per-position poisoning for nested roots and per field for struct roots, [fate-position]; every written struct root anchors a parameter; Rust refuses a fn whose read stands only by the precision, `rs-proj-position:unsupported`, Kotlin runs it; agent's calls and "Q5 left" in ROADMAP §0ce). Sites: `check.rs` `FateLink.at`/`apart` + free `reach_below`, `merge_reach`, `FateLink::merge_reach_of`; `FlowLink.at`/`apart`; `Borrow.at`; `Checker::root_position`/`root_positions`, free `type_mentions_root`, `view_part`; `links_for_value` (struct literal at the field, field of a call's result, call results Held/View, the transitive links), `links_into`, the `for` element (strip `[?]` in place), the store into an unknown field, `merge_fallthrough`, `record_fate_bind` (merge per walk); `check_independent_args` (anchors: `&[Vec<usize>]`, a directed transitive `reach`; an argument shares with what it is anchored in, or two with a common anchor) and its named-call caller (`all_anchors`); `holds_unslotted_borrow`; IR `ir/flow.rs` (`Moved.poisoned_at`/`spared`, `poison` per position, `report_position_use`, `revive`/`forget`, `join_into`, free `merge_reach`, `Walker.spared_read` → `Decision::spared`), `ir/nodes.rs` `Decision.spared`; Rust `ir_emit/decls.rs` `decl` (fns, handler members, `init`s), `messages.rs` `rs_proj_position_unsupported`. Tests: check data `places/{nested_roots,root_slots,views}.sv`; run data `handles/nested_roots.sv` (+2: zip/Pair reads Kotlin only, two-root anchor both); Rust emit `handles/per_position.sv` (new). Sweep: 808 programs, old vs new `analyze` and `dump --phase type-check --expr-types`; every difference a refusal turned acceptance in the cases the design names.
- 2026-11-17: Q3b-6 committed (several root slots, roots of two types, a view over a field of its root; left: one slot whose fields have two types, a field path the returns disagree on or not fields alone, a view over a field given to an anchored parameter (a pre-existing hole, now refused), a field-of-root fn taken as a fn value, fn values / views of views over several roots, two slots given one root and written; found: the checker refuses a parameter anchored by two struct roots at the call; ROADMAP §0ce "Q3b-5 left", "Q3b-6's agent's calls"). Sites (code map for the rest): IR `nodes.rs` `Field.root_slots`, `FnDecl.ret_roots`; `ir/build/decls.rs` (`field_root_names`, `result_root_names`, the struct's field slots, `ret_roots`), `ir/build/actors.rs`; Rust `ir_emit/views.rs` (`field_slots`, `view_slot_count`, `view_shape_refusal` per slot, `view_roots_at`, `view_root_param_tys`, `fn_ty_view_roots` per slot, `view_root_arg` → `Vec`, `norm_view` picks the field's slot, `view_root_of` → `Option<Vec<Handle>>` with `slot_arg_root`/`one_view_root`, `same_roots`, `check_anchored_view`, `expected_ret_roots`, `param_view_root`, `view_root_name`, `ViewBinding.roots`, `compute_view_ret_steps` + `ret_slot_params`/`param_field_steps`/`ret_slot_steps`), `mod.rs` (`Shared.view_ret_steps`), `decls.rs` (`fn_ty` flattens slot roots; `fn_decl_mode` sets `ret_view_roots`), `body.rs` (`FnState.ret_view_roots`, `check_view_return` over all slots, narrow/for/enumerate bind `roots`, the four `slot_view_roots` sites name a root per slot). Tests: run data `handles/view_roots.sv` (new, 3 programs); emit `handles/views.sv` (+2 goldens, +6 refusals, the field-of-root refusal became a golden); review fixes: `fn_body_tail` checks a view tail, `fn_value` refuses a field-path fn, `norm_view` refuses an unknown slot, `check_anchored_view` refuses unknown roots, `bare_root_arg` shared in `ir/build/decls.rs`. Warm nextest 778 green, 3m08, then 3m04 after the first review's fixes (777 + the wiki test, green once `salvo docs` was rerun after the last Projections.md edit) and 2m37 after the second's (778 green); aws check passed (before the review fixes, which touched only the new shapes' refusals). No example or platform glue changed.
- 2026-11-17: Q3b-5 committed (union/optional arm `Slot` in struct fields; index hoist (E0502) and scalar `Slot` at a generic `proj T` field of a program's struct (E0515) fixed; left: several root slots / roots of two types / a view over a field of its root; two views of one root at one call (a run split was built, then taken out in review: name-only root match, other arguments under the split, and a lying `disjoint` trapping on Rust only — the plan needs Kotlin's check and the written-through fact in core); a list of union slots (found rustc-refused, now `rs-proj-slot:unsupported`); an owned union whose arms are all projections stored whole; ROADMAP §0ce "Q3b-5 left"). Sites (code map for the rest): Rust `ir_emit/body.rs` (`Stmt::Assign` + `hoist_root_indices`; `slot_union_arms`, `slot_union_field`, `slot_union_read`, `slot_union_opt`, `place_text` wraps `place_text_raw`; `construct` slot branch → `slot_union_store`, generic scalar `Slot::Owned`; Read arm skips union slot fields; `scan` refuses union slot lists), `decls.rs` `struct_decl` (union/optional `Slot` field types), `views.rs` (`view_root_arg` message); core `ir/build.rs` `mark_slot_fields` (through `MakeUnion`/`Present`; scalars at generic `proj T` fields, not std's). Tests: run data `regressions/emitter_gaps.sv`, `types/owned_in_projections.sv`; emit `collections/array_std.sv`, `types/owned_in_projections.sv`, `handles/views.sv`. Warm nextest 778 green, 2m46, then 2m45 and 2m34 after two rounds of review fixes; aws check passed (before the review fixes, which touched only emission of the new shapes).
- 2026-11-17: Q3b-4 committed (fn values/types over views incl. the higher-ranked fn type over two borrowed parameters; `enumerate`/`contains` over positions; a pick with a default out of a list of views; a list of views in a struct's field; left: several roots / roots of two types / a view over a field of its root, two views of one root at one call, union/optional arm `Slot`, ROADMAP §0ce "Q3b-4 left"). Sites (code map for the rest): Rust `ir_emit/views.rs` (`fn_ty_view_result_param`, `fn_ty_view_roots`, `fn_value_root_args`, `position_in`, `view_root_of`'s `FnRef::Local` and join arms, free `view_leaves`, `ViewBinding.deref` read in `norm_view`, `view_in` in `view_shape_refusal`/`view_root_at`/`view_field_struct`, `compute_view_writes` counts fn-value calls), `decls.rs` `fn_ty` (view roots appended; answering-a-view refusal narrowed; higher-ranked `for<'__l>` for a borrowing struct over several parameters), `mod.rs` (view-struct registration reads `view_in`), `body.rs` (`lambda`: fresh `__lvr_` roots, `ret_view_root`, `check_view_return`; `fn_value`: forwarded roots; `fn_adapter` and `fn_arg`'s stored-callback path pass roots through; `call` `FnRef::Local`: root args; the rooted call's `other` check passes a beside-the-list element as its position; `stmts` → new `enumerate_positions`; `for_each` binds a view over a held list field; `check_view_return` factored out of `Return`); review fixes: slot roots instantiated (`slot_view_roots` reads `call_subst` at the slot sites), one `view_root_arg` reporting unknown roots, `check_root_captures`, the enumerate match tightened. Tests: run data `views_held.sv` (+5), `canbe_proj.sv` (+1); emit goldens `views.sv`, `position_lists.sv`. Agent's calls §0ce "Q3b-4's agent's calls". Found (pre-existing, §0ce): index assignment whose index reads its container (E0502); a scalar pick in a generic `proj T` field returned (E0515). Warm nextest 778 green, 2m47, then 2m31 and 2m36 after two rounds of review fixes; aws check passed.
- 2026-11-17: Q3b-3 committed (cases 1–3; 4–8 left, ROADMAP §0ce "Q3b-3 left"). Sites (code map for the rest): Rust `ir_emit/views.rs` (`Shared::view_in`, `view_root_at`, `view_field_struct`, `view_shape_refusal` over held views; `ViewBinding.name`; `norm_view` through held views; `view_root_of`: field reads, `Present`/`BorrowAs`, lists/arrays and calls over views via `common_view_root`, a view of a view, the view-holding borrowed parameter; `view_field_pos` composes runs; `view_root_args`/`bind_view_params` skip anchored views and take root mutability from `Shared.view_writes`; new `compute_view_writes` fixpoint), `mod.rs` (view-struct registration a fixpoint; `unalias_params` reads a non-`Mut` view lent mutably as `&V`; `Shared.view_writes`), `decls.rs` (`fn_decl_mode`: anchored-view refusal gone, `ret_view_root` follows a view parameter's root; `struct_decl`: "struct holding a view" refusal gone; `fn_ty` refuses containers of views), `body.rs` (`call`: an anchored view and the computed arguments before it hoisted; `let_stmt`/`for_each`/`narrow` bind views in containers; the place read through held views; the return check over containers). Tests: run data `handles/views_held.sv` (new), `root_slots.sv` flipped; emit goldens `tests/emit/handles/views.sv`. Specs: BACKEND_SPEC.rust.md [rs-view]; Projections.md "What the backends do" names what Rust still refuses. Agent's calls §0ce "Q3b-3's agent's calls" (view read as `&V`; root mutability by fixpoint). Found and fixed: a list of views over two roots rendered both against the first (silently wrong), now refused; views over non-`Mut` type arguments written through were E0596; in review, a list answered by a call took the root of a non-borrowed argument (now `views_given`), a store from another root was unchecked (now `check_view_store`), and writes through views made from a parameter were missed by the fixpoint (now `reaches`). LANGUAGE_SPEC.md's stale "Rust refuses `view_anchors`" clause dropped.
- 2026-11-17: Q3b-2 committed. Sites (code map for Q3b-3): checker `check.rs` `ConvertStep::Held { slot }` + `SlotStore`, `SlotPending`, `note_stored` (an `into` container), `slot_container`, `finish_slots` (called from `walk_bodies` after `finish_fate`), `note_held_in` (returns whether it marked); IR `nodes.rs` `ExprKind::Held { slot }`, `Field.slot`; `ir/build.rs` `mark_slot_fields`, `ir/build/erased.rs` (Held), `ir/build/decls.rs` (Field); Rust `ir_emit/slots.rs` (new: `compute_params`, `compute_answers`, `body_slot_lists`, `slot_param_ty`, `slot_result_ty`), `mod.rs` (`Shared.slot_params`, `slot_answers`), `body.rs` (`FnState.value_blocks`/`slot_lists`/`ret_slot`/`want_slot`; `held`, `slot_ty`, `slot_owned`, `slot_return`, `scan` → `slot_escapes`/`slot_answer_escapes`, `for_each` slot branch, `construct` (slot fields; `rs-proj-generic:str-field`), the `Read` arm (`slot_field`), `lvalue` (re-point, slot field refusal), `hoist_borrowed_temps` (owner in a block value), `branch` (value-block count), `call` (`want_slot`, the Slot owner, `_` turbofish, the writing-lambda refusal `lambda_writes_param`), `peel_wrappers`, `slot_store`), `paths.rs` `materialize_as` (`&*` of a slot element), `decls.rs` `struct_decl` (Slot field), `fn_decl_mode` (slot params `__S{i}_`, Slot result); runtime `seq.rs` `Slot`; `messages.rs` (`rs_proj_slot_unsupported(what)`, `rs_proj_generic_str_field`). runtime `seq.rs` `Holds<B>`. For the final report: §0ce "Q3b-2's agent's calls" (`Holds<B>` bound instead of `Proj<(), B>`; a string literal is a constant; (c)/(d) refused; a `Slot` result owned by the reading body) and "Q3b-2 left" (union/optional arms, untracked lists, slot-list escapes, kept `Slot` results, a join with an owned value returned, the `str-field` fix). Projections.md's "union arm" in "What the backends do" is not yet true on Rust (reported, text kept as the target). Nextest 778 green, 3m19 (runtime change: every Rust stamp missed); aws check passed.
- 2026-11-17: Q3b-1 committed. Sites (code map for Q3b-2/3): Rust `ir_emit/rooted.rs` (new: `rooted_vars`, `over_elements`, `rebind_callback`, `pos_list_root`, `bind_pos_list_params`, `root_arg`, `pos_list_arg`), `decls.rs` `fn_decl_mode` (rooted generics, hidden roots, entry rebinds; `ret_lifetime` counts a root), `decl` (std pos-list skip by `is_ref`), `body.rs` `call` (`FnRef::Decl`: pos-list args, rooted turbofish and roots, own positions, flat copy), `lambda` (no peel at a position), `is_pos_list` (not over a var), `holds_position`, `pos_list_let`; `paths.rs` `proj_impls` (three impls, Vec pairs skipped), `compute_paths` (`needs_seq`); runtime `seq.rs` (`Proj`/`ProjMut`/`Path`, reflexive and `Vec` impls); `messages.rs` `rs_canbe_proj_unsupported`; IR `TypeParam.canbe_proj`; checker `check.rs`: named-call contract loop (projection local held in a projection slot), `for` binding (`is_own_proj_generic`), handle mutation (`Mut T` callback), `check_proj_instantiation` (`std_callee`), `ty_is_or_holds_projection` + `ast_holds_projection` (view structs); `types.rs` `is_subtype` (position over a var ~ borrow); `positions.rs` `mark_generic_held` (+ `Locals.elem_roots`); std `seq.sv` `filter`; host `lib/platform/std/core/seq.{rs,kt}` deleted. For the final report: §0ce "Q3b-1's agent's calls" (nested `proj(c) T` a position only over `canbe proj`; std container primitives may hold places; a projection local stored into a projection slot is held; one reflexive `Proj` impl; own positions for `filter`; list-of-places roots `&mut`) and "Q3b-1 left" (`x: Mut T` lambda at a position does not check; a writing lambda at an `(x: T)` callback is rustc's error on Rust; `enumerate(hurt)` / `contains(hurt, p)` refused; agent's call 2's refusal not built; struct-in-struct views not counted).
- 2026-11-17: Q3a (+Q4) committed in one commit. For the final report: ROADMAP §0ce's Q3a agent's calls (a `T` met only through implicits is not held; a caller's `canbe proj` `T` passed to a platform `canbe proj` is accepted, Q3b to decide; a member is host code when any platform handler of its effect exists; `T canbe linear canbe proj`; `get`/`size` over places walk the list) and leftovers (view structs not counted by the call rule; `filter` over places refused, platform; `Mut T` callbacks untested; Rust refuses lists of places passed to fns). Lifted `platform-check:borrowed-return` and `proj-handle:platform-handler`. Projections.md's platform example fixed (implicits on a platform fn). Meaning sweep: nothing newly refused but the rewritten tests.
- 2026-11-17: Q2 part 2b committed (items 3, 4, 7); Q2 done. For the final report: §0ce gained both `Split` fields at one call (still `two-handles`) and Rust's struct-root anchored view (`rs-view:unsupported`, Q3b).
- 2026-11-17: Q2 part 2a committed (items 5, 6). Found (ROADMAP §0ce): a pick with an owned default returned as a read-only result is refused; Rust E0308 for a `Str` pick in a concrete `Pair<Str, …>` field; Rust now refuses a fn type answering a borrowing struct over two borrowed parameters (was E0106).
- 2026-11-17: Q2 part 1 committed ([proj-independent] `proj-independent:shared`, [proj-generic-lend], read-only anchors and anchors poisoned in the body). Meaning sweep over 1857 programs: nothing newly refused but the tests; `walks.sv`'s `remove(m, key)` changed id. Found: writable anchors were not poisoned in the body either (fixed with the read-only ones); `add(owned, get(xs, 0) …)` now `proj-consume:moved`.
- 2026-11-17: Q1b part 2 committed (owned values stored into lists, `proj` fields and arms; Kotlin runs all; Rust renders literals and refuses computed stores with `rs-proj-slot:unsupported`). `Slot` not built: designed in BACKEND_SPEC.rust.md [rs-proj-slot], recorded in ROADMAP §0ce and moved to Q3b. Warm nextest 777 green, 2m40.
- 2026-11-17: Q1b part 1 committed. For the final report: ROADMAP §0ce's Q1b agent's calls (an owned value is free in a read-only non-union result too, Rust renders only a literal there; a place joined into a projection is copied on Rust; one owner per site) and its DECISION (printing an anonymous union: `println` of `proj Str | Int` finds no `to_str` because `Str | Int` has none either); two pre-existing Rust defects found and recorded (a pick over a view of a temporary as an argument; `*saved = e` for a projection local assigned in a branch).
- 2026-11-17: doc written from the user's answers; nothing built.
- For the final report (from Q1a): ROADMAP §0ce agent's calls 1–4 (element `disjoint` is an intrinsic the checker limits to two `Mut` non-view values, so two owned `Mut` values also pass; no fitting `disjoint` is always `proj-disjoint:no-test`; a scalar is refused before lookup, so a user `disjoint(Int, Int)` cannot make it legal; `expr-scope:leading-dot` refuses every statement starting with `.` in a scope, same-line included). Not built: the note for a failing continuation `.name`. Fixed in Projections.md: `else if` → `elif`; `scope b { .hp += 1 }` → `++.hp`. Found and fixed: a root before slots in a use was read as a fn (`cmp-carry:unknown-fn`).
- For the final report (from Q1b): owned values in read-only projection locals, picks (defect 9b fixed), results (§0ca (a)) and list/field/arm slots; `proj-type:linear-owned`. **Not built on Rust (moved to Q3b):** `Slot` for lists/fields/arms holding a computed owned value (`rs-proj-slot:unsupported`; literals work), a computed owned value returned as a read-only result (`rs-proj-owner:unsupported`); snag: `Proj::resolve_ref` ties its result only to the root, so `Slot::Owned` cannot answer through it without changing the trait. Agent's calls §0ce (owned value free in a non-union read-only result; a place joined into a projection is copied into the owner on Rust; one owner per site, a loop re-running the site with the previous borrow alive would be rustc's error). DECISION §0ce: may an anonymous union be printed (`println` of `proj Str | Int`, `Str | Int`)? Found (pre-existing, §0ce): `println(substr("hello", 1, 3) ?: "")` E0597; a projection local assigned from another in a branch renders `*saved = e` (E0308).
- For the final report (from Q2): [proj-independent] (`proj-independent:shared`) and [proj-generic-lend] (a projection reaching a bare kept `T` binds `T` to the projected type); read-only anchors, poisoned in the body (writable anchors were not poisoned in the body before either); `if`-joined read-only results; fn-type struct roots as lends (Rust refuses one answering a borrowing struct over several parameters, `rs-view:unsupported`, was E0106); view fields are places, a position carries its whole chain of views, a struct root on a parameter is an anchor (Rust refuses it: Q3b). Left §0ce: a pick with an owned default returned as a read-only result is still `not-derived`; a `Str` pick stored in a concrete `Pair<Str, …>` field is E0308 on Rust (pre-existing); `both(s.left, s.right)` is still `two-handles`. User asked about speed during Q2; speed rules added.
- For the final report (from Q3a+Q4, `ed417fd3`): [generic-canbe-proj] (`generic-canbe-proj:not-opted`; `T canbe linear canbe proj` spelling), [proj-send] (`proj-send:view`), [platform-proj] (`platform-proj:generic-root`, `platform-proj:writable-held`; removed `platform-check:borrowed-return` and `proj-handle:platform-handler`), [proj-type-arg-param] (a list-of-places parameter); std sweep of `canbe proj`; `get`/`size` over a `List<proj Mut T>` as Salvo overloads (walking the list: cost grows with it). Q4: hover shows roots; `type!`/`//~ type[...]` spell positions; `Split` in a `for` head tested. Agent's calls §0ce 1–5 (a `T` met only through implicits is not held; a caller's own `canbe proj` `T` passed to a platform `canbe proj` parameter accepted; an effect member call counts as host code when any platform handler of that effect exists; the spelling; the walking `get`/`size`). Fixed in Projections.md: the platform example (no implicits on platform fns), now `tally`. Nextest 4m28. Speed: reading fell to 3% (code map); one sweep (~5 min).
- For the final report (from Q3b-1, `0a9aa292`): one-shape emission ([rs-canbe-proj]; `Proj::elem` tied to holder and root, `ProjMut`, `Path` for positions; one reflexive `Proj<(), E> for E`); `names(hurt)`/`heal_all(hurt)` on both backends; one Salvo-written `filter` (overload, `filter_positions` and host `seq.{rs,kt}` gone). **Agent's call 2 there (std container primitives exempt from `writable-held`) is std-only, against the user's principle: orchestrator raised a DECISION in §0ce recommending (a) generalize to any platform fn whose host body has no capability over the held `T`.** Other calls §0ce (nested position only over a `canbe proj` T; a projection local stored into a projection slot is held; a `Mut` list passed to a rooted fn as its own positions costs one allocation; a list-of-places parameter's root always `&mut`). Left §0ce: the `x: Mut T` callback with a lambda does not check (pre-existing invariance, also over `Mut List<T>`); a writing lambda given to an `(x: T)` callback at a position is rustc's error on Rust (Kotlin runs it): **a rustc-refused program, to fix or refuse**; `enumerate(hurt)`/`contains(hurt, p)` `rs-canbe-proj:unsupported`; 4(c) unbuilt (needs a whole-program summary). Nextest 4m06.
- For the final report (from Q3b-2, `ed9ed35e`): `Slot<'a, B, O>` on Rust for list locals and `proj` struct fields holding both kinds ([proj-slot-store]: the checker records each store); a read-only result that may be computed-owned returns a `Slot`; four rustc-refused programs: (a) `substr(…) ?: ""` temporary fixed, (b) `*saved = e` fixed, (c) a `Str` pick in a generic `proj T` field refused `rs-proj-generic:str-field` (Kotlin runs it), (d) a writing lambda to an `(x: T)` callback over places refused `rs-canbe-proj:unsupported` (Kotlin runs it). Agent's calls §0ce 1–4 (`Holds<B>` bound instead of `Proj<(), B>`; a string literal is a constant; (c)/(d) refused not fixed; a returned `Slot` owned by the reading body, kept beyond is `rs-proj-owner:unsupported`). Left on Rust (refused with ids; Kotlin runs): union/optional arms given an owned value (Projections.md's backend paragraph names arms: target); lists the checker cannot follow (parameters, literal- or call-built); slot lists returned/rebound/captured/passed to other calls; `Slot` results kept beyond the body; owned value inside a returned join. Nextest 3m19 (+ a second after review fixes).
- For the final report (from Q3b-3, `34421931`): Rust renders a view parameter anchored by its struct root, views held in structs/lists/optionals/arrays, views of views. Fixed two silently-wrong outputs (a list of views over two roots resolved against the first; a call's list took its root from an argument the result does not look into, and an unchecked store of a view from another root) and rustc E0596 cases (a whole-program fixpoint `compute_view_writes` decides `&mut` roots). Agent's calls §0ce (a view parameter read as `&V` unless `Mut`; the emitter's fixpoint, not core's modes, decides `&mut` roots). Projections.md's backends section names what Rust still refuses.
- For the final report (from Q3b-4, `acb89702`): Rust renders fn values/types over views (incl. a higher-ranked fn type answering a struct over two borrowed parameters), `enumerate`/`contains` over positions, a pick with a default out of a list of views, a list of views in a struct field. Agent's calls §0ce (a fn value's view roots always `&mut`; a fn type answering a view resolves at the one lending parameter; an `enumerate` pair over positions read only through its fields; a lambda reaching a root its call lends `&mut` alongside is refused, avoiding E0499). Found (pre-existing, rustc-refused): index assignment whose index reads the same container (E0502); a scalar pick in a generic `proj T` field returned (E0515).
- For the final report (from Q3b-5, `cbb765b6`): fixed two rustc-refused programs ([rs-index-hoist]: an index reading its own container; a scalar pick in a generic `proj T` field returned, now a `Slot`); union/optional projection arms of struct fields hold `Slot`s; found and refused a `List<proj(xs) Str | Int>` given an owned value (was a rustc error). **Two views of one root written at one call: built, then withdrawn after review** (root matching by name was silently wrong for two fields of one struct; other arguments evaluated under the `&mut`; and a wrong user `disjoint` would trap on Rust but not Kotlin, because Kotlin does not check views). **Needs core design (for the user, per arch-design-together): move the "written through" view analysis (`compute_view_writes`) from the Rust backend into core so Kotlin can check the same calls.** Recorded in COMPLETED.md as explored and rejected for now.
- For the final report (from Q3b-6, `f6876112`): Rust renders views over several root slots (one hidden root each), roots of two types, a view over a field of its root (field path agreed by the returns, checked at each). Found and refused: a field-of-root view literal given to an anchored parameter rendered as resolving at the root (E0609; silently wrong with a same-named field). Agent's calls §0ce (each root slot its own root; field path from what returns agree on; a written view parameter lends every slot `&mut`; a field-of-root view to an anchored parameter refused). Still refused on Rust (Kotlin runs): one root slot whose writable fields have two types; disagreeing or non-field paths; a field-of-root view to an anchored parameter; a field-of-root view fn taken as a fn value; a fn value answering a multi-root view; a view of a multi-root view; two root slots of one view given the same root and written; two views of one root written at one call (needs core design).
- 2026-11-17: Q1a part 3 committed (item 5, a leading `.` always continues); no program's meaning changed; the continuation note recorded in ROADMAP §0ce.
- 2026-11-17: Q1a part 2 committed (item 4); it was already lowered, and a root before slots in a use was fixed.
- 2026-11-17: Q1a part 1 committed (items 1–3); the failed run's rename kept, its ROADMAP slip fixed; the element `disjoint` is an intrinsic the checker limits.
- 2026-11-17: Q1a's first sub-agent run failed on a network error after renaming `fns Locator` to `fns Get` in ~12 files (uncommitted) and starting a `target/base` build and a `tmp/base-wt` worktree; re-delegated with a RESUME NOTICE.
- 2026-11-17: Q3 rewritten for `canbe proj` (user), the one-shape emission, the narrower platform rule; the semantic basis gained `Slot`; Projections.md rewritten to the target design.
- 2026-11-17: Q3 gained the user's rules for generics (implicit for Salvo fns; option (a) for platform fns) and the std intrinsic proposal.
- 2026-11-17: Q2 gained the independence call rule and its three defects; the semantic basis for read-only projections recorded; the variance note added to ROADMAP's DECISION.
