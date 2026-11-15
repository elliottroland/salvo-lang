# WIP — the 2026-11-14 batch (working doc, resumable)

A live progress log for an unattended run. Read this first after any context
clearing, then AGENTS.md. Update the status table and the current step after
every sub-step. Retire this file as the run's last commit (see "Finishing").

## Status

| # | piece | status | commit |
|---|---|---|---|
| W1 | Operators are calls: drop `op-no-none` everywhere | done | `877a65dc` |
| W2 | Keys are defined by implicits (no hard-coded key rule) | done | `447e913f` |
| W3 | std `eq<T>`/`hash<T>` over optionals, plus the inference fix | done | `574f5d38` |
| W4 | Per-arm dispatch for plain calls; `?.` reuses it | done | `00f3ef80` |
| W5 | Maps iterate entries; `m.keys()` | done | `d2be3904` |
| W6 | Any pattern after a struct pattern field's `:` | done | `9855b5eb` |
| W7 | `ref`/`proj` place aliases (expression and pattern) | done | `4c8b8637` |
| W8 | Backend derived-name collisions are refused at emission | done | `f62f0fa8` |
| W9 | Editor: Enter/Shift+Enter in comment blocks | done | (this commit) |
| W10 | ROADMAP entries for parked ideas (folded into W1's commit) | done | `877a65dc` |
| F | Fresh nextest, retire WIP.md | not started | |

**Current step:** W9 done; next F. The session started at HEAD `f3efb554`.

**Resume steps** (after a context clear, or when a sub-agent dies mid-task):
1. `git log --oneline -15` and `git status --short`. `demo/demo.sv` is the
   user's uncommitted work and is always modified: ignore it.
2. Find the first piece in the table that is not `done`. If `git status`
   shows uncommitted edits besides `demo/demo.sv`, a run was interrupted:
   re-delegate the piece with a RESUME NOTICE that lists the modified files
   and asks the sub-agent to review them, keep, finish, fix or drop them, and
   report which.
3. `df -h .`: under ~10 GiB free, empty `tmp/` (keep `tmp/timelog.txt`) and
   `git worktree prune` first.

## Standing rules for this run

- **Delegate each piece to `gpu-coder`**, one commit per piece, with a
  self-contained prompt: AGENTS.md, the decisions below verbatim, the files
  and rules to read, and the tests to add. Sub-agent calls fail on the network
  quite often: check `git status` and resume (above). Never re-run one blind.
- **Never touch** `demo/` (read it or copy it for probes only), `.vscode/`,
  `SLICES.md`, `DATA_STACKS.md`. Never push.
- **Commits**: explicit paths only (no `git add -A`, no stash), a short
  imperative message, one per piece after a warm `cargo nextest run
  --no-fail-fast`. Fix every failure before re-running. Include this file,
  updated, in each piece's commit.
- **After every commit, empty `tmp/`** except `tmp/timelog.txt`, then `git
  worktree prune` (AGENTS.md). Build in `target/`, not in a scratch target
  under `tmp/`.
- **Language changes**: rewrite every affected example (std, tests, examples,
  modules, docs fences, spec snippets) and regenerate what is derived, as
  AGENTS.md says. Never emit silently wrong code. Sweep for meaning changes by
  comparing old and new behaviour over the repo (old/new parser or checker,
  as earlier commits did) wherever a rule change can change a program's
  meaning.
- **A new language call that comes up** goes into ROADMAP as a DECISION with
  options and a recommendation, unbuilt, and the run carries on with the rest.
  If it blocks a piece and cannot wait, take the recommendation, mark it
  "agent's call, to confirm" in ROADMAP, and list it in the final report.
- **Pieces may be reordered** as the work shows (user, 2026-11-14).
- **Flag suite times** over ~100s warm in the report. Recent runs are 2–3 min
  after a `salvo-core`/`salvo-syntax` rebuild on a loaded machine.
- **Prefer data tests** (check, flow, run, emit, canonical print fixtures) to
  new Rust `#[test]`s. The user cut test counts on 2026-11-12.

## The pieces, with the user's decisions

### W1 — Operators are calls (user, 2026-11-14)
- Drop the `op-no-none:optional-operand` rule for **every** operator. An
  operator is its call (`==` is `eq`, `<` is `cmp`, `+` is `plus`, …), so an
  `eq` that takes optionals makes `a == b` with `b: Str?` legal. With none, the
  ordinary no-overload error fires, and the "narrow it first (`is`/`when`), or
  default it with `?:`" hint moves onto that error when an operand can be
  `None`.
- Motivation: the demo's `"false" == str.substr(pos, pos + 5)`
  (`substr` returns `Str?`). The `.eq()` form only resolved through the user's
  `eq<T>(T?, T?)`.
- Sweep: programs that relied on the refusal (check data asserting the id)
  get the new id. No program changes meaning, since a refusal becomes either
  a refusal or a call to an `eq` that exists.

### W2 — Keys are defined by implicits (user, 2026-11-14)
The user's principle: in Salvo, the functions that exist define what can be
done with a type, and generics are opaque. **A type is a key exactly when its
container's slots (`?hash`/`?eq`, or `?cmp` for the sorted ones) resolve at
it.** No special case for map key types.
- Remove the trigger by container name (`keyed_container` in
  `crates/salvo-core/src/check.rs`, matching `known::SET_TYPE`/`MAP_TYPE`/
  `SORTED_*`) and the hard-coded list in `key_ineligible`/`hash_ineligible`
  (`Int`/`Long`/`Str`/`Char`/`Bool` allowed, `Double`/`Float`, fn values,
  unions and `Bytes` refused, containers recursing).
- **Generalise slot resolution**: any type that declares fn slots
  (`Map<K, V>(?hash, ?eq)`, a user `Ranked<T>(?cmp)`) resolves its unwritten
  slots by name at its type arguments where it is written, as a call resolves
  its implicits. The "canonical bar" (a struct named as a key with no identity
  written needs its own `hash`/`eq`) falls out of this. Constructors already
  ask for `?Hashed<K>`, so they need nothing.
- **Sorted containers of `Double`/`Float` become legal**, because std
  declares `cmp(Double)` and `cmp(Float)`. User decision.
- **Keep today's keys working** by adding to std: `hash` for `Set` and `Map`,
  `eq` for `Set`, and tuple `hash`/`eq` (and `cmp`, for sorted keys) up to 6
  elements. std has them up to 3 today.
- **Messages**: the plain "no `hash` for `Double`" is enough (user). Drop the
  NaN explanation.
- Stays refused naturally: `Double`/`Float` in hash containers (no `hash`), fn
  values (neither), `Bytes` (no `hash`), anonymous unions (none; optionals
  until W3). Newly allowed: named unions with `: Hashed<self> by auto`.
- The backends already key by the passed identity (Kotlin
  `SalvoMap.store(k, v, hash, eq)`, Rust `Map::find_by(digest, same)`), so
  runtime needs nothing. Check the host boundary, though: `canonical_map` /
  `canonicalMap` hash natively for maps built in host code, and
  `boundary_plan` refuses a custom-keyed container crossing to the host. That
  refusal stays.
- Out of scope (W10 records them): the other places that name the containers
  for their runtime shape, namely the host boundary, copy plans
  (`copyplan.rs`), the wire format (`wire.rs`), the explanations in
  `linear_position_reason`, the IR's builtin list (`ir/build/erased.rs`) and
  the Rust path step (`ir_emit/paths.rs`).

### W3 — `eq`/`hash` over optionals in std (user, 2026-11-14)
- Add the user's function to `lib/std/core/basic.sv`:
  `export fn eq<T>(a: T?, b: T?, ?eq: (T, T) -> Bool) -> Bool => a, b, eq {
  return (a is None && b is None) || (a !is None && b !is None && a == b) }`.
  It needs W1 and `0f5ab0b1`'s `&&` narrowing, so `a == b` resolves to `?eq`.
  Write its doc to AGENTS.md's std standard.
- Add `hash<T>(value: T?, ?hash: (T) -> Long) -> Long`: `None` hashes to a
  fixed constant (0), a present value to `hash(value)`. A collision with a
  value hashing to the same constant is harmless, since `eq` decides. With W2,
  this pair makes optional keys legal.
- **First fix the inference defect it exposed**: `to_map`
  (`lib/std/core/map.sv:179`) builds `Mut Map()`. Inference took the generic
  `eq<T>(T?, T?)` as the `?eq` candidate and solved the key as `K := K?`,
  where `K` is already the enclosing function's type parameter. A candidate
  for an implicit must never decide a type argument that other evidence fixes
  (the user's "what is written wins", see the `inference-written-wins`
  memory). The ROADMAP "Recorded, not scheduled" entry from `3a27546d` has
  the analysis. Then check overload ranking: `eq(Int, Int)` keeps the
  intrinsic, and `eq(Str, Str?)` takes the generic.
- Sweep std, examples and test data for calls whose resolution changes.

### W4 — Per-arm dispatch for plain calls, one machinery (user, 2026-11-14)
- A plain call (`f(u)`, `u.f()`) where no callee takes the union as a whole
  and **exactly one** argument is a union dispatches over that argument's arms
  (all of them, since there is no pick). It is lowered to a `when` with one
  arm per union arm, each calling its own resolution, and the result is the
  join. Two union arguments: refuse rather than try every combination.
- **`?.` must reuse it** (user): `x?.f()` lowers to the pick's `when` over the
  kept arms and then an ordinary call `f(…)` on them, and that call does the
  per-arm dispatch. No `?.`-specific dispatch code is left: remove
  `nav_arm_copy`/`nav_arms` from `3a27546d` or fold them into the general
  call path. The `None` handling stays in the pick's lowering.
- Rules from `3a27546d` that carry over (user confirmed §0br): the union-wide
  callee wins; per-arm runs only after a resolution failure; when no arm
  resolves, the original error stays; one error names the arms that fail;
  fields dispatch the same way through `?.`. Decide whether plain field reads
  on a union (`u.x` with `x` on every arm) dispatch too. Recommend yes, for
  consistency; if not built, record it.

### W5 — Maps iterate entries (user, 2026-11-14)
- Iterating a `Map` (and a `SortedMap`) yields its entries (`MapEntry<K,
  V>`), so `for { key, value: my_value } in map` works. `m.keys()` gives
  key-only iteration, and `m.values()` stays. Rewrite every `for k in some_map`
  in the repo, plus the docs and std doc examples.
- `f3efb554` made `for`/`let` share one pattern path and fixed generic-struct
  destructuring, so `for { key, value } in entries(m)` already runs.

### W6 — Patterns inside struct pattern fields (user, 2026-11-14)
- Any pattern may follow a field's `:` in a struct pattern (`{ second: (n, _)
  }`, `{ inner: { a, b } }`), in `let`, `for` and every other place patterns
  are used. One parser, checker and IR path (see `f3efb554`).

### W7 — `ref` and `proj` place aliases (user, 2026-11-14)
- Expression form `let pos = ref parsing.pos` and pattern form
  `let { str, ref pos } = parsing`. Both make `pos` an **alias of the place**:
  every read and write of `pos` is one of `parsing.pos`. The same for `proj`,
  read-only: `let s = proj parsing.name`, `let { proj name } = p`.
- **The annotation is only a check** (user): `let pos: ref Int = ref
  parsing.pos` is accepted; `let pos: ref Int = parsing.pos` is refused (the
  value is no `ref`); `let pos: Int = ref parsing.pos` is refused. Using `pos`
  where an `Int` is expected (`f(pos)`, `pos + 1`) reads the place. This
  replaces today's defect, where `let pos: ref(p.pos) Int = p.pos` and `let
  pos: ref Int = p.pos` are accepted and the `ref` is silently dropped
  (`pos++` leaves the field at 0 on both backends; probed 2026-11-14).
- Agent's reading (the user asked for confirmation; built as recommended
  unless they changed it):
  - `ref` needs write access to the place (a `Mut` base).
  - While the alias lives, the base cannot be moved or reassigned.
  - An `is` test on the alias narrows the place.
  - Only places are allowed: a temporary or a call result is refused.
  - `ref` in a `for` head pattern only where the element is a place;
    otherwise refuse and record it.
- **Lowering**: the IR uses the place wherever the alias is used, so Kotlin
  needs no references. Checker and emitters agree.
- Spacing: `ref(p.pos) Int` (touching `(`) is the qualifier with arguments in
  a type. `ref p.pos` in an expression is the prefix form.
- Motivation: the demo writes `parsing.(str, pos) = (str, pos)` at every exit
  to check values back in.

### W8 — Kotlin derived-name collisions (user, 2026-11-14)
- A checker error naming both declarations wherever two Salvo names would
  spell alike once a backend derives a name from them: Kotlin's
  `<Effect>Platform` interface against a program type of that name, Kotlin's
  `<File>Kt` class against a type of that name, and test or comptime fn names
  that join module paths with `_` (modules `a.b` and `a_b`). ROADMAP §0bp.
  Backend-specific rules may be needed: keep backend-prefixed labels in the
  backend crate and its spec.

### W9 — Editor comment blocks (no language call)
- Enter on a line that holds only `//` (plus spaces) removes that line's `//`
  and ends the comment block. Shift+Enter inside a comment block inserts a new
  `// ` line, for a blank line within the comment. VS Code's `onEnterRules`
  (`action.removeText`) plus a Shift+Enter keybinding for Salvo in
  `vscode/package.json`. The server's on-Enter formatting (`004fc4b4`,
  `[lsp-enter-indent]`) must agree. The `.vsix` is rebuilt by hand (vscode
  README); say so in the report.

