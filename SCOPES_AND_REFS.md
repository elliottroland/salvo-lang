# SCOPES_AND_REFS — `scope` blocks, and one concept of reference

A planning document (2026-11-15), to become the working doc when building
starts. Design calls are the user's; "agent" marks an analysis or a
recommendation. When this file's work lands it is retired the usual way:
record to COMPLETED.md, rules to LANGUAGE_SPEC.md, leftovers to ROADMAP.md.

## Status (working doc; read first after a context clear)

**Design: ACCEPTED by the user, 2026-11-15.** `docs/language/Projections.md`
is the design for part 2; Part 1 below is `scope`. Every open question
(Q1–Q12 below) is answered; the run is unattended, one commit per piece,
in the plan's order unless a piece shows a better order.

| # | piece | status | commit |
|---|---|---|---|
| P0 | Rust renames, "locator", place definition in spec | done | `bc922bc9` |
| P1 | `scope` blocks; retire W7 aliases | done | `77a7e6cb` |
| P2a | `Array<T>` spelling; `NotSame`→`Disjoint` | done | `4b34eee7` |
| P3 | `ref`→`proj`, `proj Mut` writable, `get` the locator, root rule, one face, checked local roots | done (P3a + P3b in one commit) | `7c52b006` |
| P2b-1 | range step, `Mut Array<T>`, std `array.sv` slices, list `slice`, `Disjoint` on slices | done | `0c3d18f7` |
| P2b-2 | `substr` as a slice, `proj Str` as `&str` (Q6), `substr` caller sweep | done | `112fe9c2` |
| P4a | user-written locators (index/range steps on a field, loops over handles, `Proj` impls for user pairs); the silent Rust divergence `let h = a[1]; h.hp = 5` (§0ca) | done | `efd7ba31`, `ff2196cd` |
| P4b-1 | roots on nested positions (whole-value poisoning), retire `holds` | done | `b8c09306` |
| P4b-2 | lists of writable projections, sibling rule, picks as places | done | `c70c0fa6` |
| P5a | P4b's rustc-refused position-list uses become `rs-pos-list:unsupported` | done | `9a6ea52c` |
| P5b | root slots on structs (`struct Pair<T, U>(a, b)`), `proj` type arguments on user structs | done | `5e95310a` |
| P5c-1 | writable views, checker side: rooted `proj Mut` fields, a view lends its root, Rust refuses views | done | `8e11f81b` |
| P5c-2a | checker: `Disjoint` between views spares their elements; literal sibling-claim check (the four gaps); destructuring keeps claim and positions: ROADMAP §0cd items 1–3; the generic-literal defect | done | `4aadede8` |
| P5c-2b | Rust rendering of views (root alongside), `Split`/`split_at` in std + merge sort, Kotlin overlap trap, position-list uses: ROADMAP §0cd items 4–7 | done (what is left of items 5 and 7 recorded in §0cd) | `0d0da545`, `5104d727`, (this commit) |
| P6 | docs/spec consolidation; retire this file | not started | |

**Current step:** P6 (P5 done with P5c-2b).

**Progress log:**
- 2026-11-15 P0 done: `Walk`→`Proj`, `walk*`→`resolve`/`resolve_ref`/
  `resolve_split`, `__Path_`→`__Proj_` on Rust; "mint"→"locator" in
  BACKEND_SPEC.rust.md, LANGUAGE_SPEC.md and Mutable-Handles.md; `[place]`
  added to LANGUAGE_SPEC.md and cited by `[flow-place]`/`[ref-handle]`.
- 2026-11-15 P1 done: `scope x { … }` / `scope X { … }` / `scope x ...`
  ([expr-scope], `desugar::lower_scopes`), namespace-first `.Thing`, the
  `.pos` hover; W7's aliases and `[let-alias]` removed, the annotation check
  kept as `ref-handle:annotation-not-ref`; ROADMAP §0bw deleted, §0bx holds
  the agent's calls (statement-leading `.` by column, the unused-scope
  warning) and the unbuilt completion after `.`.
- 2026-11-15 P2a done: `Array<T>` replaces `T[]` (parser maps it to
  `Type::Array`; `Array` compiler-known, `type-array:arity`,
  `type-array:reserved-name` except namespace members such as the demo's
  `Json.Array`); `NotSame`→`Disjoint` with `?disjoint` on `qualifies` and
  std's `disjoint = !same`, `[ref-notsame]`→`[ref-disjoint]`; meaning sweep
  over 215 programs clean. ROADMAP §0by holds the agent's calls (reserved
  not shadowable; the implicit on `qualifies` not the header; `Mut
  Array<T>` refused until P2b).
- For the final report (from P1): ROADMAP §0bx agent's calls 1–5 (indentation decides whether a leading-`.` line starts a statement; `.Thing` in a place scope keeps the expected-type rule; an uncalled `.x` in a namespace scope is `Json.x`; an unused scope warns; `scope .cursor` nests). Left: LSP completion after `.` in a scope; `.S(…)` type-named calls never resolve (pre-existing); hover in handler members. P0 left: Rust backend identifiers still say `mint` (`paths::Mint`, `ModuleEmitter::mint()`), `TOUR.md:193` (fold into P3).

