# ROOTS_BUILD_PLAN.md — build plan for roots in the checker's types

The plan for building ROOTS_IN_TYPES.md (the design, decided 2026-11-20)
and the follow-ups the user decided the same day (ROADMAP §0ce, "The
user's answers of 2026-11-20"). It says what changes where, how the
changes are grouped into work packages (WPs), in what order, and which can
run in parallel. It is reviewed by a reviewer agent, then by the user,
before any code is written. It is retired with the build: record →
COMPLETED.md, open items → ROADMAP.md, and ROOTS_IN_TYPES.md retires with
it.

Revision 8 (2026-11-20): eight review rounds folded in; §9 summarizes them;
the round-by-round record is notes/roots-plan-reviews.md.

## Summary for approval

- **Order**: P0 → WP-H (`proj?`/`proj!`) → A1, A2 (the representation) →
  B (value types carry links) → C1, C2 (slots in the checker, link-aware
  unification, the bare-`T` sweep) → D (retire the lowering) → K (`T
  !canbe Mut`) → E (fn types name result roots) → F (fate links from
  types) → G (no name-keyed rules) → L (writes drop own state qualifiers)
  → N (point 17) → P (docs). A backend lane J → I → M (per-slot roots on
  Rust; platform functions like any function; walk without O(n) copy)
  runs beside L after G.
- **Hard stops with the user**: after A2 (types dumped), after C2 (slot
  examples), before I (the host ABI), and any language question found
  mid-package.
- **Questions before P0**: §8.

## 0. Starting state and preconditions

- HEAD `9b045f19`. Uncommitted: ROADMAP.md (the 2026-11-20 answers),
  ROOTS_IN_TYPES.md, this file, WIP.md (the stopped explicit-roots run's
  working doc), and an untested half of "point 17" (generic `for x in c`
  over sources): edits to `crates/salvo-syntax/src/roots.rs` and
  `crates/salvo-core/tests/check/places/iterators.sv`, and a new
  `crates/salvo-cli/tests/run/iteration/iterating_generically.sv`.
- **P0, done by the orchestrator before WP-H:**
  - The point-17 half is **moved aside, not reverted**: committed with
    explicit paths (the two edited files and the untracked new file) on a
    local branch `wip/point17` (`git switch -c wip/point17`, commit,
    `git switch main`; never pushed; `demo/demo.sv` and the other
    uncommitted files travel along untouched), so `cargo clean` or emptying
    tmp/ cannot lose it. WP-N checks out its two test files from
    `wip/point17` (the roots.rs part is re-expressed, not applied).
  - WIP.md's still-open content moves: its "Transitional" list into §6
    below, its "For the final report"/"Raised during the run" into
    COMPLETED.md and ROADMAP.md. WIP.md is deleted.
  - These ROADMAP/COMPLETED edits and the design documents
    (ROOTS_IN_TYPES.md, this file) are **committed inside the first WP's
    commit** (AGENTS.md: no docs-only commits).
- Never touched: demo/, .vscode/, SLICES.md, DATA_STACKS.md,
  tmp-clean.log; wiki/ is regenerated, never committed.

## 1. Code map (verified by grep at HEAD; line numbers drift — grep the names)

| Area | Where | Today |
|---|---|---|
| `Ty` and qualifiers | `crates/salvo-core/src/types.rs`: `Ty` (~297), `Qual` (~38), `is_proj_name` (~21: `proj` and `ref`), `Ty::named` (~487, one argument), `qualify` (~628; Copy scalars drop `proj` ~640), `union_of`/`same_but_spelling` (~710–731, ~888–918), `same_type` (~925), `is_subtype` (~958), `same_claim`, `mentions_var` (~795), a type map (~466), `Display` (~1762), `FnId::subst_key` (~215: fn binders keyed `?name`) | `proj`/`ref` quals carry no roots; `ref`'s `args` hold the IR's container type (`ir/build/refs.rs` `set_container`, read by Rust `paths.rs`, `decls.rs`, `mod.rs`) |
| Positions vs borrows | `crates/salvo-syntax/src/positions.rs` (`POSITION = "ref"`; runs from `expand.rs` ~87 and `check.rs` ~21201); `check.rs` conversions `ref`↔`proj` (~35251, ~35580, ~40988, ~41008) | `ref` marks a projection rendered as a position, `proj` one rendered as a borrow; positions.rs also fills in a result's roots when none are written |
| Lowering written types | `check.rs` `lower_type` (~21870), `lower_quals` (~22135), `split_roots` (~13775), `param_anchors`, `root_position(s)` | roots read from the AST (`TypeRef.from`, leading bare-name value args) |
| Slot lowering | `crates/salvo-syntax/src/roots.rs`, run by `desugar::lower_module` (desugar.rs ~1526); `print.rs` `SigPrint`; `print_tests.rs` ~152 | `proj(?r) T` → `T canbe proj` |
| `Ty` walkers | `check.rs` `substitute_known` (~35229), `substitute_vars` (~35526), `substitute_effects` (~35623), `subst_slot_refs` (~1139), `substitute_value_consts` (~36668), `substitute_value_refs` (~36695); `ir/build/body/exprs.rs` `subst_vars` (~3786); `ir/build/actors.rs` `subst_ty`; Rust `decls.rs` `subst_ty` (~1814); Kotlin `subst_ty_raw` (~2747); types.rs map/`mentions_var` | several end in `other => other.clone()` |
| Unification | `check.rs` `unify` (~34648; fn binders ~34756–34766), `unify_union_arms` (~34591), `unify_effect_row` (~35124) | type variables and fn binders, one map |
| `canbe` readers | `generic_canbe`: message.rs, refine.rs, linear.rs, comptime.rs, erase.rs, decl_id.rs, unique_shape.rs, resolve.rs, `ir/build/decls.rs` (~156–699: `TypeParam.canbe_proj`, `ir/nodes.rs` ~152), `check_cache.rs` (~1255–1444), `lsp.rs` (~4349, ~4522, ~4652); `check.rs` `check_proj_instantiation`, `proj-type-var:rooted` (~16559) | `canbe proj` opt-in (lowered) and `canbe linear` |
| Fate links | `check.rs` `FateLink` (~3518), `links_for_value` (~14096, collapse ~14283), `note_stored`, `owned_needs_owner`, `check_derived_return_value`, `answers_places_in_roots` (~15663, comment: "[rs-iter-place] keys on the name"), `views_only_its_roots` (~15718), `record_pass_links`, `mutate_link` (~20639), `drop_state_quals` (~20681) | root identity inferred per binding |
| Flow | `crates/salvo-core/src/ir/flow.rs`: `poison` (~768), `Moved`, `at_test`, `report_arm_use`, `pass_links` | reads links, not types |
| IR | `ir/nodes.rs` (re-exports `Ty`; `FnDecl::borrows`/`ref_anchors`/`view_anchors`/`ret_roots`, `Field.root_slots` ~185, ~350–367; call `type_args` ~712–714); `ir/build/{decls,body,erased,actors,refs}.rs`; IR walkers `flow.rs`, `obligations.rs`, `analyze.rs`, `walk.rs`, `gate.rs`, `safe_nav.rs`, `dump.rs` | carries `Ty` to the backends |
| `type?`/`type!` path (template for WP-H) | parser `Expr::TypeQuery`/`TypeAssert`; `deduce.rs`, `lends.rs` ~289, `reach.rs` ~585, `names/values.rs`, `ir/build/body.rs` ~568, `ir/build/body/exprs.rs` ~444 (lowered to `Unit`), `visit.rs`/`visit_mut.rs`, `print.rs`, `desugar.rs`, keyword list `salvo-cli/src/lang.rs`; test annotation in `salvo-testkit/src/data.rs` | |
| Rust backend | `crates/salvo-backend-rust/src/ir_emit/{rooted,bundle,body,decls,mod,paths,views}.rs`; name tests on `next`: `body.rs` ~1360, `rooted.rs` ~608, ~859, ~875; `mod.rs` `path_pairs` (~500, compares `Ty` with `==`); `runtime/seq.rs` | hidden `__r{k}_` per opt-in; P4b's iterator bundle; P6's host-callback wrapping; P4's walk copies |
| Kotlin backend | `crates/salvo-backend-kotlin/src/ir_emit/mod.rs` | erases `proj`/`ref` |
| Tooling | `lsp.rs` hover; `facts.rs`/dump renderers; `check_cache.rs`, `partition.rs` | print and cache `Ty` (`typekey.rs` keys names only) |
| Snapshots | `codegen_tests__golden_*_rust.snap`, Kotlin goldens, `golden_tests__ir_*.snap`, `facts_iteration`, std parser snapshots | |
| std | `lib/std/core/*.sv`; host files `lib/platform/std/**` (checked-in generated copies under `lib/platform/salvo/**`); `examples/*/{rust,kotlin}/`; `modules/aws` | |

Sizes: `Ty::Named {` at 467 sites (191 in check.rs); `Ty::Var(` 134;
`is_proj()`/`is_ref()` 89; `Qual {` 55 plus 16 `Qual::plain`/`new`. Ten
checker-data files assert types with `proj` in `//~ type[…]`.

## 2. Traceability: what each decision is built by

| Decision | Where built |
|---|---|
| 11-18 pt 1: every projection type names its roots; `proj(None) T` is `T` | built in P1/P2a (refusals); representation WP-A |
| pt 2: `proj(a, b)` "one of"; chains; collapse | WP-A (normalization, union merge) |
| pt 3: materializing; three ways to get a value | built (lend, `copy`); collapse WP-A/WP-F |
| pt 4: plain parameter lends, `proj(r)` parameter holds | built; re-verified by WP-C2 tests |
| pt 5: explicit root parameters, slots, one name one slot, `root = x` | WP-C2 (slots, override), §8 Q1 (name clashes) |
| pt 6: fn types follow the same rules; captures | WP-C2 (shared slot fn type ↔ signature), WP-E (result roots), captures re-verified in WP-C2 tests |
| pt 7: type variables never bind projections; `canbe linear` stays | WP-C2 (`roots_of`), linear case WP-C2 tests (`List<proj(?r) Linear X>` with `?r := None` keeps elements in place) |
| pt 8: independence; root identity at a call; temporaries | built (P2a/R4); re-verified WP-C2 |
| pt 9/18 + 11-20: writes drop state qualifiers; dependent claims stripped | built (P3); the written value's own qualifiers WP-L |
| pt 10: element reads as chains | WP-A/WP-B |
| pt 11: mixed values, owner rule | built (R2/R3); kept through WP-B (union merge must not merge a mixed `proj(xs) Str \| Str`) |
| pt 12 + 11-20: platform functions emitted like any other fn, host trusted | WP-I |
| pt 13: collapse | WP-A |
| pt 14: `It(?i)`, `roots_of` | WP-A (`roots_of`), WP-C2 (binding) |
| pt 15: iterators rooted at source; hand out places | built (P5/P5b); signature-based rule WP-G |
| pt 16 + 11-20: Rust one hidden root per slot everywhere (bundle later) | WP-J |
| pt 17: container `Iter` instances | WP-N |
| pt 19: the rewrite's choices; `copy` keeps its slot | built; `copy` WP-D (as written) |
| 11-20: roots in `Ty` (design §3.1–3.9) | WP-A…G |
| 11-20: struct roots as a field | WP-A |
| 11-20: slot join, subtyping §3.9 | WP-C2, WP-A |
| 11-20: `proj?`/`proj!` (exhaustive) | WP-H |
| 11-20: `T !canbe Mut` | WP-K |
| 11-20: no name-keyed `next` rule | WP-G (checker and Rust together) |
| 11-20: writable walk without O(n) copy | WP-M |
| Retire ROOTS_IN_TYPES.md, this file | WP-P |

## 3. Work packages

**Every package**: entry gate (named below), then a code change, then
`cargo build` warning-free, the package's named acceptance tests, a
reviewer agent's review of the diff against this plan and the design, one
warm `cargo nextest run --no-fail-fast` green after review fixes, the
LANGUAGE_SPEC.md / BACKEND_SPEC entry updated and tagged, the
`docs/language/` pages describing what the package changed (Projections.md
first), `cd lib && ../target/debug/salvo docs` regenerated so the docs
`--check` test passes (wiki/ never committed), `cd lib &&
../target/debug/salvo analyze` clean after any std change, a COMPLETED.md
decision-log entry, ROADMAP.md updated, §6 updated. A **fresh** nextest
(`SALVO_E2E_FRESH=1`) where salvo-testkit or a stamp key changes (WP-H) and
before the final handover. Regeneration (`lib/platform`, `examples/*`,
`modules/aws`) in every package that changes emitted code or host files.
One commit per package; packages marked "two commits" commit twice.

### WP-H — `proj?` / `proj!` (first; main tree)

*Why first:* WP-B onward test with it.
- Parser forms like `type?`/`type!` (`Expr::ProjQuery`/`ProjAssert`),
  every syntax visitor that sees `type?` (list in §1), fmt, the keyword
  list, messages (`proj-query:…`, `proj-assert:…`).
- **Semantics**: `proj?(place)` reports, per root of the value, where it
  sits and whether it is live or poisoned (and by which event, line); it
  is not a use (reading a poisoned value through it is not an error), not a
  move, borrow, capture or narrowing. `proj!(place: r1 r2 …)` is
  **exhaustive** over the live roots; `proj!(x: None)` says none; positions
  are not asserted. Reported from the **flow pass** (liveness lives
  there): the IR keeps a flow-neutral node that every IR walker handles
  and that a strip step removes before emission, so no backend sees it.
- Roots come from fate links now; WP-F switches them to types.
- Test annotation `//~ proj[…]` in salvo-testkit `data.rs` → fresh nextest.
- Acceptance: checker data for live/poisoned/per-position/per-arm values,
  `proj!` passing and failing, not-a-place.
- Docs: LANGUAGE_SPEC.md beside [type-query]/[type-assert]; the
  docs/language page that documents `type?`/`type!` (grep for it) and
  Projections.md.

### WP-A — The representation (two commits; main tree)

*Entry*: WP-H committed.

**A1 (mechanical, no change in behaviour or printing):**
- `Ty::Named` gains `roots: Vec<Ty>`; new variants `Ty::Link(Vec<Ty>)`,
  `Ty::RootSlot(String)`, `Ty::RootParam(usize)`, `Ty::RootedVar { name,
  slot }`; `Qual` gains `links: Vec<Ty>` (see the next bullet).
- **Where links live**: in a new `Qual.links` field, not in `Qual.args`,
  because `ref`'s `args` already carry the IR's container type and
  dependent qualifiers' `args` carry value refs. Links live on whichever
  projection qualifier the type has (`proj` or `ref`). **At most one
  projection qualifier per type** is made an invariant: where both meet
  (`substitute_known` re-applying an outer `proj` over a substituted
  `ref` base, ~35240), they merge into one qualifier, named `ref` if either
  was (a value read through a slot that holds a position is a position),
  links merged outer first; a debug assertion in `qualify` checks the
  invariant. **The merge itself is done in A2** (it changes types today's
  `substitute_known` produces, ~35240), under A2's byte-identical gate.
  `ref` stays the position marker positions.rs sets; WP-F does not change
  that marking.
- A rebuild of a matched `Named` carries `roots` through (a
  `Ty::map_args` helper; never a root-free constructor). The root-free
  constructor gets a new name (`Ty::named_plain(name, args)`; `Ty::named`
  keeps its one-argument meaning) and is used only where a type is known to
  have no roots.
- **Every `match` over `Ty`** in `crates/*/src` (not only §1's list: also
  `strip_spread` types.rs ~461, `storage` refs.rs ~44, Rust `mentions_var`
  and `collect_handles` paths.rs ~333–361) handles the new variants
  explicitly; `Ty::RootedVar` is handled wherever `Ty::Var` is (a
  `mentions_var` answering `false` for it would be wrong). Gate: the grep
  list of every `match` over `Ty` with a `_ =>`/`other =>` arm, each
  reviewed; every `roots: vec![]` written at a rebuild site reviewed.

**A2 (behaviour):**
- `lower_type`/`lower_quals` lower written roots (`TypeRef.from`, struct
  root args) into links; roots.rs still runs, so slots still arrive
  lowered.
- `qualify` merges two projection qualifiers into one **before** its
  `same_claim` dedup (types.rs ~645–651, which keys on the name and would
  otherwise keep the first and drop the second's links), the newly applied
  (outer) links first, then normalizes: drop `None` links and an empty
  projection qual; collapse; a Copy scalar drops the qual and its links.
- `union_of` runs the link merge **before** its `same_but_spelling` dedup
  (types.rs ~712–716): arms that differ only in links merge (link union,
  chains merged link by link), so `proj(a) Str | proj(b) Str` is `proj(a,
  b) Str`; a mixed `proj(xs) Str | Str` stays two arms.
- `roots_of`; `Display` with roots; `same_type`/`is_subtype`/`unify` with
  design §3.9 **but, transitionally, ignoring links** (§6, until WP-C2):
  until WP-B substitutes parameter names in links at calls a written
  `proj(list)` would fail against an argument's `proj(squad)`, and until
  WP-C2 a lowered slot is a type variable bound to two lists' elements. Sound because fate links
  still decide every root check until WP-F. Every direct `==` on `Qual`
  or `Ty` (the derived `PartialEq`/`Hash` now include links) is audited:
  each either compares link-blind through a named helper during the
  ignore, or is shown not to meet links. So are the field-by-field
  comparers `same_claim` (~872) and `same_but_spelling` (~893), which would
  silently ignore a new field: once links count, link roots compare by
  `same_identity` (so `proj(str)` and `proj(parsing.str)` are one root).
  The audit covers indirect equality and hashing too: `position(|a| a ==
  ty)` (Kotlin mod.rs ~1419), `contains`, `dedup`, and maps or sets keyed
  by `Ty`/`Qual`. **It sorts every site into two classes**: *type
  relations* (subtyping, unification, overload fit), which become
  link-aware at WP-C2; and *representation decisions* in the IR builder,
  flow, obligations and backends (e.g. `narrowed_local`, ir/build/body.rs
  ~882; `retype_stmt` ~952, ~967; exprs.rs ~835 `declared != ty`, ~891,
  ~1600), which stay **link-blind** through a named helper
  (`same_repr`) until WP-J, which reviews each `same_repr` site (links
  change a representation on Rust from J on, e.g. a "one of" position's
  tag). Expected churn, not golden failures: backend refusal
  messages that print `{ty}` (Rust messages.rs ~151, Kotlin messages.rs
  ~82) show roots.
- **Keys and comparisons in the backends stay link-blind**: backends key
  on `Display` (Rust `path_key`, paths.rs ~114: `format!("{}",
  storage(..))`, and `storage` strips only top-level quals), so A2 adds a
  link-free key rendering (`Ty::key_display`) and a link-blind equality,
  and every backend key and type comparison uses them. **IR types carry
  their links** (design §3.8), with flow root ids erased on entry (links
  name parameters, slots, `RootParam`, or body locals by name), so nothing
  in a backend becomes per-binding. Until WP-J the backends read no links.
  **Gate for A2 and B**: Rust and Kotlin golden snapshots,
  `examples/*/{rust,kotlin}` and `lib/platform` byte-identical.
- Acceptance: `type?` shows written roots; union merge checker/run data
  (a join of two roots; an optional of a join); expected test churn in
  `//~ type[…]` and dump/hover/IR snapshots reviewed.
- **Checkpoint with the user**: a `salvo dump` of a few programs' types.

### WP-B — Value types carry links (main tree)

- At a call, **parameter types and the result type** substitute parameter
  names in their links by the arguments' places through
  `substitute_value_refs` (extended into `Qual.links` and struct `roots`),
  before arguments are checked against parameters; an argument that is no
  place (a temporary) substitutes its own type's links, or `None` when it
  is owned. Locator results, `for` elements, field reads through a
  projection, picks and joins get links (joins union them).
- Where a type does not say, links are filled from the existing fate-link
  inference (the bridge; WP-F inverts it).
- **Consistency check** (debug builds and tests): the roots of a value's
  type links must be **covered** by its fate links that are not `apart`
  (collapse keeps the list's link `apart` while the type drops it); a type
  root missing from the fate links is an internal error. The allowed
  interim direction: fate links may name more roots than the type
  (conservative), never fewer. A **slot link** (from WP-C2) and a
  `RootParam` link (from WP-E) are covered by a fate link to any parameter
  whose written type names that slot (or that parameter). Its clean run is WP-F's entry gate. **Rule
  for WP-C2 and WP-E**: wherever a package makes a type more precise than
  today's inference (a slot join `proj(squad, d)`, a fn value's
  `RootParam` result roots), it extends the binding's fate links from the
  type's links in the same package, with negative tests (write `d`, then
  use `pick`'s result: refused; change `ys`, then use `mk`'s `Pair`:
  refused).
- **What the IR carries**: IR types with their links (A2; flow ids
  erased), so chains, struct `Named.roots`, `RootParam` in callback types
  and which occurrence is a slot are all in the types. Beside them, each
  call node gets `root_bindings` next to `type_args`: slot → the link it
  was bound to and the argument indices it was bound from (several for a
  joined slot), built when slots reach the checker (WP-C1), read by the
  presentation pass and by WP-J. Links in IR types name body locals by
  their unique IR `Local` names (not source spellings, which can be
  shadowed); comparisons of IR links are by those names, since
  `same_identity` keys on flow ids the IR erases.
- `type!` compares links exactly from the end of WP-B on (if the user
  answers §8 Q3 that way).
- The transitional "ignore links" of WP-A **ends in WP-C2**, together with
  slots reaching the types: until then a lowered slot is a type variable
  bound twice (`eq(a: proj(?root) T?, b: proj(?root) T?)`, basic.sv ~311;
  `List(first: proj(?root) T, ...rest)`, list.sv ~182), which link-aware
  `unify` would refuse for elements of two lists.
- Acceptance: `type?` shows value roots after calls, joins, `for`; the
  consistency check clean over all test data.

### WP-C1 — Slot occurrences recorded, nothing else changes (main tree)

roots.rs's lowered AST is read by many checker sites (`TypeRef.from` at
check.rs ~11325–11397 `derived_sources` and the result-root check,
~23223 `proj-infer:struct-type-arg`, ~40276 `proj_roots_in`; deduce.rs
~1555 `proj_sources_of`; positions.rs `lower_param`/`lower_result`;
`check_proj_instantiation`; the IR builder's `FnDecl` fields), and
`unify` binds a slotted variable differently once it sees a `proj`
qual over it (check.rs ~34822–34866 strips the argument's projection
before binding the base). So C1 changes no type and no AST reader:
- roots.rs **keeps lowering** as today, and also keeps the **written
  signature** beside the lowered one in a **side table** keyed by the
  declaration (not on the AST `FnDecl`, whose Debug dump is the std parser
  snapshots), so later packages can read slots without un-lowering.
- The checker records, per fn, **where each slot occurs** (a slot
  occurrence map from the written signature) and, per call, the
  `root_bindings` (slot → the link it was bound to, from the argument
  places at the lowered opt-in's positions, and the argument indices).
- **The presentation pass** `present_slots_as_opt_in` (an opt-in IR→IR
  helper in `crates/salvo-backend`, run by both backends until WP-J) is
  created here as the identity, so later packages have the one place to
  keep the backends' input unchanged.
- **Gate**: Rust and Kotlin golden snapshots, `examples/*/{rust,kotlin}`,
  `lib/platform`, IR snapshots and std parser snapshots byte-identical;
  the IR dump does not print `root_bindings` until WP-C2 (a test-only
  query shows them). From C2 on, `root_bindings` come from the `^name`
  slot entries of the substitution, not from C1's positional reading.

### WP-C2 — Slots in the types, link-aware unification (main tree)

- **The switch**: `lower_type` reads the written signature (kept by C1) and
  lowers `proj(?r) T` to a projection qual with a `Ty::RootSlot` link and
  `It(?i)` to `Ty::RootedVar`; `unify` binds as design §3.4 (so `T :=
  Str` under `proj(?r) T`, not `proj(xs) Str`). AST readers of
  `TypeRef.from` (the C1 list) keep reading roots.rs's lowered AST until
  WP-D; C2 adds a gate: a grep of `\.from\b` over
  `crates/salvo-core/src` and `crates/salvo-syntax/src`, each
  signature-reading site listed as "reads the lowered AST until D" or
  "moved to types here".
- **The bare-`T` sweep** this switch requires (decided by points 6, 7 and
  14, no user call): **every bare `T` outside a callback, beside a slot
  over it, at any depth of a result or a parameter** is rewritten to
  `proj(?r) T` where it holds a stored element, and a callback's bare `T`
  stays (it lends the materialized element, point 6). "Callback" includes
  implicit fn parameters and groups (`?copy: (v: T) -> T`, `?eq`,
  `?to_str`). The list includes
  bodiless (`platform`/`intrinsic`) sites, which no body would refuse:
  element results (`insert_at` list.sv ~509, `remove_first` ~477,
  `remove_at` ~490, `remove_last` ~622; `emitted` iterator.sv ~88; the
  adaptors' `next`s seq.sv ~352 and siblings; map.sv `replace`/`remove`
  ~253, ~268), container results (the constructors list.sv ~182, ~206,
  `sort_by` ~1223, `sort`/`mut_sort` ~1252, ~1265, `slice` ~756–782), and
  others the grep finds. Stays owned on purpose: `partition` (~931, takes
  `?copy`). A site whose intent is unclear goes to the user (§5 step 5a).
  The list goes into the commit's COMPLETED entry.
- **The presentation pass** now does real work, limited to what a type map
  can restore: declarations, `type_args`, and the results of swept
  signatures with the locals bound from them, rewritten into today's shape
  from the slot types and `root_bindings` (kind included); after WP-E it
  presents a `RootParam` result root as today's fn type. **Expected churn,
  not restored**: a lambda passed for `(x: T)` now gets a parameter typed
  as the element (`Mut Player`), so its body's types and implicit
  selection at a slotted `T` (`?eq`, `?to_str`) change; this is the
  intended semantics (Rust already renders such a callback as taking the
  element, BACKEND_SPEC.rust.md ~1487–1491) and is owned by C2's
  reviewed-churn gate.
- **A slot binding carries the projection kind** with its links: the
  `Qualified` arm of `unify` (check.rs ~34822–34877) strips `proj` *and*
  `ref` from the argument before binding the base, so after the switch
  `T := Mut Player` for `hurt`'s elements and today's `ref` would be lost.
  A slot entry is (kind, link). **The kind is the subtyping join**: `ref`
  only when every occurrence bound from a non-`None` argument is `ref` with
  the same single root (their links compare equal by `same_identity`,
  chains included; `ref` args are the IR's container type and play no part
  here), otherwise `proj` (`ref <: proj`,
  types.rs ~1059–1072). This is **not** A2's nesting merge ("`ref` wins",
  for an outer `proj` read over a `ref` base): the two rules get separate
  helpers. The bound kind is written onto **result** occurrences only,
  then `demotes_position` applies as today; parameter occurrences stay
  `proj`, so each argument fits through `ref <: proj`. So the checker's
  `is_ref()` readers, the ref↔proj conversions and the IR builder's
  `has_ref`/`ref_container`/`set_container` (ir/build/refs.rs ~26–64) see
  what they see today, and a `ref` never names two containers.
- Root-slot entries in the substitution under a **separate key space**
  (internally `^name`, not `?name`, which fn binders use); a slot binds by
  join (union; `None` adds nothing), then each argument is checked against
  the substituted parameter type by subtyping (§3.9: read-only
  covariant, writable invariant). Collapse before binding.
- **The link ignore of WP-A2 ends here** (it is tied to join binding: a
  slot used twice, bound without joining under link-aware comparisons,
  would refuse `pick`, `eq`, `add`).
- `Ty::RootedVar` binds the type and `roots_of` it; a bare `Ty::Var`
  refuses a rooted type (`proj-type-var:rooted` from `roots_of`).
- Unifying `proj(?r) T` with a union whose arms are projections or `None`
  (`copy(get(xs, 0))`: `?r := {xs}`, `T := Str?`) and with a mixed
  `proj(xs) Str | Str`.
- The written override `root = x` as an explicit entry; a slot shared by a
  fn type and its enclosing signature.
- WP-B's rule: fate links extended from the type's links wherever the
  join makes the type more precise, with the negative tests.
- Acceptance: the design's §3.4 table as checker data (`pick`, the `add`
  cases); `copy` over optionals; `List<proj(?r) Linear X>` with `?r :=
  None`; a slot shared by a callback; the override; captures and root
  identity re-verified; `salvo dump`/`type?` of `get(hurt, i)`,
  `first(hurt)` and `remove_first(hurt)` identical to today's types apart
  from links, and the IR snapshot of a list-of-positions program unchanged
  apart from links; `pick(get(squad, 0), d, c)` is `proj(squad, d) Mut
  Player`, `pick(get(squad, 0), get(other, 0), c)` is `proj(squad, other)
  …`, a pick of two positions in one container keeps today's type (checker
  data, plus an IR snapshot); a run-data case on both backends writes
  through a pick across two containers (now a writable borrow from either). **Gate**: golden churn reviewed (the bare-`T`
  sweep changes std's signatures and so emitted code), run data green on
  both backends, the `.from` list complete.
- **Checkpoint with the user**: the slot examples shown with `type?`.

### WP-D — Retire what the lowering left (checker side; main tree)

- The AST readers of `TypeRef.from` on the C2 list move to types
  (positions.rs among them: unlowered, it would take `proj(?root) T` for a
  root and mark it a position); then
  roots.rs's lowering code and its opt-in recording, `SigPrint`,
  `keep_top` and the internal `canbe proj` opt-in (its `generic_canbe`
  readers, §1) go; `check_proj_instantiation` reads slots from types
  (`held`/`lent` from slot types); the presentation pass derives what it
  presented from slot types alone; `copy<T>(value: proj(?root) T) -> T` as
  written.
- **`iter fn` pass structs are rooted** (their roots are the parameters
  they walk), so expanded code has no rootless projection; the round-trip
  and print tests stop skipping `proj-type:rootless`. "The parameters they
  walk" are the `iter fn`'s lent non-scalar parameters. Consumers that bind
  them write `It(?i)`, which binds for real since WP-C2. **Consumer
  sweep**: grep `fn \w+<…It…>(… It,` across std, examples, run data and
  checker data (known bare-`It` consumers: seq.sv ~86, ~97; iter_fn.sv ~374
  `count_it`; linear/drive.sv ~29–64; groups.sv ~142–178; fate/proj.sv
  ~156; examples/iteration main.sv ~177, ~198; driving_a_generic_pass.sv
  ~29; drop_as_the_uniform_callback.sv ~39); list every call binding an
  `iter fn` over a lent non-scalar parameter; rewrite it to `It(?i)` or
  record it as an intended refusal (as iterators.sv's `sum_rootless`).
- Acceptance: the "no links matches any" wildcard gone; std, examples,
  modules/aws analyze clean; the shim's gate still byte-identical.

### WP-E — Fn types name their result's roots (main tree)

- `Ty::RootParam(i)` in fn types; fn types compare by index; a fn value's
  call substitutes argument places; fn value fit (`fn_value_at`,
  `types::fn_param_fits`); `FnDecl::ret_roots` read off the type.
- Lowering a fn type's parameter names: they shadow outer parameter and
  slot names inside the fn type (§8 Q2).
- The presentation pass presents a fn type's `RootParam` result roots as
  today's fn type, and Kotlin runs the fn value through it.
- Acceptance: R5's refused case (a fn value answering a view over two
  roots) checks; Kotlin runs it; Rust stays refused until WP-J.

### WP-F — Fate links take their roots from types (main tree)

*Entry*: WP-B's consistency check clean; no rootless projection qual left
anywhere except the type of an `is` test (`is proj Str`, which names an
arm of the value's own type; point 19), checked by an assertion.
- A binding's links take their root identities from its type's links;
  precision fields (path, `crosses`, `elem_idx`, `views`, `at`, `apart`)
  stay. positions.rs's default result lends and `[proj-infer]`'s
  result-root inference retire (its position/borrow marking stays);
  link-level collapse and the list link kept `apart` retire (collapse is a
  normalization).
- WP-H's `proj?`/`proj!` switch to roots from types.
- Gate: the meaning sweep (every run-data and checker-data program checks
  as before) before the suite; and a list of every binding whose fate
  links lose a root that is not `apart` (the "covered-by" slack let fate
  links name more roots than the type), each reviewed.

### WP-G — No name-keyed rules (main tree; checker and Rust together)

- "Hands out places in its view's roots" read off a signature whose result
  is rooted in its view parameter's slots, computed **once by the checker
  and stored as an IR `FnDecl` fact** (`hands_out_places`), read by
  `answers_places_in_roots` **and** by every Rust site now keyed on a
  name: `body.rs` ~1360
  (`iter_places`), ~3778 (`enumerate_positions`: `next`/`enumerate`);
  `rooted.rs` ~426 (`positioned_walks`), ~608, ~859, ~875 — in one
  commit, so checker and emitter agree.
- Gate: a grep over `crates/salvo-core/src` and
  `crates/salvo-backend-rust/src` finds no comparison of a function's name
  with `"next"` (or any fn name) in projection code.

### WP-J — One hidden root parameter per slot on Rust (backend; after E and G)

- Slots read from the IR's types (links, `RootParam` included) and the
  calls' `root_bindings`; one hidden parameter per slot; a slot lying
  within another gets none; P4b's iterator bundle (`bundle.rs`) replaced;
  the presentation pass removed (Kotlin reads links link-blind from then
  on); backend keys stay link-blind where Rust types do not depend on
  roots. Decide `FnDecl::borrows`/`ref_anchors`/`view_anchors`/
  `ret_roots` and `Field.root_slots`: derived from types or removed.
- Kotlin: renders no links (it keys link-blind).
- Updates docs/compiler/Projection-Rendering.md and Projections.md's
  backend section (the bundle text, ~2198–2257) in this package.
- Acceptance: run data that is Kotlin-only for Rust reasons flipped where
  it now renders; WP-E's fn-value case runs on Rust.

### WP-I — Platform functions emitted like any other function (backend)

- The host gets the Rust ABI a Salvo function of that signature gets
  (hidden roots, positions, `Proj`/`ProjMut`) and is trusted;
  `wrap_host_callbacks`, `HostPos`, `host_positions`,
  `platform-proj:salvo-root` and `platform-proj:concrete-element` retire;
  std's Rust host functions with callbacks (`list.rs` `sort_by`,
  `search_sorted_by`, `insert_sorted_by`; set/map functions taking
  `?hash`/`?eq`) resolve through it. Platform-handler members follow the
  same rules. Kotlin unchanged.
- Takes the open `rs-pos-list:host` / `remove_first(hurt)` items.
- Regenerates `lib/platform` (`the_checked_in_host_project_is_current`),
  `examples/*`, `modules/aws`, and runs `modules/aws/check.sh`.
- Rewrites Projections.md's "Platform functions" (~2089: "never resolves
  a projection") in this package.
- **Checkpoint with the user**: the host ABI as user host code sees it
  (one example host function), before it is built.

### WP-M — The writable walk without the O(n) copy (backend)

- `next` over an owned list answers a position from `at`; over a list of
  positions it copies the stored position out; one element shape.
  `rooted.rs` `positioned_walks`, `walk_positions`; runtime/seq.rs.

### WP-K — `T !canbe Mut` (main tree; after WP-D)

- Parser (`parse_generics_all`), the constraint in check.rs (instantiation
  and propagation, as `canbe linear`), its `generic_canbe` readers (§1),
  linear.rs propagation, print.rs, LSP hover; std keyed containers
  (`set.sv`, `map.sv`, `sorted.sv`); retire `col-key-place:writable`
  ([col-key-place]); docs Generics-and-Aliases.md.
- After WP-D because both touch the `generic_canbe` data.

### WP-L — A write drops the written value's own state qualifiers (main tree; after WP-G)

- `s.hp = -1` drops `Healthy` on `s`, on an element handle and on the
  root's element type (`record_mutation`, `mutate_link`,
  `drop_state_quals`). After WP-F/G because WP-F reworks those functions.
