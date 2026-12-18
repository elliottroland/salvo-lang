# AGENTS.md — Working on the Salvo compiler

Guidance for AI agents (and humans) contributing to this repository.

## Read these first, always

1. **`docs/language/`** — the Salvo language specification, as pages
   ([`README.md`](docs/language/README.md) is the index and the reading
   order). It is the source of truth for syntax and semantics; parser,
   checker, and backends are all built to match it. When behavior is
   ambiguous, these pages decide. **Read the pages your task touches** —
   they are 50–380 lines each — rather than the whole set; the complete
   labeled rule set to *grep* is LANGUAGE_SPEC.md, below.
2. **`LANGUAGE_SPEC.md`** — the labeled-rule companion to the language
   pages:
   every feature as a short rule with a stable label like `[qual-erasure]`,
   plus the compiler decisions under it. Rule labels are referenced from
   compiler code and tests — `grep -rn '\[rule-name\]'` jumps between the
   rule, its implementation, and its tests. When you add or change a
   feature: update the rule (or add one), and tag the implementation and
   tests with its label.
   **When working on a specific backend, also load its
   `BACKEND_SPEC.<backend>.md`** (e.g. `BACKEND_SPEC.kotlin.md`): it
   repeats core rules with backend interpretation details and adds
   backend-prefixed rules (`kt-…`). Backend-prefixed labels must only be
   referenced from that backend's crate; core crates
   reference backend-neutral labels only.
3. **`ROADMAP.md`** — what is left to do, as **one sequence** (consolidated
   2026-09-26): each step with the decisions and plans already made about it,
   language-design calls marked **DECISION**, the open defects with their
   repros, and a "Recorded, not scheduled" tail for what was deliberately
   parked. **Read it before starting any task** — it is where the work is, it
   says what comes next, and it says which choices are the user's to make.
   Finished work is *not* here: it moves to COMPLETED.md.
4. **`COMPLETED.md`** — the record: the decision log (newest first), the
   milestone history, every option explored and abandoned, defects found and
   closed, the test inventory, and **"Gotchas / lessons learned"**. Consult it
   to avoid re-solving a problem or re-deciding a question, and read its
   gotchas for the area you are about to touch.

Do not begin implementation work without reading these. ROADMAP.md tells you
*what is left and what has been decided about it*; COMPLETED.md tells you
*where we got to and why*; `docs/language/` tells you *what correct means*;
LANGUAGE_SPEC.md (+ the backend spec, when applicable) tells you *precisely
which rules are in play and where they live in the code*.

## Documentation map

