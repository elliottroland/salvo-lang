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

Revision 9 (2026-11-21): **generics bind projections** (ROOTS_IN_TYPES.md
§5, the user's direction of 2026-11-21). H, A1, A2, B, C1 and C2's first
slice are built; §10 says what the change does to the rest: C2 becomes
the switch alone (with the result-side sweep, answer 5, and Q-G7/Q-G8's
bindings); a new C3 makes type variables bind projections, with the
handler refusal, the closure links and an interim Rust refusal, under a
byte-identical gate; D keeps its consumer sweep for Rust only; J gains
call-site callbacks, generics over how a `T` is held and a narrowed
interim refusal; and two new packages, S (Q-G1, std's slots reduced to
§5.4's criterion, adaptors rooted) and Q (fn values hold the roots their
types name), follow the backend lane.

## Summary for approval

- **Order**: P0 → WP-H (`proj?`/`proj!`) → A1, A2 (the representation) →
  B (value types carry links) → C1, C2 (slots in the checker, link-aware
  unification) → C3 (type variables bind projections) → D (retire the lowering)
  → K (`T !canbe Mut`) → E (fn types name result roots) → F (fate links
  from types) → G (no name-keyed rules) → L (writes drop own state
  qualifiers) → S (std's slots per §5.4) → Q (held roots) → N (point 17)
  → P (docs). A backend lane J → I → M (per-slot roots and generics over
  projections on Rust; platform functions like any function; walk without
  O(n) copy) runs beside L after G; S and Q follow it.
- **Hard stops with the user**: after A2 (types dumped), after C2 (slot
  examples), before I (the host ABI), and any language question found
  mid-package; ROOTS_IN_TYPES.md §5.8's answers before C2 resumes.
- **Questions before P0**: §8. **Questions before C2 resumes**: ROOTS_IN_TYPES.md
  §5.8.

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
| Slot lowering | `crates/salvo-syntax/src/roots.rs`, run by `desugar::lower_module` (desugar.rs ~1526); `print.rs` `SigPrint`; `print_tests.rs` ~152 | `T in ?r` → `T canbe proj` |
| `Ty` walkers | `check.rs` `substitute_known` (~35229), `substitute_vars` (~35526), `substitute_effects` (~35623), `subst_slot_refs` (~1139), `substitute_value_consts` (~36668), `substitute_value_refs` (~36695); `ir/build/body/exprs.rs` `subst_vars` (~3786); `ir/build/actors.rs` `subst_ty`; Rust `decls.rs` `subst_ty` (~1814); Kotlin `subst_ty_raw` (~2747); types.rs map/`mentions_var` | several end in `other => other.clone()` |
| Unification | `check.rs` `unify` (~34648; fn binders ~34756–34766), `unify_union_arms` (~34591), `unify_effect_row` (~35124) | type variables and fn binders, one map |
| `canbe` readers | `generic_canbe`: message.rs, refine.rs, linear.rs, comptime.rs, erase.rs, decl_id.rs, unique_shape.rs, resolve.rs, `ir/build/decls.rs` (~156–699: `TypeParam.canbe_proj`, `ir/nodes.rs` ~152), `check_cache.rs` (~1255–1444), `lsp.rs` (~4349, ~4522, ~4652); `check.rs` `check_proj_instantiation`, `proj-type-var:rooted` (~16832) | `canbe proj` opt-in (lowered) and `canbe linear` |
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
| 11-18 pt 1: every projection type names its roots; `T in None` is `T` | built in P1/P2a (refusals); representation WP-A |
| pt 2: `in (a | b)` "one of"; chains; collapse | WP-A (normalization, union merge) |
| pt 3: materializing; three ways to get a value | built (lend, `copy`); collapse WP-A/WP-F |
| pt 4: plain parameter lends, `in r` parameter holds | built; re-verified by WP-C2 tests |
| pt 5: explicit root parameters, slots, one name one slot, `root = x` | WP-C2 (slots, override), §8 Q1 (name clashes) |
| pt 6: fn types follow the same rules; captures | WP-C2 (shared slot fn type ↔ signature), WP-E (result roots), captures re-verified in WP-C2 tests |
| ~~pt 7: type variables never bind projections~~ **reversed 11-21** (design §5): type variables bind any type, `T in r` invariant with `T`; `canbe linear` stays | WP-C3 (free binding; `proj-type-var:rooted`/`held` retire), linear case WP-C2 tests (`List<Linear X in ?r>` with `?r := None` keeps elements in place) |
| pt 8: independence; root identity at a call; temporaries | built (P2a/R4); re-verified WP-C2 |
| pt 9/18 + 11-20: writes drop state qualifiers; dependent claims stripped | built (P3); the written value's own qualifiers WP-L |
| pt 10: element reads as chains | WP-A/WP-B |
| pt 11: mixed values, owner rule | built (R2/R3); kept through WP-B (union merge must not merge a mixed `Str in xs \| Str`) |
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
| 11-21: the binding of bare `x: T` occurrences: lend only where a non-bare occurrence bound `T` owned, else join, an owned place standing for its place (§5.2; Q-G1) | WP-S (after Rust renders it; C2 and C3 keep today's lend) |
| 11-21: a generic body never resolves a `T`; callbacks built where `T` is concrete (§5.3, §5.7) | WP-C3 (checker: nothing to do but free binding), WP-J (Rust call-site callbacks, a place trait designed in J0, not today's `Proj`) |
| 11-21: held and handed roots; a fn value holds its type's concrete roots and its captures; the view rule throughout (§5.4) | WP-Q |
| 11-21: fn types put roots on their parameters, `(x: T in ?l) -> Bool`; a slot of the enclosing signature is the same slot there | WP-C2 (shared slot, already in C2), WP-J (a closure bound at a slotted fn-type parameter takes the root) |
| 11-21: when a signature writes roots (§5.4 rules 1–3); std adaptors declare their source's root (Q-G4) | WP-S |
| 11-21: escape: actors closed (verified by review 9.1), handlers' type arguments (§5.5; Q-G5) | WP-C3 (the handler refusal as answered; the actor negative case) |
| 11-21: a fn value holds every concrete root its type names, not only its captures (§5.4; Q-G6) | WP-Q |
| 11-21: `map`'s callback result slot unnecessary at the end state (§5.6; Q-G3) | WP-C2 builds answer 5 as decided; WP-S drops it |
| 11-21: `It(?i)` binds the type's own roots (Q-G7) | WP-C2 (the `RootedVar` binding) |
| 11-21: a slot pattern against a mixed union binds arm by arm (§5.6; Q-G8) | WP-C2 |
| 11-21: a `use` holds what its handler's constructor arguments hold (§5.5) | WP-Q |
| 11-21: by-name capture handed when its root is handed through a parameter slot — **parked** | ROADMAP "Recorded, not scheduled" (WP-C2's commit) |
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
  chains merged link by link), so `Str in a | Str in b` is `Str in (a | b)`; a mixed `Str in xs | Str` stays two arms.
- `roots_of`; `Display` with roots; `same_type`/`is_subtype`/`unify` with
  design §3.9 **but, transitionally, ignoring links** (§6, until WP-C2):
  until WP-B substitutes parameter names in links at calls a written
  `in list` would fail against an argument's `in squad`, and until
  WP-C2 a lowered slot is a type variable bound to two lists' elements. Sound because fate links
  still decide every root check until WP-F. Every direct `==` on `Qual`
  or `Ty` (the derived `PartialEq`/`Hash` now include links) is audited:
  each either compares link-blind through a named helper during the
  ignore, or is shown not to meet links. So are the field-by-field
  comparers `same_claim` (~872) and `same_but_spelling` (~893), which would
  silently ignore a new field: once links count, link roots compare by
  `same_identity` (so `in str` and `in parsing.str` are one root).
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
  today's inference (a slot join `in (squad | d)`, a fn value's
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
  bound twice (`eq(a: (T in ?root)?, b: (T in ?root)?)`, basic.sv ~311;
  `List(first: T in ?root, ...rest)`, list.sv ~182), which link-aware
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

*Revision 9 (review 9.3 B14)*: C2 is the switch alone, with no change to
what type variables bind; free binding is WP-C3, so each package's gate can
be read on its own (C2's is the sweep's golden churn; C3's is
byte-identical goldens and examples). **[proj-type-var] keeps working in
C2** off roots.rs's lowering, as it does today.

- **The switch**: `lower_type` reads the written signature (kept by C1) and
  lowers `T in ?r` to a projection qual with a `Ty::RootSlot` link and
  `It(?i)` to `Ty::RootedVar`; `unify` binds as design §3.4 (so `T :=
  Str` under `T in ?r`, not `Str in xs`). AST readers of
  `TypeRef.from` (the C1 list) keep reading roots.rs's lowered AST until
  WP-D; C2 adds a gate: a grep of `\.from\b` over
  `crates/salvo-core/src` and `crates/salvo-syntax/src`, each
  signature-reading site listed as "reads the lowered AST until D" or
  "moved to types here".
- **The bare-`T` sweep, result side** (revision 8's, kept; review 9.1 B1):
  a slot pattern destructures one level (design §5.2), so a bare `T` beside
  a slot over it is the **element type**, and a result that answers the
  place must write the slot. **Every bare `T` outside a callback, beside a
  slot over it, at any depth of a result or a parameter** is rewritten to
  `T in ?r` where it holds a stored element; a callback's bare `T` stays
  (it lends the materialized element, point 6). "Callback" includes
  implicit fn parameters and groups (`?copy: (v: T) -> T`, `?eq`,
  `?to_str`). The list includes bodiless (`platform`/`intrinsic`) sites:
  element results (`insert_at` list.sv ~509, `remove_first` ~477,
  `remove_at` ~490, `remove_last` ~622; `emitted` iterator.sv ~88; the
  adaptors' `next`s seq.sv ~299, ~352 and siblings, and their constructors'
  results ~385; map.sv `replace`/`remove` ~253, ~268), container results
  (the constructors list.sv ~182, ~206, `sort_by` ~1223, `sort`/`mut_sort`
  ~1252, ~1265, `slice` ~756–782), and others the grep finds. Stays owned
  on purpose: `partition` (~931, takes `?copy`). A site whose intent is
  unclear goes to the user (§5 step 5a). The list goes into the commit's
  COMPLETED entry. **Answer 5 is built too** (review 9.2 B6: with the
  result-only slot left alone the body's `Mut List<U>` does not fit `Mut
  List<U in u>`, and dropping the slot instead would turn
  `run/deductions/a_capture_rooted_projection_clone_free.sv` into a Rust
  refusal): `f: (T) -> U in ?u` in `map`, `mapping` (its `next`,
  `detach`), `to_map`, `map_by`, `mut_map_by`, `set_by`, `mut_set_by`, as
  the branch has it. WP-S later removes the slots design §5.4 does not
  need, these included.
- **The presentation pass** (created in C1): a type variable **written
  under a slot** and bound to a projection is presented as today's opt-in
  (as the branch's present.rs does); it also restores declarations,
  `type_args`, and locals bound from slotted results into today's shape
  from the slot types and `root_bindings` (kind included); after WP-E it
  presents a `RootParam` result root as today's fn type. **Expected churn,
  not restored**: a lambda passed for `(x: T)` beside a slot over `T` now
  gets a parameter typed as the element (`Mut Player`), so its body's
  types and implicit selection at a slotted `T` (`?eq`, `?to_str`) change;
  this is the intended semantics (Rust already renders such a callback as
  taking the element, BACKEND_SPEC.rust.md ~1487–1491) and is owned by
  C2's reviewed-churn gate.
- **Salvage from `wip/WP-C2b`** (91c88875, `git cherry-pick -n`; the branch
  name predates WP-C3 and is unrelated to it): keep it whole — the switch,
  `ENCLOSING_SLOTS`/body slots (Q-A), `keep_lowered`, `strip_slot_proj`,
  `learn_next_elems`, the slot-binding and struct-root unification, the
  presentation pass's `unslot`/`present_calls`, `bind_slots`,
  `proj-root-slot:writable-element`, the std sweep and answer 5's edits.
  The test-data sweep is **re-triaged, not dropped**: notes/WP-C2.md's
  failure list is re-run, and each remaining bare-`T` site in test data is
  swept as std is.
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
- `Ty::RootedVar` binds the type and the type's **own** roots (Q-G7: a
  struct's declared roots, a projection's outermost link; `roots_of` if the
  user keeps point 14; `root_binding_tests.rs` ~108's comment follows).
- **A slot pattern against a union** (`copy(get(xs, 0))`: `?r := {xs}`, `T
  := Str?`) and **against a mixed union binds arm by arm** (Q-G8; design
  §5.6). The `(kind, link)` slot entry above cannot rebuild a mixed
  argument (review 9.3 N14: from `?r := {names}`, `T := Str` the pattern
  would rebuild `Str in names`), so a slot pattern matched against a
  union records **one entry per arm** (the arm's kind and link, `None` for
  an owned arm) beside the joined entry, and substitution rebuilds an
  occurrence of that pattern arm by arm; the joined entry serves every
  other occurrence. The presentation pass presents a per-arm binding as
  today's opt-in over the whole union (today's `(Str | Str) in names`
  shape).
- The written override `root = x` as an explicit entry; a slot shared by a
  fn type and its enclosing signature.
- WP-B's rule: fate links extended from the type's links wherever the
  join makes the type more precise, with the negative tests.
- Acceptance: the design's §3.4 table as checker data (`pick`, the `add`
  cases); `copy` over optionals; `List<Linear X in ?r>` with `?r :=
  None`; a slot shared by a callback; the override; captures and root
  identity re-verified; `salvo dump`/`type?` of `get(hurt, i)`,
  `first(hurt)` and `remove_first(hurt)` identical to today's types apart
  from links, and the IR snapshot of a list-of-positions program unchanged
  apart from links; `pick(get(squad, 0), d, c)` is `Mut
  Player in (squad | d)`, `pick(get(squad, 0), get(other, 0), c)` is `… in (squad | other)`, a pick of two positions in one container keeps today's type (checker
  data, plus an IR snapshot); a write through a pick across two containers
  is refused with its own message (user, 2026-11-21: a write through
  several roots is refused until WP-J can render a "one of" position, since
  a writable borrow of both would make a mere read of either end it), and
  a read of `squad` between two uses of such a pick stays valid;
  a `map` collecting projections and a mixed union through answer 5's slot
  and `copy(Str in xs | Str)` answering `Str` (Q-G8), `remove_first`
  over a list of mixed values keeping both arms; `It(?i)` over `iter(hurt)`
  binding `{hurt}` (Q-G7); `to_set(filter(units, …))` and `tally_set`
  still `col-key-place:writable` (col-key-place reads the instantiated slot
  pattern, C3's bullet). Run-data cases on both backends. **Gate**: golden
  churn reviewed (the sweep and answer 5 change std's signatures and so
  emitted code), run data green on both backends, the `.from` list
  complete.
- ROADMAP gets, in C2's commit: the parked handed-capture extension; the
  existing defects found by reviews 9.1–9.3 (generic handler state holding
  a projection; a handler's constructor arguments not held by its `use`; a
  mixed union bound to a bare `T` failing rustc E0282 (WP-J0); a lambda
  added to a `Mut List<() -> Str>` failing rustc E0308 (unowned: no
  package here touches it); a `use` of a generic handler with an implicit
  inside a generic body failing rustc E0277/E0599 (unowned); a returned
  closure over a consumed projection, `later`/`stash` without a later
  write, failing rustc (WP-J clause (2)), and its non-generic form `fn
  later(x: P, f: (x: P) -> Str) -> () -> Str => !x { return () -> f(x) }`
  failing rustc E0277 (unowned); a capturing lambda stored in a container
  not held by it (WP-Q)), each with its repro and owning package.
- **Checkpoint with the user**: the slot examples shown with `type?`.

#### C2, third part — link-aware type relations (added 2026-11-21)

C2's first two commits (1f12676b, 3a4a319b) built every bullet above
except "The link ignore of WP-A2 ends here". This part ends it:
- **Type relations read links** (design §3.9): `is_subtype`, `same_type`,
  `unify`, overload ranking (`spec_cmp`, `arms_cmp`) and
  `tys_match_renamed`, through explicit link-aware helpers; the derived
  `==`/`Hash` on `Ty`/`Qual` stay link-blind (keys, maps, sets: A2's
  classes "keys" and "representation decisions" are untouched, `same_repr`
  stays). Links compare by `same_identity`. Read-only targets covariant,
  writable invariant in the element, links `X in a <: X in (a | b)` and
  nothing else; a slot or `RootParam` link inside a signature compares by
  name.
- A2's class "checker facts and narrowing bookkeeping" is revisited site by
  site (COMPLETED.md's WP-A2 entry; the package notes' list): each stays
  link-blind or becomes link-aware, with the reason in the notes.
- The `root = x` override is checked by §3.9's subtyping instead of
  equality (§6 row), and taken at effect-member calls too.
- Acceptance (checker data): `let a: Mut Player in squad = get(other,
  0) ?: …` refused (the root mismatch); an `in a` value at an `in (a | b)`
  parameter fits and the reverse does not; a writable `Mut List<X in a>` refuses a `X in b` element and a read-only `List<X in (a | b)>`
  takes a `List<X in a>`; `type!` exactness unchanged; an overload
  chosen by roots is not introduced (no overload ranks on links).
- **Gate**: goldens, `examples/*/{rust,kotlin}`, `lib/platform`,
  `modules/aws` byte-identical (relations change which programs check, not
  emitted code); every run-data program runs as before; checker-data churn
  reviewed, each changed annotation explained in the commit's COMPLETED
  entry.

### WP-C3 — Type variables bind projections (main tree; after C2)

Design §5.2. **Gate: Rust and Kotlin goldens, `examples/*/{rust,kotlin}`
and `lib/platform` byte-identical**, and every run-data program that runs
today still runs on both backends; what changes is which programs check.

- `unify` already binds a bare `Ty::Var` freely; the refusals applied
  after it retire, **and only they** (review 9.4 B16): the `rooted`
  refusal (check.rs ~16827–16833), the `held` refusal (~16842–16845) and
  the definition-time refusal of passing a slotted body's `T` to a generic
  that does not opt in (the same `held` path, reached through
  `own_proj_generics`), with the messages `proj-type-var:rooted` and
  `proj-type-var:held`. **Stay**: `ty_is_or_holds_projection` and
  `own_proj_generics` (also read by [proj-write-claims]'s
  `mutate_lent_links` ~20989, the `for`-element position promotion in a
  slotted body ~30591, the handle-write test ~20807, `stored_view` ~15322,
  `note_stored` ~16962, types.rs ~1522), the `send(reply: Reply<T>, …)`
  projection refusal (~16838, design §5.5 relies on it), the lend checks,
  `proj-type-var:canbe-proj` (the parse refusal of `canbe proj`), and
  col-key-place (next bullet).
- **col-key-place:writable reads the instantiated pattern** (review 9.4
  B15): it reads `subst[var]` (check.rs ~16852–16857), which C2 makes the
  element under a slot (`to_set<T>(list: List<T in ?root>, …)` binds `T
  := Mut Unit`) and which C3's `if !opted { held; return }` gate skipped
  for unslotted variables. **C2** checks the instantiated slot pattern
  (`T in ?root` with its slot entry), so `to_set(filter(units, …))`,
  `Set(...)`, `set_by`, set `add`, the map constructors' `K` and
  `check/platform/boundary.sv` ~74–76 (`tally_set`) stay refused; **C3**
  runs the check for every type variable, with no `opted` gate, so an
  unslotted `keyed<T>(xs: List<T>, ?hash, ?eq) -> Set<T>(?hash, ?eq)` over
  `hurt` stays refused. WP-K replaces it with `T !canbe Mut`. In C2 the
  earlier `continue` (~16835) reads the same instantiated pattern, which
  comes from the lowered `Ty` signature (or C1's side table), not from
  `decl`, the roots.rs-lowered AST that has no slot.
  LANGUAGE_SPEC [proj-type-var] and Projections.md's "Projections and
  generics" / "Type variables and roots" state the new rule (S rewrites
  their std examples).
- [proj-generic-lend] **stays as it is**: a bare kept `x: T` still lends a
  projection and binds `T` to the projected type. Q-G1's binding of bare
  occurrences moves to **WP-S**, after Rust renders generics over
  projections: done here, it would turn programs that run on Rust today
  (`show(get(xs, 0) ?: …)`, `T := Str`, lent) into Rust refusals. (A
  consumed bare `x: T` that nothing else binds already binds the
  projection today, review 9.3 B13: `take`/`drop` over `get(xs, 0)` run on
  Rust; nothing changes there.) `proj-generic-lend:writing-callback` and
  `:not-writable` stay (Q-G2).
- **Rust's interim refusal `rs-generic-proj:unsupported`** (a
  `salvo-backend-rust` id; core names no `rs-` label; WP-J narrows it):
  exactly the calls the retired `proj-type-var:rooted`/`held` refused,
  now refused by the Rust backend instead of the checker. The backend
  computes the predicate from the IR alone (review 9.4 N18): the call's
  `type_args`, the callee's parameter modes, implicits and result,
  `Named.roots`, and `TypeParam.canbe_proj` of the callee and of the
  enclosing fn, all Salvo facts. Calls inside a slotted body are covered,
  so Rust refuses those definitions as the checker did; the body-rule
  cases of `check/places/canbe_proj.sv` become Rust emit data too. So every program Rust renders today still renders, and
  Kotlin runs the newly accepted ones (run data proves it). No mixed-union
  refusal: a mixed union at a bare `T` that renders today keeps rendering
  (`run/types/union_text.sv`), and the rustc E0282 cases stay an existing
  ROADMAP defect for WP-J0.
- **Escape** (design §5.5): actors are closed (review 9.1 verified it; C3
  adds the negative case of a generic `answer<T>(out: Reply<T>, x: T)`
  given a projection). **Handlers**: C3 builds the user's answer to Q-G5
  (recommended (a): a handler's type arguments never bind a type that is or
  holds a projection, `roots_of` non-empty, refused at the `use` and at
  construction with a `copy(…)` hint; a `use` of a generic handler inside a
  generic body, where `T` may be a projection, accepted) with review 9.1's
  two programs as negative checker data and the generic-body `use` as a
  positive case.
- **Closures that may hold what a call consumed** (reviews 9.2 B8, 9.3
  B10, B12, N13): with free binding, `later<T>(x: T, ?to_str) -> () -> Str
  => !x` over a projection answers a closure that holds it under a result
  type naming no `T`, and `stash<T>(x: T, out: Mut List<() -> Str>,
  ?to_str) => !x, out: Mut` stores one in a writable argument;
  `generic_ret_holds_proj` (check.rs ~39806) looks only for projections in
  the result type. Rule: where the **instantiated** result type, or a
  writable argument's instantiated type (struct fields expanded), contains
  a fn type, it links to the roots of every argument the call consumes,
  **except** roots a slot or declared root of the callee already carries
  and roots the moved-view path (check.rs ~39829–39860, `moves_into_result`)
  already links. *The roots of an argument* are the roots of its fate links
  that are not `apart` (the coverage check's notion, WP-B); *a slot
  carries a root* when the call's `root_bindings` bind one of the callee's
  slots to a link naming it, and *a declared root carries it* when the
  result's or writable argument's struct type names it among its
  `Named.roots`. So
  `filtering(iter(squad), …)` gains nothing (its roots come through `It(?i)`
  and the struct's links; `run/iteration/iterators_hand_out_places.sv` ~122
  and `check/places/iterators.sv` ~98–101, ~114, ~298 stay green), and
  `pair(3, iter(xs))` answering an `Int` gains nothing.
- Checker data and run data that asserted `proj-type-var:rooted`/`held`
  are rewritten to the accepted program (Kotlin-run, Rust refusal asserted
  in Rust emit data), or deleted where they tested only the refusal; the
  list goes into the commit's COMPLETED entry.
- Acceptance: `count_owned<T>(xs: List<T>)` over `hurt` checks (`T :=
  Mut Player in squad`; checker data; run data on Kotlin;
  `rs-generic-proj:unsupported` in Rust emit data); `show(get(xs, 0) ?:
  …)` still lends and runs on both backends; `add(owned, get(xs, 0) ?: …)`
  still `proj-consume:moved`; poisoning through free binding (a generic
  `keep_all<T>(xs: List<T>) -> Mut List<T>` over `hurt`, then
  `remove_first(squad)`, then a use of the result: refused); `later` and
  `stash` over a projection refused after `remove_first`; `sum_rootless`
  (`check/places/iterators.sv` ~65) accepted; an unslotted
  `keyed<T>(xs: List<T>, ?hash, ?eq)` over `hurt` still
  `col-key-place:writable`; the escape and handler cases; the
  `canbe_proj.sv` body-rule cases as Rust emit data.

### WP-D — Retire what the lowering left (checker side; main tree)

- The AST readers of `TypeRef.from` on the C2 list move to types
  (positions.rs among them: unlowered, it would take `T in ?root` for a
  root and mark it a position); then
  roots.rs's lowering code and its opt-in recording, `SigPrint`,
  `keep_top` and the internal `canbe proj` opt-in (its `generic_canbe`
  readers, §1) go, **except** `TypeParam.canbe_proj` in the IR, which stays,
  derived from slots (`It(?i)` counts as one), for WP-C3's interim Rust predicate until WP-J (review
  9.4 N18); `check_proj_instantiation` reads slots from types
  (`held`/`lent` from slot types); the presentation pass derives what it
  presented from slot types alone; `copy<T>(value: T in ?root) -> T` as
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
  *Revision 9*: the checker no longer needs the sweep (a bare `It` binds a
  rooted pass struct), but **Rust does until WP-J**: a bare `It` (a
  variable no slot touches) bound to a rooted type is `rs-generic-proj:unsupported`
  (WP-C3). So the sweep stays, its reason recorded as "for Rust until
  WP-J" (`sum_rootless` became an accepted program, with a Rust refusal,
  in WP-C3); WP-S reverts the `It(?i)`s §5.4 does not need.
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
anywhere except the type of an `is` test (`is Str in _`, which names an
arm of the value's own type; point 19), checked by an assertion.
- A binding's links take their root identities from its type's links;
  precision fields (path, `crosses`, `elem_idx`, `views`, `at`, `apart`)
  stay. positions.rs's default result lends and `[proj-infer]`'s
  result-root inference retire (its position/borrow marking stays);
  link-level collapse and the list link kept `apart` retire (collapse is a
  normalization).
- WP-H's `proj?`/`proj!` switch to roots from types.
- **Moved from WP-D** (which kept emitted code byte-identical; ROADMAP
  §0ce "Left by WP-D", §6): `iter fn` pass structs rooted (their roots are
  the `iter fn`'s lent non-scalar parameters; on Rust a rooted pass struct
  is a view, so either the presentation pass hides its roots from the
  backends or every `iter fn`'s emitted code changes, reviewed); the print
  and round-trip tests stop skipping `proj-type:rootless`; the `It(?i)`
  consumer sweep (WP-D's bullet, for Rust until WP-J); and, with WP-E,
  the "no links matches any" wildcard (`types::chain_fits`,
  `links_match_renamed`) once no rootless projection is left.
- **After F's second slice** (2026-11-21; §8 item 7): the user's answers
  Q-F1 (a root kind naming a temporary), Q-F2 (a view struct's roots
  written in signatures, inferred in bodies) and Q4 (an inferred local
  fixes its roots at its initializer, with a message saying how to widen
  it) are built in F's remaining slices; the wildcard and the bridge move
  to WP-F-late (after S); the entry gate's assertion moves with them.
- Gate: the meaning sweep (every run-data and checker-data program checks
  as before) before the suite; and a list of every binding whose fate
  links lose a root that is not `apart` (the "covered-by" slack let fate
  links name more roots than the type), each reviewed.

### WP-R — `|` for "one of" roots (main tree; before F's remaining slices; added 2026-11-21)

User, 2026-11-21 (§8 item 7, Q-F3): a root that may be one of several
places is written with `|`: `X in (t | s)` replaces `X in (t, s)`, and a
struct root that may be in `t` or `s` is `Two(t | s)` (commas keep
separating a struct's distinct roots, `Pair<Int, Int>(xs, ys)`). No
compatibility: the comma form inside `in …` stops parsing (a plain
parse error, or a transitional error naming `|`).
- Parser (projection qualifier arguments; struct root arguments in types,
  incl. `proj!`/`type!` and slots: `in (?r | squad)` if a slot may join a
  place), AST/`TypeRef`, print.rs/fmt, `Display` of `Ty` (links print with
  ` | `; a struct root's link with several roots prints `Two(t | s)`),
  hover, diagnostics, the TextMate grammar if needed, `proj?`'s report
  text.
- Sweep every written `in (a, b)` in lib/std, docs/language,
  LANGUAGE_SPEC.md, BACKEND_SPEC.*.md, ROOTS_IN_TYPES.md, this file,
  ROADMAP/COMPLETED syntax references, test data (`//~ type[…]`,
  `//~ proj[…]`, `type!`), Rust tests' inline sources, examples, snapshots.
- Acceptance: `type!` and `//~ type[…]` can assert a struct root with
  several roots (`Two(t | s)`, F2a's case in ROADMAP §0ce); the old
  `in (t, s)` is refused; round-trip/print tests; goldens and generated
  code byte-identical except text that prints types.

### WP-K2 — `!canbe Mut` on effects and handlers (main tree; any time after K; added 2026-11-21)

User, 2026-11-21 (§8 item 7, Q5): an effect's and a handler's type
parameters may take `!canbe Mut`; their members see it as a qualifier's
members do; WP-K's exemption from `generic-canbe-mut:not-declared` for them
ends. Acceptance: `effect Registry<T> { fn all() -> Set<T> }` refused
without the mark, accepted with it, and a handler over `Mut Player`
refused.

### WP-F-late — The wildcard and the bridge retire (main tree; after S; added 2026-11-21)

Split from WP-F (§7): two remaining sources of rootless projections are
WP-S's (a lambda lent a rootless borrow at a bare-`T` callback,
`held_projection_of`; a callback's result bound out of a fn type, WP-E's
call 3), so after S: the "no links matches any" wildcard
(`types::chain_fits`, `links_match_renamed`, `struct_roots_fit`) and the
bridge `fill_unsaid_roots` retire, with the entry-gate assertion (no
rootless projection qual except an `is` test's type; as built by FL5, the
reads of an open local written without its roots fixed were exempt too,
§6, until WP-RB retired open locals).
Also left by F's slices F2d and F3 (ROADMAP §0ce "Left by WP-F's slice
F2d/F3"): collapse read off the types (24 call sites disagreed with the
hand-written rule: views, parameter aliases), `[proj-infer]`'s result-root
inference where a type is not fully rooted, C2 part 3's `let`/`return`
exemptions, the group-obligation comparison of view roots, the `proj?`
fallback to fate links, and the list-of-projections parameter linked to
nothing (an existing defect).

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

### WP-J — One hidden root parameter per slot, and generics over projections, on Rust (backend; after E and G)

- **J0, design first** (revision 9): a short Rust rendering note (draft
  BACKEND_SPEC.rust.md text) for design §5.7, reviewed by a reviewer agent
  to agreement before code, covering: a type variable bound to a projection
  rendered as the projection's representation; **call-site callbacks**
  (each fn value over such a `T` wrapped where the call binds `T`,
  resolving against the root it captures; lambdas, fns passed by name and
  implicits alike); **generics over how a `T` is held** for type variables
  under a link (a new place trait with an associated `Place` type and a
  marker for owned, borrowed and position elements, chosen at each call,
  not today's `Proj`, whose `elem` takes the root; no root value; places
  of `T` built through it so `T in xs` collapses at instantiation); a
  closure bound at a fn-type parameter written with a signature slot
  (`keep: (x: T in ?l)`) takes the root as a parameter instead of
  capturing it; **fn-typed struct fields over a declared root** (`keep:
  (x: T in e)` in `Filtering(i, e)`) and the struct generic over its
  roots' types; **a mixed union bound to a type variable** (rustc E0282
  in some calls today, an existing ROADMAP defect; nothing new refuses it
  meanwhile). A question that changes what Salvo means goes
  to the user (none expected: core states the meaning, design §5).
- Slots read from the IR's types (links, `RootParam` included) and the
  calls' `root_bindings`; one hidden parameter per slot; a slot lying
  within another gets none; P4b's iterator bundle (`bundle.rs`) replaced
  **except for std's adaptors**, which keep it until WP-S roots them;
  the presentation pass removed (Kotlin reads links link-blind from then
  on); backend keys stay link-blind where Rust types do not depend on
  roots. Decide `FnDecl::borrows`/`ref_anchors`/`view_anchors`/
  `ret_roots` and `Field.root_slots`: derived from types or removed.
- `rs-generic-proj:unsupported` (WP-C3) narrows to
  `rs-generic-proj:kept-callback` (reviews 9.1 B3, 9.2 B8), decided from
  the callee's **signature** and the call alone, for a type variable **no
  slot touches** bound to a projection or a rooted type. With every struct
  type in the signature expanded to its fields' types, and fn binders and
  implicit parameters and groups counted as fn types, the call is refused
  on Rust when (1) a fn type mentioning the variable occurs in the result
  type, in a consumed parameter (`=> !p`), or in a writable parameter
  (`Mut`), binders of a qualifier claim excluded (`Sorted<T>(?cmp)` is an
  identity, not a kept fn value: review 9.3 N15); or (2) the result type or
  a writable parameter's type contains any fn type and an argument bound
  the variable at a consumed parameter (C3's `later` and `stash`), or, from
  WP-S on, at a lent bare one (Q-G1); or (3) a fn
  value built at the call captures a root writably and another argument
  or fn value of the call reaches that root, **or** a fn value captures a
  root another argument takes writably (both directions: a user-written
  unslotted `each_mut`; a read-only callback beside a writable argument).
  Every other such call renders. So rustc never meets a capture the
  checker allowed, and Rust never reads through a kept closure over
  positions after a shape change Kotlin's references survive
  [backend-never-wrong]. WP-Q retires it.
- Kotlin: renders no links (it keys link-blind).
- Updates docs/compiler/Projection-Rendering.md and Projections.md's
  backend section (the bundle text, ~2198–2257) in this package.
- Acceptance: run data that is Kotlin-only for Rust reasons flipped where
  it now renders (C3's free-binding cases: `count_owned(hurt)`,
  `sum_rootless`; a mixed union through a bare `T`);
  WP-E's fn-value case runs on Rust; a call-site callback reading through a
  position (`filter(iter(squad), (q) -> q.hp < 5)` with `filter` unslotted
  in run data, std's still slotted). `rs-generic-proj:kept-callback`
  asserted in Rust emit data for (i) a user-written unslotted `each_mut`
  over `iter(squad)`, (ii) a read-only callback capturing a root another
  argument takes writably, with `T` bound through a consumed argument,
  (iii) a generic body returning a closure over positions, (iv) a kept
  implicit (a stored `?to_str`).

- **J0 done (2026-11-21)**: the design note, reviewed in five rounds to
  agreement; retired by J8 into COMPLETED.md's "Design
  record: Rust rendering of roots in types" (cited as "the Rust rendering
  record"), its rules into BACKEND_SPEC.rust.md. WP-J is built as its §10 slices **J1–J8**, one green commit
  each, in the main tree (the lane is sequential now that S and Q wait on
  it): J1 facts from types → J2 presentation pass retired → **WP-C4** →
  J3 per-slot roots and top-level slots → J4 `Placed` → J5 free binding
  renders → J6 mixed unions; J7 (fn values answering views over two roots)
  after J2; J8 docs (or each slice's docs in its own commit). Each slice's
  scope, gate and acceptance are the Rust rendering record §10's table, verbatim.
  Plan deviations it records: the `Placed` markers are `Owned`/`Stored`
  (`Lent` deferred to S); the `map(hurt, (p) -> p)` row moves to S; struct
  fn fields over declared roots run end to end only in S; the J5 cases over
  an unslotted iterator `filter` are replaced by list forms; WP-C4 is new.

### WP-C4 — Checker fixes before J3 (main tree; before J3; added 2026-11-21)

The Rust rendering record §10 "WP-C4" (COMPLETED.md) is the full text. In short, no language
change (each applies a rule LANGUAGE_SPEC.md states):
1. **An owned value [proj-mixed] gives no owner is not a place**: answered
   or stored where the type says `T in …` or at a writable result,
   lambdas included (refused at the answer when the call binds the slot to
   a root through another occurrence: `h3(a, (p) -> copy(p))`, `h3(a, (p)
   -> d)`, `h5`'s `return d`, `helper`'s `return copy(x)`, `h2`'s `return
   f(x)`); `h3(a, (p) -> p)`, `pick`'s natural body, `copy`, `map(names,
   (n) -> "${n}!")` and std still check.
2. **A written writable-element annotation equals the inferred type**
   (`let h2: Mut List<Mut Player in squad>`, `let hurt: List<Mut Player in squad> = filter(…)`, a struct field, a lambda parameter): the
   `ref`/`proj` spelling no longer makes them differ. Stop and ask if the
   fix changes which annotations are accepted beyond this comparison.
Gate: goldens byte-identical, the moved emit-data case aside.

### WP-KT — Kotlin compares a mixed union's values (main tree; before I; added 2026-11-21)

Found by J6 (ROADMAP §0ce "WP-J6 left"): Kotlin compares a mixed union's
wrappers instead of its arms' values, so with `u` a view of `"#3"` and `w`
an owned `"#3"`, `same(u, w)`, `eq(u, w)`, `contains(ms, w)` and `u == w`
print `false` on Kotlin and `true` on Rust (`true` is what Salvo means);
over a struct (`P in squad | P` with a user `eq`) they fail kotlinc. Fix
in the Kotlin backend; J6's Rust-only run data runs on both backends.

### WP-L2 — A write to part of a field drops its state qualifier (main tree; before I; added 2026-11-21)

User, 2026-11-21 (ROADMAP §0ce "User's answers of 2026-11-21 (after
WP-J)", 2): `s.inner.hp = -1` with `struct S { inner: Healthy Mut P }` is
not refused; afterwards `s.inner` reads as `Mut P` and `s` loses its own
state qualifiers (a write to a field modifies the container, as `s.inner:
Mut` means `s: Mut`); passing `s` whole where an `S` is expected is refused
until `s.inner` is re-established (re-tested `if s.inner is Healthy`, or
assigned whole), with a message saying so. The same for a view's
`Healthy Mut P in r` field. Closes WP-L's open DECISION.

### WP-L3 — A write that would drop a declared field's qualifier is refused (main tree; before M; added 2026-11-21)

User, 2026-11-21 (replacing WP-L2's acceptance of the write): if a type
declaration fixes a qualifier (a struct field `inner: Healthy Mut P`, a
view's `Healthy Mut P in r` field), any action that would drop it is an
error: `s.inner.hp = -1`, `s.inner.a.hp = -1`, a write into an element of
such a field, a call that would drop it (`bump(s.inner)` with `bump`
taking `Mut P`), the same through a view or a projection into the field,
and a write through `get(xs, 0)` into `q.b` with `xs: Mut List<Mut Q>`.
The message says to declare the field without the qualifier, or to assign
the field whole with a value that has it. A general rule, not only for
projections. A local's or a parameter's own declared type keeps WP-L's
behaviour (the write drops the qualifier). WP-L2's "lost field" tracking
(`PlaceNarrow.lost`, `proj-write-own-state:field-lost`,
`:field-lost-at-exit`) goes where the refusal makes it unreachable. "If it
proves too restrictive, we can relax it later."
- **Also (user, 2026-11-21): a test that a generic implicit over a
  projection resolves to the element's function**, lent the values:
  `same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool)` over `get(hurt, 0)` and
  `get(hurt, 1)`, and `contains(hurt, x)` with `T := Mut P in squad`,
  finding a user `eq(a: P, b: P)` — checker data (the fill selected) and run
  data on both backends (`true`).

### WP-E1 — An element taken with `?:` from a `Mut` list on Rust (backend; before M; added 2026-11-21)

ROADMAP §0ce ("An element taken with `?:` from a `Mut` list is a `&mut`
borrow on Rust"; L3's "Rust fails on the inline call"): `let p = get(squad,
0) ?: return 0; let n = size(squad); p.hp` and `same(get(hurt, 0) ?: …,
get(hurt, 1) ?: …)` fail rustc (E0502, E0499) with no Salvo diagnostic
[backend-never-wrong]. Render such an element as `get` + `is` renders it (a
handle resolved at each use, or a read-only borrow where it is only read),
or refuse with an id where that cannot be done; run data on both backends
for both programs.

### WP-X — No known rustc failure left (backend; before P; added 2026-11-21)

Every rustc failure with no Salvo diagnostic recorded in ROADMAP §0ce
during this build (grep "fails rustc", "E0" in the roots-in-types items:
E0596 `zip_heal` over read-only lists, E0499 `count(squad, hurt)`,
`walk(slice(squad), …)` E0308, a view over a `Mut` parameter E0596, the
`Set` of mixed values E0282/E0308, `total_ro` over an owned list E0308, the
lambda added to a `Mut List<() -> Str>` E0308, …) is rendered or refused
with an id before the build hands over, so the build ends with no known
checker/emitter disagreement.

### WP-K3 — `!canbe Mut` looks at the whole type (main tree; added 2026-11-24)

User, 2026-11-24 (option (a); ROADMAP §0ce "The `in` respelling", the
`!canbe Mut` bullet): `!canbe Mut` refuses `Mut` anywhere in the bound type,
type arguments included — `Set<List<Mut Person>>` is refused (write
`Set<List<Person>>`), since a read-only view of a key does not make its
`Mut` elements read-only. Replaces WP-K's call 1 (`not_mut_offence`). The
repro (`for k in s { (get(k, 0) ?: unreachable!()).name = "z" }` over a
`Mut Set<List<Mut Person>>`) is refused; sweep std, examples, modules/aws,
test data for keys with nested `Mut`.

### WP-IN — The `in` respelling (main tree; after RB; added 2026-11-24)

The spelling is ROADMAP §0ce "The `in` respelling" (user, 2026-11-24),
verbatim; plus the constant root written `const` (`Str in const`; `const`
becomes a keyword). Parser, AST/`TypeRef`, print.rs/`salvo fmt`, `Ty`'s
`Display` (hover, diagnostics, `type?`, dumps), messages, the TextMate
grammar, `proj?`/`proj!` reports, deductions (`=> .items: in list`), the
`is` test (`is Str in strings` exact, `is Str in _` any root). No
compatibility: `in …` stops parsing (a plain parse error or a
transitional error naming `in`). Sweep every example: lib/std,
docs/language, LANGUAGE_SPEC.md, BACKEND_SPEC.*.md, ROOTS_IN_TYPES.md, this
file, ROADMAP/COMPLETED syntax references, test data (`//~ type[…]`,
`type!`), Rust tests' inline sources, examples, snapshots, std doc
comments; flag what cannot be rewritten confidently. Internally a
projection stays a `proj` qual with links.

### WP-RB — Roots required in bodies (main tree; after K3, before IN; added 2026-11-24)

Orchestrator, 2026-11-24: RB goes before IN so that IN is a pure
respelling: once every projection type is rooted, `in` never needs a
rootless form, and a type written without `in` simply is not a projection.


User, 2026-11-24 (reversing Q-F2's "inferred in bodies"): a body's
rootless projection type (a `let` annotation, a constructor's type
argument, a struct literal's type, a lambda parameter's written type) is
refused as in signatures, with a message showing the root to write; open
locals, first-write re-typing (`open_roots`, `first_write_roots`,
`open_reads`) and the never-written refusal retire.

### WP-X2 — WP-X's answers and leftovers (main tree; after IN; added 2026-11-24)

User, 2026-11-24: a lambda parameter with no written type and no expected
type is refused; [fn-param-const] extends to lambda parameters (assigning
one is an error; `kt-lambda-param-var` retires). Then WP-X's left items
(ROADMAP §0ce "WP-X left"): `h4(a, copy)`, a `?Next` filled by name with a
program's own step, `largest` (the IR's two `else` arms), owned callbacks
recursing through a lambda (rustc's recursion limit); each rendered or
refused with an id.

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
  (one example host function), before it is built. **Held 2026-11-21**
  (notes/WP-I-checkpoint.md); the user's answers:
  - WP-I comes **after WP-S**: with std's signatures unslotted, a platform
    fn whose generic needs no roots takes none (its host's signature is
    today's), and callbacks resolve at the call site (J5), so the old host
    glue (`wrap_host_callbacks`, `HostPos`, `host_positions`) retires.
  - A host's `T` gets the bounds a Salvo fn's gets (`Clone`, `Proj` where
    it applies), not `Send + 'static`.
  - A host over a list of a concrete element type
    (`List<Mut Fighter in ?r>`) stays refused on Rust
    (`platform-proj:concrete-element`'s Rust form) until after WP-S, then
    renders generically (`T: Proj<R, Fighter>`).
  - **Host locators answer what the emitter answers**: a list index, the
    `Placed` form over a type variable (`T::place_in(list, i)`), a struct
    path (the tuple of dynamic steps, or a generated enum with one variant
    per way, **named after the field path** — `Captain`, `Bench(usize)` —
    with every way present since a host has no body; the stub writer
    emits the enum and a stub using it); `platform-proj:salvo-root` retires.
  - Root parameters come last, named after their slot (a group after its
    innermost slot); `It(?i)` over a struct with several roots stays
    refused (`rs-slot-root:two-roots`) until the root bundle, which the
    user will revisit with this as the motivating example (ROADMAP).
  - std's existing host files are edited by hand; the stub writer learns
    the new shape; `salvo platform generate` still never overwrites.

### WP-M — The writable walk without the O(n) copy, and no walks keyed on names (backend)

- **Widened (user, 2026-11-21)**: no special case keyed on a std function's
  name in the Rust backend's walks (`rooted.rs` `list_walk_call`'s
  `iter`/`reversed`, `body.rs` `enumerate_positions`' `enumerate`/
  `enumerate_rev`, `size` over positions, a program's `iter` answering
  std's — WP-G's call 4, plan §6's open row): first delete each and let the
  ordinary rendering handle it (WP-J's per-slot roots may make that
  possible); where a native loop is still needed, key it on a declaration,
  as `iterable platform type` does for `for x in xs` — and if that needs a
  new declaration form, stop and bring the user the options.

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

### WP-S — std's slots reduced to design §5.4 (main tree; after M)

- **Entry gate (added 2026-11-21, the Rust rendering record §9.3)**: WP-J and
  WP-C4 landed; S builds, first, the two checker defects §9.3 assigns it: a
  user-written unslotted iterator consumer with a callback over non-scalar
  elements is "no matching overload" (`cw(iter(squad), (q) -> q.hp < 5)`),
  and a body cannot spell a struct root as its own slot (`return
  Gate<T>(e) { … }` in a fn answering `Gate<T>(?e)`); and the `Lent`
  marker of J4's `Placed`.
- **Q-G1, the binding of bare occurrences** (moved here from C3; design
  §5.2 as the user answers it; recommended default below): a projection at
  a bare `x: T` is lent where an occurrence of `T` that is not a bare value
  parameter, or a temporary at a bare one, bound `T` to an owned type;
  otherwise the bare occurrences join, and an owned place among them stands
  for its place when one of them is a projection (`pick<T>(a: T, b: T,
  first: Bool) -> T` over `get(squad, 0)` and the local `d` is `Mut Player in (squad | d)` with no slot; over two owned places, their owned type;
  `expect_eq(get(xs, 0) ?: "", "a")` still `T := Str`, lent; both in S's
  acceptance). Today's order (check.rs ~38544–38561, `bound_owned`: arguments
  that are not projections unify first) changes accordingly;
  [proj-generic-lend] and its tests updated. From here a **lent** bare
  argument may bind the projection, so C3's closure links count lent
  arguments too (review 9.3 B11: `later<T>(x: T, ?to_str) -> () -> Str =>
  x` over a projection, refused after `remove_first`).
- **The criterion** (design §5.4): a std signature keeps a slot or a
  declared root only where it (1) keeps a fn value over elements past the
  call, (2) hands one root to two arguments one of which writes, or (3)
  strips a level (`copy`, `?copy`); a parameter's place in a result is a
  parameter root (`T in xs`), not a slot. Every other slot goes: `List<T in ?root>` → `List<T>`,
  `T in ?root & list` → `T in list`, D's `It(?i)` consumer
  rewrites and std's own `It(?i)` where no rule applies, and the callback
  result slots of answer 5 (`-> U in ?u` → `-> U`, `Mut List<U in ?u>`
  → `Mut List<U>`; Q-G3). `update` (list.sv ~442) ~~gains a slot~~ stays
  unslotted (orchestrator, 2026-11-24, building S2: positions do not borrow
  their root, so `f` capturing `squad` beside a position in `hurt` shares
  nothing; design §5.4 rule 2 corrected). **The keyed containers lose theirs too** (user, 2026-11-21,
  replacing design §5.4's rule 4): a set of positions holds its `?eq`/`?hash`
  over them, and so holds the root (WP-Q), and a write to the root
  invalidates the set under the view rule, which hashing needs anyway. The
  site list (grep of `proj(?` and `(?` in
  `lib/std`, ~210 occurrences in 11 files) is classified by rule in
  notes/WP-S.md first, each "keeps" row naming its rule; a site whose rule
  is unclear goes to the user (§5 step 5a). The list goes into the commit's
  COMPLETED entry.
- **C2's agent's call 2 retires** (user, 2026-11-21): once std writes a
  list's elements and its callback's argument the same (`map<T, U>(list:
  List<T>, f: (x: T) -> U)`), a signature that still writes them
  differently (`list: List<T in ?root>, f: (x: T)`, user code or test
  data) gives `f` the **materialized** element, lent read-only, not the
  projection; checker data shows both shapes (the same-written one hands
  `f` the projection, `(p) -> p` collecting views; the differently-written
  one lends the element, `(p) -> p` refused as giving away a lent value).
- **The adaptors declare their source's roots** (Q-G4): `Mapping`,
  `Filtering`, `Taking`, `TakingWhile`, `Skipping`, `SkippingWhile` as
  design §5.4 rule 1 writes `Filtering` (`(i, e)`, the iterator's and its
  elements' roots kept apart as `?i`/`?e` are today; `src: It(i)`, `step`
  over `It(i)` answering `T in e`, the callback over `T in e`), their
  `next`s taking `(?i, ?e)`, their constructors returning `…(?i, ?e)`. Checker: a struct field typed `It(l)`
  (a `Ty::RootedVar` over a declared struct root) and a fn-typed field
  whose parameter names the struct's root; Rust: P4b's bundle retires
  (WP-J's per-slot roots render the structs as `ListIter` is rendered).
- Bodiless sites (`platform`/`intrinsic`) included; host files regenerated
  (`lib/platform`), examples, `modules/aws`; Rust goldens churn reviewed.
- Docs: Projections.md "Projections and generics" and "Type variables and
  roots" rewritten for design §5 (C3 already corrected the rule; S
  rewrites the std examples); std doc comments that mention slots.
- Acceptance: std, examples, modules/aws analyze clean; `for p in
  filtering(iter(squad), (q) -> q.hp < 5) { p.hp = 10 }` runs on both
  backends, and `filtering(iter(hurt), …)` with a write through the
  element in the loop (two roots apart); `each_mut(iter(squad), (p) ->
  p.hp = 1)` and `update` over a list of places check with their slots;
  `later => x` refused after `remove_first`; every run-data program runs as
  before on both backends, and **no run-data program newly hits
  `rs-generic-proj:kept-callback`** (a grep of the Rust emit results).

### WP-S2r — Rust renders what unslotted std signatures need (backend; inside S, before S2; added 2026-11-21)

S2 stopped before changing std (ROADMAP §0ce "WP-S's agent's calls",
notes/WP-S.md): with std's slots removed, Rust would refuse calls it
renders today, because the slot's hidden root is what carries the root to
the generic body. The orchestrator's call (engineering, not a language
question): the Rust piece comes first, so S2 lands whole. Probed at
f0c1c702 with unslotted user copies of std functions:
- an unslotted `?Next` consumer over a walk of writable places
  (`reduce`/`map`/`each` over `iter(squad)`) is `rs-generic-proj:shape` /
  `rs-iter-place:unsupported`: the walk's step and the consumer's callbacks
  are fn values over `T := Mut P in squad` built at the call site (J5),
  so they capture the root; a `?Next` fill over a walk of places must be
  wrapped at the call site like any other callback;
- an unslotted list `filter(xs: List<T>, keep) -> Mut List<T in xs>`
  over `hurt` is `rs-generic-proj:shape` / `rs-pos-list:unsupported`: the
  result's places of `T` collapse at instantiation through `Placed`
  (J4: `Stored` when `T` is a position, the stored position copied out);
- WP-M's `walk_maker` recognises `iter`'s slotted signature; the unslotted
  `iter(list: List<T>) -> Mut ListIter<T>(list)` must be recognised by the
  same rule (a struct with one root, the parameter, over `T`).
Acceptance: unslotted user copies of `iter`, `reversed`, `enumerate`,
`filter`, `map`, `reduce`, `each`, `to_list`, `sort_by`, `contains`,
`first`, `remove_first` (and their iterator forms) render and run on both
backends over an owned list, a list of positions, a walk over an owned list
and a walk over a list of positions, with writes through the places where
the signature allows; no O(n) copy on walk paths; every program that
renders today still renders. Then S2 unslots std.

### WP-S5 — `Mapping`'s result root, and one meaning for a joined `T` (main tree; added 2026-11-24)

User, 2026-11-24 (ROADMAP §0ce "User's answers after WP-N"):
- **S2.A (b)**: `Mapping<It, T, U, [E]>(i, e, u)` with `f: (x: T in e)
  [E] -> U in u`, its `next` answering `Emitted U in u`, its
  constructor `-> Mut Mapping<It, T, U, [E]>(?i, ?e, ?u)`; `for p in
  mapping(iter(squad), (q) -> q) { p.hp = 2 }` checks and writes `squad` on
  both backends (the root handed per step, as `filtering`'s); a mapping
  answering a scalar or an owned value binds `?u := None`.
- **S2.B (b)**: a type variable bound by a read-only container (`List<T>`
  given `List<Mut Player in squad>`) and a bare argument in other roots
  (`d: T` given `Mut Player in bench`) joins them by §3.9's read-only
  covariance (`T := Mut Player in (squad | bench)`), so `T` means one
  thing in the whole signature: `contains(hurt, b)` checks with the join,
  `either(hurt, b)` answers `Mut Player in (squad | bench)`; S2's
  `foreign_lend` (lend instead) retires; a writable container (`Mut
  List<T>`) stays invariant (`add(hurt, b)` refused as today). On Rust, a
  join of positions with a borrow may be `rs-generic-proj:two-reps` (a
  refusal with an id is acceptable; never a rustc failure).

### WP-M2 — A locator's `for` through the walk's own steps (backend; added 2026-11-24)

User, 2026-11-24 (option (c)): `search_loop` (body.rs; keyed on a callee
named `iter` in a `std.` module) goes: a `for` inside a locator over a
program's container whose `iter` answers a walk renders through that walk's
own `iter`/`next`, the positions they hand out (WP-M) making the locator's
path; `run/handles/user_locators.sv`'s `HashMap` keeps running on both
backends. "We can always optimize later." Also: `paths.rs` `locator`'s
`get`/`first`/`last` name checks over positions (WP-M left) go the same
way (by signature, `hands_out_places`/`Placed`).

### WP-I2 — std's host locators answer positions; linear host types (backend; added 2026-11-24)

User, 2026-11-24 (5.ii (b)): std's own platform fns that answer a place
(the map's `key_at`, `value_at`, and any other std host answering
`… in c`) answer what the emitter answers (a slot, an index, a `Placed`
place, a path enum), as program hosts do since WP-I; std's host files are
edited by hand; "if it doesn't work for std's functions, then we have no
reason to think it'll work for user functions either". (5.i) std's runtime
hosts keep `Send + 'static`; a program's `canbe linear` host `T` gets what
a Salvo fn's `T canbe linear` gets (no `Clone`; no `Send + 'static`),
retiring that half of `rs-host-abi:static`.

### WP-Q — Fn values hold the roots their types name (main tree; after S)

- Design §5.4's held/handed rule: a fn value bound anywhere (argument,
  local, field, implicit fill) holds every concrete root its type names,
  except those the receiving position hands it (a fn-type parameter
  written with a slot of the enclosing signature, a struct's declared
  root); its fate links take those roots, so the view rule applies
  ([fate-lambda-view] extended from captures to the fn value's type), and
  `check_independent_args` counts a fn value's held roots (rule 2's
  refusal). After S, so std's adaptors already hand their roots and no
  std program regresses.
- **A container holds what a fn value stored into it holds** (review 9.4
  N21): `add(fs, () -> copy(get(xs, 0) ?: "none"))`, then `remove_first(xs)`,
  then `for f in fs { f() }` is refused at the call, as the same lambda in
  a local `g` is refused at `g()` today.
- **A `use` holds what its handler's constructor arguments hold** (design
  §5.5, review 9.2 B7): `use H(() -> copy(get(xs, 0) ?: "none"))` then
  `remove_first(xs)` then a member call is refused (the use after the
  write); today Rust prints `a` and Kotlin `b`. The defect goes to ROADMAP
  with C2's commit and closes here.
- Acceptance (checker data): a user-written unslotted `each_mut` copy over
  `iter(squad)` with a writing callback is `proj-independent:shared`
  (moved here from S, review 9.1 B4); a user-written rootless `Filtering` copy
  refused at the second `next` after `p.hp = 10` (the use, with a note at
  the write, the view rule's message); the rooted one accepted; a stored
  lambda over `in squad` positions refused after a write to `squad`; a
  read-only sharing case accepted; `proj?` shows the fn value's roots; the
  parked handed-capture extension recorded in ROADMAP.
- Rust: a held root is a capture there (WP-J's call-site callbacks), so
  the checker's refusals are the ones rustc would make;
  `rs-generic-proj:kept-callback` retires, and the run data it refused runs
  (or is refused by the checker, as the case says).

### WP-N — Point 17 (after G, J, M, S and Q)

- Container `Iter` instances (`List<E> : Iter<self, ListIter<E>(self),
  E in self>` and the others), generic `for x in c` over sources;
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
P0 ─ H ─ A1 ─ A2 ─ B ─ C1 ─ C2 ─ C3 ─ D ─ K ─ E ─ F(1,2a) ─ R ─ F ─ K2 ─ G ─ L ─ J ─ C4 ─ KT ─ L2 ─ L3 ─ E1 ─ M ─ S ─ I ─ F-late ─ Q ─ N ─ X ─ P
                                              └ J ─ I ─ M ┘   (backend lane)
```

- **Critical path**: H → A1 → A2 → B → C1 → C2 → C3 → D → E → F → G (K sits between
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
| A bare type variable beside a slot stands for the projection ("opted in whole") | P1 | removed in the checker by WP-C2 (the result-side sweep; a bare `T` beside a slot is the element type); the backends saw it through the presentation pass until J2; since, Kotlin reads the IR link-blind and the Rust backend reads it itself (`ir_emit/slots.rs`, row below) |
| ~~A lambda at a bare-`T` callback position beside a slot is typed as the lent projection, not the element~~ — retired by WP-S's S2: std writes a list's elements and its callback's parameter the same, so the lambda is given what `T` binds; written apart (`List<T in ?root>` beside `(x: T)`, user code) a read-only `(x: T)` is given the materialized element, lent (answering it is `proj-consume:moved`), a writing `(x: Mut T)` the place; added: **a parameter written over its own slot (`(x: T in ?e)`, the adaptors') whose slot an implicit group binds is typed from the group's `next`** (`lent_callback_params`), which makes `mapping(iter(xs), (q) -> q)` hand out the source's places (`Mut P in xs`, as `filtering` does; Rust refuses a write through them, `rs-iter-place`) | WP-C2 | WP-S (S2, done); the adaptor reading: kept by S3 (adaptors rooted); **removed by WP-S5**: `Mapping<It, T, U, [E]>(i, e, u)` hands its result's root per step, so a write through `mapping(iter(xs), (q) -> q)` checks and runs on both backends (Rust: the identity lambda's closure answers the position it is handed); added: **another answer in the elements' root is `rs-iter-place:call` on Rust**; **a mapping answering places of another root than its elements' is `rs-root-bundle:unsupported` on Rust** (one bundle per struct), Kotlin runs it, open, no remover yet |
| ~~A per-arm slot binding reaches the backends as `RootBinding.arms`, presented as the variable's type argument; since J2 the Rust backend spells it so itself (`Shared::slot_reps`), Kotlin reads none~~ — J6 reads it by the Rust rendering record §6's rules: a variable whose every occurrence is a top-level lent slot is the borrowed element, each mixed argument a borrow of its arm's value (`ir_emit/mixed.rs`, read off the arguments where the binding records no arms or a fill has none); a container, writable or consumed occurrence keeps the union (`slot_reps`, which stays: it *is* the rendering of rule 3). Added: **`rs-mixed-arg:arms`** (at a top-level slot whose union is what renders: a bare lent `T` beside it, `hp_or(u, w, f)`; a mixed value at an optional occurrence; a type argument that is not the union; a writable occurrence given a single arm, defensive; Kotlin runs them) | WP-C2 | WP-J (J6, done); `rs-mixed-arg:arms` open, no remover yet |
| ~~`map(hurt, (p) -> p)` on Rust: a rooted fn given a list of positions and a callback answering a borrow is `rs-pos-list:unsupported`~~ — removed by WP-S's S2 (std's `map` unslotted: a call-site callback; run data `iteration/unslotted.sv#std_map_over_positions_collects_views`, both backends) | WP-C2 | WP-S (S2, done) |
| ~~A Salvo generic answering its lent bare `T` under a slot (`pick`), given projections, is `rs-canbe-proj:answers-projection` on Rust; narrowed by J3 to such a call also given a fn value over `T` (`h3(a, (p) -> p)`)~~ — removed by J5b (the fn value is built at the call over the representation; run data `types/free_binding.sv`) | WP-C2 (second part) | WP-J (J3 narrowed; J5b removed) |
| `rs-slot-root:element` (a bare `T` beside a top-level slot, consumed, answered, held, or beside a position: `hp_take(…)` with `=> !d`) and `rs-slot-root:position` (a written top-level slot whose argument is no handle, e.g. a position under another position (taken with `?:` and an escape it is a handle since WP-E1), or whose result no `let` binds); Kotlin runs both. ~~`position`'s fn-value case (`set_hp(h, (x) -> { x.hp = 66 })`)~~ removed by J5a (its callbacks are built at the call) | WP-J (J3) | open (J5a removed the fn-value case) |
| A struct field holding a list of positions (`items: Mut List<Mut Player in e>`, a position list since C4's rule 2) is `rs-pos-list:unsupported` at the struct on Rust (it rendered `Vec<usize>` under an unused `'s_`, E0392), and a lambda parameter of that type given a list is `rs-pos-list:unsupported` at the call; Kotlin runs both (`run/types/written_positions.sv`, Kotlin-only) | WP-C4 | WP-S's S3 built the struct root group for a struct **handing** its roots (§5.2: roots only its fn fields name, std's adaptors); a field holding positions *holds* its root, so this row stays open: no remover yet; the lambda parameter taking the root: open, after the roots-in-types build |
| ~~A call result's `ref` container in the IR is its first lent argument's storage, so a pick of two positions in one container shows `proj<Player>` (golden `ir_pick_of_two_positions_in_one_container`), not the list~~ — removed by J3 (a lent argument that is a handle lends its container) | WP-C2 (recorded) | WP-J (J3, done) |
| ~~The `root = x` override is checked by equality (every argument's root is `x`; an owned argument refuses it), not design §3.9's subtyping; effect members do not take an override yet~~ | WP-C2 (second part) | removed by C2's third part (subtyping: an owned temporary agrees; effect members take it) |
| ~~Rust refuses the calls the retired `proj-type-var:rooted`/`held` refused (`rs-generic-proj:unsupported`)~~ — narrowed by J5a, retired by J5b; added: **`rs-generic-proj:kept-callback`** (the Rust rendering record §7: a kept fn value over the variable, a closure over what the call consumed, a capture meeting another use of its root; captures per N8, still over-approximated for a `Mut T` parameter only read) | WP-C3; `kept-callback` J5b | WP-Q: clause 3's programs are the checker's since its first commit ([fate-held], `proj-independent:shared`), but for an argument read after the closure is built (`first.hp`); clauses 1–2 open at that commit |
| `rs-generic-proj:shape` (J5b): ~~a union holding a projection bound to an unslotted `T`~~ (rendered as the union by J6); a value holding writable projections without being one; and over positions a parameter other than `List<T>`, `List<Mut T>` or a lent bare `T`, a variadic one, ~~a bare `T`/`T?` result~~ (WP-I: one of the positions, bound as a handle), any other non-list result, positions in two containers, a handle at a read-only bare `T` beside no positions (the materialized borrow is not built), a locator, a callee keeping its callbacks or taking a root group, a fn value consumed or over a non-bare `T`, a lambda answering anything but its own parameter or assigning it anything but a handle; Kotlin runs them. ~~`rs-generic-proj:host`: a platform fn or an intrinsic binding such a variable~~ (retired by WP-I: a platform fn is rendered as a Salvo fn, an intrinsic lowered in place); ~~a variable bound to a walk's writable places with no argument giving their container (an unslotted `?Next` consumer), a non-list result of a walk maker, a `List<T in xs>` result, a rootless answer variable~~ (WP-S2r: rendered by the walk's representation, call-site fills and the flat copy); added by WP-S2r: a consumer's writing callback over a walk of a list it owns (design §5.4 rule 2, permanent while `each_mut` keeps its slot), a walk of positions whose root is not known at the call | WP-J (J5b); WP-S2r | the union case removed by J6 (the union, as the caller holds it); the walk cases by WP-S2r; WP-I: host code and a `T`/`T?` result over positions (`remove_first(hurt)`, `heaviest(hurt, f)`); the rest open |
| `rs-generic-proj:two-reps`: a borrow beside positions (a `p: Mut Player in ?r` parameter, `&mut Player` on Rust, given beside a list of positions: `inner2`, `inner`, declaration-only programs the checker accepts and Kotlin runs) | WP-J (J5a) | open (the read-only shape has a known conversion, a list of borrows at the cost of a copy, the Rust rendering record §2.1 rule 3) |
| A lambda's parameter assigned whole (`(x) -> { x = h }`) fails kotlinc (`'val' cannot be reassigned`); Rust rebinds a copy of the position (run data `types/free_callbacks.sv`, Rust only) | before P1 (found by J5a) | open (the Kotlin backend's lambda parameters) |
| ~~The Rust predicate over an effect member's own type parameters counts every member parameter as a value parameter (`ir::Member` has no implicit count; WP-C3's agent's call 5)~~ — removed by J1 (`ir::Member.implicit_params`) | WP-C3 | WP-J (J1, done) |
| ~~The presentation pass presents a type variable written under a slot and bound to a projection as today's opt-in~~ — the pass removed by J2 (`salvo-backend` `present.rs` deleted; Kotlin reads the IR as built); added: **the Rust backend reads the slots itself in the opt-in's shape**: `slots::read_slots` takes the slots out of every type of the IR it emits (`types::unslot`, a fn's own slots over its variables), once, after `build_program`, and `Shared::slot_reps` spells a slotted variable's type argument at a call from the binding's `held_roots` (the Rust rendering record §2.2) | WP-C2; Rust's reading J2 | WP-J (J2, pass done); Rust's `read_slots`: **not shrunk by WP-J** (J3–J7 read the slots through the kept slotted signatures, `Slotted`, instead), so WP-J closes with it left against J2's plan: open, after the roots-in-types build (ROADMAP §0ce "WP-J left") |
| ~~A mixed union bound to a bare `T` fails rustc (E0282) where it does today (an existing defect, not refused)~~ — fixed by J6 (`same(u, w)`, `contains(ms, u)`: the `?eq` fill's call of std's `eq` lends each arm as the element) | before P1 (ROADMAP from C2's commit) | WP-J (J6, done) |
| ~~A handler's constructor arguments are not held by its `use` (an existing defect: Rust and Kotlin print different things)~~ — removed by WP-Q's first commit ([fate-held]: a `use` holds what its constructor arguments, the members that consumed an argument and the calls handed its instance hold; `fate-poison:handler`) | before P1 (ROADMAP from C2's commit) | WP-Q (done) |
| ~~A lambda at a bare `(x: T)` callback beside a slot over `T` is typed as the lent projection (C2's agent's call 2)~~ — retired by WP-S's S2 (the row above) | WP-C2 | WP-S (S2, done) |
| A write through a projection with several roots is refused (user, 2026-11-21; `proj-handle:several-roots`, built by C2's second part) | WP-C2 | stays: WP-J built no "one of" position (it needs a root per alternative for one slot; the Rust rendering record §8) |
| ~~A capturing lambda stored in a container is not held by it (`add(fs, () -> copy(get(xs, 0) ?: "none"))`, `remove_first(xs)`, then calling it: accepted; an existing defect)~~ — removed by WP-Q's first commit (a holder gains the links where the call runs, `Checked::fate_gains`, so a container bound before the root holds it too; through a field path too) | before P1 (ROADMAP from C2's commit) | WP-Q (done) |
| ~~col-key-place:writable reads the instantiated slot pattern (C2) and every type variable (C3)~~ | WP-C2, WP-C3 | removed by WP-K (`T !canbe Mut`, `generic-canbe-mut:binds-mut`/`not-declared`; the id and `keyed_by_slots` retired) |
| ~~A bare kept `x: T` lends a projection whatever binds `T` (2026-11-17 Q2)~~ — removed by WP-S's S1 (Q-G1: lent only where another occurrence or a temporary binds `T` owned; otherwise the bare occurrences join, an owned place standing for its place); added: **Rust refuses an owned place joined with a projection** (`rs-generic-proj:shape`, `same(q, d)`; Kotlin runs it) | built | WP-S (S1, done); the Rust join: open (no remover yet) |
| ~~`TypeParam.canbe_proj` kept, derived from slots (`roots::slotted_vars`; `It(?i)` counts), for the interim Rust predicate and the presentation pass's Rust rendering~~ — removed by J1 (`ir::sig::slot_over`, with `ref_anchors`, `view_anchors`, `ret_roots` and `field_root_slots` read off the IR's types; `FnDecl.borrows` stays, the Rust rendering record §1.4); added: **the backends read those facts off the signatures the presentation pass answers** (`present::Slotted`, the types before it unslots them); J2: Kotlin reads `Sig::of`, the Rust backend's `slots::Slotted` keeps the signatures before `read_slots` | WP-D (built); `Slotted` J1 | WP-J (J1, done); `Slotted` J2 for Kotlin; for Rust it goes with `read_slots` (open, row above) |
| ~~D's `It(?i)` consumer rewrites, needed only by Rust~~ — not needed: a rooted pass struct is no Rust view (its fields are read-only), so every emitted file stayed byte-identical | WP-D (not built) | closed by WP-F's first slice |
| ~~std keeps slots design §5.4 does not need (`List<T in ?root>`; answer 5's `U in ?u` results, built in C2)~~ — removed by WP-S's S2 (site list in COMPLETED.md's entry): kept are `copy` (rule 3), `each_mut` (rule 2), the adaptors (rule 1, rewritten by S3) and every `next(p: Mut XIter<…>(?l))` (handed); `update` stays unslotted (orchestrator, 2026-11-24: design §5.4 rule 2's `update` sentence withdrawn); added: **an element in another root lent beside a list of places** (`contains(hurt, b)`, `foreign_lend`) is `rs-generic-proj:shape` on Rust (positions into two containers; it was `rs-canbe-proj` slotted), Kotlin runs it | P1, WP-C2 | WP-S (S2, done); `foreign_lend` removed by WP-S5 (the join, `T := Mut Player in (squad \| bench)`); the Rust two-container case: open |
| ~~P4b's iterator bundle kept for std's adaptors: since J3 a fn's group root is `__R{k}_`/`__r{k}_` [rs-slot-root], and only a struct keeping a step over its type parameters (`bundled_struct`) and the fns taking or answering one keep `__B_`/`__b_`~~ — removed by WP-S's S3: the adaptors declare their roots, and a struct takes a hidden root by its declaration (one handing its roots to its fn fields, `slots::handed_roots`), `__R0_`/`__r0_` (the closures a caller writes still take it as `__b_`); a struct declaring no roots keeping a step takes none, its call over the caller's places `rs-generic-proj:kept-callback` | WP-J | WP-S (S3, done) |
| `Placed`'s third marker `Lent` is not built (the Rust rendering record §4.3, N11): the markers are `Owned` and `Stored`, and an owned element's place as a borrow (`&'a E`, a list of places of owned elements as `Vec<&'a E>`, which today's slotted `filter(words, …)` answers) has no marker | WP-J (J4) | open (S2 unslotted `filter`/`map` without it; no remover yet) |
| `Placed` (J4) covers a locator with a Salvo body over a `List<T>` or `Deque<T>` parameter whose result is that bare unslotted `T`'s place (std's `peek` ×2 and the deque's `get`, `first`, `last`); any other locator (a struct or map anchor, an array, a path type parameter, an effect variable, a `once` parameter) answers its path as before, the `Owned` reading. A projection binding spells `Owned` too when read-only: the place is in the list of borrows and materialized as `&long[i]` (as before J4); ~~written, the list of positions is refused before the call~~ — since J5a a list of positions spells `Stored` and answers the stored position | WP-J (J4) | the read-only binding: open (`Stored` needs the caller's `&str` from the list's `&String`); the other anchors WP-S |
| `rs-host-abi:concrete-element`: a host signature holding projections of a concrete type inside a parameter's type (`xs: List<Player in ?r>`), in a platform fn or a platform-served effect member, refused on Rust at the declaration (Kotlin runs it); replaces the checker's `platform-proj:concrete-element` | WP-I | open (the generic rendering `T: Proj<R, Player>`, for Salvo fns and hosts alike, after the roots-in-types build) |
| `rs-host-abi:static`: a borrow bound to a host's `Send + 'static` type variable (std's runtime's; a program's `canbe linear` one until WP-I2); Kotlin runs it | WP-I | program half retired by WP-I2 (user 5.i: a program's `canbe linear` host `T` is bound as a Salvo fn's, not at all); std's runtime half stays (its `T` crosses threads; reachable from std only) |
| `rs-slot-root:two-roots` (one group's positions in two roots: `heal_both(hurt, tired, g)`, which before J3 resolved `team`'s positions in `squad`) and `rs-slot-root:shared` (two groups handed one root, one `&mut`: `zip_heal(hurt, fine, f)` over two lists filtered from `squad`, which failed rustc E0499 before J3); both run on Kotlin | WP-J (J3) | open (no remover: a root per list, or one root handed to both groups, would be the rendering) |
| ~~Rust refuses a fn value answering a view over two roots (`rs-view:unsupported`, R5's refused case, Rust emit data `handles/views.sv#a_view_over_two_roots_answered_by_a_fn_value_is_refused`); Kotlin runs it~~ — removed by J7 (`fn_ty_view_result_params`: a root per root slot, a carried path per slot; the case renamed `…_looks_into_each_argument`) | WP-E | WP-J (J7, done) |
| A call of a fn with several slot groups that take a root (unless refused `rs-iter-place:call`), and a bundled call from such a fn's body, are `rs-root-bundle:unsupported` on Rust (`two(iter(xs), iter(ys), f)`; Kotlin runs it): the declaration renders a root per group, the call side builds closures for one | WP-J (J3) | open (no remover yet) |
| What WP-J closed with still open (ROADMAP §0ce "WP-J left"): `read_slots` unshrunk (above); §5.2's struct root groups; a lambda parameter of a list-of-positions type taking the root; no "one of" position; ~~the Kotlin backend comparing a mixed union's wrappers (J6)~~ (fixed by WP-KT: [kt-mixed-arg]); `walk(slice(squad), …)` failing rustc E0308 (J5b); a lambda answering a view that carries its path (J7); `zip_heal` over read-only lists (E0596) and `count(squad, hurt)` (E0499); the `__pick{N}_` internal error beside the independence error (the Rust rendering record §9.3 defect 3) | WP-J (found) | §5.2: WP-S's S3 (a struct handing its roots; one holding positions stays open, row above); the Kotlin comparison: WP-KT (done); `__pick{N}_`: the `?:` lowering, not this build; the rest open, after the roots-in-types build |
| ~~A fn value holds nothing for the concrete roots its type names (only its by-name captures, [fate-lambda-view]): Kotlin accepts a write, or a shape change, while a rootless holder keeps a fn value over the root (refused once Q lands); and the same for rule-2 sharing (a writable callback beside another argument reaching its root) and for a returned closure over positions; on Rust, the calls the retired rules refused are `rs-generic-proj:kept-callback` (J5b), clause (2) refusing a consumed bare `x: T` bound to a projection whose closure is returned or stored (`later`, `stash`), which reached rustc before J5b~~ — removed in the checker by WP-Q's first commit ([fate-held]: held roots by type, struct fields expanded; the position spares do not apply; rule 2 counts a fn value's writable held roots and what its body writes); what Rust still refuses is the next row's | WP-C3 | WP-Q (checker, done) |
| `rs-generic-proj:kept-callback` retired by WP-Q's second commit: clause 3 is the checker's (a lent Copy scalar read through the root beside a writing callback renders, copied out first); clauses 1–2 over the caller's places (`keeper(hurt, …)`, `shower(hurt)`, `later(get(xs, 0) ?: …)`, `stash(…)`, a rootless adaptor over `iter(xs)`) are `rs-generic-proj:shape` on Rust, which the checker accepts and Kotlin runs: a kept closure is `'static` | WP-Q | open (no remover: kept fn values with the caller's lifetime) |
| ~~roots.rs lowering of the AST (read by the `.from` sites); its opt-in and `derived_return` recording; `It(?i)` lowered to the opt-in; `keep_top`; `SigPrint`~~ | P1 | removed by WP-D (the readers read slots: a variable's own slot is no answered projection, `roots::own_slot_quals`; other slots' roots are the parameters writing them, `roots::root_params`) |
| ~~`iter fn` pass structs keep rootless borrows; round-trip/print tests skip `proj-type:rootless` in expanded code~~ | P2a | removed by WP-F's first slice (rooted at the borrowed parameters; emitted code unchanged, no presentation needed) |
| ~~Comparisons ignore links: `==`/`Hash` on `Ty`/`Qual` read neither `Qual.links` nor `Named.roots` (so do `same_claim`, `same_but_spelling`, `same_type`, `is_subtype`, `unify`)~~ — the relations read links since C2's third part; `==`/`Hash` stay link-blind (keys, union arm identity, `same_repr`), and so do `same_claim`, `same_but_spelling`, overload ranking (`spec_cmp`, `arms_cmp`) and a loop's fixpoint (`settled`) | WP-A2 | removed by C2's third part (the checker-fact sites reviewed there, COMPLETED.md's entry) |
| A mismatch only in a value's own projection links (`unsay_top_links`) at a `return` or a `let` annotation is not a type error: the flow pass's root diagnostics (fate links) report them; a result whose written roots the signature or the lend check refused is not checked against the returns. ~~An assignment to an inferred local differing only in roots (`types::is_subtype_but_links`) is accepted~~: removed by WP-F's third slice (Q4, `var-no-widen:roots`) | C2's third part | not scheduled (ROADMAP §0ce "Left by WP-F-late (FL6)": a diagnostic sweep moving `proj-local:root-mismatch` / `proj-readonly-return` to the checker) |
| Representation decisions link-blind through `types::same_repr`/`same_repr_tys` (IR builder `narrowed_local`, `retype_stmt`, exprs, erase, actors; Rust paths/body arm maps; Kotlin arm maps) and keyed by `Ty::key_display` (Rust `path_key`, `shapes`) — reviewed by J2 (ROADMAP §0ce WP-J2's call 4): every site stays link-blind, none chooses a representation by which root a link names | WP-A2 | stays (J2's review) |
| ~~A temporary argument's projection is rootless (`get(names(), 0)` is `Str in _`), not `T in None` = `T`: the backends represent a borrow of a temporary from the type today~~ — removed by WP-F's slice F2c (Q-F1: the temporary is a root of its own, `Str in names()`, [proj-root-temp]); added: **IR erasure drops a temporary's root** (`ir::build::erased::erase`), so the IR and the backends see the rootless projection they emit (WP-J, reading roots, decides whether a borrow of a temporary needs its root); and a temporary whose type holds unsaid roots (a callback's results) still gives none | WP-B; the erasure step F2c | WP-F (removed); the erasure step stays (WP-J: a borrow of a temporary needs no root, and a position into one is rooted through the argument chain, the Rust rendering record §3.1); the unsaid case WP-F-late |
| ~~A declared fn as a value, an effect member as a fn type, a lambda's type (C2's third part, `check_lambda`), and a call through a fn value whose contract does not name a parameter leave result roots naming the fn's own parameters unsaid (rootless) (`unsay_own_param_roots`, `fn_value_result`)~~ | WP-B | removed by WP-E (`Ty::RootParam`; `roots_by_param`, `fn_value_result` by index; `unsay_own_param_roots` and `unsay_roots_named` gone) |
| A type variable or a slot bound from a fn type's result binds its roots by parameter unsaid (`unify`, `infer_read_back`); a root naming an implicit a fn value drops is unsaid (`value_fit`). *WP-F-late's FL1*: an implicit's read-back takes a declared fn's result off its signature as written, slots bound by the position's arguments (`slotted_fit`), and a `RootParam(i)` read back is the roots argument `i`'s type names (`infer_read_back`); still unsaid at `unify` of a fn value's type (`map(p, keep)`) and where the argument's type names no root. *FL4f*: at `unify` a root `#i` is bound to the places the pattern's parameter `i` views (`map(p, keep)`); still unsaid where that parameter names a slot, another `#j` or no root | WP-E | WP-S (design §5.6: a callback's result binds the element's root); narrowed by WP-F-late (FL1) |
| ~~A group obligation's member and its candidate are matched with their roots by parameter unsaid (a candidate's `T in p` over its view parameter is the obligation's `T in r` over the struct's root)~~ — removed by WP-F-late's FL5 (`self` with its struct's roots, the candidate's slots kept and renamed, a result in a view parameter in its roots) | WP-E | WP-F (view roots from types) |
| ~~The presentation pass names a fn type's `Ty::RootParam` roots again by its contract's names, unsaid where it keeps none (`types::fn_roots_named`)~~ — removed by J2: neither backend applies it, no golden, checked-in tree or run-data program changed, and `types::fn_roots_named` is deleted | WP-E | WP-J (J2, done) |
| ~~The bridge: a binding's unsaid roots (rootless projection, unsaid view roots) filled from its fate links (`fill_unsaid_roots`); expression types are not filled. *WP-F's slice F2d*: still 240 fills over checker data, the corpus and the goldens (12 in std's sorted.sv), from the sources WP-S roots (lambda parameters at bare-`T` callbacks, callbacks' results) and the rest of the first slice's census (`K in _` map keys, view structs in a local's annotation or type argument, literals with spreads or defaults, adaptors' element type arguments); temporaries no longer reach it. *WP-F-late's FL1*: lambda parameters at callbacks over walks rooted (`held_projection_of`, `slotted_fit`); 109 fills left over salvo-core's and both backends' tests (ROADMAP §0ce "Left by WP-F-late's first slice"). *WP-F-late's FL3*: struct literals, spreads and destructuring rooted (`None` roots, [proj-root-none]; `copy` of a view left, a question for the user) and a type written in a body without roots fixed by its first write ([proj-first-write]); 117 fills at d3cbdf87 (after S5, I2), 93 after FL3 (85 of the old sites; the new tests' open locals add 8); *FL4a*: an annotation's roots from its initializer: 89; *FL4b*: view parameters' slots (`binder_at_view_root`), adaptor walks' callbacks (`element_roots`), picks' fields (`field_base_roots`), re-typed reads, `zip` temporaries (`owns_what_it_names`) and literals' deeper roots (`binder_roots_at`): 36 fills, 50 rootless expression types; *FL4c*: a copy of a view keeps its roots ([proj-copy-view]), a view into a string literal is in the constant root `'static` ([proj-root-const]), a fn type's view parameter writes its roots: 27 fills, 42 rootless expression types; *FL4d*: the one fn-typed implicit whose result wrote a slot nothing binds says its parameter (`Mut ListIter<T>(c)`; whether such a slot is refused is a question for the user): 25 fills, 42 rootless expression types (FL4c's census less the two sites, not re-measured over the suite); *FL4e's first commit* (a writable view's copy, a fn type's unbound result slot refused): 26 fills, 46 rootless expression types, measured; *its second*: a literal's field given a branch or a block (`join_value_roots`) and a field destructured out of a `None` root: 24 and 46; *FL4f's first commit*: calls through fn-typed fields and computed callees record their borrows (`record_fn_value_borrows`), a value's result `#i` read as the places its expected parameter views (`map(p, keep)`), and a field whose view roots are unsaid in the place it is a field of: 21 and 39; *its second*: an open local's reads re-typed at its first write (`open_reads`), what a call finds in one in that local, an argument-less call assigned to an inferred local in its roots: **no fill left** (no binding with unsaid roots has a link to fill from; the bridge is a no-op), 13 rootless expression types on final types, in three classes, two of them questions for the user ("Questions from WP-F-late's FL4f"; ROADMAP §0ce "Left by WP-F-late's first slice" lists the rest by source)~~ — removed by WP-F-late's FL5 (`fill_unsaid_roots` deleted; it filled nothing after FL4f) | WP-B | WP-F-late (after WP-S) |
| A struct literal's root a field names deeper than its own projection is read off the value's type only where the value's held fate links reach it (`literal_roots`, `binder_roots_at`), else the literal's roots stay unsaid (a list of views built by a call that links nothing) | WP-F-late (FL4b) | not scheduled (FL5 retired the wildcard without it: a literal whose deeper root its held links do not reach keeps its roots unsaid, which now fits no rooted position; no test reaches it); *FL4c*: a view written without roots as a fn type's parameter is refused (`proj-root-slot:unsaid`, the user's answer 3), so no lambda parameter of unsaid roots comes from one |
| A callback parameter the position leaves rootless (a slot or a `?Iter` source the scoring does not bind as the lead did) takes the value's parameter, typed by the lead (`types::fn_param_fits`, [proj-open]) | WP-F-late (FL5) | not scheduled (the scoring binds slots and sources as the lead does) |
| A group obligation's candidate whose result is in a view parameter (`in p` over `p: Mut ListIter<T>(?r)`) is taken to be in that view's roots, which holds for an iterator (it views only its roots) and not for a struct holding owned data (`check_obligation_list`) | WP-F-late (FL5) | not scheduled (the struct's own fields say which) |
| A fn value's type names a slot by the parameter whose type names it (`#i`, `slots_unsaid`), all of a multi-root view's slots alike (`Filtering(?i, ?e)`'s `in ?e` is `in #0`); a fit reads the slots precisely (`slotted_ret`), other readers of the value's type do not | WP-F-late (FL5) | not scheduled (slots in fn types) |
| A `?Iter` source parameter the body uses otherwise than by minting or copying (a capture, a call handing it on, no clause keeping it) gives the join of its argument's roots and the call's own temporary root (`source_places`): read-only and linked, so a writing callback over it is refused even where the callee hands `c` to one that only mints | WP-F-late (FL4g) | not scheduled (reading the walk through the callee `c` is handed to would say more) |
| ~~A local written without roots that something writes without fixing them (a removal, a named argument, a variadic, a uniform call of another shape, an assignment) keeps its written, rootless type at its reads (`refuse_never_written` excuses it, `open_written`); the FL5 assertion sees those reads~~ | WP-F-late (FL4g) | ~~not scheduled~~ — removed by WP-RB: a type written in a body without its roots is refused ([proj-body-roots]), so no local is open and no read keeps a rootless written type |
| ~~A local whose type, written in a body, leaves its roots unsaid and that no write fixes keeps the written (rootless) type at its reads (`never = Mut List<Str in _>()` read by `size(never)`; *FL4f*: one written later is re-typed at its first write, reads before it included, so only the never-written case is left); and a first write is learned only from an annotation's initializer (FL4a) or at a call whose arguments are its explicit parameters in order, at a writable parameter (`first_write_roots`): a write through a named argument, a variadic, a uniform call taking another shape, a `send` to a `Reply<…>` or an assignment leaves the roots open~~ | WP-F-late (FL3) | ~~WP-F-late (FL5: …)~~ — the never-written case removed by FL4g; the rest (open locals, the first-write forms that are not learned) removed by WP-RB: a body's written type names its roots ([proj-body-roots]) |
| The consistency check asks of a written (named) root only that it names a local in scope, skips parameters and lambda parameters, and covers a `for` element by its pass's roots (`check_link_coverage`); since F2c it skips a temporary's root (no binding links to one). *F2d revisited*: each exemption stays: a written root is the program's claim, which `[proj-local]` checks; a parameter's roots are its slots; a lambda parameter's are WP-S's; a `for` element lives no longer than its pass. *WP-F-late's FL2*: a parameter naming another parameter as a root is linked to it (`check_fn`), so the parameter exemption is no longer a gap in what poisons (ROADMAP's F2d defect closed); the check itself still runs at `declare_var` only | WP-B | WP-F-late (with the bridge) |
| **A binding's links are fully its type's only where `fully_rooted`** (WP-F's slice F2d, `cut_links_to_type`): a held link the type does not account for is dropped only where every value the type holds is a Copy scalar or in a named root and it holds no fn type; a type with an owned part (a callback's result may be a borrow it does not say), a fn type (captures), or unsaid roots keeps its links; links a value is reached through (not held) keep theirs; and the link-level collapse (`links_for_value`, the list link kept `apart`) is still the hand-written rule, since reading it off the types also folds views and aliases of parameters, whose links must stay live (measured: 24 call sites where the two disagree) | WP-F (F2d) | not scheduled (ROADMAP §0ce "Left by WP-F-late (FL6)": WP-F-late did not start it) |
| IR links renamed to IR local names (a narrowing alias to its storage) only where `Lower::ty_of` reads a type and in a call's `type_args` and `root_bindings` (`local_links`; the type arguments since J1), by resolving the spelling in scope, not by the checker's binding id; written types and declaration tables keep the source spelling | WP-B | stays (J1 extended it to type arguments; written types name parameters and slots only) |
| ~~A projection qual with no links (a temporary's, a field of a struct whose roots are unsaid, a slot taken out of a fn value's type by `types::unslot`; no longer a lowered slot, WP-D) matches any links, in the link-aware relations too (`types::chain_fits`); chains of different lengths compare on the links they share, lined up at either end (C2's third part; std's `filter`/`to_list` bodies over an iterator, seq.sv, need the inner alignment: `add(out, x)` with `out: Mut List<T in root & it>` and `x: T in root`, and `bind_pattern_slots` strips the slot's recorded tail from such an argument); since WP-E also a fn type's root by parameter bound out of it (row above)~~ — removed by WP-F-late's FL5: a rootless chain is open ([proj-open]: fitted by any, fitting none, taking the roots it meets in an invariant position), `chain_fits`, `struct_roots_fit` and `links_match_renamed` no longer match one against any; the entry-gate assertion ([proj-entry-gate]) checks that no expression type is rootless | WP-A2 | WP-F (moved from WP-D, which retired only the lowered slot's case; WP-E retired the declared fn's and the lambda's unsaid results, not the wildcard) |
| ~~Presentation pass (`salvo-backend`) showing both backends the old shape~~ — removed by J2 (`present.rs` deleted; Kotlin reads the IR as built; the Rust backend's own reading is the row on the opt-in above) | WP-C1 | WP-J (J2, done) |
| `root_bindings` read positionally from the written signature and the argument types (`record_root_bindings`, `slot_link_at`), not through fn types, union arms or qualifier arguments; none for stamped declarations, `iter fn` expansions, or a call naming a defaulted parameter that writes a slot | WP-C1 | WP-C2: declared fns' and (second part) effect members' calls from the `^name` slot entries (`sync_root_bindings`); the arguments a binding lists are still read positionally |
| ~~`proj?`/`proj!` read roots from fate links (`ir::flow` `Walker::probe` over `use_links`; positions in a root are the link's path, so `get(xs, 0)` reports `xs`, not `xs at [?]`)~~ — removed by WP-F's slice F3 (`ProjProbe::roots` from the place's type; `get(xs, 0)` is `xs at [?]`); added: where the type names no root, or unsaid ones, or a slot, the links' roots are reported (an owned field read off a projection, the bridge's sources) | WP-H | WP-F (removed); the fallback: not scheduled (ROADMAP §0ce "Left by WP-F-late (FL6)") |
| `Ty::RootedVar` not yet recognized by the `matches!(…, Ty::Var(_))` / `if let Ty::Var(..)` tests and the tuple matches of `unify`, `spec_cmp` (types.rs) and `tys_match_renamed` (single-type matches and the type-variable walkers already treat it as a variable) | WP-A1 | WP-C2 |
| 25 compiler comments saying `canbe proj` (15 lines left at S4; S4 rewrote the docs, std's doc comments and the LANGUAGE_SPEC rules that quoted it, and left the compiler comments: ROADMAP §0ce "WP-S4's agent's calls" 1) | P1 | WP-P |
| ~~"Hands out places" keyed on the name `next` (checker `answers_places_in_roots`; Rust `iter_places`, `positioned_walks`, `positioned_let`, `?Next` fills, `enumerate_positions`' step)~~ | P5b | removed by WP-G (`check::hands_out_places`, `FnDecl::hands_out_places`) |
| ~~The Rust backend's native spellings of std's list walks keyed on std fn names and modules (`list_walk_call`: `iter`/`reversed`; `enumerate_positions`: `enumerate`/`enumerate_rev`; `size` over positions)~~ — removed by WP-M (walk makers read off their signature, `ModuleEmitter::walk_maker`; `enumerate` over positions is std's own walk and step; `size` renders as any call); and by WP-M2 the fourth (`search_loop`, body.rs: a locator's `for` goes through the walk's own maker and step, the positions recovered from what the step hands out, `note_loc_walk`/`bind_loc_step`) and `locator`'s `get`/`first`/`last` over positions (by signature, `paths::answers_own_element` and the `Placed` branch) | before WP-G | WP-M (three of four); WP-M2 (the rest) |
| ~~A written walk on Rust steps a `Vec<usize>` of its source's positions collected where it is bound (O(n))~~ | P4 | removed by WP-M (the walk held detached from its list, each step made over it for the step only) |
| A list of positions given as a generic source (`total(hurt, …)` over `?Iter<C, It, T>`) is `rs-generic-proj:shape` on Rust ("it walks a source that is a list of positions"; Kotlin runs it; run data `iteration/iterating_generically.sv#over_a_list_of_places`, Kotlin; emit data `iteration/sequences.sv#a_function_over_a_list_of_positions_is_refused`) | WP-N | not scheduled: ROADMAP §0ce "WP-N left" (the body's walk would have to step the positions and resolve them in the root) |
| A generic body writing the elements of a source it mints its walk from (`each_in(c: C(?s), f: (x: Mut T), ?Iter<C, It, Mut T in ?e>)`) is `rs-iter-place:unsupported` on Rust at the body's walk (Kotlin runs it; run data `iteration/iterating_generically.sv#a_generic_for_writes_through_the_source`, Kotlin; emit data `iteration/sequences.sv#a_generic_for_writing_a_source_is_refused`) | WP-N | not scheduled: ROADMAP §0ce "WP-N left" (a root bundle for a walk minted inside, as [rs-root-bundle] gives one handed in) |
| Rust refusals WP-X added for checked programs Kotlin runs: `rs-fn-field:writes-capture` (a kept lambda assigning a capture), `rs-handle:generic-use` (a `use` of a handler at the enclosing fn's type variable), `rs-slot-root:concrete-element` (an owned list at `List<Fighter in ?r>`); and `rs-canbe-proj:elem-written` widened to an element a handle took out of a read-only list parameter (`zip_heal`) | WP-X | open (no remover: shared mutable captures; non-`'static` handlers; the generic concrete-element rendering) |
| Rust refusals WP-X2 added for checked programs Kotlin runs: `rs-loc:handle-rebound` (a local holding a position assigned whole, `largest`), `rs-fn-field:recursive-callback` (a closure handed round a call cycle of kept callbacks), and `rs-slot-root:element` widened to a union of a slot and its bare variable (`-> T in ?s \| T`, `h4(a, copy)`) | WP-X2 | open (no remover: a rebindable handle binding; `Arc<dyn Fn>` kept callbacks; the owned arm's representation apart from `T`'s) |

## 7. Status

| WP | Lane | Entry gate | Status | Commit |
|---|---|---|---|---|
| P0 | — | user approves the plan | done (branch `wip/point17`; WIP.md retired; lands with H) | |
| H | main | P0 | done | 9eb64e64 |
| A1 | main | H | done | 91f54282 |
| A2 | main | A1; **stop: user checkpoint after** | done (user checkpoint passed) | ab35fc26 |
| B | main | A2 | done | 22997776 |
| C1 | main | B | done | fc5df13c |
| C2 | main | C1; ROOTS_IN_TYPES.md §5.8 answered (done 2026-11-21); **stop: user checkpoint after** (shown; answered 2026-11-21) | done: part 1 (1f12676b, 792/792, 3m40); part 2 (3a4a319b, 793/793, 3m20); part 3, link-aware relations (780052a7, 794/794, 3m20) | 93e60f09, 1f12676b, 3a4a319b, 780052a7 |
| C3 | main | C2 | done (794/794, 4m00) | ff638e6b |
| D | main | C3 | done (794/794, 3m57; pass-struct rooting, print/round-trip un-skip, `It(?i)` sweep and the wildcard moved to WP-F) | 6660b11a |
| K | main | D | done (796/796, 5m05) | 7179acf7 |
| E | main | K | done (797 tests, 4m28; wiki regenerated after) | 3ff9482c |
| F | main | E; consistency check clean; no rootless qual | done as far as before S: F1 b5a94ee9, F2a d5310067, F2b e4716b7c (Q4, Q-F2), F2c 856a0cdf (temporaries, 800/800, 4m03), F2d 80c044e2 (partly, 4m09), F3 960cfcab (partly, 3m57); left items moved to F-late | b5a94ee9, d5310067, e4716b7c, 856a0cdf, 80c044e2, 960cfcab |
| R | main | F's second slice; §8 item 7 | done (798/798, 2m55) | db0af35d |
| K2 | main | K | done (802/802, 4m21) | 3a77830e |
| F-late | main | S | done except FL6's collapse-from-types, `[proj-infer]` where not fully rooted, the `let`/`return` exemptions and the `proj?` fallback (ROADMAP §0ce "Left by WP-F-late (FL6)"): FL1 2564646b, FL2 17272d3b, FL3 55390b51, FL4a fb9da98d, FL4b 5a13c3a1, FL4c 90adf805, FL4d 3cd7fc0e, FL4e 7a6e1a5d 81b8b0ad, FL4f 848ac232 8b13dd15, FL4g b7af24db, FL5 2a8518ad (wildcard and bridge retired, entry gate), FL6 (this) | 2564646b … |
| G | main | F | done (802/802, 4m14) | 2b6dbf20 |
| L | main | G | done (802/802, 3m55) | 8258c565 |
| J | main (sequential) | E, G | done: J0 design (record in COMPLETED.md "Design record: Rust rendering of roots in types"), J1 0694730c, J2 f097b25b, J3a f76c55f7, J3b 7f7f3c40, J4 3d49bfbf, J5a 0bb1a444, J5b e26f3863, J6 5ea341e8, J7 1c89c890, J8 b7de9722 (each green, 3m12–5m10); `read_slots` left open | 0694730c … b7de9722 |
| C4 | main | before J3 | done (810/810, 3m58) | 99129e96 |
| KT | main | J6 | done (814/814, 3m59) | 6cd00a53 |
| L2 | main | L | done (814/814, 4m09) | 9bc78531 |
| L3 | main | L2 | done (814/814, 4m32) | e7a71400 |
| E1 | main | L3 | done (814/814, 3m46) | 4f3e1d2c |
| X | main | N | partly: 699304f0 (815/815, 3m08); left items → X2 | 699304f0 |
| K3 | main | X | done 6cbf1f42 (815/815, 227s) | 6cbf1f42 |
| RB | main | K3 | done c2cc5014 (816/816, 236s) | c2cc5014 |
| IN | main | RB | done 8935c4d4 (816/816, 297s) | 8935c4d4 |
| X2 | main | IN | todo | |
| I | main | S; checkpoint held 2026-11-21 | done (814/815 + wiki regenerated, 3m33) | 78ab1c25 |
| M | main | E1 | done (814/814, 3m55); `search_loop` left for the user (ROADMAP §0ce "WP-M's agent's calls") | 1fcae9d5 |
| S | main | M | done: S0 3295ba0a, S1 f0c1c702, S2r b45672a6, S2 9d776c72, S3 0fd317b3, S4 e521501b (each green) | 3295ba0a … e521501b |
| Q | main | S | done: Q1+Q2 9aa1f12a (815/815, 3m54), Q3 31f22d9c (815/815, 3m21); clauses 1–2 over the caller's places stay Rust refusals (`rs-generic-proj:shape`, §6) | 9aa1f12a, 31f22d9c |
| S5 | main | N | done (815/815, 4m48) | 440b7764 |
| M2 | main | N | done (815/815, 3m23) | f7cd7a06 |
| I2 | main | N | done (814/815 + wiki, 5m17) | d3cbdf87 |
| N | main | G, L, J, I, M, S, Q | done (813/815 then the 2 expected fixed: snapshot, wiki) | e49ce42e |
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
5. **A slot only a callback's result could bind** (2026-11-21, raised in
   WP-C2): the slot moves onto the callback's result, `map<It, T, U>(it:
   Mut It(?i), f: (x: T) -> U in ?u, ?Next<It, T in ?e>) -> Mut
   List<U in ?u>`, so the callback's return type binds `?u` (`None` for
   an owned result) and `map` keeps collecting projections. Same for
   `mapping` (its `next`, `detach`) and map.sv `to_map`. Built in WP-C2.
   *Revision 9*: unnecessary at the end state (ROOTS_IN_TYPES.md §5.6,
   Q-G3, pending the user's confirmation): with generics binding
   projections a plain `U` collects them, so WP-S drops the result slot.
7. **WP-F's and earlier packages' questions** (2026-11-21, after F's
   second slice):
   - **Q-F1** a projection into a temporary gets a root kind naming the
     temporary (printed like `Str in names()`), which never outlives its
     statement; the backends never see it. Built in WP-F.
   - **Q-F2** a view struct written without its roots: refused in a result
     and in a parameter (`c: Cursor(?c)` is written); in a body (a `let`
     annotation, a constructor's type argument) an omitted struct root is
     inferred, as an omitted type argument is. Built in WP-F.
   - **Q-F3** a root that may be one of several places is spelled with
     `|`, for projections and struct roots alike: **`X in (t | s)`**
     (replacing `X in (t, s)`) and `Two(t | s)`; commas keep separating a
     struct's distinct roots. Built in WP-R.
   - **Q4 (C2 part 3's question)** an unannotated local's type fixes its
     roots at its initializer: `best = n` with `n` in another root is
     refused, and the message says how to widen it (annotate the local
     `Str in (names | others)`). Built in WP-F.
   - **Q5 (WP-K's call 5)** an effect's and a handler's type parameters may
     take `!canbe Mut`, their members seeing it as a qualifier's do. Built
     in WP-K2.
6. **Revision 9's questions** (ROOTS_IN_TYPES.md §5.8, 2026-11-21): the
   user took every recommendation, Q-G1 to Q-G8 (Q-G5 option (a)), and
   approved revision 9 for the build.
4. **The process** (§5), the single parallel lane and the `wip/point17`
   branch: approved. §5 is lifted into AGENTS.md "Large changes".

## 9. Review history

Revision 9 (2026-11-21) took five rounds (findings B1–B16, N1–N21;
AGREE in round 5). The main changes they forced: C2 keeps the result-side
sweep and answer 5; free binding moves to a new C3 under a byte-identical
gate, with an interim Rust refusal equal to what the retired rules
refused; the handler and closure holes found on the way are closed (C3,
Q) or recorded; `It(?i)` binds own roots and mixed unions bind arm by arm
(Q-G7, Q-G8); J's narrowed refusal is decidable from signature and call.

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

## 10. Revision 9: generics bind projections (2026-11-21)

The user's direction (ROOTS_IN_TYPES.md §5): type variables bind any type,
projections included, invariantly; roots are written where a signature
shares a place between two arguments or keeps one past the call. What it
does to the plan:

| Package | Change |
|---|---|
| C2 | The switch alone: revision 8's result-side sweep and answer 5 (WP-C2b salvaged whole), Q-G7's `It(?i)` binding, Q-G8's arm-by-arm slot binding (per-arm slot entries); [proj-type-var] unchanged; ROADMAP gets the existing defects reviews 9.1–9.3 found |
| C3 (new) | Free binding (retire `proj-type-var:rooted`/`held` and the call/body rules); the handler refusal (Q-G5); the actor negative case; the closure links for results and writable arguments that may hold a fn value; the interim `rs-generic-proj:unsupported` = what the retired rules refused; byte-identical gate; [proj-generic-lend] unchanged |
| D | Consumer sweep kept for Rust only; `TypeParam.canbe_proj` kept, derived from slots (`It(?i)` included), until J |
| K, E, F, G, L, I, M | Unchanged |
| J | J0 design note first; call-site callbacks; a place trait (not `Proj`) for type variables under a link; closures at slotted fn-type parameters take the root; fn-typed struct fields over declared roots; mixed unions at a type variable; bundle kept for adaptors; the interim refusal narrows to `kept-callback` |
| S (new) | Q-G1's narrowed lend; std's slots reduced to §5.4's criterion; adaptors rooted (Q-G4); answer 5 dropped (Q-G3); bundle retires; Projections.md's generics sections rewritten |
| Q (new) | Fn values hold their types' concrete roots; the view rule and independence count them; a `use` holds its handler's constructor arguments; `kept-callback` retires |
| N | After S and Q |

K5 (a) (Q-G2) is revisited after J, in S, if the user keeps it read-only
for now. The parked extension (a by-name capture handed when its root is
handed) goes to ROADMAP's "Recorded, not scheduled" with C2's commit.