### W10 — ROADMAP entries (fold into W1's commit)
- **Generic `is`/`!is` constraints** (parked idea): `K !is Union | None`,
  `canbe linear & Mut`, kinds (`Struct`, `Union`, `Tuple`, `Opaque`,
  `FnType`) plus `None`. Defaults allow everything, `!is` excludes, `canbe`
  stays for off-by-default permissions. At most one `is`/`!is` test (a `|`
  list) and one `canbe` list (`&`) per parameter. Not needed now that keys are
  defined by implicits (W2).
- **Kotlin `Bytes`**: a mutable and an immutable case, so a `Bytes` key
  cannot change under a map once `hash(Bytes)` exists.
- **The container-name sites that are not about keys** (W2's out-of-scope
  list): make them declarative in std some day.

### Demo TODOs and their status
- Line 65 (assigning a `[when]` value): already possible since `9032fac8`
  (`let json_value = [when field.type.kind] { … }`). Tell the user; do not
  edit the demo.
- Line 116 (`ref` from an annotation): W7.
- Line 125 (Enter in a comment block): W9.
- Line 193 (`.eq()` vs `==`): W1 and W3.

## Finishing (F)
1. `SALVO_E2E_FRESH=1 cargo nextest run --no-fail-fast` before handing over.
2. Copy `demo/` to a scratch directory, run `salvo analyze` and `salvo run
   --backend rust|kotlin`, and report.