| File | What it is | When to load |
|---|---|---|
| `docs/language/` | Narrative language spec, as pages — source of truth | The pages your task touches |
| `wiki/` | **Generated** documentation for reading on GitHub — `docs/language/` and a page per std module (`salvo docs` in `lib/`, configured by `lib/salvo.toml`'s `[docs]`); a separate git repository, gitignored here, and expected to be present | Never edit it — edit `docs/language/` or std's doc comments |
| `LANGUAGE_SPEC.md` | Labeled rules + compiler decisions (backend-neutral) | Always |
| `BACKEND_SPEC.kotlin.md` | Kotlin interpretation of the rules + `kt-` rules | Only when working on the Kotlin backend (`salvo-backend-kotlin`, `lib/platform/std/**/*.kt`) |
| `BACKEND_SPEC.rust.md` | Rust interpretation of the rules + `rs-` rules (deductions → borrows) | Only when working on the Rust backend (`salvo-backend-rust`, `lib/platform/std/**/*.rs`) |
| `ROADMAP.md` | What is left, as one sequence: steps, open defects, decisions, and the parked tail | Always |
| `COMPLETED.md` | The record: decision log, milestone history, abandoned options, closed defects, test inventory, gotchas | Always |
| `docs/compiler/Phases.md` | What each compiler phase is for, and the criteria for which phase a piece of work belongs in (the checker owns facts, the flow pass owns paths; the builder lowers, it does not decide) | Before adding a fact, an analysis or a diagnostic whose phase is not obvious |
| `docs/compiler/Projection-Rendering.md` | Why read-only held projections are borrows and writable ones are positions on Rust, why every shape change (`add` included) poisons a projection, and why a type's own `disjoint` is safe | Before changing how `proj` renders, proposing that an operation preserve projections, or adding `preserve proj` |
| `TOUR.md` | A guided tour of the compiler with snippets: the pipeline, a map of `salvo-core`, the `Checked` tables, both emitters, and what the IR work would change | When you need to find where a decision is made, or before design work on ownership and lowering |
| `NAMING.md` | The design document of the next project (module paths with `/`, constructors, the type-named functions retired); decided in part, not yet planned | Before any work on names, module paths or constructors |
| `AGENTS.md` | This file — how to work on the repo | Always |
| `examples/README.md` | The worked examples: layout, how to regenerate them, and the conventions they must keep | When adding or touching an example, or when a language change invalidates one |
| `README.md` | Public-facing overview and quick start | Rarely (keep in sync on user-visible changes) |

## Keep the documents up to date

COMPLETED.md and ROADMAP.md are the handoff point between sessions, and the
split between them is by *tense*: what happened, and what has not happened yet.
After completing meaningful work (a milestone, a sub-item, a design decision, a
new gotcha):

- **COMPLETED.md**: add a decision-log entry at the top of the log — what was
  decided, by whom, what it took, and what fell out of building it. Update the
  test counts and the "what is built" paragraph. Add lessons to "Gotchas /
  lessons learned"; record an option you explored and rejected, with why.
- **ROADMAP.md**: delete what you finished, or move it to COMPLETED.md if the
  reasoning is worth keeping. Add newly discovered leftovers and any defect you
  reproduced but did not fix (with its repro). A decision the user has now made
  stops being a **DECISION** and becomes a plan.
- **A finished project's working document is retired** (user rule,
  2026-10-03): when a design document (RUNTIME.md and ABI.md were
  the first) has done its job, what is still open moves to ROADMAP.md, the record and reasoning
  to COMPLETED.md (a "Design record" section), and the rules its comments
  cited to LANGUAGE_SPEC.md and the backend specs; then the file is deleted.
- **Do not leave an item in both.** An entry that is still open belongs in
  ROADMAP.md only; the moment it lands, its record belongs in COMPLETED.md
  only, with a one-line pointer left behind if a reader would otherwise look
  for it in the old place.

The spec files carry the rule labels; keep them in sync with the code:

- Adding or changing a feature → add/update the rule in LANGUAGE_SPEC.md
  and tag the implementation and tests with its label. Backend-specific
  behavior goes in the backend spec, either as a repeated core rule with
  backend sub-bullets or as a new backend-prefixed rule.
- Renaming or removing a rule → `grep -rn '\[old-label\]'` and update every
  reference; a label in code that no longer exists in a spec is a bug.
- Fixing a spec bug in `docs/language/` → also check whether a LANGUAGE_SPEC.md
  rule states the old behavior, and note the fix in COMPLETED.md.

## Repository layout

```
crates/
├── salvo-cli/            # binary "salvo": clap CLI, backend registry, embeds lib/ via include_dir
├── salvo-syntax/         # lexer, parser, AST, spans, diagnostics (no deps)
│   └── tests/corpus/     # language-docs example .sv files + insta snapshots
├── salvo-core/           # SourceSet, Program, Symbols, resolve.rs, types.rs, check.rs;
│                         #   ir/ — the IR (IR record): nodes, builder from Program+Checked, dump (`salvo dump --phase generate-ir`)
├── salvo-backend/        # Backend trait, BackendRegistry, BackendError
├── salvo-backend-kotlin/ # Kotlin emitter over the IR (ir_emit/) + golden/kotlinc tests
├── salvo-backend-rust/   # Rust emitter (emit.rs) + golden/rustc tests
└── salvo-testkit/        # dev-dependency: toolchain probing + the e2e content cache
lib/                      # the standard library as a project: lib/salvo.toml (`std = true`, source root lib/)
├── std/                  #   Salvo stdlib (.sv); `lib/std/core/list.sv` is module `std.core.list`;
│                         #   each backend lowers its `intrinsic` declarations in src/intrinsics.rs
└── platform/             #   std's platform root: host files `platform/std/**.{kt,rs}` + generated ABI files
examples/<name>/          # worked examples: salvo/ source, rust/ + kotlin/ generated output,
                          #   expected.txt (identical on both backends), README.md — see examples/README.md
```

This is a plain Cargo workspace (not a Brazil package). See COMPLETED.md
"Workspace layout" for architectural details and how to add a new backend.

## Build, test, verify

```bash
cargo build                 # must stay warning-free
cargo test --no-fail-fast   # the suite; toolchain tests are content-cached, so a
                            # re-run costs seconds. See "Test inventory" in COMPLETED.md
SALVO_E2E_FRESH=1 cargo nextest run --no-fail-fast
                            # FULL: every test, nothing taken from the cache —
                            # nextest schedules across binaries (faster fresh)
                            # and shows per-test timings. Without nextest
                            # installed: SALVO_E2E_FRESH=1 cargo test --no-fail-fast
SALVO_SKIP_E2E=1 cargo test # inner loop only: skips the kotlinc/rustc tests
INSTA_UPDATE=always cargo test   # accept insta snapshot changes — only after reviewing diffs

(cd lib && ../target/debug/salvo docs)  # regenerate wiki/ from docs/language/ and std's doc comments
                                 # (`--check` is what the docs test runs)
python3 tools/check-doc-examples.py --code-unchanged
                                 # after a doc-only edit of std: no code line moved
                                 # (the examples themselves are checked by
                                 # `salvo analyze` in `lib/`, and by a docs test)

cargo run -- test --src lib      # the standard library's own tests, in Salvo
                                 # (`lib/std/**/*.test.sv`); one `cargo test` runs this
                                 # too — see `test_command_tests.rs`
```

