# UNION_TAGS.md: declared union tags and explicit union conversion with `::` (Phase 1)

Working document for a multi-package build (revision 13, Phase 1 only, after review rounds 1 to 12 and the user's answers on 12b). Background and the options weighed are in
UNION_VS_ENUM.md (exploratory). **Phase 2 (representation, canonical order, wire, row variables) is split off into UNION_REPR.md**, parked, with the
review findings it must answer (user, 2026-12). The decisions in sections 4 and 12 are the user's, taken in discussion in
2026-12; a decision not listed there is not decided. Status: **PLAN, review AGREED (rounds 12 and 13); awaiting the user's approval. No package may start
before the user approves** (AGENTS.md, "Large changes: plan, review, then build").

## 0. Working document: resume here

**This file is the working document of the build** (user, 2026-12): an orchestrator after a context clear, and every package agent,
starts here. The user approved the plan and said to proceed through the packages without stopping unless a decision is needed.

- **How the build runs.** One sub-agent (gpu-coder) per package. Its prompt carries the package's section 7 text verbatim and points at
  `notes/UT-standing-rules.md` (standing rules, stop rules, report format; gitignored) and this document. The agent keeps resumable notes in
  `notes/UT-<package>.md` and does not edit this file; **the orchestrator** updates the status table (section 13) and this section after
  each package, reviews each package's diff with a reviewer agent before its full test run, empties `tmp/` (keeping `tmp/timelog.txt`) and
  prunes worktrees after each commit.
- **Resuming a package after a failure or turn limit:** check `git log`, `git status`, `git diff --stat` and `git diff --cached --stat`;
  read `notes/UT-<package>.md`; back up the diff to `notes/UT-<package>-run<k>.diff`; re-dispatch the same package with a RESUME NOTICE
  (review the existing diff, keep or fix or drop, then finish).
- **Hard stops for the user:** a language question raised by a package; a package that cannot go green. (The per-kind counts for 4b, 4c
  and 4e and the sweeps of 7, 9 and 10 are approved: section 12 items 19, 20, 23, 24.)
- **Before the handover:** a fresh nextest (`SALVO_E2E_FRESH=1`), `bash modules/aws/check.sh`, the demo's diagnostics count unchanged
  (`cd demo && ../target/debug/salvo analyze`), and the time report.

**Stopped after** package 6b-3 `3e4d09f9` (the last package dispatched). **Redirected 2026-12:** the user moved the union work to nominal
named unions and free unions (NAMED_UNIONS.md); packages 6b-4 to 11 are not dispatched, and this plan retires into NAMED_UNIONS.md's
build plan. Done: 6b-2 `048bfa93`, 6b-1 `92793089`, 6a-ii `228c0eeb`, 6a-i `69db0d3c`, 4e `5c76b07d`, 4d `0a90e0dc`, 4c `797c98d4`, 4b `c504d4f9`, 4a-ii `55e7dd06`, 3b `734392d6`, 4a `cc018a51`, 0 `8bb979e5`, 1a `c09b5167`, 1b `99afa923`, 2 `0d72b612`, 3 `61ebdf87`, 5 `913e7183` (lanes run serially because the disk is ~90% full). Done before package 0: the user's std edits committed with their regenerated output (`f15be10f`,
warm nextest 858/858 in 3m24s), and the planning documents committed.

**For the final report** (the orchestrator appends a line per item: an agent's call that changes what programs accept, a measurement,
something left):
- Package 0 counts (`notes/UT-0-*.txt`): widenings 47 (argument 41, typed local 6); collapses 6 (all new pins); dispatch by kind
  (distinct sites, succeeded/failed): call 30 (21/9), dot call 9 (6/3), field read 20 (15/5), operator 33 (9/24), `?.` link 35 (25/10),
  `?>` link 4 (4/0), interpolation 37 (33/4), implicit fill 34 (30/4), fill from an interpolation 5 (4/1). Failures are an upper bound
  (overload probes). These are what the user approves before 4b, 4c and 4e.
- Package 0 added `CoerceSite::Element` for `xs[i] = v` (a label only); whether 4a refuses a union widening at an element write is asked
  of the user (recommended: exempt, like a field write).
- Package 1a: new rule `[union-arm-entry]` (ids `:several`, `:split`, `:no-arm`; `:no-arm` a guard with no reachable test). Conversions a
  backend builds itself (narrowings, generic spans, fn-value adapters) still pair arms by identity; the Rust path for a `Rewrap` lent into a
  field of borrowed arms has no dedicated test (notes/UT-1a.md).
- Package 1b: rule `[union-collapse]`, IR node `ExprKind::Collapse`; a new site `CoerceSite::InferredLocal` (an assignment to a local whose
  type was inferred, `let c = 0; c = read()`) does **not** collapse yet; asked of the user (recommended: collapse, as a typed local).
  **Package 4a must treat `InferredLocal` like a typed local** and expect the labels `inferred-local` and `return` (expression lambda bodies)
  in its listing comparison. Pre-existing, not changed: in a kept parameter `s: NonEmpty Str | Str | Int`, `let t: NonEmpty Str | Str = s`
  after `if s !is Int`, or `return s` in the `Int` arm, is reported as a move of `s`.
- Package 2: `assert!(x: T)` keeps a single-`:` re-typing inside `assert!` only (decision 12.4 read literally; `salvo fmt` rewrites it to
  `::`); `:=` now lexes as `:` `=`; `{ "a": 1 }` now reports `syntax-expected:expression`; the ROADMAP defect "a block whose first line is a
  re-typing reads as a struct literal" is gone. Orchestrator's call for package 3: `place = place :: T` folds into `Stmt::Retype` only when
  the list is a drop or keep list; with a written type or the bare form it stays an assignment with a conversion.
- Package 3: ids `qual-retype:no-expected`, `:type-variable-target`, `:missing-arms`, `:container`, `:place-union`, `:no-conversion`,
  `:stmt-conversion`; the fold is syntactic, so `s = s :: Str` on `s: NonEmpty Str | Str` still folds into `::=` (`union-base`), recorded in
  ROADMAP 6.5; `x :: == y` needs `(x ::) == y`; a re-typing at a typed `let` now collapses (no output changed); the not-a-tag half of the
  keep-list rule waits for tags (package 5/6a-i). The package reviewer blocked twice; both rounds' findings were fixed and a third round
  was not run, so package 4a's reviewer also looks at package 3's re-typing code.
- Package 5: `tag-decl:clash`, `tag-application:not-yet`, `tag-application:not-a-tag` (`Mut x` used to be a parse error); transitional
  refusal by name for `Good List(..)` (joined into `Good_List`) and `Good P {..}`. **For 6a-i:** `Good(x)` is an `Expr::Call`, `Good List(..)`
  and `Good Bad(x)` are joined calls with no record of the run of names; `Symbols.tags` is not built (`ModuleScope::tags`, `Meaning::tag`,
  `ScopeIds::tags` exist); a tag in one `std.core` module is not compared with a type in another (matters in packages 9 and 10).
- Package 4a: rule `[type-widen]` (`type-widen:explicit`), `type-union:no-whole`; 40 widening sites swept to `::` and 4 no-whole sites;
  agent's calls: `takes(read())` was dispatched per arm, so `check_dispatching` now refuses a dispatch whose every arm reaches one declared
  fn with a non-union, non-generic parameter (`arm_wise_dispatch`, `Callee::Fn` only; effect members stay per arm until 4b); a bare `::`
  argument is applicable to a parameter its subject converts to; an `over` leaf's part operands are exempt; only the bare `::` exempts an
  argument; a bare `::` operand of an operator is still `no-expected` (`(u :: Int) == w`); own implicit before declared fns (`to_str(u)` with an
  own `?to_str` over `Int` is refused even when a declared `to_str` takes the union whole); `modules/aws` glue regenerated (stale from
  `f15be10f`). **Asked of the user:** a union of `Mut` arms widened at a call (`grow3(v)` with `v: Mut A | Mut B` into `Mut A | Mut B | Mut C`)
  is left implicit for now (package 3 refuses `::` on a place). **User chose (c)** (section 12 item 25): package 4a-ii.
- Package 3b: `Checked::retypes` rows and IR `Stmt::Retype`, spelled by the opt-in helper `salvo_backend::retype::spell_as_narrowings`;
  rule `[ir-retype]`; removed ids `qual-retype:stmt-conversion`, `:not-a-place`, `:union-base`, `:base-mismatch`; `xs[i] ::= Str` is now an
  ordinary assignment; new ROADMAP defect 0ci (a duplicated assignment target evaluates its subscript twice, `xs[at(0)] += 1`). **Asked of
  the user:** only `place = place ::` forgets a narrowing; `x = y ::` reads as the value written (as package 3 built it).
- Package 4a-ii: `is_relend` (same kind of arm and same claims; owned arms of a mixed union carried; `None` may be added); open defect in
  ROADMAP 0cf: a re-lend bound to a local (`let w: Mut A | Mut B | Mut C = v ::`) runs on Kotlin and is the loud `rs-mut-field:copied-binding`
  on Rust (orchestrator's call: a backend gap, left as a loud refusal, not refused in the checker).
- Package 4b: 24 call sites swept to `over *` (all tests; none in std, modules or examples); the refused call keeps its own id with a hint
  naming `over`; `assert!(x: T)` is `type-assert:in-assert`; `over` emits a branch chain where dispatch emitted a switch (same tests, same
  order; compared site by site against a baseline compiler). **For the handover check:** the user's `demo/json.sv:52`
  (`json.value.to_str()` on `Int | Long | Double | Float`) now needs `over *`, so `salvo analyze` in `demo/` reports 7 errors instead of 6;
  `demo/` is the user's and was not edited.
- Package 4c: operators, field reads and `?.`/`?>` links that needed per-arm dispatch are refusals asking for narrowing (a link's
  sentence never names `::` or `over`); sweep in tests only (fields 13, operators 6, `?.` 25, `?>` 4; record in `notes/UT-4c.md`).
  Four operator refusals changed id `call-union-arms:unresolved` → `call-resolve:no-overload`. Found (ROADMAP 0bu, loud rustc errors,
  not wrong output): writing through a narrowed `Mut` arm (`when m { is P { m.items.add(5) } }`, E0596) and `over *` after `is A | B`
  from `A | B | None` (E0308); a refused link's `? | None` cascades into a second diagnostic.
- Package 4d: the tries are replaced by direct questions (`read_first_ok`, `arm_wise_param` ranked by `spec_cmp`,
  `narrowing_may_help`); `call-union-arms:unresolved` became `interp-union:unresolved`. Can differ from 4c only in erroneous
  programs: arms fitting several fns `spec_cmp` cannot rank now get the `over` sentence instead of `type-union:no-whole`; an
  operator's narrowing sentence may appear or vanish where std overloads judge differently from a per-arm try. Unverified: refused
  call sites may no longer count as LSP references.
- Package 4e: an implicit fill over a union outside an interpolation is refused with the carved form (`println(u) over *`);
  interpolation and `assert!` text keep per-arm fills behind the checker flag `in_interp`. `[call-union-arms]` retired: refusal text
  under new `[union-refusal]`, fill chain under `[interp-union]`. Sweep 25 test sites (16 `over *`, 9 explicit `to_str` lambda, 4
  interpolation where `over` cannot carve: a nested union or a view). **demo/ analyze now 9 errors** (was 7): two `expect_eq` calls in
  `demo/json.test.sv` whose `?to_str` is over a union now need `over`. Found (ROADMAP 0bu): Kotlin emits `if (())` for `over *` on a
  subject narrowed by `if t is None`'s else (loud); `over *` on a view of a union treats it as one arm.
- Package 6a-i: `Ty::Tagged`; a payload-less tag carries the empty tuple (not "None-unit", which would let `Timeout` pass where
  `None` is expected). `Good List(1, 2)` / `Good P { .. }` are `tag-application:joined` (hint `Good(List(1, 2))`). `tag-payload:not-yet`
  also refuses `once`, effect claims and place claims, checked on every expression's type (a generic call can put a borrow in a tag).
  The reviewer's round-2 fixes had no third review round; 6a-ii's reviewer also covers `69db0d3c`.
- Package 6a-ii: tags lower and run on both backends; the wrapper tag is kept only on an erasure clash. 6a-i's fixes held up under review.
  Two silent wrong programs found and refused (a single tag over a union read as true by `is`; `T?` bound to `Good (Int?)` differed
  between backends). Pre-existing defects recorded: ROADMAP 0ck (Kotlin ClassCastException narrowing after `if r is Ok { return }`),
  **0cl (`x is Str` on a plain `Int` decided true: silently wrong, pre-existing)**, 0cm (Rust traps on a `when` arm over a tagged `None`).
  Open user questions: does `is Int` on `Good Int | Bad Int | Int` select only the plain arm (package 8)? Is refusing a type variable
  bound to a tag over an optional payload acceptable until Phase 2?
- Package 6b-1: the claim predicates see through tags at their definition; the claim-inside-tag lowering was already built in 6a-i
  (new rule `[tag-claims]`). Orchestrator call for 6b-2, on 6b-1's assessment: move each `check.rs` shape site (by script, ~216, plus
  ~150 read by hand) rather than make `strip_quals()` see through tags, since a forgotten identity site would silently read `Good Int`
  as `Bad Int`, while a forgotten shape site is a loud refusal. `is_basic`/`is_bool` keep tag identity for now; open user questions
  (ROADMAP 0cj, with package 8): is `Good Bool` a condition? is `g == u` (`Good Int` vs `Good Int | Bad Int`) a comparison by arm?
- Package 6b-2: 35 shape sites moved, 336 kept with reasons (`notes/UT-6b-2.md`). **Found: HEAD silently accepted `g.n = 1` and
  `g[0] = 1` through an immutable tagged base** (now refused). So a hazard test skipped on an unrecognised type fails *open*: 6b-3 audits
  the hazard tests named in the notes. `Good Int + Long` / `Good Int < Long` now accepted (promotion through a tag, by
  `[tag-transparent]`). Open user question (ROADMAP 0cj, package 7): `-g` (`Good Int`) and `"a" + g` (`Good Str`) are refused by the
  unique-shape home rule; should they take the payload?

## 1. Scope in one paragraph

Phase 1 changes the language surface and the checker, and **nothing in the emitters' representation of unions**. Union arms that
discriminate by role (`Ok`, `Err`, `Errs`, `Thrown`, `Emitted`, and the payload-less `Finished` and `End`) become **declared tags**
(`tag Ok<T>`) instead of provenance qualifiers: one payload type per tag in a union, transparent (an `Ok Int` still passes to
`f(Int)`), applied by prefix (`Ok x`). Conversion of a union is written with the re-typing form, which moves to `::` and `::=` and
gains a bare postfix `::` meaning "to the expected type" (`report(b ::)`); widening or narrowing a union at a call argument or a typed
local is explicit, a union that fits a non-union argument is an error, and **automatic per-arm dispatch is dropped in favour of `over` (and of explicit narrowing), except that a plain string interpolation keeps its per-arm behaviour**. The collapse and re-wrap defects of ROADMAP.md section 0cf are fixed on the way. At run time tags stay what `Ok` and `Err` are
today: wrapper tags in positional `UnionN` arms; a lone tagged value is its payload. Claim-like provenance qualifiers, `Other`,
state-qualifier arms and projection arms are **not** touched, and **deduction clauses are not touched**. Phase 2 (UNION_REPR.md): flat
generated enums and tag classes, canonical order, the wire byte, specialisation, row variables.

## 2. Starting state and preconditions

- HEAD is `764c9512`; the `over` build is committed and DISPATCH_OVER.md is retired (its record is in COMPLETED.md; what it parked is
  in ROADMAP.md section 11).