- For the final report (from P2a): ROADMAP §0by agent's calls (`Array` reserved, not shadowable, namespace members exempt; `Disjoint`'s implicit on `qualifies`, not the header; `Mut Array<T>` still refused until P2b) and DECISIONs (a user `disjoint` overload may replace std's identity test, recommend an overlap trap on Kotlin too; `Disjoint` over a scalar, recommend refusing).

- 2026-11-16 P3: the first sub-agent run was **cancelled** mid-piece, leaving ~165 uncommitted files (parser drops `ref`; std `at` merged into `get`; `proj Mut` parameter refusal removed; `proj-consume` id; `demotes_position` in check.rs; Rust `paths.rs` edits; regenerated `lib/platform` and `modules/aws/salvo/platform`). Its last nextest (`tmp/t1.log`, 5m57) failed 4: `flow_tests the_gate_reports_what_the_flow_pass_finds`, `print_tests every_expanded_module_prints_to_its_own_tree`, `parser_tests snapshot_std_list`, `run_data every_program_runs`. A scratch worktree `tmp/head` and `target/base` exist for the sweep. Re-delegated with a RESUME NOTICE.
- 2026-11-16 P3 done, P3a and P3b as one commit: kept the cancelled run's
  `positions` pass (positions are read off declared types and marked with
  the internal `ref` qualifier; `KwRef` stays reserved), std's `get`
  locators, `proj-consume:moved`; fixed its two fn-value tests that a blind
  `at(` rewrite broke, and the joined-union `&mut` rendering. Added: writes
  through a `proj Mut` with no place refused (`ref-handle:no-place-write`,
  closing `for p in iter(xs) { p.hp = 3 }`, which rustc refused),
  `proj-readonly:field-write`, `ref-handle:narrowed-union-write`, checked
  local roots (`proj-local:root-mismatch` / `:owned-annotation`), roots in
  the hover's type line, `[proj-root]`/`[proj-consume]` in LANGUAGE_SPEC.md,
  `Mint`→`LocatorUse`. Meaning sweep over 1736 programs: no run output
  changed. ROADMAP §0bz holds the agent's calls and leftovers.
- For the final report (from P3): ROADMAP §0bz agent's calls (`fns
  Locator` with `get`; positions marked by a syntactic pass whose root
  errors stop the program's checking; `first`/`last` as Salvo locators; a
  join demotes positions; an owned value under a written root refused; a
  narrowed union position read-only) and the defects found (`get` writes
  inside `for i in indices(xs)` are E0502 on Rust; a read-only `get` on a
  `List<Mut X>` parameter lends it mutably on Rust). Projections.md's three
  postfix-`!` fences were fixed.

- 2026-11-16 P2b-1 done (array slices; ROADMAP §0ca holds the agent's calls,
  the unbuilt `split_at`/`Split` with what P5 must do, and the defects
  found). P2b-2 (strings) not started: §0ca's last item is its exact state.
- 2026-11-17 P2b-2 done (string slices: `substr` answers `proj(s) Str?` /
  `proj(s) Str`; every read-only string borrow is `&str` on Rust; Kotlin's
  slice is `substring`). ROADMAP §0ca's last block holds its agent's calls
  and leftovers: the other run-answering string functions as candidates,
  defect 9b on the main path, a DECISION on a projection result with an
  owned arm, and a slice at a generic container's element refused.
- For the final report (from P3, `7c52b006`): two sub-agent runs (one cancelled, one at its turn limit with all work staged); the orchestrator ran the last warm nextest (2m41, one stale example comment fixed) and committed. ROADMAP §0bz agent's calls: `fns Locator<C, L, T> { fn get }` replaces `Ref`; positions marked by a syntactic pass `salvo_syntax::positions` (its `proj-root:*` errors stop checking like a parse error); `first`/`last` are Salvo locators; a join of several values is no place; an owned value under a written local root is `proj-local:root-mismatch`; a narrowed union element's projection is read-only (`ref-handle:narrowed-union-write`). New hole closed: `for p in iter(xs) { p.hp = 3 }` was accepted and rustc refused it, now `ref-handle:no-place-write`. Found, not fixed (§0bz): write through `get` inside `for i in indices(xs)` is E0502 on Rust (predates P3); a read-only `get` on a `List<Mut X>` parameter lends it mutably on Rust; [rs-cmp-deref] lost its producer. Meaning sweep 1736 programs: no run output changed. User's demo lines 117–118 have comments mentioning `ref Int`.

- For the final report (from P2b-1, `0c3d18f7`): ROADMAP §0ca agent's calls (range step lowers to a public std locator `range_step`; `a > b` traps; `array_of`/`array_by` answer `Mut Array<T>`; `arr[i] = v` needs a `Mut Array` (`type-array:immutable-write`, closing a rustc E0596); a locator lends a `Mut` parameter rather than mutating it; Kotlin arrays are `MutableList<T>`, slices `salvo.SalvoSlice`; Rust borrows arrays as `&[T]`; `slice(arr, …)` traps at std's line). Not built: `split_at`/`Split` (needs P5; today two range steps + `assert!`), `binary_search` over arrays. Found: **silent Rust divergence `let h = a[1]; h.hp = 5` (predates the run; fold into P4a)**; slices passed to a generic `T` are rustc mismatches; `Disjoint` over zero-sized elements diverges; a user generic `disjoint` falls back to identity (§0by DECISION). Six test programs' own `slice` renamed `slice_of`.

- For the final report (from P2b-2, this commit): ROADMAP §0ca agent's calls (every read-only string borrow is `&str`, kept parameters too; a `&str` at a generic `&T` at `T = Str` is copied, `&(a).to_string()`, rather than the call retagged; Kotlin's slice is `substring`; only `substr` became a slice, `trim*`/`split_once`/`split_last` are candidates) and leftovers (defect 9b, `substr(…) ?: ""`, is on the main path; DECISION on a projection result with an owned arm; `contains(set, slice)` refused). Sweep: 8 owned results (6 `copy`, 2 signatures kept as projections), 1 doc annotation. Meaning sweep: 37 programs, 12 differ, all by `substr`'s type or the rewrites; no run output changed. The user's demo needs no `copy` (same 10 errors before and after). Final warm nextest 1m50, 778 green.

- For the final report (from P2b-2, `112fe9c2`): agent's calls (every read-only string borrow is `&str`, kept `Str` parameters included; a `&str` passed to a generic `&T` at `T = Str` is copied, one allocation each; only `substr` became a slice, `trim*`/`split_once`/`split_last` listed as candidates); DECISION (§0ca): may a projection-returning fn return an owned value in another union arm (recommend yes). **Usability regression to flag:** `substr(…) ?: ""` is refused (defect 9b: the union `proj Str | Str`), worked around with `copy(…) ?: ""`. `contains(set, slice)` on a `Set<Str>` refused. Astral-plane text: UTF-16 units on Kotlin vs code points on Rust (pre-existing, as for `size`). Demo unchanged (same 10 errors). Warm nextest 1m50.

- 2026-11-17 P4a done: the checker needed nothing (Projections.md's
  `ArrayList` and `HashMap` already checked and ran on Kotlin); the Rust
  backend answers a field/index path off a locator's anchor as its path
  value, loops by position over a container of the program's own whose
  `iter` iterates a place in it (`search_loop`), gives a range pair's
  `Proj` impl the element `[E]`, and binds a written-through array element
  name as its position (closing §0ca's silent divergence). ROADMAP §0cb
  holds the agent's calls and what was found.
- For the final report (from P4a, this commit): agent's calls (§0cb: an element name is a position on Rust only when written through or lent `Mut`, rebound or captured refused as `rs-path:element-rebound`; a user container's search loop is recognized by its `iter`'s body; a locator's index is checked at the locator's line). Found: Projections.md's `HashMap<K, V>(?hash, ?eq)` short slot form does not parse (P5's); `iter(list.items[0..list.len])` is a rustc error in the `iter` fn; a pick is not an assignable place; writes through a loop element of a kept `Array<Mut P>` refused; `let w = k.inner` under an element name is a consuming read with no move. Follow-up commit: a kept parameter of any type instantiated at a `Mut` type argument is lent mutably (`param_mode::type_has_elem_mut`, was `List`/arrays only), so `heal_first(list: ArrayList<Mut Player>)` writing through `get` and a user `get` passed as a fn-typed locator argument run on Rust. Meaning sweep: 478 programs, only the 3 new ones differ; the element program printed `2 / 0 / 2 0 / 3` on HEAD's Rust, Kotlin's `5 / 7 / 105 10 / 3` now. Warm nextest 2m25 (778 green).

- For the final report (from P4a, `efd7ba31` + `ff2196cd`): the checker needed nothing; the Rust backend gained field/index paths in locator bodies, search loops over a user container's own `iter`, slice `Proj` impls, and `bind_element` (the **silent divergence fixed**: HEAD's Rust printed `2 / 0 / 2 0 / 3`, now Kotlin's `5 / 7 / 105 10 / 3`). Core: a kept parameter instantiated at any `Mut` type argument is lent mutably (closes E0596 for `ArrayList<Mut Player>`). Agent's calls (§0cb): an element name is a position only when written through or lent `Mut` (read-only stays a clone, as before); a user container's search loop is recognised by its `iter` body; a locator's index is checked at the locator's line; `rs-path:element-rebound` refuses an element name both written through and reassigned/captured. Left (§0cb): `struct HashMap<K, V>(?hash, ?eq)` short slot form does not parse (P5); `iter(list.items[0..len])` rustc error; **`(get(list, 0) ?: unreachable!()).hp = 5` refused as not a place, contradicting [place]** (sent to P4b); a loop element of a kept `Array<Mut P>` parameter cannot be written; `let w = k.inner` under an element name is a consuming read in the IR.

- 2026-11-17 P4b-1 done: a root on a nested position (`-> Mut
  List<proj(list) T>`, `List<(proj(xs) T, proj(ys) U)>`) is the result's
  written lend (the parser synthesizes the old `Opaque` entry from it);
  `holds` retired (an identifier again; the old form is
  `proj-type:missing-type`); the three view-struct `next`s take the
  read-only default. Poisoning is whole-value (ROADMAP §0cc, with the
  agent's calls). Meaning sweep 120 programs: generated code identical.

- 2026-11-17 P4b-2 done: a nested `proj(c) Mut X` is a position, so a
  list of them is a writable projection of `c`; std's `filter` over a
  `List<Mut T>` answers one (Rust `Vec<usize>`, `squad[hurt[i]]`); the
  sibling rule spares the list from its own elements' writes; a list of
  borrows is read-only (closing a rustc E0594 divergence); a pick target
  is a place. ROADMAP §0cc has the agent's calls and what is left.
- For the final report (from P4b): commits `b8c09306` (P4b-1) and the
  P4b-2 commit; poisoning by nested roots is whole-value (per-position
  left, §0cc); agent's calls in §0cc (a second `filter` overload over
  `List<Mut T>`, only a written `Mut` makes a held position, the sibling
  spare, picks bound by the expansion, `holds` refused as
  `proj-type:missing-type`); left: Rust renders a list of positions only
  bound from a call and walked by `for`. Meaning: no run output changed;
  generated code renames the iterator `filter` to `filter__It_Fn_`.

- For the final report (from P4b, `b8c09306` + `c70c0fa6`): `holds` retired (roots on nested positions; `holds` an identifier again); `filter` over `List<Mut T>` is a new std overload answering `Mut List<proj(list) Mut T>` (`Vec<usize>` on Rust); sibling rule; picks are places (`(get(xs, 0) ?: unreachable!()).hp = 5`). Closed a rustc divergence (writing through a borrowed element from an iterator `filter`, now `ref-handle:no-place-write`). Agent's calls §0cc 1–7 (notably: **poisoning by nested roots is whole-value**, not per tuple position as Projections.md says; `filter` over `List<Mut T>` as a second overload renames the iterator one in generated code; only a `Mut` written on the nested element makes a position). Left §0cc: per-position poisoning; tuple stores into a list of projection pairs need a bound pair; positions into a struct or map. The rustc-refused uses of a position list (`get(hurt, 0)`, passing `hurt` on, `enumerate(hurt)`) are folded into P5 as its first item.

- 2026-11-17 P5a done: on Rust a list of positions is walked by `for` and
  measured by `size`; any other use of the local (`get(hurt, 0)`, passing
  it on, `enumerate`) is `rs-pos-list:unsupported` rather than a rustc
  error (Kotlin runs them). Rendering them is listed in ROADMAP §0cd.
- 2026-11-17 P5b done: `SlotDecl::Root`; a use's roots are the leading
  bare names of its value arguments (`split_roots`), a result's are its
  lends (`parser::struct_root_names`), a parameter leaves them off, a
  `let` writes them checked as a set; rooted `Box<proj(xs) Str>` allowed.
  ROADMAP §0cd: agent's calls, the `?hash` DECISION, the generic-literal
  defect (predates P5).
- 2026-11-17 P5c-1 done: `proj-root-slot:writable-unrooted`; a fn
  answering a view of `d` lends `d`; Rust refuses writable views
  (`rs-view:unsupported`), Kotlin runs Projections.md's `Window`;
  Projections.md's `Window` example fixed (`proj(w) T`, no scalar
  assignment). P5c-2 is ROADMAP §0cd items 1–7 (Disjoint between views,
  the four `Split` gaps, destructuring, std `Split`, the Rust rendering,
  the Kotlin trap).
- For the final report (from P5): commits `9a6ea52c` (P5a), `5e95310a`
  (P5b), the P5c-1 commit. Agent's calls in ROADMAP §0cd (roots first and
  all-or-none; a result's roots are lends by the parser; the type does not
  carry roots; a written root on a parameter refused; a view's limits are
  the borrow rules' ids), DECISION on `struct HashMap<K, V>(?hash, ?eq)`,
  found defect (generic struct literal holding a projection is unlinked,
  predates P5). Projections.md's `Window` example fixed.

- For the final report (from P5a–P5c-1, `9a6ea52c` `5e95310a` `8e11f81b`): position-list uses Rust cannot render are refused (`rs-pos-list:unsupported`), not rendered; root slots on structs built (`SlotDecl::Root`, `proj-root-slot:*`), `Box<proj(xs) Str>` allowed; writable views checker side built, Rust refuses every writable view (`rs-view:unsupported`), Kotlin runs the `Window` example. **Projections.md fixed by the agent** (the `Window` example's `get` was `proj(w) Mut T` over `T` elements and assigned a whole `Int` through a projection; now `proj(w) T` and `p.hp = 7` over `Deque<Mut Player>`). DECISION §0cd: `struct HashMap<K, V>(?hash, ?eq)` short slot form (recommend (a): write the full typed form in the page). Agent's calls §0cd (roots first and all-or-none; result roots become lends in the parser; the type does not carry its roots, fate links do; a written root on a parameter's struct is refused; a view's limits reuse borrow ids; sending a view to an actor not probed). Found (predates P5): a generic struct literal holding a projection is not linked to its root (`Box { item: get(xs, 0) … }` then `add(xs, …)`: Rust E0502, Kotlin prints the old element) — **a silent Kotlin divergence; fold into P5c-2a**.

- 2026-11-17 P5c-2a done: `FateLink::view` (a position carries the view
  it was answered through, so `Disjoint` between views spares it);
  `Split`/`split_at` check as Projections.md writes them (a `Disjoint`
  about a `proj Mut` sibling allowed, the literal's sibling is the stored
  local's own identity, `qual-depend-field:unproven-claim`, `assert!`'s
  default message "the value" when the subject's `to_str` cannot be
  filled); destructuring binds writable fields as positions with the claim
  between them; a generic literal holding a projection is linked (the
  silent Kotlin divergence). ROADMAP §0cd: agent's calls, the field-read
  gap, the `split_at` `at` DECISION; items 4–7 are P5c-2b.

- 2026-11-17 P5c-2b part 1 (Rust rendering of views, ROADMAP §0cd item 5)
  done: a view is its positions (`()` whole root, `(usize, usize)` array
  run), a fn taking one gets its root as a hidden `__vrN_` parameter, a
  call passes the argument view's root, a locator's handle through a view
  resolves at the root; the window, disjoint-windows and `Split` run data
  run on both backends. Refusals and the agent's call (the root's type is
  the writable fields' type) in §0cd item 5. Next: part 2 (`Split` in std,
  merge sort, position lists), part 3 (Kotlin overlap trap).

- 2026-11-17 P5c-2b part 2 done: `Split`/`split_at` in `std.core.array`
  (`at: Idx(xs) Int`, agent's call, to confirm), the merge sort run data
  destructures them on both backends, Projections.md's `merge_sort` fence
  fixed to prove its midpoint; `get(hurt, i)` over a list of positions on
  Rust. Passing a list of positions and `enumerate(hurt)` stay refused
  (§0cd item 7). Next: part 3 (the Kotlin overlap trap).

- 2026-11-17 P5c-2b part 3 done: Kotlin checks two writable projections
  one call takes (`salvoApart`) where Rust splits them; both trap `salvo:
  two handles to one element at <call>`; a wrong user `disjoint` run-data
  case traps identically. P5 is done; §0cd keeps what P5 refuses (items 5
  and 7) and the agent's calls to confirm (`split_at`'s `Idx`, a view's
  root type).

- For the final report (from P5c-2a, `4aadede8`): `Disjoint` between views spares their positions only when the view type declares its own `disjoint` (std's generic identity test spares nothing: two windows onto one range pass it); a view changed in place loses its claims; `Split` declarable, buildable, destructurable (`qual-depend-field:unproven-claim`); the silent Kotlin divergence of an unlinked generic struct literal is fixed. **DECISION §0cd: `split_at`'s `at: Idx(xs) Int`** refuses Projections.md's `split_at(xs, size(xs) / 2)` and splitting at the end; agent recommends keeping `Idx` and proving the index in `merge_sort` (taken as agent's call for P5c-2b's std `split_at`). Agent's calls §0cd (a position carries the first view on its way; a `Disjoint` without its own `disjoint` is kept but spares nothing; only a `Disjoint` of the sibling exempts a `proj Mut` sibling; `unproven-claim` replaces the old mismatch for `Cursor`-style claims too; a destructured writable field's borrow becomes the root's own data). Left: a field read of a writable view field (`sort(s.left)`) is still no place; destructuring is the way.

**Resume steps:** `git log --oneline -12`, `git status --short`
(`demo/demo.sv`, `.vscode/`, `SLICES.md`, `DATA_STACKS.md`, `tmp-clean.log`
are the user's: never stage, revert or edit). Find the first piece not
`done`. Uncommitted edits besides the user's files mean an interrupted
sub-agent: re-delegate the piece with a RESUME NOTICE listing the modified
files (review, keep/finish/fix/drop, report). `df -h .` under ~10 GiB free:
empty `tmp/` (keep `tmp/timelog.txt`), `git worktree prune`, `rm -r
target/base` if present.

**Standing rules** (the 2026-11-14 batch's, unchanged): delegate each piece
to `gpu-coder` with a self-contained prompt (AGENTS.md, the decisions
verbatim, files and rules to read, tests to add); explicit-path commits,
short imperative message, warm `cargo nextest run --no-fail-fast` before
each; fix every failure before re-running; include this file updated in
each commit; empty `tmp/` after each commit; never push; language calls
not settled below go to ROADMAP as DECISIONs (or "agent's call, to
confirm" when blocking); prefer data tests; flag suite times over ~100s;
fresh nextest before handing over; retire this file as the last commit.

### The user's answers (2026-11-15)

- **Q1 (c):** every shape change poisons, `add` included; record in
  `docs/compiler/Projection-Rendering.md`.
- **Q2 yes:** one face by declared result type (path fn for `proj(c) Mut X`
  and generic `proj(c) T`; borrow for a concrete read-only `proj(c) X`).
- **Q3:** `Disjoint` takes its test as a qualifier implicit the standard
  way, `qualifier Disjoint<T>(a: T, ?disjoint: (T, T) -> Bool) for T`; the
  implicit may be dropped in annotations where irrelevant. std overloads:
  element identity (`!same`), array-range non-overlap; a view's author
  writes `disjoint(a: W<T>, b: W<T>)`.
- **Q4 (a):** inside a `scope`, `.Thing` resolves against the scoped
  namespace first; the expected-type suffix rule stays outside scopes.
- **Q5 agreed:** innermost scope only; contextual keyword at statement
  position; places and namespaces only; terminal `scope x ...`; `.f(a)` is
  `x.f(a)`; no `.name` in patterns.
- **Q6 either:** agent's choice: `proj Str` renders `&str` (P2b).
- **Q7 yes** for now: `List`/`Map`/`Deque`/`Str` stay platform locators; a
  Salvo rewrite of std's containers is a later project (ROADMAP).
- **Q8 parked:** multi-dimensional arrays to ROADMAP.
- **Q9 agreed:** both parameter spellings; **and an error when a `proj` is
  consumed** (a move of a wholesale projection: today's refusal under
  [proj-readonly]/[fate-derived-readonly] gets a clear id and message in
  P3).
- **Q10 deferred:** §0bp/§0bs/§0bu/§0bv untouched; §0bw deleted by P1.
- **Q11 agreed:** `get` total and optional overloads; `at` retired; `Ref`
  fns group becomes `fn get(c: C, l: L) -> proj(c) T?`; `update` stays.
- **Q12 agreed:** `p: Mut X` and `p: proj Mut X` left as written in sweeps.

## Plan (2026-11-15, after the design was accepted)

The design is `docs/language/Projections.md` (part 2) and Part 1 below
(`scope`). One commit per piece, a warm nextest before each, a fresh one
before handing over; the standing rules of the 2026-11-14 batch apply.

| # | piece | depends on | meaning sweep | status |
|---|---|---|---|---|
| P0 | Rust renames (`Walk`→`Proj`, `walk*`→`resolve*`/`resolve_split`, `__Path_`→`__Proj_`); spec prose "mint"→"locator"; place definition into LANGUAGE_SPEC | — | none | done |
| P1 | `scope x { .f }` / `scope X { .Thing }` / terminal `scope x ...`; retire W7 aliases (`[let-alias]`, `desugar::lower_aliases`, `Expr::PlaceAlias`, pattern `ref`/`proj` fields), keep the annotation check; LSP hover/completion after `.`; voids ROADMAP §0bw | Q4, Q5 | the W7 run/check data; demo pattern | done (completion after `.`: ROADMAP §0bx) |
| P2a | `Array<T>` spelling, retire postfix `T[]`; `NotSame`→`Disjoint` in std and spec | — | every `T[]` (variadics, `array_of`, `array_by`), every `NotSame` | done |
| P3 | **The word and the locator.** `ref(c) Mut T`→`proj(c) Mut T`, `ref` retired; `proj Mut X` means writable; `get` is the locator, `at` retired; root rule (read-only optional, writable inferred with one candidate, required with more, `proj(a, b) Mut` refused); refined one-face rendering; checked roots on locals (D) + hover | P2a, Q1, Q2 | every `ref`, `at`, `proj Mut`; std, examples, modules/aws, tests, docs | done |
| P2b | Range step `arr[a..b]` as a place; std `array.sv` (`slice`, `split_at`/`Split`, `sort`, `reverse`, `fill`, `binary_search` over `Array<T>`), `List` slicing through its host array, `substr -> proj(s) Str?`; `Disjoint` on array slices as an intrinsic | P3, Q6 | `sub_list`, `substr` callers | done (P2b-1 `0c3d18f7`, P2b-2) |
| P4a | User-written locators: index/range step on an array field in a locator body, loops over bound handles as search loops, `Proj` impls for user `(container, element)` pairs, locator closures for `proj Mut` fn types | P3 | none | done (ROADMAP §0cb) |
| P4b | Roots on nested positions: `List<proj(c) T>`, `(proj(xs) T, proj(ys) U)`; retire `holds`; `List<proj(xs) Mut X>` as positions; sibling-aliasing rule for projections in one value | P4a | every `holds`; `filter`, `zip`, iterators | done (P4b-1, P4b-2; ROADMAP §0cc) |
| P5 | Writable views: `struct W<T>(d)` root slots (with `?` fn slots), writable `proj(d) Mut` fields, view = projection of its root (lend, poison, exclusivity), root elided in params / named in results, Rust root-alongside rendering, `Disjoint` per-type test (Q3), struct-literal sibling claim check, `assert!(x is Q)` establishing | P4b, Q3 | `[proj-type-arg]` lifts | in progress (P5a, P5b, P5c-1 done; P5c-2 is ROADMAP §0cd) |
| P6 | Docs: Projections.md replaces Mutable-Handles.md and the projections half of Deductions-and-Ownership.md; LANGUAGE_SPEC rules (`[proj-*]` rewritten, `[ref-*]` retired); retire this file | all | — | not started |

Parked (ROADMAP, not in this plan): multi-dimensional `Array<T, N>` syntax
vs `Grid` in std (Q8); field-set projections; `Arena<T>`/`Key<T>` in std;
`add` preserving projections (Q1); generic `is`/`!is` bounds.

### Open questions before P1/P3 start

- **Q1. `add` and rendering: DECIDED (c), 2026-11-15.** Every shape change
  poisons, `add` included; the page is edited. Reasoning: `preserve Idx` is
  a trusted declaration whose worst case is a bounds trap (a claim about a
  value); a `preserve proj` (spelled `=> list: preserve proj`) would be
  trusted too, since even a Salvo-written `add` reassigns `list.items` on
  growth and the compiler cannot know index `k` still denotes the same
  element, and under the borrow rendering its worst case is a dangling view
  / rustc refusing accepted code. Only under paths everywhere (a) would it
  fall into `Idx`'s trust class; reopen then. `swap` shows the invariants
  differ: it preserves `Idx` and must poison projections.
  **`disjoint` by a view's author is safe in the same model:** the predicate
  is *run* at the `is` test, not trusted; a wrong one is a logic error of
  the author's type (same class as a wrong `eq`/`hash` or `qualifies`), and
  can never materialize two `&mut` together, because uses re-resolve and
  the one simultaneous materialization (`resolve_split`) checks the two
  positions itself and traps on overlap, on both backends.
  **Recorded as `docs/compiler/Projection-Rendering.md` (2026-11-15), the
  decision record to start from if this is reconsidered.** Summary: parameters stay borrows either
  way (the caller materializes); the question is *held* projections. Costs:
  a bounds check per read instead of a dereference; the read-only root
  default ("every kept parameter") stops working, since a position needs one
  root (or a root enum across parameters, which does not exist); read-only
  views lose self-containment and every function taking an iterator, view
  or list of projections grows hidden root parameters (`map(root, it, f)`),
  generic over the root; non-places (lambda/opaque/host results) still need
  borrows or must be refused for holding; generics over iterators grow a
  `__P: Proj<It, T>` parameter; not built. Buys: `preserve proj` in `Idx`'s
  trust class (`add` preservation), no lifetimes in generated Rust, one
  rendering (modulo non-places), Kotlin parity for free. Decisive: the root
  default and the hidden parameters are language-visible changes for a
  backend reason. And (c) is reversible in the right direction only:
  relaxing poison later accepts more programs and breaks none; starting
  with preservation and retracting it would break programs.
- **Q2. One face, refined.** A `proj(c) Mut X` or generic `proj(c) T` result
  renders as a path fn; a concrete read-only `proj(c) X` result as a borrow.
  Confirm.
- **Q3. `Disjoint`'s test per type.** An implicit `?disjoint: (T, T) -> Bool`
  on the qualifier; std's two intrinsics (element identity, array-range
  non-overlap) are its overloads for elements and arrays; a view type's
  author writes `disjoint(a: W<T>, b: W<T>)`. Confirm the mechanism.
- **Q4. `scope` and the leading-dot type shorthand.** Inside `scope Json`,
  `.Thing` resolves against the namespace; outside, today's expected-type
  rule. Precedence (scope first) now, retire the expected-type form later
  or never. **DECISION.**
- **Q5. `scope` details.** Innermost scope only; `scope` a contextual
  keyword at statement position; places and namespaces only; terminal
  form; `.f(a)` is `x.f(a)`. Confirm.
- **Q6. `proj Str` as `&str`.** Today `proj Str` renders `&String`; string
  slices need `&str`. Change every `proj Str` to `&str` in P2b. Confirm.
- **Q7. std's platform containers.** `List`/`Map`/`Deque` are platform
  types, so their `get`/`slice` stay platform locators whose position the
  backend writes (as `at` is today). User containers are pure Salvo.
  Confirm.
- **Q8. Multi-dimensional arrays.** Park `Array<T, N>`; `Grid<T>` in std
  becomes possible after P5. Confirm parking.
- **Q9. Parameter spelling.** `p: Player` (kept) and `p: proj Player` both
  stay, meaning the same. Confirm (the page says so).
- **Q10. Earlier batch's open calls** (ROADMAP §0bp, §0bs, §0bu, §0bv) are
  unrelated and still yours; §0bw is voided by P1.

## Where this came from

W7 (`4c8b8637`) added `ref`/`proj` *place aliases* (`let pos = ref p.pos`,
`let { str, ref pos } = parsing`). They work by substituting the place at
every use, so both backends agree. But they made a third kind of "value
over there": projections (`proj`), references (`ref(c)`) and aliases. The
user's reading (2026-11-15): sometimes a projection is an alias, sometimes a
reference is, and the vocabulary of borrows is the wrong one for what the
demo wanted, which was a shorter way to write `parsing.pos` many times.

---

## Part 1 — `scope` blocks (decided)

```salvo
scope parsing {
  // .pos is parsing.pos, .str is parsing.str
  while ++.pos is Idx(.str) {
    …
  }
}

scope Json {
  …
  return .UnexpectedValue { … }
}

scope parsing ...      // terminal form: the rest of the block
```

`.name` inside `scope x { … }` is `x.name`, by rewriting, before the checker
sees it. There is no binding, so no alias lifetime, no "the base cannot move
while the alias lives", no "`ref` needs a `Mut` base": `.pos++` is checked
exactly as `parsing.pos++` is. The explicit dot is what Pascal's and
JavaScript's `with` lacked: a bare `pos` is never ambiguous between a local
and a field.

W7's two alias forms are **removed** (no compatibility). What stays from W7
is the annotation check that closed the old defect (`let pos: ref Int =
p.pos` silently dropped the `ref`; it is refused now and stays refused).

### Design points, with the agent's recommendation

| point | recommendation | status |
|---|---|---|
| What may be scoped | a place (a local or parameter, or a field path off one) or a namespace. Not an expression: `scope parse(s) { … }` would need a hidden binding, and `let` does that | built |
| Nesting | `.x` refers to the innermost scope only; no search through enclosing scopes. One rule, and an inner scope hides the outer rather than merging | built |
| The existing leading-dot shorthand | today `.Thing` resolves against the *expected type* by path suffix ([mod-namespace]: `is .S`, `return .S { … }`). Inside `scope Json`, `.UnexpectedValue` resolves against the namespace. Either a precedence (scope first, expected type second) or let `scope` replace the expected-type form. Agent: replace over time; the expected-type rule is the more magical of the two. A meaning change for `when` arms either way | built: precedence (Q4 (a)); a place scope keeps the expected-type rule (agent's call) |
| Calls | `.f(a)` in a struct scope is `parsing.f(a)`, i.e. `f(parsing, a)` [fn-member-call]; in a namespace scope it is `Json.f(a)`. Falls out of the rewrite | built |
| Terminal form | `scope x ...` for the rest of the enclosing block, like `namespace X ...` and the other [expr-terminal-scope] forms | built |
| Patterns | untouched: a struct pattern cannot contain `.pos`; W7's pattern form goes with the aliases | built (untouched) |
| A scoped handle | a bound handle is a place, so `let h = at(xs, 0)!; scope h { .hp -= 10 }` works; `scope at(xs, 0)! { … }` does not (not a place) | built |
| LSP | hover on `.pos` shows `parsing.pos: Int`; completion after a lone `.` inside a scope offers the scoped struct's fields or the namespace's members | hover built; completion after `.` is ROADMAP §0bx |
| Keyword | `scope` as a contextual keyword at statement position, like `namespace` at item position: `scope` stays an ordinary identifier elsewhere | built |

Things to sweep when building: the demo (`parsing.(str, pos) = (str, pos)`
check-ins become unnecessary under `scope parsing`), the W7 run/check data
(`run/handles/place_aliases.sv`, `check/places/place_alias.sv`), the
`[let-alias]` rule, `desugar::lower_aliases`, `check_alias_let`,
`Expr::PlaceAlias`, the formatter's alias printing, and
`docs/language/Data-and-Types.md` / `Mutable-Handles.md`.

---

## Part 2 — one concept of reference (in design)

### 2.1 What exists today

| spelling | meaning | Rust | Kotlin |
|---|---|---|---|
| `proj T`, `proj(p) T` | a borrow that has forgotten where it lives; read-only [proj-type] [proj-readonly] | `&T` | the object itself; a scalar is a copy [copy-scalar-free] |
| `ref(c) T` | a position in `c`; read-only [ref-handle] | a path from `c` [rs-path] | the element (host `get`) |
| `ref(c) Mut T` | a position you may write through | a path; `&mut` at the use | the element |
| fate link (inferred) | `let m = n.name`: `m` is derived from `n`; shown as `proj` in hover, not in the type [fate-link] | — | — |
| W7 alias | textual place substitution | the place | the place |

Rules that shape the space:
- `X <: proj X` free; `ref(c) T <: proj T` free; **`proj → ref` does not
  exist** (a borrow has forgotten its position, and a position is never
  recovered) [ref-handle].
- A mint (a fn whose result has a `ref(c)` arm) must answer a **place**: a
  field path, a search loop's element, a bound handle, another mint's
  result, `None`. Returning a reader's result is refused [ref-handle].
- Which parameters a result borrows from is part of the signature: written
  (`-> T holds proj(c)`, `-> proj(p) T`, `-> ref(c) T`), else **every kept
  non-Copy-scalar parameter** [proj-infer]. The default only over-links.
- A `proj` value without `Mut` is read-only; `proj Mut X` exists and its
  `Mut` grants nothing (it is the element's type, kept so generics bind
  `T = Mut X`) [proj-readonly].
- Exclusivity (a borrow and a mutation of its base cannot both be live) is
  enforced by the IR flow pass's poison rules [fate-poison]
  [flow-place-invalidate], not by anything the user writes beyond the
  provenance argument.
- std's `at` for `List`, `Deque` and `Map` are platform primitives whose
  position the Rust backend writes (`platform_loc_body`); on Kotlin they are
  the host's `get` [rs-loc]. A Salvo mint renders only as its path fn: no
  second "borrow-answering face", no per-call-site choice (user decision
  2026-10-10).
- Rust search loops inside a mint lower to indexed loops so `return e`
  answers a position [rs-loc]. Fn types whose return has a `ref` arm render
  as locator closures, which is how a handle crosses a lambda.

### 2.2 The two warts

1. **`Mut` means two things.** In `ref(c) Mut T` it is the permission to
   write through; in `proj Mut X` it is inert decoration. Same word, same
   position, different force.
2. **Provenance is written on results and invisible on locals.** The user's
   complaint "it is sometimes illegal to have a `proj Str` and the `Str` it
   came from both in scope, and there is no way to express this" is this:
   the exclusivity exists, the flow pass enforces it, and the only spelling
   of it is `proj(p)` / `ref(c)` on a *return type*. A local's link is
   inferred and shown in hover only.

### 2.3 Why there are two words

Not two concepts: two **representations**. Any number of read-only borrows
may coexist and can be `&T` or a Kotlin object reference. A writable borrow
cannot be held as `&mut` beside anything else on Rust, and on Kotlin a
writable borrow of a scalar element (`Int` in an array) has no
representation at all, because the JVM has no addresses. So a writable
borrow has to be a **path re-walked at each use**, which is why `ref(c)`
names its root, why `proj → ref` does not exist, and why a mint must return
a place. Unifying the word moves this split from the type into a per-binding
mode the checker infers (it already infers mode per handle binding
[ref-handle]); it does not remove it.

### 2.4 Options

**A. Keep `proj` and `ref(c)`; retire only the aliases.** `scope` removes
the third concept. Wart 1 stays. No sweep.

**B. One word, permission by placement.** `ref(c) X` is a read-only borrow
(today's `proj` and read-only `ref`); `ref(c) Mut X` is a read-only borrow of
a `Mut X` (today's `proj Mut X`); `Mut ref(c) X` is the writable position
(today's `ref(c) Mut X`). `Mut` qualifies what it prefixes, as everywhere
else. The one surviving rule: a `Mut ref` comes only from a place or a
mint (today's `proj → ref` refusal, restated as "you cannot add `Mut` to a
ref"). `get`/`at` stay split. Cost: a repo-wide meaning sweep, since
`ref(c) Mut X` changes meaning.

**C. `ref Mut X` is writable, `ref X` is not** (the user's proposal; the user
leans here). The type says it: a ref to a `Mut` thing can be written
through. This collapses `get` and `at`: `get(list: List<T>, i) -> ref(list)
T` at `T = Mut Str` answers a writable ref. Whether a particular `ref Mut X`
*may* be written is then a checker fact with two parts: the element is
`Mut`, and the ref is a **position** (it came from a place, a mint, or a
locator fn value). A `ref Mut X` that is not a position is refused where it
is written through, with the mint rule as the remedy. Read-only refs are
free: any expression that borrows may produce one.
- A read-only borrow of a `Mut Str` element is spelled `ref Str`: the
  element's `Mut` is dropped, which loses nothing for a read (today's `proj
  Mut X` cannot use it either) but changes generic binding (`T = Str`, not
  `Mut Str`). Needs a std sweep.
- Representation per binding on Rust: a `ref Mut X` only read renders as
  `&X`; one that is written renders as the path. The mode inference exists;
  what changes is [rs-loc]'s "a mint renders only as its path fn, no
  per-call-site choice": a `get` that is sometimes a reader and sometimes a
  mint needs either two faces or paths everywhere (every `ref`-returning fn
  answers a position; reads then walk it). Agent: paths everywhere is the
  simpler rule and matches "positions are preserved, never recovered"; its
  cost is an index plus bounds check per read in place of a pointer.
  - **"One face" refined** (2026-11-15). Positions do not replace borrows
    in general: parameters stay `&T`/`&mut T` (a `ref Mut Player` parameter
    with no container in scope is plain `&mut Player`, materialized by the
    caller), field paths bound to locals stay `&p.name`, struct view fields
    stay `&'a T`, closures borrow their captures, and walking a path is
    itself a borrow for the duration of the expression. Positions appear
    only as the *result* of a fn whose body answers a place, and in locator
    closures. And a read-only result whose body is not a place (a lambda's
    result, an opaque `T`, a host reader) has no path to answer, so "every
    `ref`-returning fn is a path fn" cannot be the rule. The statable rule:
    a fn whose result is `ref Mut X`, or `ref T` over a type parameter `T`
    (which may be instantiated at a `Mut`), renders as a path fn and its
    body must answer a place; a fn whose result is a concrete read-only
    `ref X` renders as a borrow, as readers do today. One face per fn,
    chosen by the declared result type, never per call site.
- Two writable refs from one container at once is today's `at` problem,
  solved by `Disjoint` (then `NotSame`) [ref-disjoint]. Nothing new, but more programs reach
  it once `get` hands out writable refs.
- `Idx`-total overloads, `update`, and the host `at` primitives re-home
  onto `get`.
- Kotlin: a writable ref to a scalar element (array of `Int`, `IntBuffer`)
  needs the path representation too (`arr[i] = arr[i] + 1`); today a handle
  is "the element", which only works for objects. Agent: Kotlin paths for
  scalar elements, identity for objects, chosen by the element kind.

**D. Checked provenance on locals.** Orthogonal to A–C. Allow `let s:
ref(xs) Str = get(xs, 0)` as a *checked* statement (today it is hover
decoration): the checker verifies the value is rooted in `xs`, and the
flow pass's exclusivity between `s` and `xs` is now something the program
says. The base never names its borrowers, in Salvo as in Rust; that
direction stays inferred. Small under any of A–C. The user leans here too.

### 2.5 Handing out refs in pure Salvo (the user's first question)

Supposing std had a Salvo-written array list over `Array<T>`, and a Salvo-written
hash map over buckets. What does a mint look like, and what does the
language need for it?

**An array list.**

```salvo
struct ArrayList<T> canbe Mut {
  items: Array<Mut T>
  len: Int
}

fn get<T>(list: ArrayList<T>, index: Idx(list) Int) -> ref(list) T {
  return list.items[index]            // a field step, then an index step
}

fn get<T>(list: ArrayList<T>, index: Int) -> ref(list) T? {
  if index is Idx(list) { return list.items[index] }
  return None
}
```

The body answers a place: `list.items[index]`. [rs-path] already has the
path type for it (field and tuple steps, list/deque/array indices), so Rust
walks `list.items[__h1__]` at each use, and Kotlin either holds the element
(an object) or walks the same path (a scalar). The checker's place grammar
for mints today is "a field path, a search loop's element, a bound handle,
another mint's result"; **an index step on an array field is the one
addition** needed, and only arrays are primitive here (the subscript `x[i]`
is a place by [col-index-resolve]). Verify by probe when building: whether
`return list.items[index]` is accepted by `has_ref_arm`/`promote_proj_to_ref`
today, and what the IR's `refs` builder does with the index step.

**A hash map.**

```salvo
struct Entry<K, V> canbe Mut { key: K, value: V }
struct HashMap<K, V>(?hash, ?eq) canbe Mut {
  buckets: Mut ArrayList<Mut ArrayList<Mut Entry<K, V>>>
  …
}

fn get<K, V>(map: HashMap<K, V>, key: K) -> ref(map) V? {
  let bucket = get(map.buckets, bucket_of(map, key))      // delegate: a mint's result is a place
  for e in bucket {                                         // search loop over a place
    if e.key == key { return e.value }                     // the element, then a field step
  }
  return None
}
```

Three pieces of today's rules compose: delegation to another mint
(`get(map.buckets, …)` answers a position in `map`), a search loop whose
subject is a place (so its element is a position; Rust's indexed-loop
lowering [rs-loc] already does this for a `for` *directly over a list*; it
must also accept a loop over a bound handle), and a field step off the
element. The path is `(bucket index, entry index)` plus the field `value`,
which [rs-path]'s "tuple of dynamic positions" covers. Nothing here is
host-written.

**What the language needs for this to be user-writable**, as a checklist:

1. The place grammar a mint may return: field steps, **index steps on an
   array**, a search loop's element where the loop's subject is itself a
   place (a parameter, a field path, or a bound handle), a bound handle,
   another mint's result, `None`, `x ?: unreachable!()` of those.
2. Delegation through locals: `let bucket = get(…)` then returning from a
   loop over `bucket` (today's rule allows a bound handle; check that a loop
   over one is a search loop).
3. Under C: `get` is the mint. Under A/B: this is `at`, and `get` stays a
   reader that happens to be the same body minus the `ref` arm, which is the
   duplication C removes.
4. Generic containers: a path type per `(container, element)` pair is read
   off type definitions [rs-path]; a Salvo struct is such a definition, so
   nothing new, but `Array<T>` inside a generic struct must give a path step the
   backend can type (`usize`).
5. Kotlin scalar paths (2.4 C's last bullet).
6. The `Idx(list)` claim for a user container: `Idx<C>(c: C)` already takes
   any container with a `size` [col-idx], so `Idx(list) Int` works on an
   `ArrayList` once `size(list: ArrayList<T>)` exists.

**Positions that cannot be written in Salvo**: a borrow produced by a
lambda's result (`map(xs, (x) -> x.name)` elements), by an opaque generic
`T` that happens to be a borrow, or by a host reader, is **not** a position
and never becomes writable. Under C these are the `ref X` that cannot be
upgraded; the refusal is at the write, naming the mint rule. This is the
same line today's `proj` draws, drawn by the checker's facts instead of by
a second word.

### 2.6 Does a read-only `ref Str` need its container at a fn boundary? (the user's second question)

**No.** Two things make a result name its source, and only one applies to a
read-only ref:

- **Fate.** The caller must know which argument the result is linked to, so
  that moving or mutating that argument poisons the result. This is needed
  for read-only refs too, but it does not need a *name*: [proj-infer]'s
  default already links the result to **every kept non-Copy-scalar
  parameter**, and that default is sound (it only over-links). `-> ref Str`
  with no `(p)` means "borrowed from some kept parameter"; `-> ref(p) Str`
  narrows it to `p`, so the caller may mutate the others. Rust: `&str` with
  elided lifetimes, the same default.
- **Representation.** A writable ref is a path and a path has one root
  (its type belongs to a `(container, element)` pair [rs-path]), so a
  writable ref must know its container. Several candidate roots across
  *different parameters* would need a path enum over parameters, which
  [rs-path]'s "several ways" enum covers within one container but not
  across them.

So the rule the agent recommends under C:

- `ref T` (read-only): the source is optional. Unnamed, it is every kept
  non-scalar parameter; named, exactly those.
- `ref Mut T` (writable): the source is **required when the fn has more
  than one kept non-scalar parameter**, and **inferred when it has exactly
  one** (a `get(list, index)` with `index: Int` has one candidate). A
  writable ref with no possible root (no kept non-scalar parameter) is an
  error at the declaration.

This is the "written wins, simple default" shape: the annotation is never
needed where the answer is forced, and never guessed where it is not.

### 2.7 Cases to work through before deciding

Each needs an answer under the option chosen. The user asked for more cases;
these are the ones the agent can see, with today's answer where one exists.

| # | case | today | question under C |
|---|---|---|---|
| 1 | Two writable refs from one container (`let a = get(xs, 0)!; let b = get(xs, 1)!`) | `at` + `Disjoint` claim [ref-disjoint] [fate-elem-distinct] | same; reaches more programs |
| 2 | A ref into a ref (`get(get(teams, i)!.roster, j)`) | path composition [rs-path]; `E0597` on Rust is ROADMAP item 15.2 | same |
| 3 | A ref stored in a struct field | `proj` fields only [proj-field]; no writable ref fields | can a struct hold `ref Mut T`? Agent: no, unless the struct also names the root (reserved "link parameters" [proj-infer]); a view over a mutable path is where Rust itself needs lifetimes |
| 4 | A ref crossing a lambda | locator closures [rs-loc] | same; `ref Mut` in a fn type's result makes it a locator |
| 5 | A ref in a union arm (`ref Mut T?`, `ref A \| ref B`) | yes [proj-opt-slot] | same |
| 6 | A writable ref to a scalar on Kotlin | not representable (a handle is the element) | Kotlin paths for scalar elements |
| 7 | A ref through generic opacity (`T = ref Mut X`) | call-site retag [rs-proj-arm] | same; the body treats `T` uniformly, never writes through it |
| 8 | A ref across an actor/effect boundary | actors cannot return projections; platform handlers cannot mint [ref-handle] | same |
| 9 | A ref outliving a reassignment or move of its root | poisoned [fate-poison]; error at the next use | same, and D lets the program state the link |
| 10 | Writable iteration (`for e in Mut list { e.n++ }`) | [iter-for-elem-write]; iterator elements are `proj(p) T` [iter-yield-proj] | an iterator's `next` returning `ref Mut T` makes it a mint: its element must be a position in `p`'s source (`get(items, i)`), which the std iterators' bodies already are |
| 11 | Returning a ref to a local | refused: "a local that dies with this call" [proj-infer] | same |
| 12 | `copy(ref T)` | binds `T` to the element, answers owned `T` [copy-fn] | same |
| 13 | A read-only ref to a Copy scalar | erases: `proj Int` is `Int` [copy-scalar-free] | `ref Int` erases; `ref Mut Int` cannot (it is a position) |
| 14 | A writable ref whose fn has two kept containers | `ref(c)` names one | required annotation (2.6) |
| 15 | A `ref Mut X` from a reader that is not a position (a lambda's result) | `proj`; a write is refused | `ref X` only; writing is refused at the write with the mint rule as remedy |
| 16 | A mint over a `scope`d place (`scope list { return .items[i] }`) | — | the rewrite happens first, so the place is `list.items[i]`; nothing new |
| 17 | `ref Mut X` passed to a kept `Mut X` parameter | `ref(c) Mut X` satisfies a kept `Mut X` [ref-handle] | same |
| 18 | A `proj Mut X` element today (`get` on a `List<Mut X>`) | read-only; `Mut` inert | spelled `ref X`; the element's `Mut` is dropped on read |
| 19 | A kept `Mut X` parameter versus a `ref Mut X` parameter | a kept owned parameter already accepts a projection [proj-type]; `ref(c) Mut X` adds the anchor [ref-anchor] (aliasing freedom with `c`, caller must pass a handle into `c`, may be returned as `ref(c)`) | unanchored, the two mean the same: a ref is kept by nature (consuming a borrow is refused), and both render `&mut X`. Two spellings of one fact: the deduction clause or the type. Keep both, or make `ref` the only parameter spelling of "kept"? |
| 20 | `filter(list, keep) -> Mut List<proj T> holds proj(list)` | the default links the result to every kept non-scalar parameter (`list` and `keep`); `holds` narrows to `list`; the body is validated, so the statement can never say less than the body stores; dropping the container means copying (`filter_to`) [proj-infer] | spelled `-> Mut List<ref T> holds ref(list)`; same default and narrowing. Elements stored in a list are borrows, not positions (`Vec<&T>`), so filtering a `List<Mut X>` yields `List<ref X>`, read-only (cases 3, 18). To mutate what a predicate picks, filter indices (`find_all -> List<Idx(list) Int>`) and `get` by index: positions by hand, in Salvo. Later option, not now: `List<ref(list) Mut X>` as a list of positions rooted at the one `holds` source |

### 2.8 Roots inside types: link parameters (2026-11-15)

`holds proj(it)` exists because a borrow nested in a type (`List<proj T>`,
or `Enumerated.elem` inside `Emitted Enumerated<T>`) had nowhere to name
its root: the link was recorded against the whole result, and the opaque
struct case showed nothing in the written type. The 2026-09-25 call was
"postfix `holds` now, nested source later with link parameters". This
section is the "later".

**Roots live on positions in a type.** `Mut List<ref(it) T>` says every
element borrows from `it`; `(ref(xs) T, ref(ys) U)` has two positions and
two roots. A struct declaration has no value in scope, so it names roots
abstractly, as **link parameters**: `struct Pair<T, U, a, b> { first:
ref(a) T, second: ref(b) U }` (reserved since 2026-09-25; [name-casing]
parses it). These are Rust's lifetime parameters with one difference: at a
use site Salvo names the *value* borrowed from, never a region.

```salvo
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(ref(xs) T, ref(ys) U)>
// a later write to ys poisons .1 of every pair; .0 stays readable

fn filter<T>(list: List<T>, keep: (T) -> Bool) -> Mut List<ref(list) T>
// replaces `-> Mut List<proj T> holds proj(list)`

fn next<T>(p: Mut ListEnumerateIter<T>) -> Emitted Enumerated<T, p> | Finished
// Enumerated's one implicit link parameter, filled with p
```

**Required or precision?** The same line as 2.6. A writable ref held in a
type (`List<ref(xs) Mut X>` as a list of positions, `Vec<usize>`) can only
be walked at a use if the compiler knows to index `xs`: the root is
required. A read-only ref held in a type gains only precision from a named
root; unnamed, the default "every kept non-scalar parameter" stays sound.
So case 20's extension (positions stored in containers) and root-naming
are one feature, not two.

**Several roots for one position.** Read-only `ref(a, b) T`: fine, today's
"joined across branches is from both". Writable `ref(a, b) Mut X`: the walk
would need an enum over *containers*; [rs-path]'s "several ways" enum is
over paths within one container. Agent: refuse for now.

**Keeping the common case light.**
- A struct with `ref` fields and no written link parameters has **one
  implicit** link parameter shared by all of them (Rust's elision). A use
  site fills it as a trailing type argument (`Enumerated<T, it>`) or leaves
  it to the default. `Enumerated`, `ListIter`, `MapEntry` and every std
  view have one source, so none would write a link parameter.
- Locals keep their inferred fate links. Only signatures and struct
  declarations carry roots, as today.
- [proj-type-arg] (no `proj` type argument on a user struct, since `Box<proj
  Str>` would smuggle an undeclared borrow into a field) can lift: with the
  root in the argument (`Box<ref(xs) Str>`) the borrow is declared, as Rust's
  `Box<&'a str>` is.
- `holds` becomes redundant. Agent: retire it rather than keep it as sugar;
  one spelling.

**Rendering.** Read-only positions stay `&'a T` with a lifetime per link
parameter (Rust elides most of them today already). Writable positions held
in a type are path values (`usize`, or a path enum) and the type carries its
root as a link parameter; the use site walks `root[path]`. Kotlin: read-only
is the object (or a copy for a scalar); writable is a path for scalar
elements, identity for objects (2.4 C).

### 2.9 Open DECISIONs for part 2

- **Option**: A, B or C (user leans C), plus D (user leans yes).
- Under C: paths everywhere on Rust (one face) versus two faces per
  `ref`-returning fn (agent: one face, in the refined form of 2.4: the
  declared result type picks the face, `ref Mut X` and generic `ref T`
  results are path fns, concrete read-only `ref X` results are borrows).
- Under C: the source rule in 2.6 (optional on read-only refs; required on
  writable refs with more than one candidate root).
- Whether `ref Mut X` may be a struct field (case 3; agent: not now).
- The spelling of a read-only ref to a `Mut` element (case 18: `ref X`,
  dropping the element's `Mut`).
- Whether a kept parameter and a `ref` parameter stay two spellings of one
  fact, or `ref` becomes the only parameter spelling of "kept" (case 19).
- Link parameters (2.8): build them, with one implicit root per struct with
  `ref` fields; retire `holds`; lift [proj-type-arg]; refuse writable
  multi-root positions for now.
- The word (2.11): `proj` for both permissions, `ref` retired (agent
  recommends `proj`).
- Whether `add` preserves projections (2.11): possible only under one face;
  decide together with the rendering.
- Slices as a range step (2.12), reconciled with SLICES.md.

### 2.10 Precedent in other languages (2026-11-15)

What to learn, by lesson. Sources named so they can be checked.

**Naming the value, not a region.** Rust names regions (`'a`); its friction
concentrates where references are stored and abstract names must be
threaded. Swift's lifetime dependencies (with `Span` and non-escapable
types, SE-0446 and the lifetime-dependency pitch: a result depends on a
named parameter) and SPARK's ownership model (Jaloyan, Dross, Maalej, Moy,
Paskevich, "Safe Dynamic Memory Management in Ada and SPARK", 2018: an
*observer* or *borrower* of a **root object plus a path**, the owner
inaccessible meanwhile) both name the value, as `ref(c)` does. Polonius
(Rust's next borrow checker) models an origin as a set of loans of places;
Salvo's fate links are Polonius-shaped.

**Paths as the reference.** Swift key paths (`KeyPath` / `WritableKeyPath` /
`ReferenceWritableKeyPath`: permission in the type, `appending` is
delegation) and Swift's coroutine accessors (`_modify`, `read`/`modify`:
yield in-place access to an element, their `get`/`at` collapse). Lenses
(Haskell `lens`: `at k` is a `Lens' m (Maybe v)` = `at(map, key) -> ref(map)
Mut V?`; `ix` is a `Traversal` = a list of positions; composition =
delegation; cost a closure per step unless specialized, which the path enum
is). Generational indices in game engines (slot maps, ECS handles; C. West,
RustConf 2018): the reference is an index; the ABA hazard (index reused
after removal) is solved dynamically by generations, statically by exact
poison on structural mutation. **§0bv's unrefused `put` during a walk is
that hole; close it before `get` hands out writable positions.**

**Second-class references avoid lifetimes.** Hylo (formerly Val; Racordon,
Abrahams, mutable value semantics): `let`/`inout`/`sink`/`set` conventions =
kept / kept `Mut` / consumed / out; subscripts are *projections* that
`yield &self.items[i]`, the mint as ordinary code; projections are never
stored, so no lifetime parameters exist. C# `ref` returns and `ref` locals
(= W7 aliases) with ref-safety rules: no annotations, a returned `ref` may
come from any `ref` parameter (= [proj-infer]'s default), `scoped` narrows,
`ref struct` is stack-only (= case 3). The CLR GC tracks interior pointers,
so C# can hand out `ref` into arrays; the JVM cannot, which is why Kotlin
forces paths. Austral and Cogent: borrows tied to a block. **Lesson: storing
a reference is the step that costs lifetimes.** `filter -> List<ref T>` is
Salvo crossing that line; 2.8's link parameters with one implicit root are
the price, kept low by Rust's elision experience.

**Permission in the type.** Pony's reference capabilities (`iso`, `trn`,
`ref`, `val`, `box`, `tag`) with viewpoint adaptation (a field read through
a read-only reference is read-only = today's inert `proj Mut X`), scaling to
actors (case 8). Swift `borrowing`/`consuming` (SE-0377) with noncopyable
types (SE-0390) and the exclusivity law (SE-0176, enforced partly at
runtime because class references escape; Salvo's fully static poison is the
stricter choice).

**Takeaways for 2.9.** (1) C has precedent on both halves: key paths for
permission in the type, Hylo subscripts for mints as ordinary code. (2) The
2.6 default is C#'s ref-safety rule, workable without annotations. (3) Link
parameters are lifetimes; one implicit root is elision; expect `zip`-like
multi-root signatures to be rare and explicit. (4) Exact invalidation on
structural mutation first. (5) Yielding (Swift `modify`, Hylo projections,
std's `update(list, i, f)`) is the second rendering strategy for in-place
access if path re-walks ever cost too much; record, do not build.

**Follow-ups (2026-11-15).**
- *How Hylo avoids stored views for `filter`:* it declines to offer them. A
  projection exists only in the scope that yielded it, so `filter` is a copy
  (explicit in Hylo), a consuming `sink` that moves elements out, or an
  index list used later through a yielding subscript; lazy adaptors are
  projections too and die with their scope. Salvo has all three (`filter_to`
  / `copy`; `remove_back_while` / `partition`; `find_first` / `indices`) plus
  the stored view `filter -> List<proj T>`, which [proj-type-arg] allows on
  the intrinsic containers only: a halfway point (a view may live in a list,
  never in a user struct). [proj-anywhere]'s "a view of a temporary may be
  used within its statement but not bound" is Hylo's rule applied to one
  case. The 2.9 question "stored views, hence link parameters?" is where
  Salvo and Hylo part.
- *Linear types with borrow regions:* Austral's `borrow xs as r in R do … end
  borrow` (`&[T, R]`, `borrow!` for `&![T, R]`) opens a region `R` that is a
  type parameter in scope only inside the block, so a reference cannot
  escape; fns are `generic [R: Region]`. Cogent's `let! (xs) y = f xs in …`
  observes `xs` read-only for the body. The region is the *scope*. Salvo's
  borrow ends at the next invalidating flow event (NLL-like), unmarked in
  the source, with the error at the next use; Austral's ends at the block,
  with the error at the boundary. A borrow block would be redundant with
  `scope` plus poisoning; Austral's `generic [R]` is 2.8's link parameter.
- *Generational indices:* a key `(slot, generation)` whose removal bumps the
  generation, so a stale key answers `None`. In Salvo a key is a **value**
  (Copy, no root, no link) and so goes where a `ref` cannot: a struct field
  (case 3), handler or actor state, a `Map` key, an actor message, across a
  mutating loop. Solves long-lived positions without link parameters,
  graphs and recursive structures (ROADMAP item 17's "no finite path";
  arenas are Rust's idiom too), and cross-actor references (case 8). All
  ordinary std code: `Arena<T>`, `Key<T>`, `insert`, `remove`, `get(arena,
  key) -> ref(arena) Mut T?` is a mint by 2.5's rules, so a key becomes a
  position at its use through the one fn that validates it. `Idx(list) Int`
  is the static cousin. Cost: a lookup and a `None` branch per use.
  Complementary to static positions, not a replacement; an `Arena` in std
  lets the static model stay strict (no `ref` fields, no writable multi-root)
  without stranding stored-reference needs. **Candidate std addition.**

### 2.11 The word: `proj`, not `ref` (2026-11-15)

What a thing pointing into a list means after a structural mutation differs
per backend: a Kotlin object identity follows the object through `add`,
`swap`, `remove`, `sort`; a Rust `&T` dangles after an `add` that
reallocates (rustc refuses the `add`); a path/index survives `add` but names
the *slot* after `swap`/`remove`/`sort`. The only statement both backends
agree on is "unchanged shape, same element at slot `k`". **Today's total
poison rule exists so Salvo never has to choose a reading**, and under it
position and reference are indistinguishable.

- **`proj` is the honest word**: a projection is part of a whole, which
  says both that it has a root and that it dies when the whole's shape
  changes. `ref` imports the Java/Kotlin/C# expectation that an element
  reference survives container changes, which Salvo cannot meet without
  choosing a backend. Hylo ("projection") and SPARK ("observer/borrower")
  agree. Under C: `proj(xs) T` read-only, `proj(xs) Mut T` writable; `ref`
  retires. Agent's recommendation; user raised the question.
- **Can a projection survive `add`?** Soundly yes, but only when every
  projection is a *path* (2.4's one face): appending moves no existing slot
  on either backend. Then `add` / `insert_at(size)` `preserve` projections
  as they `preserve Idx` today [qual-preserve]; `remove`, `insert_at(k)`,
  `swap`, `sort`, `replace(k)` still poison. With `&T` read-only renderings
  the poison stays total (rustc would refuse the push). **The rendering
  choice decides which invalidation rule is possible**; one decision.

### 2.12 Slices: a projection with a range step (2026-11-15)

**Revised twice 2026-11-15 (user).** A mutable slice must swap/replace/sort
(Rust `&mut [T]`), so a list's own type cannot be its slice type: `proj(xs)
List<T>` is too weak, `proj(xs) Mut List<T>` too strong (grants `add`).
Options: S1 split the list's `Mut` into rearrange and resize; **S2 the
slice type is the array** (`Array<T>`: fixed length, `Mut` = replace and
rearrange), `slice(xs: Mut List<T>, a, b) -> proj(xs) Mut Array<T>`,
`List<T>` → `proj(xs) Array<T>`, `List<Mut T>` → `proj(xs) Array<Mut T>`,
algorithms written over `Array<T>` serve lists via `slice(xs)` (Rust `&[T]`,
Go slices); S3 user-defined slice view structs (needs writable projection
fields, case 3). **Agent recommends S2**; written into Projections.md. User
containers slice through their array field (`return list.items[a..b]`); the
only primitives are the array's range step and `substr`. `Str` is its own
slice type, read-only; char editing is a `Mut Array<Char>`. **Consequence
for the scalar question:** no `proj(c) Mut Int` exists, every scalar write
goes through a `Mut` struct or array, Kotlin needs no paths (an array slice
on Kotlin is array + start + end). **Spelling:** today `Mut Player[]` parses
`(Mut Player)[]` (qualifiers + base are the atom; `[]`/`?` apply to the
whole, which is what makes `proj(c) Mut T?` an optional handle), so the
array-level `Mut` needs `Mut (Player[])`. Agent recommends retiring `T[]`
for `Array<T>`, unambiguous like `List<T>` (sweep: variadics `...elems:
Array<T>`, `array_of`, `array_by`, tests, docs). The text below
is the earlier analysis, kept for the reasoning.

A slice is many values stored elsewhere, contiguous, named by one path: the
same kind of thing as an element projection with one more path step kind.

| step | projects onto | Rust |
|---|---|---|
| field | one field | `.f` |
| index | one element | `[i]` |
| map slot | one entry | `[slot]` |
| **range** | a contiguous run | `[a..b]` = `&[T]` / `&mut [T]` |

`proj(xs) Slice<T>` read-only, `proj(xs) Mut Slice<T>` writable; `Slice<T>`
a view type rendered `&[T]`/`&mut [T]` on Rust and a `(list, start, len)`
path or `subList` on Kotlin (`java.util.List.subList` is a live view that
throws on structural change of its backing list: dynamic poison).
- Composition: `get(slice, i)` delegates into `xs` (range step, index
  step) and answers `proj(xs) T`, rooted at the list; `Idx(slice)` claims
  translate by offset.
- Disjointness: `split_at(xs, k) -> (proj(xs) Mut Slice<T>, proj(xs) Mut
  Slice<T>)`, provably non-overlapping ranges (`NotSame` for ranges; Rust
  `split_at_mut`).
- Element-mutable, never structurally mutable: fixed length, no `add`, so
  the root's shape stays stable while it lives. The container-`Mut` /
  element-`Mut` split [ref-handle], with a slice holding only the second.
- Strings: `substr` copies and answers `Str?` today; `proj(s) Str` is
  Rust's `&str`, no copy (the demo's `"false" == substr(…)`).
- Needs: the range step in [rs-path]; `Slice<T>` with its root carried by
  the projection, not a field (avoids case 3); Kotlin's `subList` vs
  `(start, len)` choice (scalars need the path). **Reconcile with the user's
  SLICES.md (untracked, not read) before either moves.**

### 2.12b Multi-dimensional arrays and case 3 (2026-11-15)

- `Array<T>` respelling accepted (user); slices as arrays accepted for now.
- Jagged arrays are `Array<Array<T>>`. Rectangular: proposed `Array<T, N>`
  with a rank literal (type literals parse today), `Array<T>` = rank 1,
  `m[i, j]` element, `m[i]` drops a dimension (a contiguous row slice),
  `m[a..b, c..d]` a sub-rectangle. Sub-rectangles and columns are
  **strided**: not `&mut [T]`, not a start-and-end on Kotlin; they need a
  view with offset and strides (ndarray's `ArrayViewMut`) on both backends.
  Alternative: a std `Grid<T>` written in Salvo over a flat `Array<T>`
  (`get(g, i, j)`, `row(g, i)` as locators) with no compiler work, lacking
  only `[i, j]` syntax and strided views. A strided view is a struct holding
  a writable projection plus strides = **case 3**; decide case 3 first,
  then choose native `Array<T, N>` versus `Grid` in std (agent leans: lift
  case 3 generally, `Grid` in std, `Array<T, N>` as sugar if wanted).
- **Case 3** (a struct holding a writable projection) requires: a link
  parameter naming the root (no implicit root for writable); the struct
  value counts as a writable projection of that root for poisoning and
  exclusivity (two views need disjointness); rendering as position data
  (path + range) resolved against the root at each use, under one face, so
  no Rust lifetime. Not needed for S2 slices (contiguous); needed for
  writable slices of non-contiguous containers (deque ring, rope, grid
  column) and for user slice *types* with their own API (S3). Deferred for
  the first implementation; design link parameters so lifting it is one
  added rule, not a redesign. Recorded in Projections.md "not yet" as
  "writable views".
- **Superseded the same day (user): case 3 is IN the design.** "A
  user-defined slice just is this kind of writable struct projection."
  Rule: *a value that holds a writable projection of `c` is a writable
  projection of `c`*; covers structs (views) and lists (`Mut
  List<proj(squad) Mut Player>`, lifting the read-only-in-a-list
  restriction, which answers the user's first COMMENT). Written into
  Projections.md "Writable views": link parameter mandatory for a writable
  field; root elided in parameters, named in results, inferred/checked on
  locals; the view lends its root (poisoned by shape changes, poisons
  overlapping projections); locators chain (`get(w, i) -> proj(w) Mut T`);
  two views assumed overlapping; **`NotSame` becomes the type's own test**
  (identity for elements, a user `apart(a, b)` for a view type; exact
  mechanism open: an implicit on the qualifier, or an overload the claim
  resolves); a `split` carries the proof via a sibling claim `right:
  +NotSame(left) Window<T, d>` asserted in the type's own file (the `+Q`
  trust rule). Rust: a view is its positions (no borrow), and a fn taking a
  view receives the root alongside, as anchored parameters render today.
  Views cannot be stored past the root, sent, or be keys. Grid/strided
  array views are now ordinary std Salvo under this.

### 2.12c The user's COMMENTs on Projections.md, resolved (2026-11-15)

1. Lists of writable projections: allowed (above). Added rule: projections
   held in **one value** (a list, a view struct) are positions in one root
   like anchored parameters: may alias, no proof, a write through one leaves
   siblings standing; only the root's shape changes poison them, together.
   Two separate values into one root might share an element.
2. **Root spelling is the `()` slot form** (user): `struct Window<T>(d) {
   deque: proj(d) Mut Deque<T>, … }`, used as `Window<T>(q)`, elided in
   parameters (`w: Window<T>`), inferred/checked on locals. Read-only views
   declare no root: plain `proj T` fields, default root as for read-only
   results. Roots share the parentheses with fn slots, `?` marking slots
   (`Lookup<K, V>(m, ?hash)`). Replaces lowercase link type parameters and
   the trailing-type-argument idea; 2.8's text is superseded on spelling.
3. `show<T>` on Rust: a kept parameter is `&T`, so `T = String` for both an
   owned and a projected argument; `T = &String` only where a projection is
   stored into `T`-typed storage (`Vec<&String>`, `Emitted<&String>`,
   [rs-proj-arm]); a struct field doing so is where a declared root becomes
   a Rust lifetime.
4. Scalars: no `Mut`, so no writable scalar projection, so Kotlin needs no
   paths (depends on scalars never gaining `Mut` and `arr[i] = v` staying an
   array operation).

- **Array slices and `NotSame` (user question, 2026-11-15):** `split_at`'s
  halves are slices, not owned arrays, and a tuple cannot carry a proof
  between its elements. Fixed: `NotSame` on array slices tests range
  non-overlap (a backend intrinsic like `same`: Rust pointer ranges, Kotlin
  backing-array identity + bounds); `split_at` answers `Halves<T>(a) {
  left, right: +NotSame(left) }` declared in std's array file (the `+`
  trust rule), and destructuring keeps the sibling claim. The page no
  longer says the compiler "sees" range disjointness.

- **`NotSame` → `Disjoint`, and no `+` (user, 2026-11-15):** the claim is
  named `Disjoint` (std.core.ref rename), meaning non-overlap, which covers
  single and range projections alike. A result struct **states** the claim
  (`struct Split<T>(a) { left: proj(a) Mut Array<T>, right: Disjoint(left)
  proj(a) Mut Array<T> }`) and the function **proves** it before building
  the value (`assert!(right is Disjoint(left))`), the struct literal being
  checked against the field's claim. No trusted `+Q`, no declaring-file
  rule. `Disjoint`'s test is per type: identity for elements and range
  non-overlap for array slices (backend intrinsics), a user `disjoint(a,
  b)` for a view type. **Verify when building:** `assert!(x is Q)` must
  establish `Q` for the rest of the block (else `if x !is Q {
  unreachable!() }`), and a struct literal must check a sibling claim on a
  field.

### 2.13 Projections onto several positions: field sets and key ranges (2026-11-15)

The word comes from here: relational π projects a relation onto a column
subset, and an SQL view over it is live and write-through, updatable only
when columns map 1:1 onto base columns (the "only places" rule) with `WITH
CHECK OPTION` as its poison. Other precedent:
- **Field sets.** Rust allows disjoint field borrows inside a body but not
  across a fn boundary; Matsakis's *view types* (`fn f(&mut {a, b} self)`)
  are the parameter-type form. Row polymorphism (PureScript/Elm/OCaml) is
  the type-level side; lens `alongside`/`lensProduct` is lawful only for
  disjoint fields. Salvo has the signature half already (`=> h.tags: Mut`
  [deduce-field], [fate-field-disjoint]) but no view *value*. Sketch:
  `fn advance(c: proj(p) Mut { str, pos })`, the cross-function form of
  `scope parsing` and of what `let { str, ref pos } = parsing` reached for.
  Fields are disjoint by name: the easy case.
- **Key sets.** Java `SortedMap.subMap/headMap/tailMap`: live write-through
  views over a key range (a `put` outside the range throws; structural
  change of the backing map invalidates iterators), `keySet()`/`values()`/
  `entrySet()` live views. Rust `BTreeMap::range` (read-only range), the
  `Entry` API (a position that may be *vacant*: precedent for `at(map, key)
  -> proj(map) Mut V?` with an `or_insert`), `HashMap::get_disjoint_mut`
  (several entries at once, disjointness checked at **runtime**, since
  arbitrary keys cannot be proven distinct statically).

**The pattern**: a projection onto a set of positions (optics' `Traversal`);
lawful iff disjoint; where the proof comes from decides the feel:

| positions | disjointness | precedent |
|---|---|---|
| field set | by name, free | SQL π, view types, `alongside` |
| index range | arithmetic | `split_at_mut`, `subList` |
| key range (sorted map) | by order | `subMap`, `BTreeMap::range` |
| arbitrary keys/indices | claim (`NotSame`, `KeyOf`) or runtime check | `get_disjoint_mut` |

For Salvo: the path-step vocabulary of 2.12 generalizes to field, index,
slot, range, field set, key range. Not to build now; design the path type
so a step may select several positions, and record the field-set view as
the motivated next case (cross-function `scope`).

### 2.14 Vocabulary: place, root, projection, locator, path, resolve (user, 2026-11-15)

Three overlapping definitions of "place" exist today ([flow-place] for
narrowing: root plus fields and constant tuple indices, `arr[i]` carried but
never narrowing; [ref-handle] for what a mint may return: field path, search
loop's element, bound handle, another mint's result, `None`, `x ?:
unreachable!()`; W7's aliases: a field path off a local or parameter). One
definition for the user docs, which the spec rules then cite:

> A **place** is an expression that names storage rather than computing a
> value: a *root* (a local or a parameter) followed by *steps* (a field
> `.name`, a constant tuple index `.0`, an index `[i]` into an array or
> list, a key into a map). A name bound to a place is that place (`let h =
> get(xs, i)!` makes `h` the place `xs[i]`); so is the element of a `for`
> over a place; so is a pick whose kept arms are places and whose fallback
> never returns (`get(xs, i) ?: unreachable!()`). Everything else computes
> a value (a literal, a call that is not a locator, an operator, `copy(…)`,
> a struct literal, a branch yielding values). Steps are **static** (fields,
> constant tuple indices: name one location, so they narrow) or **dynamic**
> (an index, a key: need a runtime value, may alias, do not narrow). A place
> can be read, projected, written if its permission allows, and poisoned by
> a structural change above it.

| term | meaning |
|---|---|
| place | as above |
| root | the local/parameter a place starts from; for a projection, the `c` in `proj(c)` |
| projection `proj(c) T` | a value that is a view of a place in `c`; read-only, or writable with `Mut` |
| **locator** | a fn, fn value or effect member whose result is a projection and whose body answers a place. **Replaces "mint"** everywhere |
| path | the Rust rendering of a projection: the dynamic positions from root to place, resolved against the root at each use |
| resolve | turning a path and its root into the place, for a read or a write |

"Handle" stays as the informal word for a local bound to a projection.

**Rust renames** (user, 2026-11-15; confined to the Rust backend:
`runtime/seq.rs`, `ir_emit/paths.rs`, `decls.rs`, the `lending_paths.sv`
golden, [rs-path]/[rs-loc], regenerated `examples/borrowing`; the core's
`Walk` structs are unrelated AST walkers):

| today | new | meaning |
|---|---|---|
| `trait Walk<C, E>` | `trait Proj<C, E>` | a projection into a `C` yielding an `E` |
| `walk(&self, c: &mut C) -> &mut E` | `resolve` | resolve for writing |
| `walk_ref(&self, c: &C) -> &E` | `resolve_ref` | resolve for reading |
| `walk_pair(…) -> Option<(&mut E, &mut E)>` | `resolve_split` | two *distinct* projections at once; `None` when they are one place |
| `__Path_C__E_` | `__Proj_C__E_` | the several-ways enum |
| "path fn", "mint" (spec prose) | "locator" | the fn and its rendering share a word |

Mechanical and independent of the rest of part 2: may land as a small
commit before anything else, or with the first implementation commit.

## Notes for a fresh context

- W7's record: COMPLETED.md's 2026-11-14 entry "`ref` and `proj` alias a
  place", rule `[let-alias]`, ROADMAP §0bw (agent's calls, to be voided by
  part 1).
- The group-borrowing design record and "Positions are preserved, never
  recovered" in COMPLETED.md are the reasoning behind today's `ref(c)`;
  read them before changing the mint rule.
- Rules to grep: [proj-type] [proj-readonly] [proj-readonly-return]
  [proj-infer] [proj-field] [proj-opt-slot] [ref-handle] [ref-anchor]
  [ref-disjoint] [col-locate] [col-idx] [fate-link] [fate-poison]
  [fate-derived-readonly] [copy-scalar-free] [iter-yield-proj]
  [mod-namespace] [expr-terminal-scope]; Rust [rs-path] [rs-loc]
  [rs-elem-mut] [rs-proj-arm].