3. Retire this file as the last commit: its record goes to COMPLETED.md (a
   "Design record" or decision-log entry), its rules to LANGUAGE_SPEC.md, and
   anything still open to ROADMAP.md. Then delete WIP.md.
4. Final report: what landed (commits), every DECISION raised and every
   "agent's call, to confirm", flagged suite times, and anything the user
   must do by hand (rebuilding the `.vsix`).

## Notes for a fresh context
- Recent history the pieces build on: `612cae4c` (picks keep all arms but the
  last), `a4945a13` (sound joins), `f9852277` (generated names end in `_`),
  `b8575112` (loop fixpoint), `e007cd5f` (bare `{` is a block), `54ec7620`
  (`_` discards), `6e2348d4` (`UnionN` names, qualified runtime types),
  `3a27546d` (per-arm `?.`), `f3efb554` (shared `let`/`for` patterns).
- AGENTS.md is the operating manual: the docs map, test speeds, commits, the
  invariants.
- The user's earlier, still-unconfirmed agent's calls are in ROADMAP §0bj
  (blocks), §0bk (`do`), §0bl (tuple assignment) and §0bq (`_`). Leave them
  alone.

## Progress log
- 2026-11-14: doc written; decisions as above. Nothing built yet.
- 2026-11-14: W1+W10 done. `op-no-none` is gone; the rule is now
  [op-optional-operand] (the hint rides on `call-resolve:no-overload`).
  Finding: [op-unique-shape] means a user cannot declare `eq(Str, Str?)` or
  `eq<T>(T?, T?)` outside std (`op-unique-shape:outside-home`), so the
  demo's `"false" == str.substr(…)` needs W3's std `eq`; the run data uses a
  user `Word` with its own `eq`/`cmp`/`plus` over `Str?`. No emitter change
  was needed (`Checked::primitives` already picks the call).