- **The working tree has uncommitted edits that are not this work's**: `demo/demo.sv`, `lib/std/core/basic.sv`,
  `lib/std/core/result.sv`, and untracked `DATA_STACKS.md`, `PROJ_TODO.md`, `SLICES.md`, `UNION_VS_ENUM.md`, `UNION_REPR.md`, `UNION_TAGS.md`, `.vscode/`,
  `demo/build/`, `demo/file.sv`. **Precondition, verified by the orchestrator before package 0 starts:** the user commits or moves
  aside the std edits to a local `wip/<name>` branch, never stashed or reverted. Every package stages explicit paths only.
- Section 3 lists what is **parked, not built** (`Unions.md` marks those sections *(new)*). The plan builds on today's code.
- Maps and reviews (gitignored, outside `tmp/`): `notes/UT-map-syntax.md`, `UT-map-checker.md`, `UT-map-backend.md`,
  `UT-review-r1.md`, `UT-review-r2.md`, `UT-review-r3.md`, `UT-review-r4.md`, `UT-review-r5.md`, `UT-review-r6.md`, `UT-review-r7.md`, `UT-review-r8.md`, `UT-review-r9.md`, `UT-review-r10.md`, `UT-review-r11.md`. Line numbers drift; the function names are the anchors.

## 3. What the code actually does today (verified)

1. **Tags are qualifiers in a flat sorted list.** `Ty::Qualified { quals, base }` (types.rs:411); `Ty::qualify` (:869) sorts and
   de-duplicates, so `ok(ok(1))` has the type `Ok Int`. There is no `Arm` struct in the checker; `Arm.type_hash` exists only at
   comptime (comptime.rs:6593) and already differs for `Ok Int` and `Err Int` (`arm_identity_at` :2547 falls to `normalized(arm)`
   when an arm has qualifiers). `Ty::Qualified` is matched at 124 sites in check.rs, 65 in types.rs, about 53 in the Rust emitter
   and 5 in the Kotlin emitter.
2. **Collapse is not implemented** (ROADMAP.md section 11.5 is parked design). A union passed into a non-union slot, at an
   annotated `let` or as a call argument, passes `is_subtype` (types.rs:2183) and nothing converts (`coerce_repr`, check.rs:40128);
   this is ROADMAP.md section 0cf, which also lists a re-wrap across tags that panics at run time and `NonEmpty Str` entering the
   wrong arm.
3. **`!canbe Err` is not implemented** (ROADMAP.md section 11.3).
4. **`[qual-arm-infer]` is not applied to call arguments**: `infer_provenance_arm` has three callers (return check :34574,
   `coerce_repr` :40074, :40123); `arg_fits_param` (:11964) never consults it, although LANGUAGE_SPEC.md:3826 says it does.
5. **The arm map is not computed in core.** `ConvertStep::Rewrap { from, to }` carries types; both backends pair arms by type
   (`convert_union` body.rs:3933; `rewrap` mod.rs:2615).
6. **The emitters take union positions from the TYPE's written arm order, not from the IR**: Kotlin `union_arm` (mod.rs:635),
   `rewrap`; Rust `convert_union`, `narrow`, `held` (body.rs:1037). About 100 `value_arms()` calls in the emitters, plus
   `PassDriver.emitted_arm` and `ArmTest::Arm(d.emitted_arm)` (ir/build/body/exprs.rs:3487, nodes.rs:491), `emitted_arm_ty`
   (check.rs:49002, which returns the written index), the linear arm indices, and `literal.rs` `layout`/`to_runtime` behind
   `runtime_arm`/`runtime_groups`/`runtime_size`/`lower_tables` (used by the checker at check.rs:6462, 6625, 38890, 38895).
7. **`over_position` refuses a tag-qualified union** (over.rs:534): `f(e) over Str | Bool` with `e: Err (Str | Bool)` is
   `call-over:no-subjects`; a `when` over a qualified union is `when-union-subject:qualified-union` (check.rs:39219).
8. **Re-typing** is `Expr::Retype`/`Stmt::Retype` (ast.rs:2514, 2197), gated by `pair_depth` (parser.rs:6747-6755). Its list is
   qualifier names only (`RetypeKind::Keep(Vec<TypeRef>)`, a `TypeRef` is one name plus arguments, ast.rs:1942); `retype_of`
   (check.rs:31738) refuses a base on a union. `_` is not a type. There is no `::` token. A `:` after an `over` clause is refused on
   purpose (`call-over:trailing`, parser.rs:6858; `over_refusals.rs:50`). `Stmt::Retype` only narrows a place and writes nothing
   (`retype_stmt`, body.rs:983); the IR lowers `Expr::Retype` as its subject with the new type (exprs.rs:455-466).
9. **The wire tag is a position**: one byte, the arm's index over the declared arms (wire.rs:25), in both codecs;
   `canonical_ty` (wire.rs:383-390) hashes a `Qualified` as its base and a union in written order, so tag names are not in the
   protocol hash; actor message unions are in member declaration order (wire.rs:29-31).
10. **Unions are generated per arity**: `union_sizes: BTreeSet<usize>` in both backends; 35 hand-built `unions::Union{n}` lines in
    Rust, 20 `salvo.Union{n}` in Kotlin.
11. **The suite checks documentation and tooling in every package**: `the_wiki_is_current_when_present` (docs_tests.rs:66),
    `every_diagnostic_id_names_a_defined_rule` (:222), `std_doc_examples_check` (:203), `std_compiler_known_names_are_tagged` (:289),
    the formatter corpus (`fmt_tests.rs`, `tests/print/*.sv`), `keywords_are_fully_categorized` (lang.rs:638).
12. **Bare variable arms exist in std**: `eq<T>(a: T?, b: T?, ...)` and `hash<T>(value: T?, ...)` in lib/std/core/union.sv (:45, :66)
    are the bare-variable-takes-the-rest case (LANGUAGE_SPEC.md:2236-2255, Q14); `...T` appears in the Rust emit test
    `union_spread.sv` and a regressions run test. Rust runs them through `[generic-union-span]` (BACKEND_SPEC.rust.md:2930;
    nested positional `Union2<Union2<&A, &B>, &C>`, `lend_nested`, `bind_type_vars`). Two bare variable arms are exactly one each
    (LANGUAGE_SPEC.md:2224-2262); that rule is unchanged.
13. **`Finished` is a struct today** (`known::FINISHED_STRUCT`; about 350 `Finished` and 394 `Emitted` lines in `.sv`), `Emitted`
    carries a projection payload (`Emitted (T in ?l)`, list.sv:1003, deque.sv:352), and `emitted_arm_ty` expects exactly two arms.
14. **Counts, `.sv` word-boundary** (review round 2): `ok(` 164, `err(` 128, `errs(` 8, `emitted(` 200, `thrown(` 5, `finished(` 232
    (about 740 sites), plus about 70 in Rust test strings and 100 in `.md`; `:= -Q`-style re-typings: 50 lines, 41 of them naming `Ok`,
    `Err`, `Emitted`, `Thrown`, `Finished` or `End`. `grep -w tag` over `.sv` has 244 hits (fields, locals, `fn tag`).
15. **How overloads that differ only in a qualifier are emitted**: `[fn-emit-name]` (naming.rs:1-40) tells overloads apart by a
    suffix spelled from the parameter types, first with qualifiers at level 2 (`swap__MutList_IdxInt_IdxInt`), so `f(Ok Int)` and
    `f(Int)` already get `f__OkInt` and `f__Int`; a tag is written like a qualifier in a type, so the rule applies unchanged.
    Ranking is `[fn-overload-rank]` (LANGUAGE_SPEC.md:5763) through `arg_fits_param`.

16. **`maybe_coerce` is reached by the generic coerce inside `check_expr`** (check.rs:33673, 129 callers with `expected: Option<&Ty>`),
    through which return, annotated `let`, field, default and typed-local assignment all coerce (`Stmt::Assign` calls
    `check_expr(value, Some(&expect))`, :32360-32440); it has no site. Three callers reach `coerce_repr` directly (11295, 33208, 34342).
17. **A lone `Ok Int` is an `Int` at run time** (the qualifier is erased and the wrapper exists only on union entry); `Ok (Ok Int)` is
    therefore also an `Int` there.

## 4. Decisions this plan builds

| Decision (user, 2026-12) | Package |
|---|---|
| Re-typing is `e :: List` and `place ::= List`; old forms rewritten everywhere, no compatibility | 2 |
| The `a: b` pair sugar and call-argument `k: v` stay; **deduction clauses do not change**; `type!`, `proj!`, `assert!` stay on `:` | 2 |
| `::` is the loosest operator; parentheses make it narrower | 2 |
| A bare postfix `::` (`report(b ::)`) re-types to the expected type; widens or collapses; no expected type is an error; a bare type-variable target is refused | 3 |
| Re-typing does not convert containers; a list changes union type through `map`; qualifiers must be proven (`x :: NonEmpty List` on a plain `List` is an error) | 3 |
| Lifting a **non-union value** into a union is implicit (a lone tagged value, `Int` into `Int?`); **widening or narrowing a union needs `::`** at a call argument and at assignment to a typed local (`Json` into `Json?` too); returns of functions and lambdas, annotated `let`, struct fields and defaults, typed-field assignment and branch joins stay implicit | 4a |
| A union that fits a non-union argument only by arm-wise subtyping is an error by default; the user collapses with `::` or dispatches with `over` | 4a |
| Per-arm dispatch is always requested with `over`: automatic `[call-union-arms]` dispatch is dropped for calls, operators on unions, field reads through a union, `?.` and implicit-parameter fills, which now need narrowing or a more explicit form; **the one exception is plain string interpolation**, which keeps its per-arm behaviour (it means `to_str(u) over *`), while an explicit `to_str(u)` call needs the `over *` (or `::` for a collapse) | 4b, 4c, 4e |
| Collapse where the target type is written stays implicit | 1b |
| The most specific accepting arm rule (ROADMAP.md 6.4) is adopted | 1a |
| Tags are declared `tag Ok<T>` and `tag Timeout`; compiler-known tags carry `@compilerknown` | 5 |
| Tag application is prefix (`Ok x`, `Ok(x)` the same); `Ok x + 1` is `(Ok x) + 1` and the tag drops at `+` | 5, 6a-i |
| The lowercase constructors are removed | 9, 10 |
| Tags are transparent; nested tags are different types and drop completely where a plain payload is wanted; claims live inside a tag (`NonEmpty Ok List` equals `Ok NonEmpty List`) | 6a-i, 6b |
| One payload type per tag in a union; a payload union dispatches as a union; `f(e) over Str \| Bool` unpacks it | 6a-i, 8 |
| `[qual-arm-infer]` is kept (retargeted to tags) and applies at call arguments, annotated `let` and returns | 7 |
| Moving to tags: `Ok`, `Err`, `Errs`, `Thrown`, `Emitted`, payload-less `Finished` and `End`; `Other`, claim-like provenance, state-qualifier and projection arms stay | 9, 10 |
| `?:` keeps the written arm order; equality, hashing and ordering of a union come from the comptime `std.core.auto` templates, not compiler rules | 8 |
| Flat enums and tag classes, canonical order and the wire rank, specialisation (`is T` on a variable arm on both backends), row variables | **Phase 2** (UNION_REPR.md) |
| A plan with review before building | this document |

## 5. Design, as built by the packages

**`::` grammar** (packages 2 and 3).
- `e :: List`, `e ::` and `place ::= List`. `::` is the loosest operator in an expression. The list is read by the type parser on the
  same line, so `e :: Ok Int | Err Str | Timeout` reads the whole union (the `|` is the type's); **a pipeline after a re-typing needs
  parentheses** (`(x :: -Ok) | f`). **The bare postfix `::`** is the form when the next token is not on the same line or cannot start
  a list (`)`, `,`, `]`, `}`, an operator, end of input): `f(x ::)`, `f(x ::, y)`, `let n: Int = read() ::`. A `::` at the end of a
  line never swallows a `Foo(..)` on the next line.
- The list is one of: `-A -B` (drop qualifiers), a keep-list `A B [Base]`, or a written type of any shape including a union.
  **Disambiguation:** a list is a *keep-list* when it is one named type whose every qualifier name resolves to a claim qualifier (not a
  tag) and whose base, if present, is the subject's own base; otherwise it is a *written type* and the form is a conversion to it.
  Qualifiers must be proven: `x :: NonEmpty List` on a plain `List` is `qual-retype:not-carried`, never a conversion. The bare form is
  the conversion to the expected type.
- `place ::= List` only narrows or drops claims, as `:=` does; **`place ::=` with nothing after it and `place ::= <union type>` are
  refused** (`qual-retype:stmt-conversion`, hint: write `place = place :: T`). The statement forms are `place ::= List` and
  `place = place :: List`.
- A `::` after an `over` clause stays refused (`call-over:trailing`).
- AST: `RetypeKind` gains `To(Type)` (a written type) and `Expected` (the bare form); the IR keeps the subject's own type at the
  `Retype` node and applies the conversion recorded at its span through the `converts` table, as it does for `DropMut`.
- `-Tag` on a tag arm is an error with a hint (tags are not claims: the value is already the payload; narrow with `is Tag`); `-Q` on a
  claim qualifier is unchanged (pending, 12b.2).

**Tags.** `tag Name<Params>` declares a tag, `tag Timeout` one with no payload; shared namespace with types, qualifiers and effects;
`tag` is a **contextual** word recognised only at the start of an item before an identifier (a field `tag: Str`, a local `tag` and
`fn tag` stay valid; the 244 existing hits are negative cases). `Ok x` is a prefix application on the following postfix expression
(`Ok f(x)`, `Ok x.y`); `Ok x + 1` is `(Ok x) + 1`. An arm is `Tag payload` identified by its tag; an arm with no written tag is
identified by its type, as today. A union has at most one arm per tag; the payload may itself be a union. `is Ok`, `when`,
exhaustiveness and `pick_last_arm` select by tag. There are no tag variables: functions are generic over payloads (and, in Phase 2,
rows).

**Representation in the checker and at the IR boundary** (decided here). A tag arm is a **new `Ty::Tagged { tag, payload }`** variant,
used for tag arms only. `Ty::Qualified` keeps its invariants (one sorted, de-duplicated list over a base that is never `Qualified`)
for claim qualifiers, so `Ok (Err Int)` and `Err (Ok Int)` are different types and `Ok (Ok Int)` does not collapse. **Claims live inside
a tag**: the payload carries every claim (`Mut`, `proj`, `NonEmpty`, ...), a claim written outside a tag is moved inside (`NonEmpty Ok
List` and `Ok NonEmpty List` are the same type, `Mut (Ok List)` is `Ok Mut List`), and a tag is transparent to every claim reader
through helpers that see through tags (`Ty::claims()`, `Ty::strip_claims()`, `Ty::with_claims()` returning owned types where a tag
must be rebuilt). `Ty::untag()` strips **all** nested tags where a plain payload is wanted. **Shape readers:** `strip_quals()` stays
qualifier-only (it does not see through a tag); every match that reads the shape of a value (`Named`, `Union`, `Fn`, a field read, a dot
call, indexing, `for`) uses `Ty::shape()`, defined as `untag()` followed by `strip_quals()`, and package 6b's grep covers both `quals()`
and shape matches. `wire.rs::wire_blocker_at` and `canonical_ty` get explicit `Tagged` arms that recurse into the payload (the hash text
is today's base type, so `Ok Handle` keeps its `NoRemote` blocker).

**The erase boundary is `ir/build/erased.rs::erase`** (not `erase.rs`, which erases effects; `erase` ends in a wildcard arm, so the
compiler does not report a missing `Tagged` arm and an explicit arm is written). Its rules, which are today's rules for the wrapper tag
of `Ok` and `Err`: a tag arm is erased to its payload, and **the wrapper tag is kept only where two arms of one union would otherwise
be equal after erasure** (`Ok Int | Err Int`), carrying **only the outermost tag** with inner tags erased, so `Ok (Err Int) | Err (Ok
Int)` reaches the emitters as two distinct arms; the wrapper is built through `qualify`, so `Mut` and `proj` stay flat inside the
payload (`Qualified{[Mut, Ok], Lines}`); **a payload-less tag is lowered to an empty struct of the same name at the IR boundary** (the declaration `tag Finished` reaches the IR
as `struct Finished {}`, and a use erases to that unit `Named` type, exactly as today's `Finished` and `End` structs do; **mechanism:**
`resolve.rs` registers each payload-less tag in `Symbols.tags` **and** as a synthetic zero-field `StructDecl` in `Symbols.structs`, and the
checker's name resolution consults `Symbols.tags` first, so `lower_type` never yields `Ty::Named` for a tag name while every reader of
`Symbols.structs` (the IR's struct collection, `ir/build/erased.rs:83`, `actors.rs:225`, the ABI and platform generators, Kotlin
`ir_emit/actors.rs:84` and `boundary.rs:107`) sees an ordinary unit struct and **no emitter changes**; `known::ALL` gets a tag kind and
`std_compiler_known_names_are_tagged` expects it; the Rust emitter's by-name sites (`bundle.rs:241` `is_step`, `rooted.rs:298`, `rooted.rs:316`,
`rooted.rs:861`, `slots.rs:1036`/`1039`, `known::FINISHED_STRUCT`) and the Kotlin `class Finished` are unchanged); two payload-less tags in one union are two distinct unit types, so a union may hold several
(`Timeout | Cancelled | Int`); a lone tagged value is its payload and is wrapped only on union entry;
`literal.rs` (`mentions_lit`, `collapse_ty`, `widen`) recurses into a tag's payload and `arm_lit` returns `None` for a tag arm, so
`Ok "a" | Err "b"` is **two** arms where it is one `Str` arm today (a meaning change). The checker's runtime positions come from `literal.rs` over the erased union, so
the checker and the emitters agree by construction. **The two approximation producers** (`wire.rs::approx_ty` and
`ir/build/erased.rs::approx_keyed`, which turn written types into `Ty` for linear ownership, copy plans, wire blockers, the protocol hash
and the emitters' field types) resolve a qualifier name that is a tag into `Ty::Tagged` through one shared core helper, so a struct
field or an actor message type erases as the checker's types do. The emitters, the wire and the positional unions are unchanged.

**Conversion sites** (packages 0, 1a to 1b, 3, 4a). `maybe_coerce` and `coerce_repr` take a `CoerceSite` (argument, handler
construction, send payload, typed local, return, field, default, annotated `let`, join, expression, re-typing). **The site comes from a
checker map `site_of`, keyed by the checker's file-aware span key (`self.key(span)`; `Span`'s own equality ignores the file)**, written
by the statement or call path before it checks the value and **read, never consumed**, by the coerce for that span; any span with no
entry is `expression` (or `join` for a branch body); the copies `dispatch_try` makes copy the entry to each copy span (`in_copy(n)`);
when a statement and an inner expression share a span the outer entry is written first and an inner path overwrites it only for its own
sub-expression; **a `Retype` argument and its call share a key: the call path writes `argument`, `check_retype_expr` writes `re-typing`
for the same key, and the re-check at the selected pairing (check.rs:46526) reads `re-typing` and does not rewrite it.** The four argument paths and `Stmt::Assign` write it; the three direct `coerce_repr` callers pass a site. The map is
permanent; only the package-0 listing hook is transitional.

**`x ::` against overloads.** A `::` argument ranks by its **subject's own type** (the `Retype` with `Expected` is transparent to the
candidate test); the conversion to the selected pairing's parameter type is recorded where `maybe_coerce` runs for the selected pairing
(check.rs:46526-46560), and conversion diagnostics are deferred while `select_among_typed` types the arguments once against the lead
candidate; a call with no applicable candidate reports the ordinary refusal, and `qual-retype:no-expected` is for a position with no
expected type at all.