- Sweep: std, examples, modules/aws, run data for programs that relied on
  a qualifier surviving a field write; list them.

### WP-N — Point 17 (after G, J and M)

- Container `Iter` instances (`List<E> : Iter<self, ListIter<E>(self),
  proj(self) E>` and the others), generic `for x in c` over sources;
  takes the two test files from `wip/point17`
  (`check/places/iterators.sv`, `run/iteration/iterating_generically.sv`)
  and re-expresses that branch's roots.rs rule (implicit-group variables
  opted in) as instance binding; the roots.rs diff itself does not apply,
  WP-D having deleted the lowering. After M because both touch std
  iterators and `rooted.rs`/`runtime/seq.rs`.

### WP-P — What is left of the documentation

- The docs/language pages, LANGUAGE_SPEC rules, backend specs, std doc
  comments and compiler comments (`canbe proj`) no earlier package
  covered; Projections.md checked against what was built; this file and
  ROOTS_IN_TYPES.md retired. Fresh nextest and `modules/aws/check.sh`
  before handover.

## 4. Sequencing and parallelism

```
P0 ─ H ─ A1 ─ A2 ─ B ─ C1 ─ C2 ─ D ─ K ─ E ─ F ─ G ─ L ─────── N ─ P
                                              └ J ─ I ─ M ┘   (backend lane)
```

