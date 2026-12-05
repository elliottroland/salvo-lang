# NAMED_UNIONS_BUILD.md: the build plan for named unions and free unions

Working document for a multi-package build (revision 5, 2026-12, folds plan review rounds 1 to 4, section 15). The design is NAMED_UNIONS.md (revision 7, every question settled);
this file says how it is built. Counts come from `notes/NU-survey.md`. UNION_TAGS.md (Phase 1, packages 0 to 6b-3 committed) and
UNION_REPR.md (parked Phase 2) retire into this plan, and this plan retires with them (section 16). Status: **PLAN, revision 5 (review rounds 1 to 4 folded, section 15; round 4 verdict AGREE), not approved. No package may start before the plan has been reviewed and the user has approved it** (AGENTS.md, "Large changes: plan,
review, then build"). Section 13.0 records the user's decisions; 13.2 records the answers to the old restrictions R1 to R4 and the user's answers to R5 (settled, tenth batch of NAMED_UNIONS.md section 2) and R6 (settled, eleventh batch).

## 0. Working document: resume here

**Approved by the user (2026-12)** after review round 4 (AGREE), with the orchestrator's reading of R6 for parameters and return types accepted as a starting point to iterate on ("I'm open to anything initially and we can iterate after that"). Run unattended, one package at a time, stopping only for a language question or a package that cannot go green.

**This file is the working document of the build.** An orchestrator after a context clear, and every package agent, starts here.

- **How the build runs.** One sub-agent (gpu-coder) per package. Its prompt carries the package's section 8 text verbatim, the design
  sections it builds (NAMED_UNIONS.md), `notes/NU-standing-rules.md` (standing rules, stop rules, report format; gitignored) and the
  code map (section 6) and transitional list (section 10). The agent keeps resumable notes in `notes/NU-<package>.md` and does not edit
  this file. **The orchestrator** updates the status table (section 14) and this section after each package, runs a reviewer agent on
  each package's diff **before** its full test run, empties `tmp/` (keeping `tmp/timelog.txt`) and prunes worktrees after each commit.
- **Resuming a package after a failure or turn limit:** `git log`, `git status`, `git diff --stat`, `git diff --cached --stat`; read
  `notes/NU-<package>.md`; back up the diff to `notes/NU-<package>-run<k>.diff`; re-dispatch the same package with a RESUME NOTICE
  (review the existing diff, keep or fix or drop, then finish).
- **Hard stops for the user:** a language question raised by a package; a package that cannot go green; a sweep whose count is more
  than 25% over the plan's (the agent stops before the sweep and reports the number); any item that section 13 reopens (none is open:
  U1 to U17 and R1 to R6 are decided).
- **Before the handover:** a fresh nextest (`SALVO_E2E_FRESH=1`), `bash modules/aws/check.sh`, the examples regenerated and
  byte-identical to the checked-in output, the demo's diagnostics counted and reported (`cd demo && ../target/debug/salvo analyze`;
  `demo/` is the user's and is never edited, survey section 8 lists what it will need), and the time report.
- **Lanes run serially.** `target/` is 12 GiB and the disk is 92% full (23 GiB free, measured at the start of this plan), so no
  second worktree with its own `CARGO_TARGET_DIR` fits. Section 9 says which packages could run in parallel on a bigger disk.

**Decisions taken** (user, after review round 1; R5 in the tenth batch, R6 in the eleventh) are in section 13.0 and 13.2; plan reviews go to `notes/NUB-review-r<k>.md`.

**Not started.** Done before this plan: Phase 1 through `3e4d09f9` (UNION_TAGS.md section 13).

**For the final report** (the orchestrator appends a line per item: an agent's call that changes what programs accept, a measurement,
something left): none yet.

## 1. Scope in one paragraph

Unions become nominal. Every union value has a named union as its ceiling, declared with `type`, with tagged arms (`Ok T | ?Err ...E`),
auto-tagged arms (`Number`'s `Int`) and `?`-marked arms that the `?` operators remove. A written set of arms (`Int | Long`) is a
subset of its unique ceiling and changes only what the compiler knows. `T?` is the declared `Option<T> = Some T | ?None` and nests.
A named union may take one row parameter (`...E`), whose argument is zero types, one type or a **free union** of named member types.
`Result` is declared once in std, `try` gives a `Result`, `Throw` takes a row, and `Thrown`, `Errs`, `Emitted`, `Finished`, `other(…)`,
the standalone `tag` declaration, the `...T` span spread and "a named union inside another is spread" all retire. Literal unions are
subsets of their base type, with `Other` as a tag. Both backends get one enum or sealed class per named union (Rust: per instantiation;
Kotlin: nested arm classes), a Kotlin `Option` encoding that nests, per-member-set enums for free unions, boxed recursion on Rust, and
a wire form by tag name. Every anonymous union in std, tests, examples and docs that no named union holds gets one (at most 565
declarations over 154 arm sets, fewer under the maximal-set rule of N0b). The work is 47 packages in nine stages, all serial.

## 2. Starting state and preconditions

- HEAD is `3e4d09f9` ("Let the borrow checks see through tags"), warm nextest 921/921 at the last Phase 1 package (237 s).
- **The working tree has uncommitted edits that are not this work's**: `UNION_TAGS.md` (modified), `demo/demo.sv` (modified), and
  untracked `NAMED_UNIONS.md`, `NAMED_UNIONS_BUILD.md` (this file), `DATA_STACKS.md`, `PROJ_TODO.md`, `SLICES.md`, `UNION_VS_ENUM.md`,
  `UNION_REPR.md`, `.vscode/`, `demo/build/`, `demo/file.sv`, `demo/json.sv`, `demo/json.test.sv`, `demo/salvo.lock`, `tmp-clean.log`. **Precondition, verified by the orchestrator before
  package N0a starts:** the user commits the two plan documents (`NAMED_UNIONS.md`, this file) and `UNION_TAGS.md`, or leaves them
  untracked; every package stages explicit paths only and never touches `demo/`, `.vscode/`, `SLICES.md`, `DATA_STACKS.md`,
  `PROJ_TODO.md`, `UNION_VS_ENUM.md`, `UNION_REPR.md`.
- **std edits:** the user's std edits are committed (`f15be10f`). A package that edits `lib/std` runs
  `touch crates/salvo-cli/src/analysis.rs` before `cargo build`, since std is embedded, and regenerates `lib/platform` when emitted
  code or host files change (`cd lib && ../target/debug/salvo platform generate --backend '*'`).
- **Disk:** check `df -h .` before every package; 20 GiB free is the floor. `find target/debug/deps -name '*.rcgu.o' | wc -l` must stay
  five digits (AGENTS.md).
- Maps and reviews (gitignored, outside `tmp/`): `notes/NU-survey.md` (the counts), `notes/NU-review-r1.md` to `r4.md` (the design's
  reviews), `notes/UT-map-syntax.md`, `UT-map-checker.md`, `UT-map-backend.md`, `UT-6b-*.md` (older code maps: **line numbers have
  drifted, section 6 is re-verified**). Plan reviews go to `notes/NUB-review-r<k>.md`.

## 3. What the code does today (verified 2026-12 against `3e4d09f9`)

1. **A named union is a structural alias.** `lower_base_ref_inner` (check.rs:28290) expands `type X = A | B` to the lowered target when
   it meets the name ("Type aliases expand structurally", check.rs ~28551), so there is no type that is the named union itself.
   `Ty::union_of` (types.rs:1090) flattens nested unions, drops `Never`, and joins arms that differ only by projection links.
   `Ty::Union(Vec<Ty>)` (types.rs:428) is the one union type, `T?` lowers to `Union[T, None]` (check.rs:26972, `lower_type_subst`),
   and arm identity is a position over the runtime arms (`literal::runtime_arm`, literal.rs:251).
2. **Tags exist only as Phase 1 test machinery.** `Item::Tag`/`TagDecl` (ast.rs:139, :1198), `Symbols.tags` (program.rs:95),
   `Ty::Tagged` (types.rs:419), `Expr::Tag` for `Good x` (parser.rs:9284 `at_tag_application`; checker `check_tag_application`
   check.rs:32421). **std declares none**: `Ok`, `Err`, `Errs` (result.sv:95, :98, :156), `Emitted` (iterator.sv), `Thrown`
   (throw.sv:73), `Other` (other.sv:39) are still `provenance qualifier`s, and std has **no `Result` type** (the survey's 376 sites
   write `Ok T | Err E` out). `Finished` is a struct (`known::FINISHED_STRUCT`). Phase 1's `tag-*` rules are exercised only by tests
   that declare test-local tags (`Good`, `Bad`).
3. **`is A | B` already parses** as a disjunction of tests (`Sugar::Is`, parse_is_tail parser.rs:7573, `is-union`) and narrows to the union
   of what is tested. The design's "`is` takes a set" gives it subset meaning; it is not new syntax.
4. **`?:`, `?.`, `?>` are lowered before the checker** (`desugar::lower_picks` desugar.rs:2126) to a `when` whose two heads are holes
   (`ArmHole::Kept`, `ArmHole::Last`, ast.rs:3167) that the checker fills; "the last arm" is `pick_last_arm` (check.rs:52386), called
   at check.rs:40107 and :40280. So the `?`-marked arms replace that one function and its callers, not the desugaring.
5. **Phase 1 conversion machinery is in place and kept:** `CoerceSite` (check.rs:554), `maybe_coerce` (:40813), `coerce_repr` (:40962),
   `ConvertStep::{WrapUnion, Rewrap, Collapse, BorrowAs, WrapOption, ...}` (:615), `Checked::retypes` (:1473), IR `Stmt::Retype`
   (ir/nodes.rs:602), `ExprKind::MakeUnion` (:772), `ArmTest` (:951), `Rewrap`/`Collapse` lowered by both backends (Rust body.rs:3519,
   Kotlin ir_emit/mod.rs:1598, :1604). The arm map is computed in core (`types::read_arm_map` types.rs:2164, `literal::runtime_arm_map`).
6. **The IR erases tags at the boundary** (`ir/build/erased.rs::erase` :131): a tag arm becomes its payload, and the wrapper tag is kept
   only where two arms of one union clash. The emitters see positional unions: Rust `UnionN` generated per arity
   (`generate_unions_file` emit.rs:231, `union_lent_impls` :335), Kotlin sealed `UnionN` (emit.rs:128).
7. **The wire tag is a position** (one byte, the arm index; `canonical_ty` wire.rs:369 hashes written order). Hand-written host files
   hard-code `UnionN`: lib/platform/std/fs/host.rs and host.kt, net.rs and net.kt, `lent.rs` in the Rust runtime.
8. **`over`, `::`, the explicit-widening rules and the interpolation-only dispatch path are built** (UNION_TAGS.md packages 1a to 4e).
   Per-arm dispatch is gone except in interpolation; `type-widen:explicit` demands `::` at every union widening at a call or typed
   local (to be relaxed within one ceiling, N6a1).
9. **Kotlin has one nullable level and erases generics**; Rust's `Option` is physical. `T??` is flattened today (the nested-optional
   defect in ROADMAP).
10. **A new check-data area is a directory plus one `area!(name);` line** in crates/salvo-core/tests/check_data.rs; emit data areas
    are listed in an `areas!` line (emit_data.rs of each backend); run data areas are picked up by listing. Docs gates
    (`the_wiki_is_current_when_present`, `every_diagnostic_id_names_a_defined_rule`, `std_doc_examples_check`,
    `std_compiler_known_names_are_tagged`, docs_tests.rs; the formatter corpus `tests/print/*.sv`; `keywords_are_fully_categorized`,
    lang.rs:651) run in every package.

## 4. Decisions this plan fixes (the plan's own calls; the user's are in NAMED_UNIONS.md section 2)

Compiler-internal choices the design leaves open. Section 13 lists the language-surface ones, which this plan does **not** decide (the user decided them: section 13.0).

- **T1. The type model.** Three kinds of type, added beside today's `Ty::Union` so that no package edits every reader at once:
  - `Ty::Subset { ceiling: Ceiling, arms: ArmSet }` (new): a nominal union or a subset of one. `Ceiling` is `{ key, args, info }`, `info` an
    `Arc<UnionInfo>` built at collection (arm declarations: tag, payload type template, `?` mark, auto-tagged or not, home module), so
    `Ty::arms()` and the context-free functions of types.rs keep working, and a recursive union's payloads are computed on demand.
    The whole ceiling is the subset with every arm. A one-arm subset (`Result.Ok T`) is a `Subset` with one arm (the "at least two
    arms" invariant of `Ty::Union` does not apply). Equality is ceiling key and arguments plus arm set.
  - `Ty::Free(Vec<Ty>)` (new): a free union, members sorted by qualified name (canonical, NAMED_UNIONS.md 6.3).
  - `Ty::Union(Vec<Ty>)` (existing) becomes the **legacy structural union**: it is what every union is until a package gives its
    sets a ceiling, and what the IR boundary lowers `Subset` and `Free` to (positional `UnionN`) until N12 to N14. It is deleted by N17b.
  - `Ty::Tagged` is kept, reshaped in N3: it appears only as an arm payload descriptor inside a `Subset`'s declaration and as the
    one-arm subset's payload view; it is never a free-standing type **of a set that has a ceiling**. Until N4a2 a written set is a legacy `Ty::Union`, and one such as `Good Int | Bad Str` is a legacy union whose arms are `Ty::Tagged`: today's path, sound because nothing changed it (section 10 row, N3 to N4a2; review round 2 n2).
  - **N2a** adds the variants and helpers (`Ty::union_arms`, `Ty::is_union_like`) and moves the readers that mean "any union" to them
    by script, so that a later package that produces `Subset` cannot be missed by a reader matching `Ty::Union(_)` (the fail-open hazard
    of 6b-2, and the borrowed-union gotcha in COMPLETED.md). A grep gate (section 8, N2a) forbids new `Ty::Union(` matches outside the
    helper list.
- **T2. Ceiling lookup is a function of a written set and the writing module's scope**, built once (`union_ceilings`, a new module
  `crates/salvo-core/src/ceiling.rs`), used by the checker, the codemod's scan mode and the listing hook. A set is its arm types and
  tags, claims erased for lookup (Q12 makes claim-only arms illegal in declarations).