**Dispatch** (packages 4b to 4e; decided). Nothing is dispatched per arm automatically. A call whose union argument no function takes whole is
the ordinary "no function takes this union" refusal, with a hint naming `over` (`f(u) over *` is one call per arm; for a call that
dispatched on one of two union operands the sweep writes a part for the other, `over (*, V)`, or narrows); an operator on a union
(`l + 1` on an `Int | Long`) and a field read through a union (`u.x`) with no function or field for the union whole are errors that ask for
narrowing; **`?.` and `?>` over several arms work when the link's function takes the remaining union whole** (`u?.f()` with an `f` over
the non-`None` arms, `u ?> f(_)` likewise: the link is an ordinary call on the narrowed union) and are an error asking for narrowing only
when it would need per-arm dispatch (neither can carry `over`, `call-over:safe-nav`); an implicit parameter whose type is a union with no
function for it is an error asking for the carved form (`show over *`). **The one exception is plain string interpolation, which keeps
today's behaviour:** `"${u}"` is the call `to_str(u)`, and when no `to_str` takes the union **whole** it runs the `to_str` of each arm, as
`to_str(u) over *` would (an arm-wise fit such as `Ok Int | Err Int` with only `to_str(Int)` goes per arm, each arm calling `to_str(Int)` with its own
narrowed value; `interp_has_text` counts only a whole-union `to_str`, and interpolation's `to_str` is not a pairing-refusal site of package
4a); while an **explicit** call `to_str(u)` needs
the `over *`: with only `to_str(Int)` it is the arm-wise fit of package 4a, `type-union:no-whole` naming `over *` (one call per arm) and
`::` (a collapse to `Int`). **Fills reached from an interpolation keep per-arm behaviour throughout their chain** (`"${xs}"` with `xs: List<Str | Int>`
needs the nested implicit `?to_str` over `Str | Int` filled per arm, reached from `interp_has_text` and `interp_call`, not from the
top-level `arm_dispatch_fill` at check.rs:17484, because a `List` is not a union): **a `bool` field of the checker, saved and restored with
the function state and set for the whole of `check_interpolable` (both `interp_has_text` probes and `interp_call`) and for the second
interpolation-like caller, the subject text of `assert!` (check.rs:25879)**, and cleared when any other body is checked, keeps the
implicit-fill caller of `arm_dispatch_fill` (check.rs:10224) alive for those fills only; the IR needs no flag (its lambda lowering,
exprs.rs:1572-1584, serves the recorded `ImplicitArg::Arms`); every other implicit fill over a union is the refusal. The flag is a
**permanent** workaround, listed in section 9. **The "takes the union whole" predicate is put in one place, `arg_fits_fn_value`
(check.rs:45225)**, so it covers all of that function's call lines: the interpolation fills (:17389, :17417), operators through an own
implicit (`check_comparison_operands` :20967, `check_arith_call` :21158, `check_neg_call` :21199), `own_for_fit` (`for`, :36046),
`uniform_reaches` (:42912), a call by name to an own implicit (`check_name_call` :43218, :43258) and a call through a fn value
(`check_fn_value_args` :45271). **Definition:** a candidate does not take the union whole when its parameter fits the union only arm-wise
through `is_subtype` (each arm fits, the union itself is not the parameter or a sub-union of it); a literal union into its base, `T?` into
`T?`, `Any`, `Unknown`, `Never` and a union parameter that covers every arm stay whole. **The predicate is three-valued** (whole, arm-wise
only, no fit): the `fits` closures that only probe treat arm-wise as no fit, and `type-union:no-whole` is reported at each caller's commit
point, where the candidate is chosen. Those eight call kinds follow decision 7: an arm-wise fit
there is `type-union:no-whole`. The plain-call fill path (`resolve_implicit_value` through `value_fit`, check.rs:9206, where `unify` ends in
`_ => param == arg`, :41589) already refuses an arm-wise fit today, so it is not changed; package 0's test (g) pins that. **`println(u)` and `println(xs)` are plain calls whose implicit `?to_str` is such a fill**:
they become refusals, and the sweep writes `println("${u}")` or an explicit carved fill (decision pending, 12b.13). **Nothing new is built for interpolation:** it keeps its own path (the
synthetic key `Key::INTERP_TEXT`, `resolve_named_call("to_str", ..)` at check.rs:17440, `ImplicitArg::Arms` recorded by
`arm_dispatch_fill`, and the IR's `text_of`/`arm_switch`, exprs.rs:1012, 1046, 1100). `dispatch_binds` and `no_dispatch` (check.rs:5025)
stay, since `over` itself uses them. **The gate between the packages is "the node's key (`self.key(span)`, file-aware) is in the set of link keys recorded when the `when` of a
`SafeNav` or `SafePipe` is entered"** (built in package 0, which reads it for its kind column, and reused by 4b and 4c) (`nav_link`; recorded by the caller at check.rs:39121, where the `when`'s origin is known, not inside `check_when_body`;
covering `SafePipe`, which marks nothing today, and the links of a two-arm `?.`, where `nav_site` is `None`; a link is an ordinary
`Expr::Call`/`Expr::Field`), so package 4b refuses calls that are not links and package 4c refuses links, operators and field reads; the
hint of a refused link asks for narrowing (`call-over:safe-nav`). The
automatic machinery for calls, operators, fields and links (`check_dispatching`, `dispatch_try`,
`desugar::dispatch_operands`/`dispatch_when`/`dispatch_keeps_order`, `WhenOrigin::Dispatch` and its visitors, `Checked::call_arms` and its
consumers in `deduce.rs`, `round_trip.rs`, `partition.rs`, `ir/build/body.rs` and `exprs.rs`, and the dispatch-only `call-union-arms:*` ids;
`reach.rs:262` reads the kept `ImplicitArg::Arms` and stays, and `self.refusals`/`resolution_refusal` stay with their readers (`over`,
`NavSite::reword`, the assert caller)) is **deleted in package 4d**, once package 4c has made every call, operator, field read and link stop using it; package 4e handles
implicit fills and the interpolation-only fill path. **Kept (they are the interpolation path):** `ArmsMiss`, `dispatch_arms_of`,
`arm_want`, `some_fn_accepts` (check.rs:9794, the applicability probe, which reads the interpolation flag from 4e), `arm_dispatch_fill`,
`report_arms_unresolved`, `ImplicitArg::Arms`, `text_of`/`arm_switch`, `reach.rs:262` (retagged as package 4d says); the message `call-union-arms:unresolved`
becomes `interp-union:unresolved`, with the rule `[interp-union]` defined in package 4d (between 4d and 4e the implicit-fill path emits it
too, and the rule text says so); `[call-union-arms]` stays until package 4e for the
implicit fills and is then retired.

**Overloads.** `f(Ok Int)` and `f(Int)` may coexist; ranking is `[fn-overload-rank]`, the most specific applicable wins (`f(Ok 3)`
selects the first, `f(3)` the second), and emitted names are told apart by `[fn-emit-name]` level 2 (section 3 item 15).

## 6. Code map (verified; names are the anchors)

Syntax (`notes/UT-map-syntax.md`): `token.rs` (`TokenKind` `Colon` :103, `ColonEq` :138, `KEYWORDS` :161), `lexer.rs`
(`Lexer::symbol` :513), `parser.rs` (re-typing :6747-6755, `pair_depth` :83/:8370/:5580, statements :5850-5868, `same_place`
:10178, `parse_retype` :7014, `parse_over` :6801 and refusal :6858, `parse_deduction_entry` :3868 **untouched**,
`parse_type_assert` :7076 and `proj!` :7117 **untouched**, `parse_ident_expr` :9105, `parse_type_call_name` :4404, `parse_qualifier`
:2569, item arms :1433-1448, `parse_elvis_tail` :7720), `ast.rs` (`Expr::Retype` :2514, `Stmt::Retype` :2197, `Retype`/`RetypeKind`
:2274/:2280, `QualifierDecl` :1133, `Sugar::Pair` :2969, `Type::Union` :1749), `print.rs` (:3162, :3210, :3667, :3424), `desugar.rs`
(`lower_picks` :2103; retype sites :907, 1023, 1226, 1399; `dispatch_operands` :2256), `known.rs` (:46-63, `ALL` :171),
`messages.rs` (`qual_retype_*` :5508-5520; `type-union:*` :6097-6106), `doc.rs` (`KNOWN_TAGS` :26), `salvo-cli/src/lang.rs`.

Checker (`notes/UT-map-checker.md`, crates/salvo-core): `Ty` types.rs:366, `qualify` :869, `union_of` :958, `is_subtype` :2161,
`read_arm_map` :1991, `nested_group_arm` :2582, `is_erased_qual` :2795; `literal.rs` (:243-270, :410); `Convert`/`ConvertStep`
check.rs:532/538, `check_expr` :33660, `maybe_coerce` :39784 (call lines 15199, 23197, 32161, 33673, 39745, 46526, 48642, plus the definition at 39784),
`coerce_repr` :39927-40152, `arg_fits_param` :11964 (10 call lines: 12304, 15205, 23405, 23584, 23780, 45308, 45327, 46079-46085,
`fn_value_ret_convert` :11283), `check_dispatching` :39482 and `resolution_refusal` :1835, `[qual-arm-infer]` :29697-29790, :34568,
:40068, :40120; `check_qualifier_decl` :30476, `check_constructor_sig` :30862, `check_type_named_fn` :30792; `check_try` :23976,
`core_qualifier` :24053, `emitted_arm_ty` :49002, the `"Other"` literal :40175, `unique_shape.rs` :117/:122/:371; `is_info` :38372,
`CheckPat` :31659, `arm_matches` :38780, `union_test_for` :38832, `check_when_body` :39171, `pick_last_arm` :50620; `over.rs`
(`check_over` :76, `over_position` :534, `over_part_selects` :566, `check_over_fn` :831); `unify` :41122, `unify_union_arms` :40947,
`unify_union_split` :41039, `substitute_vars` :42320, `unify_effect_row` :41730; `check_retype_expr` :31828, `check_retype_stmt`
:31860, `retype_of` :31738; comptime.rs (`Stamper::stamp_into` :3089, `arm_identity` :2543, `arm_type_hash` :6593); auto.sv:159-182;
`ir/build/body/exprs.rs` (:455-466, :3454, :3487), `ir/build/body.rs:983`.

Backends (`notes/UT-map-backend.md`): IR `MakeUnion{arm}`, `ArmTest`, `ConvertStep::WrapUnion{arm}` (ir/nodes.rs:491/750/918,
ir/build/erased.rs:294, dump.rs:567/816); Rust `generate_unions_file` emit.rs:231, `union_lent_impls` :335, `convert_union`
body.rs:3933, `narrow` :4492, decls.rs:208-219, 969, 2170; Kotlin `generate_unions_file` emit.rs:128, `union_arm` mod.rs:635,
`rewrap` :2615, `test_code` :2779; wire.rs:25/383-390; abi.rs:178/239; hosts `lib/platform/std/fs/host.{rs,kt}`, `net.{rs,kt}`, aws
host files, `Generator.java`; generated `lib/platform/**`. `assign_widens`/`widening_annotation` (check.rs:12078/12108) are about
projection-root widening and are **not** changed by this plan.

## 7. Work packages