- **Critical path**: H → A1 → A2 → B → C1 → C2 → D → E → F → G (K sits between
  D and E; it touches `generic_canbe`, which D has just reworked).
- **One parallel lane only, the backend lane** (J → I → M), and only
  after G. It touches mostly `crates/salvo-backend-rust` and std host
  files, but also core files: `check.rs` and `salvo-syntax/src/messages.rs`
  (I's `platform-proj:*` retirement), `ir/nodes.rs` (J's `FnDecl` fields)
  and the IR builder. WP-L edits `check.rs` at the same time, so the lane
  rebases onto L before committing J and I. K and L stay in the main tree:
  K shares `generic_canbe` with D; L shares `mutate_link` with F.
- **The backend lane's worktree lives under `target/`**
  (`git worktree add target/wt-backend`), not tmp/, so AGENTS.md's "empty
  tmp/ after every commit" rule needs no exception; it builds into its own
  target directory (`CARGO_TARGET_DIR=target/wt-backend-target`), logs time
  to the main `tmp/timelog.txt` (area names prefixed `backend:`), and is
  removed with `git worktree remove` + `git worktree prune` when the lane
  merges.
- **Merging**: the lane rebases onto main between core packages; a merge
  never happens in the middle of a package. **Generated files are never
  merged**: after every rebase the merging agent regenerates
  `lib/platform`, `examples/*` and `modules/aws` and commits the result
  with the package it belongs to.