- **T3. Nested optionals and `None`.** Until N7a a written `A | B | None` and `Number?` keep lowering to a flat legacy `Ty::Union`
  (the subset's arms plus `None`); N7a makes `T?` the declared `Option<T>`. This keeps N4a2 to N6c from also deciding the `Option`
  questions. **`Key?` with `Key = Json | Str` (round 2 n3, corrected by round 3 m2):** `Option` does not exist before N7a, so `Key?` is `Option<Key>` **from N7a**, not N5a. Before N5a the declaration is a structural alias and `Key?` flattens into the legacy union exactly as today (the arms of `Json` plus `Str` plus `None`), with no `Subset` built from it (section 10 row, N4a1 to N5a). Under N5a `Key` is one arm of its parent but `Key?` **stays that flat legacy union** (T3's rule for every `None` set); N7a makes it `Option<Key>`.
- **T4. The IR gets union tables in N12** (a declaration per named union instance and per free-union member set, with tags, arm order,
  payload types and `?` marks), and the emitters read them. Until N12 the IR lowers `Subset` to the positional union of the ceiling's
  arms in declared order: **a subset erases to its ceiling's runtime union, never to its own arms**, so narrowing and widening within a
  ceiling are free, positions are ceiling positions, and a `when` over a subset gets an `unreachable` branch for the excluded arms.
- **T5. Stamped std keeps std's scope** (NAMED_UNIONS.md 4.2): a written set inside a template resolves in the module that wrote it;
  the stamp copy already carries its origin (`Stamp::scopes`, COMPLETED.md gotcha "A type a stamp puts in its copy is read where it
  was written"); N4a2 builds the lookup on it.
- **T6. Actor message unions.** `Message<E>` (`Symbols.message_arms`, a union in send-member order) becomes a synthesized named union
  in the N12 tables, its tags the send-member names; wire form by tag name (N15a).
- **T7. The `@compilerknown` comptime unions** (`Kind`, `Opaque`, core/comptime.sv:141, :171) keep `Opaque` as one arm of `Kind`: it is
  exactly N5a's "a named union is an arm of another", and `[when field.type.kind]` stays exhaustive.
- **T8. The codemod** is a cargo example of salvo-syntax, `crates/salvo-syntax/examples/nu_codemod.rs` (no workspace member, no
  dependency, no std change), committed in N0b and deleted in N20. It parses with `salvo_syntax`, rewrites by exact spans, and has a
  `verify` mode that compares the ASTs before and after with offsets stripped (the method of the "A syntax sweep driven by the
  parser" gotcha, COMPLETED.md).
- **T9. Subset and legacy union meet by arm type** (review M1; built in N4a1). A `Subset` converts to a legacy `Ty::Union` only by `Rewrap` with an arm-by-**type** map, never by position (the positions of
  `(Int | Long)?` as `Union[Int, Long, None]` and of the ceiling `[Int, Long, Double, Float]` differ); a legacy union converts to a `Subset` only where every arm type is an arm of the subset, or by `::`; mixed joins go through `unify_union_split`.
  Removed with the legacy variant in N17b.
- **T10. Two kinds of transitional path** (section 10): a *delayed refusal or internal path* that keeps no old user spelling, and a *kept old spelling* that the user allowed (U16 (a)) as long as a named later package removes it.

## 5. What Phase 1 built and what survives

Each Phase 1 artefact, with its fate and the package that carries it out. "Kept" means no package touches it except to retarget it.

| Artefact (UNION_TAGS.md package) | Fate | Package |
|---|---|---|
| `Ty::Tagged` (6a-i) | **Reshaped**: arm descriptor and one-arm payload view, never free-standing | N3 |
| `Item::Tag`, `TagDecl`, `Symbols.tags`, `Symbols.tag_structs`, `ModuleScope::tags`, `Meaning::tag`, `KnownKind::Tag`, `tag` keyword (5, 6a-i) | **Removed** (tags are declared inside a union) | N3 (syntax removal, resolve.rs:2162, program.rs:95/:146, known.rs, lang.rs:752, lsp.rs, site.rs, docs.rs), N19 (editor surfaces) |
| `Expr::Tag` application `Good x` (5, 6a-i) | **Kept, retargeted**: resolves the tag through the unions in scope and the expected type; `Ok 3` with nothing expected is an error | N3 |
| `[tag-decl]`, `tag-decl:*` ids | **Removed**, replaced by `[union-decl]` ids | N3 |
| `[tag-application]` ids | **Reshaped** into `[union-tag-apply]` (new label) | N3 |
| `[tag-type]`, `[tag-transparent]`, `Ty::untag`, `Ty::shape` | **Reshaped** into the one-arm subset's unwrap (decision 5): by value and through `Mut`, not inside containers | N3 (rename), N4b (rule), N6a2 (container refusal) |
| `[tag-claims]` (claims inside the payload) and 6b-1 to 6b-3 readers (`is_proj`, `is_ref`, `effect_claims`, `strip_top_proj`, shape matches, borrow checks) | **Kept**, retargeted to the arms of a `Subset` | N3, N5c1, N5c2 |
| `tag-payload:not-yet` (a tag over `Mut`, `proj`, `once`, effect claim, linear payload) and the unbuilt 6b-4 (flow and narrowing readers, dependent claims, `emitted_arm_ty`) | **Re-homed**: the readers are built and the refusal removed | N5c1 (`Mut`), N5c2 (the rest) |
| `tag-payload:nested-optional`, `:nested-optional-generic` (6a-ii) | **Removed** (Q7: `T?` nests) | N7c |
| `tag-payload:nested-conversion` (6a-i) | **Removed** (arm remap by tag handles it) | N6b |
| `tag-test:payload-union` (6a-ii) | **Removed** | N4b |
| `tag-decl:duplicate`, `:taken`, `:clash`, `:params`, `:namespace` | **Reshaped** into union-declaration diagnostics | N2b |
| `[tag-ir]`, `[tag-erasure]` (`erase` keeps the wrapper tag only on an erasure clash) | **Kept as the lowering to positional unions**, then **replaced** by the emitters' own representations | N12 (tables), N13a1, N13a2, N14a (removal), N17b |
| `[tag-unit]` (a payload-less tag is a unit struct at the IR boundary) | **Kept** for payload-less arms (`Timeout`, `?None`'s unit); lowered by the N12 tables afterwards | N12 |
| `Checked::retypes`, IR `Stmt::Retype`, `[ir-retype]`, `retype_of` (3b) | **Kept** (claim re-typing); `::` to a written union type is reshaped | N6b |
| `::` and `::=` syntax, `Expr::Retype`, `RetypeKind::{To, Expected}` (2, 3) | **Kept**; the conversion rules behind `To` and `Expected` change | N6b |
| IR `Rewrap` with the core-computed arm map (1a), `literal::runtime_arm_map`, `read_arm_map` | **Reshaped**: pairs arms by tag across ceilings; within a ceiling no `Rewrap` is made | N6b |
| IR `Collapse`, `[union-collapse]`, `CoerceSite::writes_target` (1b) | **Removed** except the one-arm unwrap (decision 5); the multi-arm collapse is not in the design (section 13, U8) | N6b |
| `[union-arm-entry]` (`:several`, `:split`, `:no-arm`) (1a) | **Kept** as the lifting rule (Q4) | N6a1 |
| `[type-widen]`, `type-widen:explicit` (4a, 4a-ii) | **Reshaped**: explicit across ceilings only; implicit within one; refused under `Mut` (invariance) | N6a1 |
| `type-union:no-whole`, `[union-refusal]`, `[interp-union]`, the interpolation flag (4b to 4e) | **Kept** (permanent) | none |
| `over` and its refusals, `call-over:*` | **Kept**; `over *` also splits a free-union payload through `Err` | N8c |
| `CoerceSite`, `site_of`, `maybe_coerce`, `coerce_repr` | **Kept** (permanent) | none |
| `[qual-arm-infer]`, `infer_provenance_arm` (check.rs:30289) | **Removed**: lifting by most specific arm replaces provenance-arm inference | N16b (last user: `Thrown`, `Other`, `Emitted` still use it, review M11) |
| Test-local tags `Good`, `Bad` in 20 test files | **Rewritten** to unions with tags, or deleted | N3 |
| Listing hooks of UNION_TAGS.md package 0 | already removed | none |

## 6. Code map (verified by grep against `3e4d09f9`; names are the anchors, lines drift)

**Syntax** (`crates/salvo-syntax/src`)
- ast.rs: `Item` :133 (`Item::Tag` :139); `TypeDecl` :424 (fields `generics`, `alias`, `obligations`, `fns`, `refns`), `is_named_union`/`alias_is_union`
  (:~520); `TagDecl` :1198; `Type` :~1760: `Type::Union` :1776, `Type::Spread` :1783, `Type::Literal`, `Type::Nullable` :1796, `Type::QualifiedGroup`;
  `Expr::Tag`; `WhenOrigin` :3148; `ArmHole` :3167; `Sugar::Is`.
- parser.rs: `parse_type_decl_linear` :1704; `parse_generics` :1865, `parse_generics_all` :1926; `parse_tag` :2589; `parse_qualifier` :2605;
  `parse_type` :4145; `parse_union_arm` :4180; `parse_in_tail` :4198; `parse_in_links` :4240; `parse_type_atom` :4685; `parse_type_ref` :5090;
  `parse_pattern` :6667; `parse_is_tail` :7573, `parse_is_head` :7618, `parse_is_tests` :7638, `parse_is_check_refs` :7702;
  `at_tag_application` :9284 (the `Expr::Tag` build at :9271).
- desugar.rs: the `Emitted`/`Finished` shape test :838-849; `Item::Tag` :1734; `lower_picks` :2126. print.rs: `type_text` :168, union printing :2846,
  spread :2875, nullable :2902, `split_in` :307. known.rs: `THROWN_QUALIFIER` :49, `OK_QUALIFIER` :54, `EMITTED_QUALIFIER` :64, `FINISHED_STRUCT` :66,
  `ALL` :186. messages.rs: `tag-*` ids :5582-5672, `type-union:tag-payload-conflict` :5657. visit.rs, visit_mut.rs, node_id.rs, positions.rs
  (:129), roots.rs (:150), doc.rs (`KNOWN_TAGS`): every new AST node needs arms.

**Types and checker** (`crates/salvo-core/src`)
- types.rs: `Ty` :366 (`Ty::Tagged` :419, `Ty::Lit`, `Ty::Union` :428); `spread_marker` :678; `Ty::tagged` :851, `untag` :870, `shape` :883;
  `Ty::union_of` :1090; `Ty::arms` :1125; `value_arms` :1134; `join_links` :1548; `spread_union_quals` :2102; `read_arm_map` :2164;
  `is_subtype` :2349; `nested_group_arm` :2796; `is_erased_qual` :3009. `Ty::Union` is matched at 197 sites in check.rs, 64 in types.rs,
  7 in linear.rs, 7 in ir/build/body/exprs.rs; `Ty::Tagged` at 60 in check.rs, 52 in types.rs, 7 in erased.rs; `Ty::Qualified` at 122 in check.rs.
- check.rs (53,293 lines): `Convert` :532, `Retyping` :543, `CoerceSite` :554, `ConvertStep` :615, `Checked` :1440 (`retypes` :1473),
  `join_narrowed` :2441, `join_types_on_paths` :2577, `check_try` :24400, `core_qualifier` :24477, `lower_type` :26886, `lower_type_subst` :26913
  (Union :26966, Nullable :26972, Spread :26978), `lower_base_ref_inner` :28290 (alias expansion ~:28551), `mk_union` :28671, `join_union` :28684,
  `infer_provenance_arm` :30289, `check_qualifier_decl` :31042, `retype_of` :32324, `check_tag_application` :32421, `check_retype_expr` :32449,
  `emitted_arm_ty` :50759, `is_info` :39305, `arm_matches` :39748, `union_test_for` :39816, `check_when` :40033, `check_when_body` :40185,
  `maybe_coerce` :40813, `coerce_repr` :40962, `unify_union_arms` :42212, `unify_union_split` :42304, `strip_proj_union` :52374, `pick_last_arm` :52386.
  Iterator protocol readers: `emitted_arm_ty` callers :36768, :36857, :36922, :37098, :37199, :37221; `PassDriver { emitted_arm, .. }` :36822, :37245.
- over.rs (`crates/salvo-core/src/check/over.rs`): `check_over` :76, `over_position` :534. `crates/salvo-core/src/unique_shape.rs`: `home` :253, `union_home` :371, `union_arms` :384,
  `union_refusal` :575. literal.rs: `arm_lit` :49, `layout` :76, `mentions_lit` :122, `collapse_ty` :138, `runtime_arm` :251, `runtime_groups` :262,
  `runtime_arm_map` :284, `runtime_size` :310. comptime.rs: `arm_identity` :2543, `arm_type_hash` :6593, union kind tests :2032, :2336, :2776.
  wire.rs: `wire_blocker_at` :97, `approx_ty` :269, `protocol_canonical` :337, `canonical_ty` :369. resolve.rs: `ModuleScope::tags` :134, :2162.
  program.rs: `Symbols` :73 (`tags` :95, `type_aliases`, `message_arms`), `tag_struct` :146. abi.rs :162.
- ir/nodes.rs: `Stmt::Retype` :602, `MakeUnion` :772, `ArmTest` :951. ir/build/erased.rs: `approx_keyed` :65, `erase` :131. ir/build/body/exprs.rs:
  `arm_switch` :1061, the iterator step type :3461-3494, `arm_test` :3929.

**Backends**
- Rust (`crates/salvo-backend-rust/src`): emit.rs `generate_unions_file` :231, `union_lent_impls` :335; ir_emit/body.rs (178 fns, 55 mention unions): `is_mut_borrow_union`
  :1004, `Collapse` :3519, `convert_union` :3980, `convert_union_by` :3989, `rewrap` :4092, `test_code` :4343, `union_read` :4429, `borrowable_union` :4449,
  `own_borrowed_union` :4573, `narrow` :4582, `lend_union_by_value` :6098, `lend_union` :6174, `into_union` :7331; ir_emit/mod.rs `kept_union` :755; mixed.rs (all
  of it: `mixed_arms` :32, `mixed_params` :105, `mixed_union_refused` :219); lent.rs, slots.rs, generic_proj.rs, decls.rs (:94 `Ty::Tagged`), views.rs, paths.rs,
  rooted.rs, bundle.rs, actors.rs, send.rs. Runtime: crates/salvo-backend-rust/runtime/{lent.rs, wire.rs, seq.rs}.
- Kotlin (`crates/salvo-backend-kotlin/src`): emit.rs `generate_unions_file` :128; ir_emit/mod.rs `union_arm` :638, `Rewrap` :1598, `Collapse` :1604, `rewrap` :2626,
  `test_code` :2818; boundary.rs, skeletons.rs, actors.rs. Runtime: crates/salvo-backend-kotlin/runtime/{wire.kt, compare.kt, scheduler.kt, hoststreams.kt}.
- Hand-written hosts that hard-code positional unions: lib/platform/std/fs/host.{rs,kt}, net.{rs,kt}, runtime.{rs,kt}, core/{list,deque,map,sorted,set,bytes}.{rs,kt}
  (raw `T?`), runtime/streams.{rs,kt}; generated (never edit): lib/platform/**/*.sv.{rs,kt}, `lib/platform/salvo/unions/Union{2..7}{,Codec}.sv.kt` and `lib/platform/salvo/unions.sv.rs`.
- modules/aws: codegen/src/main/java/salvo/codegen/Generator.java (:618 `is Err` snippet, :644 `Ok X | Err Checked<..>`, :751/:763/:805 literal unions with
  `Other Str`, :791 `unionType`, :867 `Ok None | Err Checked<StreamError>`), outputs modules/aws/salvo/aws/{ddb,s3,sqs}.sv, check script modules/aws/check.sh.

**std** (`lib/std`): core/basic.sv:67 `Number`; core/comptime.sv:141 `Opaque`, :171 `Kind`; core/result.sv (284 lines: `Ok`, `Err`, `Errs`, `both`, `map2`, `errs`);
core/iterator.sv (183; `Emitted`, `Finished`, `Next`, `Iter`); core/other.sv (`Other`); core/union.sv:45, :66 (`eq`, `hash` over `T?`); core/auto.sv:159-182 (the stamped
eq/hash/cmp/to_str templates); throw.sv:57 `effect Throw<M>`, :73 `Thrown`; stream.sv:118 `StreamError`, :210 `Received`; runtime.sv:648 `Work`, :714 `WaitStep`, :787 and
:1239 (the two ambiguous `RunActor | RunTask | None`); test/random.test.sv:21 `Node = Leaf | Pair | None`; args.sv:253 `ArgError`.

**Tests and docs**: check data crates/salvo-core/tests/check/<area> (areas listed in check_data.rs), run data crates/salvo-cli/tests/run/<area>,
emit data crates/salvo-backend-{rust,kotlin}/tests/emit/<area>, print pairs crates/salvo-core/tests/print/, parser corpus crates/salvo-syntax/tests/corpus,
inline Rust sources in 33 test files (survey 1.3), examples/*, docs/language/*.md, LANGUAGE_SPEC.md, BACKEND_SPEC.{kotlin,rust}.md, README.md, wiki/ (generated).

## 7. Traceability: every decision to the package that builds it

"B1" to "B7" are the user's first seven batches in NAMED_UNIONS.md section 2; the eighth to tenth (R1 to R5) are in section 13.2 and are not repeated here. "Already built" means Phase 1 built it and the package named
only retargets it. "Doc" means a documentation-only obligation, carried by the package named, in the same commit (no package is documentation-only).

### 7.1 The user's decisions (section 2)

| Decision | Package |
|---|---|
| Direction: nominal unions with structural specialisation; ceiling per union; an enum per named union; a generic binds one type, except a row | N2a to N6c (types), N12 to N14 (representation) |
| No Koka-style open unions | design only (no package) |
| B1.1 an import can make a set ambiguous; the user annotates | N4a2 |
| B1.2 a set no named union holds is an error | N4a2 |
| B1.3 `T?` is a built-in option; `?` marks removable arms; `Option<T> = T \| ?None` shape, same for `Result` | N7a, N7b, N9a |
| B1.4 an arm whose type is a type variable must be tagged | N5b |
| B1.5 a narrowed one-arm subset passes where its payload is wanted | N4b (unwrap), N6a2 (container refusal) |
| B1.6 a value lifts into the one arm that fits; several: write the tag | N6a1 (rule built in Phase 1 package 1a, `[union-arm-entry]`) |
| B1 free unions: members are named types; a member union stays one member; identity is the set; no functions or operators; every call is `over`; `when` is exhaustive; widening rebuilds | N8a (members, identity), N8b (rebuild), N8c (`over`, `when`, no functions) |
| B1 `Int` in a free union only by wrapping it in a union or struct | N8a (the refusal and its page) |
| B1 `x is UnexpectedEnd` on `ParseError \| HttpError` when unambiguous | N8c |
| B2 Q1 (with Q2 and Q13): tags are global names when unambiguous, `Result.Ok`, `Number.Int \| Long`, qualifying one arm names the ceiling, no `in` spelling | N1 (syntax), N2b (scope), N4a2 (set resolution) |
| B2 Q4 lifting picks the most specific arm | N6a1 (built: package 1a) |
| B2 Q5 a named union is one arm of another, tags reachable; `::` remaps unambiguous cases across ceilings | N5a (arm), N6b (`::`) |
| B2 Q6 a subset widens implicitly by value and read-only; invariant under `Mut` | N6a1 |
| B2 Q10 free unions only as a row argument | N8a |
| B2 Q11 the `...T` span spread retires; code rewraps between ceilings | N6c |
| B2 errors: `try` works with `Result` so users can return or throw | N10b |
| B3 Q21 thrown types that form no free union are an error | N10b |
| B3 Q3 a lone type never names a ceiling; a set of tagged arms finds its ceiling | N4a2 (a tagged set of a generic union infers its arguments: permanent) |
| B3 Q7 `T?` nests; `flat` | N7a, N7c |
| B4 Q12 arms differing only by a claim need tags | N5b |
| B4 Q8 a generic binds the narrowed subset | N6c |
| B4 Q9 a row is zero or more types | N8a |
| B4 Q22 `try` gives a `Result`; `Thrown` retires | N10b |
| B4 Q14 `?Err E` spelling | N1 (parse), N7b (meaning) |
| B4 Q17 propagation is `?: return _` with the arm-widening rule | N8b |
| B4 Q18 `...E \| Timeout` adds to a row; bound on `...E` | N8c (the implicit members requirement, U1) |
| B4 Q15 a literal union is a subset of its base; `Other` is a tag | N11a, N11b |
| B4 Q16 no functions on a free union, never stored as a value; `over` | N8a, N8c |
| B4 Q19 the Kotlin `Option` encoding | N14b (Kotlin), N13c (Rust nested `Option`) |
| B4 Q20 every arm is its own class (nested classes) | N14a |
| B5 Q24 free-union payloads passed straight on are widening sites | N8b |
| B5 Q23 (a) a named literal union names a subset; (b) `Method."GET"` | N1 (syntax), N11a |
| B5 Q19 the encoding of 9.1 | N14b |
| B6 Q25 `Other` is a tag; a written literal must be listed; a `Str` is classified at the lift; `other(…)` and the std qualifier retire | N11b |
| B7 Q26 `Result<T, NonEmpty List<E>>`; `Errs` retires | N9a, N9b |
| B7 Q27 `next` returns `T?`; `Emitted` and `Finished` retire; `for` and `iter fn` read an `Option` | N16a, N16b |
| B7 Q28 `type Read<T, ...E> = Ok T \| ?End \| ?Err ...E` | N9b (`std.stream`, U3) |
| B7 Q29 arms told apart by a projection or a dependent claim need tags; unions generic over a root | N5c2 |
| B10 R5 (tenth batch): the tag is the outermost named type constructor; tuple, function-type and projection arms and colliding constructors must be tagged; an alias is transparent, `Int?` is tagged `Option` (consequences) | N0b, N0c (`declare`), N2b (derivation), N4a2 (hand tags), N5c2 (projections), N13a1, N14a (variant and class names) |

### 7.2 The agent's rules the user accepted (sections 4 to 9)

| Rule | Package |
|---|---|
| 4.1 tags declared only in a union; auto-tagged arms; arms are disjoint after erasing claims; any number of `?` arms; unit arms | N2b, N5b |
| 4.2 tag scope; qualification; the ceiling's own name is all its arms; a set resolves in the writer's module; `is` takes a set; bare `Ok 3` needs a type; namespace sharing a type's name (`AttributeValue`); last segment is the tag; the leading dot `.Ok 3`; lookup (Q3) | N1, N2b, N3, N4a2, N4b |
| 4.3 `x is Int` narrows to `Number.Int`; a `when` over a subset lists only its arms and the backends add an unreachable branch; the subset is checked where a value enters from outside | N4b (checker, IR), N15a (decode and host results) |
| 4.3 one-arm subset unwrap by value and through `Mut`; refused inside containers | N4b (unwrap), N6a2 (container refusal) |
| 4.3 a named union as an arm of another; `Option` reaches through `Some` | N5a; N7a |
| 4.4 lifting; widening within a ceiling; variance per type parameter (covariant read, invariant under any `Mut` on the path, contravariant in fn parameters) | N6a1 (lifting, widening), N6a2 (variance) |
| 4.4 `::` across ceilings: arm remap by tag, ownership rules, implicit where Phase 1 made it so | N6b |
| 4.5 joins over a ceiling; `None` joins as an arm of `Option` | N6a1 (ceilings), N7a (`None`) |
| 4.6 `T?` is `Option<T>`; `?` arms replace "the last arm"; `_` is the subset of the marked arms; `Number?` is `Option<Number>`; `Ok Int \| Err Str \| None` becomes `Result<Int, Str>?` | N7a, N7b |
| 4.7 literal unions: base value at run time, written literal needs no lookup, named literal union is a subset, qualified literal, `Other`, functions in the body (no `eq`/`hash`/`cmp`), flatten inside another union, mixed bases, never a free-union member | N11a, N11b |
| 4.8 recursion: found by the checker, boxed on Rust, nothing on Kotlin, never in a free union | N2b (checker), N13c (Rust) |
| 4.9 functions and operators on the whole named union; two unions with the same arms are different types; `eq`, `hash`, `cmp`, `to_str` stamped once per named union, a subset uses its ceiling's | N5a (identity, `unique_shape.rs`, `auto.sv` stamps) |
| 5 generics bind the subset; the rule when uses of `T` disagree; `T` opaque; overload ranking: subset over ceiling | N6c |
| 6.1 members' rules, disjointness, one-member free union is the member, lifting into a free union, never a nameable value, `r is Err` stays a `Result`, `over *` through `Err`, payload passed straight on | N8a, N8b, N8c |
| 6.2 no functions or operators on a free union; `eq`/`hash`/`to_str` templates stamped per `Result` instance with `over *` | N8c |
| 6.3 identity is the member set; canonical order sorted by qualified name; Rust enum per set in one shared module; Kotlin the member's own object | N8a (identity), N13c (Rust), N14b (Kotlin) |
| 6.4 widening rebuilds; `::` at a call; refused behind `Mut`, a borrow, a container; widening an arm between instances | N8b |
| 6.5 reaching a member's tags; ambiguity when two members share one; `when` covers a member when all its tags are | N8c |
| 6.6 row-generic functions pass the arm on; `over`, `when` and member tests on a row variable are refused inside | N8c |
| 7 `Throw<...M>`; covering rule; one `Throw` per list; propagated throw is a rebuild site; `try` collects into a free union; linear rule unchanged; `throw`'s row parameter | N10a, N10b |
| 8 a claim on a union value applies to the whole value; claims inside an arm stay in the payload; `Mut P \| Mut Q` becomes `Mut` on a union; on Rust a borrowed union is `&Shape` | N5c1, N5c2 (checker), N13a1, N13a2, N13b (Rust) |
| 9 representation table: Rust enum per named union and instantiation, Kotlin sealed interface with nested classes, subsets use the ceiling, free union per member set / the member's own object, literal unions stay base values | N12, N13a1 to N14b |
| 9 wire: by tag name; a free union by member qualified name; subsets checked at decode and host results; UNION_REPR.md's questions replaced | N15a |
| 9.1 `SomeBox` encoding, emitter rules (concrete `X?` unchanged, `Any?` plus `some`/`unsome` for variables and nested), host `T?` stays, nested or variable optional refused in a host signature, wire form of `Some None` | N14b, N15a (form: U4) |
| 10 changed items (each line) | N1 to N17b; section 5 has the Phase 1 half; the list of retired items has its packages in section 10 (transitional list) |
| 10 `Ok`/`Err` become `Result`'s tags; every anonymous union gets a named union; docs, formatter, LSP, grammar follow | N9a to N9d; N0c, N4a2, N17a; each package for its pages, N19 |
| 10 `std.core.other` replaced by the `Other` tag | N11b |
| 10 tags shared by several unions resolve by the expected type | N2b, N3 |
| 12 the survey | done (`notes/NU-survey.md`); counts size every package below |

## 8. Work packages

**Every package** (standing rules, restated in `notes/NU-standing-rules.md`): the agent keeps `notes/NU-<package>.md`, runs
`tools/timelog.sh start <area> <detail>` per activity and reports `tools/timelog.sh report`, stages explicit paths only, never pushes,
commits only green states, empties `tmp/` after its commit (and checks the `.rcgu.o` count), and does not edit this document.
**Green** means: `cargo build` warning-free, a warm `cargo nextest run --no-fail-fast` timed (a fresh run only when `salvo-testkit` or
a stamp key changes; not both), `bash modules/aws/check.sh` when the checker or an emitter changed, and the documentation gates of
section 3 item 10. **Every package lands its own documents in the same commit** (AGENTS.md "Keep the documents up to date"): its
LANGUAGE_SPEC.md rules with their diagnostic ids (`every_diagnostic_id_names_a_defined_rule`), `docs/language` text and `salvo docs` in
`lib/`, BACKEND_SPEC changes, its COMPLETED.md decision-log entry and test counts, and the removal of what it finished from ROADMAP.md. **No package is documentation-only** (review M7; AGENTS.md: documentation is not committed on its own): a package edits the `docs/language` pages, the examples and docs fences that its flip would otherwise break, and the old labels its new labels replace (`grep -rn '\[old-label\]'` finds nothing afterwards); `docs/language/Unions.md` is restructured in N4a2 and extended by each later package; `README.md` is rewritten in N20 (its snippets are not compiled).
Each package is one sub-agent run of 25 to 75 minutes, with at most about 250 hand-edited sites per sweep.
**"Byte-identical" means identical generated text except `file:line:col` strings**, checked three ways: the stamps of the run data
and examples all hit (a stamp miss means the generated code changed), `git status` shows no changed generated tree (`lib/platform`,
`examples/*/{rust,kotlin}`, `modules/aws/examples`), and the golden/insta snapshots are unchanged. **Sweeps are done by the codemod
(N0b), never by hand, wherever the rewrite is mechanical;** its `verify` mode runs before the diff is read, and what it cannot rewrite
goes to the agent's list for a decision by hand or by the user. **Sizes:** S is one run under about 250 hand-edited sites, M is one
long run, L is two runs (a first commit of a green slice, then the rest). **New rule labels** are marked (new) the first time; the
labels this plan introduces are `[union-decl]`, `[union-tag-scope]`, `[union-tag-apply]`, `[union-ceiling]`, `[union-subset]`,
`[union-nominal]`, `[union-lift]`, `[union-join]`, `[union-variance]`, `[union-convert]`, `[union-generic]`, `[option-arms]`,
`[arm-marked]`, `[union-row]`, `[free-union]`, `[free-widen]`, `[throw-row]`, `[result-bridge]` (transitional, N9a to N10b; owns the `result-bridge:*` ids), `[literal-subset]`, `[literal-other]`, `[union-wire]`,
`[rs-union-enum]` (Rust backend spec only), `[kt-union-class]` and `[kt-option-box]` (Kotlin backend spec only).

A package whose entry gate fails stops and writes notes.

### Stage A. Foundations (no behaviour change)

#### N0a: baseline pins and the listing hooks (S)
- *Entry:* section 2 preconditions.
- *Changes:* a new check-data area `crates/salvo-core/tests/check/named_unions/` (plus `area!(named_unions);` in check_data.rs) with `pins_today.sv`,
  and `crates/salvo-cli/tests/run/unions/pins_today.sv`, pinning **today's** outcome where the design changes it: (a) `Int | Long` resolved
  beside std's `Number`; (b) a written `RunActor | RunTask | None` beside two std unions; (c) `Json | Str` flattened (the arm count of `when`);
  (d) `Int??` flattening and a generic `T?` bound to `U?`; (e) `Throw<Str | Int>`, the type of a `try`, `Thrown`; (f) `"A" | "B" | Other Str`
  as one `Str` at run time, `c("C")` refused, `other(s)`; (g) the wire byte of a union in an actor message (`wire_tests.rs`) and of a named
  union in a host-visible position; (h) `for` over an `Emitted T | Finished` iterator; (i) `Ok Int | Err Str` as a written set; (i2) a literal union in an actor message and in a host result (today's unchecked decode, which the `union-wire` refusal must not touch, M3).
  An env-gated **listing hook** `SALVO_NU_LIST=<file>` in `lower_type_subst` (check.rs:26913, the `Union` arm :26966 and the `Nullable`
  arm :26972) and `is_info` (check.rs:39305) that writes one line per written union site: file, line, kind (the survey's kinds: `T?`,
  `X | None`, `N?`, tagged, literal, anonymous, spread, `is` set), the arm set, and the **ceiling candidates** computed ad hoc from
  `symbols.type_aliases` (none, unique, several), and one line per use of `Ok`, `Err`, `Errs`, `Thrown`, `Emitted`, `Finished`, `End`,
  `Other`, `try`, `Throw<`. **The hook also records** (reviews M8, M10, N16): (j) every user declaration named `Result`, `Option`, `Some`, `Ok`, `Err`, `None`, `End` or `Timeout` (`notes/NU-0-shadow.txt`, U17); (k) every instantiation of a `T?` at a `T` that is itself optional, or a type variable instantiated optional, at the stamp site (`notes/NU-0-nested.txt`, N7a's entry number); (l) every direct use of a std iterator's `next()` result in test data (`notes/NU-0-next.txt`, N16a); (m) **every written set in a wire or host position** (an actor message type, a `remote` field, a platform fn parameter or result), with whether it is a literal subset, a strict subset of its program's maximal set, or the maximal set itself (`notes/NU-0-wire.txt`, review round 2 M3: N4a2's entry number of existing tests to rewrite); (n) **every claim use of the provenance qualifiers (round 3 M2)**: `-Ok`, `-Err`, `+Ok`, `+Err`, a written lone `Ok T`/`Err E` annotation, `is Thrown`, `thrown(` and a `Thrown` annotation, each classified by its subject: *Result-bound* (the subject's set resolves to `Result` once N9a lands), *legacy shape* (`Ok | Err | third arm`, `Ok | Err | Thrown`, `Errs`, `Ok T | Thrown M`) or *general qualifier* (`Ok` used as an example qualifier: `corpus/qualifiers.sv`, `emit/qualifiers`, `print/retype_forms`, `check/qualifiers`, docs) (`notes/NU-0-claimuse.txt`; N9c, N9d and N10b take their entry numbers from it; round 3 measured the counts in section 10's notes row: 47 `-Ok`/`-Err` lines in .sv, 188 `: Ok <Type>`, 55 `is Thrown`, 83 `Thrown`); and the `scan --kind overlap` count of N0b is cross-checked against it. It is the future `union_ceilings` function's contract written down (T2); it changes nothing when off.
- *Grep checks:* `SALVO_NU_LIST` appears in exactly the two hook sites and the test helper.
- *Acceptance:* the new pins pass at HEAD with their pinned expectation; `notes/NU-0-sites.txt` (sorted) over std, `modules/`, tests and
  examples agrees with `notes/NU-survey.md` section 1 row counts within 3% per row (differences explained in the notes: the survey ran
  a scratch parser, the hook runs the checker); `notes/NU-0-ceilings.txt` lists every written set with unique, several or no candidate
  and its program, which N0c reads.
- *Exit:* green; generated code byte-identical (the hook is off by default); warm timing and `.rcgu.o` count recorded.

#### N0b: the codemod tool (M)
- *Entry:* N0a.
- *Changes:* `crates/salvo-syntax/examples/nu_codemod.rs` (T8), with its own unit tests (`cargo test -p salvo-syntax --example nu_codemod`).
  File readers for: data files with `//--- name` and `// FILE:` program splits and `//=`/`//~` lines kept verbatim; print pairs
  (`.in.sv`/`.out.sv`); docs fences; string literals in Rust test files (survey 1.3 method). Commands:
  - `scan` (the survey's table as JSON, so N0a's counts and the codemod's agree), with `scan --kind overlap`: the programs that write a
    set that is a strict subset of another set written in the same program (the reviewer's rough scan found 58 of 421 check and run programs).
  - `declare` (review B4). **The rule declares only the maximal sets of a program**: a written set is skipped, and resolves to the union
    declared for its superset, when (a) it is a strict subset of another set written in the same program; (b) its arms are held by a union
    that std, `modules/` or the program's own files already declare (std's exports are read syntactically from the parsed `lib/std`, so
    `Int | Long`, `Int | Double`, `Long | Float` and every other subset of `Number`, and the arm sets of `Work`, `WaitStep`,
    `Kind`, `Opaque` and the other std unions, count as held (`Json` is not one: `lib/std` declares no `Json`, each test program declares its own); the uniqueness check includes std, not only the program); (c) the program already declares a union
    with the same arms. A set that is a strict subset of **two different** maximal sets of one program is reported as
    `ambiguous-by-construction` and left to hand review in N4a2. The declaration is appended **at the end of the program**, so no line moves and
    `//= trap … main:L:C` and `//~` lines stay valid; names come from the arms (`IntOrStr`, `AnyIntStrBool`), unique against every name in the
    program's files and std's exports. Sets with provenance arms (`Ok`, `Err`, `Errs`, `Thrown`, `Emitted`, `Other`), **`Mut` arms (`Mut A | Mut B`, 117 sites: reported for N5c1)**, `None` arms (N7a runs
    `declare` on the `None`-stripped set), named-union arms (N5a), spreads, claim-only arms, type-variable arms, projection arms and
    literal-only sets are **skipped and reported** for the package that owns them. **Arms with no plain type name (R5, settled by the user, tenth batch; section 13.2):** an auto-tagged arm's tag is the name of its outermost named type constructor (`List<Int>` is `List`, `Box<Int>` is `Box`, `Array<Int>` is `Array`), so `declare` writes a set of such arms as it is. Two consequences of the rule, not new questions: **an alias is transparent**, so an arm that is an alias of a function or tuple type (`type Callback = () -> Int`) is a function or tuple arm, and an alias of a named constructor (`type Names = List<Str>`) takes that constructor's name (`List`) (`declare` resolves aliases syntactically through the parsed `type` items, std's included); **an optional arm `Int?` is `Option<Int>`**, so its tag is `Option`. A set with an arm that has **no** named constructor (a tuple, a function type or an alias of one, a projection) or with **two arms whose constructors collide** (`List<Int> | List<Str>`; `Int? | Str?`, both `Option`) is **skipped and reported** under the kind `r5-untaggable`, for hand-written tagged declarations in N4a2 (`type U = Int | Str | Items List<Int>`; projection arms are N5c2).
  - `overlap-review`: writes `notes/NU-0b-overlap.txt`, the programs where a widening `A | B` to `A | B | C` stops being a structural widening and becomes a
    widening inside one ceiling, so that **the test's subject changes** (implicit instead of `::`, N6a1). Those programs are hand-reviewed in N6a1 (listed
    there), not rewritten by the tool.
  - `rewrite` subcommands used later (`result`: `Ok T | Err E` to `Result<T, E>`; `iter`: `Emitted T | Finished` to `T?` with `emitted(x)` to `x` and
    `finished()` to `None`, **refusing a site whose element type is `None` or an optional (`emitted(None)` would become the outer `None`, the end; reported for hand review, round 4 m8; grep finds none in `.sv` data, only the doc comment at `iterator.sv:69`)**; `throw`; `literal`; `tags`: Phase 1 `tag` declarations to union declarations), each with `--dry-run` and a count per kind;
  - `verify` (parse before and after, strip offsets, assert that every difference is of the kind the command makes).
- *Grep checks:* `crates/salvo-syntax/Cargo.toml` and the workspace manifest are unchanged; no dependency added.
- *Acceptance:* `cargo test -p salvo-syntax --example nu_codemod` green, including a test that `declare` skips the Number-holding sets (`Int | Long`,
  `Int | Double`, `Long | Float`) and a test that two nested sets (`A | B`, `A | B | C`) produce one declaration; `nu_codemod scan` reproduces the
  survey's row totals within 3% (`notes/NU-0b-scan.txt`); `scan --kind overlap` reports the number of overlapping-set programs (within 25% of 58);
  `nu_codemod declare --dry-run` over check, run, emit, print and corpus reports its declaration count, **at most the survey's 565 over 154 arm sets**
  (the maximal rule lowers it by the overlapping programs; the number is recorded in section 11), **and** applying it to a copy under `tmp/` leaves
  `verify` clean and every touched program type-checking with `target/debug/salvo analyze` (the sample is every program of five check files and five
  run files chosen by the agent, listed in the notes).
- *Exit:* green (nothing but an example file and its tests changed); the dry-run report committed to notes.

#### N0c: declare ahead, std and all test data (L, four green slices)
- *Entry:* N0b. **The numbers are re-baselined first (round 2, minor):** this package copies N0b's measured counts (maximal-set declarations, overlapping programs, per-area totals, the `r5-untaggable` list) over the survey's estimates in the lines below, and the 25% stop rule is taken against **N0b's** numbers, not the plan's. One codemod pass, one stamp-hit gate, four commits (a slice is committed only green).
- *Changes:* `nu_codemod declare` (the maximal-set rule of N0b), in four slices, **the std slice first (review round 2 B1)**:
  0. **std's anonymous sets** (the survey says six; the list below names five distinct sets, one of them at two sites, and the agent re-greps `lib/std` for any set beyond it before declaring; N17a retargets them: `Sent | Dead | Full | Remote` at runtime.sv:726 and :879; `RunActor | RunTask | Retire` (the `None`-stripped set of runtime.sv:747 and :1000); net.sv:758 `PeerHello | PeerGone | PeerIntro`; and the claim-stripped `InEntry | Busy | Unknown` and `OutEntry | Busy | Unknown` of runtime/streams.sv:187, :188, :226, :240) are **declared ahead as plain unions, not exported** (a user's `import std` never sees them; they live in the module that writes the set), each checked first against the std unions that already hold its arms (`Work`, `WaitStep`: a held set is reported, not declared). Without them N4a2's `union-set:none` would fail every program that embeds std. Acceptance: `lib/platform` unchanged (byte-identical), std tests and `salvo analyze` in `lib/` report nothing new; N17a then only retargets and exports.
  1. `crates/salvo-core/tests/check/**` (about 220 declarations in 156 files before the maximal rule; the slice estimates of this package sum to about 610 against the survey's 565 cap, so **N0b's measured count governs** and the estimates are re-baselined, as the entry says). The declarations are plain (`type IntOrStr = Int | Str`,
     no obligations), appended at each program's end. The sets the tool skipped are listed in `notes/NU-0c-skipped.txt` with the package that owns each
     (`Mut` arms (reported, not declared: declaring the claim-stripped set would let N4a2 resolve it and drop the `Mut`, round 2 B1) N5c1, `r5-untaggable` N4a2 (hand-written tagged declarations; projection arms N5c2), claim-only arms N5b/N5c1, type-variable arms N5b/N6c, projection and dependent arms N5c2, provenance arms N9c/N9d, N10b, N11b, N16b, named-union arms N5a, `None` arms N7a,
     literal-only N11a, `ambiguous-by-construction` N4a2).
  2. `crates/salvo-cli/tests/run/**` (about 212) and `crates/salvo-backend-{rust,kotlin}/tests/emit/**` (about 60; both backends' near-duplicate files get the same names).
  3. `crates/salvo-core/tests/print/**` (about 41; in a pair the declaration is appended to the `.in.sv` and the `.out.sv` alike, in the formatter's own spelling),
     `crates/salvo-syntax/tests/corpus/*.sv` (7; snapshots regenerated with `INSTA_UPDATE=always`, every diff reviewed), the inline Salvo strings of the 33 Rust test files
     (about 70 sets), and `examples/**` (2 sets; the generated output must not change). docs fences are **not** touched here: a docs fence is rewritten with its page by the package that
     flips it (N4a2 for written sets), std in N17a, `demo/` never.
- *Why it is safe* (verified on a scratch program with `target/debug/salvo`, 2026-12): a declared-but-unused named union with no obligation changes neither the
  checker's output nor the generated Kotlin or Rust (identical trees). COMPLETED.md's gotcha "`Int | Str` may be a named union" applies to unions *with obligations*
  (`: Hashed<self> by auto`): the codemod never adds one and skips a program that already declares a union with the same arms.
- *Grep checks:* each slice's `git diff --stat` touches only files of its area; no line other than appended declarations differs (`git diff -U0 | grep '^-' | grep -v '^---'` is empty).
- *Acceptance:* warm nextest unchanged (921/921) after each slice; no new diagnostic anywhere (an unused-type warning would show as a failed annotation); **every run-data and example
  stamp hits** (a stamp miss is a failure of the package); after slice 3, `notes/NU-0-ceilings.txt` is regenerated and the count of written sets with *several* candidates is the survey's
  known ambiguous sites plus the `ambiguous-by-construction` list, nothing else (the number N4a2 must bring to 0).
- *Exit:* green; byte-identical.

### Stage B. Syntax (additive)

#### N1: syntax for named-union declarations, rows, qualified literals and tag forms (M)
- *Entry:* N0c. Touches salvo-syntax only, plus refusals in the checker.
- *Changes:* (1) `Type::Marked { inner, span }` for a `?`-prefixed arm (legal only as an arm of a type declaration's union; the parser
  refuses it elsewhere with a new id `union-decl:marked-outside`); (2) a row parameter in a generics list (`type Result<T, ...E>`,
  `effect Throw<...M>`, `fn f<T, ...E>`): `TypeDecl.row`, `EffectDecl.row`, `FnDecl.row: Option<Ident>` (no bound yet, U1); (3) `...E` as
  a type argument (`Result<U, ...E>`) and as an arm of an arm list (`...E | Timeout`) through the existing `Type::Spread`, whose meaning
  the checker changes in N8a; (4) zero type arguments for a row (`Result<Int>`) and an empty `Throw<>` parse; (5) a qualified literal
  `Method."GET"` as a type and as an expression (`Type::QualifiedLiteral`, `Expr::QualifiedLiteral`); (6) the leading dot before a tag
  application (`.Ok 3`) through `at_tag_application`; (7) the printer (print.rs:2846-2906), `visit.rs`, `visit_mut.rs`, `node_id.rs`,
  `positions.rs`, `roots.rs`, `doc.rs` arms for every new node; the formatter round-trips each form. The checker refuses each new form
  with a transitional id (`union-decl:not-yet`, `union-row:not-yet`, `literal-qualified:not-yet`, `tag-leading-dot:not-yet`).
  The standalone `tag` item stays until N3. `is A | B` already parses and is unchanged.
- *Grep checks:* every `match` over `ast::Type` in salvo-syntax and salvo-core names `Type::Marked` and `Type::QualifiedLiteral` (the
  compiler's exhaustiveness check, no wildcard added); `grep -rn 'not-yet' crates/salvo-core/src/check.rs` lists exactly the four new ids.
- *Acceptance:* `crates/salvo-syntax/tests/parser_tests.rs`: `named_union_marked_arms`, `named_union_row_params`, `named_union_row_args`,
  `qualified_literal_type_and_value`, `leading_dot_tag_application`, `marked_arm_outside_declaration_refused`; corpus
  `crates/salvo-syntax/tests/corpus/union_declarations.sv` (new) with its snapshots; fmt pairs
  `crates/salvo-core/tests/print/canonical/union_declarations.in.sv`/`.out.sv` and a round-trip of each form; check data
  `crates/salvo-core/tests/check/named_unions/not_yet.sv` (the four refusal ids).
- *Exit:* green; **every existing snapshot and every generated tree byte-identical** (no existing program uses the new forms).

### Stage C. Types and the checker (the semantic flips, each with its sweep)

#### N2a: `Ty::Subset`, `Ty::Free`, the readers' helpers and the gates that test them (M)
- *Entry:* N1. Touches salvo-core only.
- *Changes:* T1: the two variants and `Ceiling`/`UnionInfo`/`ArmSet` in types.rs; `Ty::union_arms`, `Ty::is_union_like`, `Ty::arm_tag`;
  `Display`, `Eq`/`Hash`, `substitute`/`walk`/`collect_binders` arms (types.rs:511-852 pattern of `Ty::Tagged`); `erase`
  (erased.rs:131) lowers both to a legacy `Ty::Union` of the ceiling's arms in declared order; **every reader that matches `Ty::Union(_)` to mean "a union"
  moves to the helpers by script** (check.rs 197 sites, types.rs 64, linear.rs 7, exprs.rs 7, others; a site that means the legacy variant specifically, such as
  `union_of`'s own flattening, is kept and listed in `crates/salvo-core/tests/ty_union_allow.txt` with its reason). Nothing produces a `Subset` or `Free` in a normal build yet.
  **The debug switch (review M5).** Because nothing produces a `Subset`, the byte-identical gate cannot test the rewritten readers. A debug-only environment switch
  `SALVO_NU_SUBSET_ALL=1` (compiled under `debug_assertions`, off by default) makes the checker lower every **declared** named-union alias (`Number`, `Json`, a test program's
  own `type X = A | B`) as its whole-ceiling `Subset` and `erase` it back. The agent runs the check data and the run data once with it on, records the count of programs whose
  diagnostics or output differ from a normal run in `notes/NU-2a-switch.txt`, and fixes the readers it exposes; **the count is reported, not a gate** (N4a1 makes the same
  change permanent, and its byte-identical gate then holds). The switch is removed in N4a1.
- *Grep checks (a committed test, not a notes script):* `crates/salvo-core/tests/ty_union_gate.rs` reads the sources of salvo-core and the backends, strips comments and
  string literals, and fails if a `Ty::Union(` match appears outside the entries of `ty_union_allow.txt` (file, function, reason). The gate counts **code only**, so doc comments that
  mention `Ty::Union(` do not count. It runs in every package; the allow-list shrinks as packages remove their last user and the test is deleted in N17b with the variant.
- *Acceptance:* `crates/salvo-core/tests/types_model_tests.rs` (new): equality, hashing, `arms()`, `substitute` and `Display` of hand-built `Subset` and `Free` types,
  recursion through a lazily computed payload, one-arm subset, a cache round trip through `CheckCache`; `ty_union_gate.rs`.
- *Exit:* green; **byte-identical** (generated code, snapshots, diagnostics) with the switch off.

#### N2b: named-union declarations in the checker, tag scope, ceiling lookup recorded (L)
- *Entry:* N2a. U10 and U17 are decided; R1 to R4 are answered (section 13.2); R5 is settled (tenth batch, section 13.2).
- *Changes:* `crates/salvo-core/src/ceiling.rs` (new): `UnionInfo` collected from every `TypeDecl` whose alias is a union (arms: tag or
  auto-tag, payload template, `?` mark, row parameter, home module), registered beside `Symbols.type_aliases` (program.rs:73); declaration
  checks (new ids under `[union-decl]`): arms disjoint after erasing claims (reported for **declared** unions only here), a type-variable
  arm needs a tag (`union-decl:untagged-variable`; the disjointness and untagged-variable checks apply in N2b **only to declarations that use a tag, a `?` arm or a row**, so the 79 existing claim-only and untagged-variable sites keep compiling: a new refusal applied late, section 10; N5b extends them to every declaration), a dotted arm's
  tag is its last segment, a qualified spelling denoting two things is an error (`union-decl:ambiguous-qualified`, the `AttributeValue`
  rule of 4.2), a tag named like another tag of the same union, a row parameter in a non-last position or a second row parameter (R2, settled); **`?` is allowed on any arm, including one whose payload is a type variable or a row variable, and a type-variable arm must be tagged (decision 4; R1 dropped, section 13.2)**; the tag of an auto-tagged arm is derived by R5 (the outermost named type constructor; an arm with none, or two arms whose constructors collide, is `union-decl:untagged-arm` / `union-decl:duplicate-tag` asking for a written tag). **Aliases and optionals, as consequences (round 3 m1):** a type alias is transparent, so an alias of a function or tuple type is a function or tuple arm (`union-decl:untagged-arm`) and an alias of a named constructor takes that constructor's name; an arm `Int?` is `Option<Int>` and its tag is `Option` (derived from the written form, so N2b accepts the declaration and tests only the tag; the arm's payload is lowered when N7a makes `T?` the declared `Option<T>`; before then the arm lowers to the flat legacy union as everywhere, T3);
  recursion found (a payload mentioning the union directly or through a type argument; recorded, not yet used); tag scope
  `[union-tag-scope]`: a tag is a name in scope wherever its union is, bare when unique, qualified (`Result.Ok`) otherwise, a bare tag that
  is also a type name resolves to the type unless the expected type is the union (U10); **any ambiguity left is an error asking for `@mod` (a name) or a fully-qualified tag (a tag): there is no other tie-break (U10)**; a user declaration of a prelude name (`Result`, `Option`, `Some`, `Ok`, `Err`, `None`, `End`, `Timeout`) shadows it in its module (U17); `check_tag_application` (check.rs:32421) gains the
  union route (still behind `union-decl:not-yet` for the new forms). The **ceiling lookup** `union_ceilings(set, scope)` returns
  unique, several or none; the checker calls it for every written set (`lower_type_subst` :26966) and records the answer in a side table
  keyed by span, **without changing any type**; `SALVO_NU_LIST` now reads this function (N0a's ad-hoc candidates removed). The
  `not-yet` refusal of N1 for declarations with tags, `?` arms and rows is **lifted for declarations only**: the declaration is
  accepted and recorded; using a declared tagged union in an expression remains `not-yet` until N3.
- *Grep checks:* the three `Ty::Union` producers of written sets (`lower_type_subst` Union and Nullable arms, `unify_union_split`) are
  the only callers of `union_ceilings`.
- *Acceptance:* check data `crates/salvo-core/tests/check/named_unions/declarations.sv` (disjoint arms; the claim-only pair as an error
  in a **declaration that uses tags**; dotted last-segment tag; the `AttributeValue`/`namespace` sharing case; a qualified spelling denoting two things; a
  recursive union; row parameter placement; **`type Result<T, ...E> = Ok T | ?Err ...E` and `type Either<T, E> = Ok T | ?Err E` declare cleanly**; R5: `List<Int>` tagged `List`, a colliding `List<Int> | List<Str>`, a tuple arm, **an arm that is an alias of a function type (`type Callback = () -> Int`)** refused asking for a tag; **an alias of `List<Str>` tagged `List`; an arm `Int?` tagged `Option`, and `Int? | Str?` refused as colliding**), `tag_scope.sv` (bare when unique, qualified when two unions share `Timeout`, the leading
  dot), `ceilings_recorded.sv` (a `//~ type[...]`-style assertion is not available for this table, so a Rust test
  `crates/salvo-core/tests/ceiling_tests.rs` asserts the recorded answers on twenty small programs: unique, several, none, qualified, in
  std scope, stamped std).
- *Exit:* green; generated code byte-identical; the 18 std unions and 47 module unions still declare cleanly (the new checks fire on none);
  the declared unions in tests that the new disjointness rule refuses are listed in the notes and **kept compiling by the
  late refusal** (section 10) until N5b.

#### N3: tags are declared inside unions; the standalone `tag` item retires (M)
- *Entry:* N2b.
- *Changes:* remove `Item::Tag`, `TagDecl`, `parse_tag` (parser.rs:2589), `Symbols.tags`/`tag_structs`, `ModuleScope::tags` (resolve.rs:134,
  :2162), `known::KnownKind::Tag`, the `tag` word (lang.rs:752, docs.rs:53, site.rs:78-107, lsp.rs:1517-4160 references, positions.rs:129,
  roots.rs:150, desugar.rs:1734); `Ty::Tagged` becomes the arm descriptor and one-arm view (T1); the `Expr::Tag` application resolves
  through the unions in scope and the expected type (`[union-tag-apply]`), `Ok 3` with no expected union is `union-tag-apply:no-expected`;
  the leading dot form (`.Ok 3`) is accepted; `[tag-*]` rules are rewritten or replaced (section 5). **Rewrite the Phase 1 tests**
  with `nu_codemod rewrite tags` plus by hand: the 20 files with 165 `tag` lines (check/tags/*.sv 11 files, run/tags/*.sv 5,
  emit/unions/tags.sv x2, corpus/tags.sv, check/syntax/tag_application.sv) become unions with tags
  (including the inline `export tag Measured<T>` fixture at `crates/salvo-cli/tests/docs_tests.rs:375`; `tag Good<T>` plus `Good Int | Bad Str` becomes `type Verdict = Good Int | Bad Str`); a file whose subject is only the retired
  design (`tag-decl:*`, `tag-payload:not-yet`, `tag-test:payload-union`) is deleted, its removal recorded in COMPLETED.md.
- *Grep checks:* `grep -rn 'TagDecl\|Item::Tag\|Symbols.*tags\|tag_struct' crates` is empty; `grep -rn '\[tag-decl\]'` is empty; the
  remaining `[tag-*]` labels are exactly `[tag-claims]`, `[tag-unit]`, `[tag-ir]`, `[tag-erasure]` (kept, section 5).
- *Acceptance:* check data `crates/salvo-core/tests/check/named_unions/tag_application.sv` (bare `Ok 3` error; expected type picks the
  union; `.Ok 3`; two unions with `Timeout`: bare tag ambiguous without an expected type, resolved with one), the rewritten
  `check/tags/*.sv`, `run/tags/*.sv`, `emit/unions/tags.sv` (both backends: behaviour unchanged, only the declaration spelling moves);
  `crates/salvo-core/tests/tag_tests.rs`, `tag_erase_tests.rs`, `tag_borrow_tests.rs` updated.
- *Exit:* green; the **emitted text of the rewritten tag programs is byte-identical** to before (same erasure).

#### N4a1: a named union is a type: the whole ceiling as a `Subset` (M)
- *Entry:* N3. N0c done (the declarations are in the test data).
- *Changes:* `lower_base_ref_inner` (:28290, the alias expansion ~:28551) stops expanding a union alias structurally and returns the whole-ceiling `Subset` (generic unions bind their
  arguments there); the written type `Number` is the subset with every arm. **Written sets are not touched in this package**: every written `A | B` is still a legacy `Ty::Union`.
  `erase` lowers a `Subset` to the ceiling's positional union (T4), so the output is positional as before. The switch of N2a is removed (its behaviour is now the rule).
  **The bridging rule (T9, review M1) is built here**, because this is the first package where a `Subset` meets a legacy `Union`: a `Subset` converts to a legacy union only by
  `Rewrap` with an arm-by-**type** map (never by position: the positions of `(Int | Long)?` as `Union[Int, Long, None]` and of the ceiling `[Int, Long, Double, Float]` differ);
  a legacy union converts to a `Subset` only where every arm type is an arm of the subset (checked by type) or explicitly by `::`; `is_subtype`, `coerce_repr`, `unify_union_arms`
  and the joins treat a mixed pair through `unify_union_split`; a legacy union with no ceiling candidate never silently becomes a subset.
  Declarations with a named-union arm (`type Key = Json | Str`, 193 sites) stay structural aliases until N5a (section 10).
- *Grep checks:* `lower_base_ref_inner` is the only producer of a whole-ceiling `Subset` from a name.
- *Acceptance:* check data `named_unions/whole_ceiling.sv` (a function taking `Number` is called with an `Int | Long` legacy value, an `Int`, a `Number`; the reverse is refused without `::`);
  run data `run/named_unions/bridge_legacy.sv` (both backends: `(Int | Long)?` from a subset, a legacy `Int | Long` into `Number`, `Number` into a legacy union by `::`).
- *Exit:* green; **byte-identical** generated code (the whole ceiling erases to what the expanded alias lowered to) and snapshots; diagnostics text changes only where a type is printed as `Number`
  instead of its arms (listed).

#### N4a2: written sets get a ceiling; the generic ceiling set (L)
- *Entry:* N4a1. **Entry numbers (round 2):** the count of existing tests with a written set in a wire or host position that is a strict subset of its program's maximal set (`notes/NU-0-wire.txt`, N0a (m)); the `r5-untaggable` list of N0c; the legacy `Mut`-arm sets (117). Stop if a count is more than 25% over N0b's/N0a's.
- *Changes:* `lower_type_subst` resolves a written union through `union_ceilings` (and the `is` heads of N4b): unique gives `Ty::Subset`; none is `union-set:none` (an error, B1.2); several is
  `union-set:ambiguous` asking to qualify one arm; qualifying one arm names the ceiling (`Number.Int | Long`), two arms of different unions is `union-set:mixed-qualifiers`; a lone type never names a
  ceiling (Q3). **A set of tagged arms finds its ceiling the same way, including a generic union (the permanent rule, U6 settled by Q3):** for a generic union the lookup unifies each written arm's
  payload with the arm's declared payload template and infers the arguments, so `Ok Int | Err Str` names `Result<Int, Str>` and `Left Int | Right Str` names `Either<Int, Str>`; arguments that
  cannot be inferred from the payloads, or inferred two ways, are `union-set:cannot-infer` asking for the written `Result<Int, Str>`. **R6 (settled by the user, eleventh batch; section 13.2): a written *partial* tagged set, qualified (`Result.Ok Int`) or by tag, resolves its ceiling and leaves the arguments its payloads do not fix as inference holes, not as `union-set:cannot-infer`.** `Result.Ok Int` is a one-arm subset of `Result<Int, ?>` whose `?` is inferred from the value the annotation sits on (a `let` initializer, an argument, N6c for a parameter); where there is nothing to infer from (a return type, a struct field, an alias) it is an error asking for the full type, taken as written, even when every `return` supplies the other argument. This is a language rule (built here, exercised on std's `Result` from N9a),
  not a transition; it is tested in this package on a test-local `type Either<A, B> = Left A | Right B`. A std template stamped at a user site keeps std's scope (T5).
  **Kept legacy (`Ty::Union`, no ceiling) until their packages, each reported by name in section 10:** **sets with a `Mut` arm (`Mut A | Mut B`, 117 sites, std's runtime/streams.sv:187, :188, :226, :240; the `ArmSet` of T1 carries no claims, so resolving them would drop the `Mut` silently; N5c1)**; **sets with an arm that has no plain type name (a tuple, a function type or an alias of one, a projection) or with colliding constructors (R5, settled): hand-written tagged declarations are added in this package from the `r5-untaggable` list (30 print sites, the 2 `List<Int>` sets and what N0b counted; projection arms are N5c2)**; sets with provenance arms (`Ok`, `Err`, `Errs`, `Thrown`, `Emitted`, `Finished`, `End`, `Other`)
  **that do not resolve to a generic union through the tagged-set rule** (the plain `Ok T | Err E` does, from N9a; before then std has no `Result`, so it stays legacy); sets with a `None` arm and optionals (T3,
  review M2.4: `Json?` stays a flat legacy union until N7a); **literal-only sets** (31 inline sites, the 42 aws unions with `Other`, `type Direction = "a" | "b"`: their ceiling is the base type, N11a); sets and
  declarations with a **named-union arm** (`Json | Str`, 193 sites: `Ty::union_of` still flattens until N5a; review M2.3); claim-only, type-variable, projection and dependent-claim arms.
  `literal::runtime_arm`, `layout`, `runtime_arm_map` index the ceiling's arms; both backends are untouched.
  **Closing the windows where an unchecked subset reaches a backend (review M2.1, round 2 M3):** a **named-union** subset that is not the whole ceiling in a wire or host position (an actor message, a host result, a `remote` field) is refused by
  `wire_blocker_at` (wire.rs:97) with `union-wire:subset-not-yet`, lifted in N15a, so that a decoded `Double` can never reach a subset `when`'s `unreachable` branch before the check at decode exists. **The refusal exempts literal subsets until N15a** (a literal union is a proper subset of its base, and its wire form is the plain string today: the 42 generated aws unions and every literal union in a message keep today's unchecked decode, listed in section 10 as such; the check arrives with N15a). **Existing tests whose message type is a proper subset of the program's maximal set** (counted by N0a (m), `notes/NU-0-wire.txt`) are rewritten by hand in this package to write the whole ceiling in the message position (their subject is not the subset; N15a's `wire_subset.sv` covers subsets), each listed in the notes.
  The hard rows: the six ambiguous test sites (survey 2.3) and the programs the codemod reported `ambiguous-by-construction` get qualified arms or distinct names; the twelve overlapping declared pairs of survey 2.3 are
  handled by qualifying the nested-prefix `A1..A9` pairs here; the **eight identical-arm pairs** (survey 2.3: `unique_shape/union_homes.sv`, `over/refusals.sv`, `syntax/leading_operators.sv`) are the data for "two named
  unions of the same arms are one type"; **a written set that matches two declared unions with identical arms is `union-set:ambiguous` here, so the eight are rewritten in this package, not N5a (round 2 n4)**: each gets distinct arms, or one of the pair is deleted where its subject was the rule N5a removes (recorded in COMPLETED.md). (std's two ambiguous `RunActor | RunTask | None` sets have a `None` arm, so they are legacy and not ambiguous here; N7a qualifies them.)
  **Documents:** `docs/language/Unions.md` is restructured in this package around named unions and ceilings (Overview first, AGENTS.md "Documentation style"; the page's "Qualified literal" is renamed because Q23 uses the
  term), the docs fences its 16 declared-ahead sets need are rewritten with it, and the examples' written sets (`FromUrl | FromFile | FromStdin`, `Str | Int`) are rewritten and regenerated.
- *Grep checks:* `lower_type_subst` is the only producer of `Ty::Subset` from written types besides declarations; no `Ty::Union(` is built from a written set that has a ceiling.
- *Acceptance:* **std check is clean** (`cd lib && ../target/debug/salvo analyze` reports nothing: std's six sets were declared in N0c); check data `named_unions/ceilings.sv` (unique, none, several, qualified one arm, qualified two arms, Q3 lone type, tagged set, generic union written with arguments and inferred from payloads,
  cannot-infer, **R6: `Result.Ok Int` on the test-local `Either<A, B>` (`Either.Left Int`) in a `let` (hole inferred from the initializer), in a parameter (N6c), and in a return type, a field and an alias (error naming the full type)**, std template stamped in a program that imports a competing union), `ambiguity.sv` (the import that makes code ambiguous, B1.1), `wire_subset_refused.sv` (a named-union subset refused; a literal subset in a message accepted, today's behaviour), `mut_arm_legacy.sv` (a `Mut A | Mut B` set keeps its `Mut`), `r5_arms.sv`; `check/unique_shape/union_homes.sv`
  and `check/over/refusals.sv`; run data `run/named_unions/subset_runtime.sv` (a `Number` subset behaves as the ceiling; both backends); **the ambiguity count over the check, run and emit data is 0** (counted
  by the N0a hook: `union-set:ambiguous` and `union-set:none` appear in no program except a refusal test).
- *Exit:* green; programs whose written sets already had a ceiling are **byte-identical**; the only generated-code diffs are programs whose sets moved from their own positional union to the ceiling's (named in
  `notes/NU-4a-diffs.txt` in advance from N0a's ceilings list: the positions of `Int | Long` become those of `Number`).

#### N4b: `is` sets, `when`, narrowing, exhaustiveness and the one-arm unwrap (M)
- *Entry:* N4a2.
- *Changes:* `x is Int | Long` (the existing `Sugar::Is` with several checks, parser.rs:7573) narrows to the subset of the ceiling; `is Int` on a `Number` narrows to `Number.Int`, the else branch has the rest;
  `arm_matches` (:39748), `union_test_for` (:39816), `check_when_body` (:40185), `is_info` (:39305) work on `Subset` arms; a `when` over a subset lists only its arms and the IR adds the unreachable branch
  (`ArmTest` positions are ceiling positions); exhaustiveness is per subset; `[when]` holes and `over_position` (over.rs:534) read the subset; tag tests `is Ok`, `is Result.Ok`; **`tag-test:payload-union` removed**;
  the IR `switch` for a subset emits a `default` that traps (`unreachable`), spelled by both backends from the existing `unreachable` node.
  **The one-arm unwrap (decision 5) is built here, not in N6a1 or N6a2 (review B3)**, because a narrowed `Number.Int` must pass where an `Int` is wanted the moment `is Int` narrows to it: a one-arm subset reads as its
  payload **by value** (a field read, an operator operand, an argument) **and through `Mut`** (a write into the variant: `o++`, `o = v`, `o += 1` on a narrowed place keep working, the memory "narrowed-local-writes"
  cases). The refusal inside containers (`List<Result.Ok Int>` into `List<Int>`) and variance are N6a2's. The rule renames `[tag-transparent]`/`Ty::untag`/`Ty::shape` (N3 renamed them) to `[union-unwrap]`.
- *Acceptance:* check data `named_unions/subsets.sv` and `narrowing.sv` (subset `when` without `else`; `is A | B` set; qualified `is Result.Ok`; else branch type; exhaustiveness errors; narrowing through a `Mut` place;
  a narrowed one-arm subset used as its payload by value and written through `Mut`); `crates/salvo-cli/tests/run/named_unions/subset_when.sv` (both backends; an unreachable arm is never entered) and
  `run/named_unions/narrow_use.sv` (**both backends: `if x is Int { x + 1 }`, a field read, a call taking the payload, `x += 1` on a `Mut` place**);
  `crates/salvo-backend-{rust,kotlin}/tests/emit/unions/named.sv` (the `else` of a subset `when`).
- *Exit:* green; golden diffs: only programs with subset `when`s (listed); every existing `is T { use(x) }` program unchanged.

#### N5a: a named union is one arm of another; nominal identity (M)
- *Entry:* N4b.
- *Changes:* `Ty::union_of` stops flattening a named-union arm into its parent (a `Subset` arm stays one arm; its tags are reachable
  through it when no other arm has them, Q5); `type-union:*` flattening rules ([type-union], [type-union-arm-identity]) rewritten as
  `[union-nominal]`; "two named unions of the same arms are one type" removed (`same_but_spelling`, `unique_shape.rs` home rule,
  `comptime.rs` `arm_identity` :2543, `Arm` in std.core.comptime gains the tag); `unique_shape.rs` (`home` :253, `union_home` :371,
  `union_arms` :384, `union_refusal` :575) reads `Subset`; operators and functions declared on the whole named union; the
  `std.core.auto` templates (auto.sv:159-182) stamp once per named union, a subset uses its ceiling's; reaching a tag through a nested
  union arm (`is UnexpectedEnd` on a `Code`); `Kind`/`Opaque` (T7) unchanged. Sets with a `None` arm stay flat legacy unions until N7a (T3): `Json?` is not touched here.
- *Sweep:* 193 sites of a named union written as an untagged arm (`Json | Str`: check 108, run 57, docs 15, emit 8, print 3, modules 1, std 1),
  rewritten by `nu_codemod` declaring `type Key = Json | Str` (already declared ahead, N0c) and by hand where a `when` matched `Json.Num` directly under
  a `Json | Str` value (the body goes through the `Json` arm: about 60 hand edits, listed first by `scan`); the 12 overlapping pairs (the eight identical-arm pairs of survey 2.3 **and** the four nested-prefix pairs were handled in N4a2).  A `Key?` with `Key = Json | Str` is **not** touched here: it stays the flat legacy union until N7a makes it `Option<Key>` (T3, round 3 m2).
- *Acceptance:* check data `named_unions/nested.sv` (the Q5 example, tag reach, a `Code`/`ParseError` pair), `unique_shape/union_homes.sv`
  rewritten; run data `run/named_unions/nested_unions.sv`, `run/comptime/union_identity.sv` rewritten; emit data `unions/over.sv`.
- *Exit:* green; golden diffs: unions that stopped flattening (list in advance from the sweep).

#### N5b: arms told apart only by a claim or a type variable need tags (M)
- *Entry:* N5a.
- *Changes:* `union-decl:claim-only-arms` (Q12) and `union-decl:untagged-variable` (decision 4) become errors; the late refusal of N2b is lifted (the checks apply to every declaration). `infer_provenance_arm`'s remaining claim use stays until N9a.
- *Sweep:* 52 claim-or-tag-distinguished sites in 23 files (22 real claim pairs such as `NonEmpty Str | Str`: arm_map.sv in check/run/emit, overloads/optional_union.sv,
  slots/bind.sv) become `type Text = Full NonEmpty Str | Any Str`; 30 Phase 1 pairs (`Good Int | Bad Int`) were rewritten in N3; 79 type-variable arms (`T | S`, `T | Str`, `Good T | Bad S`) in `lent_*` and `optional_union*` tests become tagged
  generic unions (`type Either<T> = Left T | Right Str`), with the `lent_generics`, `optional_union_eq`, `lent_effects` programs rewritten by hand (about 80 edits). std has none.
- *Acceptance:* check data `named_unions/disjoint.sv` and `tagged_variables.sv`; run `run/named_unions/claim_arms.sv` (`eq` calls two equal strings equal whichever arm); the rewritten `arm_map` pairs.
- *Exit:* green; golden diffs: the claim-pair programs (they now wrap).

#### N5c1: claims on a union value and `Mut` arms (M)
- *Entry:* N5b.
- *Changes:* §8: a claim on a union value applies to the whole value (`Mut (Shape.Circle | Square)`); claims inside an arm stay in the payload; `Mut P | Mut Q` becomes `Mut` on `P | Q` (117 sites, **legacy sets until here (section 10, round 2 B1)**; the sites are declared here by hand from `scan --kind mut-arm`; std:
  runtime/streams.sv:187, :188, :226, :240 `Mut InEntry | Busy | Unknown` and the `OutEntry` twin, declared ahead in N0c without the `Mut`, are retargeted to a ceiling with `Mut` on one arm's payload, a tagged arm. **Round 3 m5, checked against the emitted text:** today's Rust for these is the owned `crate::unions::Union3<InEntry, Busy, Unknown>` (lib/platform/std/runtime/streams.sv.rs:235, :246, :302): a `Mut` on a returned linear struct is a claim, not a `&mut`. `erase` of a tagged arm whose payload is `Mut InEntry` yields that same legacy union, so **std's generated output must be byte-identical here** (`lib/platform` unchanged, all stamps hit), and the agent stops if it is not. The distinction the reviewer raised (a union of borrows against an owned union holding a borrow) only exists once N13a2 gives a `Mut`-payload arm a variant holding `&'a mut T`; that package rewrites `runtime/streams.rs` with the generated enums, and its diff is where std's text changes); `strip_proj_union` (check.rs:52374) and the borrowed-union gotcha handled by the helpers of N2a.
  **The transitional lowering (review M4):** both emitters still render a union of borrows (`UnionN<&mut P, &mut Q>`, `union_lent_impls`, `lend_union`) until N13a2/N13b, so `erase` lowers `Mut(Subset)` to the legacy
  `Mut P | Mut Q` for the transition (section 10), **computed from the ceiling's arms (T4: a subset erases to its ceiling's runtime union, never to its own arms), each wrapped in `Mut` where the arm payload takes one** (round 2 M4: a `Mut` borrow of a subset passed to a function typed with the ceiling must read the ceiling's positions); the emitted text for a `Mut` union whose set equals its ceiling is therefore unchanged. A run test covers it on both backends, **including a subset of a larger ceiling** (below). The part of the 6b-4 readers that
  concerns `Mut` arms (flow and narrowing through a `Mut` arm payload) is built here and `tag-payload:not-yet` for `Mut` is removed.
- *Sweep:* 117 `Mut` arms, by hand with the codemod listing them (`scan --kind mut-arm`), mostly check and run data, `emit/types/mixed_unions.sv` (both backends).
- *Acceptance:* check data `named_unions/claims.sv`, `mut_arm_payload.sv`, `check/mixed/*.sv` (the `Mut` ones) rewritten, `check/flow/joins.sv:607`; run data `run/named_unions/mut_union.sv` (**both backends, the transitional
  lowering; includes `Mut (A | B)` of a three-arm ceiling `A | B | C` passed to a function taking the whole ceiling, then read through it, so a wrong-index read on Rust fails the test**), `run/iteration/unslotted.sv`; emit `emit/types/mixed_unions.sv` rewritten.
- *Exit:* green; golden diffs limited to the rewritten mixed-union programs (the rendering is unchanged: the diff is declaration text only; for std the generated tree is **byte-identical**, see above). **Stop rule:** if the Rust borrowed-union rendering (N13a1, N13a2, N13b) needs a checker fact this package does not
  record, stop and write it down.

#### N5c2: projection and dependent arms, unions generic over a root (M)
- *Entry:* N5c1.
- *Changes:* arms by projection (`Str in xs | Str`, 60 sites) and dependent claims (`Idx(a.str) Int | Idx(b.str) Int`, 7) need tags, with unions generic over a root (`type Text(?l) = View (Str in ?l) | Owned Str`, Q29,
  mixed unions of Projections.md); **the rest of the unbuilt 6b-4 readers are built** (flow and narrowing over projection arms, dependent claims, `emitted_arm_ty` stays until N16b) and `tag-payload:not-yet` is removed entirely.
  Fail-closed audit like 6b-3 (the hazard tests named in `notes/UT-6b-2.md`).
- *Sweep:* 60 projection arms and 7 dependent-claim arms, by hand with the codemod listing them (`scan --kind proj-arm`).
- *Acceptance:* check data `named_unions/tag_payload_claims.sv`, `root_generic.sv`, `check/mixed/*.sv` (the projection ones), `check/slots/bind.sv`; run data `run/qualifiers/sibling_field_claims.sv` rewritten, `run/named_unions/root_generic_union.sv`.
- *Exit:* green; golden diffs limited to the rewritten programs.

#### N6a1: lifting, joins, widening within a ceiling (M)
- *Entry:* N5c2.
- *Changes:* `[union-lift]`: lifting is the most specific arm (kept from `[union-arm-entry]`), through nested unions (`let n: Number? = 1` after N7a); `[union-join]`: joins (`if`, `when`, `?:`, loops) over one ceiling give its subset
  (`1` and `1L` join to `Int | Long` of `Number`), no common ceiling is an error asking for a type, several is the ambiguity error (`join_union` check.rs:28684, `join_narrowed` :2441, `join_types_on_paths` :2577, `mk_union` :28671);
  `[type-widen]` becomes implicit within a ceiling by value and through read-only positions, **refused under `Mut`** and wherever a `Mut` lies on the path (the variance of type parameters is N6a2).
- *Sweep:* every program with a widening `::` within a ceiling (the 47 sites of UNION_TAGS package 0 list, now mostly redundant `::`), `grow`-style `Mut` widenings (about 15), `mut_union_widening.sv` in check and run, **and the
  programs of `notes/NU-0b-overlap.txt` whose subject changed** (a widening `A | B` to `A | B | C` is now within one ceiling: each is hand-reviewed and either kept as an implicit widening test, moved to a cross-ceiling case that
  still needs `::`, or deleted, the decision recorded in the notes). The redundant `::` stays legal (a no-op within a ceiling, U13) and is not swept.
- *Acceptance:* check data `named_unions/lifting.sv` (the Q4 cases, `Result<Int, Int>` needs `Ok`/`Err`), `joins.sv`, `widening_mut.sv` (the `grow(xs)` refusal for a `Mut` path); `conversions/mut_union_widening.sv` rewritten (check and run).
- *Exit:* green; golden diffs: none expected for lifting (no rewrap inside a ceiling); list any.

#### N6a2: containers and variance (M)
- *Entry:* N6a1.
- *Changes:* **Variance (`[union-variance]`, review M3, corrected by round 2) has a default and an allow-list.** The default is **invariant** for every generic whose parameter use is not derivable.
  - **Derived** for a struct or union declared in Salvo from how its fields use the parameter (covariant when every use is read-only by value, invariant when any field is `Mut` or the parameter appears in a position that is written, contravariant in fn parameters). `Option` (a std union) and the iterator types (std structs: `ListIter<T>`, `Mapping<It, T, U, [E]>`) are **derived, not listed**.
  - **`Array<T>`** is the built-in `Ty::Array` (types.rs:473), not a std declaration: **a checker rule**, covariant by value and in read-only positions.
  - **The allow-list** is for the std types implemented by `intrinsic` or host code, whose use is not visible to the derivation: `List<T>` (core/list.sv:128) and `Deque<T>` (deque.sv:62), the element parameter; `Set<T>(?hash, ?eq)` (set.sv:74) and `SortedSet<T>(?cmp)` (sorted.sv:94), **the element only when the ceiling's `hash`/`eq`/`cmp` is the one the type carries** (decision 4.9: a subset uses its ceiling's; the agent confirms this against the sources, and where it does not hold the acceptance for `Set` is a refusal); `Map<K, V>(?hash, ?eq)` (map.sv:103) and `SortedMap<K, V>(?cmp)` (sorted.sv:231), **the value parameter only** (the key carries the `?hash`/`?eq`/`?cmp` fn parameters over `K` and stays invariant). `Heap` is not in std.
  - **The allow-list is a `@compilerknown` set in `salvo_syntax::known` (known.rs), with no user-writable form and no declaration-site marker** (the existing mechanism, covered by `std_compiler_known_names_are_tagged`; a marker would be new language surface, which is the user's call).
  - **Invariant, and tested as such:** `Reply<T>` (a linear intrinsic, actor.sv:339, `T` used contravariantly), `Eff<E>`, `Message<E>`, `Addr`, `Dyn`, `Parker`, `HostIn`/`HostOut`, and a user generic struct with a `Mut` field.
  A missed invariant position would let `Mut List<Int | Long>` pass as `Mut List<Number>` and a `Double` then reach an `unreachable` branch, so the acceptance tests each kind. Each covariant case is covariant only in a read-only position, never under `Mut`.
  Decision 5's container refusal: a one-arm subset passes where its payload is wanted by value and through `Mut` (built in N4b), **refused inside a container** (`List<Result.Ok Int>` into `List<Int>`); `is_subtype` (types.rs:2349) and the
  arm-wise rules of `coerce_repr` (:40962).
- *Acceptance:* check data `named_unions/variance.sv` (**one refusal and one acceptance per kind: `List`, `Array`, `Deque`, `Set` (accepted where the ceiling's `hash`/`eq` is the type's, refused otherwise), `SortedSet`, `Map` (value accepted, key refused), `SortedMap`, `Option`, a derived user struct, and refusals for `Reply`, `Eff`, `Message`, `Addr`, a user struct with a `Mut` field**; the `grow(xs)` refusal, `g(xs)` accepted, fn-parameter contravariance), `unwrap_container.sv`; run `run/named_unions/unwrap_mut.sv`.
- *Exit:* green; golden diffs: none expected.

#### N6b: `::` across ceilings; rewrap by tag; the multi-arm collapse retires (M)
- *Entry:* N6a2. U8 is decided: the multi-arm collapse is removed.
- *Changes:* `[union-convert]`: `::` converts across ceilings, each source arm to the target arm with the same tag, an auto-tagged arm to the arm its value lifts into, an arm with no or two
  targets an error naming it, a nested-union arm maps as one arm, equal tags with different payloads convert recursively or error; by value only, refused behind `Mut`, borrows, containers;
  implicit where Phase 1 made it (returns, annotated `let`, fields) and at a propagated throw (N10a), written at a call argument; `ConvertStep::Rewrap` arm map by tag
  (`read_arm_map` types.rs:2164, `literal::runtime_arm_map`); within a ceiling no `Rewrap` is made; **`ConvertStep::Collapse`, IR `ExprKind::Collapse`, `[union-collapse]` and the
  `CoerceSite::writes_target` collapse path are removed** (Rust body.rs:3519, Kotlin mod.rs:1604); `tag-payload:nested-conversion` removed; `x :: T` checks (`retype_of` :32324, `check_retype_expr` :32449).
- *Sweep:* the collapse tests (`check/conversions/collapse.sv`, `run/unions/collapse.sv`: delete the multi-arm cases, keep the one-arm unwrap), `Ok Int | Err Int` into `Int`, `arm_map.sv`
  (the re-wrap across ceilings stays).
- *Acceptance:* check data `named_unions/convert.sv` (every error and the recursive payload case), `conversions/arm_map.sv` rewritten; run `run/named_unions/convert_across.sv` (both backends; owned source only).
- *Exit:* green; golden diffs: the programs of `notes/UT-0-collapses.txt` that collapsed (they now fail to compile or are deleted; listed).

#### N6c: generics bind subsets; the `...T` span retires; overload ranking (L)
- *Entry:* N6b.
- *Changes:* `[union-generic]`: `identity(n)` with `n: Int | Long` of `Number` binds `T = Int | Long`; where uses of `T` disagree, the smallest subset every inflow fits that fits every outflow;
  invariant positions need the same subset (`unify_union_arms` :42212, `unify_union_split` :42304 rewritten over `Subset`); a subset is more specific than its ceiling in overload ranking
  (`spec_cmp`, types.rs); **the `...T` span spread, `Ty::spread_marker` (types.rs:678), `strip_spread`, `[type-union-spread]`, `[generic-union-span]` are removed** (the parser keeps `...` for rows);
  bare variable arms (`eq<T>(a: T?, b: T?)` in core/union.sv:45, :66) are re-checked after N7a.
  **R6, parameter holes (the orchestrator's reading of R6; to be shown to the user at approval):** R6 says the unfixed arguments of a written partial set are inferred from the value the annotation sits on, and a parameter has no value at the declaration. The reading built here is that a hole in a **parameter** type is an implicit type variable of the function: `fn spend(l: Result.Ok Lines)` is `fn spend<E>(l: Result.Ok Lines)`, `E` is inferred at each call from the argument, and overload ranking sees it, so `spend(l: Result.Ok Lines)` and `spend(l: Result.Err Lines)` are two distinct overloads. A hole in a `let` annotation is filled from the initializer by the checker's existing expected-type inference (N4a2). A hole in a return type, a field or an alias stays the error of N4a2.
- *Sweep:* the 12 spread sites (check/overloads/rank.sv:200, run/regressions/the_defect_round_of_2026_09_25.sv:2145, emit/unions/union_spread.sv, print/canonical/type_parens, parser_tests.rs:2869,
  `emit/functions/lent_generics.sv`, `check/overloads/optional_union.sv`, `run/operators/optional_union_eq.sv`) rewrite with a tagged generic union or delete; the Rust emitter's
  `[generic-union-span]` code (`lend_nested`, `bind_type_vars`) is **left in place and unreachable** until N13b (listed in section 10).
- *Acceptance:* check data `named_unions/generics.sv` (`apply<T>` with `x: Int | Long`, `f: (Number) -> Number`; invariant disagreement error; `add(xs, 2.5)`), `overloads/rank.sv` rewritten; **R6: `named_unions/one_arm_param.sv` (a parameter `Result.Ok Int` on a test-local `Either` is generic over the hole; two overloads on `Either.Left Lines` / `Either.Right Lines` are distinct and each call picks one by its argument's tag; a call with an argument that does not fix the hole is an error)**; run `run/named_unions/generic_subset.sv`.
- *Exit:* green; golden diffs: the removed spread programs.

### Stage D. Option and the `?` arms

#### N7a: `Option<T>`, `T?` as its sugar, joins with `None`, reach-through (L)
- *Entry:* N6c. U10 and U17 are decided (`Option` and `flat` in the `std.core` prelude; a user declaration shadows a prelude name). **Entry gate (review M8):** the count of programs that instantiate a `T?` at an optional type is read from N0a's `notes/NU-0-nested.txt` and re-measured first; stop if it differs by more than 25%.
- *Changes:* std declares `export type Option<T> = Some T | ?None` (new module `lib/std/core/option.sv`, in `std.core` prelude), `@compilerknown`; `Type::Nullable` lowers to
  `Ty::Subset(Option<T>)` (check.rs:26972); `lower_base_ref_inner` for `Option`; `T?` over a named union is `Option<N>` (no flatten: `Json?`, `Number?`);
  `X | None` written out and `A | B | None` become `Option<X>`/`Option<A | B>` (the latter needs `A | B`'s ceiling, T3 ends); joins with `None`
  (`1`, `1L`, `None` is `(Int | Long)?`; a join with an existing `Option` reuses it; `Double?` and `Int?` join to `(Double | Int)?`);
  lifting through `Option` (`let x: Int? = 3` is `Some 3`; `Int??`: `None`, `Some None`, `Some (Some 3)`); reach-through (`x is Int` on `Number?` tests `Some`
  then `Int`; `x is None`; `x is Some None`); the IR lowers a non-nested `Option<T>` as today (nullable on Kotlin, physical `Option` on Rust, `WrapOption`), a **nested** one is refused
  (`option:nested-not-yet`, transitional until N13c and N14b); `T?` over a type variable keeps working while `T` is not itself optional.
- *Sweep (text mostly unchanged, 1,224 `T?` sites):* 31 `X | None`, 74 `A | B | None` (codemod: `(A | B)?`, the ceiling declared ahead), 6 `Ok T | Err E | None` (to `Result<T, E>?` in N9b),
  112 `N?` over a named union (review list from `scan`: `Json?`, `Work?`, `ReturnConsumedCapacity?`; the literal ones are `Option` of a subset of `Str`), `Node = Leaf | Pair | None` (test/random.test.sv:21, a
  declared `None` arm collides with `Option`'s: renamed `Empty`), std 5 `Work?` sites. std's two ambiguous sets (runtime.sv:787, :1239, `RunActor | RunTask | None`, held by both `Work` and `WaitStep`) are qualified here with a fully-qualified tag (`Work.RunActor | RunTask | None`); `declare` is run on the `None`-stripped sets. The programs of `NU-0-nested.txt` are rewritten or deleted in this package.
- *Acceptance:* check data `named_unions/option.sv` (every example of 4.5 and 4.6, reach-through, `None` joins, `Json?` distinct from `Json.Null`), `check/elvis/*.sv` and `check/when/*.sv` re-run unchanged; run `run/named_unions/option_sugar.sv`
  (both backends, non-nested), `run/operators/optional_union_eq.sv`.
- *Exit:* green; **byte-identical for every non-nested `T?`** (the same `Option`/nullable output); golden diffs: only the `N?` programs that stopped flattening (list).

#### N7b: `?`-marked arms drive `?:`, `?.`, `?>` and `_` (M)
- *Entry:* N7a.
- *Changes:* `pick_last_arm` (check.rs:52386) and its callers (:40107, :40280) are replaced by "the `?`-marked arms of the ceiling": `ArmHole::Last` is the subset of marked arms,
  `ArmHole::Kept` the rest; `_` on the right of `?:` is the subset of the marked arms (`_` as an `Option`'s `None`); `[option-arms]`, `[arm-marked]`; a union with no marked arm makes `?:` an error; several marked arms are allowed;
  `?:` on `Result<Int>` (no `Err` arm) removes nothing and is warned dead (N8a); `[op-elvis-last]` rewritten. `?.` and `?>` use the same fill. **The type of the result (round 2 n5):** `x ?: 0` on an `Int?` types as `Int`, not `Option<Int>`: the remaining one-arm subset `Option.Some Int` unwraps (N4b) before the join with `0`, so `0` is never lifted into `Option`. `?` is allowed on any arm of a declaration, including `?Err E` and `?Err ...E` (R1 dropped): `?:` on a `Result<T, E>` removes `Err` and yields the `Ok T` arm unwrapped, and on an `Either<T, E> = Ok T | ?Err E` likewise.
- *Acceptance:* check data `named_unions/marked_arms.sv` (`Option`, a user union with two marked arms, none marked, `_` typing, dead-`?:` warning; **`x ?: 0` on `Int?` is `Int`; `?:` on a `Result<T, E>` and on a test-local `Either<T, E> = Ok T | ?Err E` (the `?` arm's payload is a type variable)**), `check/elvis/*.sv` unchanged,
  `check/safe_pipe/*.sv`; run `run/named_unions/marked_arms.sv`.
- *Exit:* green; byte-identical for every program on `Option`.

#### N7c: nested optionals, `flat`, generic correctness (M)
- *Entry:* N7b.
- *Changes:* Q7: `Int??` is a real nested `Option` in the checker; generic code over `T?` is correct for every `T` in the type system (the checker no longer flattens; this closes ROADMAP's nested-optional defect once the
  backends spell it); `std.core.option.flat<T>(t: T??) -> T?` (`None` and `Some None` to `None`); `tag-payload:nested-optional`, `:nested-optional-generic` removed; the 177 `T?`-over-type-variable sites (49 in std: list.sv, map.sv,
  sorted.sv, deque.sv, set.sv, args.sv, codec.sv:62, comptime.sv:322, core/union.sv:45, :66) are **reviewed** for correctness at `T = U?` (a review list from `scan`; semantic review by the agent, not a text change);
  `option:nested-not-yet` stays in the IR until both backends spell it (N13c on Rust, N14b on Kotlin).
- *Acceptance (review B5: check data and a refusal, no run test):* check data `named_unions/nested_option.sv` (the types, `flat`, `Some None`, a generic `T?` at `T = U?`); an emit-refusal test in both backends
  (`emit/unions/nested_option_refused.sv`) pinning `option:nested-not-yet` as a loud error; a std test `lib/std/core/option.test.sv` for `flat` over the **checker-level** semantics only if it needs no nested runtime value (otherwise it lands
  in N13c). The run test `run/named_unions/nested_option.sv` lands in **N13c (Rust)** and **N14b (Kotlin)**, where the backend can run it.
- *Exit:* green. There is no break of backend parity: a nested optional is refused loudly on both backends until its package.

### Stage E. Free unions, `Result`, errors

#### N8a: row parameters and free unions as types (L)
- *Entry:* N7c (the bound of U1 is not needed here).
- *Changes:* `[union-row]`: a declaration's row parameter binds zero, one or two-or-more types (Q9); `Ty::Free` is produced for two-or-more members, a single member is itself; members are non-generic structs, named unions,
  or instances no other member instantiates; **not** aliases, `Option<X>`, literal unions, a generic instance sharing erasure, a member that is an arm of another member; an unqualified set of two or more named types in a row argument is a free union even if a
  named union holds those arms, a qualified set is a subset; free unions only as a row argument (Q10: `let x: A | B` is `union-set:none`); never stored as a value (Q16); `Result<Int>` has no `Err` arm (`?:` on it is dead);
  `...E | Timeout` is the set union; `Throw<>` is an error; identity is the sorted member set; `type Result<T, ...E> = Ok T | ?Err ...E` is accepted in test data (std's own `Result` comes in N9a); the IR lowers a free union to a positional
  legacy union in canonical member order (transitional).
- *Acceptance:* check data `named_unions/rows.sv` (zero, one, many; a one-member set is the member; every refused member kind), `free_unions.sv` (order irrelevance; no value of the type; `Int` refused), run `run/named_unions/free_union_runtime.sv` (both backends: building and matching `Result<Int, A | B>`-shaped test union).
- *Exit:* green; byte-identical for programs without rows.

#### N8b: widening rebuilds; propagation; payloads passed straight on (M)
- *Entry:* N8a.
- *Changes:* `[free-widen]`: `Result<Int, ParseError | HttpError>` into `Result<Int, ParseError | HttpError | Timeout>` rebuilds (outer match, payload match) as `Rewrap` over member sets, **extended with a nested payload conversion** (core-computed: the arm map covers the outer arm and the payload's own free-union remap; the 6a-i refusal `tag-payload:nested-conversion` existed because the arm map was top-level only; tested on both backends);
  implicit at `return`, `::` at a call argument, refused behind `Mut`/borrow/container; widening an arm between instances (`Err` does not mention `T`); lifting into a free union picks the member by its own type, or through the
  one member having the arm, else ambiguity; `?: return _`, `throw(_)`, `Err _` pass the payload straight on (Q24); `[free-widen]` refused: `Result<Int, Str>` into `Result<Int, Str | Timeout>` (not a member type).
- *Acceptance:* check data `named_unions/widening.sv` (the §6.4 examples; every refusal), `propagation.sv`; run `run/named_unions/propagate.sv` (both backends: `let n = parse(s) ?: return _`).
- *Exit:* green.

#### N8c: row-generic functions, `...E | X`, member tags, `over` through `Err`, derived functions (M)
- *Entry:* N8b. U1 is decided: no bound spelling; a row variable used in a set union in a signature (`...E | Timeout`) is implicitly required to be named types, and a non-member at the call is an error naming the signature.
- *Changes:* `fn map_ok<T, U, ...E>(r: Result<T, ...E>, f) -> Result<U, ...E>` passes `Err` on unchanged; `over`, `when` and member tests on a row variable refused in generic code; `...E | Timeout` with the implicit members requirement (`[union-row]`);
  `x is UnexpectedEnd` through a free union's members when unambiguous, qualified when two share a tag; a `when` covers a member when all its tags are; `r is Err` narrows to `Result.Err` and keeps it a `Result`; `log(r) over *` on a
  one-arm subset whose payload is a free union splits through the arm to the members (`over.rs` `over_position` :534, `over_part_selects`); no functions or operators on a free union; the `eq`/`hash`/`to_str` templates stamped per `Result` instance compare
  `Err` payloads with `eq(a, b) over *` plus `else { false }` (auto.sv:159-182).
- *Acceptance:* check data `named_unions/row_generic.sv`, `member_tags.sv`, `over_err.sv`; run `run/named_unions/over_err.sv`, `run/named_unions/derived_eq_result.sv`.
- *Exit:* green.

#### N9a: `Result` in std; the new tags beside the old provenance forms (L)
- *Entry:* N8c, N6c. U16 is decided (a): the dual-meaning rows below may be committed between packages, each with its removal package in section 10; U9 is decided.
- *Changes (review B1: the old forms coexist until N9d):* `lib/std/core/result.sv` declares `export type Result<T canbe linear, ...E> = Ok T | ?Err ...E` (**the `canbe linear` bound on `T` that std's `ok`/`err`/`Ok`/`Err` have today, result.sv:121-144**, so tests holding `Ok Mut List<Int>` keep working; the row `...E` carries no written bound (U1), and a `Result` instance may hold a linear value when `T` or any member of the row does, derived from the arms' payloads as the old `Err E` was. A test pins both. If the agent finds a written bound on the row is needed, it stops and asks: that is a surface question); a written `Ok T | Err E` (and `Ok T | Err E | None`) resolves to `Result<T, E>` (`Result<T, E>?`)
  by the **permanent** tagged-set rule built in N4a2 (arguments inferred from the payloads: Q3), so the plain two-arm form is new-meaning from this package on. **The old machinery stays alive for everything else, as listed transitional
  items (section 10, marked as keeping an old spelling):** the provenance qualifiers `Ok`, `Err`, `Errs` with their claim meaning on legacy sets that do not resolve to `Result` (the shapes `Ok|Err|third arm` (22; those with a `Thrown` third arm are 7 lines by grep: 1 check, 4 run, 2 docs), `Ok T | Thrown M` (5), `Errs` (38),
  `Ok T | End | Err E` (11, std) and any set with a `Finished`/`Emitted` arm), the lowercase constructors `ok(`/`err(`/`errs(` (164, 128, 8), and `infer_provenance_arm` (check.rs:30289). **The `Ok` qualifier and `known::OK_QUALIFIER` stay until N10b**, because `check_try` (check.rs:24400-24403) still types every `try { … }` as `Ok T | Thrown M` through `core_qualifier(OK_QUALIFIER)`. **Dual meaning of the names `Ok` and `Err`:** a
  name that is both a qualifier and a tag means the tag when the type being resolved or the subject being tested is a `Result` subset, and the qualifier when it is a legacy set; the agent records every decision point in its notes and stops
  if one cannot be decided locally. **Old constructors and `Result`: the five bridge rules (review round 2 M1, round 3 M2).** `ok(x)`, `Ok(x)` and `err(x)` have type `+Ok T` / `+Err E` (result.sv:121, :128, :137, :144: a claim-qualified value, not a union), so a `return ok(n / 2)` against a declared `Ok Int | Err Str` (now `Result<Int, Str>`) needs a rule: (1) a value whose type carries the `Ok` or `Err` provenance claim **lifts into the arm of the same tag** when the expected type is a `Result` subset (a transitional `ConvertStep`, computed in core, so both backends see an ordinary `WrapUnion` of the arm); (2) `is Ok`, `is Err` and `when` heads on a `Result` subject are **tag tests**, on a legacy set they stay claim tests; (3) a `Result` value flowing into a legacy provenance set is refused with a named id (`result-bridge:into-legacy`); (4) `?:` and `?.` on a `Result` pick the marked arm (`Err`), the same arm as today's "last"; **(5) claim operations stay claims on legacy values (round 3 M2)**: `x :: -Ok`, `-Err`, `+Ok`, `+Err` and a written **lone, unqualified** `Ok T` / `Err E` annotation (it is a claim on a legacy value; only the qualified `Result.Ok T` resolves to `Result`, by R6) keep their claim meaning on a legacy value, and on a subject whose type is a `Result` subset, or any union with that tag, they are refused with `result-bridge:claim-op` naming the tag and the replacement (`is Ok` narrows to the one-arm subset, which unwraps by value, decision 5; or `?:`); a `Result` value flowing into a written lone `Ok T` is rule (3)'s `result-bridge:into-legacy`. **The `is Ok T r` / `is Err E` heads (about 20 lines, e.g. `run/unions/arm_map.sv`)**: on a `Result` subject the subject supplies the ceiling, so `is Ok r` is the rewrite (it narrows to the one-arm subset, which unwraps by value); where both arms have the same payload type (`arm_map.sv`, `Ok Int | Err Int`) only the tag tells them apart, which is what those tests are about. **R6 spelling:** `Result.Ok T` / `Result.Err E` is the third way to write a one-arm annotation (beside dropping it and writing `Result<T, E>`): its other argument is inferred from the value it annotates (N4a2, parameters N6c) and with nothing to infer from it is an error asking for the full type. **Who rewrites the claim uses** (N0a (n) classifies them): *Result-bound* uses are swept by the package that sweeps their program (std N9b, check/emit/print/corpus/inline/examples/aws N9c, run N9d); *legacy-shape* uses are rewritten **with** their shape (the shape becomes a named union, `-Ok` becomes `is Ok` narrowing and the written `Ok Int` annotation is dropped, written as the ceiling or written `Result.Ok Int` (R6), hand edits listed by `scan --kind claim-use`); *general-qualifier* uses stay valid until N10b removes the qualifier and rewrites them to a test-local qualifier (N10b). The result of rule (5) is that no package leaves a `Result`-bound claim use behind. The aws demos (65 sites) and the regenerated aws files take the same path. One acceptance program per rule (below); §10 row. `[qual-arm-infer]` and `infer_provenance_arm` are **not** removed here (review M11): `Thrown`, `Other` and `Emitted` still use them; they go in N16b.
  `modules/aws/codegen/.../Generator.java` (:618, :644, :867 and the literal unions) emits `Result<…>` where it wrote `Ok X | Err Y`, and the three generated files regenerate (the literal unions with `Other` are N11b); `known::OK_QUALIFIER`
  keeps its qualifier use (until N10b) and gains a union known name. std's own sites are N9b.
- *Documents:* LANGUAGE_SPEC rules for the tags and for `Result`; the pages Throwing.md and Qualifiers.md:794 are edited where they describe `Ok`/`Err` (the rest of that section goes with N10b, N11b, N16b).
- *Acceptance:* check data `named_unions/result.sv` (the two-arm form, `?:` on `Result<Int>`, `Ok T | Err E | None`, dual meaning on a legacy set), `generic_ceiling.sv` on `Result`; **`result_one_arm.sv` (R6 on std's `Result`: `let n: Result.Ok Int = r ?: return`; the overloads `fn spend(l: Result.Ok Lines)` / `fn spend(l: Result.Err Lines)` as at `check/over/subjects.sv:174-175`, each call picking its overload by tag; `fn f() -> Result.Ok Int` refused with a message naming the full type; the same for a struct field and an alias)**; run `run/named_unions/result_basics.sv` (both backends);
  `bash modules/aws/check.sh`; every old-form test still passes unchanged; **`result_bridge_lift.sv`, `result_bridge_tests.sv`, `result_bridge_refused.sv`, `result_bridge_elvis.sv`, `result_bridge_claim_ops.sv` (one per bridge rule; the last: `:: -Ok` on a `Result` refused, on a legacy set accepted, a lone `Ok Int` annotation on both; the lift one also in run data on both backends: `return ok(n / 2)` into a `Result`)**.
- *Exit:* green; golden diffs: the generated aws trees and programs whose two-arm sets moved to `Result` (named in the notes).

#### N9b: `Result` in std: the std sweep, `Read`, `End` (M)
- *Entry:* N9a. U3 is decided: `Read` in `std.stream`, `Received` removed, `End` a unit tag.
- *Changes:* `nu_codemod rewrite result` over lib/std (105 `Ok T | Err E` sites, 22 `Errs` sites to `Result<T, NonEmpty List<E>>` per Q26; core/result.sv:198-242, args.sv:1574-2344), the `both`, `map2`, `errs` functions retargeted (U9);
  **std declares `type Read<T, ...E> = Ok T | ?End | ?Err ...E` (Q28, moved here from N17 so the 11 stream sites can leave the old form before N9d removes it)**, `End` becomes a unit tag instead of a struct, the 11
  `Ok T | End | Err Checked<StreamError>` sites (stream.sv:671, :689, :740, :797, stream/host.sv:112, :124, :281, :295, stream.test.sv:95, :110, :125) use it, `Received` (stream.sv:210) per U3; the 7 hand-written `net.sv`/`stream.sv`
  `Ok None | Err NetError` payload sites are reviewed; `lib/platform` regenerated.
- *Acceptance:* std tests (`lib/std/core/result.test.sv` new; `args.test.sv`, `stream.test.sv`, `net` tests re-run); check data `named_unions/read.sv`; run `run/named_unions/stream_read.sv`, `run/network/*`; `bash modules/aws/check.sh`.
- *Exit:* green; golden diffs: std's own generated modules (the positional union types now being `Result`'s and `Read`'s; named in the notes). No std site is left in the old form.

#### N9c: `Result` sweep, check, emit, print, corpus, inline strings and examples (M)
- *Entry:* N9b.
- *Changes:* `nu_codemod rewrite result` over crates/salvo-core/tests/check (71 `Ok T | Err E`, 8 `Ok | Err | third`, 2 `Ok | Err | None`, the `Ok | Err | Thrown` shapes by hand (by grep **1 line in check data**, 2 docs fences; the 4 run-data lines are N9d's); **the `Ok | Err | Thrown` shapes become named unions with a renamed third tag (round 3 M2)**: they contain `Err`, which N9d removes, and `Thrown` itself retires in N10b, so in the same hand edit `thrown(x)` becomes the renamed tag's constructor, `is Thrown` becomes `is <renamed>` and a `Thrown` annotation becomes the renamed tag (the shape and its `thrown(`/`is Thrown`/`Thrown` uses are one edit, listed by `scan --kind thrown-shape`); no program has such a shape **and** a `try` or `Throw` body (grep, round 4: `implicit_parameters.sv` and `the_defect_round_of_2026_09_25.sv:1243` contain neither), so none waits for N10b; **the `Ok (Ok Int | Err Str) | Thrown Str` shape at `the_defect_round_of_2026_09_25.sv:1243` (a claim over a union) needs a hand edit and is added to `scan --kind thrown-shape`; the `Ok T | Thrown M` shapes (no `Err`) and every `try` program stay in place until N10b (round 2 B2)**, and the 22 `Ok | Err | third arm` sites each get a new named union with a
  `Timeout`-style tag, survey 6.4; `Err Int | Ok Int | Str` forms by hand), both backends' emit data (38 sites; the `//~ emits:` text for union types is rewritten from the new output after review), print pairs, corpus, the inline Rust strings (38 sites),
  the `ok(`/`err(` value forms in these areas, `examples/` (1 `Ok | Errs`, 4 files) and their regenerated output, and the `modules/aws` demos and examples; docs fences with `Ok`/`Err` in the pages already edited. **Claim uses (round 3 M2, bridge rule (5)):** every `-Ok`, `-Err`, `+Ok`, `+Err` and lone `Ok T`/`Err E` annotation in these areas whose subject is *Result-bound* or *legacy-shape* is rewritten here, by hand with `scan --kind claim-use` (N0a (n) is the entry number; stop at 25% over); *general-qualifier* uses (`corpus/qualifiers.sv`, `emit/qualifiers`, `print/retype_forms`, `check/qualifiers`) are left for N10b.
- *Acceptance:* the full check data and emit data green with **no use of the old provenance meaning of `Ok`/`Err`/`Errs` remaining in these areas except the general-qualifier uses of `Ok` (N10b) and the `Ok T | Thrown M`/`try` programs** (counted by the N0a hook, classes of (n)); no `result-bridge:claim-op` is reported in these areas; `salvo-backend-*/tests/codegen_tests.rs` goldens regenerated and every diff reviewed;
  examples regenerate and run on both backends.
- *Exit:* green.

#### N9d: `Result` sweep, run data; `Err`, `Errs` and the lowercase constructors removed (M)
- *Entry:* N9c.
- *Changes:* the same over crates/salvo-cli/tests/run (63 `Ok T | Err E`, 12 `Errs`, 9 third-arm, 4 lines of `Thrown` shapes with an `Err`, among them `implicit_parameters.sv:1317` (`Ok Int | Err Str | Thrown Str`, with `thrown("too long")`, `is Err | Thrown`, `got: Ok Int`, `o :: -Ok`) and `:1341`, rewritten **as one edit per program** by the rule of N9c) and the `ok(`/`err(` value forms (42 + 36 lines), **and the run-data claim uses of bridge rule (5), by the same rule as N9c**; expected outputs unchanged. **Then, in the last slice, the transitional items that mention `Err` go (review round 2 B2: not the `Ok` qualifier):**
  the provenance qualifiers `Err` and `Errs` (std.core.result), the dual meaning of `Err`, the lowercase constructors `ok(`/`err(`/`errs(` (U7 settled: UNION_TAGS §12.2), and bridge rules (1), (3) and (5) of N9a for `Err` (the `Err` side of the claim operations). **Stay until N10b:** the `Ok` qualifier, `known::OK_QUALIFIER`, the dual meaning of `Ok` (claim on a legacy `Ok T | Thrown M`, tag on a `Result`), the `Ok T | Thrown M` sets and every `try` program (`check_try` still builds them). `infer_provenance_arm` stays (N16b).
  A hook count of zero `Err`/`Errs`/`ok(`/`err(`/`errs(` old-form uses and zero `-Err`/`+Err` claim uses on a `Result`-bound or legacy-shape subject over the whole repository is the entry gate to the removal slice.
- *Acceptance:* every run program passes on both backends with the same stdout (stamps may miss, the type names changed); after the removal, `Err x` written as a bare qualifier on a legacy set is `union-set:none`; every `try` program still passes.
- *Exit:* green; the rows of section 10 marked "N9d" are gone.

#### N10a: `Throw` takes a row (M)
- *Entry:* N9d.
- *Changes:* `effect Throw<...M>` (lib/std/throw.sv:57); `[throw-row]`: covering by member subset (one type counts as a one-member set when it is a member type, otherwise the same type), one `Throw` per effect list (`[Throw<A>, Throw<B>]` is an error naming `[Throw<A | B>]`),
  a propagated throw is a rebuild site (N8b); `throw(message: ...M)` lifts a member or a free-union payload; linear rule unchanged. The two `Throw<Str | Int>`/`Throw<A | B | C>` sites (examples/throw-and-release/salvo/main.sv:95,
  run/throwing/throwing_fn_values_and_unions.sv:104) are rewritten (the first with a named union, Q21).
- *Acceptance:* check data `check/throws/throws.sv` rewritten, `named_unions/throw_rows.sv`; run `run/throwing/throwing_fn_values_and_unions.sv`, `e3_step_2_throw_and_try.sv`, `run/named_unions/throw_cover.sv`.
- *Exit:* green.

#### N10b: `try` gives a `Result`; `Thrown` retires (L)
- *Entry:* N10a.
- *Changes:* `check_try` (check.rs:24400) types `try { … }` as `Result<T, M>` (the thrown types join as a free union, the one join not over a named ceiling); `core_qualifier` for `Thrown` (:24477) removed; **the `Ok` qualifier (std.core.result), `known::OK_QUALIFIER` and the dual meaning of `Ok`, the `Ok T | Thrown M` sets and `core_qualifier(OK_QUALIFIER)` (:24402) are removed here, with `Thrown` (round 2 B2)**; Q21 (a body throwing `Str` and `Int` is an error asking for a named union);
  `?: throw(_)`; `known::THROWN_QUALIFIER` removed; bridge rules (1), (2), (3) and (5) of N9a for `Ok` removed (the `Ok` side of the claim operations); `Thrown`/`thrown(` retired in lib/std (throw.sv:73; test/property.sv:294; test/kinds.sv:49, :76, :111; args.sv:1804; test.test.sv:52, :67 move to `Result`).
- *Sweep (round 3 M2: the old spellings that outlive N9d are swept here, with a rewrite of the general-qualifier programs):* the survey's numbers re-measured by grep in round 3: `Thrown` 83 .sv lines (117 counting Rust test strings and docs), `is Thrown` 55 .sv lines, `thrown(` **1 construction in test data** (`implicit_parameters.sv:1322`, already swept by N9d with its shape), 1 std doc comment (throw.sv:81) and 1 docs line, **plus 3 lines that are a user function named `thrown`** (check/functions/recursion.sv:313, :317, :414: not the constructor, untouched; the rewrite must not match them, `verify` checks it); the *general-qualifier* uses of `Ok` (`corpus/qualifiers.sv`, `emit/qualifiers`, `print/retype_forms`, `check/qualifiers`, Qualifiers.md: the part of the 188 `: Ok <Type>` and 47 `-Ok`/`-Err` lines whose subject is not a `Result`, per N0a (n)) are rewritten to a **test-local `provenance qualifier Valid`** (name fixed in the notes, unique against std) before `Ok` the qualifier is removed; stop at 25% over N0a (n)'s numbers. Original counts: `try {` 7 std lines, 1 example, 16 check, 29 run, 19 emit, 5 docs lines; `Thrown` 9 std, 5 example, 3 check, 28 run, 20 emit; `thrown(` 4 sites (`nu_codemod rewrite throw`).
- *Acceptance:* check data `named_unions/try_result.sv` (collects members; Q21 error; `return try { … }`); run `run/throwing/*.sv` rewritten, `run/named_unions/try_roundtrip.sv` (`try` then `?: throw(_)`), `lib/std/test.test.sv`; emit `throwing/throw_try.sv` both backends.
- *Exit:* green; `Thrown` and `[throw-try]`'s `Thrown` text gone from LANGUAGE_SPEC.md.

### Stage F. Literal unions

#### N11a: literal unions are subsets of their base (M)
- *Entry:* N10b.
- *Changes:* `[literal-subset]`: a written literal set has the base type as its ceiling (no lookup), a named literal union names a subset of `Str`/`Int`/…, `s is "a" | "b"` narrows a `Str`, widening to the base is free; the qualified literal
  `Method."GET"` (N1 syntax) has the named subset's type and picks an overload; `"GET"` alone fits any union listing it (ambiguous across two as today); a body may declare functions but not `eq`/`hash`/`cmp`; a literal union flattens inside another
  union; mixed bases make one arm per base; a literal union is never a free-union member; `literal.rs` (`arm_lit`, `layout`, `mentions_lit`, `collapse_ty`, `runtime_arm`) keeps its job for the runtime form (literals collapse into the base). **Wire and host positions:** a literal subset is exempt from `union-wire:subset-not-yet` until N15a (it keeps today's unchecked decode; N4a2); this package does not change that.
- *Acceptance:* check data `named_unions/literals.sv`, `check/literals/*.sv` re-run; run `run/named_unions/literal_subset.sv` (both backends: runtime value is the base); `docs` corpus.
- *Exit:* green; byte-identical (a literal union was already its base at run time).

#### N11b: `Other` is a tag of a literal union (M)
- *Entry:* N11a (Q25 is settled; nothing to ask first).
- *Changes:* `[literal-other]`: `Other Str` is a tag; a written literal must be listed (`c("C")` stays an error, `Other "C"` is deliberate; **`Other "A"` where `"A"` is a listed literal is refused statically, `literal-other:listed`, because classification is by value: the value would be the `"A"` arm and `is Other` false, so a deliberate `Other` that silently is not `Other` is not accepted**), a non-literal `Str` lifts into the union classified by value (one comparison per listed literal), `is Other` decided by value;
  `lib/std/core/other.sv` removed with `other(…)` and the qualifier; `modules/aws/codegen/.../Generator.java` (:751, :758, :763, :805) emits `Other Str` as a tag arm and **the 42 generated literal unions plus their 60 optional uses regenerate**;
  the checker's `"Other"` special case (check.rs:41436, a claim named `Other` over a base) removed; `region(s: Str)`-style `other(s)` boilerplate (modules/aws) deleted.
- *Sweep:* `Other` 2 std lines, 41 modules lines, 18 check lines in 6 files, 4 run lines; **the inline Rust strings that write `Other Str` (`literal_tests.rs:23`, `carry_tests.rs:312`, `parser_tests.rs:2838`, 4 in core tests, 4 in cli tests) and the docs that write `Other Str` (13 `.md` lines)**. Documents: the `docs/language` literal and qualifier pages and `Unions.md`.
- *Acceptance:* check data `named_unions/other.sv` (typo protection kept for written literals; non-literal `Str` accepted; **`Other "A"` with `"A"` listed refused, `literal-other:listed`**), `check/literals` rewritten; run `run/named_unions/other_tag.sv` (both backends); `bash modules/aws/check.sh`.
- *Exit:* green; golden diffs: modules/aws generated trees (listed).

### Stage G. IR and the emitters

#### N12: the IR gets union tables; the emitters read them; output unchanged (L)
- *Entry:* N11b.
- *Changes:* T4, T6: `salvo-core/src/ir` gains `IrUnion` (named union instance: key, arguments, arms with tag, payload type, `?` mark, unit flag, recursion flag) and `IrFreeUnion` (canonical member set), built from the checker's
  `Ty::Subset`/`Ty::Free` in `ir/build/decls.rs` and `erased.rs`; `MakeUnion`, `ArmTest`, `WrapUnion`, `Rewrap` name arms by `(union, arm)` as well as position; the message union of an actor effect (`Symbols.message_arms`) is an `IrUnion`;
  `salvo dump --phase generate-ir` prints the tables in a **new section** after the existing output, and prints the `(union, arm)` names of `MakeUnion`/`ArmTest`/`Rewrap` only for unions that have a table, so the existing IR dump snapshots do not change (a snapshot that does change is listed in the notes with its diff); both emitters are changed to **read the tables but keep emitting the positional output** (`UnionN` by arity from the table's arm order). `[tag-erasure]`'s wrapper-on-clash is computed from the table.
- **The representation flag (round 3 M1).** N12 computes `positional_only` **per declaration**, not per instance: a generic union declaration, with all its instances and every subset of its ceiling, is one unit, because Rust generics are real generics (`fn f<T, E>(r: Result<T, E>)` is one Rust function for every instance, so the instances cannot differ in representation; T4 already makes a subset share its ceiling's). The flag is **transitive**; a declaration is `positional_only` when **any** of its instances: (a) occurs, at any depth of the type, under `Mut` or a lend anywhere in the IR: a `Mut` local or parameter, a `Mut` element access into a container (`for x in mut xs` yields `&mut Number`; `Mut List<Number>` puts `Number` under `Mut`), a narrowed write through a `Mut` place (the "narrowed-local-writes" cases), a generic `Mut T` instantiated with it; (b) is the payload of an arm of a declaration that has an arm payload with `Mut`, or that is itself `positional_only` through (a) (narrowing yields `Mut payload`); (c) crosses a host function signature or a hand-written host file, directly or inside a struct, container, `Result` or `Option` instance that does. N12 iterates to a fixpoint, stores the flag on the declaration's `IrUnion`s, and **lists the `positional_only` declarations beside `m`** (count `p`, in `notes/NU-12-positional.txt`). A nested union stays an ordinary value inside an enum. (`value_arms()` calls in the emitters, ~100, are replaced by table reads: `grep -rn 'value_arms()' crates/salvo-backend-*` is empty).
- *Acceptance:* `crates/salvo-core/tests/ir_union_tests.rs` (new: tables for std's `Number`, `Result<Int, A | B>`, `Option<Int>`, a recursive union, an actor message union; **the flag: `Number` not flagged; a test-local generic union with two instances, one of them under `Mut`, flagged for both; a union reached only through `Mut List<U>`; a union that is the payload of an arm of a flagged union; a union inside a struct that a host function takes; std's `Work` and the streams entries flagged**); dump snapshots `crates/salvo-core/tests/snapshots` (new ones only; the existing IR dump snapshots are unchanged, by the dump rule above).
- *Also:* the exit records the number `m` of programs whose IR holds a projection-rooted or mixed union, names them, **lists the `positional_only` declarations (`p`)**, and confirms that std holds no projection-rooted or mixed union (N13a1 depends on it).
- *Exit:* green; **generated code byte-identical on both backends over std, tests, examples and `modules/aws`** (all stamps hit; `lib/platform` unchanged).

#### N13a1: Rust, an enum per named union and instantiation; owned and read-only forms (L)
- *Entry:* N12. Its exit named the programs whose IR holds a projection-arm or mixed union (count `m`) and confirmed std holds none; if std holds one, stop and split it into N13b first.
- *Changes:* `[rs-union-enum]` (new, BACKEND_SPEC.rust.md): each `IrUnion` becomes `enum Number { Int(i32), Long(i64), … }` with the arm as a variant (an auto-tagged arm holds the value, a unit arm none; the variant is named by the tag, R5); instances of generic unions are generic enums
  (`Result<T, E>`); derives and `Clone` per the struct rules, **and the `Lent`, `Own` and `LentMut` impls that `union_lent_impls` (emit.rs:335) generates for `UnionN` today, since generic std functions take `T: crate::lent::Own` (`lib/platform/std/core/set.sv.rs:132`) and an enum bound to a generic `T` fails `rustc` without them (round 4 m1)**; construction, test, narrow, `Rewrap` by tag, subset `match` with `unreachable!()` (`convert_union` body.rs:3980, `convert_union_by` :3989, `rewrap` :4092, `test_code` :4343, `narrow` :4582,
  `into_union` :7331, decls.rs, paths.rs); `generate_unions_file` (emit.rs:231) keeps serving the legacy unions only; Rust `Union` runtime codecs (`wire` feature) generated per enum for the owned case.
  **This package converts a declaration to an enum only when N12's `positional_only` flag is false for it** (per declaration, transitive: a `Mut` or lend anywhere, `Mut` under containers, narrowed writes, generic `Mut T`, arm payloads, host signatures through structs; the definition is N12's); every `positional_only` declaration keeps its positional `UnionN` on Rust, **all instances of it together**, until N13a2 (section 10). The emitter **asserts** that an enum-represented union never reaches a `Mut`, lend or host path: a violation is an internal error naming the union, not wrong code (a Rust unit test builds such an IR by hand and expects the error). **A subset shares its ceiling's representation** (T4). A `Rewrap` between two tabled unions, one enum and one positional, is an arm-by-tag match; **where the positional side is a legacy `Ty::Union` (no table, no tags) the `Rewrap` carries T9's arm-by-type map, computed in core**. Within the converted unions a **kept (read-only) union parameter**, a borrow today (`pub fn eq__Number_Number_(a: &crate::unions::Union4<…>, …)`, [rs-opt-borrow]), is `&Enum`.
  **What stays refused until N13b:** a union with a **projection root** (`Str in xs` arms, root-generic unions, Q29) or a **mixed** arm shape, with `rs-union-enum:borrowed-not-yet`; the tests that need it (at most `m`, listed in the notes by name, fixed in advance from N12's list) are marked
  `// BACKENDS: kotlin` with the reason. **No std function uses one**, so std needs no marker.
- *Acceptance:* **the declarations that must convert are named in advance: `Number`, a test-local `Json`-shaped union (`Json` is not a std union), a test-local tagged union and a test-local generic union with two instances that no `Mut` path reaches** (std has no `Mut … Number`, `Mut … Result` or `Mut … Json`, grep round 4, so `Number` and `Result` convert); the exit lists every declaration that became an enum and every one that stayed positional with the reason, **and states which std declarations ended flagged (clause (a) flags `Number` for `Mut List<Number>`, so the list decides what must convert)**. **A narrowed write on an owned enum local** (`if n is Int { n++ }`, the "narrowed-local-writes" model: the write goes to the variable; the local is not a `Mut` place, so it is unflagged and the emitter must support it) is in `rust_enum_boundary.sv`. **The Rust boundary matrix** (`run/named_unions/rust_enum_boundary.sv`, Rust, plus the same program on Kotlin for parity), for each converted declaration: a kept parameter, a struct field, a `List` element, a value bound to a generic `T`, and the enum/positional boundaries in both directions (a function taking an enum union and passing its value as a positional union of another ceiling by `::`, and the reverse; a struct holding both); **a generic union with one instance under `Mut` stays positional for every instance** (the other instance is also positional and still compiles); `run/named_unions/bridge_legacy.sv` (N4a1) is green on Rust with `Number` converted, covering the legacy side's by-type `Rewrap`. Emit data `crates/salvo-backend-rust/tests/emit/unions/enums.sv`, `named.sv`, `baseline.sv`, `narrow_several_arms.sv`, `over.sv` rewritten to the enum spelling; `codegen_tests.rs` goldens; **the run data green on Rust except the `m` named programs**; each std function family that takes a kept union (`eq`, `hash`, `to_str` over `Number`, `Result` helpers) is named in the exit with the form it uses.
- *Exit:* green; golden diffs: every Rust output that mentions a converted union (regenerated after review); **Kotlin output byte-identical**; the list of unions still positional (for N13a2).

#### N13a2: Rust, `Mut` and host unions; the Rust host files (L)
- *Entry:* N13a1.
- *Changes:* a `Mut` union is `&mut Enum`; an arm payload with `Mut` is a variant holding `&'a mut T` (std's `runtime/streams` unions); **`Mut(Subset)` stops lowering to `Mut P | Mut Q`** (the N5c1 transition ends on Rust), `own_borrowed_union` :4573, `borrowable_union` :4449, `union_read` :4429,
  `is_mut_borrow_union` :1004 and `kept_union` (mod.rs:755) are rewritten for enums (simpler than the union-of-borrows they replace); `lend_union` for a plain union is `&mut Enum`.
  **The Rust host files move with the types they mirror (review B2):** `lib/platform/std/fs/host.rs` (31 lines of `Union7`), `net.rs` (9), `runtime.rs`, `runtime/streams.rs` and `crates/salvo-backend-rust/runtime/lent.rs` (3 lines) are rewritten against the generated enums here, not in N15b;
  `lib/platform` is regenerated for Rust. Naming of the generated types in the host ABI: U11. The `positional_only` declarations N13a1 left positional become enums, and N13a1's assertion and the §10 row go: after this package no union reaches a `Mut`, lend or host path as a positional `UnionN` except the legacy ones.
- *Acceptance:* emit data of the `Mut` and host unions on Rust; **the whole run data green on Rust except the `m` named programs** (the whole `run/unions`, `run/named_unions`, std tests, `run/files/*`, `run/network/*` included), `run/named_unions/mut_union.sv` including the subset-of-a-larger-ceiling case (N5c1, M4) on the enum lowering; each std function family that takes a `Mut` union (`Work`, the streams entries) is named in the exit with the form it uses.
- *Exit:* green; golden diffs: every remaining Rust output that mentions a union; **Kotlin output byte-identical**; no positional `UnionN` on Rust except legacy unions.

#### N13b: Rust, projection-rooted, lent and mixed unions (L)
- *Entry:* N13a2.
- *Changes:* a union with a projection root or a mixed shape is an enum with a root parameter (Q29), borrowed as `&Shape` / `&mut Shape`, not a union of references; `lent.rs` (20 fns), `slots.rs` (15), `views.rs`, `generic_proj.rs` (9), `mixed.rs` (all 12 fns, 336 lines),
  `body.rs` `lend_union` :6174, `lend_union_by_value` :6098, runtime `lent.rs`; `union_lent_impls` (emit.rs:335) deleted; the `[generic-union-span]` code (`lend_nested`, `bind_type_vars`) deleted.
- *Acceptance:* emit `rust/tests/emit/types/mixed_unions.sv`, `lent_*` files, `run/named_unions/borrowed_unions.sv`, `run/regressions/*` that borrow unions; `crates/salvo-backend-rust/tests/lent_tests.rs`; the `m` programs of N13a1 pass on Rust.
- *Exit:* green; `rs-union-enum:borrowed-not-yet` removed; the `// BACKENDS: kotlin` markers of N13a1 removed.

#### N13c: Rust, free-union enums, recursion boxing, nested `Option` (M)
- *Entry:* N13b.
- *Changes:* one enum per distinct free-union member set, named from the canonical set, in one shared module (`__unions` of the program, shared by std and the user); rebuild at widening (`Rewrap` over member sets, with the nested payload conversion of N8b); recursion boxed
  (`Box<Expr>`, `Option<Box<Expr>>` for `Expr?`; fixes ROADMAP's E0072 "Recursive types"); `Option<Option<T>>` native, `option:nested-not-yet` lifted on Rust.
- *Acceptance:* emit `unions/free.sv`, `unions/recursive.sv`; run `run/named_unions/free_union_rust.sv`, `recursive_union.sv` (Rust only until N14a, marked `// BACKENDS: rust`, Kotlin loudly refusing), `nested_option.sv` on Rust (marked `// BACKENDS: rust` until N14b; Kotlin refuses with
  `option:nested-not-yet`); ROADMAP "Recursive types" entry removed.
- *Exit:* green.

#### N14a: Kotlin, sealed interfaces with nested arm classes; the Kotlin host files (L)
- *Entry:* N13c (the table work is shared; the packages are independent in code and run serially).
- *Changes:* `[kt-union-class]`: `sealed interface Number { class Int(val value: kotlin.Int) : Number … }` per named union (generic where the union is), every arm its own class (Q20), a unit arm an `object`; construction, `is` tests, narrowing, `Rewrap` by tag, subset `when` with `else -> throw`;
  `union_arm` (ir_emit/mod.rs:638), `rewrap` :2626, `test_code` :2818, boundary.rs, actors.rs, skeletons.rs; the Kotlin `UnionN` generator (emit.rs:128) serves the legacy unions only until N17b.
  **The Kotlin host files move with the types they mirror (review B2):** `lib/platform/std/fs/host.kt` (35 lines of `Union7`), `net.kt` (9), the union uses in `runtime.kt` and `runtime/streams.kt` are rewritten against the generated classes here, not in N15b; `lib/platform` is regenerated for Kotlin.
- *Acceptance:* emit `kotlin/tests/emit/unions/baseline.sv`, `named.sv`, `wrappers.sv`, `tags.sv`; run data for all unions on both backends (the whole `run/unions`, `run/named_unions`, `run/files/*`, `run/network/*`); the Kotlin side of `recursive_union.sv` now runs (the `// BACKENDS: rust` marker is removed).
- *Exit:* green; golden diffs: Kotlin outputs mentioning unions; Rust byte-identical.

#### N14b: Kotlin, the `Option` encoding, free unions, host files returning raw `T?`, `None` as `Unit` (L)
- *Entry:* N14a.
- *Changes:* `[kt-option-box]`: runtime `option.kt` (`SomeBox`, `some`, `unsome`); where the static type is `X?` with `X` known not to be an `Option` the Kotlin type is `X?` and nothing changes; for a type variable or nested `Option` the Kotlin type is `Any?`,
  built with `some(v)`, read with `unsome(x)` (decided on the resolved type after substitution); free unions are the member's own object, tested with `is`; hand-written host files that return a generic `T?` raw are rewritten to build with `some(…)`:
  lib/platform/std/core/{list,deque,map,sorted,set,bytes}.kt and runtime.kt (`slotTake`), runtime/streams.kt; a host function with a nested or type-variable optional in its signature is refused by the ABI generator (abi.rs:162, `[kt-host-abi]`); `option:nested-not-yet` removed;
  the Kotlin runtime audit of collections that refuse `null`. **`None` as a return type (review minor, NAMED_UNIONS.md 9.1):** a function whose declared return type is `None` returns Kotlin `Unit`, which is a separate case from `None` as an arm (`null`); the emitter and the
  ABI generator treat it explicitly, and a function returning `Result<None, E>` or `None?` is built with the rules above.
- *Acceptance:* run `run/named_unions/nested_option.sv` on both backends (the `// BACKENDS: rust` marker of N13c removed), `run/collections/*` re-run, a new `run/named_unions/option_generic.sv` (`first<T>` over `List<Int?>`),
  `run/named_unions/option_host.sv` (**a `Result<Int?, E>` through std's host-backed collections and `runtime/streams`, checked on both backends, covering the Rust `lent.rs` and `runtime/streams` producers too**), `run/named_unions/none_unit.sv` (a `-> None` function, a `Result<None, E>`, `None?`); emit `kotlin/tests/emit/unions/option.sv`.
- *Exit:* green; golden diffs: Kotlin generic `T?` code (listed); non-generic optionals byte-identical.

#### N15a: wire by tag name; subset checks at decode and host results (L)
- *Entry:* N14b. U4 is decided.
- *Changes:* `[union-wire]`: a named union is encoded by tag name, a free union by member qualified name (`canonical_ty` wire.rs:369 hashes the tag names so the protocol hash changes; `wire_blocker_at` :97); the codecs of both backends
  (`runtime/wire.rs`, `runtime/wire.kt`, the generated `Union*Codec` and enum codecs); a decoded value whose type is a subset is checked against the subset and fails as a decode error otherwise; a host function's result is checked likewise (abi.rs boundary checks);
  **`union-wire:subset-not-yet` of N4a2 is lifted, and the literal-subset exemption with it: a literal subset is checked at decode from here (round 2 M3)**; a nested `Option` is encoded by tag name (`Some`, `None`), `None` is plain `null` and `Some v` the bare value when not nested (U4); **`Some v` is tagged by name whenever the payload type can itself encode `null` (`None`, or an `Option`), as for a nested option, so `Option<None>` / `None?` encodes by tag name (`Some` wrapping the payload's `null`, `None` as `null`) and cannot be confused with the outer `None`** (round 4 m7); actor message unions encode by send-member name (T6).
- *Acceptance:* `crates/salvo-core/tests/wire_tests.rs` rewritten (pins of N0a(g) replaced); run `run/network/*.sv` and `run/actors/*` remote cases on both backends; emit `kotlin/tests/emit/wire/codecs.sv`; a new `run/named_unions/wire_subset.sv` (decoding a value outside the subset fails; a subset in an actor message works; **a literal subset in a message rejects a string outside it**; **a one-arm subset in a message (`Result.Ok Int`, written with R6 and given its full type where the message position has nothing to infer from) and `Option<None>` / `None?` round-trip, by tag name**). Documents: the wire page of `docs/language`.
- *Exit:* green; the protocol hashes changed and the change is recorded in COMPLETED.md.

#### N15b: platform regeneration, `modules/aws` glue, what the host rewrites left (S)
- *Entry:* N15a.
- *Changes:* the hand-written host files already moved with N13a2 and N14a; what remains is `lib/platform/**` regenerated for both backends and checked clean, `modules/aws` hand-kept glue and `rsToSdk`/`rsFromSdk` adjusted only for their union types, any host
  file a grep finds still naming a `UnionN` for a named union, and `[kt-host-abi]` text.
- *Acceptance:* the whole suite on both backends; `bash modules/aws/check.sh`; `crates/salvo-cli/tests/platform_tests.rs`; run `run/files/*`, `run/network/*`.
- *Exit:* green; a `lib/platform` tree with no `Union` positional generator file left except the legacy unions.

### Stage H. std migration of the rest

#### N16a: iterators: `next` returns `T?`; the old `Emitted`/`Finished` protocol coexists (L)
- *Entry:* N15b. U2 and U16 are decided: `iter fn countdown(from: Int) -> Int` declares the element type and the compiler builds `next`'s `Int?`; an `iter fn` yielding optionals is `-> Int?`.
- *Changes (review B1: no flip without its sweep):* `for` and `iter fn` read an `Option` (`emitted_arm_ty` check.rs:50759 and its seven callers, `PassDriver.emitted_arm` :36822, :37245, ir/build/body/exprs.rs:3461-3494, desugar.rs:838-849, unique_shape.rs:117-122);
  std's iterators (34 sites in array, buffer, bytes, deque, index, iterator, list, map, range, seq, set, sorted, string, stream: `Emitted (T in ?l) | Finished` becomes `(T in ?l)?`, a sequence of optionals now `T??`) migrate; `lib/platform` regenerated.
  **The old protocol coexists, as listed transitional items (section 10, old spelling kept, removal N16b):** `for` and `iter fn` also accept a legacy `Emitted T | Finished` `next` result (the checker's `emitted_arm_ty` reads both shapes), the `Emitted` provenance qualifier, the `Finished` struct and the
  lowercase `emitted(`/`finished(` constructors (200 + 232 sites) stay until N16b. The programs that call a std iterator's `next()` directly and match the old arms (counted by N0a's hook, `notes/NU-0-next.txt`) are rewritten **here** by hand, since std's `next` now returns `T?`.
- *Acceptance:* std tests (`list.test.sv`, `seq.test.sv`, `range.test.sv`, …) green; check data `named_unions/iterators.sv` (both protocols); run `run/iteration/*` unchanged and `run/named_unions/iter_option.sv` (both backends; **includes an iterator over `List<Int?>` with a `None` element in the middle: the loop must not stop there, which is the nested-optional encoding N16a relies on**); examples keep their old form for N16b.
- *Exit:* green; golden diffs: std's iterator code (lib/platform regenerated).

#### N16b: iterator sweep; the old protocol and `infer_provenance_arm` removed (L)
- *Entry:* N16a.
- *Changes:* `nu_codemod rewrite iter` over crates/salvo-core/tests/check (86 type sites, 118 `Emitted` lines, 91 `Finished`, 106 `finished(`), crates/salvo-cli/tests/run (91 type sites, 124 `Emitted` lines, 147 `finished(`), both backends' emit data (57 type sites, 76 `Emitted`, 101 `finished(`),
  print pairs, corpus (2), inline Rust strings (21), the `Emitted`/`Finished` fixtures of `desugar` tests, `examples/` (6 iterator types) with regenerated output, docs fences and pages (Iterators.md); hand review of `Emitted None | Finished` and projection payloads; **the codemod refuses `emitted(x)` to `x` where the element type is `None` or an optional (`emitted(None)` would become the outer `None`, the end); grep finds none in `.sv` data, so the count is 0**. About 260 type sites by three slices
  (check, run, the rest), each committed green with the old protocol still alive. **Last slice:** the legacy `Emitted` provenance qualifier, the `Finished` struct, `emitted(`/`finished(`, `known::EMITTED_QUALIFIER`/`FINISHED_STRUCT`, `emitted_arm_ty`'s legacy arm, **`infer_provenance_arm` and `[qual-arm-infer]`
  (the last user is gone: review M11), `core_qualifier`** are removed; the generated `UnionN` for `Emitted | Finished` stops; the Rust and Kotlin generators serve whatever legacy unions remain.
- *Acceptance:* the whole suite on both backends; the N0a hook counts zero old-protocol uses; emit goldens reviewed; examples regenerate and run on both backends.
- *Exit:* green; the rows of section 10 marked "N16b" are gone; **the inventory N17b needs exists in the notes (round 4 m9): every `union_of(` caller (73 sites in `crates/salvo-core/src` by grep, round 4) and every direct `Ty::Union(` construction (17: `join_union`, `mk_union`, `unify_union_arms`, comptime, tuple and pick code), each with the package that made it produce `Subset` or `Free` (or the one that still must). N17a's exit finishes the list.**

#### N17a: std's remaining anonymous unions (M)
- *Entry:* N16b.
- *Changes:* std's anonymous sets (the five of N0c slice 0), **declared ahead and unexported in N0c**, are retargeted here: they are exported where a signature needs it, the `None` ones (`RunActor | RunTask | Retire | None`, `PeerHello | PeerGone | PeerIntro | None`) become `Option` of them (N7a), and the `Mut` ones carry their `Mut` (N5c1): (`Sent | Dead | Full | Remote` runtime.sv:726, :879; `RunActor | RunTask | Retire | None` runtime.sv:747, :1000; net.sv:758 `PeerHello | PeerGone | PeerIntro | None`; the `OutEntry` twin of the N5c1 `InEntry` union, runtime/streams.sv:226, :240);
  `Work`/`WaitStep` (runtime.sv:648, :714) kept with the two ambiguous sets qualified in N7a; std's `net.sv` `Ok None | Err NetError` payloads re-read; `lib/platform` regenerated (byte-identical where the declarations change nothing).
- *Acceptance:* the whole suite on both backends; `bash modules/aws/check.sh`; std tests; run `run/network/*`.
- *Exit:* green; std has no anonymous union set that no named union holds.

#### N17b: legacy `Ty::Union` deleted; the positional generators go (L)
- *Entry:* N17a. Every section 10 row with the legacy variant is already gone.
- *Changes:* **`Ty::Union` is deleted** (what is left of the legacy variant fails to compile; the inventory of N16b's exit lists every producer and its package, so this is a deletion and not a design step), `Symbols`/`KnownKind` cleanup, the bridging rule of T9, the Rust and Kotlin positional `UnionN` generators (`generate_unions_file` in both) and their generated files deleted
  (`lib/platform/salvo/unions.sv.rs`, `lib/platform/salvo/unions/Union{2..7}{,Codec}.sv.kt`); `[tag-ir]`/`[tag-erasure]` removed with `erase`'s wrapper-on-clash; `lib/platform` regenerated; `ty_union_gate.rs` and `ty_union_allow.txt` deleted.
- *Grep checks:* `grep -rn 'Ty::Union\b' crates` is empty; `grep -rn 'generate_unions_file' crates` is empty.
- *Acceptance:* the whole suite on both backends; `bash modules/aws/check.sh`; std tests; run `run/named_unions/*`.
- *Exit:* green; the generated `lib/platform/salvo/unions` directory and `lib/platform/salvo/unions.sv.rs` are gone.

### Stage I. Tooling and retirement

#### N19: tooling: formatter, LSP, TextMate grammar, VS Code (M)
- *Entry:* N17b. U5 is decided (follow the existing union printing; hover shows `Number.Int | Long`; completion bare when unique, qualified otherwise).
- *Changes:* the formatter's final spellings (`?Err`, `...E`, `Number.Int | Long`, `Method."GET"`, line breaks inside declarations; print.rs:2846-2906); LSP hover (shows the ceiling and the subset, the tags of a union, `?` marks), completion of tags (bare when unique, qualified otherwise) and rename of tags (lsp.rs, site.rs, docs.rs;
  the `DeclAt::Tag` paths removed with N3); the TextMate grammar (`salvo lang tm-grammar`, lang.rs:336; the `tag` word removed from lang.rs:752; the `?` prefix) and `vscode/syntaxes/salvo.tmLanguage.json`; the `.vsix` rebuilt only if the user asks.
- *Acceptance:* `crates/salvo-cli/tests/lsp_tests.rs` (hover, completion, rename cases added), `fmt_tests.rs`, `keywords_are_fully_categorized`. *Exit:* green.

#### N20: retirement (S)
- *Entry:* N19.
- *Changes:* `README.md` (lines 13, 115, 121, 172, 297) rewritten; a last consistency read of `docs/language`, LANGUAGE_SPEC.md and the backend specs for stale labels (every package retagged its own); delete `crates/salvo-syntax/examples/nu_codemod.rs`; remove every remaining transitional item of section 10 (the list must be empty); a fresh nextest (`SALVO_E2E_FRESH=1`), `bash modules/aws/check.sh`, examples regenerated, the demo's diagnostics counted;
  move this plan, NAMED_UNIONS.md, UNION_TAGS.md and UNION_REPR.md into COMPLETED.md ("Design record: named unions": decision log entry, milestone history, every option explored and abandoned, defects found, test inventory, gotchas), what is still open into ROADMAP.md,
  the rules into LANGUAGE_SPEC.md and the backend specs; delete the four files (AGENTS.md "A finished project's working document is retired"); AGENTS.md's documentation map updated; `tmp/` emptied.
- *Exit:* green; the four documents gone, ROADMAP.md and COMPLETED.md consistent (nothing in both).

## 9. Dependency graph and lanes

```
N0a -> N0b -> N0c -> N1 -> N2a -> N2b -> N3 -> N4a1 -> N4a2 -> N4b -> N5a -> N5b -> N5c1 -> N5c2 -> N6a1 -> N6a2 -> N6b -> N6c
   -> N7a -> N7b -> N7c -> N8a -> N8b -> N8c -> N9a -> N9b -> N9c -> N9d -> N10a -> N10b -> N11a -> N11b
   -> N12 -> N13a1 -> N13a2 -> N13b -> N13c -> N14a -> N14b -> N15a -> N15b
   -> N16a -> N16b -> N17a -> N17b -> N19 -> N20
```

- **There is no N18:** the numbering of earlier revisions is kept (round 1 M7 deleted N18a to N18c); the stage-I packages are N19 and N20.
- **Everything runs serially.** `target/` is 12 GiB and the disk is 92% full (23 GiB free), so a second worktree with its own
  `CARGO_TARGET_DIR` does not fit, as in Phase 1. The orchestrator checks `df -h .` before each package and stops below 20 GiB.
- **Why this order, where it departs from the user's rough order.** (1) The declare-ahead sweep (N0c) comes first because it is the one
  thing that can be done with no behaviour change and it makes N4a2's "no ceiling is an error" land on programs that already have a
  ceiling. (2) `Result` (N9) comes **before** `try`/`Throw` rows (N10) although the user's list puts std migration last: `try` returns a
  `Result`, so `Result` has to exist, and its row parameter needs N8. (3) The iterator migration (N16) comes **after** the emitters
  (N13, N14): `T?` iterators of optionals are `T??`, which needs the nested `Option` on both backends. (4) The IR tables (N12) come
  before both emitters and change nothing on their own, so the emitter packages can each be reviewed against byte-identical Kotlin
  or Rust output. (5) The checker stage keeps the emitters on positional unions (T4), so the run data proves behaviour at every step
  of stages C to F.
- **Could run in parallel on a bigger disk** (nothing is parallelised in this plan): N0b with N0a (different code); N1 with N0c (parser against test data); N9c and N9d after N9b; N13a1 to N13c with N14a, N14b (Rust against Kotlin, after N12, both reading the same tables). Serial on `check.rs`: every package of stages C to F and N16a. Serial on parser.rs: N1 then N3. Serial on `ir_emit/body.rs` (Rust): N13a1, N13a2, N13b, N13c.
- **Rows added before a package starts:** a package whose sweep count exceeds the plan's by more than 25% is split by area, and the
  orchestrator adds the rows to this graph and to section 14 **before** the package starts; no package starts without its row.

## 10. Transitional list

Every temporary workaround, the package that introduces it and the one that removes it. N20's gate is that this table is empty. U16 is decided (a): an internal transitional path may keep an old spelling compiling between packages, as long as a named later package removes it and it is listed here. The last column marks those rows ("old spelling") so that each one's removal package stays explicit; the other rows are delayed refusals or internal paths that keep no old spelling (T10).

| Workaround | Introduced | Removed | Old user spelling kept? |
|---|---|---|---|
| `SALVO_NU_LIST` listing hook (env-gated; reads `union_ceilings` from N2b) | N0a | N20 | no |
| The codemod example `nu_codemod.rs` | N0b | N20 | no |
| `pins_today.sv` pins: each flip package rewrites the pin it flips | N0a | N20 (the file is deleted when every pin is rewritten or moved) | no |
| `union-decl:not-yet` (declarations with tags, `?` arms, rows) | N1 | N2b (declarations); uses stay refused until N3 and N8a | no |
| `tag-leading-dot:not-yet` / `union-row:not-yet` / `literal-qualified:not-yet` | N1 | N3 / N8a / N11a | no |
| Debug switch `SALVO_NU_SUBSET_ALL` (declared unions lowered as `Subset`, erased back) | N2a | N4a1 | no |
| `ty_union_gate.rs` and `ty_union_allow.txt` (the source-grep gate on `Ty::Union(` matches) | N2a | N17b | no |
| Legacy `Ty::Union` as a live variant (no ceiling): the sets the lookup does not cover yet, rows below | N2a | N17b (deleted) | no |
| ... sets with a `None` arm and optionals, flat (T3; `Json?` stays flat) | N4a2 | N7a | no (today's behaviour) |
| ... literal-only sets | N4a2 | N11a | no (today's behaviour) |
| ... declarations and sets with a named-union arm (`Json \| Str`; `Ty::union_of` still flattens) | N4a1, N4a2 | N5a | no (today's behaviour) |
| ... claim-only and type-variable arms | N4a2 | N5b | no (today's behaviour) |
| ... sets with a `Mut` arm (`Mut A \| Mut B`, 117 sites; std's runtime/streams.sv:187, :188, :226, :240); their claim-stripped sets are reported by `declare`, not declared (round 2 B1) | N4a2 | N5c1 | no (today's behaviour) |
| ... sets with an arm that has no plain type name or colliding constructors (R5): hand-written tagged declarations from the `r5-untaggable` list (30 print sites, 2 `List<Int>` sets, N0b's count); projection arms N5c2 | N4a2 | N4a2 (hand-tagged), N5c2 | no |
| ... legacy sets whose arms are `Ty::Tagged` (`Good Int \| Bad Str` before it has a ceiling; T1) | N3 | N4a2 | no (today's path) |
| ... `Key?` with `Key = Json \| Str` flattens into the legacy union as today; no `Subset` is built from it (T3) | N4a1 | N5a | no (today's behaviour) |
| std's anonymous sets (five distinct, N0c slice 0 re-greps) declared ahead as unexported plain unions (their `None` and `Mut` forms stay legacy rows above); N17a retargets and exports | N0c | N17a | no |
| ... projection and dependent-claim arms | N4a2 | N5c2 | no (today's behaviour) |
| ... `Thrown` sets | N4a2 | N10b (the flip and its sweep are one package) | no |
| ... `Other` sets | N4a2 | N11b (the flip and its sweep are one package) | no |
| ... `End` sets (std's 11 stream sites) | N4a2 | N9b | no |
| ... provenance sets that do not resolve to a generic union: `Ok\|Err\|third arm`, `Ok\|Err\|Thrown`, `Errs` | N4a2 | N9d | old spelling |
| ... `Ok T \| Thrown M` sets, `thrown(` and `is Thrown` (kept old spellings; except in the `Ok\|Err\|Thrown` shapes, where N9c (check data) and N9d (run data) rewrite them with the shape), and every `try` program (`check_try` builds them through `core_qualifier(OK_QUALIFIER)`) | N4a2 (sets), Phase 1 (`thrown(`, `is Thrown`) | N10b | old spelling |
| Claim uses of `Ok`/`Err` (`-Ok`, `-Err`, `+Ok`, `+Err`, a written lone `Ok T`/`Err E`) on legacy values; refused on a `Result` subject (`result-bridge:claim-op`); the *general-qualifier* programs keep `Ok` as a claim until N10b rewrites them to a test-local qualifier (round 3 M2) | N9a | N9d (`Err` side, and the `Ok` uses whose subject is Result-bound or a legacy shape), N10b (the rest) | old spelling |
| The dual meaning of the name `Err` (qualifier on a legacy set, tag on a `Result` subset) and the qualifiers `Err`, `Errs` | N9a | N9d | old spelling |
| The dual meaning of the name `Ok` and the qualifier `Ok`, `known::OK_QUALIFIER` (round 2 B2: `try` still needs them) | N9a | N10b | old spelling |
| The lowercase constructors `ok(`, `err(`, `errs(` | Phase 1 | N9d | old spelling |
| The four bridge rules for values built with old constructors reaching a `Result` (N9a M1, M2): (1) claim-carrying value lifts into the same-tag arm; (2) `is Ok`/`is Err` tag tests on `Result` and claim tests on legacy sets; (3) `Result` into a legacy provenance set refused (`result-bridge:into-legacy`); (5) claim operations refused on a `Result` subject (`result-bridge:claim-op`). **Rule (4), `?:`/`?.` pick the marked arm, is permanent behaviour and not in this row (round 4 m4)** | N9a | N9d (rules (1), (3), (5) for `Err`), N10b (rules (1), (2), (3), (5) for `Ok`) | old spelling |
| `for` and `iter fn` accepting a legacy `Emitted T \| Finished` result; the `Emitted` qualifier, the `Finished` struct, `emitted(`/`finished(` | N16a | N16b | old spelling |
| `infer_provenance_arm`, `[qual-arm-infer]`, `core_qualifier`, the `known.rs` constants of the retired names (they serve the rows above and `Thrown`/`Other`; `OK_QUALIFIER` and `THROWN_QUALIFIER` go with their last user `check_try` in N10b, `EMITTED_QUALIFIER` and `FINISHED_STRUCT` in N16b) | Phase 1 | N10b / N16b | old spelling (serves the rows above) |
| The disjointness and untagged-variable checks apply only to declarations that use a tag, a `?` arm or a row; every other declaration is checked from N5b (replaces review-1's `legacy-claim-arms` flag) | N2b | N5b | no (a new refusal applied late; no removed spelling is accepted) |
| The bridging rule between `Subset` and legacy `Ty::Union` (T9: arm-by-type `Rewrap`) | N4a1 | N17b | no |
| `union-wire:subset-not-yet` (a named-union subset in a wire or host position is refused) | N4a2 | N15a | no |
| Literal subsets exempt from `union-wire:subset-not-yet`: they keep today's unchecked decode (the 42 aws literal unions and every literal union in a message) | N4a2 | N15a | no (today's behaviour) |
| `Subset`/`Free` erased to the positional legacy union (`erase`, erased.rs:131; a subset erases to its ceiling's arms) | N2a, N4a1 | N12 (the emitters read tables; output still positional), then N13a1, N13a2, N14a (named output), N17b (positional generators deleted) | no |
| `Mut(Subset)` lowers to the legacy `Mut P \| Mut Q` (Rust's union of borrows), computed from the **ceiling's** arms (M4) | N5c1 | N13a2 | no |
| Rust: `positional_only` declarations (N12: per declaration, all instances; transitive through `Mut`, containers, narrowed writes, arm payloads and host signatures) stay positional `UnionN` while the rest are enums; N13a1 asserts no enum union reaches a `Mut`, lend or host path | N13a1 | N13a2 | no |
| `[tag-ir]`, `[tag-erasure]` (wrapper tag only on an erasure clash) | Phase 1 | N17b | no |
| `option:nested-not-yet` (a nested optional is refused in the IR, loudly, on both backends) | N7a | N13c (Rust), N14b (Kotlin) | no |
| `// BACKENDS: rust` on `nested_option.sv` and `recursive_union.sv` (the Kotlin side refuses loudly; not a break of parity) | N13c | N14b / N14a | no |
| `rs-union-enum:borrowed-not-yet` and `// BACKENDS: kotlin` on at most `m` named programs with a projection-rooted or mixed union (`m` fixed at N12's exit) | N13a1 | N13b | no |
| Rust `[generic-union-span]` code (`lend_nested`, `bind_type_vars`) left in place, unreachable | N6c | N13b | no |
| Positional `UnionN` generators serving legacy unions only | N13a1, N14a | N17b | no |

## 11. Recorded measurements

To be filled: N0a's `notes/NU-0-sites.txt` and `notes/NU-0-ceilings.txt` counts against the survey, the baseline warm and fresh nextest
times (last measured: 921/921, 237 s warm), the `.rcgu.o` count, `target/` size and free disk, the number of stamp misses per sweep
package, and the codemod's counts per command. Each package appends its warm time; the orchestrator flags a package that
takes the suite more than about 100 s past 237 s (AGENTS.md "Watch the clock").

Also recorded (review round 1): the maximal-set declaration count and the overlapping-set program count (N0b), the `NU-2a-switch.txt` counts (N2a), the nested-optional instantiation count (N0a, N7a), the number `m` of programs with a projection-rooted or mixed union (N12), the user-declared prelude-name count (N0a), the written-sets-in-wire-or-host-position counts by kind (N0a (m), `notes/NU-0-wire.txt`) and the `r5-untaggable` count (N0b). **N0c re-baselines to N0b's measured numbers**, which replace the survey's estimates in this document's package texts by the orchestrator before N0c starts.

## 12. Risks

- **A 53,000-line `check.rs` with about 30 packages editing it.** Serialised; each diff is reviewed before its full run. N2a moves about 280
  readers by script to helpers so that later packages cannot miss a `Ty::Union` match (the 6b-2 lesson: a reader skipped on an unrecognised type fails open).
- **N4a2 flips every written union in std, `modules/`, tests and examples.** The declare-ahead sweep (N0c) and the ceilings list from N0a bound it; a
  sweep more than 25% over its count stops the package. The remaining hard rows (survey section 6) are each given to the package that owns them.
- **The type model (T1) is a new nominal type beside the structural one for a long time** (N2a to N17b). Risks: context-free `arms()` over a
  recursive union (the `Arc<UnionInfo>` is lazy), `Hash`/`Eq` cost, and the LSP's `CheckCache`/`StdFront` (check_cache.rs) holding `Ty` values across
  edits: equality must be by ceiling key and arguments, never by `Arc` identity, and N2a's tests include a cache round trip.
- **Rust borrowed and mixed unions (N13b)** are the largest emitter risk: 165 Rust functions mention unions, `mixed.rs` is all about them, and "a
  borrowed union is `&Shape`" changes `lent.rs`, `slots.rs`, `views.rs` and `generic_proj.rs`. The package may take a second run; the stop rule is a
  checker fact that N5c1 did not record.
- **Effects and rows.** `Throw<...M>` (N10a) puts a type-level row inside an effect declaration, beside the effect-variable machinery (`[E]`, `unify_effect_row`);
  the covering rule is effect-system logic. It may need its own design note; the stop rule applies.
- **The Kotlin `Option` encoding (N14b)** is correct only if every producer of a generic `T?` uses `some(…)`: the hand-written host files (list.kt, deque.kt, map.kt,
  sorted.kt, set.kt, bytes.kt, runtime.kt `slotTake`, streams.kt) are the audit list; a missed one is a silent wrong value for `T = U?`, so each is covered by a nested-optional test.
- **Wire and protocol hashes change (N15a)**; there are no external users, but every remote test and the examples that run actors over a socket must be re-run on both backends.
- **Codemod mistakes.** The tool rewrites 700+ sites; the gotcha "a syntax sweep driven by the parser misses what does not parse" applies. `verify` compares ASTs; files that do not
  parse (the refusal tests) are listed and rewritten from their `//~` annotations by hand; every sweep package shows the unrewritten list in its report.
- **Meaning changes** (each reviewed list in the package's notes): `Json?` is no longer `Json | None`; `Ok`/`Err` are tags and no longer claims; a written `Int | Str` is an error
  unless a union holds it; a union is one arm of another instead of spread; widening within a ceiling is implicit and refused under `Mut`; `try` returns `Result` and `Thrown` is gone;
  `other(…)` is gone; the multi-arm collapse is gone; `?:` removes marked arms, not the last arm.
- **Generated-tree churn.** N13a1, N13a2 and N14a regenerate about 180 example files, 102 `lib/platform` files and the `modules/aws` trees: they are reviewed by sampling plus the run results,
  not read in full; the byte-identical gates of N0c, N1, N2a and N12 are what keep earlier packages from hiding in that churn.
- **Disk and time.** 92% full; each full run builds into the existing `target/`; `.rcgu.o` pile-up is checked per package. 47 packages at 4 to 6 minutes of suite each is
  under five hours of suite time, plus agent time (25 to 75 minutes a package in Phase 1).
- **The user's `demo/`** gets 7 result rewrites, 3 `N?`/`T?` re-reads, 1 container-subset and 1 `Option` join to redesign and 1 test call to rewrite (survey section 8) and `demo/` is never edited; the handover reports the diagnostics count before and after.

## 13. Decisions taken and open items that need the user

### 13.0 Decisions taken for the plan (the user, after review round 1; every U1 to U17 is recorded here)

| # | Decision | Built in |
|---|---|---|
| U3 | The stream read union is `std.stream`'s `type Read<T, ...E> = Ok T \| ?End \| ?Err ...E`; `Received` is removed; `End` is a unit tag (Q28) | N9b |
| U4 | A nested `Option` is encoded by tag name (`Some`, `None`) on the wire; `None` is plain `null` and `Some v` is the bare value when not nested | N15a |
| U5 | Editor and formatter details follow the existing union printing; hover shows `Number.Int \| Long`; completion bare when unique, qualified otherwise | N19 |
| U6 | A written set of tagged arms of a generic union (`Ok Int \| Err Str`) names `Result<Int, Str>` by inferring the arguments from the payloads (Q3). **Permanent**, not transitional | N4a2 (rule), N9a (on `Result`) |
| U7 | The lowercase constructors (`ok(`, `err(`, `errs(`, `emitted(`, `finished(`, `thrown(`, `other(`) are removed (UNION_TAGS §12.2) | N9d, N10b, N11b, N16b |
| U8 | The multi-arm collapse is removed; decision 5 covers only the one-arm unwrap | N6b |
| U9 | `both` and `map2` stay in `std.core.result`; `errs` is dropped | N9b |
| U10 | `Option` and `flat` live in the `std.core` prelude. A bare tag that is also a type name resolves to the type unless the expected type is the union. **Any ambiguity left must be written out with `@mod` (for a name) or a fully-qualified tag (for a tag); there is no other tie-break** | N2b, N7a |
| U11 | Host-visible names: `Result<T, E>` / `Result::Ok(v)` on Rust; `salvo.std.Result.Ok(v)` on Kotlin | N13a1, N13a2, N14a |
| U12 | `?:` on a named union with no `?`-marked arm is an error (`arm-marked:none`) | N7b |
| U13 | A redundant `::` within one ceiling is a legal no-op, no warning | N6a1 |
| U14 | The actor message union is a synthesized named union whose tags are the send-member names, encoded by name on the wire (T6) | N12, N15a |
| U1 | A row variable used in a set union in a signature (`...E \| Timeout`) is implicitly required to be named types; a non-member at the call is an error naming the signature; no bound spelling | N8c |
| U2 | `iter fn countdown(from: Int) -> Int` declares the **element type**; the compiler builds `next`'s `Int?`. An `iter fn` yielding optionals is `-> Int?` and its `next` returns `Int??` | N16a |
| U16 | (a): an internal transitional path may keep an old spelling compiling between packages, removed by a named later package, each listed in section 10 with its removal package | section 10; N9a to N9d, N16a to N16b |
| U17 | A user declaration named like a prelude name (`Result`, `Option`, `Some`, `Ok`, `Err`, `None`, `End`, `Timeout`) shadows it in its module; anything needing both writes `@mod` or a fully-qualified tag | N2b |
| U15 | `Kind` keeps `Opaque` as one arm; comptime `Arm` gains a `tag` field (T7) | N5a |

Also settled by the design and no longer open: the Q27 result type of `next` (`T?`) and `End` as a unit tag (Q28); only `iter fn`'s declared spelling is open (U2).

### 13.1 Open items

None of U1 to U17 is open. Section 13.2 records the answers to R1 to R4 and the user's answers to R5 and R6. Nothing is open for the user except one reading to confirm at approval, which is not a decision taken: the orchestrator's reading of R6 for a **parameter** (N6c: a hole in a parameter is an implicit type variable of the function), and the cheap edge that a return type `-> Result.Ok Int` is an error as R6 is stated (N4a2 takes it as written).

### 13.2 Restrictions N2b imposes that the design did not state: the answers, R5 and R6 (settled)

Round 1 listed four restrictions as defaults pending the user. NAMED_UNIONS.md's ninth batch (section 2) and the design text answer them (review round 2 n1, section 3):

| # | Restriction | Answer | Where it lands |
|---|---|---|---|
| R1 | `?` on an arm whose payload is a type variable | **Dropped.** `?` is allowed on any arm, including `?Err E` and `?Err ...E` (the design, 4.1: any number of arms may be marked; the ninth batch). A type-variable arm must be tagged (decision 4), nothing more. The N2b clause is removed | N2b (acceptance: `Result` and `Either<T, E>` declare cleanly), N7b (`?:` on both) |
| R2 | A row parameter is the last parameter of a declaration, and a declaration has at most one | **Settled: yes** (ninth batch; "at most one" is 6.1) | N2b |
| R3 | A declared union with a single arm (`type Code = Code Int`) | **Implied by the design** (6.1, 4.3: a one-arm subset is a first-class type; the ninth batch) | N2b |
| R4 | Two arms with one payload type and different tags (`A Int \| B Int`) | **Implied by the design** (4.1: only *auto-tagged* arms of one type clash; Phase 1's own example is `Good Int \| Bad Int`) | N2b |

**R5 (settled by the user, tenth batch, NAMED_UNIONS.md section 2): the tag of an arm that has no plain type name.** The design says an auto-tagged arm's tag is "its type's name" (4.1), and the test data and std hold arms that have no such name: `List<Int>` (check/comptime/patterns.sv:87, check/syntax/statement_lines.sv:151), `Box<Int>` (and its twin `Box<Str>`), `Array<T>`, tuples, function types (30 print sites, `A | (() -> B) | C`), projections (`Str in xs`, 60 sites) and type variables. The tag names a Rust variant and a Kotlin nested class (`class Int(val value: …)`), so it must be a name. The user's answer:
- An auto-tagged arm takes the name of its **outermost named type constructor** as its tag: `List<Int>` is `List`, `Box<Int>` is `Box`, `Array<Int>` is `Array`.
- An arm with **no named constructor** (a tuple, a function type, a projection) **must be written with a tag** (`type U = Int | Str | Items List<Int>`, `type V = A | Call (() -> B) | C`).
- Two arms whose **constructors collide** (`List<Int> | List<Str>`) **must be written with tags** (`union-decl:duplicate-tag` otherwise).
- A type-variable arm must be tagged already (decision 4).

**Two gaps the rule leaves, filled as consequences (round 3 m1), not as new questions:** (a) **a type alias is transparent** (it is not a new type), so an arm that is an alias of a function or tuple type (`type Callback = () -> Int`, arm `Callback`) is a function or tuple arm and must be tagged, and an alias of a named constructor (`type Names = List<Str>`) takes that constructor's name, `List`; a *named union* used as an arm is not an alias and keeps its own name (N5a); (b) **an optional arm `Int?` is `Option<Int>`**, so its tag is `Option` (two optional arms, or one beside an `Option<X>` arm, collide and must be tagged). The N2b acceptance covers both.

*What the codemod does* (N0b `declare`, N0c): a set whose arms all have a named, distinct constructor is declared as written (the tag is derived, no rewrite of the use sites); a set with a tuple, function (or alias of either) or projection arm, or with colliding constructors, is **skipped and reported** under the kind `r5-untaggable` in `notes/NU-0c-skipped.txt`, and its tagged declaration is written by hand in N4a2 (projection arms in N5c2). The 30 print sites and the 2 `List<Int>` sets are the known members; N0b counts the rest.
*Packages that depend on R5:* N0b and N0c (the `declare` skip rule), N2b (tag derivation, `union-decl:untagged-arm`, `union-decl:duplicate-tag`, the disjointness check), N4a2 (the hand-tagged declarations, lookup by tag), N5c2 (projection arms), N13a1 and N14a (the variant and class names).

**R6 (settled by the user, NAMED_UNIONS.md section 2, eleventh batch): the one-arm-subset spelling.** `Result.Ok Int` is a one-arm subset of a generic ceiling whose other arguments are inferred from the value it annotates; with nothing to infer from it is an error asking for the full type. Where the corpus needs it (grep, round 4): two sites, `crates/salvo-core/tests/check/over/subjects.sv:174-175` (`fn spend(l: Ok Lines)` and `fn spend(l: Err Lines)`: two overloads with the same payload type, which drop-the-annotation would make duplicates and `Result<Lines, Lines>` would make each accept both arms; they become `Result.Ok Lines` and `Result.Err Lines`), plus 5 to 8 parameter sites that may keep the spelling instead of dropping it. Every other lone `Ok T`/`Err E` is dropped (the 10 `let x: Ok T = … ?: return` lines, the 20 `is Ok T` heads) or written as the ceiling. R6 is needed for the language, not for the build to go green. *Built:* N4a2 (resolution: a written partial tagged set leaves unfixed arguments as inference holes), N6c (a hole in a parameter is an implicit type variable of the function: **the orchestrator's reading of R6, to be shown to the user at approval**), N9a (acceptance on std's `Result`, rule (5) wording). *Edge taken as written:* a return type `-> Result.Ok Int` has nothing to infer from and is an error, even when every `return` supplies the other argument.

## 14. Status

| Package | State | Commit |
|---|---|---|
| N0a baseline pins and listing hooks | not started | |
| N0b the codemod tool | not started | |
| N0c declare ahead (std, then maximal sets in all test data), four slices | not started | |
| N1 syntax for declarations, rows, qualified literals | not started | |
| N2a `Ty::Subset`, `Ty::Free`, reader helpers, gate test, debug switch | not started | |
| N2b named-union declarations, tag scope, ceiling lookup recorded | not started | |
| N3 tags inside unions; `tag` retires | not started | |
| N4a1 a named union is a type (whole ceiling), bridging rule | not started | |
| N4a2 written sets get a ceiling; generic ceiling set; Unions.md | not started | |
| N4b `is` sets, `when`, narrowing, one-arm unwrap | not started | |
| N5a a named union is one arm; nominal identity | not started | |
| N5b claim-only and type-variable arms need tags | not started | |
| N5c1 claims on unions and `Mut` arms | not started | |
| N5c2 projection and dependent arms, root-generic unions | not started | |
| N6a1 lifting, joins, widening in a ceiling | not started | |
| N6a2 containers and variance (allow-list in known.rs) | not started | |
| N6b `::` across ceilings; collapse retires | not started | |
| N6c generics bind subsets; `...T` retires | not started | |
| N7a `Option` and `T?` | not started | |
| N7b `?`-marked arms | not started | |
| N7c nested optionals, `flat` (check data and refusal) | not started | |
| N8a rows and free unions | not started | |
| N8b widening rebuilds, propagation, nested payload `Rewrap` | not started | |
| N8c row-generic functions, member tags, `over` through `Err` | not started | |
| N9a `Result` in std, new tags beside old forms | not started | |
| N9b std sweep, `Read`, `End` tag | not started | |
| N9c `Result` sweep: check, emit, print, corpus, examples | not started | |
| N9d `Result` sweep: run data; old forms removed | not started | |
| N10a `Throw` rows | not started | |
| N10b `try` gives `Result`; `Thrown` retires | not started | |
| N11a literal unions are subsets | not started | |
| N11b `Other` is a tag | not started | |
| N12 IR union tables | not started | |
| N13a1 Rust enums, owned and read-only forms | not started | |
| N13a2 Rust `Mut` and host unions, Rust host files | not started | |
| N13b Rust projection-rooted, lent, mixed | not started | |
| N13c Rust free unions, recursion, nested `Option` | not started | |
| N14a Kotlin sealed classes, Kotlin host files | not started | |
| N14b Kotlin `Option` encoding, hosts, `None` as `Unit` | not started | |
| N15a wire by tag name, subset checks | not started | |
| N15b platform regeneration, aws glue | not started | |
| N16a iterators return `T?`, old protocol coexists | not started | |
| N16b iterator sweep; old protocol and `infer_provenance_arm` removed | not started | |
| N17a std's remaining anonymous unions | not started | |
| N17b `Ty::Union` deleted, generators deleted | not started | |
| N19 formatter, LSP, grammar | not started | |
| N20 retirement, README | not started | |

## 15. Review record

### Round 1 (`notes/NUB-review-r1.md`, reviewer verdict: NOT YET; this revision folds it)

The reviewer checked about 110 code anchors (all correct apart from one path), the traceability of Q1 to Q29, and whether each package ends green. How each finding was folded:

| Finding | Fold |
|---|---|
| B1: N9a and N16a remove forms that 1,000+ test sites still use | The old forms coexist as listed transitional rows until the last sweep: N9a adds `Result` and the permanent tagged-set rule while the old provenance meaning, the dual meaning of `Ok`/`Err` and `ok(`/`err(` stay until N9d; N16a adds the `T?` protocol while `Emitted`/`Finished` stay until N16b. Shapes the resolver cannot take (`Ok\|Err\|third`, `Ok\|Err\|Thrown`, `Errs`, `Ok\|End\|Err`) are named and given owners (N9b std, N9c, N9d). U16 decided (a). Section 10 |
| B2: hosts and borrowed unions in N13a and N14a | Rust host files move into N13a, Kotlin host files into N14a; N15b keeps regeneration and glue. N13a owns `&Enum`/`&mut Enum`, kept parameters and arm-payload `Mut`; N13b owns projection-rooted, lent and mixed unions; the `BACKENDS: kotlin` escape is bounded by a count `m` fixed at N12's exit, and std must hold none |
| B3: N4b red until N6a | The one-arm unwrap (by value and through `Mut`) moves into N4b with a run test on both backends; N6a keeps the container refusal and variance |
| B4: N0c's overlap ambiguity | `declare` declares only maximal sets, counts std's unions in the uniqueness check, reports `ambiguous-by-construction`, and writes `NU-0b-overlap.txt` for hand review in N6a; N0b and N4a2 gain the overlap and ambiguity counts; the declaration count is "at most 565" |
| B5: N7c run test cannot run | N7c is check data plus an emit refusal; the run test lands in N13c (Rust) and N14b (Kotlin); the "break of parity" line is gone |
| M1 Subset and legacy | T9 and N4a1 (arm-by-type `Rewrap`), a run test; the `None` sets are legacy so std's `Work` sets are qualified in N7a |
| M2 four wrong-value windows | `union-wire:subset-not-yet` (N4a2 to N15a); literal-only sets legacy to N11a; named-union-arm sets legacy to N5a; `None` sets stay flat to N7a |
| M3 variance | N6a: default invariant, a covariant allow-list of read-only std types, one refusal and one acceptance per container kind |
| M4 `Mut P \| Mut Q` | N5c1: `Mut(Subset)` lowers to the legacy form until N13a; a run test on both backends |
| M5 N2a gate | A debug switch `SALVO_NU_SUBSET_ALL` (counts reported), N4a split into N4a1 and N4a2, the grep gate is a committed Rust test (`ty_union_gate.rs`) counting code only |
| M6 old spellings | U16 asked and decided (a); every such row is listed with its removal package |
| M7 documentation packages | N18a, N18b, N18c deleted; each package updates its pages, examples, docs fences and old labels; README moves to N20 |
| M8 N7a measurement | N0a records nested `T?` instantiations; N7a's entry gate re-measures (stop at 25%) and rewrites or deletes each program |
| M9 sizes | N0c1 to N0c3 merged into N0c (three slices); N4a, N5c, N9a, N17 split; N16b to N16d merged into N16b; N18 removed: 49 packages become 45 |
| M10 prelude-name collisions | U17 decided: a user declaration shadows the prelude name; N0a counts the sites; U10's `@mod` / fully-qualified tag is the only remedy for what stays ambiguous |
| M11 `infer_provenance_arm` | Removed in N16b, the last user |
| Minors | path `lib/platform/salvo/unions` fixed; eight identical-arm pairs reconciled with the survey; `docs_tests.rs:375` fixture in N3; nested payload `Rewrap` in N8b; Kotlin `None` as `Unit` in N14b; review files named `notes/NUB-review-r<k>.md`; the working-tree list in section 2 completed; N0b reads std syntactically and tests the Number-holding sets; N7a runs `declare` on `None`-stripped sets; the N2a gate counts code only; the N2b restrictions R1 to R4 listed in section 13.2 |
| Open items | U6, U7 removed (settled); U3's `End`, U2's `next` result settled by the design; U16, U17 added; U1 to U17 all decided by the user (section 13.0) |

### Round 2 (`notes/NUB-review-r2.md`, reviewer verdict: NOT YET; this revision folds it)

The reviewer found round 1's blockers mostly fixed; two packages still could not end green (N4a2, N9d) and N9a's central mechanism was unspecified. Packages N6a and N13a were each split in two, so the plan has 47 packages (the round 1 table above keeps the old names). How each finding was folded:

| Finding | Fold |
|---|---|
| B1 N4a2 red: std's anonymous sets have no ceiling; `Mut`-arm sets | N0c gains a std slice (slice 0) that declares std's six sets ahead, unexported, `lib/platform` byte-identical; N17a only retargets. `Mut`-arm sets are a legacy row in N4a2 and section 10 until N5c1 (`declare` reports them); N4a2's acceptance says std check clean |
| B2 N9d removes `Ok` while `check_try` needs it | N9d removes `Err`, `Errs` and the lowercase constructors only; the `Ok` qualifier, `OK_QUALIFIER`, the dual meaning of `Ok` and the `Ok T \| Thrown M` sets stay until N10b; N9c leaves those shapes in place; section 10 rows and the known.rs row corrected |
| M1 old constructors into `Result` | N9a states four bridge rules (lift by tag, tag tests versus claim tests, `Result` into a legacy set refused, `?:` picks the marked arm), one acceptance program each, a section 10 row (`Err` side N9d, `Ok` side N10b) |
| M2 arms with no plain type name | R5 in section 13.2 with the orchestrator's proposed default, pending the user (settled in round 3: the user agreed); N0b/N0c skip and report `r5-untaggable`; N2b derives tags; N4a2 hand-tags; dependent packages listed |
| M3 `union-wire:subset-not-yet` too broad | Literal subsets exempt until N15a (section 10 row); N0a hook (m) counts written sets in wire and host positions; N4a2 rewrites existing tests whose message type is a proper subset of a maximal set; N15a lifts both |
| M4 `Mut(Subset)` arm list | N5c1 lowers from the ceiling's arms; `mut_union.sv` gains a subset of a larger ceiling on both backends |
| n1 / section 3 R1 to R4 | Section 13.2 is a record: R1 dropped (`?` on any arm; N2b clause removed; acceptance for `Result` and `Either<T, E>`; N7b), R2 settled, R3 and R4 implied |
| n2 `Ty::Tagged` | T1 text and a section 10 row (N3 to N4a2) |
| n3 `Key?` with `Key = Json \| Str` | T3 and N5a: one arm under N5a, flattened as today before it; a section 10 row |
| n4 identical-arm pairs | Their rewrite moves to N4a2 (a written set matching two identical declarations is ambiguous there); N5a drops it |
| n5 `x ?: 0` | N7b states `Int` (the one-arm subset unwraps before the join) |
| n6 sizes | N6a splits into N6a1 (lifting, joins, widening) and N6a2 (containers, variance); N13a into N13a1 (enums for unions in no `Mut` or host position, `&Enum` for kept parameters) and N13a2 (`&mut Enum`, `Mut` payload arms, host files, end of the `Mut(Subset)` transition). The cut differs from the reviewer's (hosts with N13a1) because host signatures and `Mut` positions share the unions that must stay positional until both are done: a green N13a1 needs a per-union flag (section 10 row) |
| n7 `Result` bounds | N9a declares `T canbe linear`; the row carries no written bound (U1); linearity derived; a stop rule if a row bound is needed |
| n8 anchors | `docs_tests.rs` path (`crates/salvo-cli/tests/`), `unique_shape.rs` path, `lent.rs` count (3) |
| n9 N0c | The std slice; unexported; N0c re-baselines to N0b's numbers (the 25% threshold is taken against them) |
| Variance list (section 4.1) | N6a2: List, Deque, Set and SortedSet element (only when the ceiling's hash/eq/cmp is the type's), Map and SortedMap value only; Array a checker rule; Option and the iterators derived; Reply, Eff, Message, Addr, Dyn, Parker, HostIn/HostOut invariant and tested; the list is `@compilerknown` in known.rs, not a marker |

### Round 3 (`notes/NUB-review-r3.md`, reviewer verdict: NOT YET, two major findings, the rest minor; this revision folds it)

The reviewer read §0 to §8 through N11a's start and §10, §13 to §16; round 2's findings were resolved except the parts named below. How each finding was folded:

| Finding | Fold |
|---|---|
| R5 settled by the user (tenth batch) | Every "pending", "default" and "the orchestrator asks" mention removed (header, §0, N0b, N2b entry, §13.1, §13.2, dependants list). Two gaps filled as consequences: an alias is transparent (an alias of a function or tuple type is a function or tuple arm and must be tagged; an alias of a named constructor takes its name) and an optional arm `Int?` is `Option<Int>`, tag `Option`. N0b, N2b (changes and acceptance), N4a2, §13.2 |
| M1 N13a1 flag undefined, per instance, unsound for generics | N12 computes `positional_only` per **declaration** (all instances and subsets together; Rust generics are real) and **transitively** (`Mut` at any depth including under containers, narrowed writes, generic `Mut T`, arm payloads, host signatures through structs), to a fixpoint, and lists the declarations (`p`); N13a1 converts only unflagged declarations, asserts that no enum union reaches a `Mut`/lend/host path (internal error), lists the converted ones, names the ones that must convert (`Number`, `Json`, a test-local tagged and a test-local generic union), and has a Rust boundary matrix; a subset shares its ceiling's representation; a legacy side of a cross-ceiling `Rewrap` uses T9's arm-by-type map (m3); N13a2 converts the flagged ones and removes the assertion; section 10 row rewritten |
| M2 `Ok\|Err\|Thrown` shapes, `thrown(`, `is Thrown`, claim uses | Counts measured by grep (below). N9a gains bridge rule (5): claim operations stay claims on legacy values and are refused on a `Result` subject (`result-bridge:claim-op`), a written lone `Ok T`/`Err E` is a claim type; each claim use has an owner by class (Result-bound: the package that sweeps its program, N9b/N9c/N9d; legacy shape: rewritten with its shape; general qualifier: N10b rewrites to a test-local qualifier `Valid`). N9c and N9d rewrite `thrown(`, `is Thrown` and `Thrown` annotations with the shape in one edit; N0a hook (n) records the classes; N10b's sweep is re-measured; `[result-bridge]` is a new label; two section 10 rows added, the bridge row says five |
| m1 R5 text stale | see the first row |
| m2 `Key?` | T3 and N5a corrected: `Key?` is `Option<Key>` from N7a; between N5a and N7a it stays the flat legacy union |
| m3 legacy-union `Rewrap` in N13a1 | T9's by-type map stated; `bridge_legacy.sv` required green on Rust with `Number` converted |
| m4 | one line in §9: there is no N18 |
| m5 N5c1 "text unchanged" for std's `Mut InEntry \| Busy \| Unknown` | Checked against `lib/platform/std/runtime/streams.sv.rs:235, :246, :302`: today's Rust is the owned `Union3<InEntry, Busy, Unknown>` (a `Mut` on a returned linear struct is a claim), and `erase` of a tagged arm with a `Mut` payload gives the same legacy union, so std's output must be byte-identical in N5c1 (stop if not); the union-of-borrows difference arises only when N13a2 introduces `&'a mut T` variants, and that is where `runtime/streams.rs` changes |
| m6 `thrown(` row | §10 row for `Ok T \| Thrown M` now names `thrown(` and `is Thrown` |

**Measured by grep in round 3 (`crates lib examples modules docs`; the reviewer's 59 and 183 used a narrower pattern):** `-Ok`/`-Err` claim removals 47 lines in `.sv` (92 counting Rust test strings, syntax tests and docs; the `:: -Ok`/`:: -Err` form alone 86 in that wider count); `+Ok`/`+Err` 22; a written `: Ok <Type>` 188 lines in `.sv` (241 wider; `: Err <Type>` 19); `Thrown` 83 lines in `.sv` (117 wider); `is Thrown` 55 in `.sv`; `thrown(` **1 construction** in test data (`implicit_parameters.sv:1322`), 1 std doc comment, 1 docs line, and 3 lines that are a user function named `thrown` (check/functions/recursion.sv); `Err … | Thrown` shapes 7 lines (1 check, 4 run, 2 docs). N0a's hook (n) re-measures them by class, and the 25% stop rule applies against its numbers.

Round 4 checks that each fold holds in the package texts, that N9c, N9d and N10b each end green under bridge rule (5), that N12's flag is computable and N13a1's matrix is enough, and the end-to-end read-through of §8 from N11a on.

### Round 4 (`notes/NUB-review-r4.md`, reviewer verdict: **AGREE**, minor findings only; this revision folds it)

The reviewer read §0 to §16 and re-measured round 3's counts (they hold). Round 3's M1 and M2 are resolved; no package that cannot end green and no silent wrong-program window was found. How each finding was folded:

| Finding | Fold |
|---|---|
| m1 N13a1 lent traits | the generated enum gets the `Lent`, `Own` and `LentMut` impls (`union_lent_impls`, emit.rs:335) |
| m2 N13a1 acceptance | narrowed write on an owned enum local added; `Json` is not a std union (N0b held-set list, N13a1; N12 had none to fix), a test-local `Json`-shaped union is named instead; the exit states which std declarations ended flagged |
| m3 N12 dump | tables print in a new section, `(union, arm)` names only for tabled unions; existing IR dump snapshots do not change |
| m4 §10 bridge row, N9c | rule (3) for `Ok` removed by N10b; rule (4) is permanent and leaves the row (four rules remain); N9c's `try`/`Throw` carve-out deleted (no such program, grep), and the `:1243` shape is a hand edit under `scan --kind thrown-shape` |
| m5 N9a rule (5) | worded for a lone, unqualified `Ok T`; `is Ok r` heads stated; the R6 spelling added |
| m6 N11b | `Other "A"` with `"A"` listed refused (`literal-other:listed`); sweep lists inline Rust strings and the docs; documents named |
| m7 N15a | `Some v` tagged by name when the payload can encode `null`; acceptance adds `Option<None>` and a one-arm subset in a message; wire page named |
| m8 N16a/N16b | `iter_option.sv` has a `List<Int?>` with a middle `None`; the codemod refuses `emitted(None)` and optional elements (count 0) |
| m9 N17b | N16b's exit, finished by N17a's, inventories the 73 `union_of(` callers and 17 direct `Ty::Union(` constructions |
| m10 documents | N11a/N11b/N15a name their pages |
| R6 (user, eleventh batch) | N4a2 resolves a written partial tagged set with inference holes; N6c makes a parameter hole an implicit type variable (**the orchestrator's reading, shown to the user at approval**); N9a acceptance `result_one_arm.sv` on std's `Result` including `check/over/subjects.sv:174-175`; recorded in §13.2, and §13.1 no longer says nothing remains for the user |

Counts re-measured by the reviewer: `-Ok`/`-Err` 47, `+Ok`/`+Err` 12 (plan 22, counted wider), `: Ok <Type>` 185 (plan 188), `is Thrown` 55, `Thrown` 83, `thrown(` 1 construction. About 55 lines are genuinely lone `Ok T`/`Err E` annotations; most of the 185 are written sets the sets sweep covers.

## 16. How the plan retires

N20 does it, per AGENTS.md "A finished project's working document is retired":

- **COMPLETED.md** gets "Design record: named unions" (the decision log entry with the user's decisions and the agent's calls, the milestone history by package,
  every option explored and abandoned, the defects found and closed, the test inventory and counts, and the gotchas), plus the lessons of UNION_TAGS.md's Phase 1
  and the Phase 2 questions UNION_REPR.md recorded and NAMED_UNIONS.md answered.
- **ROADMAP.md** gets what is still open (parked items, defects found and not fixed with repros, U-items the user left open) and loses the "Recursive types"
  defect, the nested-optional defect and the 0cf/0cj/0ck/0cl/0cm items this build closed; nothing stays in both.
- **LANGUAGE_SPEC.md** and the two BACKEND_SPEC files carry the rules, under the labels listed in section 8 (each package retagged the labels it replaced).
- **The files are deleted:** NAMED_UNIONS_BUILD.md, NAMED_UNIONS.md, UNION_TAGS.md, UNION_REPR.md; UNION_VS_ENUM.md is the user's and stays untouched.
  AGENTS.md's documentation map and workflow no longer mention them.