- Note for W3: `[op-unique-shape]` (`outside-home`) refuses a user `eq(Str, Str?)` or `eq<T>(T?, T?)` outside the type's file, so the demo's `"false" == substr(…)` needs W3's std `eq`.
- 2026-11-14: W2 done. The key rule is [type-slot-resolve]: a written type
  with fn slots resolves its unwritten ones by name where it is written
  (types and structs; not qualifiers, not `let` annotations, not slots over
  a type parameter). The slotless parameter `Set<P>` is settled: it needs
  `P`'s pair in reach. Every implicit miss is now remembered per
  declaration (`reported_slot_misses`), so a container missing `hash`
  reports once, not at every operation. Fixed on the way: a fn with
  binders used as a value (`hash@Set` filling `?hash`) lost its binders.
  Found, recorded as ROADMAP §0bs DECISION: a parameter `Set<Int>` accepts
  a set with another identity and the body resolves std's (silently wrong,
  pre-existing). Agent's call §0bs: `Sorted List<T>` asks nothing of `T`.
  **For W3**: optional keys need std `eq`/`hash` over `T?` and nothing
  else, since keys are whatever has the pair; the dedup key is the slot
  name plus parameter types, so `hash (Int?)` misses are deduped like any.
- For the final report (from W2): DECISION §0bs (a `Set<Int>` parameter accepts a set built with another identity; recommend refusing), agent's call that qualifier slots stay patterns (`Sorted List<Double>` accepted), gap (lambda param types / explicit type args not slot-checked). F must also run `modules/aws/check.sh` (W2 regenerated the aws trees).
- 2026-11-14: W3 done. std `eq<T>(T?, T?)` (basic.sv) and `hash<T>(T?)`
  (compare.sv, `0` for `None`). Inference fix: [implicit-infer] learns and
  reads back only callee variables still unbound (asked by binding, since
  `to_map`'s `K` is bound to the caller's `Var("K")`). New rule
  [implicit-needs-itself]: a candidate whose same-name implicit asks the fn
  type it is fitted at fits nothing (calls, implicit positions and the
  shape probe), which keeps missing `eq`/`hash` refusals as
  `no-overload`/`no-fit` instead of cycles. Sweep: 986 programs, old vs new
  type-check dumps, no meaning change. `x == None` on an `Int?` is still an
  arm test; `is None` stays the idiom. The demo's `.eq(substr…)`
  (line 188) and `"false" == str.substr(…)` (192) now check; its other 8
  errors (lines 216–219, `json_value` in its in-progress `to_json`) are the
  same as before.