Three speeds, and it matters which one you use (user decision 2026-09-12:
`cargo test` stays the default for warm runs — one process per binary
amortizes ~700 spawns, twice as fast warm — and nextest is the *full/fresh*
runner, where cross-binary scheduling wins and the timings matter):

| command | what it does | wall time |
|---|---|---|
| `SALVO_SKIP_E2E=1 cargo test` | skips every toolchain test | ~60s (2026-10-29, machine loaded) |
| `cargo test` | runs everything; skips only *re-verifying* unchanged generated code | ~74s warm (2026-10-29; budget ~15s), minutes cold |
| `cargo nextest run` | the same, one process per test, with per-test timings | ~68s warm (2026-10-29) |
| `SALVO_E2E_FRESH=1 cargo nextest run` | runs everything, ignoring the cache | ~2m35–3m50 (2026-10-29, 731 tests; ~4m50 before the warm kotlinc) |

The warm numbers are over budget: what is left is the compiler running
inside the tests (every program a test builds re-checks all of std), not
toolchain work — ROADMAP §0h lists it by binary and names the levers.

(Speeds measured 2026-10-29 at `[profile.dev] opt-level = 1`, on 10 cores
with load averages of 90–270 during the runs, so they are noisy (the same
fresh run measured 155–227s);
the build figures 2026-09-21: a full rebuild is
~2m49 one-off, incremental builds ~8–12s. A run right after a **relink** —
e.g. after touching `salvo-core` — additionally pays a serialized per-binary
first-execution stall from macOS Gatekeeper: ~2.5s per freshly linked binary
with the terminal's Developer Tools exemption, ~12s without it. See the
Gatekeeper gotcha in COMPLETED.md; never take a perf number from the first
run after a relink.)

- **Before presenting changes, run `cargo build` and the suite once**: a
  **warm** `cargo nextest run --no-fail-fast` when a commit follows (user
  decision 2026-10-05), otherwise `cargo test`. Not both: a `cargo test`
  after a green nextest repeats it (user decision 2026-10-28, TESTS.md TD6).
  The nextest takes ~1m10 when little changed and ~1m30 after a
  `salvo-core` rebuild (measured 2026-10-29, the machine loaded), more after
  an emitter or std change. The stamps already rerun every toolchain test
  whose generated code, expected output or toolchain changed, every CLI test
  after a compiler rebuild, and every corpus program after a `salvo-core`
  rebuild or a std edit (`corpus_tests.rs`, keyed by its own test binary).
- **The fresh run (`SALVO_E2E_FRESH=1`) is for what stamps cannot see**, and
  only then: a change to `salvo-testkit` or a stamp key; a toolchain, JDK or
  host-dependency upgrade (`[dependencies]` artifacts and crates are not in
  the keys); before a handover; or a suspected flaky test (a timing-dependent
  program that passed once stays stamped).