- **Never `cargo clean` while the lane is live** (AGENTS.md's debris reset
  deletes `target/`, the lane's worktree with it); the lane's own target
  directory has its own stamp cache and warm-kotlinc servers, so its first
  suite is cold and starts extra JVMs. Full suites in the two trees
  are staggered (two at once double each other's wall time, and a second
  tree costs a ~3-minute cold build and several GiB of disk).
- **Timings**: AGENTS.md's table says ~68s warm nextest; the last runs
  measured 2m39–3m23 after core/std/runtime changes. Each package records
  its measured times; drift past ~100s is flagged in the report, not
  silently absorbed.

## 5. How each package is run (the reusable process)

1. **Plan before code.** A plan document like this one: starting state; a
   code map verified by grep (file:line); a traceability table from
   decisions to packages; packages with entry and exit gates, grep checks
   and named acceptance tests; a dependency graph; a transitional list
   with an owning package per item; risks; a status table; retirement.
2. **Review the plan** with a reviewer agent until it agrees, then the
   user approves it. Any new language-surface question goes to the user
   before code (§8), never decided inside a package.
3. **One sub-agent per package**, its prompt carrying the package's
   section verbatim, the design sections it builds, the standing rules
   (explicit-path staging, never push, untouched paths, tmp/ hygiene,
   worktree rules), the code map and the transitional list. The agent
   keeps resumable notes in its own file, `notes/<WP>.md` (one per
   package, so two trees never edit one file; outside tmp/ because tmp/
   is emptied after every commit; `notes/` is added to .gitignore in the
   first commit; the orchestrator folds them into §7 and deletes them when
   the package lands), and commits only green states.
4. **Review each package's diff** with a reviewer agent before the suite;
   fixes before the suite.
5. **If a package cannot go green**: no commit; the in-flight notes say
   where it stands; the working tree is kept, or committed on a local
   `wip/<WP>` branch, for the next agent or the user.
5a. **A language question found mid-package**: stop, write the notes,
   keep the tree, ask the user; never decide it inside the package.
6. **The orchestrator** updates §7's status, merges the lane, empties
   tmp/, prunes worktrees, records measured timings, stops at the
   checkpoints, and reports per package.
7. **Rules a parallel lane changes** are listed with the user's approval
   (here: none, given the worktree under target/ and "never `cargo clean`
   while a lane is live").

## 6. Transitional items (each with its owning package)

| Item | Introduced | Removed by |
|---|---|---|
| A bare type variable beside a slot stands for the projection ("opted in whole") | P1 | WP-C2 (the switch and the bare-`T` sweep) |
| roots.rs lowering of the AST (read by the `.from` sites); its opt-in and `derived_return` recording; `It(?i)` lowered to the opt-in; `keep_top`; `SigPrint` | P1 | WP-D |
| `iter fn` pass structs keep rootless borrows; round-trip/print tests skip `proj-type:rootless` in expanded code | P2a | WP-D |
| Comparisons ignore links: `==`/`Hash` on `Ty`/`Qual` read neither `Qual.links` nor `Named.roots` (so do `same_claim`, `same_but_spelling`, `same_type`, `is_subtype`, `unify`); the classified site list is in COMPLETED.md's WP-A2 entry | WP-A2 | WP-C2 (type relations; the checker-fact sites reviewed there) |
| Representation decisions link-blind through `types::same_repr`/`same_repr_tys` (IR builder `narrowed_local`, `retype_stmt`, exprs, erase, actors; Rust paths/body arm maps; Kotlin arm maps) and keyed by `Ty::key_display` (Rust `path_key`, `shapes`) | WP-A2 | WP-J (reviews each site) |
| A temporary argument's projection is rootless (`get(names(), 0)` is `proj Str`), not `proj(None) T` = `T`: the backends represent a borrow of a temporary from the type today | WP-B | WP-F (its entry gate: no rootless qual; the borrow needs its own fact) |
| A declared fn as a value, an effect member as a fn type, and a call through a fn value whose contract does not name a parameter leave result roots naming the fn's own parameters unsaid (rootless) (`unsay_own_param_roots`, `fn_value_result`) | WP-B | WP-E (`RootParam`) |
| The bridge: a binding's unsaid roots (rootless projection, unsaid view roots) filled from its fate links (`fill_unsaid_roots`); expression types are not filled | WP-B | WP-F (fate links from types) |
| The consistency check asks of a written (named) root only that it names a local in scope, skips parameters and lambda parameters, and covers a `for` element by its pass's roots (`check_link_coverage`) | WP-B | WP-F (revisits each exemption) |
| IR links renamed to IR local names (a narrowing alias to its storage) only where `Lower::ty_of` reads a type (`local_links`), by resolving the spelling in scope, not by the checker's binding id; written types and declaration tables keep the source spelling | WP-B | WP-J |
| A projection qual with no links (a lowered slot) matches any links | WP-A2 | WP-D |
| Presentation pass (`salvo-backend`) showing both backends the old shape | WP-C1 | WP-J |
| `root_bindings` read positionally from the written signature and the argument types (`record_root_bindings`, `slot_link_at`), not through fn types, union arms or qualifier arguments; none for stamped declarations, `iter fn` expansions, or a call naming a defaulted parameter that writes a slot | WP-C1 | WP-C2 (from the `^name` slot entries of the substitution) |
| `proj?`/`proj!` read roots from fate links (`ir::flow` `Walker::probe` over `use_links`; positions in a root are the link's path, so `get(xs, 0)` reports `xs`, not `xs at [?]`) | WP-H | WP-F |
| `Ty::RootedVar` not yet recognized by the `matches!(…, Ty::Var(_))` / `if let Ty::Var(..)` tests and the tuple matches of `unify`, `spec_cmp` (types.rs) and `tys_match_renamed` (single-type matches and the type-variable walkers already treat it as a variable) | WP-A1 | WP-C2 |
| 25 compiler comments saying `canbe proj` | P1 | WP-P |

## 7. Status

| WP | Lane | Entry gate | Status | Commit |
|---|---|---|---|---|
| P0 | — | user approves the plan | done (branch `wip/point17`; WIP.md retired; lands with H) | |
| H | main | P0 | done | 9eb64e64 |
| A1 | main | H | done | 91f54282 |
| A2 | main | A1; **stop: user checkpoint after** | done (user checkpoint passed) | ab35fc26 |
| B | main | A2 | done | 22997776 |
| C1 | main | B | in progress | |
| C2 | main | C1; **stop: user checkpoint after** | todo | |
| D | main | C2 | todo | |
| K | main | D | todo | |
| E | main | K | todo | |
| F | main | E; consistency check clean; no rootless qual | todo | |
| G | main | F | todo | |
| L | main | G | todo | |
| J | backend | E, G; rebased onto L before commit | todo | |
| I | backend | J; **stop: user checkpoint before** (host ABI) | todo | |
| M | backend | I | todo | |
| N | main | G, L, J, I, M | todo | |
| P | main | all | todo | |

## 8. The user's answers (2026-11-21)

1. **Slot names that clash**: refused at the declaration
   (`proj-root-slot:name-clash`); "the user has sufficient means of
   renaming things". Built in WP-C2 (where slots reach the types).
2. **Fn-type parameter names** shadow outer parameter and slot names inside
   the fn type ("they're not actually used by the function, so there's no
   shadowing that could confuse a user"). Built in WP-E.
3. **`type!` with projections**: exact on links, and a rootless `proj` is
   refused there. Built at the end of WP-B (exactness) and WP-C2 (rootless
   refusal, with slots in the types).
4. **The process** (§5), the single parallel lane and the `wip/point17`
   branch: approved. §5 is lifted into AGENTS.md "Large changes".

## 9. Review history

Eight review rounds by a reviewer agent (2026-11-20) found 24, 13, 4+10,
2+5, 3+3, 1+5, 1+5 and 0+2 issues (blocking + non-blocking from the third round on);
all are folded into this revision. The main changes they forced: links in a
`Qual.links` field and one projection qual per type (`proj`/`ref`); every
`match` over `Ty` reviewed for fallback arms; link-blind comparisons until
WP-C2 and link-blind representation decisions (`same_repr`); IR types
carry links (flow ids erased) with call `root_bindings`; a presentation
pass in `salvo-backend` keeps both backends' input unchanged until WP-J;
WP-C split into C1 (slot facts, byte-identical) and C2 (the switch, the
bare-`T` sweep, slot kinds by the subtyping join); the fate-link coverage
rule and its extension in C2/E; `hands_out_places` as an IR fact; the
backend lane as the only parallel lane, its worktree under target/. The
round-by-round findings and responses are in `notes/roots-plan-reviews.md`
(not committed).