- For the final report (from W3): new pre-existing defect ROADMAP §0bt (an
  un-typed argument to a lone generic over `T?` cascades into
  `implicit-recursive:incomplete`). No DECISION or agent's call raised.
- For the final report (from W3): new pre-existing defect ROADMAP §0bt (extra `implicit-recursive:incomplete` after unknown-name errors). New rule `[implicit-needs-itself]`. Demo lines 188/192 now check.
- 2026-11-14: W4 done. [call-union-arms] replaces [op-safe-nav-arms]:
  calls, operators (not `&&`/`||`/`!`) and field reads on a union operand
  no callee takes whole dispatch over its arms through one synthesized
  `when` (`desugar::dispatch_when`, `Checked::call_arms`); `?.` and `?>`
  reuse it, `nav_arm_copy`/`nav_arms` are gone. A dispatched field read is
  a value (assignments and steps through it stay refused). Sweep over 989
  programs: no meaning change. Agent's calls to confirm in ROADMAP §0bu
  (several union operands tried one at a time, the evaluation-order
  restriction, `None`-only failures keep the original refusal, operators
  and plain fields take part, implicits out); DECISION §0bu on dispatching
  after operands that compute.
- For the final report (from W4): ROADMAP §0bu agent's calls 1–5 (notably: several union operands are each tried alone, which departs from the user's "two union arguments: refuse" because `ab?.h(cd?.f())` run data needed it), plus a DECISION on binding computed operands first.
- 2026-11-14: W5 done. [col-map-iter]: `Map`/`SortedMap` declare `:
  Iter<self, MapEntriesIter/SortedMapEntriesIter, MapEntry<K, V>>` and are
  no longer `iterable platform type`s (a host loop cannot build Salvo's
  `MapEntry`), so a `for` over a map runs std's `iter`/`next` on both
  backends. `m.keys()` is a `MapKeyIter` (the key snapshot), with `V canbe
  linear`; `entries(m)` is gone. Sweep over 1074 programs (old vs new typed
  dumps): every map `for` rewritten (entry pattern or `.keys()`), none
  ambiguous, no error count changed. `SortedSet`'s host loop lost its
  `_sorted_set` suffix.
- For the final report (from W5): ROADMAP §0bv agent's calls (`entries`
  removed; `keys` stays a snapshot; maps not `iterable`; linear-valued maps
  cannot walk entries) and two pre-existing defects (generic `get(b,
  e.key)` binds `K := proj K`; Rust `to_list` over an owned-element
  iterator fails rustc), plus a `put` inside a map walk not refused and
  `into_each` asked of a parameterless platform type. Fixed: Kotlin's
  suffixed `each` (`eachBag§host`). Warm nextest 2m35 wall (over the ~100s
  flag; the first run, before the fix, 3m20).