**Phase 1 packages.** **Every package** (standing rules): the agent keeps `notes/UT-<n>.md`, runs `tools/timelog.sh start <area>` per activity and
reports `tools/timelog.sh report`, stages explicit paths only, never pushes, commits only green states, empties `tmp/` after its
commit (and checks the `.rcgu.o` count, AGENTS.md), and does not edit this document. **Green** means: `cargo build` warning-free, a
warm `cargo nextest run --no-fail-fast` (a fresh run only when `salvo-testkit` or a stamp key changes; changed generated text is
already seen by the stamps; not both), and the documentation gates of section 3 item 11. **Every package lands its own documents in
the same commit** (AGENTS.md, "Keep the documents up to date"): its LANGUAGE_SPEC.md rules and their diagnostic ids together, its
`docs/language` text with `salvo docs` in `lib/` (so `wiki/` is current) and `tools/check-doc-examples.py --code-unchanged` for
doc-only edits, its BACKEND_SPEC changes, its COMPLETED.md decision-log entry and updated test counts, and the removal of what it
finished from ROADMAP.md (nothing stays in both). A package whose entry gate fails stops and writes notes. **"Byte-identical" gates
mean identical generated text except `file:line:col` strings.** Test files that use tags before package 9 declare **test-local tags
named apart from std's `Ok`/`Err`** (for example `Good`, `Bad`). No package in Phase 1 edits an emitter's union representation, the wire
format, a hand-written host file or `lib/platform` glue, except where std signatures change (regeneration only).

### Package 0: baseline and measurements (tests, the site map and listing hooks; no behaviour change)
- *Entry:* section 2 preconditions met (orchestrator verified).
- *Does:* tests that pin today's behaviour where section 3 is uncertain, with the pinned outcome as expectation (for the section 0cf
  repros the **checker and IR output and the emitted text** are pinned): (a) a bare `3` argument to an `Ok Int | Err Str` parameter, (b)
  the same at an annotated `let` and a typed-local assignment, (c) `ok(ok(1))` is `Ok Int`, (d) `f(e) over Str | Bool` with `e: Err (Str |
  Bool)` is `call-over:no-subjects`, (e) `let n: Int = read()` and `takes(read())` with `takes(Int)` for `read() -> Ok Int | Err Int`, (f) the
  other section 0cf repros (a re-wrap across tag reorder; `NonEmpty Str` into `NonEmpty Str | Str`), (g) automatic dispatch of each kind:
  `f(u)` with `f(A)` and `f(B)`, `u.x`, `l + 1` on an `Int | Long`, `u?.f()`, `u ?> f(_)`, an interpolated union, an implicit `?show` fill,
  and interpolation of an arm-wise fit (`u: Ok Int | Err Int` with only `to_str(Int)`, and `xs: List<Str | Int>`), `println(u)` with the
  same `u` (pinned: per arm at HEAD), and `xs.map(show)` over `List<Ok Int | Err Int>` with `show(Int)` (pinned).
  Adds the **`site_of` map** (section 5; permanent), **the set of link keys** of section 5 (permanent until 4d), and **listing hooks** (environment variable; group (1) and (2) removed in 4a, the call, operator, field and link kinds of group (3) in 4d, the fill and interpolation kinds in 4e):
  (1) at the selected pairing in the four argument paths (check.rs:46526 `resolve_named_call`, 48642 `finish_member_call`, 15199 handler
  construction, 23197 send payload) and at typed-local assignment (`Stmt::Assign`, check.rs:32360-32440), keyed by site and deduplicated by
  span at copy depth 0: (i) widenings of a union into a larger union (including adding `None`; `Json` into `Json?` is counted on its own
  line), (ii) a union fitting a non-union parameter only by arm-wise subtyping; (2) at the three other `arg_fits_param` callers (23584
  capture, 23780 send, 11283 `fn_value_ret_convert`), the contract checks (45308, 45327) and **every call line of `arg_fits_fn_value`** (check.rs:45225: the eight call kinds of section 5, each with its own kind in the
  kind column), the same (ii) case; (3) **at every dispatch attempt**:
  `call_arms.insert` (check.rs ~39600) and every `ImplicitArg::Arms` record (10224 implicit fills, 17484 interpolation), and **at each of the four exits
  of `check_dispatching`, including attempts that end in the node's own refusal with no `call-union-arms` id and the ones that failed** (`unresolved`, `no-field`, `order`, `several`), each with its **call kind** (identifier
  or `x.f` call, operator, field read, link of `?.`, link of `?>` (read from the same flag the gate of section 5 uses), interpolation,
  implicit fill), the **operand index**, the **arm count** and whether it **succeeded**, so the sweeps can be written. Run over std, `modules/`, tests and examples. Records baseline
  timings and the `.rcgu.o` count.
- *Acceptance:* the new tests pass at HEAD; `notes/UT-0-widenings.txt`, `notes/UT-0-collapses.txt` and `notes/UT-0-dispatch.txt` (sorted
  `file:line`, with kind, operand index, arm count and outcome) exist and the dispatch list is complete: every run-data and passing check program
  that mentions `call-union-arms` appears in it, and the tests that expect a **failed** dispatch (`call-union-arms:unresolved`, `no-field`,
  `order`, `several`) appear in it as failed attempts.
- *Exit:* green; generated code byte-identical.

### Package 1a: arm map in core, most specific arm
- *Entry:* package 0. Touches check.rs, the IR and both emitters, not the parser.
- *Changes:* the arm map in `Rewrap` computed in core by qualifier-aware arm identity (`read_arm_map` style), replacing the per-site
  matching in `convert_union` and `rewrap`, both emitters spelling the map; **the arm a value enters is the most specific accepting
  arm** (ROADMAP.md 6.4, adopted by the user: `NonEmpty Str` into `NonEmpty Str | Str` enters the `NonEmpty Str` arm; no accepting arm and two equally
  specific arms are errors; decided, section 12); the three direct `coerce_repr` callers (11295, 33208, 34342) pass a site (the map of package 0).
  `ConvertStep::BorrowAs` pairs arms by `read_arm_map(&erase(from), &erase(to))` on **erased** types (`ir/build/erased.rs` `apply_step`), where the wrapper tag survives only on a clash and the pairing silently becomes empty: it takes the core arm map too. The arm map gives **runtime** positions (through `literal::layout`), since the emitters take positions from the erased union. Fixes the re-wrap panic and the `NonEmpty Str` entry of section 0cf.
- *Acceptance:* package 0 test (f) correct on both backends; `.../check/conversions/arm_map.sv` (new: re-wrap across tag reorder;
  `NonEmpty Str` selection; no accepting arm; two equally specific arms `A B Str` into `A Str | B Str`);
  `.../run/unions/arm_map.sv` (both backends). **Expected golden diffs, named in advance:** the programs in `notes/UT-0-collapses.txt`
  that re-wrap, and nothing else.
- *Exit:* green.

### Package 1b: collapse where the target is written
- *Entry:* package 1a.
- *Changes:* `ConvertStep::Collapse` (a union into a non-union slot, with the arm to slot map) recorded by `coerce_repr` where the
  target type is written (annotated `let`, return, field, default, typed-local assignment; the site of section 5), spelled by both
  emitters; same-host arms collapse (pending 12b.4); **literal unions into their base keep collapsing everywhere** (the
  `mentions_lit` arm of `is_subtype` is kept ahead of the all-arms arm); a union nested inside a type argument is not converted
  (`List<Ok Int | Err Int>` into `List<Int>` stays refused, ROADMAP.md 6.4). `Unions.md` "Converting a union", `[ir-coerce]`.
- *Acceptance:* package 0 test (e) correct on both backends for the `let` case; `.../check/conversions/collapse.sv` (new: `let`,
  return, field, default, typed local; same-host arms; a literal union into its base; a type-argument union refused);
  `.../run/unions/collapse.sv` (both backends). Expected golden diffs: the `let`-site programs of `notes/UT-0-collapses.txt`.
- *Exit:* green.

### Package 2: `::` and `::=` (syntax only)
- *Entry:* package 0 (it needs nothing from packages 1a and 1b; it may run in parallel with them, parser against checker, and rebases).
- *Changes:* tokens `ColonColon` and `ColonColonEq` (lexer arms before `(':', Some('='))`, `::=` first); `parser.rs` re-typing postfix
  (:6747) and statement forms (:5850-5868) read them, and the `pair_depth` gate (and its use in `parse_over` :6858) is removed for
  re-typing; the forms are exactly those of section 5 (the written-type and `_` forms arrive in package 3); `print.rs` prints
  `::`/`::=` and drops the argument-paren special case (:3424); **every message that names the old spelling** is reworded
  (`qual_retype_*` messages.rs:5508-5520 and the hints at 1409, 5536, 5555, 6266); tm-grammar operators, the committed
  `vscode/syntaxes`, and the formatter corpus (`tests/print/*.sv`).
- *Sweep:* **parser-driven**: a visitor lists every `Expr::Retype`/`Stmt::Retype` span in every `.sv` (std, `modules/`, tests,
  examples) and the sweep rewrites exactly that list. Salvo fences in `docs/language/*.md`, README, LANGUAGE_SPEC.md,
  BACKEND_SPEC.*.md, COMPLETED.md, ROADMAP.md and Salvo source inside Rust test strings are rewritten by hand against a **grep gate**
  (`grep -rnE '(:=|[A-Za-z_)\]]: -)[A-Z]'` over Salvo fences must show only deduction clauses, `[..]` refinement lists and `:=` as binding
  notation, each reviewed in the notes). Survey: about 50 `:= -Q` lines in `.sv` and 30 `e: -Q`, std 1 (`char_at((index: Int))`),
  examples 1, Rust test strings 2.
- *Out of scope:* deduction clauses, `[..]` refinement lists, `type!`, `proj!`, `assert!`, `:=` as binding notation (Projections.md,
  `root_binding_tests.rs`).
- *Acceptance:* `crates/salvo-syntax/tests/retype_colons.rs` (new). Cases: `::` and `::=` parse; `g(x :: -Ok)` is one argument;
  `f(a: b :: -Q)` is one pair whose value is a re-typing; `P { a: x :: -Q }`; `a + b :: -Q` re-types the sum; `place = place :: -Q`;
  `f(u) over Int | Str :: -Ok` refused (`call-over:trailing`); `?:` `?.` `?>` unaffected, and `x ?: y :: -Q`, `x?::`, `?::` named;
  **`type!(p: T)`, `proj!(p: ..)`, `assert!(x: T)` still parse on `:`**; the old forms are parse errors; the 24 insta snapshots updated
  and reviewed; `salvo fmt` round-trips the corpus and is clean over std; every deduction-clause form in `parser_tests` has the same
  AST as at package 0.
- *Exit:* generated Kotlin and Rust byte-identical to the preceding state.

### Package 3: the bare `::` and written types after `::`
- *Entry:* packages 1b and 2.
- *Changes:* `RetypeKind::To(Type)` and `RetypeKind::Expected` (`Retype::refs` reworked); the parser reads a written type (union
  operator inside the list) and the **bare postfix form** with the same-line rule of section 5 (`f(x ::)`, `f(x ::, y)`,
  `let n: Int = read() ::`; a `::` at a line end never swallows a `Foo(..)` on the next line) and the keep-list disambiguation;
  `check_retype_expr` converts to the written type, or to the expected type for the bare form, through `coerce_repr` with the site
  "re-typing"; **the IR keeps the subject's own type at the `Retype` node and applies the recorded conversion through the `converts`
  table at its span** (exprs.rs:455-466 must not overwrite the type with the target before the conversion, or the wrapper at
  exprs.rs:118 converts from the wrong type); a bare `::` argument **ranks by its subject's own type and is converted at the selected
  pairing** (section 5); refusals: `qual-retype:no-expected` (a position with no expected type),
  `qual-retype:type-variable-target` (a bare unbound variable; a variable inside a union such as `Ok T | Err Str` goes through
  unification), `qual-retype:missing-arms` (naming them), a `Mut` or borrowed union, a container (`qual-retype:container`, use `map`),
  `qual-retype:stmt-conversion` (`place ::=` and `place ::= <union type>`), a conversion that does not exist; a keep-list that the
  subject does not carry is `qual-retype:not-carried` as today.
- *Acceptance:* `.../check/conversions/retype_expected.sv` (new, one case per id; widens `Ok Int | Err Str` into
  `Ok Int | Err Str | Timeout`; collapses into `Int`; the bare form at a return, a call argument, a typed local; a written union type;
  `x :: NonEmpty List` on a plain `List` is `qual-retype:not-carried`; `f(x ::)` against `f(A | B)` and `f(A | B | C)` overloads is
  decided by the subject's type; the bare form against a generic expected type `T?` is `qual-retype:type-variable-target` only while `T` is
  unbound; the bare form at `eq<T>(a: T?, b: T?)`); `crates/salvo-syntax/tests/retype_colons.rs` gains the bare-form cases, including `x :: -Ok` and `x :: +Ok` (a `-` or `+` starts a list) against `x ::` followed by a binary operator on the same line; `.../run/unions/retype_expected.sv`
  on both backends.
- *Exit:* green. The bare `::` is accepted but not yet required.

### Package 4a: explicit union conversion rules
- *Entry:* package 3; the package-0 lists and the user's approval of the number of sites to sweep.
- *Changes:* the checks are **final errors at the selected pairing** (the four site-keyed argument paths and `Stmt::Assign` of package 0;
  the generic coerce at check.rs:33673 reads the same site entry but the refusal is gated to those callers), not resolution refusals,
  so they never route the call into the automatic dispatch. Refused with `type-widen:explicit` (hint naming `::`): a **union widened or
  narrowed into another union** at a **call argument** (handler construction arguments and send payloads count as call arguments here) or
  at **assignment to a typed local**, **including adding `None` to a union** (`Json` into `Json?`). Refused with `type-union:no-whole`
  (hint naming `::`, and `over` for calls with an identifier or `x.f` callee): **a union that fits a non-union argument only by arm-wise
  subtyping** (`takes(read())` with `takes(Int)`), at the pairing paths, at the other `arg_fits_param` callers and at every call line of
  `arg_fits_fn_value` (section 5), all listed in package 0.
  **A call with no applicable candidate at all** (`f(u)` with `f(A)` and `f(B)`) still falls into the automatic dispatch until package 4b.
  **Interpolation is exempt:** its `to_str` resolution (`interp_call`, check.rs:17411-17440) is not a pairing-refusal site, and from this
  package `interp_has_text` (check.rs:17382-17399, and the second caller at :25879) counts only a **whole-union** `to_str`, through the
  "takes the union whole" predicate of section 5 (in `arg_fits_fn_value`; the plain-call fill path is not changed), so an arm-wise fit takes
  the per-arm path (which is correct code) instead of passing the union unconverted; an **explicit** `to_str(u)` call with the same arm-wise
  fit is `type-union:no-whole`.
  **Out (implicit, as today):** lifting a **non-union value** into a union (a lone tagged value, `Int` into `Int?`, `Circle` into
  `Circle | Rect`), joins, returns of functions and lambdas, annotated `let`, fields, defaults, typed-field assignment, a literal union
  into its base, `proj`/`ref` arm reads, a qualified group dropping to its inner union, a collapse where the target is written (package
  1b). The listing hooks of group (1) and (2) are removed; the sweep adds `::` at every listed site in std, `modules/aws` (by running the
  generator, not editing generated files; `check.sh` stays green), tests, examples, `docs/language` and README fences, and `over` where the
  notes show the program meant a dispatch.