- **On failures, fix before re-running** (user decision 2026-09-12). When a
  run leaves a *small* number of failures, fix all of them and only then run
  the suite again — do not pay a suite run (or a per-test re-run loop) per
  fix. When *many* tests fail, work in batches: group the failures by root
  cause, fix a batch, re-run, repeat. `--no-fail-fast` is what makes the
  full failure list available up front; use it whenever failures are the
  point.
- **Watch the clock and flag drift** (user decision 2026-09-12). Test runs
  are `time`d; the table above is the budget. When a run overshoots it
  noticeably — warm runs past ~20s (today's ~86s is the known excess,
  ROADMAP §0h; flag anything past ~100s), fresh runs past ~7 minutes — or a
  command looks hung, say so to the user rather than silently waiting or
  retrying: slow runs so far have meant something diagnosable (doctest
  passes, JVM probes, stale-object pileup, AMFI kills — see COMPLETED.md's
  gotchas), and the wall time is often the only tell.
- **`cargo test` is complete, not partial.** A toolchain test that has
  already compiled and run *this exact generated code*, with *this exact
  toolchain*, is not repeated: `salvo-testkit` writes a stamp keyed by the
  content hash of the generated files, the expected output and the compiler
  version. Touch the emitter and every affected stamp misses, so the cache
  cannot hide a regression it caused. A stamp is written only after every
  assertion passes.
- **`SALVO_SKIP_E2E=1` is for the inner loop, never for the final check.**
  It skips the toolchain tests — and those tests still report as *passing*,
  so a skipped run looks identical in the summary. The wall time is the tell.