- For the final report (from W5): ROADMAP §0bv agent's calls (entries(m) removed; keys() copies; maps no longer native host loops; linear-valued maps cannot walk entries) and pre-existing defects (writes during a walk unrefused, `get` binds `K := proj K`, Rust `to_list` over owned iterators, Rust `into_each`).
- 2026-11-14: W6 done. `StructPatternField.binding` is a `Pattern`;
  `pattern_bindings` and `destructure_part` recurse into it, so patterns
  nest both ways in `let` and `for` (the only places that take patterns:
  `when`/`is` bind one name, parameters are typed names). Ownership needed
  nothing new (moves, `proj` reads, `_` leaks at depth, all in check data).
  No DECISION or agent's call. Found, pre-existing, in ROADMAP "Recorded,
  not scheduled": a pattern's field label is no LSP reference, so renaming
  a struct field misses it. Warm nextest 2m55 wall (over the ~100s flag).
- 2026-11-14: W7 done. [let-alias]: `desugar::lower_aliases` splits alias
  pattern fields into alias `let`s (a `for` head binds `__elemN_` and
  destructures it in the body) and replaces every later use with a copy of
  the place, so the checker, IR and both backends see only the place; the
  alias `let` stays for `check_alias_let` (place, `Mut` base, the
  annotation's spelling, the name kept for [var-no-shadow] and for refusing
  a reassignment of its base) and lowers to nothing. `proj` uses are
  refused as write targets and read as borrows to the checker. Sweep over
  1385 programs (old vs new type-check dumps): only the new programs
  differ, no `ref` annotation existed in the repo. Demo pattern
  (`let { str, ref pos } = parsing`, no check-in) runs on both backends.
- For the final report (from W7): ROADMAP §0bw agent's calls 1–8 (notably:
  a move of the base is refused at the alias's next use, not at the move;
  places only, no index or bare local; `for` heads through an element
  binding; `{ ref pos: at }` spelling; a `proj` annotation over a plain read
  stays a projection binding) and leftovers (`ref(c)` lists, LSP rename).

- For the final report (from W7): ROADMAP §0bw agent's calls 1–9 (built by a by-name desugar substitution `desugar::lower_aliases`; moves of the base refused only at the alias's next use; places = field paths off a local/param only; `{ ref pos: at }` spelling).
- 2026-11-14: W8 done. [backend-derived-names]: each backend refuses at
  emission, with the type's span and a note at the effect:
  `kt-derived-names:platform-interface` / `rs-derived-names:platform-trait`
  (a type named `EPlatform`/`EPlatformSync` beside effect `E`),
  `kt-derived-names:file-facade` (a type `MainKt` in `main.sv`), and the
  shared `backend-derived-names:runtime-file` (module `wire`). Before: kotlinc
  and rustc errors in generated code, and Kotlin's `wire` silently
  overwritten (kotlinc then failed). Test run fns of modules `a.b`/`a_b` were
  an ambiguous call in the harness; now called as `f@a.b.test`, so nothing
  is refused (agent's call, ROADMAP §0bp); comptime hidden fns already were
  qualified and ran. `salvo analyze`/LSP show none of these (no backend
  run; recorded). Warm nextest 777 green, 2m26 wall (nextest 137s), after
  two reviews' fixes (annex facades, case-blind paths, Kotlin
  `no_duplicate_paths`, a location test, Rust namespaced effects).
- For the final report (from W8): ROADMAP §0bp agent's calls (test run fns
  qualified instead of refused; every type declaration counts, the facade
  whether or not it has members; a module meets a runtime file only when
  that file ships) and the analyze/LSP limitation.
- For the final report (from W8): ROADMAP §0bp agent's calls (test fns not refused: harness now calls `f@module`; every type decl counts; runtime-file collision only for shipped files). Backend refusals do not show in `salvo analyze`/LSP.
- 2026-11-15: W9 done. [lsp-comment-end]: Enter on a `//`-only line removes
  it and the cursor takes the code's indentation (the agent's choice: the
  line goes, no blank left, as the TODO says). Client: a first
  `onEnterRules` entry adds no `// `; server: `on_type_format` replaces the
  `//` line through the cursor. Shift+Enter is `salvo.shiftEnter` (a new
  `// ` line on an empty `//` line, else `type "\n"`). For the final
  report: rebuild and reinstall the `.vsix` by hand to get it.