- *Acceptance:* `.../check/conversions/explicit_conversion.sv` (new): one case per row of the section 4 table; an argument that widens, with
  a per-arm-dispatchable callee, is the error naming `::` and is not dispatched; adding `None`; an overloaded call; a handler construction
  and a send payload; `takes(read())`; `"${u}"` with `u: Ok Int | Err Int` and only `to_str(Int)` runs per arm; **an explicit `to_str(u)` with the same `u` is
  `type-union:no-whole`**, and `to_str(u) over *` and `to_str(u :: Int)` run; `println(u)` with the same `u` runs per arm (unchanged); **at each of the eight call kinds of `arg_fits_fn_value` an arm-wise fit is
  `type-union:no-whole`**: `f(u)` through a fn-typed local `f: (Int) -> Str`; `u == w` with an own `?eq: (Int, Int) -> Bool`; a generic
  `fn show<T>(u: Ok Int | Err Int, ?to_str: (Int) -> Str)` calling `to_str(u)`; `-u` and `u + 1` through an own implicit; a `for` over a
  union through an own iterator implicit; the sorted list of reported sites equals `notes/UT-0-widenings.txt` and `UT-0-collapses.txt` (modulo
  sites added since).
- *Exit:* green; generated code byte-identical to package 3 except where a union was passed through unconverted (package 1b's list).

### Package 3b: `place ::= L` is `place = place :: L`
- *Entry:* package 4a. Touches the parser or desugar, check.rs, the IR and both emitters: serial.
- *Changes (section 12 item 22):* the statement `place ::= L` is lowered to the assignment `place = place :: L` (desugar or the parser;
  the parser's syntactic `same_place` fold goes), and the checker decides the assignment form on resolved names, with **one rule set**: it
  records the place's type after the statement and the conversion steps (`DropMut`, `Collapse`, `Rewrap`, an identity for an erased claim);
  **core makes no representation decision**: today `ir/build/body.rs::retype_stmt` emits nothing when `drops_only_mut` holds (body.rs ~995),
  which decides in core that dropping `Mut` needs no code; instead the IR gets **one re-typing node** for the place (its type before and
  after and the steps), and each backend spells it (`[backend-core-layers]`): in this package both backends spell it exactly as today (no
  code, later reads converted per use), so drop and keep lists stay byte-identical, while a written type or the bare form converts and writes
  back (`s ::= Str` on `s: NonEmpty Str | Str` collapses; the bare `s ::=` re-types `s` to its declared type). A backend may later choose a
  fresh binding (for example a Kotlin `val s2 = s.toString()` after dropping `Mut` from a `Mut Str`), recorded in ROADMAP as an option, not
  built. `qual-retype:stmt-conversion` is removed and its tests rewritten; places that cannot be assigned keep what `::=` allowed for a drop
  or keep list, and a converting `::=` on a place that cannot be assigned is the ordinary assignment refusal. Docs: Control-Flow.md,
  Unions.md, `[qual-retype]`, `[ir-coerce]` (the re-typing node), BACKEND_SPEC.rust.md and BACKEND_SPEC.kotlin.md (how each spells it).
- *Acceptance:* `.../check/conversions/retype_statement.sv` (new: `x ::= -Mut` and `x = x :: -Mut` give the same reading; `s ::= Str` and
  `s = s :: Str` collapse; `h.result ::= -Ok` on a field path; `s ::=` after a narrowing; a converting `::=` on a place that cannot be
  assigned); `.../run/unions/retype_statement.sv` on both backends (including a `Mut Str` with `Mut` dropped and then passed to a function
  over `Str`, on Kotlin); an IR dump golden showing the re-typing node; every existing `::=` test unchanged in output.
- *Exit:* green; generated code byte-identical except where a `::=` now converts (none in the corpus today, since such a `::=` was refused).

### Package 4a-ii: widening a `Mut` or borrowed union with `::`
- *Entry:* package 3b. Touches check.rs, the IR and both emitters: serial.
- *Changes (section 12 item 25):* a bare or written `::` on a place whose union has `Mut` or borrowed arms is accepted where it only
  **re-lends** the place into a wider union of the same kind of arms (the arm map of 1a, every source arm entering its own target arm);
  the call is a lend, nothing is copied; package 4a's exception for such unions is removed, so the same call without `::` is
  `type-widen:explicit`; `qual-retype:place-union` stays for a `::` that would convert a place (a collapse, merged arms, a reshape); the
  five sites package 4a left implicit (notes/UT-4a.md) and `mixed_args.sv:160` (a union of borrowed arms) are swept to `::`. Both backends
  spell the re-lend as they spell today's implicit one (byte-identical except where the sweep wrote `::`).
- *Acceptance:* `.../check/conversions/mut_union_widening.sv` (new: `grow3(v ::)` accepted; `grow3(v)` refused; a `::` that would collapse a
  `Mut` union refused with `place-union`; a borrowed-arm union); `.../run/unions/mut_union_widening.sv` on both backends (the write through
  the wider union reaches the original).
- *Exit:* green.

### Package 4b: calls are dispatched only through `over`
- *Entry:* package 4a-ii (the user approved the count, section 12 item 19).
- *Also (section 12 item 21):* remove package 2's single-`:` re-typing inside `assert!`; `assert!(x: T)` is a parse error with a hint naming
  `type!(x: T)`, and the docs (Control-Flow.md "`assert!` is not a type check") and `[type-assert]` say so.
- *Changes:* a call with an identifier or `x.f` callee that is **not the link of a `SafeNav` or `SafePipe`** and whose union argument no
  function takes whole is no longer dispatched: it is the ordinary refusal with a hint naming `over`, added by rewording the node's own refusal at the gate the way `NavSite::reword`
  does (section 5);
  `check_dispatching` still serves operators, field reads and links until 4c; the sweep rewrites every dispatched call of the list to
  `over *` or a written part list, **mechanically for one union operand; where the list shows a second union operand the notes record
  `over (*, V)` or a narrowing for that site**; std, `modules/`, tests, examples, docs fences; `Unions.md` "Calling a function with a
  union" is rewritten around `over`.
- *Acceptance:* `.../check/dispatch/calls_over_only.sv` (new: `f(u)` with `f(A)` and `f(B)` is the refusal naming `over`; `f(u) over *`
  and `f(u) over A | B` work; a function that takes the union whole still wins; a call with two union operands; a link of `?.` still
  dispatches); the existing run-data programs unchanged in output after the sweep.
- *Exit:* green; generated code byte-identical except where the sweep wrote `over` (the lowering of `over` is the `when` chain dispatch
  produced).

### Package 4c: operators, field reads, `?.` and `?>` are not dispatched
- *Entry:* package 4b (the user approved the counts, section 12 item 20).
- *Changes:* an operator on a union, a field read through a union, and the links of `?.`/`?>` over several arms (a link with a second
  union operand included) **that would need per-arm dispatch** become refusals asking for narrowing; a link whose function takes the
  remaining union whole keeps working (an ordinary call on the narrowed union); the **non-mechanical sweep**: the notes record, for each listed site, the
  narrowing chosen (`is`, `when`), in std, `modules/`, tests, examples and docs fences; `Unions.md` and the `?.` text rewritten. The
  machinery stays (it is deleted in 4d) and now serves only implicit fills and interpolation; `check_dispatching` keeps a caller so
  `cargo build` stays warning-free.
- *Acceptance:* `.../check/dispatch/narrow_only.sv` (new: `l + 1` on `Int | Long`, `u.x`, `u?.f()` over two arms, `u ?> f(_)` and
  `u?.f(w)` with a union `w` are each the refusal when only per-arm functions exist; `u?.f()` and `u ?> f(_)` with an `f` that takes
  the remaining union whole run; the narrowed forms run); the existing programs unchanged in output after the sweep.
  If the count of a kind is too large for one run the user is told before the package starts and the orchestrator adds a package for that
  kind to sections 8 and 13; a package never stops half-swept.
- *Exit:* green.

### Package 4d: deletion of the dispatch machinery for calls, operators, fields and links
- *Entry:* package 4c. **No behaviour change**: mechanical and compiler-guided.
- *Changes:* the deletion of `check_dispatching`, `dispatch_try`, `desugar::dispatch_operands`/`dispatch_when`/`dispatch_keeps_order`,
  `WhenOrigin::Dispatch` (ast.rs:3113; built at desugar.rs:2365, matched at print.rs:4479), `ArmHole::Arm(j)` (desugar.rs:2358,
  check.rs:39271, print.rs:187), `Checked::call_arms` and every consumer (`check.rs` including `check_place_target`,
  `place_of`'s `call_arms` branch and `copies_used_in`'s `call_arms` half, `deduce.rs`, `round_trip.rs`, `partition.rs`, `ir/build/body.rs`,
  `ir/build/body/exprs.rs`), `no_dispatch` (and its uses at over.rs:412/422); **kept:** `reach.rs:262` (it reads `ImplicitArg::Arms`),
  `self.refusals`/`resolution_refusal` (read by `over`, over.rs:87, 419-441, `NavSite::reword` and the assert caller), and the names of
  section 5; `dispatch_binds` stays
  for `over` (over.rs:156); the ids `call-union-arms:no-field`, `order`, `several` and the dispatch-only messages in both message tables; the
  rule `[interp-union]` is defined here and `call-union-arms:unresolved` becomes `interp-union:unresolved` with every test that expects it
  retagged (`strings/`, `implicits/println.sv`); the kept names are those of section 5; **comment labels:** the kept functions that serve interpolation are retagged `[interp-union]`
  here, and the fill-only ones keep `[call-union-arms]` until 4e, which retags or deletes them with the rule; the call, operator, field and link hooks of
  package 0 are removed; the 30 test lines that mention `call-union-arms` are retagged or removed.
- *Acceptance:* a grep gate that **the deleted names** (not the kept ones) are gone; every existing test unchanged in output;
  `every_diagnostic_id_names_a_defined_rule` green.
- *Exit gate:* generated code byte-identical to package 4c.

### Package 4e: implicit fills, and the interpolation-only fill path
- *Entry:* package 4d (the user approved the count, section 12 item 20). The sweep carves with `over` (for example `show over *` for the
  fill) rather than wrapping the value in an interpolation, where both are possible.
- *Changes:* an implicit parameter whose type is a union with no function for it is a refusal asking for the carved form (`show over *`),
  **except for fills reached from an interpolation** (and an `assert!` subject text), which keep their per-arm behaviour throughout
  their chain behind the flag of section 5; the other callers of `arm_dispatch_fill` and of `ImplicitArg::Arms` are removed, and `some_fn_accepts` (check.rs:9794) reads the flag, so
  `println(xs)` is not applicable outside an interpolation; the hooks
  of package 0 for fills are removed; `[call-union-arms]` is retired and the remaining tests retagged. **The sweep:** `println(u)`,
  `println(xs)` and every plain call whose implicit fill dispatched are rewritten to an interpolation or an explicit carved fill (a
  `println(xs)` with `xs: List<Str | Int>` cannot be written `to_str over *`, since the carve applies to the outer `List`); the notes record
  the form chosen for each listed site.
- *Acceptance:* `.../check/dispatch/fills_and_text.sv` (new: an implicit `?show` over a union in a plain call is the refusal and
  `show over *` fills it; `"${u}"` with and without a whole-union `to_str`; `"${u}"` with `None` among the arms; **`"${xs}"` with
  `xs: List<Str | Int>` is accepted and `println(xs)` is the refusal**; `println(u)` with `u: Ok Int | Err Int` and only `to_str(Int)` is the refusal naming the carved form; `"${xs}"` inside a lambda argument; a `by auto` struct with a union
  field interpolated; a struct whose `to_str` has an implicit over a union, interpolated; an `assert!` subject text whose value holds a union **nested** (`assert!(xs == ys)` with `xs: List<Str | Int>`: the text is built per
  arm, as today; a top-level union with no whole `to_str` has no text, today and after); an explicit
  `to_str(u)` is the refusal naming `over`); the run-data programs `types/union_text.sv` (lines 33-40) and `types/values.sv` unchanged in
  output after the sweep.
- *Exit:* green.

### Package 5: tag declarations and tag application syntax
- *Entry:* packages 2 and 3 (parser edits meet at `parse_ident_expr` and the re-typing code, so package 5 starts after package 3). Runs in
  parallel with packages 4a to 4e (its check.rs edits are new functions only; it rebases after 4e).
- *Changes:* `tag` as a contextual word (section 5); `Item::Tag(TagDecl)` with generic parameters, optional payload, `export`, doc
  tags and `@compilerknown`; **the prefix application parses** (`parse_ident_expr`; `Expr::Tag`; binding to the next postfix
  expression; no collision with qualifier runs `Mut List(..)` or qualified struct literals `Ok P {..}`; `f Ok x`, a statement
  beginning with a tag name, and a payload-less tag value are named cases), printed and formatted, handled in every pass that matches on `Expr` before the checker (`desugar.rs`, `visit.rs`/`visit_mut.rs`,
  `names/values.rs:872`, `comptime.rs:1214`) and after it (`deduce.rs:1321`, the payload moved like a call argument; `lends.rs:426`;
  `reach.rs:709`), with `Expr::Retype` as the model; **`Item::Tag`** is matched by hand in about 25 files that match on `Item::Qualifier` (`node_id.rs`,
  `positions.rs`, `roots.rs`, `scope_ids.rs`, `refine.rs`, `check_cache.rs`, `reach.rs`, `names/*`, `doc_examples.rs`, `decl_id.rs`,
  `ir/gate.rs`, `ir/build.rs`, `salvo-cli/src/docs.rs` `decl_name_span` and the wiki generator, so a tag gets a wiki entry); those that end
  in `_ =>` get an explicit arm, found by grep for `Item::Qualifier`; and **refused by the checker until
  package 6a-i** (`tag-application:not-yet`); resolver and namespace shared with types, qualifiers and effects (a clash is an error);
  `KnownKind` gains a tag kind and `std_compiler_known_names_are_tagged` follows; tm-grammar category and the committed grammar; LSP
  hover and completion kind.
- *Acceptance:* `crates/salvo-syntax/tests/corpus/tags.sv` and its snapshot (negative cases: `fn tag(..)`, a field `tag: Str`, a
  local `tag`); `.../check/tags/declarations.sv` (generic tag, payload-less tag, clash with a type, export, `@compilerknown`);
  `.../syntax/tag_application.sv` (precedence: `Ok f(x)`, `Ok x.y`, `Ok x + 1`).
- *Exit:* green; no behaviour change for existing programs.

### Package 6a-i: tagged values in the checker's types
- *Entry:* packages 4e and 5. Touches check.rs and types.rs: **serial with every other check.rs package**.
- *Changes:* **`Ty::Tagged { tag, payload }`**, `Ty::untag()` (all nested tags) and `Ty::shape()` (section 5); the claim helpers of section 5
  **defined** (their readers move in 6b); display; `Ty::union_of` (one payload per tag, `type-union:tag-payload-conflict`; written order kept);
  `is_subtype` and transparency (a tagged value drops all its tags where a plain payload is wanted, including operators, so `Ok x + 1` is
  `plus(Int, Int)`; `List<Ok Int>` is not a `List<Int>`); the application is typed (`Ok 3` is `Ok Int`; `tag-application:not-yet` removed);
  `read_arm_map`, `nested_group_arm` and the `union_of` identity learn tags, so two tags over one payload type are told apart;
  `is_erased_qual`/`strip_erased_quals` leave a tag alone; **the three shape sites the acceptance needs move to `Ty::shape()` here** (the
  field read, `check_dot_call`/`check_member_call` for a dot call, and the `for` subject), and 6b moves the rest; **a tag whose payload carries `Mut`, `proj`
  or a linear type is refused (`tag-payload:not-yet`) until 6b**, so the claim readers that do not yet see through tags cannot accept a wrong
  program; `wire.rs::wire_blocker_at` and `canonical_ty` get their `Tagged` arms; `-Tag` is
  a plain error from here on; a tag with more than one type parameter and a tag declared inside a `namespace` are refused (section 12, items
  17 and 18); the compiler is built with the new variant and every exhaustive `match` over `Ty` it reports (about 10 to 12) is
  fixed. Run tests stay off until 6a-ii: **`tag-ir:not-yet` is raised at one point, `salvo_backend::driver::check_for_emission_over`**, which both
  backends call, when a non-std file declares a tag (not in `build_program`, since the check-data tests run the IR analyses over un-erased
  tagged types, which they keep doing).
- *Acceptance (check tests):* `.../check/tags/arms.sv` (written with test-local tags `Good`, `Bad`: an arm of a tag; one tag with two payload types is
  `type-union:tag-payload-conflict`; `Good (Good Int)` differs from `Good Int`; `Good (Bad Int)` differs from `Bad (Good Int)`; `Bad (Str |
  Bool)`; two tags over one payload type through a conversion), `transparency.sv` (passes to `f(Int)`; `Good (Good x)` to `f(Int)`;
  `Good x + 1`; `List<Good Int>` into `List<Int>` refused), `shape.sv` (a field read, a dot call and a `for` over a tagged value),
  `payload_claims.sv` (a tag over a `Mut`, `proj` or linear payload is `tag-payload:not-yet`).
- *Exit:* green; every pre-existing test unchanged.

### Package 6a-ii: the erase boundary and unit tags
- *Entry:* package 6a-i.
- *Changes:* **the erase boundary** (`ir/build/erased.rs::erase`, with an explicit arm, and `rename_links`) follows the rules of section 5
  (wrapper tag kept only on a clash, outermost tag only, `Mut`/`proj` flat; the clash path keeps `Mut`/`proj` where it drops them today,
  stated in the notes); `literal.rs` recurses into a tag's payload and `arm_lit` returns `None` for a tag arm; `wire.rs::approx_ty` and
  `ir/build/erased.rs::approx_keyed` resolve tag names into `Ty::Tagged` through a shared core helper, and **`wire.rs::wire_blocker_at` and
  `canonical_ty` get their `Tagged` arms** (a payload-less tag hashes as today's `{}` struct); **payload-less tags** through the
  synthetic `StructDecl` of section 5, which needs: `Symbols::collect` entering tags in `first_type`, `first_std_type`, `clashing`, `decl_keys`,
  `key_modules` and `id_keys` (so a std tag's key is `Finished`, not `Finished§module`, and the Rust by-name sites still match), a
  `DeclIndex` id kind for the tag item, an `Item::Tag` arm in the IR's `build_item` (decls.rs:140) producing `Decl::Struct`, an owner for the
  synthetic `StructDecl` that outlives the program (built where the `Program` is assembled and still mutable, in `front`/`Program`
  construction, since `resolve` takes `&Program`; the erased copy re-collects it the same way; `decl_keys` is keyed by the synthetic decl's
  address; the checker's type for a payload-less tag is `Ty::Tagged { tag, payload: None-unit }`), and a struct literal `Finished { }` refused
  (`tag-unit:not-a-struct`); `Symbols.tags` itself lands in 6a-i; the IR lowers a tag application and a payload-less value; **the minimal tag selection the run tests need moves here from package 8**:
  `arm_matches` (check.rs:38780) and `union_test_for` select a `Ty::Tagged` arm by its tag for `is Tag` and a `when` arm head (package 8
  keeps exhaustiveness, `?:`, `over` positions, homes and stamps); `tag-ir:not-yet` removed; `known` gains the
  tag kind. No emitter, wire or host file changes.
- *Acceptance:* `.../run/tags/basics.sv`, `.../run/tags/nested.sv` (`Good (Bad Int) | Bad (Good Int)` runs and tests as two arms),
  `.../run/tags/payload.sv` (`Timeout | Cancelled | Int`; `Bad (Str | Bool)` inner wrap; the flat-`Mut`/`proj` erase rule checked at the IR dump level, without
  running a `Mut` payload, which waits for 6b),
  `.../run/tags/fields.sv` (a struct field `Good (Bad Int) | Bad (Good Int)` and an actor message union of two tags over one payload type), `wire.sv` (an actor
  message holding `Good Handle` keeps its `NoRemote` blocker), `unit_literal.sv` (`Finished { }` is refused) on both
  backends with the emitters unchanged; `Good "a" | Bad "b"` is two arms.
- *Exit:* green; every pre-existing test unchanged.

### Package 6b: claim and shape readers
- *Entry:* package 6a-ii. Checker only (the emitters see erased types).
- *Changes:* every reader that asks "what claims does this value carry" through `quals()`, `strip_quals`, `is_*` on `Ty`, the
  `emitted_arm_ty` claim filter, flow narrowing, dependent claims `Idx`/`KeyOf`, borrow checks and `is_borrowed_union` together with every **shape** match (`match ty.strip_quals() { Ty::Named .. }` and the like, which move to `Ty::shape()`), is **found by
  grep** (the review counted about 900 `quals()`/`strip_quals` mentions across core and the backends; the backends' are on erased
  types and stay) and each checker site is moved to `claims()`/`strip_claims()`/`with_claims()` or left on purpose, in a list in the notes;
  a claim written outside a tag is moved inside by the type lowering (`NonEmpty Ok List` equals `Ok NonEmpty List`); `Mut` and `proj`
  go inside. The list is split by area (flow and narrowing, borrow checks, dependent claims, `emitted_arm_ty`) **before the package starts**, one package per area if one run cannot hold it; package 6c's entry is that the notes' list is empty.
- *Also:* `tag-payload:not-yet` is removed here, once the readers see through tags.
- *Acceptance:* `.../check/tags/claims.sv` (`Ok NonEmpty List` equals `NonEmpty Ok List`; `Ok NonEmpty List` passed to
  `f(NonEmpty List)` and to `f(List)`; `Mut` on a tagged arm; `proj` on a tag union; a dependent claim through a tag); `.../run/tags/mut_payload.sv` (a `Mut` payload on a tagged union arm, both
  backends); **a grep gate**: after 6b, the lines of `grep -n 'strip_quals()\|Ty::Qualified' crates/salvo-core/src/check.rs
  crates/salvo-core/src/types.rs crates/salvo-core/src/ir/build/ crates/salvo-core/src/linear.rs crates/salvo-core/src/wire.rs
  crates/salvo-core/src/check/over.rs crates/salvo-core/src/literal.rs` (recursive) equal `notes/UT-6b-kept.txt`, each with a reason.
- *Exit:* green.

**Split (orchestrator, from the 6b survey `notes/UT-6b-areas.md`: ~900 sites to move against a ~250 per-run guide):** 6b runs as
6b-1 to 6b-4, serially (all touch `check.rs`), as in the status table. The section's acceptance is distributed: 6b-1 the two spellings
are equal and `Ok NonEmpty List` passes to `f(NonEmpty List)`/`f(List)`; 6b-2 `shape.sv` and byte-identical examples; 6b-3 `proj` on a tag
union and negative borrow/`Mut` tests on tagged values; 6b-4 `run/tags/mut_payload.sv`, the dependent claim through a tag, the grep
gate and `notes/UT-6b-kept.txt`. `tag-payload:not-yet` stays until 6b-4. Orchestrator call (engineering, not surface): a one-line
claim predicate on `Ty` (`is_proj`, `is_ref`, …) sees through tags at its definition rather than at each of its ~130 call sites.

### Package 6c: generics, projection payloads and the remaining sites
- *Entry:* package 6b (its grep gate holds).
- *Changes:* `unify` binds `T` by the written parameter type (`identity(Ok 1)` binds `T = Ok Int`); a tag whose payload is a projection
  `T in ?l` (the `merge_proj_quals` hazard of `qualify` does not reach a tag); the remaining `Ty::Qualified` sites the notes of 6a-i, 6a-ii and 6b
  deferred.
- *Acceptance:* `.../check/tags/{generics,projection_payload}.sv` (`identity(Ok 1)`; a payload `T in ?l`; a generic struct holding a
  tagged field); `.../run/tags/generics.sv` (both backends).
- *Exit:* green.

### Package 7: overloads and arm inference for tags
- *Entry:* package 6c.
- *Changes:* overloads on tags (`f(Ok Int)` with `f(Int)`, `[fn-overload-rank]`, `[fn-emit-name]` level 2, including a tag whose payload
  is a union such as `Ok (Str | Bool)`); `[qual-arm-infer]` supports **both provenance qualifiers and tags** (std still uses provenance
  until packages 9 and 10) through the same functions (`provenance_arms`, `infer_provenance_arm`, the return exemption :34568), and is
  **extended to call arguments and annotated `let`** by making the candidate test consult it; the extension can make an overload
  applicable that was not, so it first runs in **report-only mode** (a temporary hook, removed in this package) over std, tests and
  examples to list the programs whose resolution changes (`notes/UT-7-arginfer.txt`), then is enabled; ambiguity needs the tag
  (`type-union:ambiguous-arm`).
- *Acceptance:* `.../check/tags/{overloads,infer}.sv` (test-local tags): `f(Bad 3)` against `f(3)`, equal erased signatures emitted as
  distinct names, a bare payload to a unique tagged arm at an argument, an annotated `let`, a return; the ambiguous two-arm case; a
  literal union with `Other` is not auto-wrapped; an overload that becomes applicable; a generic callee; **the pre-existing suite
  unchanged** except the sites in `notes/UT-7-arginfer.txt`; `.../run/tags/infer.sv` on both backends.
- *Exit:* green.

### Package 8: exhaustiveness, `?:`, `over` and homes for tags
- *Entry:* package 7.
- *Changes:* (the selection of a tag arm by `is Tag` and a `when` head landed in 6a-ii) `when` exhaustiveness and `pick_last_arm` select by
  tag, and `is` with several tags (`is Good | Bad`); a tag arm whose payload
  is a union is a valid `when` subject after narrowing (the `when-union-subject:qualified-union` refusal stays for claim qualifiers
  only); `over_position` takes the payload's arms of a tag arm and the generated chain narrows the payload and keeps the tag for
  overload choice (checker map, item 7); `-Tag` is the error of section 5 (a plain error from package 6a-i on); `[union-arm-home]` (`unique_shape.rs`) treats a tag's
  module as the home of its arms; comptime `Arm.type_hash`/`Arm.index` keep tag arms distinct (already so today). **Equality, hashing and ordering of a union are
  not compiler rules:** they are what the comptime templates of `std.core.auto` stamp (`eq`, `hash` and `cmp` over `T is Union`), so this
  package changes no checker rule for them; it exposes the tag on the comptime `Arm` kind (name and payload type) where the templates need
  it, and adjusts the templates so a stamped `eq`/`hash` identifies an arm by its tag and payload and a stamped `cmp` orders by the
  stamp-site written order, as today. The home rule is tested with test-local tags in two
  test modules (tag `Good` in module `lib_a`, `struct Mine` in `app`): `eq` over `Good Mine | Bad Str` written in `app` is refused,
  written in `lib_a` is refused, and `eq` over `Good T | Bad S` is allowed in `lib_a`; the std example (`tag Ok` in
  `std.core.result`) becomes a package-10 case.
- *Acceptance:* `.../check/tags/{narrowing,when,pick,over,homes,stamps}.sv` (`is Good`; `when` over a `Good (A | B)` payload; `?:`
  on `Good Int | Bad Str` picks the last *written* arm; `f(e) over Str | Bool`; the home cases; `type_hash` of `Good Int` differs from
  `Bad Int`; a stamped `eq` and `hash` over `Good Int | Bad Int` keep the arms apart; a stamped `cmp` unchanged for `Manual | Imported`); `.../run/tags/{dispatch,over_payload}.sv` on both backends.
- *Exit:* green.

### Package 9: the iterator family moves to tags
- *Entry:* package 8; the user's std edits resolved (verified at package 0).
- *Changes:* `Emitted` (iterator.sv, with its **projection payload** `Emitted (T in ?l)` and the `?l` links), the payload-less `Finished`
  (today a struct, `known::FINISHED_STRUCT`) and `End` (stream.sv) become `@compilerknown` tags; the constructors `emitted`,
  `finished` (about 430 `.sv` sites) are removed with a parser-driven list; `emitted_arm_ty` (two arms, now tags; its returned index
  and `PassDriver.emitted_arm`), the `for` lowering (`ir/build/body/exprs.rs:3454`, :3487), `unique_shape.rs` :117/:122, stream and
  `lib/platform` switched; the re-typings that named `Emitted`, `Finished`, `End` are ported or deleted by the rule of package 10 (a claim qualifier that remains; only workarounds for `when-union-subject:qualified-union` are deleted). **`Emitted` becomes a tag first, over a payload that still holds provenance `Ok`/`Err`**: `Emitted (Ok Str | Err Str) | Finished` is a tag over a union of qualified arms, well defined because the payload carries its own qualifiers; the two emit tests that combine them (`crates/salvo-backend-rust/tests/emit/iteration/hand_passes.sv:150`, `crates/salvo-backend-kotlin/tests/emit/iteration/passes.sv:151`, with `emitted(ok(..))` constructors) are rewritten with `Emitted (ok x)`-style tag applications and stay green.
- *Acceptance:* the whole existing suite; `.../check/tags/{std_iter,projection_payload_std}.sv`; `run/iteration` (including the **rooted and
  bundled iterator** cases that the Rust emitter recognises by the name `Finished`), `run/linear` and the `iter fn` tests green on both
  backends with identical outputs, and **no golden or `lib/platform` text diff** from `Finished` and `End` (they are empty structs at the IR
  boundary, section 5); any other diff is listed in `notes/UT-9-diffs.txt` **before the sweep** and compared at exit; `End` and the stream family may be split into their own package if the list is too long for one run; `unique_shape.rs:117/122` and `desugar.rs:838` are syntactic over written types (a tag is written like a qualifier) and need no change; `Other` and the claim-like provenance qualifiers untouched (a grep
  gate).
- *Exit:* green.

### Package 10: the Result family moves to tags
- *Entry:* package 9.
- *Changes:* `Ok`, `Err`, `Errs` (result.sv), `Thrown` (throw.sv) become `@compilerknown` tags; the constructors `ok`, `err`, `errs`,
  `thrown` and the type-named forms `Ok(x)`, `Err(x)` are **removed** with a parser-driven list of every use (about 300 `.sv` sites,
  Rust test strings, `.md`, `modules/aws` generator output and `lib/platform`); `known.rs` (adds `ERR`, `ERRS`), `check_try` and
  `core_qualifier` (`Ok T | Thrown M`, the `throw-try:*` checks) and every string-name match of `"Ok"`, `"Err"`, `"Errs"`, `"Thrown"` in
  `crates/*/src` (listed in the notes) switched; `Err Str | Err Bool` becomes `Err (Str | Bool)`; the std example of the home rule
  (`Ok MyType | Err Str`) is added as a case; the two iterator emit tests of package 9 now use tags for `Ok` and `Err` too. **The re-typings that named these qualifiers (`x := -Ok` and the like, about 41 sites,
  mostly tests of re-typing itself) are ported to a claim qualifier that remains (`NonEmpty`, `Sorted` or a test-local one), not
  deleted**, keeping one case each of: an arm of a union, a narrowed `Mut`, a field path (`h.result ::= ..`), a call result; only
  re-typings in std and examples that merely worked around `when-union-subject:qualified-union` are deleted. Programs where
  `ok(ok(x))` collapsed to `Ok x` are reviewed.
- *Acceptance:* the whole existing suite, with the expected golden diffs listed in `notes/UT-10-diffs.txt` **before the sweep** (erased text changes where a clash arm carries `Mut`/`proj`, and where `Err Str | Err Bool` becomes one nested `Err (Str | Bool)` arm); `.../check/tags/std_result.sv`; `run/throwing`, `run/files`, `run/args`, `run/network` areas
  green on both backends with outputs identical to package 8's; a re-typing test file still covering the four cases above.
- *Exit:* green.

### Package 11: retirement of Phase 1
- *Entry:* all Phase 1 packages.
- *Changes:* retire this document (rules to LANGUAGE_SPEC.md and BACKEND_SPEC.*.md, the record to COMPLETED.md "Design record: union
  tags (Phase 1)", what is still open to ROADMAP.md, where the Phase 2 entry already points at UNION_REPR.md), update TOUR.md and
  `examples/README.md`, check `salvo docs` and the `wiki/` test. UNION_VS_ENUM.md stays (UNION_REPR.md cites it) and UNION_REPR.md is
  re-checked against what Phase 1 built. No earlier document work is deferred to here.
- *Exit:* green; `tmp/` empty; worktrees pruned.

## 8. Dependency graph and lanes

```
0 -> 1a -> 1b ------------> 3 -> 4a -> 3b -> 4a-ii -> 4b -> 4c -> 4d -> 4e -> 6a-i -> 6a-ii -> 6b -> 6c -> 7 -> 8 -> 9 -> 10 -> 11
0 -> 2 ----^          3 -> 5 (parallel with 4a to 4e) --------^
```
- Serial on `check.rs`: 1a, 1b, 3, 4a, 3b, 4a-ii, 4b to 4e, 6a-i, 6a-ii, 6b, 6c, 7, 8 (and the checker edits of 9 and 10); package 6a-i starts after 4e has
  merged. Serial on `parser.rs`: 2, then 3, then 5 (package 5 starts after 3). Package 2 runs in parallel with 1a and 1b (parser against
  checker; rebase between); package 5 runs in parallel with 4a to 4e (its check.rs edits are new functions only; it rebases after 4e).
- **Rows added before a package starts:** package 6b is split by area (flow and narrowing, borrow checks, dependent claims, shape matches,
  `emitted_arm_ty`) and a kind of package 4c whose count is too large gets its own package; the orchestrator adds those rows to this graph and
  to section 13 **before** the package starts, and no package starts without its row.
- Lanes live in `target/wt-<lane>` with their own `CARGO_TARGET_DIR`; full test runs staggered.

## 9. Transitional list

| Workaround | Introduced | Removed |
|---|---|---|
| Listing hooks (pairing paths and typed-local assignment; the other `arg_fits_param` callers) | 0 | 4a |
| Listing hooks at every dispatch attempt | 0 | 4d and 4e |
| `::` accepted but not required | 3 | 4a |
| Automatic dispatch serves the kinds not yet converted | 4b | 4d (calls, operators, fields, links, deleted) and 4e (implicit fills) |
| The interpolation flag and the kept interpolation fill path | 4e | **permanent** |
| `tag-application:not-yet` | 5 | 6a-i |
| `tag-ir:not-yet` (no IR lowering of tags) | 6a-i | 6a-ii |
| `tag-payload:not-yet` (a tag over a `Mut`, `proj` or linear payload) | 6a-i | 6b |
| `tag-test:not-yet` (`is Tag` and a `when` arm on a tag) | 6a-i | 6a-ii (removed) |
| `tag-test:payload-union` (`is Str` on a single `Bad (Str \| Bool)`) | 6a-ii | 8 |
| `tag-payload:nested-optional`, `:nested-optional-generic` (a tag over an optional payload where it would share `null`) | 6a-ii | Phase 2 (UNION_REPR.md) unless 8 solves it |
| `tag-payload:nested-conversion` (a re-wrap that changes a tagged arm's payload) | 6a-i | 6c (6a-ii's IR lowering does not cover it) |
| `tag-decl:duplicate` (two modules declaring one tag name; tags keyed by written name) | 6a-i | 11 decides: keep as a rule or key tags by module |
| The set of link keys (the gate of 4b and 4c) | 0 | 4d |
| Report-only mode of the arm-inference extension | 7 | 7 |
| Test-local tags (`Good`, `Bad`) named apart from `Ok`/`Err` | 6a-i | 9 and 10 |
| `Emitted` is a tag over a union whose arms are still provenance `Ok`/`Err` | 9 | 10 |
| Provenance `Ok`, `Err`... coexist with tags; `[qual-arm-infer]` serves both | 6a-i, 7 | 10 |
| Tags erased to wrapper tags at the IR boundary | 6a-ii | Phase 2 (kept as the runtime form) |

## 10. Recorded measurements

To be filled by package 0: the sorted lists of widenings, collapses and dispatched calls by call kind; baseline timings and the
`.rcgu.o` count.

## 11. Risks

- **A 51,000-line `check.rs` with many packages editing it.** Serialised; each package's diff is reviewed before its full run.
- **Package 4b removes a documented, built feature** (`Unions.md` "Calling a function with a union", also for operators, field reads,
  `?.` and implicit fills) and changes every program that relied on it: package 0 counts them per call kind, the user approves the
  counts (package 4b's entry); calls sweep to `over` (mechanically for one union operand; a second union operand needs `over (*, V)` or a narrowing per site), the other kinds need a narrowing chosen per site; each of 4b, 4c, 4e starts only after its counts are approved.
- **Meaning changes** (each a reviewed list): `Ok (Ok Int)` differs from `Ok Int`; `Err Str | Err Bool` is rejected; `[qual-arm-infer]`
  starts applying at call arguments (can make an overload applicable); automatic dispatch of calls is dropped; a union passed into a
  non-union parameter is an error; widening a union needs `::`; `NonEmpty Str` enters the `NonEmpty Str` arm instead of the `Str` arm,
  and `A B Str` into `A Str | B Str` is an error (package 1a); `-Ok` on a tag arm is an error; **`Ok "a" | Err "b"` is two arms where it is one `Str` arm today**; a plain-call fill with an arm-wise fit (`println(u)` with only `to_str(Int)`) is dispatched per arm today and is refused from 4e; an
  explicit `to_str(u)` of an arm-wise fit needs `over *` or `::` from 4a, while `"${u}"` keeps running per arm; payload-less tags are unit values and a union may hold several; re-typings that named `Ok` or `Err`
  change type where they merged arms.
- **Hand-written host files and the wire are untouched** in Phase 1; the platform glue is regenerated only where std signatures change.
- **If package 9 or 10 cannot go green:** no commit; the tree is kept or committed on `wip/<package>`.

## 12. Decisions

**Taken (user, 2026-12).**
1. `Ok (Ok Int)` becomes a different type from `Ok Int`.
2. The lowercase constructors `ok`, `err`, `errs`, `emitted`, `thrown`, `finished` are removed; the prefix tag application replaces them.
3. The wire tag byte becomes the canonical rank (by tag name): **Phase 2**.
4. `type!(place: T)`, `proj!(place: ..)` and `assert!(x: T)` stay on `:`.
5. Type-identified arms on Kotlin use a synthetic wrapper class per arm type first: **Phase 2**.

**Taken since (user, 2026-12).**
6. Per-arm dispatch is always requested with `over`; the automatic dispatch is dropped for calls, operators, field reads, `?.`, `?>` and implicit
   fills; **plain string interpolation keeps today's per-arm behaviour** (it means `to_str(u) over *`), while an explicit `to_str(u)` needs the
   `over *` (packages 4b to 4e).
7. A union that fits a non-union argument is an error naming `::` and `over` (package 4a).
8. Lifting a non-union value into a union is implicit; widening or narrowing a union needs `::`, including adding `None` (package 4a).
9. The most specific accepting arm rule is adopted (package 1a).
10. Nested tags are different types; qualifiers must be proven (`x :: NonEmpty List` on a plain `List` is an error); claims live inside
    a tag; a nested tag drops completely where a plain payload is wanted (packages 3, 6a-i, 6b).
11. The bare postfix `::` replaces `:: _` (packages 2 and 3). `is T` on a variable arm must be testable, so generics are specialised
    on both backends (Phase 2). The split into two phases (this document and UNION_REPR.md).
12. Fills reached from an interpolation, and an `assert!` subject text, keep per-arm behaviour throughout their chain; every other fill
    over a union needs `over *` (packages 4a, 4e).
13. `println(u)` and `println(xs)` (plain calls whose implicit `?to_str` is a union fill) become refusals; the sweep writes an interpolation
    or an explicit carved fill (package 4e).

**Taken during the build (user, 2026-12).**
14. An assignment to a local whose type was inferred (`let c = 0; c = read()`) **collapses**, as a typed local does (`CoerceSite::InferredLocal`
    counts as a written target; packages 1b's follow-up in 4a).
15. An element write (`xs[i] = u`, `CoerceSite::Element`) is **implicit**, like a typed-field assignment (package 4a).
16. A tag's payload starts at a name, a literal or another tag on the same line (`Good x`, `Good 3`, `Good Bad x`); `Good -1` is a
    subtraction; `Good Bad(x)` is the call `Good_Bad(x)`, written `Good (Bad(x))` (package 5, as built; may be generalised later).
17. A tag with more than one type parameter (`tag Pair<A, B>`) is **refused** (package 6a-i).
18. A tag declared inside a `namespace` is **refused** (package 6a-i).
19. The user approved the package-0 count of dispatched calls (30 calls, 9 dot calls) for package 4b's sweep.

20. The user approved the package-0 counts for 4c (operators 33, field reads 20, `?.` links 35, `?>` links 4) and 4e (implicit fills 34);
    for a plain call over a union the sweep prefers carving with `over` to wrapping the value in an interpolation.
21. `assert!(x: T)` is not a re-typing (a re-typing that checks always succeeds, so there is nothing to assert): package 2's single-`:`
    exception inside `assert!` is removed; `assert!(x: T)` is a parse error whose hint names `type!(x: T)` (scheduled in package 4b).
22. **`place ::= L` is the assignment `place = place :: L`** (user, 2026-12), as `x *= 2` is `x = x * 2`: the statement is lowered to the
    assignment and one set of rules decides that form. **Core does not decide whether a re-typing changes the run-time value**
    (user, 2026-12: dropping `Mut` from a `Mut Str` turns a Kotlin `StringBuilder` into a `String`, a Rust backend does nothing): core states
    the place's type after the statement and the conversion steps (`DropMut`, `Collapse`, `Rewrap`, ...), and the IR carries them as one
    re-typing of the place; each backend decides how to spell it (no-op, a conversion at each later read as today, or a fresh binding).
    A written type or the bare form converts and writes back, so `s ::= Str` on `s: NonEmpty Str | Str` collapses and `s` reads as `Str`. The decision is the checker's,
    on resolved names; `qual-retype:stmt-conversion` goes away; the bare `s ::=` re-types `s` to its declared type (forgetting a
    narrowing). Built in package 3b (after 4a).
23. Package 7's arm-inference extension may change which overload a program resolves to; the user does not need to approve the changed
    programs (the report-only list is still written to notes for the record).
24. The user approved the sweeps of packages 9 and 10 (the constructor removals and `Err Str | Err Bool` into `Err (Str | Bool)`).

25. **A union of `Mut` (or borrowed) arms widened at a call is written `::` too** (user, 2026-12, option (c), for consistency): `grow3(v ::)`
    with `v: Mut A | Mut B` into `Mut A | Mut B | Mut C` re-lends the place into the wider union; without `::` it is `type-widen:explicit`
    like any union widening. `qual-retype:place-union` keeps refusing a `::` that would *convert* a place (a collapse or a reshape that is not
    a re-lend). Built in package 4a-ii (after 3b).

**12b. Defaults confirmed by the user (2026-12), with three changed:**
1. A written type after `::` (`e :: Int | Str`) is a conversion to that type, the same as the bare form with the type as target (package 3).
2. `x :: -Ok` on a tag arm is an error (tags are not claims; narrow with `is Ok`); `-Q` on a claim qualifier is unchanged (package 8).
3. `f(Int)` and `f(Ok Int)` may coexist; the most specific wins (package 7).
4. Collapsing arms that share a host type (`Ok Int | Err Int ::` into `Int`) is allowed (package 1b).
5. Functions are generic over payloads, never over a tag.
6. **Changed:** equality, hashing and ordering of a union are not compiler rules; they come from the comptime templates of `std.core.auto`
   that stamp `eq`, `hash` and `cmp` for unions, adjusted so arms are identified by tag and payload (package 8).
7. A payload-less tag (`Timeout`, `Finished`) is a unit value, an empty struct at the IR boundary and at run time (no emitter change), and a
   union may hold several (`Timeout | Cancelled | Int`) (packages 6a-ii, 9).
8. `Emitted` becomes a tag before `Ok` and `Err` do, so a provenance qualifier never sits over a tag (package 9 before package 10).
9. **Changed:** `?.` and `?>` over several arms work when the link's function takes the remaining union whole; they never dispatch per arm,
   and need narrowing otherwise (package 4c).
10. **Clarified:** an interpolation `"${u}"` of an arm-wise fit (`Ok Int | Err Int` with only `to_str(Int)`) runs per arm, as
    `to_str(u) over *`; an **explicit** call `to_str(u)` needs `over *` (or `::` for a collapse) (package 4a).
11. Interpolating a union that holds `None` behaves as it does today (the arms of the interpolation's own path, `None` included, its text
    from `to_str(None)` where one is declared and the ordinary refusal otherwise) (package 4e).

## 13. Status

| Package | State | Commit |
|---|---|---|
| 0 baseline and counts | done (860/860, 3m50s warm) | 8bb979e5 |
| 1a arm map, most specific arm | done (860/860, 218s warm) | c09b5167 |
| 1b collapse where the target is written | done (861/861, 197s warm) | 99afa923 |
| 2 `::` and `::=` | done (873/873, 218s warm) | 0d72b612 |
| 3 bare `::` and written types | done (877/877, 217s warm) | 61ebdf87 |
| 4a explicit union conversion rules | done (880/880, 232s warm) | cc018a51 |
| 3b `place ::= L` is `place = place :: L` | done (882/882, 228s warm) | 734392d6 |
| 4a-ii widening a `Mut` or borrowed union with `::` | done (882/882, 224s warm) | 55e7dd06 |
| 4b calls dispatched only through `over` | done (884/884, 223s warm) | c504d4f9 |
| 4c operators, fields, `?.`, `?>` not dispatched | done `797c98d4` | warm nextest 885/885 (221s); aws check green; demo 7 errors |
| 4d deletion of the dispatch machinery (calls, operators, fields, links) | done `0a90e0dc` | warm nextest 885/885 (229s); 818 generated files byte-identical; aws green |
| 4e implicit fills, the interpolation-only fill path | done `5c76b07d` | warm nextest 886/886 (183s, orchestrator re-run); aws green |
| 5 tag declarations and application syntax | done (879/879, 225s warm) | 913e7183 |
| 6a-i tagged values in the checker's types | done `69db0d3c` | warm nextest 897/897 (236s); 24 generated trees byte-identical; aws green |
| 6a-ii the erase boundary and unit tags | done `228c0eeb` | warm nextest 909/909 (241s); 24 generated trees byte-identical; aws green |
| 6b-1 central helpers (`is_proj`/`is_ref`/`effect_claims`/`strip_top_proj`/`remove_quals` see through tags), claim-outside-tag lowering, `types.rs` shapes | done `92793089` | warm nextest 913/913 (230s); 24 trees byte-identical; aws green |
| 6b-2 shape matches in `check.rs`, `over.rs`, `literal.rs`, `wire.rs`, `ir/build` (may split 2a/2b) | done `048bfa93` | warm nextest 913/913 (228s); examples byte-identical; aws green |
| 6b-3 borrow checks (`check.rs` borrow code, `linear.rs`, `mut_lends.rs`) | done `3e4d09f9` | warm nextest 921/921 (237s); 24 trees byte-identical; aws green |
| 6b-4 flow/narrowing, dependent claims, `emitted_arm_ty`, other readers; removes `tag-payload:not-yet`; grep gate | not started | |
| 6c generics, projection payloads | not started | |
| 7 overloads and arm inference for tags | not started | |
| 8 exhaustiveness, `?:`, `over`, homes | not started | |
| 9 the iterator family moves to tags | not started | |
| 10 the Result family moves to tags | not started | |
| 11 retirement of Phase 1 | not started | |

## 14. Review record

**Round 1 (NOT YET, `notes/UT-review-r1.md`).** Blocking B1 to B10 and their fixes are in revision 2 (layout API before canonical
order, package 6 split, `::` grammar, documentation gates, widening after overload selection, canonical key, protocol hash, Rust rows
interim, package 10 list, package 2 sweep).

**Round 2 (NOT YET, `notes/UT-review-r2.md`).** B1 to B10 were fixed or partly fixed; new blocking N1 to N11 and their fixes in this
revision: N1 (tag application tested before it existed): the application parses in package 5 and is typed in package 6. N2 and N3
(`arg_fits_param` has about 20 callers; the listing hook was at the wrong place): the hook is at the selected pairing, package 1 gates
the per-arm dispatch to calls that support it and keeps the predicate for the others, a `CoerceSite` argument is added, literal unions
are carved out. N4 (variable arms have no layout; Rust's `[generic-union-span]` would break): section 5 says a bare variable arm has no
arm of its own and a layout exists only over substituted types; package 12 specialises such generics on Rust before the representation
changes. N5 (IR erasure contradicts the layout API): the tag arm stays visible to the IR and emitters; named position sites and a
shuffled-layout debug run replace the undecidable grep gate. N6 (the `::` list): `RetypeKind::To(Type)`, the keep-list rule,
`place ::= _` refused, pipeline needs parentheses. N7 (package 7 retargeting while std uses provenance): both kinds served until
packages 9 and 10, with a report-only run. N8 (package 10): split into 9 and 10 with corrected counts and a rule for the `-Ok` sites
(delete them). N9 (documents in the last package): every package lands its own documents, package 17 only retires. N10 (package 1's
other section 0cf defects): arm selection and the re-wrap fix are in package 1 with named tests. N11 (overload acceptance):
`[fn-emit-name]` and `[fn-overload-rank]` cited and the expectations stated.

**Round 3 (NOT YET, `notes/UT-review-r3.md`).** N1, N7, N9, N10, N11 were fixed; new blocking R3-1 to R3-6 and their fixes in this
revision: R3-1 (the flagged `Ty::Qualified` contradicts its invariants): a new `Ty::Tagged` variant, decided in section 5, package 6
split into 6a and 6b. R3-2 (package 1 too large; the site cannot reach the generic coerce): split into 1a, 1b, 1c, with the
`CoerceSite` mechanism of section 5. R3-3 (the shuffle gate cannot be green while host files are positional): the shuffle runs in
package 15, after both representations use named variants, over the run-data suites only. R3-4 (package 12 contradicts its
acceptance, under-specified): split into 12a and 12b, with the covered cases listed, the `union_spread.sv` golden change named, the
recursion bound a codegen error, and core filling `type_args` of synthesised calls. R3-5 (Kotlin `is T` on a variable arm): Kotlin
specialises such generics through a shared helper (12b.13, pending). R3-6 (package 13 too large and ordered before the representations):
the order change moves after the two representations (package 15). Non-blocking items taken: package 4 refuses handler constructions
and send payloads as call arguments, `Json` into `Json?` stays implicit (pending), the type of `x :: _` while ranking, test-local tags
in packages 7 and 8, the `-Ok` re-typing tests ported not deleted, `maybe_coerce` direct callers, check.rs serialisation of package 5,
package 2 parallel with 1, package 14 parallel with 16 resolved, expected-failure pins avoided, test counts and `.rcgu.o` hygiene, all
old-spelling messages, claim qualifiers in the canonical key, the lone-tag run-time representation, and `is_erased_qual`.

**Round 4 (NOT YET, `notes/UT-review-r4.md`).** R3-1 and R3-3 were fixed in direction; blocking C1 to C8 and their fixes in this revision:
C1 (variant names from a key written in package 15): the canonical key, the naming rule and the enum identity for tagless and mixed
unions are written in package 11. C2 (packages 13 and 14 too large): split into 13a/13b and 14a/14b with their own gates and shims.
C3 (12b.7 is not local; 1c's refusals have no spelling before package 3): 1c's entry gate and the fallback to package 4. C4 (6a's
acceptance needs emitter, erasure and arm-map work): moved into 6a with a two-tags-one-payload conversion case. C5 (tag over claims and
the site-finding method): the claims-inside-a-tag model, claim helpers and a grep list of readers (pending 12b.17, 12b.18). C6
(`CoerceSite` consumed once breaks on re-checks and copies): the read-only `site_of` map. C7 (`x :: _` against overloads has no
mechanism): the subject ranks, the conversion applies at the selected pairing. C8 (package 16's entry): 8, 12b, 13b, 14b. Non-blocking
items taken: the specialiser's logic in `salvo-backend` from 12a, `union_spread.sv` lines 12-13, at least ten synthesised calls, the
Kotlin `span_nested_slot` carrier, shared core files edited only in 11 and 15, the 12b header, `CoerceSite` no longer listed as
transitional.

**Round 5 (NOT YET, `notes/UT-review-r5.md`).** C8 fixed; new blocking C1 to C5 were all in the representation packages (the positional
shim is not coherent because generated `UnionN` also emits the wire codec and the hosts construct `Union7::U1`; naming an enum by its
sorted arm list merges `Ok | Err` and `Err | Ok`; no lent form for type-identified arms; package 6a too large; `Span` as a map key).
**Decision:** the representation, canonical order, wire, specialisation and row variables are split off into UNION_REPR.md (Phase 2,
parked, with the findings and the packages as last drafted); this document keeps the language surface and the checker, with tags erased
to today's wrapper tags at the IR boundary. Fixes taken for what stays: `site_of` keyed by `self.key(span)`; package 6a split into
6a, 6b and 6c; the fallback refusals of the old 1c in package 4a; the 12b header.

**Round 6 (NOT YET, `notes/UT-review-r6.md`).** Blocking C1 to C6 and their fixes in this revision: C1 (the erase boundary is
`ir/build/erased.rs::erase`, which ends in a wildcard; its rules, payload-less tags, `literal.rs`): section 5 and package 6a. C2 (the
approximation producers `approx_ty` and `approx_keyed`): resolved into `Ty::Tagged` through a shared helper in 6a, with a struct-field and
actor-message acceptance. C3 (a provenance qualifier over a tag in the 9-to-10 window, two existing emit tests): the iterator family now
moves first, so `Emitted` is a tag over a union of still-provenance arms. C4 (package 4b not self-consistent and too large; interpolation
has no existing `over` path; ten or more `call_arms` consumers; `?>` missing): split into 4b (calls), 4c (operators, fields, `?.`, `?>`)
and 4d (implicit fills, interpolation through a synthetic `Expr::Over`, deletion of the machinery and every consumer); `dispatch_binds`
and `no_dispatch` stay. C5 (4a's text contradicted itself): its refusals are final errors at the pairing. C6 (package 0's listing could
not see dispatch): hooks at `call_arms.insert`, every `ImplicitArg::Arms` record and the `?.`/`?>` links with kind, operand index and arm
count. Non-blocking items taken: `BorrowAs` and runtime positions in 1a, 6b split by area before it starts, `-`/`+` cases in package 3,
section 6 numbers, the `Ok "a" | Err "b"` meaning change, 12b numbering.

**Clarification after round 6 (user).** Interpolation keeps today's behaviour; only an explicit `to_str(u)` needs `over *`. Package 4d
therefore keeps the interpolation-only path (`ImplicitArg::Arms` from the interpolation site, `text_of`/`arm_switch`) and no synthetic
`Expr::Over` is built; this removes the one piece of new design that round 6 found in 4d.

**Round 7 (NOT YET, `notes/UT-review-r7.md`).** C1, C2 (round 6) and C5 were fixed; new blocking C1 to C5 and their fixes in this revision: C1 (a gate
by node kind cannot separate a link of `?.`/`?>` from a plain call): the gate is the link flag, the machinery is deleted at the end of 4c,
4d shrinks. C2 (keeping interpolation while deleting the implicit-fill caller breaks `"${xs}"` over `List<Str | Int>`): the fill chain of an
interpolation keeps its per-arm behaviour behind a flag, with a no-leak refusal case. C3 (`Finished` as a payload-less tag breaks Rust's
by-name matching): payload-less tags are lowered to empty structs at the IR boundary, named rooted and bundled iterator cases in 9. C4
(package 0's acceptance could not be met): failed dispatch attempts are recorded too. C5 (interpolation and 4a): interpolation's `to_str`
is exempt from the pairing refusal and `interp_has_text` counts only whole-union functions. Non-blocking items taken: 6a's entry, `reach.rs`,
`arm_lit`, the clash path and `Mut`.

**Round 8 (NOT YET, `notes/UT-review-r8.md`).** C4 (package 0 acceptance) fixed; blocking C1 to C4 and their fixes in this revision: C1 (4c
deleted the id that interpolation still emits): `call-union-arms:unresolved` becomes `interp-union:unresolved` with `[interp-union]`
defined in the deletion package, the kept names are listed, the deletion list gains `check_place_target`, `place_of`, `no_dispatch`,
`reach.rs`. C2 (no mechanism for payload-less tags): `Symbols.tags` plus a `unit_tag_structs` view read by the IR, ABI and `erase`,
never `lower_type`; `slots.rs` added; `[type-none-unit]` removed from 6a. C3 (the flag's extent): the whole of `check_interpolable`,
both probes, `interp_call` and the `assert!` text caller, a saved-and-restored field, with the `println(xs)` refusal and a lambda case.
C4 (4c too large; escape clause missing from sections 8, 9, 13): split into 4c (refusals and sweep) and 4d (deletion only, byte-identical),
4e (implicit fills). Non-blocking items taken: the link-span gate recorded where the origin is known, four exits of `check_dispatching`,
the shared whole predicate, section 9 rows (the flag is permanent), package 9's and 10's named diffs, the `arm_lit` wording, section 6
numbers, 12b split.

**Round 9 (NOT YET, `notes/UT-review-r9.md`).** Round 8's C1 and C4 fixed, C2 and C3 partly; new blocking N1 to N3 and their fixes in this
revision: N1 (a plain-call fill with an arm-wise fit passed the wrapped union): the whole predicate applies in `resolve_implicit_value` and
`pick_own_implicit` for every caller, the fill path is in package 0's listing, and 4a/4e have the `println(u)` cases. N2 (6a too large;
`strip_quals()` on a tag; wire blockers; Kotlin reads `Symbols.structs`): 6a split into 6a-i (checker types, check tests, `tag-ir:not-yet`)
and 6a-ii (erase boundary, unit tags, run tests); `Ty::shape()` for shape readers with acceptance; `Tagged` arms in `wire_blocker_at` and
`canonical_ty`; payload-less tags as synthetic `StructDecl`s in `Symbols.structs` with tag-first name resolution, so no emitter changes. N3
(4d's list): `reach.rs` and `refusals`/`resolution_refusal` kept, `WhenOrigin::Dispatch` added. Non-blocking items taken: `some_fn_accepts`,
the `assert!` case made precise, labels retagged, rows added before 6b and 4c kinds start, the link keys file-aware and built in 0,
package 5 after 3, `Expr::Tag` in every pass, the `x ::` site rule, the 4b hint mechanism.

**Round 10 (NOT YET, `notes/UT-review-r10.md`).** N3 fixed, N1 and N2 partly; new blocking C1 and C2 and their fixes in this revision: C1 (the
whole predicate was placed in the plain-call fill path, which already refuses arm-wise fits, and missed eight call kinds): it goes in
`arg_fits_fn_value` and covers all its call lines, with the definition, the eight kinds in package 0's listing and 4a's acceptance, and
`resolve_implicit_value` left unchanged with a pinning test. C2 (6a-i and 6a-ii acceptance needed 6b's work): the three shape sites move in
6a-i, a tag over a `Mut`/`proj`/linear payload is `tag-payload:not-yet` until 6b, the `Mut` payload run case and the wire blocker case move
to 6b and 6a-ii. Non-blocking items taken: the emission-point refusal named, the payload-less mechanism's `Symbols::collect` entries,
`build_item` arm, owner and the `Finished { }` refusal, `ArmHole::Arm`, the 6b grep gate, `Item::Tag` passes, the label rule, test-local tag
names in 6a, the 12b duplicate merged.

**Round 11 (NOT YET, `notes/UT-review-r11.md`, calibrated: blocking only if a package cannot end green, can let a wrong program through
uncaught, depends on later work, or breaks a rule or decision).** Round 10's C1 fixed, C2 partly; new blocking C1 (6a-ii's run tests needed
tag selection from package 8): `arm_matches`/`union_test_for` select a tag arm in 6a-ii, package 8 keeps the rest. Contradictions fixed: 4a's
and section 11's stale text on `resolve_implicit_value` and `println(u)`, `Any` in the predicate, the three-valued predicate with the error
at the commit point, the dot-call shape sites, the synthetic `StructDecl` owner and key, the 6b grep scope, 4c's dead-code warning.

**Round 12 (AGREE, `notes/UT-review-r12.md`).** Round 11's C1 and the contradictions fixed; the 6a-ii move verified (`check_when_body`
already consumes arms through `arm_matches_among`, so `is Tag` and `when` heads need no exhaustiveness change). No blocking findings by the
calibration. **Non-blocking items for the package agents** (each package's brief carries the ones for it): round 12 section (D) (`Var` among
the stays-whole types; `uniform_reaches` is a probe, not a call kind; `None-unit` spelled out; the 6b gate compares lines by content, not
`grep -n` numbers, and includes `ir/sig.rs`; the equal-key wording at section 5; `Bad (Str | Bool)` observed through the outer tag and an
interpolation of the payload in 6a-ii; `parse_check` resolving tag names in 6a-ii; trimming package 8's `narrowing.sv` against 6a-ii), and
the non-blocking sections of rounds 9 to 11.

**User's answers on 12b (after round 12).** Defaults confirmed except: 6 (equality, hashing and ordering come from the comptime
`std.core.auto` templates, not compiler rules: package 8), 9 (`?.`/`?>` work when the link's function takes the union whole: package 4c),
10 (clarified after round 13: `"${u}"` of an arm-wise fit runs per arm; an explicit `to_str(u)` needs `over *` or `::`: package 4a). **Round 13 (delta review of these changes):** dispatched.

**Round 13 (AGREE, `notes/UT-review-r13.md`).** The three changes match how `?.`/`?>` and interpolation lower today, and the `std.core.auto`
templates already tell tag arms apart by `Arm.index` and `Arm.type_hash`, so a tag member on `Arm` is added only if a template needs it.
**The user then clarified item 10**: `"${u}"` of an arm-wise fit runs per arm (it means `to_str(u) over *`), and only an explicit
`to_str(u)` needs `over *`; the `"${u :: Int}"` rule of revision 13 is withdrawn, so its one-callee column in package 0 is not needed.
Carried into the package notes (non-blocking): the 4c link refusal says "narrow" (a link cannot write `::` or `over`); 4a cases for an
explicit `to_str(u)` refused and accepted with `over *` and `::`, and for `"${u}"` running per arm on both backends; package 8's label rewording and own-`eq` cases; `Unions.md` saying that `"${u}"` means `to_str(u) over *`.