- **The tests are what a change is judged by; byte-identical generated
  code is not a gate** (user decision 2027-02): nothing depends on the exact
  output yet, and representation is to be optimised later as its own work, so
  a commit is not held back because some program's generated code moved.
  `python3 tools/compare-generated.py <base-commit>` stays available as an
  optional tool, for when knowing what moved helps (a refactor whose output
  is suspect, a reviewer's question): the suite's stamps and golden files can
  pass while some program's output moved, and this shows it. The tool builds the base commit in a worktree under `target/`
  (its own `CARGO_TARGET_DIR`, kept for the next run), compiles every run-data
  case and every example on both backends with the base and with the current
  tree, and prints each program whose generated tree or whose IR dump
  (`salvo dump --phase generate-ir --all`, also for `lib/`) differs. About 10
  minutes on 8 threads; `--only actors,examples` narrows it.
- **A test over the real std builds its program with `salvo_testkit::front`**
  (2026-10-28, TESTS.md T3): std is parsed, expanded and checked once per
  test process, and `front::program` / `check` / `project` / `dump_ir` /
  `check_with` (and the backends' `emit_program_over`) build and check only
  the test's own files over it. Building std again by hand (`add_dir` of
  `lib/`) still works but costs ~0.25s a program, and a program that does not
  hold the front's modules is checked whole.
- **A checker test is test data** (2026-10-28, TESTS.md T1, [test-data]):
  a `.sv` program under `crates/salvo-core/tests/check/<area>/` with
  `//~ error[id]` annotations above the lines it reports on — the format is
  that directory's README. Add cases to an area's files rather than a Rust
  test; a Rust test is for what annotations cannot say (the checker's tables).
- **Temporary files stay inside the repository**: put scratch files,
  debug scripts, and throwaway output in the repo-local `tmp/` directory
  (gitignored) — never in `/tmp` or elsewhere outside the repo. Tests
  use `env!("CARGO_TARGET_TMPDIR")` (via `salvo_testkit::scratch`), and the
  stamp cache lives in `target/tmp/salvo-e2e-cache` — delete that directory
  to reset it.
- **Empty `tmp/` after every commit** (user rule, 2026-11-14): each time an
  item is finished with a commit, delete everything in `tmp/` except
  `tmp/timelog.txt` (the time log below), then `git worktree prune` if a
  worktree lived there. Scratch builds and worktrees left behind filled the
  disk once (54 GiB). Build in `target/`, never in a `tmp/` target
  directory of your own, unless the task needs a second tree.
- **When runs drift slow, check the debris as part of the test stage:**
  `find target/debug/deps -name '*.rcgu.o' | wc -l`. macOS keeps a `.o`
  per codegen unit as every binary's debug info and cargo never collects
  the ones rebuilds strand; twice they piled up to ~650–790k files and
  15–50 GiB, and at that size *everything* touching `deps/` crawls (an
  `ls` took 23s). The `salvo-testkit` hygiene test prunes every object no
  live binary's debug map references on each full run, so the count should
  stay five digits; if it doesn't, run the hygiene test and look — a
  six-digit count after it passes means the pruner has a gap (see the
  gotchas in COMPLETED.md), and `cargo clean` is the reset.
- Some tests invoke `kotlinc` (or `rustc` for the Rust backend) to compile
  and run emitted code with exact stdout assertions; they skip gracefully if
  the toolchain is not on PATH. If you have it, treat those tests as required.
  - The availability probe is cached per test binary by
    `salvo_testkit::kotlinc()` / `rustc()` / `tool()` — and for `kotlinc`
    **on disk**, keyed by the resolved executable: `kotlinc -version`
    starts a JVM and costs about as much as a small compile, so anything
    less made the *check* one of the most expensive things in the suite
    (under nextest, every test is its own process).
  - **The tests' `kotlinc` is warm** (user decision 2026-10-29,
    [test-warm-kotlinc]): once `salvo_testkit::kotlinc()` finds the real one,
    it puts `target/tmp/kotlinc-warm/<key>/bin/kotlinc` first on the test
    process's PATH — a client that hands each compile to a long-lived
    compiler JVM shared by every test process and every `salvo` they start
    (Unix sockets in a 0700 directory; one compile per server at a time;
    servers exit after 120s idle). Every compile is still done; a cold
    `kotlinc` cost 2.6–7s of JVM start and JIT warm-up each, ~78% of a fresh
    run. Messages print full paths where the real one prints relative ones.
    `SALVO_WARM_KOTLINC=0` runs the real `kotlinc`. A test that spawns
    `kotlinc` (or `salvo` on Kotlin) must call `kotlinc()` or `tool()` /
    `have()` first, as they all do, or it gets the cold one.
  - **Compile-and-run tests are data** ([test-run-data],
    `crates/salvo-cli/tests/run/<area>/*.sv`, format in its README; runner
    `run_data.rs`): one test, `every_program_runs`, for every area and
    every example, as one plan (`SALVO_RUN_AREAS=actors,types` to run a
    few). A new program is a `//--- name` case in an area's file, run on
    both backends unless `// BACKENDS:` says otherwise — not a new
    `#[test]`. The programs emit on a pool of threads, the stamp-missing
    ones compile in batches (Rust: one crate per 16 programs, std's modules
    once; Kotlin: one compile per warm server, linking std's library) with
    the two backends side by side, and run in parallel, each stamped per
    backend. The codegen test files
    keep the emitted-text and refusal tests only.
  - The CLI tests cache per *test*, keyed on the `salvo` binary and the test
    binary rather than on generated text, since there the thing under test is
    a subprocess. Those stamps therefore miss on every compiler rebuild —
    correctly: they pay off in the re-run and test-editing loops.
- insta snapshot tests fail on first run by design; accept intentional
  changes with `INSTA_UPDATE=always` and *review every snapshot diff* —
  snapshots encode the parser AST and emitter output contracts.
- End-to-end sanity check:
  ```bash
  cargo run -- compile --backend kotlin --src ./some_dir --target ./out
  ```

## Track where the time goes

User instruction (2026-10-03): while working, keep a timestamped log of what
you are doing, and report from it how the time was spent, so decisions about
code organization and test speed can rest on numbers.

- `tools/timelog.sh start <area> [detail]` at the start of every activity;
  an activity lasts until the next `start` (or `stop`). The log is
  `tmp/timelog.txt` (gitignored).
- Use the stable area names the script lists — `reading`, `planning`,
  `edit-core`, `edit-rust`, `edit-kotlin`, `edit-std`, `edit-runtime`,
  `edit-tests`, `edit-docs`, `build`, `test-suite`, `test-targeted`,
  `test-std`, `examples`, `bench`, `debug`, `git`, `waiting` — and put the
  specific thing in the detail (a file, a test name, a failure being chased).
- Include waiting: a suite run is `test-suite` for as long as it runs.
- When reporting back on a piece of work, include `tools/timelog.sh report`
  (minutes and share per area, and the largest details) with a sentence on
  what stands out.

## Commits

- **One commit per piece of work, not per step** (user decision 2026-09-30).
  A feature's syntax, checker, emitters, tests, spec and docs — and the
  decision-log entry that records it — land together. Do not commit decisions,
  docs updates or ROADMAP edits on their own.
- **The message is short and plain**: an imperative sentence saying what the
  change does, as the user writes them — "Add basic support for module
  dependencies", "Stream S3 request bodies". No rule labels, no lists of
  what changed; the commit itself says that. The commit may be large; the
  message may not.

## Source style

Small conventions the user has stated; keep them when writing or rewriting
Salvo source.

- **A deduction clause on its own line is indented with the *declaration*, not
  the body** (2026-09-22): the clause belongs to the signature, so
  ```
  export fn heap_push<T>(heap: Heap<T, ?cmp> Mut List<T>, elem: T) -> None
  => heap: +Heap<T, ?cmp> Mut, !elem {
  ```
  at top level, and one indentation level in for a member of an effect,
  handler or qualifier body. Indenting it into the body makes it read as the
  first statement. [deduce-syntax] states the rule; `lib/std/` is written that way
  throughout.

## Documentation style

The user's standard (2026-10-30) for std's doc comments and for
`docs/language/`. `lib/std/core/seq.sv` is the worked example of the first.

**std's doc comments** are for a programmer who knows another language well
and is new to Salvo, reading the wiki or hovering a name; Java's
`ConcurrentHashMap` docs are the model.
- A **module doc** (the file's first comment run, then a blank line) says
  what the module is for, how it behaves (ordering, what is borrowed, copied
  or moved, when effects happen, what is lazy), its guarantees and its costs,
  then shows its main types and functions together in an example, then
  short `**Bold lead.**` sections for the caveats.
- A **declaration's doc** opens with a summary sentence that stands alone
  (it is the contents table and the index entry), then edge cases, effects
  and costs. Examples for every function or type whose use the signature
  does not make obvious, and always for actors, handlers, effects and a
  module's entry points, with results commented inline (`// [2, 4]`).
  `@param` where the summary does not make a parameter's role plain (an
  implicit is "found at the call site: …"), `@returns` and `@throws` where
  they add something. Overloads share a heading, so each gets a line saying
  how it differs.
- **No rule labels** in any comment outside a fn body: they go on a `//
  @compilerrules [a, b]` line, the doc block's last. No history ("user
  decision …"), no ROADMAP references. Maintainer notes go in the fn body,
  or in a comment block above the doc block, separated by a blank line.
- **Every example type-checks**: the compiler checks doc examples with the
  program ([doc-example] says how a fence becomes one), so `cd lib &&
  ../target/debug/salvo analyze` must report nothing; a ```` ```no-check ````
  fence is skipped, for an example that cannot stand alone. A doc-only edit
  must pass `tools/check-doc-examples.py --code-unchanged`.

**`docs/language/`** is the source of truth for behaviour, so a rewrite
never drops or changes a rule. Each page opens with an `## Overview` that
introduces the feature to someone meeting it for the first time (the
problem, the basic shape, a small example, how it compares with Rust,
Kotlin, Java or TypeScript); later sections are details, caveats,
exceptions and extensions, in order of need. Salvo fences are
```` ```salvo ````, and other fences name their language. std's API is linked
through its source, `[map](../../lib/std/core/seq.sv#fn-map)`, which `salvo
docs` turns into a link to the module's wiki page (anchors are `#<kind>-<name>`
lowercased). No rule labels in these pages.

## Non-negotiable invariants

- **Language-design decisions belong to the user.** Any choice that shapes
  the language surface or its semantics (new syntax, what an operation
  means, std API shape, items marked **DECISION** in ROADMAP.md) must be
  *presented to the user* before implementation: state
  the options, trade-offs, and a recommendation, then wait for the call.
  Record the outcome in COMPLETED.md as a user decision (there is
  precedent — see the decision log). Analysis engineering under decisions
  already made does not need re-approval.
- **Core states what Salvo means; a backend spells it** (user decision
  2026-10-06, [backend-core-layers]). Three layers: `salvo-core` holds Salvo
  facts (ownership, evaluation order, what `copy` duplicates, what a call
  resolves to) and never a target's convention; `salvo-backend` holds opt-in
  helpers a backend may call; each backend decides how to spell a fact in its
  language (a scalar passed by value, a `&mut impl FnMut`, a hoist ahead of a
  mutable borrow, `run {}`). Before putting something in core, ask whether a
  garbage-collected backend with expression blocks would care; if not, it is
  not a Salvo fact.
- **Backwards compatibility is not a requirement** (user decision
  2026-09-03). Salvo is experimental and its features are still being
  worked out; compatibility shims would get in the way. So:
  - Change the syntax or the rules outright — no deprecation periods, no
    dual-accepting grammars, no version gates. The old spelling simply
    stops being the language.
  - **Rewrite every affected example** in the same change: `lib/std/`,
    `crates/**/tests/corpus/*.sv`, inline `.sv` sources in Rust tests,
    `examples/**` (source *and* its checked-in generated code and expected
    output), `docs/language/` / LANGUAGE_SPEC.md / BACKEND_SPEC.*.md snippets
    (and `salvo docs` in `lib/` afterwards, so `wiki/` follows),
    README, and the syntax references in COMPLETED.md and ROADMAP.md
    (neither is a historical archive — record the change in the decision log
    instead of leaving stale syntax in prose).
  - **An example that no longer works is deleted, not preserved.** There is
    no compatibility guarantee to document and no value in a checked-in
    program that does not compile, so rewriting it or removing it are both
    correct outcomes and removal needs no apology. History belongs in
    COMPLETED.md's decision log, not in a directory of dead programs.
  - **Flag what you cannot rewrite confidently.** Anything whose intent
    is ambiguous under the new rules, or a site that *looks* like the
    changed construct but might be a different one: list it for the user to
    update by hand rather than guessing. Precedent: the `with` → `canbe`
    rename left a sketch's `with` alone because it was the
    qualifier-compatibility clause, not an opt-in.
  - A transitional *error* naming the replacement is permitted but not
    expected (it is a diagnostic, not compatibility); still accepting the
    old form never is. Precedent: the `with` → `canbe` rename shipped
    without one — the user had it removed, since nothing outside this
    repository writes Salvo yet. Default to a plain parse error.
- **Never emit silently wrong code.** Unsupported constructs must produce a
  codegen/checker *error*, not incorrect output ([backend-never-wrong];
  the remaining deliberate cuts are listed in COMPLETED.md's history and in
  ROADMAP.md where they are still open).
- **Salvo assumes it can see everything** (user decision 2026-09-03).
  Every call, field read, subscript, and `for` subject must be justified
  by a declaration: an unresolved callee, a field on a non-struct, a
  subscript on a non-array, a non-iterable `for` subject — all errors
  ([call-resolve], [struct-field-resolve], [col-index-resolve], [iter-resolve]).
  Target-language features are reached by *declaring* them — a member of a
  `platform effect` for customer code [platform-effect], an `intrinsic` for
  std [platform-intrinsic-std-only] — never by writing an undeclared member and
  hoping the backend understands it. Generics are opaque under this rule
  too: with no bounds, nothing about a `T` is knowable.
- **What leniency remains is about inference, not visibility**: a type
  the checker could not *infer* is `Ty::Unknown` and must pass through
  without cascading errors ([type-unknown-lenient]) — one mistake, one
  diagnostic. Coercions/unwraps fire only where the checker's side
  tables say so. The emitters keep their syntactic fallbacks so a
  checker regression degrades to plain output rather than wrong output.
- **Checker and emitter must agree** on lowering rules (union wrapper arm
  identity, the ident-unwrap predicate, `is`-test lowering). If you change
  one side, change the other and the tests.
- Union arm identity is positional over the *runtime* union's non-`None`
  arms, in order of first appearance — the declared arms, except that a base
  type's literals collapse into one arm [type-union-arm-identity] [type-literal];
  `salvo_core::literal` is the one definition both sides use. Do not reorder
  or dedupe in ways that change arm indices.
- When changing std (`lib/std/`), the parser AST, checker lowering, or emitter
  output: update the insta snapshots deliberately and check the
  kotlinc/rustc end-to-end tests still pass.
- Keep the spec documents and the implementation consistent. If you find a
  spec bug, fix the page in `docs/language/` (and any stale LANGUAGE_SPEC.md
  rule) *and* note it in COMPLETED.md (there is precedent — several
  language-docs/std
  inconsistencies were fixed this way during M0–M8).
- Backend-prefixed rule labels (`kt-…`) may only be referenced from that
  backend's crate; `salvo-core`/`salvo-syntax` reference backend-neutral
  labels only. A new backend gets its own
  `BACKEND_SPEC.<backend>.md` and prefix.

## Workflow for a typical task

1. Read ROADMAP.md → pick the item, and check whether it is marked
   **DECISION** (if so, the call is the user's before any code).
2. Read the relevant `docs/language/` pages for the feature, and grep the
   affected `[rule-labels]` in LANGUAGE_SPEC.md (plus the backend spec if
   the task touches a backend crate).
3. Check COMPLETED.md's "Gotchas / lessons learned" for traps in the area
   you're touching, and its decision log for whether the question was already
   answered.
4. Implement across the pipeline in order: syntax → resolve/types/check →
   emit. Add or extend tests at each layer you touch, tagged with the rule
   labels they verify.
5. If the change alters syntax or rules, sweep the repo for every
   affected example and rewrite it (no compatibility shims — see the
   invariant); keep a list of sites you deliberately left alone and
   report them to the user at the end.
6. `cargo build` (warning-free) + `cargo test`; run kotlinc/rustc e2e tests if
   available.
7. Update COMPLETED.md (a decision-log entry, new gotchas, test counts) and
   ROADMAP.md (remove what you finished, add what you found);
   update/add the spec rules for any feature-level change.
## Large changes: plan, review, then build

User decision (2026-11-21), from the roots-in-types build; its plan
(retired: COMPLETED.md "Design record: the roots-in-types build") is the
worked example. For a change that spans several packages of work
(a type-representation change, a cross-cutting refactor, anything run
unattended over many commits):

1. **Plan before code.** Write a plan document at the repository root:
   - the starting state and any preconditions (uncommitted work moved
     aside on a local `wip/<name>` branch, never stashed or reverted);
   - a **code map verified by grep** (file:line; line numbers drift, so
     name the functions too);
   - a **traceability table** from every decision the change builds to the
     package that builds it (or "already built", or "out of scope");
   - **work packages**, each with an entry gate, the code it changes, grep
     checks, **acceptance tests named in advance**, and an exit gate (the
     tests; not byte-identical generated code);
   - a dependency graph and which packages may run in parallel;
   - a **transitional list**: every temporary workaround with the package
     that introduces it and the package that removes it;
   - risks; a status table; how the plan retires.
2. **Review the plan with a reviewer agent until it agrees**: each round
   checks the previous findings, verifies code claims against the code, and
   looks for packages that could not end green, ways a wrong program could
   be accepted or emitted, and broken repository rules. Then the user
   approves it. Any language-surface question goes to the user before code,
   never decided inside a package.
3. **One sub-agent per package**, its prompt carrying the package's
   section verbatim, the design sections it builds, the standing rules
   (explicit-path staging, never push, untouched paths, tmp/ hygiene,
   worktree rules), the code map and the transitional list. The agent keeps
   resumable notes in `notes/<package>.md` (gitignored; outside tmp/,
   which is emptied after every commit) and commits only green states.
4. **Review each package's diff** with a reviewer agent before its full
   test run; fix before running.
5. **If a package cannot go green**: no commit; the notes say where it
   stands; the tree is kept, or committed on a local `wip/<package>`
   branch.
6. **A language question found mid-package**: stop, write the notes, keep
   the tree, ask the user.
7. **Parallel lanes** only where the packages touch different code. A
   lane's worktree lives under `target/` (`git worktree add
   target/wt-<lane>`, its own `CARGO_TARGET_DIR`), logs to the main
   `tmp/timelog.txt`, rebases onto main between packages, never merges
   generated files (regenerate after the rebase), and is removed with `git
   worktree remove` + `git worktree prune` when it lands. Never `cargo
   clean` while a lane is live. Stagger full test runs across lanes.
8. **The orchestrator** keeps the plan's status table, merges lanes,
   empties tmp/, prunes worktrees, records measured timings, stops at the
   plan's checkpoints with the user, and reports per package.
