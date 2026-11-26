# Salvo Compiler — Roadmap

What is **left** to build. Everything finished — the milestones, the four
completed sequences, the options explored and abandoned, and every closed defect
with its repro — is in [COMPLETED.md](COMPLETED.md); this document assumes it and
points into it rather than repeating it.

Consolidated 2026-09-26 (user request): the finished sections that used to fill
this file are gone, their reasoning already recorded in COMPLETED.md's decision
log, and what remains is **one sequence**.

Companion documents: [docs/language/](docs/language/) is the narrative spec
(source of truth); [LANGUAGE_SPEC.md](LANGUAGE_SPEC.md) states every feature as a
labeled rule (`[qual-erasure]` style) with the compiler decisions under it;
`BACKEND_SPEC.<backend>.md` ([kotlin](BACKEND_SPEC.kotlin.md),
[rust](BACKEND_SPEC.rust.md)) repeats rules with backend interpretation and adds
backend-prefixed rules — load one only when working on that backend. Labels are
referenced from code and tests (`grep -rn '[rule-name]'`).

## How to read this

- **The sequence is the order of work.** Take the next unblocked item; nothing
  below step 1 is blocked on anything above it except where it says so.
- **A `DECISION` needs a language-design call before implementation**, and that
  call is the user's: state the options, the trade-offs and a recommendation,
  then wait (AGENTS.md's first invariant).
- **Standing constraints on every item.** Unsupported constructs are *errors*,
  never wrong output [backend-never-wrong]. The two backends must agree
  observably; a divergence is closed by restriction or by faithful emission.
  Backwards compatibility is not a requirement, so a rule change is a sweep of
  every example rather than a shim.
- **Before starting anything**: read COMPLETED.md's "Gotchas / lessons learned"
  for traps in the area you are touching, and its decision log for whether the
  question was already answered.

## Where we are

Everything the four sequences covered is built and running on **both backends
with identical output**: shared fate and borrow emission, linearity with a
designated `close`, effects through handler dependencies, `throw`/`try`, places
and field narrowing, deductions with refinements, the iterator reduction to
`next` (with any-name `iter fn` naming its state struct and `Iter` for
sources), the collections, the filesystem, actors (spawn, send, park, watch,
bridge), time, free concurrency, shareable-by-default handlers, refinement types,
group borrowing (writable projections, `Mut T in c`), the testing framework, the comparison/hashing capabilities,
actors across machines (`net`, the whole network sequence), one shape for
effects on both backends (every binding a handle, no fusion, no `local`), and
the first comptime slice (`comptime fn` and `by auto`, replacing `auto`: the
structural `cmp`/`eq`/`hash`/`to_str` are std functions over the fields of any
struct or the arms of any union).
Twelve worked examples in `examples/` carry the checked-in generated code for both
targets and the output they print; the first dependency, `modules/aws/`, keeps
its four (`profile`, `sqs`, `s3`, `ddb`) and its own checks (`modules/aws/check.sh`)
outside the compiler's tests. Projections' roots are part of the checker's types (the
roots-in-types build, 2026-11-25; what it left is §0ce). 816 tests green
(nextest, `55f2d6fc`, 2026-11-25); std's own Salvo tests run inside one of them.

## The sequence

### N — A nested-namespace import (left by namespaces, 2026-10-16)

`namespace X { … }` is built (COMPLETED.md, "Namespaces"). A **nested-namespace
import** `import mod.Outer.Inner` may hit
the import splitter's `trailing_upper > 2` cap in `resolve_import` — only
`import mod.X` (whole namespace) and `import mod.X.Thing` (one member) are
exercised. Relax the cap if a case needs importing a nested namespace as a
unit.

### 0 — What the runtime in Salvo left (built 2026-10-03)

Built: see COMPLETED.md's decision log and its "Design record: the runtime in
Salvo" (the runtime record, retired 2026-10-03). What is left, besides 0d, 0e
and the `test actor` follow-ups recorded below:

- **2.** **What is left of the actor, net and time intrinsics** (most went
   2026-10-05 and 2026-10-06, COMPLETED.md; `route_frames`, `watch` and
   `on_idle` are Salvo since §0j 6h, `epoch_nanos` a platform fn since step
   5). §0j schedules `encode`/`decode` as Salvo codecs (step 9); `key_hash<T>`
   is a candidate for a `?hash` implicit after step 8. Still intrinsic, each
   for a reason: `encode`/`decode`, `protocol<E>`, `send(reply, value)` and
   `key_hash` are type-directed (they need a codec or a protocol hash per
   type, which a generic Salvo fn cannot ask for); `pool(size, sink)` and
   `watch_control` hand the scheduler a builder for an actor *message*
   (`Faults.faulted`, the handler's private `control`), which no Salvo fn can
   construct (§0j 6h's DECISION); `thread()` mints a `Dedicated Pool`, a
   provenance claim only a constructor can make; `reply_token` and the four
   handle conversions are the runtime's view of its own handles
   [runtime-handles].
- **6.** **Kotlin's `unerase<T>` cannot check `T`** (erased generics): a mismatch
   surfaces as a `ClassCastException` where the value is used. In the
   runtime a mismatch is a compiler bug either way; an exact check would need
   a type token generated code could pass.

### 0j — Shrinking the backends (user decisions 2026-10-05, partly built)

The aim: a third backend implements a short, straightforward list. Decided in
one sitting; COMPLETED.md's log ("Shrinking the backends") has the decisions
and the survey behind them, with per-site line numbers. Four principles:

- **Ownership is Salvo semantics.** Core computes the ownership decisions; a
  backend renders them, and a garbage-collected backend ignores them.
- **Salvo code over backend code** wherever it can be written in Salvo. The
  scalars stay intrinsic: `cmp`/`eq`/`hash`/`to_str` and the numeric
  conversions on the primitive types, which the operators bottom out in.
- **Salvo semantics never consult host equality, hashing or ordering.** Once
  step 8 lands, backends stop generating host instances. A LANGUAGE_SPEC.md
  rule to write, with a neutral label.
- **A platform fn may keep a fn value that is named, top-level, capture-free
  and effect-free** (the [cmp-carry] identity restriction). Kept closures stay
  the runtime's privilege [platform-fn-value].

The steps, in order. Each says what it absorbs from elsewhere in this file.

- **2.** **Integers**, left of the step built 2026-10-05: the
   `checked_*`/`saturating_*` std functions (§10's overflow row named them).
- **3.** **Shared machinery in `salvo-backend`** — mostly built 2026-10-05
   (COMPLETED.md): `driver.rs` (check, erase, resolve, reach) and
   `emit_util.rs` (23 shared walkers and helpers, `EmittedFile`, ABI
   stamping, file writing). Left: the side-table accessors (`ty_of`,
   `repr_of`, `coercion_of`, … — a shared `CheckedView` both emitters hold);
   one overload-mangling policy (`rust_fn_name` beside `kotlin_fn_name`);
   module selection for ABI mode, which differs slightly between the two
   (`in_abi` against `abi_modules_or_project`) and should be one rule;
   `effect_param_name`/`disambiguate_unchecked` (near-identical; the second
   goes in step 4).
- **4.** **Small core facts**, left of the step built 2026-10-05: one
   termination predicate (Rust `block_terminates`, Kotlin
   `block_returns_early`).
- **5.** **Runtime files and intrinsics to std** — `epoch_nanos` is a platform fn
   with host files `lib/platform/std/time.{kt,rs}` (2026-10-05, COMPLETED.md).
   The runtime files turned out to be used by other runtime code, so each
   moves with what uses it: `hosttime`'s monotonic clock with the scheduler
   (the runtime host files and `scheduler.*` call it; §0d), Kotlin's
   `bytes.kt` (`SalvoBytes`) and Rust's `wire.rs` with step 9 (the codecs and
   the stream table use them), Rust's `seq.rs` (`salvo_pair_mut`) with step 12
   (element handles), `hoststreams` with the stream table's host code. Rust's
   `strings.rs` (float text) is used by the emitter's interpolation; it can
   become a platform fn of `std.core.string` once interpolation lowers through
   `to_str` for floats, which is a small step of its own. The recorded
   runtime-file-name collision shrinks as these go.
- **6.** **The language the Salvo collections need.**
   - b. **`canbe Mut` on a field type** [struct-field-canbe-mut], left:
     Kotlin refuses a `Str canbe Mut` field (a
     `StringBuilder` is not a `String`, so one property cannot hold both
     shapes without `Any` and identity equality) [kt-field-canbe-mut].
   - d. **A total positional write at a field**, left of [col-replace]:
     §0d's `take(place: Mut T?) -> T?`, the same gap at a field.
   - e. **Deep copy of structs on Kotlin** [kt-copy], left: a *generic*
     struct that contains itself, which is still refused.
   - g. **`IntBuffer` and `LongBuffer`** [col-buffer], left: specializing `Array<Int>` to `IntArray` (M7) stays a
     later, separate question; left out until needed: a fallible `set`, a
     wire form.
   - h. **Platform fns keep named fns** [platform-fn-value], left, a
     **DECISION**: `pool(size, sink)` and `watch_control` build an actor
     *message* (`Faults.faulted`, the handler's private `control`), which is
     generated code no Salvo fn can name, so a kept named fn cannot build it.
     Options: (a) leave the two intrinsic (recommended for now: two small
     arms each, no surface change); (b) a message as a value — a send
     member's message as a fn, `faulted@Faults: (Fault) -> Msg<Faults>`,
     with a new `Msg<E>` type the runtime carries as `Dyn` (a private member
     would still need `@self`, so `watch_control` stays out unless the
     top-level rule bends); (c) change how a sink and a control channel
     receive their payload (e.g. a re-armed reply token per delivery), a std
     API change to `Faults` and the groups.
   - i. **Implicits on stamped fns for generic structs** [comptime-generic],
     left: a stamp with implicits cannot be passed as a fn value (a
     `Set<Wrapper<Str>>`'s `hash`) until step 8. (The generic union with a
     generic struct arm, `type Either<A> = Box<A> | Int : ToStr<self> by
     auto`, works since 2026-10-06.)
- **7.** **The keyed collections** (built 2026-10-06, COMPLETED.md), left:
   - **A `==` on a struct holding a set or map** still compares by the host
     classes' order-blind equality (step 8's host-equality rule).
   - Until step 9, `Set`/`Map` stay `noremote`; their codec is the entries,
     never the slab (hash values differ by backend).
   - The typed override of a same-named implicit (`to_str: (V) -> Str = f`,
     decided 2026-09-28) is refused with a message, not built.
- **8.** **Recursive implicits (§6), then the host-equality rule** (partly built
   2026-10-06, COMPLETED.md), left:
   - **The carried identity as a tree** (decision 3): a `Set<List<Person>>`
     still records the flat `hash@List`, and the element's `hash` is resolved
     where the set is used; the type does not print or compare the levels.
   - **The typed override** of a same-named implicit (`to_str: (V) -> Str =
     f`), refused with a message.
   - **`with` pairing propagating** (decision 4) through a nested fill.
   - **Host equality that remains**: Rust still derives `PartialEq`/`Debug`
     on structs and unions (host code and generated `==` on primitives use
     them), Kotlin's data classes keep `equals`/`hashCode`, and the host
     `Set`/`Map` classes implement order-blind `equals` for the structs that
     hold them. Removing those needs every host-side comparison to go
     through a Salvo fn first.
   - Waiting on it and now unblocked: `Checked<T>`'s `to_str`
     [type-checked], `expect_eq` on a generic container, property testing's
     `?generate`, `json` over container fields.
- **9.** **Wire codecs in Salvo.** `encode`/`decode` (`lib/std/codec.sv`,
   `runtime/routing.sv`) as comptime fns over fields and arms, the `by auto`
   way, on a byte-level platform surface over `Bytes` (write/read `Int`,
   `Long`, `Double`, `Byte`, length-prefixed `Bytes`/`Str`). Deletes
   `wire.kt`/`wire.rs` and every generated codec. Absorbs §2c's "`decode<T>`
   as an implicit": the stamped codec is that implicit. Needs 6i, and 8 for
   container fields.
- **11.** **Effect dispatch and copy plans** (built 2026-10-06), left, small: the dot-notation normalization still asks `effect_of_fn` (step 13
    removes it); the actor-send path (`a.send_fn(..)`) reads its overload
    index off `Callee::Send` since the D2 calls merge.
- **12.** **The ownership plan** (built 2026-10-06, COMPLETED.md). **Open, for
    discussion in TOUR.md §9–10:**
    one new core table, the *demand* on each expression (moved / lent / lent
    mutably / discarded / returned), which is what `ValueMode` is a function of.
- **13.** **The IR** (user direction 2026-10-06; built, steps 1–5 done 2026-10-06,
    record in COMPLETED.md "Design record: the IR"). Both emitters read only
    the IR. **Open:** (a) with the user, revisit whether the actor *codecs*
    belong in the IR (consistency between backends against their tie to the
    `UnionN` layout); (b)
    `BACKEND_SPEC.kotlin.md` still describes several AST-emitter spellings
    and wants a pass rule by rule; (c) a single-face `use` takes a
    `ReentrantLock` it does not need. TOUR.md §10 lists the decisions still
    open.

What a garbage-collected third backend then writes: expression, statement
and type rendering; the `UnionN` generator and union renderers; `try`/throw;
boundary-check rendering; struct, effect and platform-interface rendering;
the scalar intrinsics and arrays; host files for `List`, `Deque`, `Str`,
`Bytes`, `IntBuffer`, time and streams; `copy`; the scheduler's host
primitives. An ownership backend also renders step 12's tables.

### 0d — Shrinking the runtime's platform surface (recorded 2026-10-02)

The user's aim is that a new backend implements as little host code as
possible (runtime record, COMPLETED.md). Some of the runtime's platform declarations are
stand-ins for language features Salvo lacks rather than things only a host
can do; each is a candidate to become Salvo. Kept as they are for now (user
decision 2026-10-02), to be revisited once the port lands. First candidates:

1. **`Slot<T>`** — a cell a linear value is taken from and put back into
   through `Mut`. Stands in for moving a linear value out of a field (gap G2):
   a core `take(place: Mut T?) -> T?` leaving `None` behind, or the checker
   accepting `let b = a.body` followed by `a.body = None` before the
   projection ends. A list position has its total write already
   ([col-replace]); §0j step 6d is this same gap at a field.
2. **`Body`** — an activation's owned, mutable, sendable fn value (E10).
   After the cutover a real actor's body is generated dispatch, so this should
   become what the emitter produces rather than hand-written host code; a
   general owned sendable fn type for programs is a separate decision.

Genuinely the host's, for contrast: `Dyn`'s erasure and downcast, `Parker`,
`start_thread`, `guarded`, `secure_bits`, the clock.

### 0f — Slices (built 2026-11-16 as P2b-1; what is left is §0ca)

Array and list slices are built ([col-slice], COMPLETED.md's entry of
2026-11-16): a slice is a projection of an array, `Array<T> in xs` /
`Mut Array<T> in xs`, and `sub_list` is retired. Still open from this
entry's list: read-only `front(list, n)` / `back(list, n)` twins of the
`remove_front`/`remove_back` family as slices; `Bytes`'s `slice` and
`Str`'s other run-answering functions as views (`substr` is one since
P2b-2; §0ca lists the candidates); `Deque` has no
contiguous storage on Kotlin and gets no slices.

### 0h — Test speed: prune per declaration (user: "eventually", 2026-10-05)

Measured 2026-10-05: a fresh nextest run is ~6 minutes with all 10 slots busy
throughout (about 3,330 slot-seconds: Kotlin codegen 1,068, Rust 821, CLI
1,374); one Kotlin shard takes 48–54s alone and 185–199s inside the suite.
Most of what each toolchain compiles is std and runtime code the program
never reaches: hello world is 1,516 lines of Kotlin (8 of them `main.kt`) and
2,832 of Rust, because pruning works per module [mod-used-only]. The plan:
extend `salvo_core::reach` to declarations (fns by what the checker
resolved, types by name); runtime files are already emitted only when used
(§0j step 10, built), and §0j steps 5, 7 and 9 also move most runtime files into std,
where per-declaration pruning reaches them). With
[fn-emit-name] std's output no longer depends on the program, so a std edit
would rerun only the programs that reach it. Kotlin already shares one std
compile across programs [kt-std-library] (2026-10-05). Rust does not: it
mounts std as modules of each crate, and two things would also have to stop
depending on the program first — `__loc` locator variants are emitted only
when a caller demands one (forcing them for all of std fails: an `iter fn`'s
lending `next` and `get_present` have no locator lowering), and a file imports
every trait of a module it draws on `as _`, which varies with what is
emitted. Also open: CLI test stamps
keyed by generated content rather than by the `salvo` binary, so a cached run
is a sound pre-commit check (TESTS.md C1, now planned to land with C3/C7). `-XX:TieredStopAtLevel=1` for kotlinc was tried
and rejected (358s against 371s; slower on the large batches).

**The warm run** (measured 2026-10-14, after the corpus tests were stamped):
`cargo test` ~86s and `cargo nextest run` ~80–87s warm, against the ~15s
budget. What is left is not toolchain work but the compiler running inside
the tests: every program a test builds re-checks all of std (~0.15–0.3s
each, 1,000+ programs), and nothing caches it. By binary under `cargo test`:
the Rust codegen tests 18s, the Kotlin codegen tests 16s (its four
compile-and-run shards ~13s each under nextest, building ~50 cases each
before any stamp is consulted), `hygiene_tests` 7s (the `nm` pass over every
artifact), `salvo-cli`'s unit tests 6s (`std_front_expansion_is_project_independent`
7.6s), `platform_tests` 5s (`the_checked_in_host_projects_are_current_and_compile`
~8–10s), `analyze_tests` 5s, `ir_linear_tests` 4s
(`ir_linear_check_has_no_false_positives` ~5–6s), `flow_tests` 4s,
`golden_tests` 3s, `carry_tests` 3s, `lsp_tests` 3s. The levers, none cheap:
(a) under nextest each test still builds the shared std front
(`salvo_testkit::front`, 2026-10-28) in its own process, which TESTS.md T1's
grouping addresses; (b) a shard-level stamp for
the Kotlin compile-and-run shards, keyed by the test binary, `lib/`, every
example's tree *and its resolved dependencies* (`aws = "0.1.0"`), and the
kotlinc version, which would make their warm cost ~0 but needs that input
list to be complete.

### 0i — Leftovers of deterministic names (2026-10-05)

- Rust calls a platform fn's wrapper by its module path
  (`crate::std_core_list::size_platform`) while Kotlin imports it like any fn
  (`sizePlatform`, `sizePlatform__core_list` on a clash): Rust's `__loc`
  locator variants hang off the wrapper's name, which an alias would break.
- A Kotlin predicate qualifier keeps `Q_qualifies` and overloads on the JVM
  parameter type; Rust names it by its subject (`Filled__List_qualifies`).
  Both deterministic; two modules declaring one qualifier over one subject
  would clash on Rust, unhandled.
- `examples/actors` calls `drop(boom)` on an `Int`; `std.core.seq`'s `drop` is not
  emitted there, so Rust's prelude `drop` runs (same effect on an `Int`, and
  it was so under the globs too). Worth a check that a resolved Salvo fn the
  program calls is always emitted.

### 0q — Open defect: moving a field out of an indexed element fails rustc (found 2026-10-20)

`eatl(xs[0].tags)` with an owned `xs: Array<Rec>` (`=> !xs`) checks clean and the
Rust output is `crate::eatl(xs[(0i32) as usize].tags)`: E0507, "cannot move
out of index of `Vec<Rec>`". Kotlin runs it. A [backend-never-wrong]
violation, older than R8 piece 5 (the flow pass records the move as the
partial move `xs[?].tags` [fate-partial-move], and rightly lets a sibling
read like `xs[1].name` through; the move itself is what rustc refuses). The
fix is the emitter's (a `std::mem::take`/`replace` of the element's field,
or a whole-element move) or the checker's (refuse a move out of an index,
as rustc does), and which one is a language question (DECISION). The
whole element fails the same way: `eatl(xs[0])` of a local
`array_of(Mut List<Str>(), Mut List<Str>())` is E0507 too.

```
struct Rec {
    name: Str,
    tags: Mut List<Str>
}
fn eatl(xs: Mut List<Str>) -> Int => !xs {
    return size(xs)
}
fn idx(xs: Array<Rec>) -> Int => !xs {
    return eatl(xs[0].tags)
}
```

### 0r — Open defect: an inferred state field read by another inferred one declared earlier (found 2026-10-20)

An `iter fn`'s inferred state field types are interfaces [handler-state-infer]
[decl-interface-pass]: the minter whose state infers one is checked with the
interfaces, before any body, so any *body* reads the type wherever it is
declared (the pipeline record step 7 piece 3). The minters themselves are checked
in declaration order, though, so an inferred initializer that reads another
`iter fn`'s inferred field declared *later* sees `Unknown`, its own field
infers `Unknown`, and a mismatch passes unchecked (a [backend-never-wrong]
hazard: the target compiler is left to refuse it). Repro, no error today:

```
fn peek(f: Firsts) -> Str {
    return f.s                       // an `Int`
}

iter fn firsts(n: Int) -> Emitted Str | Finished {
    state Firsts { s = counts(n).at }
    return finished()
}

iter fn counts(n: Int) -> Emitted Int | Finished {
    state Counts { at = 0 }
    if at >= n { return finished() }
    at = at + 1
    return emitted(at)
}
```

Swapping the two `iter fn`s reports it. The fix (R5 option b's "a cycle is
an error"): check the inferring minters in dependency order (a minter whose
initializer names an iterator struct with an inferred field after that
struct's minter), and report a cycle. Only tests write the inferred form.

Parked (user, 2026-10-14): the user expects to move away from state structs and `iter fn`s altogether.

### 0bb — Leftovers of the pipeline record's stage D (2026-10-30)

- **`erase` is still public** for one reader outside the IR builder, the
  Rust backend's platform-alias expansion (`ir_emit/mod.rs`,
  `ir_emit/decls.rs`): a backend erasing a type itself (D3.4 left it as
  found). The builder's erasure goes through `ir/build/erased.rs` only.
- **`approx_keyed` stays, small**: 16 lowerings a suite run (a variadic
  tail's element type, an `Iter` obligation's element, three signature
  types) where the checker recorded no written type (D3.3(f)).
- **The `@whynot` message** is assembled by the IR from the doc template,
  a presentation question rather than a re-derivation (D3.3).
- **What the round trip still skips** [round-trip]: `for` (its calls are
  only marked in the typed dump), an operator whose operand widens
  [op-promote], qualified types other than `Mut T`; see 0av.

### 0bc — What the generic `NonEmpty` left (2026-10-30)

`NonEmpty` is one `qualifier NonEmpty<T canbe linear> for T` in
`std.core.nonempty`, refined in each type's body [qual-refn-type]
(COMPLETED.md, 2026-10-30). Left over:

- **The "testable where written" rule, not built** (user decision 4.b: only
  as a general rule). The general form: a predicate qualifier whose `for`
  unification fixes all its generics, written over a concrete subject, must
  have its `qualifies` implicits resolvable where it is written — so
  `NonEmpty Int` is refused at the type rather than at the first `is`. What
  building it takes: at `validate_type`, unify the qualifier's `for` with the
  written base, skip a subject that still has type variables, and probe
  `resolve_implicit_value` for each implicit without recording; a new
  diagnostic for the miss (the resolver's are worded for a call), reported
  once per written type.
- **A host boundary cannot check a claim whose `qualifies` takes an
  implicit**, so `platform fn names() -> NonEmpty List<Str>` is refused
  (`platform-check`), where the five per-container `NonEmpty`s were checked.
  Building it: resolve the implicits at the platform declaration (the type is
  concrete there), carry them in `BoundaryCheck::Qualifies`, and have both
  backends' boundary code pass them (`kotlin ir_emit/boundary.rs`, `rust
  ir_emit/decls.rs` `boundary_check`).
- (The variadic constructors' copied tail is gone: they consume it now —
  COMPLETED.md, 2026-10-30, "Constructors consume their tail".)

### 0be — One cache for every file: what is left (built 2026-11-01)

The one cache is built (COMPLETED.md, 2026-10-31 to 2026-11-01, stages (a)
to (d), [lsp-check-cache] [lsp-warm-std]): there is no std front; a cache
warmed with std stands in for std everywhere. Measured (release, medians
of 5, a loaded machine): a `lib/std/heap.sv` body edit 421 → ~210ms wall, a
signature edit 503 → ~230ms, opening a document 859 → ~395ms, a
`modules/aws` body edit ~190ms as with the front. Left, by what it costs a
`modules/aws` body edit's ~60ms analysis:

- **The name table is built whole** every analysis (`Names::build`, ~12ms):
  per file it depends on the file and its scope, so a file whose scope was
  given could keep its part.
- **Program-wide passes over every file** each check: written keys (~2ms),
  qualifier keys (~2ms), refinements (~1.5ms), the deduction contracts; each
  could keep a file's share while its rows stand.
- **Inserting a cached file's rows** that the base does not hold, and the
  steps' ordered rows (~5ms in `lib/`); a check could keep the last
  `Checked` and patch it instead of cloning the base.
- ~20ms of serializing and publishing outside the analysis.
- A body edit in a file holding a comptime template walks (and stamps
  again) the files whose copies moved (`args.sv`'s examples deriving
  `FromArgs`); a copy's range could be remapped through its template file's
  cut regions.
- A `std.core` signature edit still walks and builds everything (~720ms),
  as it must.
- The test suite's warm run measured ~89s (2026-11-01, loaded; ~68s on
  2026-10-29): `run_data` alone matches the front (19s against 18s), the
  rest was not compared.

Smaller leftovers of the doc examples, recorded:
- `docs/language/` fences are not examples (many are fragments); an opt-in
  marker would let the whole ones join.
- A `compile_fail`-style marker (the example must fail), for docs that show
  a refusal.
- The CLI's `analyze` does not use the caches: std's 356 examples make
  `cd lib && salvo analyze` ~3.6s (0.8s without them).
- A standalone HTML site with a search box, as a second `salvo docs` format
  beside the wiki (rejected for the wiki, which serves no HTML).

### 0bg — What sibling-field claims left (2026-11-10)

Found building [qual-depend-field] (COMPLETED.md).

- **DECISION: what may change a field another field's claim is about.** The
  agent's call, built and to confirm: assigning it is refused
  (`qual-depend-field:assign-depended`) and it may not be `Mut` or `canbe
  Mut`, because a stored claim cannot be stripped. Alternatives: (a) allow
  the assignment when the same statement block assigns the claimed field
  before any read (a flow obligation, like a linear value's); (b) let the
  assignment *demote* the claimed field until it is reassigned (a typestate
  on the struct value — new semantics); (c) allow a `Mut` sibling with only
  the calls that `preserve` the claim ([qual-preserve]: a list's `add` keeps
  every `Idx`), which needs per-field preserve tracking. Recommendation: keep
  the refusal; (c) is the useful one when a parser over a growing buffer
  wants it.
- **DECISION: the smaller calls built with it, to confirm.** (a) A step is an
  assignment for *every* droppable qualifier, not only a claim: `n++` on a
  `Positive Int` local leaves it an `Int`, as `n = n + 1` does, and `p.n++`
  on a qualified field is refused as `p.n = p.n + 1` is (before, `p.n--`
  kept `Positive` on a field that could reach 0). (b) A literal that
  replaces the sibling while the claimed field comes from the spread is
  refused (`qual-depend-field:spread-pair`) rather than re-checked. (c) A
  struct field's claim that names no other field is refused at the
  declaration (`qual-depend-field:not-a-sibling`). (d) A field read from a
  temporary (`make().pos`) carries no claim. Each is the minimal sound rule;
  the alternatives are a narrower step rule (drop only dependent claims, and
  keep `Positive` on `n++`, which would need the qualifier's own semantics to
  be sound) and checking the spread's field against the new sibling.
- The `while ++pos is Idx(str)` decision is closed: built 2026-11-11 as
  [is-narrow-step] (COMPLETED.md).
- **Not probed: a lambda capturing a narrowed local the fn then writes**
  (found by review 2026-11-11, [ir-narrow]): a lambda made inside `if o is
  Int { … }` captures the narrowing (`o_3`), so after `o = 5` a later call
  may see the old value on Kotlin, as before the write-to-storage fix.
  Whether that is wrong depends on what a Salvo capture is (a value or the
  variable), which `docs/language/Lambdas-and-Variadics.md` should say;
  then a run-data case on both backends.
- **Rust: the narrowing write sets are per fn and by name**
  ([rs-narrow-mut]): `reassigned`/`written_through` in the Rust emitter's
  body scan key on the local's name, so an `is … k` binding only written
  through, in a fn where a sibling scope's `k` is reassigned, is refused
  (`rs-narrow-mut:reassigned-alias`) though it is fine, and one only read
  takes a needless clone. A refusal, never wrong code; `assigned` has the
  same granularity.
- **A narrowing of an `is` binding does not reach the branch**: in `if o is
  Int k && k is Idx(s) { … }`, `k` reads as `Int` in the branch, since the
  right side's narrowing of `k` is installed before the branch declares the
  binding (`check_if` applies narrows, then `check_branch_block` declares).
  A precision gap, not unsound.
- **Coarse spots left in claim identity**: a value that holds a borrow in
  more than one `proj` field (a zip over two lists), or through an owned
  field storing a view, has no projection the analysis knows, so its fields'
  claims serve only that value; a struct destructured from a temporary has
  no identity, so its fields carry no claims; an iterable named by a field
  path (`for i in p.it`) takes `p`'s whole identity (`pass_source_roots`).
- **A derivation's marker is per binding, not per run of a loop**: an
  un-spellable derivation (`let a = get(xs, k) ?: …` in a loop body) is
  marked with its binding's span, so a claim about one iteration's `a`,
  stored in a variable outside the loop, still matches the next
  iteration's — as every claim about a loop-local did when identities were
  roots alone. A per-iteration identity (a fresh id per walk of the body, or
  stripping claims about a loop-local at the back edge) would close it.
- **Not probed**: a qualifier field override ([qual-field-override]) whose
  type holds a place template is returned by a field read unrooted
  (`field_override_ty`), and an unrooted claim satisfies any rooted one
  where the relation is lenient. No override can spell a sibling place
  today as far as the review found, but nothing refuses one.
- **A `while`'s second body pass re-analyses the condition** in the back-edge
  state (`check_loop_body_in`), which rewrites the condition's span-keyed
  tables (`expr_ty`, the `is` tests) with what it reads there; correct for
  the claims, but any table a later phase reads off the condition now
  reflects the back edge, not the entry.
- **Smaller leftovers**: no test yet for a user lending fn whose pass keeps a
  part of the lent argument (the rule is built: such a pass's fields claim no
  projection); a tuple pattern still links a Copy-scalar element
  (the struct pattern no longer does, [copy-scalar-free]); the language
  server closes only a one-line open header, so a cursor on the continuation
  line of a header that spans lines still gets the generic list.
- **A fn parameter's place claim naming no parameter is accepted**: `fn f(s:
  Str, i: Idx(nothing) Int)` checks clean, the claim satisfiable by nothing;
  the struct-field form is refused (`qual-depend-field:not-a-sibling`), the
  signature form should be too.

### 0bq — What `_` bindings left (2026-11-14)

Found building [var-discard] (COMPLETED.md's entry of 2026-11-14).

- **A comptime qualifier pattern has no wildcard**: `[if f.type is <_, hi>
  InRange(_, hi) *]` is refused, since a pattern's arguments are type
  positions, where `_` is refused. Matching a constant without binding it
  would be a pattern feature (a wildcard argument), not a binding — the
  user's call, if wanted. Today a binder that is never read does the job.
- **`_` in a type position reads as a generated name**: the message is
  `comptime-hygiene:generated-name` ("`_` is a compiler-generated name and
  cannot be written"), which is wrong about `_`, the one name ending in `_`
  the compiler never makes. A plain "expected a type" would be truer.
  Repro: `fn main() -> None { let x: _ = 1 }`.

### 0bp — What reserving the trailing `_` left (2026-11-13)

Found building [name-reserved] (COMPLETED.md's entry of 2026-11-13); none
is a capture of a program's name by one the compiler made, which the rule
closed. The derived-name collisions this section recorded were closed
2026-11-14 by [backend-derived-names] (COMPLETED.md's entry "Names a backend
derives are refused where they meet the program's"); what that left is here.

- **Agent's call, to confirm: test run fns are told apart by their module,
  not refused.** The user asked for an error naming both declarations
  wherever names spell alike once derived. A test's run fn
  `__salvo_test_<module>_<n>_` (modules `a.b` and `a_b` both make
  `__salvo_test_a_b_test_0_`) met only in the generated harness, as an
  ambiguous call; the harness now calls `f@a.b.test(…)`, so both programs
  run and nothing is refused (each fn lives in its own module, where its
  number makes it unique). A comptime call's hidden fn already worked that
  way (`__salvo_comptime_a_b_to_json_0_@a.b`, probed on both backends). The
  alternative is a refusal of two modules whose `_`-joined paths are equal,
  which would refuse programs that run.
- **Agent's call, to confirm: what counts as meeting a derived name.**
  Every type declaration of the module (struct, union, effect, handler,
  platform type) on both backends, even one a backend emits no class for (a
  Kotlin named union), and the Kotlin facade `<File>Kt` whether or not the
  file has top-level functions, so the rule is one sentence and a program's
  validity does not hang on what a module happens to emit. Functions are
  left out: a Kotlin `fun` and a class may share a name, and Rust keeps
  values and types apart.
- **Agent's call, to confirm: a module meets a runtime file only when the
  program ships it.** A module `wire` compiles until the program first needs
  the codec runtime (`wire.kt` / `wire.rs`), and is refused from then on.
  The alternative, refusing every runtime file name whether shipped or not,
  needs each backend's fixed list of runtime paths, which changes when a
  runtime file is added; the durable fix is a directory of the runtime's own
  (the comment on `no_duplicate_paths` says so too).
- **`salvo analyze` and the language server do not report a backend's
  refusals**, these included: they run no backend. A "check for backend"
  pass (a backend's refusals without emitting) would let the editor show
  them; today they surface at `compile`/`run`/`build`/`test`.
- **Not probed: a Rust library's crate root.** With no module declaring
  `main`, the crate root is `lib.rs`, and a program module `lib` is emitted
  at that path; the root's header is prepended to the module's file rather
  than a second file written, so neither path check sees it.
- **Not tested: a type `TestKt` in a test annex** (`heap.test.sv`, facade
  `TestKt`). The check covers it (`module_file` takes annexes); emit data
  has no annexes, so a test would be a CLI one.
- **Not probed: a Salvo module `platform.<m>` on Kotlin.** Host files live
  in package `salvo.platform.<m>`, which is also the package a program's
  module `platform.<m>` would get, when the platform root is not named
  `platform/`. Rust mounts host files as `platform_<m>`, deconflicted with
  `_`.
- **Open defect (pre-existing): a program's `__raw` gets no move or leak
  reports.** The IR checks take any local whose written name starts with
  `__` for a compiler temporary: `ir/flow.rs`'s `report_use`,
  `report_part_use` and `report_write_into` skip it (no use-after-move),
  `ir/check.rs` skips it for an assignment over an obligation and for
  branch conflicts, and `report_one` calls it "this value" in a leak. A
  program may write `__raw` (only a trailing `_` is reserved), so
  `let __raw = make_linear(); eat(__raw); eat(__raw)` is not reported. Not
  a swap to `is_reserved_name`: the builder's numbered temporaries are
  `fresh("__cmp")` → `__cmp~1`, whose base has no `_`, and a narrowing of
  the program's `__raw` is `__raw~2`, so the two are apart only by where
  they were made. A fix marks the builder's bases (`fresh` of a fixed
  base, `__cmp_~1`, which changes every emitted temporary's spelling) or
  keeps a set of the locals the builder made beside the body.

The star-import item (Kotlin naming its runtime bare under `import
salvo.*`) was closed 2026-11-14 by qualifying every runtime name
(COMPLETED.md, "The union wrappers are `UnionN` again").

### 0ce — Roots in types: what is left (the roots-in-types build, 2026-11-21 to 2026-11-25)

The roots-in-types build put a projection's roots into the checker's
types, let type variables bind projections, and rendered both on Rust.
Its record is COMPLETED.md "Design record: roots in types" (the model, the
user's decisions, the options rejected) and "Design record: the
roots-in-types build" (the packages and their commits); each package's
decision-log entry has the detail. This section is what the build left:
the questions for the user, the open defects and gaps by area, the
transitional items still standing, and the agent's calls the user has not
confirmed. What the explicit-roots run and the 2026-11-17 batch left
before the build is at the end ("Before the build").

#### Questions for the user

- **Writing a `Mut` field through a read-only parameter** (found by WP-K3;
  a [backend-never-wrong] gap): it fails rustc E0594 with no Salvo
  diagnostic, though the checker accepts it and Kotlin runs it:
  ```salvo
  struct Player canbe Mut { hp: Int }
  struct Team { p: Mut Player }
  fn poke(t: Team) -> None { t.p.hp = 7 }
  ```
  (Rust renders `t: &crate::Team`.) Either the checker refuses the write
  (a plain value's `Mut` field is read-only behind a borrow) or Rust
  renders such a parameter `&mut`: whether a `Mut` field stays writable
  inside a read-only value.
- **A read-only container of views at a `let`** (WP-F, Q4's consequence):
  a container of views keeps its elements' roots exactly, so a local `out
  = filter(local, keep)` cannot be re-pointed at `filter(ws, keep)` with
  any annotation: `Mut List<Str in local>` fits neither `Mut List<Str in
  (local | ws)>` (invariant) nor `List<Str in (local | ws)>`; at a `let`
  annotation even a read-only `List<Str in mine>` is refused for
  `List<Str in (mine | ws)>`, though Projections.md says a read-only
  container widens like its elements (it does at a call). The message says
  to bind a second local. Should a read-only container widen at a `let`
  and an assignment as at a call, or a fresh value (a call's result) fit a
  wider local?
- **A bare `(x: T)` callback over places** (Q-G2, 2026-11-21: "keep
  read-only now and revisit once WP-J renders call-site callbacks"): WP-J
  renders them (J5a), so the revisit is due. Today a bare `(x: T)` callback
  is lent read-only even where `T` binds a place (K5 (a)); the alternative
  lets it write the place's root (`each(hurt, (p) -> p.hp = 1)` writes
  `squad`, the lambda holding `squad` writably).
- **Places at an effect-member call** (WP-G's call 2b): a member
  declaration gets the "hands out places" fact, but a member call answers
  no place (its result holds its declared lends, never a view). Answering
  places there is a change to member lends.
- **A slot in a user struct's type argument** (WP-D's call 8): `-> Box<Str
  in ?r>` (a slot alone over a concrete element) is
  `proj-infer:struct-type-arg`; should it bind? It would need
  `root_bindings` through struct type arguments.
- **`Idx` over an array measured by name** (WP-M left): the Rust
  backend's `Idx` `qualifies` test over an array (body.rs, [col-slice])
  is keyed on `std.core.array`'s `size`, the one name-keyed walk rule
  left; put it under the declaration rule of 2026-11-21 or not.
- **The root bundle, to revisit** (user, 2026-11-21): `It(?i)` given a
  struct type with several roots is refused on Rust
  (`rs-slot-root:two-roots`): a generic fn cannot take one hidden root per
  root of a struct it does not know at its declaration. The bundle (one
  parameter `i` whose Rust type is the tuple of the struct's roots, chosen
  per call, unpacked for the struct's own members) is the motivating
  example.
- **Field sets' spelling** (flagged by WP-IN): Projections.md "What a
  projection is not, yet" sketches a projection onto several fields of a
  struct as `proj(p) Mut { str, pos }`, a spelling from before `T in
  root`; the page says the spelling is not chosen. A language-surface
  choice for when field sets are designed.
- *(Answered: `Map` gets no `Iter` instance for now, user 2026-11-24;
  added when a program needs one. Two temporaries are two roots, user
  2026-11-21: rebinding an inferred local to another temporary's
  projection stays refused.)*

#### Open defects and gaps

**Checker: roots and fate links.**

- **A `for` over a pick of a narrowed union's field with a temporary
  default is refused** (found by WP-P's `modules/aws/check.sh` at
  `55f2d6fc`; a false refusal, so `check.sh glue` fails for `sqs_live` on
  both backends): in `modules/aws/demo/sqs_live/salvo/main.sv`,
  ```salvo
  when got {
      is Ok {
          for m in got.messages ?: List<Message>() {
              println("received: ${m.body ?: ""}")
          }
      }
      …
  }
  ```
  is "`for` over `List<Message>` is `next(iter(List<Message>))`: this
  argument must be a projection into the container passed for its `in …`
  parameter" (`proj-anchor:not-a-handle`). When it started was not
  bisected (the build's packages ran `check.sh examples`, not `glue`).
- **Left by WP-F-late (FL6, not built; recorded 2026-11-25)**, each as it
  stands at 2a8518ad:
  - **Collapse read off the types** (the 24 call sites of WP-F's slice
    F2d): the link-level collapse in `links_for_value` (a list link kept
    `apart`, the hand-written rule) still decides where a binding's fate
    links collapse; reading it off the types disagreed at 24 sites in F2d
    (views, parameter aliases). Not re-measured; the cause was not looked
    for. The next step is F2d's experiment again (replace the rule by the
    type's chain collapse, `types::normalize_chain`, and list the sites
    whose links change), now that no expression type is rootless.
  - **`[proj-infer]`'s result-root inference where a type is not fully
    rooted** (`fully_rooted`, `cut_links_to_type`): a type with an owned
    part, a fn type or unsaid struct roots keeps links its type does not
    account for. Unsaid struct roots remain where the entry gate does not
    look (it checks projection quals only; an unwritten lambda parameter
    typed by such a position may still be one, not re-probed), so the
    exemption cannot go yet.
  - **The `let`/`return` exemptions** (C2's third part): a mismatch only
    in a value's own projection links at a `let` annotation or a `return`
    is left to the flow pass (`unsay_top_links` in `check_let`'s
    annotation check and at a `return`); making it a type error moves
    `proj-local:root-mismatch` / `proj-readonly-return` from the flow pass
    to the checker, a diagnostic sweep of its own (every checker-data
    `//~ error[proj-local:root-mismatch]` and `//~
    error[proj-readonly-return:…]` site would report from the checker,
    and the flow pass's copies would be deleted). Not started.
  - **The `proj?` fallback to fate links** (`ProjProbe::roots`): where the
    place's type names a slot (a parameter's `in ?r`), `proj?` still
    reports the links' roots; it is reached only for slots and unsaid
    struct roots. Not started.
- **`proj?` below a call's position** (WP-F's slice F3): `proj?(q.name)`
  over `q = get(squad, 0)` reports `squad live`, and `n = p.name` reports
  `squad at .name`, where the value sits at `[?].name` (the probe does not
  add the probed place's steps below a call's position); a link would need
  to record where a call's position is in its path.
- **A written root reached through a fn value's result is not linked**
  (found by WP-F-late's FL4g; at 8b13dd15 too): a call whose result is
  bound, through a type variable, from a fn value's result rooted in a
  *written* root does not link to that root, so a change there does not
  poison it:
  ```salvo
  fn pick_or<T>(xs: Mut List<T>, f: () -> T) -> T => xs, f {
      return remove_first(xs) ?: f()
  }
  fn found() -> None {
      let ys = Mut List("a")
      let os: Mut List<Str in ys> = Mut List()
      let r = pick_or(os, () -> get(ys, 0) ?: unreachable!())
      add(ys, "b")
      let _q = r          // accepted; `r` is a `Str in ys`
  }
  ```
  The consistency check does not see it (a written root is the program's
  claim). The general fix: a viewing call's result links to every argument
  reaching a root its type names, whether or not the call records a `View`
  borrow (`add_joined_root_links`' gate).
- **A struct literal whose only view is held deeper than a field's own
  projection** (found by WP-F-late's fifth slice): FL4b links it where its
  type names the root (`Bag { ws: List(window(q, 0), …) }`), but a literal
  whose deeper root it cannot read (a value whose held links do not reach
  it) still holds nothing, so a shape change of `q` does not reach it.
- **A local whose type writes its struct roots, bound from another local of
  that type, is refused** (found by WP-F-late's third slice; at the
  baseline too): `let q = Pair { first: get(xs, 0) ?: …, second: get(ys,
  0) ?: … }` then `let _w: Pair<Str, Str>(xs, ys) = q` is
  `proj-root-slot`'s "its value projects into `q`": the check in
  `check_let` counts the binding's link to `q` itself as a borrow the
  written roots must name.
- **A field bound to a local is typed as the field** (found by WP-B, still
  so at 55f2d6fc): `let who = o.customer` over `o: Order` is a `Str`, not
  the `Str in o` Projections.md's "Reading through a projection" example
  shows (`// who: Str in o`), and `return who` is refused as a borrow of
  `o`. Either the page or the checker changes; adding the projection would
  change the backends' representation.
- **A projection in other roots given to a `T in a` parameter over a list
  parameter** (found by C2's third part): any `Str in a` (or `Str in (a |
  b)`) parameter over list parameters is a position (`ref`), so such a
  projection is refused as `proj-anchor:not-a-handle` (the anchor's
  wording: "must be a projection into the container passed for its `in …`
  parameter"), and `proj-type:root-mismatch` shows only for a borrow
  parameter, a view or a container of projections (`slots/relations.sv`).
  Whether a read-only `T in a` over a list stays a position is the `ref`
  spelling's question: on Rust a parameter is a borrow whatever it is
  given.
- **`add(only, y)` blames the list** (C2's third part; message polish):
  with `only: Mut List<Str in xs>` and `y` in `ys` it says `` `only` … is
  in roots `add` does not take for `list` ``, as design §3.4 reads it,
  rather than the element.
- **`proj-type:root-mismatch` suggests `copy(…)`** (found by WP-RB) for a
  place's view stored in an inferred `const` container, not the annotation
  that takes both roots.
- **`type!` of a fn type with a writable projection result never holds**
  (found by WP-E, narrowed by WP-C4): `type!(mk: (a: Mut List<Int>) -> Mut
  List<Int> in a)` reports a mismatch printing alike; `type!(b: (a: Mut
  List<Int>) -> Int)` of `fn bump(a: Mut List<Int>) -> Int` fails the same
  way: the value's fn type carries the declaration's contract (a kept
  `Mut` parameter), the annotation's none. Owner: whoever makes a written
  fn type's contract the default one.
- **`type!` of an iterator's step result** (WP-C4 left): `type!(e: Emitted
  Mut Player in squad | Finished)` over `next(iter(squad))` fails ("their
  claims are about other values"): the value's arm is a position, the
  annotation's union arm a borrow (positions.rs marks only a result's or
  an optional's arm). And `type!` judging `Mut Mapping<Mut ListIter<Mut
  Player>(squad), Mut Player, Mut Player in squad, []>(squad, squad)`
  against the reported type of the same spelling fails (WP-S3 left; not
  chased).
- **A `when` over a mixed fn-type result at `Mut` elements** (WP-C4 left):
  `h4(a, copy)` over `let squad = Mut List(Mut Player {…})` refuses `is Mut
  Player in _` ("matches no remaining union arm") and reports the arm `Mut
  Player in squad` unhandled; `is Mut Player in squad` is the spelling
  that works.
- **A place of a mixed union does not narrow arm by arm** (WP-J6 left):
  `let s = second(ms)` (`((Str in xs | Str) in ms)?`) then `when s { is
  Str in _ {…} is Str {…} }` is "this `when` branch matches no remaining
  union arm" on both arms.
- **A lambda checked before the argument that binds its slot is not checked
  at all** (WP-C4 left): `h3b((p) -> p.zzz, a)` with `h3b<T>(f: (y: T in
  ?s) -> T in ?s, x: T in ?s)` is accepted (the lambda is typed `(Unknown)
  -> Unknown`, [type-unknown-lenient]). Owner: the call's argument order
  (check a lambda after the arguments that bind its expected type).
- **A lambda gives away a kept parameter inside a tuple** ([proj-consume];
  found by WP-S2's review): `map(hurt, (pl: Mut Player) -> (pl, 1))` is
  accepted, and so is `map(squad, (pl: Mut Player) -> (pl, 1))` over an
  owned list: the tuple holds `pl` under an owned type (on Kotlin an alias
  of `squad`'s element). The materialized element (`lmap(hurt, (p) -> (p,
  1))`) is refused by the lambda's kept-parameter rule; the written-type
  and owned-list forms are not.
- **An adaptor over `mapping`'s owned results of a non-Copy type fails to
  resolve its `?Next`** (found by WP-S3; at the baseline too):
  `filtering(mapping(iter(words), (w) -> "${w}!"), (w) -> w != "b!")` and
  `taking(mapping(…), 2)` are `implicit-resolve:no-fit`, the probe asking
  `Mapping`'s `next` for a projection where it answers an owned `Str`; over
  `Int` results it resolves.
- **A fill for an implicit records no bindings** (WP-J6's call 1): the
  checker's fill (`same`'s `?eq` filled with std's `eq`) carries no
  bindings and no type arguments (`ir/build/body/exprs.rs`
  `implicit_list`), so the Rust backend reads a mixed union's arms off the
  arguments at a top-level slot instead. Recording them would be the
  cleaner source and would let a fill whose callee has a variable that is
  not a top-level slot render. Not needed by any program yet.
- **A join falls back to the declared type** (WP-L left) where a state
  matches no declared arm by subtyping or by shape (`join_types_on_paths`'
  `return whole`), and for a qualified union (`Q (A | B)`): the fallback
  could restore a dropped element qualifier. Not reproduced with a write.
  And WP-L's hint reads a call's positional arguments against its
  candidates' non-implicit parameters in order.
- **A call through a fn value keeping its `Mut` parameter drops nothing**
  (WP-L3 left): `let f = (x: Mut P) -> bump(x)` then `f(p)` leaves `p:
  Healthy Mut P` typed `Healthy`, and `f(s.inner)` is not refused; nor is a
  fn value whose parameter has `Mut` type arguments (`g: (xs: Mut List<Mut
  P>) -> None`, `g(s.ps)`) judged by the field's declared element types.
- **One mistake, two reports** (WP-N left): `each_in(fixed, (p) -> { p.hp
  = 10 })` over read-only elements reports `implicit-resolve:no-fit` and
  then `proj-independent:shared`, as `each_mut(iter(fixed), …)` already
  did (check data
  `places/iterators.sv#a_generic_for_writes_through_a_source_it_was_handed`).
- **An internal error beside the expected independence error** (the Rust
  rendering record §9.3 defect 3): `judge(hurt2, squad, (q) -> (get(q, 0)
  ?: unreachable!()).hp < 2)`, with `judge<T>(x: T, ys: Mut List<Mut
  Player>, keep: (x: T) -> Bool) => !x`, reports "internal error: the type
  of `__pick1_` ((Mut Player in squad)?) names the root `squad`, which its
  fate links do not reach" (`proj-root-subst:uncovered`, debug builds) next
  to the independence error. Owner: the `?:` picks/joins lowering.
- **`ImplicitParam::borrowed_arms` is dead** (check.rs; built in
  `collect_implicits` and for a group's members, read nowhere; found by
  WP-D's review): delete it, or give it a reader that skips own slots
  (`roots::without_own_slots`). Owner: whoever next touches implicits.
- **`fns` groups take no `!canbe Mut`** (WP-K2's call 1): a group member
  keying by the group's parameter is not checked at all (`fns G<T> { fn
  all() -> Set<T> }` is accepted).

**Tooling.**

- **`salvo dump --phase resolve` prints a root slot binder as an
  unresolved name**: `fn count<T>(w: W<T>(?l))` dumps `W@main<T>(?l#{???})`;
  a binder declares the slot and refers to nothing, so it should print
  bare. The `resolve_iteration` golden shows it (`next(__p_: Mut
  BagIter@main(?bag#{???}))`). Unowned (`names/dump.rs`).
- **LSP hover and the wiki's signature of a qualifier** print its generics
  without `!canbe Mut` (`qualifier_signature` uses `generic_list`; WP-K2
  left).

**Rust backend** (each refusal below is of a program the checker accepts
and Kotlin runs; the ids are the BACKEND_SPEC.rust.md rules'):

- **`slots::read_slots` still unslots every type of the IR, once**
  (WP-J2's call 1): the plan wanted each reader a J slice rewrote to read
  the slot types itself, so `read_slots` shrinks. J3–J7 read the slots
  through the kept slotted signatures (`Slotted`) instead, so it is
  unchanged, and so is `Slotted` for Rust. When J2 measured it, dropping
  the unslotting changed 208 generated files, over ~540 type reads.
- **A struct holding positions, and a lambda parameter of a list-of-positions
  type** (`rs-pos-list:unsupported`): a struct field holding a list of
  positions (`items: Mut List<Mut Player in e>`) *holds* its root, so
  WP-S3's struct root group (for a struct *handing* its roots) does not
  cover it; a lambda parameter of that type given a list is refused at the
  call. Run data `types/written_positions.sv` (Kotlin only).
- **The refusals WP-J added**: `rs-slot-root:element` and `:position` (a
  bare `T` beside a top-level slot bound to positions; a written top-level
  slot whose argument is no handle), `:two-roots` and `:shared` (one
  group's positions in two roots; two groups handed one root, one
  writable), `rs-root-bundle:unsupported` (a call of a fn with several
  groups that take a root), `rs-generic-proj:two-reps` (a borrow beside
  positions; the read-only shape has a known conversion, a list of borrows
  at the cost of a copy), `rs-generic-proj:shape`'s cases, and
  `rs-mixed-arg:arms` (a bare lent `T` beside a slot bound arm by arm,
  `hp_or(u, w, f)`; a mixed value at a `(T in ?r)?` while `T` is the
  union, `longer(u, w)`, whose body `eq(a, b)` renders
  `eq__TOpt_TOpt_::<&T>(&Some(a.clone()), b, …)`, E0308). No remover.
- **Kept closures over the caller's places** (`rs-generic-proj:shape`,
  WP-Q's second commit): `keeper(hurt, …)`, `shower(hurt)`,
  `later(get(xs, 0) ?: …)`, `stash(…)` and a rootless adaptor of the
  program's own over `iter(xs)` (WP-S3 left): a kept closure is `'static`,
  so rendering them needs a kept fn value with the caller's lifetime
  (`impl Fn + 'a`, `Arc<dyn Fn + 'a>`) through returns and struct fields.
- **An owned place joined with a projection at a bare `T`** (WP-S left;
  `same(q, d)` binds `Player in (squad | d)`) is `rs-generic-proj:shape`:
  the place would be lent as `&&d`, which the call site does not build
  yet (run data `types/free_binding.sv`). So are `contains(hurt, b)` and
  `either(hurt, b)` across roots (WP-S5 left; `either`'s body is
  `rs-loc:returns-non-anchor-handle`, as at the baseline).
- **Walks the S2r rendering refuses** (WP-S2r left; emit data
  `iteration/unslotted.sv`): a consumer's writing callback over a walk of a
  list it owns (design §5.4 rule 2's sharing, permanent while `each_mut`
  keeps its slot); a single position answered over positions through a
  walk (`first(iter(hurt))`); a walk of positions through a temporary. And
  `ufirst(uiter(hurt))` reports both `rs-generic-proj:shape` and
  `rs-canbe-proj:unsupported` (the inner walk is rendered before the outer
  call's plan is known; WP-S2 left).
- **`mapping` answering other places** (WP-S5 left): one answering places
  in a root apart from its elements' (`mapping(iter(squad), (q) -> b0)`,
  `b0` in `bench`) is `rs-root-bundle:unsupported`, and one answering
  another place in the elements' root (`(q) -> if c { q } else { q }`) is
  `rs-iter-place:call`.
- **A writable top-level slot with one `Mut` parameter** (WP-J3 left):
  `first_of<T>(a: Mut T in ?r) -> Mut T in ?r` called `first_of(q)` with
  `q` taken by `get` and `is` is refused `rs-slot-root:position` and also
  `rs-iter-place:unsupported` (the handle is not found for a `LentMut`
  argument, and the call is read as handing out places).
- **A lambda answering a view that carries its path** (WP-J7 left;
  `rs-view:unsupported`), over one root or several (`via(o, (x, f) ->
  pick(x, f))` with `pick`'s returns over `o.a` and `o.b`): a lambda's
  result must look into its parameters whole, since `ret_root_paths` is a
  declared fn's. Rendering it would write the inner call's `__root{k}_`
  through, as `check_view_return` does for a declared fn.
- **No "one of" position**: a write through a projection with several
  roots stays the checker's refusal on every backend
  (`proj-handle:several-roots`, user 2026-11-21); a "one of" position
  needs a tag per value and a root per alternative for one slot. Revisit if
  the Rust backend ever renders one.
- **Hosts** (WP-I left): `rs-host-abi:concrete-element` (a host signature
  holding projections of a concrete type inside a parameter's type, `xs:
  List<Player in ?r>`; the generic rendering `T: Proj<R, Player>` is
  missing for Salvo fns too, `rs-slot-root:concrete-element`), std's
  runtime half of `rs-host-abi:static` (its `T` crosses threads; reachable
  from std only), and a platform-handler member given a list of positions
  (`rs-pos-list:unsupported`).
- **`filter` over an owned list collects its positions** (WP-M2): std's
  list fns over an owned list still hand their generic body the list's
  positions as a collected `Vec<usize>` (`&(0..squad.len()).collect::<Vec<usize>>()`,
  [rs-canbe-proj]): not a walk, and O(n) where `filter` is O(n) anyway,
  but a copy a `Proj` over the list itself would remove.
- **A cycle of kept callbacks through a member** (WP-X2's call 6b):
  `refuse_recursive_callback` sees only top-level fns' bodies and
  `FnRef::Decl` calls, so one through a handler or actor member
  (`MemberCall`, `HandlerCall`) would still reach rustc's recursion limit
  with no Salvo id. Not reproduced.
- **WP-X's and WP-X2's refusals**: `rs-fn-field:writes-capture` (a kept
  lambda assigning a capture; needs shared mutable captures),
  `rs-handle:generic-use` (a `use` of a handler at the enclosing fn's type
  variable; a `'static` handler cannot hold a borrow),
  `rs-slot-root:concrete-element` (an owned list at `List<Fighter in
  ?r>`), `rs-canbe-proj:elem-written` widened to an element a handle took
  out of a read-only list parameter (`zip_heal`), `rs-loc:handle-rebound`
  (a local holding a position assigned whole, `largest`; needs a
  rebindable handle binding), `rs-fn-field:recursive-callback` (a closure
  handed round a call cycle of kept callbacks; `Arc<dyn Fn>` would render
  it) and `rs-slot-root:element` widened to a union of a slot and its bare
  variable (`-> T in ?s | T`, `h4(a, copy)`). No remover.
- **The generic `for`** (WP-N left): a list of positions as a generic
  source (`total(hurt, …)`, `rs-generic-proj:shape`; run data
  `iteration/iterating_generically.sv#over_a_list_of_places`, Kotlin; emit
  data `iteration/sequences.sv#a_function_over_a_list_of_positions_is_refused`)
  needs the body's walk to step the positions and resolve them in the
  root; a generic body writing the elements of a source it mints its walk
  from (`each_in(c: C(?s), f: (x: Mut T), ?Iter<C, It, Mut T in ?e>)`,
  `rs-iter-place:unsupported`; emit data
  `iteration/sequences.sv#a_generic_for_writing_a_source_is_refused`)
  needs a root bundle for a walk minted inside.

**Kotlin backend.**

- **A lambda's parameter assigned whole** is refused by the checker since
  WP-X2 ([fn-param-const]); nothing open here from the build.

#### Transitional items the build left

From the build plan's transitional list (§6), the rows still open at its retirement, each
with its remover. The closed rows are in the closing package's
COMPLETED.md entry.

| Item | Introduced | Remover |
|---|---|---|
| Rust reads the slots itself in the old opt-in's shape (`slots::read_slots`, `types::unslot`, `Shared::slot_reps`) and keeps the slotted signatures (`slots::Slotted`) | WP-J2 | no planned remover (Rust backend; "Rust backend" above) |
| `rs-mixed-arg:arms` | WP-J6 | no planned remover |
| `rs-slot-root:element` and `:position` | WP-J3 | no planned remover |
| A struct field holding a list of positions, and a lambda parameter of that type given a list: `rs-pos-list:unsupported` | WP-C4 | no planned remover |
| A write through a projection with several roots refused (`proj-handle:several-roots`) | WP-C2 | stays (no "one of" position) |
| `rs-generic-proj:shape`'s cases (the position rendering's limits, a value holding writable projections without being one, kept closures over the caller's places, an owned place joined with a projection, two containers, a walk of positions through a temporary or with an unknown root) | WP-J5b, WP-S2r, WP-Q, WP-S1, WP-S2 | no planned remover |
| `rs-generic-proj:two-reps` (a borrow beside positions) | WP-J5a | no planned remover (the read-only shape has a known conversion) |
| A mapping answering places of another root: `rs-root-bundle:unsupported`; another answer in the elements' root: `rs-iter-place:call` | WP-S5 | no planned remover |
| `Placed`'s third marker `Lent` not built (an owned element's place as a borrow has no marker); a read-only projection binding spells `Owned`; locators over other anchors answer their path | WP-J4 | no planned remover |
| `rs-host-abi:concrete-element`; std's runtime half of `rs-host-abi:static` | WP-I | the generic rendering, after the build; the runtime half stays |
| `rs-slot-root:two-roots` and `:shared` | WP-J3 | no planned remover |
| `rs-root-bundle:unsupported` at a call of a fn with several slot groups that take a root | WP-J3 | no planned remover |
| A lambda answering a view that carries its path (`rs-view:unsupported`) | WP-J7 | no planned remover |
| The WP-X and WP-X2 Rust refusals ("Rust backend" above) | WP-X, WP-X2 | no planned remover |
| A list of positions as a generic source; a generic body writing a source it mints from | WP-N | no planned remover |
| A mismatch only in a value's own links at a `return` or a `let` annotation left to the flow pass (`unsay_top_links`) | WP-C2 | not scheduled (FL6 above) |
| Representation decisions link-blind (`types::same_repr`, `Ty::key_display`) | WP-A2 | stays (reviewed by WP-J2: none chooses a representation by which root a link names) |
| A type variable or slot bound out of a fn value's type at `unify` binds its roots by parameter unsaid where the pattern's parameter names a slot, another `#j` or no root | WP-E | no planned remover (narrowed by FL1, FL4f) |
| A struct literal's deeper root read off the value's type only where its held fate links reach it (`literal_roots`, `binder_roots_at`) | WP-F-late (FL4b) | not scheduled |
| A callback parameter the position leaves rootless takes the value's parameter (`types::fn_param_fits`, [proj-open]) | WP-F-late (FL5) | not scheduled |
| A group obligation's candidate whose result is in a view parameter is taken to be in that view's roots (true of iterators, not of a struct holding owned data) | WP-F-late (FL5) | not scheduled |
| A fn value's type names a slot by the parameters whose types name it (`#i`, `slots_unsaid`); only a fit reads the slots precisely (`slotted_ret`) | WP-F-late (FL5) | not scheduled (slots in fn types) |
| A `?Iter` source the body uses otherwise than by minting or copying gives the join of its argument's roots and the call's temporary root (`source_places`): read-only and linked | WP-F-late (FL4g) | not scheduled |
| The consistency check (`check_link_coverage`) skips parameters, lambda parameters and temporaries' roots, covers a `for` element by its pass's roots, and runs at `declare_var` only | WP-B | stays (each exemption reviewed in F2d) |
| A binding's links are fully its type's only where `fully_rooted`; the link-level collapse is hand-written | WP-F (F2d) | not scheduled (FL6 above) |
| IR links renamed to IR local names only where `Lower::ty_of` reads a type and in a call's `type_args` and `root_bindings` (`local_links`); written types and declaration tables keep the source spelling | WP-B | stays |
| `root_bindings` read positionally from the written signature and the argument types; none for stamped declarations, `iter fn` expansions, or a call naming a defaulted parameter that writes a slot | WP-C1 | narrowed by WP-C2; the positional reading stays |
| `proj?` reports the links' roots where the type names a slot or unsaid roots | WP-H | not scheduled (FL6 above) |
| IR erasure drops a temporary's root (`ir::build::erased::erase`) | WP-F (F2c) | stays (a borrow of a temporary needs no root) |
| A lambda at a `(x: T in ?e)` adaptor callback typed from the group's `next` (`lent_callback_params`) | WP-S2 | kept by S3; another answer in the elements' root is `rs-iter-place:call` (row above) |

#### Agent's calls of the roots-in-types build, for the user to confirm

Calls the package agents (and, where marked, the orchestrator) made under
decided rules, not yet confirmed by the user. Each points to the
COMPLETED.md entry that records it (named by its package). Calls since
confirmed or made moot by a later package are left out; the paragraph
after the list names them. A tag is the package and the call's number in
its old list (`C2c-3`: WP-C2's third part, call 3; `FL12`: WP-F-late's
call 12), so a call can be confirmed or overruled by its tag.

**WP-H**

- **H1** `proj?`'s wording: per root `squad` / `squad at [?]` / `in .1`, then `live`, `poisoned by …` (call, write through a handle, move/reassign), `poisoned on its projection arms`, or `out of scope`; roots in name order. (WP-H entry)
- **H2** A gone value (moved, taken, moved out of) reports how and no roots, and `proj!` on it is refused (`proj-assert:gone`), `proj!(x: None)` included. (WP-H)
- **H3** In a loop, live means live on every turn (may-poison joins). (WP-H)
- **H4** Commas between `proj!` roots are their own id, `proj-assert:comma`. (WP-H)
- **H5** `//~ proj[R]` compares the report's text, whitespace collapsed. (WP-H)
- **H6** `proj!` names are checked as locals in scope (`proj-assert:unknown-root`), `None` beside roots and a message refused; compared by written name, not references (no rename/hover). (WP-H)
- **H7** The probe reads the place as stored, never through a narrowing alias. (WP-H)
- **H8** `salvo compile` shows `proj?` reports with the warnings; a `proj!` in a declaration whose checking failed is not judged. (WP-H)
- **H9** A probe reaching a backend is refused with its unsupported-node error. (WP-H)

**WP-A1**

- **A1-1** Substitutions and maps carry `Named.roots`/`Qual.links` through (`Ty::map_named`, `Qual::map_tys`); claim-erasing and qualifier-stripping maps leave links alone; collectors and predicates read `args` only. (WP-A1)
- **A1-2** Rust's representation-only maps over type arguments keep a struct's roots (`Ty::map_args`). (WP-A1)
- **A1-3** `Ty::RootedVar` goes with `Ty::Var` in single-type matches and type-variable walkers; with the fallback in effect-list matches. (WP-A1)
- **A1-4** A fallback with a long body names the new variants in the fallback arm. (WP-A1)
- **A1-5** Root references are never rendered; Kotlin refuses one as `kt-ir:unrenderable-type`, as Rust does. (WP-A1)
- **A1-6** The checker's walker tests live in `check.rs` (`root_walker_tests`). (WP-A1)

**WP-A2**

- **A2-1** `==`/`Hash` on `Ty`/`Qual` are link-blind themselves (hand-written impls); `Ty::same_with_links` is the exact comparison, `types::same_repr` names representation decisions. (WP-A2)
- **A2-4** `ref` merged with `proj` keeps the inner `ref`'s container argument. (WP-A2)
- **A2-5** §3.9's writable invariance built in `is_subtype`'s qualified/qualified arm. (WP-A2)
- **A2-6** The round trip, the LSP fate-link hover and the Rust path keys spell types without roots (`Ty::key_display`). (WP-A2)
- **A2-8** `lambda_place_params`/`lent_ro_params` cleared where variable ids reset (a defect fixed; one test's diagnostic changed). (WP-A2)

**WP-B**

- **B1** A link root is the argument's variable rooted by its binding; a written annotation's roots are names, one root with a binding of the same name; the link substitution is its own `substitute_links`. (WP-B)
- **B2** A projection or view argument stands for the roots it lives in (`get(team.roster, 0)` is in `league`). (WP-B)
- **B6** A `when` binding has its subject's fate links. (WP-B)
- **B7** A call through a fn value whose result holds projections in its type arguments holds a borrow of its kept arguments (`pick(d)`); a computed callee records none (since FL4f it does, `record_fn_value_borrows`). (WP-B)
- **B8** A callee's names are marked in its declared result before type arguments are substituted. (WP-B)
- **B9** The consistency check's scope (roots outside fn types, not parameters or lambda parameters, a `let` after its statement, a `for` element by its pass); a miss is the debug-only `proj-root-subst:uncovered`. (WP-B)
- **B10** `type!` and `//~ type[…]` compare roots by spelling, as sets per link (`Ty::links_agree`). (WP-B)
- **B11** IR links are renamed in `Lower::ty_of` (a narrowing alias to its storage); other IR type sources keep the source spelling. (WP-B)

**WP-C1**

- **C1-1** The written signature lives on the module (`Module::written_sigs`), not kept for stamped declarations nor `iter fn`s, whose calls have no `root_bindings`. (WP-C1)
- **C1-2** The slot occurrence map is part of the written signature (`WrittenSig::slots`); the checker records only per-call bindings. (WP-C1)
- **C1-5** Which IR calls carry `root_bindings`: a declared fn's, an effect member's, a `for`'s driving call; builder-made and backend-rebuilt calls carry none; the IR dump does not print them. (WP-C1)

**WP-C2**

- **C2a-2** The name-clash refusal reads the written signature (stamped and `iter fn` declarations unchecked); an identity slot is a binder value argument outside a struct's root positions; reported at the type the slot is first written in. (WP-C2)
- **C2a-4** std's tuple fns' slots renamed `?ra` … `?rf` (they clashed with parameters `a`, `b`). (WP-C2)
- **C2-1** An occurrence inside a struct's type arguments given owned elements fixes the slot to `None` (`SLOT_NESTED`), whatever the top-level occurrences join: `contains(owned, borrowed)` keeps lending, `add(owned, proj)` stays `proj-consume:moved`. (WP-C2, first commit)
- **C2-4** A chain longer than the pattern binds the outermost link and keeps the rest as the slot's tail (`^r~tail`). (WP-C2)
- **C2-5** A slot pattern under outer links (`get`'s `T in ?root & list`) over a mixed union substitutes as the outer projection over the union of arms, so arm identity stays the union's. (WP-C2)
- **C2-6** The expected type binds only a slot no argument bound (`slot_unbound`); an argument's `None` is kept. (WP-C2)
- **C2-7** A local or `type!` annotation `Mut X in (a | b)` over several roots is a borrow, not a position. (WP-C2)
- **C2-8** `RootBinding.arms` carries a per-arm binding, which the Rust backend spells as the variable's type argument (`Shared::slot_reps`). (WP-C2)
- **C2c-1** A mismatch only in a value's own projection links at a `return` or a `let` annotation is left to the flow pass's root diagnostics (`proj-readonly-return:not-derived`, `proj-local:root-mismatch`), not also refused by the type relation (the assignment case was answered by the user, Q4). Moving them to the checker is "Left by WP-F-late (FL6)". (WP-C2, third part)
- **C2c-2** Overloads do not rank on links: two overloads differing only in a parameter's roots are a duplicate (`fn-overload-return:duplicate-fn`). (WP-C2, third part)
- **C2c-3** `proj-type:root-mismatch` is a new id for an argument refused by its roots (`proj-anchor:not-a-handle` where the parameter is anchored). (WP-C2, third part)
- **C2c-4** Chains of different lengths compare on the links they share, lined up at either end (`chain_fits`). (WP-C2, third part)
- **C2c-5** A loop's fixpoint (`settled`) stays link-blind; the joins name every path's roots. (WP-C2, third part)
- **C2c-6** The `root = x` override is checked by subtyping (an owned temporary agrees); effect members take it. (WP-C2, third part)
- **C2c-8** A struct literal names its roots from the fields projecting them (`literal_roots`). (WP-C2, third part)
- **C2b-2** The several-roots refusal is reported only at a field write through the projection; passing one to a `Mut` parameter is the existing `plain-projection-mutated`. (WP-C2, second part)
- **C2b-3** New ids rather than new wording under old ones: `proj-handle:several-roots`, `:foreign-place`, `:owned-in-positions`, the override's two `proj-root-slot:` ids. (WP-C2, second part)
- **C2b-4** `copy` of a mixed union merges alike arms of `copy`'s type argument only; another generic's `T` keeps the run-time arms. (WP-C2, second part)

**WP-C3**

- **C3-1** A generic reply is a send: a call binding a variable a parameter's `Reply<…>` mentions to a projection is `proj-send:view` (`type_replies_with`). (WP-C3)
- **C3-2** The closure link is per argument, not per root (`carried_by_signature`). (WP-C3)
- **C3-3** The closure link to a writable argument is a container link, only for an argument that is a local name. (WP-C3)
- **C3-4** A handler's type argument "reaches a place" when it names a root other than the enclosing fn's own slots, or holds a projection naming none (`handler_arg_reaches_places`); checked for `use`, `with` and `spawn`. (WP-C3)
- **C3-6** `declares_roots` deleted from check.rs; the Rust predicate reads `Named.roots` and `Field.root_slots`. (WP-C3)

**WP-D**

- **D1** A type variable's own slot is no projection the fn answers, for every reader asking which projections a signature answers (`roots::own_slot_quals`); deduction is the one reader that counts it (`pick`). (WP-D)
- **D2** Any other slot's roots are every parameter writing it (`roots::root_params`); the derived-return summary still takes the first parameter (positions.rs). (WP-D)
- **D3** positions.rs stays a syntax pass, made slot-aware. (WP-D)
- **D5** `It(?i)` is accepted by `validate_type`. (WP-D)
- **D6** The ABI stamp changes (signatures hashed as written keep their slots), nothing else in `lib/platform`. (WP-D)
- **D7** An unbound slot in a result over a concrete type is `proj-infer:return-no-source`; over a type variable it is the variable's own slot. (WP-D)
- **D8** A slot alone over a concrete element of a user struct's type argument stays `proj-infer:struct-type-arg`, now in results too; **for the user**: whether such a slot should bind (it would need `root_bindings` through struct type arguments). (WP-D)

**WP-K**

- **K-2** The written-type check: a keyed container over `T` written in a signature, a field, an alias or a qualifier's value slot needs `T !canbe Mut` (97 std declarations); types written in a body are not checked, the constructor call they type is. (WP-K)
- **K-3** One mistake, one diagnostic: a call taking a keyed container over the variable is not checked again; a refused type parameter is not reported again at its body's calls. (WP-K)
- **K-4** Shape: a separate `generic_not_canbe` list, `!canbe` only before `Mut` (`generic-canbe-mut:not-mut`); ids `:binds-mut`, `:not-declared`; heaps and `Sorted` stay unmarked. (WP-K)

**WP-E**

- **E1** A nested fn type naming an outer fn type's parameter is refused (`fn-type-roots:outer-param`); a root naming a field path below a parameter (`T in xs.items`) is the parameter. (WP-E)
- **E1a** A value whose result holds a rootless projection does not fit a fn type naming its result's roots by parameter (`result_roots_known`); at a fn-typed parameter (invariant) both ways, stricter than sound. (WP-E)
- **E2** A result whose every root is a parameter's borrows exactly those arguments (`roots_by_param_only`). (WP-E)
- **E3** A type variable or slot bound out of a fn type's result binds its roots by parameter unsaid; narrowed by FL1 and FL4f, the rest is the open item "Roots bound out of a fn type's result". (WP-E)
- **E5** A fn type naming a root by parameter prints every parameter's name (`(a: X, b: Y) -> Z in a`), `#i` where its contract keeps none. (WP-E)
- **E6** `FnParamContract`'s `==`/`Hash` skip the parameter's name (overloads differing only there are duplicates), except where a claim names a parameter (`fn_contracts_same`). (WP-E)

**WP-F**

- **F1** A pass struct's roots are named like the parameters they hold (`struct Pairs(xs, ys)`), only borrowed ones are roots; the step's parameter writes a slot per root. (WP-F)
- **F4** A writable view's write is found in its fields' written types (`proj-root:several-view`); a field holding another view writing through `d` is not looked into. (WP-F)
- **F5** The Q-F2 sweep gives each view parameter fresh slots named after the struct's roots (`?r`, `?r2`, …); a result names the first kept non-scalar parameter. (WP-F)
- **F6** Re-pointing a view local across roots is gone with Q4: `rs-repoint`'s programs re-point within one root; `rewrite` was deleted. (WP-F)
- **F7** A whole-variable alias of a parameter is a place in the parameter (`let local = a; View { items: local }` is `View(a)`; `place_link_roots`). (WP-F)
- **F8** A temporary's root is a `Ty::ValueRef` with an id from `types::TEMP_ROOT_BASE`, not a new root kind; spelled as written, elided past 24 characters. (WP-F, F2c)
- **F9** Only a call's or a struct literal's value, or a field of one, is a temporary (`computes_new_value`); a branch, a block or a re-typed read may be a local. (WP-F, F2c)
- **F10** The binding forms stay: a pick of a temporary's projection bound by `let` keeps the temporary's root (Rust hoists it); the consistency check skips temporaries' roots. (WP-F, F2c)
- **F11** Fate links take their roots from types only where `fully_rooted` (`cut_links_to_type`); the link-level collapse stays hand-written (24 call sites differ). Open: "Left by WP-F-late (FL6)". (WP-F, F2d)
- **F12** F2d's lost-roots list (33 bindings, results of `filter`/`map`/… over lists of projections) reviewed: none is a place in the lost root. (WP-F, F2d)
- **F13** `proj?` reports the type's roots with a position from the link (` at [?]` for a projection a call handed back), the links' roots where the type names none; its known gap is in "Open defects". (WP-F, F3)

**WP-R**

- **R1** A one-of struct root names places only (`Two(t | s)`): a slot or `None` among them is `proj-root-slot:one-of-not-a-place`. (WP-R)
- **R2** A one-of root stands only where a struct's roots do; as a qualifier's or fn slot's argument it is `proj-root-slot:one-of-not-a-root`. (WP-R)
- **R3** A deduction's `in …` entry follows the qualifier's spelling (`=> .second: in (a | b)`). (WP-R)

**WP-K2**

- **K2-1** `fns` groups take no `!canbe Mut` (nor `canbe`); a group member keying by the group's parameter is not checked at all (`fns G<T> { fn all() -> Set<T> }` accepted). (WP-K2)
- **K2-2** An effect written with arguments is checked wherever it is named; a handler's construction checks the handler's marks; an effect-member call is not checked for the effect's parameters. (WP-K2)
- **K2-3** A handler's own written types are checked against its marks. (WP-K2)
- **K2-4** One diagnostic per missing mark; a call is exempt only through a required, non-variadic parameter keyed by the variable (`s: Set<T>`); a written `Mut` type is a mistake per place it is written. (WP-K2)

**WP-G**

- **G1** "Hands out places" is a function of the written signature (`check::hands_out_places`, stored once as `FnDecl::hands_out_places`), no `Checked` table. (WP-G)
- **G2** "Rooted in its view's slots": every root of a result arm is a slot the parameter's written type names, or the parameter itself when it is a struct or type variable written with root slots; the parameter written and declared `Mut`; a projection into an unslotted type-variable parameter has none. (WP-G)
- **G2b** An effect member's declaration gets the fact too, but a member call answers no place (its result holds its declared lends): answering places at a member call is a change to member lends, **left for the user**. (WP-G)
- **G3** Rust steps a walk of positions through any generic step shaped `Emitted T | Finished` over its one written parameter (`steps_positions`), not only std's. (WP-G)

**WP-L**

- **L1** A write drops the set a call taking the value `Mut` drops (all but `Mut`, provenance, `proj`/`ref`, `Disjoint`, `once`, `Linear`), with no field dependency; dependent claims about others are not its state. (WP-L)
- **L2** An element write drops the state of every writable element type the root holds, at any depth (element links carry no element step), from every live value projecting into the root too. (WP-L)
- **L3** An element replaced whole keeps the element type's qualifiers; a part of an element drops them. (WP-L)
- **L4** A callee whose parameter's elements are `Mut` drops the argument's element qualifiers at the call. (WP-L)
- **L5** The hint is given only at a refused call (`call-resolve:no-overload-why`), not at a `let` annotation or a `return`. (WP-L)

**WP-J1**

- **J1-1** `FnDecl.borrows` stays a field: the IR's types do not say every result's lends (`fn_lends`' default for a result naming no root is a checker inference). (WP-J1)
- **J1-3** `StructDecl.roots` (declared roots by name, not dumped) is what `ir::sig::field_root_slots` indexes. (WP-J1)
- **J1-4** `field_root_slots` reads through optionals and not other unions (`v: Str in r | Int` names no root). (WP-J1)
- **J1-5** A handler member's slotted variables are its own (`Shared::slotted_vars`). (WP-J1)
- **J1-6** Every call's `type_args` go through `local_links`; a handler construction's type arguments stay as they were. (WP-J1)
- **J1-7** The acceptance greps read as meant (`\bcanbe_proj\b` and `RootBinding`'s `.shown` empty; the `rs-canbe-proj:*` message fns and `ProjProbe.shown` are other things). (WP-J1)

**WP-J2**

- **J2-1** The Rust backend reads every type through `types::unslot` once (`slots::read_slots`) and keeps the slotted signatures (`slots::Slotted`); per-site reading changed 208 generated files, so it was not done; `read_slots` is left open ("Open defects and gaps", Rust backend). (WP-J2)
- **J2-2** `fn_roots_named` applied by neither backend, deleted. (WP-J2)
- **J2-3** `Shared::slot_reps` is applied where a call's type arguments are read (`call`, before `loc_call`), so it also spells calls the pass never walked. (WP-J2)
- **J2-4** The `same_repr`/`key_display` review: every site stays link-blind, none chooses a representation by which root a link names. (WP-J2)

**WP-J3**

- **J3-1** A signature writing one binder twice (`binder_written_twice`) is lowered as written, so `sorted.next`'s parameter and result share `?m`; a binder written once stays an identity binder; `Ctx::written_ty` answers `Unknown` rather than approximate. (WP-J3)
- **J3-2** Grouping reads the slotted signature (`Slotted::of_fn`), not the emitted types. (WP-J3)
- **J3-3** "Takes a parameter" is `rooted_vars` and `bundled_fn`; one group keeps the bundle's rule, renamed `__R0_`/`__r0_`; caller-written closures keep `__b_`. (WP-J3)
- **J3-4** `rs-slot-root:shared` and `:two-roots` are reachable (`zip_heal` failed E0499; `heal_both` silently wrote the wrong player); both refused, both run on Kotlin. (WP-J3)
- **J3-5** A call of a several-group fn is `rs-root-bundle:unsupported`, a several-group body's call of another bundled fn too. (WP-J3)
- **J3-6** A top-level slot is read off the slotted signature (`top_slots`); a consumed one keeps its rendering; the representation is chosen per call (`top_rep`). (WP-J3)
- **J3-7** A projection argument is lent one deeper; an owned one is not. (WP-J3)
- **J3-8** The position needs handles (one index step, one container, the call bound by `let` where it answers the slot); otherwise `rs-slot-root:position`. (WP-J3)
- **J3-9** `ModuleEmitter::type_arg` spells only the top-level slot's position (`pick::<usize>`). (WP-J3)
- **J3-10** A call result's `ref` container comes from its lent handle argument's container when the callee answers that place (`answers_own_place`), not from the result's link. (WP-J3)
- **J3-11** A position is one list index after fields; any other dynamic step is `rs-slot-root:position`. (WP-J3)

**WP-J4**

- **J4-1** Which locators take `Placed` (`placed_var`): a Salvo-bodied top-level locator over a `List<T>`/`Deque<T>` parameter answering a place of that bare unslotted `T` (std's five); any other answers its path, the `Owned` reading. (WP-J4)
- **J4-2** A read-only projection binding spells `Owned`, not `Stored` (`Stored` would answer `&String` where the caller binds `&str`). (WP-J4)
- **J4-3** The caller's own `__M_` only at an unchanged forward (`forwards_own_place`); otherwise `Owned` and the composed path. (WP-J4)
- **J4-4** The marker is one type parameter `__M_`, last; a call spells `_` for each type argument; a fn value of a `Placed` locator spells `Owned`. (WP-J4)
- **J4-5** A `Stored` call is a value (no handle, no materialization). (WP-J4)
- **J4-6** A deque's `resolve_split` makes the deque contiguous first; nothing calls it yet. (WP-J4)

**WP-J5a**

- **J5a-1** What J5a renders of the old `rs-generic-proj:unsupported` calls: a Salvo-bodied fn, each variable bound to a plain projection of a named non-scalar type at a `List<T>` or lent bare `T`, with a `List<T>` result at most; the position where an argument holds positions, else the borrow as the caller holds it. (WP-J5a)
- **J5a-2** A handle at a read-only bare `T` beside no positions stays refused (the materialized borrow is not built). (WP-J5a)
- **J5a-3** A lambda's parameter over a position is always a copy bound as a handle (`let q: usize = *q`, no longer `mut` since X2-7, assigning it whole being refused); a lambda answering a position must answer one of its own parameters. (WP-J5a)
- **J5a-4** What a callback captures is over-approximated: every callback over a position captures its root, writably where a parameter is `Mut T` or it writes the root; two callbacks over one root, one writing, are refused. (WP-J5a)
- **J5a-5** With a callback over a position, every other non-trivial argument is hoisted, in order; a place with a computed index is hoisted whole. (WP-J5a)
- **J5a-6** A wrapped fn value is the fn value rendered over the element, called inside the wrapper; a computed one is bound in its place. (WP-J5a)
- **J5a-7** `Stored` only for a list of positions at a `Placed` locator whose variable only its anchor mentions; a locator with a callback over the variable stays `rs-pos-list:unsupported`. (WP-J5a)
- **J5a-8** A read-only lambda answering a borrow (`lmap(hurt, (p) -> p.name)`) renders as the owned `String`; no block of its own. (WP-J5a)

**WP-J5b**

- **J5b-1** Clauses 1 and 2 read every variable no slot touches bound to a projection, a value holding one, or a type with roots (`keeps_fn_over_call`); a refused call renders `()` so no second refusal follows. (WP-J5b)
- **J5b-2** An implicit is a fn value whatever its type; a struct's fn binder counts as a fn value over the struct's other type arguments. (WP-J5b)
- **J5b-3** Clause 3 over a variable rendered as the caller holds it (`borrow_captures`): the arguments borrow every root the binding names; a lambda writing such a root beside them is refused (`walk(iter(squad), () -> { h.hp = 3 })`); a local fn value used inside a lambda of the call is refused beside such a binding. Its second half stays defensive (unreachable). (WP-J5b)
- **J5b-4** `rs-generic-proj:shape` is one id with the shape named in the text, for the position rendering's limits. (WP-J5b)
- **J5b-5** `first_of` renders as the borrow (`first_of::<&str>(&long)`), not the design's `first_of::<usize>`. (WP-J5b)
- **J5b-7** `h3`'s read-only form given a handle is the position (`h3::<usize>`), given a borrow the borrow. (WP-J5b)

**WP-J6**

- **J6-1** A mixed union's arms are read off the arguments where the binding records none (a direct `eq(u, w)`, an implicit's fill) at a callee whose variables are top-level slots only. (WP-J6)
- **J6-2** A fill's parameters lose the arms' projections, so the arm view borrows each arm in a form that takes either (`&__a_[..]`, a deref coercion). (WP-J6)
- **J6-3** Rule 1's written parameter types on a fn value over the union were not needed (closures take their types from the callee's turbofish). (WP-J6)
- **J6-4** `held`'s per-arm lending is not folded into `mixed_view` (it would move goldens). (WP-J6)
- **J6-5** `second(ms)` needed nothing (the checker answers a place of the union; J4 materialized it). (WP-J6)
- **J6-6** Rule 2 is narrower than "every occurrence top-level": a lambda or fill typed over the arms and a result over `T` keep the union; `rs-mixed-arg:arms` refuses what neither renders. (WP-J6)

**WP-J7**

- **J7-1** A slot over a view parameter stays refused for a fn value over several roots (`fn_ty_view_result_params`). (WP-J7)
- **J7-2** A slot's argument is anchored as the one-root case anchors it (`anchor_handle`). (WP-J7)
- **J7-3** The array fix is made where closures' parameters are spelled (`closure_params_at`): a lent array is `&mut [i32]`/`&[i32]`. (WP-J7)

**WP-C4**

- **C4-1** A lambda's answer at a read-only result is judged only where the call bound the result's root to one of the caller's places; a writable result is judged whatever names its root. (WP-C4)
- **C4-2** The answer refusal has its own text under `proj-type:owned-value`. (WP-C4)
- **C4-3** A block lambda's `return copy(p)` at a writable bound result reports only the answer refusal (the reader error is skipped). (WP-C4)
- **C4-4** Rule 2 marks held writable projections in a local's annotation, a lambda parameter's, a struct field's and a fn type's parameters and result, not their top level; one over several roots stays a borrow. (WP-C4)
- **C4-5** The Rust backend refuses a struct holding a list of positions, and a fn value given one through a fn type's parameter (`rs-pos-list:unsupported`); Kotlin runs them. (WP-C4)
- **C4-6** A named fn given at a bound place result is judged by its written result (`refuse_owned_fn_answers`); only named calls, not implicit fn values. (WP-C4)

**WP-E1**

- **E1-1** A pick whose right side escapes is a locator (`get(squad, 0) ?: return 0` binds a handle), only where the found arm is the narrowed element itself. (WP-E1)
- **E1-2** A place handed to a read-only projection's slot is borrowed shared (`value_into`). (WP-E1)
- **E1-3** A one-statement escape stays on the binding's line. (WP-E1)
- **E1-4** Only a pick keeping every present arm is a handle (defensive guard). (WP-E1)
- **E1-5** A nested locator is evaluated once (`with_bound_anchor`; `idx` printed twice on Rust before). (WP-E1)

**WP-L3**

- **L3-1** What a declaration fixes is its written type, generics as variables (`declared_field_shape`); any write inside a field place drops the state of the variable's writable type arguments, all of them (`drop_mut_elems_state`). (WP-L3)
- **L3-2** A collection field's own state qualifiers count (`items: Sorted Mut List<P>`: an element write is refused). (WP-L3)
- **L3-3** Through a link, the linked place's writable elements count unless the write lands in the place itself; a view linking several fields: a write through one is refused for any linked field whose declaration fixes a qualifier. (WP-L3)
- **L3-4** A call is judged as it is applied to a variable (`call_removal`); a call keeping the parameter (`=> p`) writes nothing; a `+Q` with arguments gives nothing back to a field. (WP-L3)
- **L3-5** A call that may write the elements of a non-identifier argument is checked against the field's declared element type. (WP-L3)
- **L3-6** One refusal per write, at the field nearest the written place whose declaration fixes a qualifier. (WP-L3)

**WP-M**

- **M1** A walk maker is read off its signature (`ModuleEmitter::walk_maker`: one lent `List<T in ?root>` parameter answering a one-root struct viewing it read-only); any other struct is no maker; deques, sets and arrays are not covered. (WP-M)
- **M2** The position a detached step answers is recovered from the borrow it answered (`crate::seq::index_in`, from addresses); over a zero-sized element type it is 0, which no program can tell. (WP-M)
- **M3** A walk of a list of positions is held as positions even when only read; an `Enumerated` pair over positions passed whole to a call is `rs-canbe-proj:unsupported`. (WP-M)
- **M3b** The list a walk is over is found once (every index on the way bound where the walk is made). (WP-M)
- **M4** One element shape: a position by value (`usize`). (WP-M)

**WP-S**

- **S0-1** An implicit group binds a callback's bare `T` only where nothing else can (`group_only`). (WP-S, S0)
- **S0-3** A body's bare struct root naming one of the fn's slots is the slot (`Gate<T>(e)`); a returned value's link to a consumed parameter holding only places in result slots is no borrow (`holds_only_result_slots`). (WP-S, S0)
- **S0-4** A field projecting a root written as the fn's slot holds a projection whose links are exactly that slot, else `proj-type:root-mismatch` (conservatively, a projection derived from a slot parameter too). (WP-S, S0)
- **S1-5** Q-G1's join with an owned place, or at a kept bare `x: T`, binds a read-only borrow (`ref_as_proj`): `pick(get(squad, 0), d, c)` binds `Player in (squad | d)` (the design wrote `Mut Player`). (WP-S, S1)
- **S1-6** What counts as a temporary at a bare occurrence: a value with no place, a Copy scalar, an unknown type; a borrowed union keeps being lent its element. (WP-S, S1)
- **S1-7** The joined place is lent through the IR's `Held { lent: true, composite: false }`, its deduction kept (`KeepAll`). (WP-S, S1)
- **S1-8** An effect member's call keeps the lend (no Q-G1 join for a member); a kept bare `x: T` beside a consumed one reads every projection it joins as a borrow (`read_vars`). (WP-S, S1)

**WP-S2r**

- **S2r-1** A `?Next` fill gives its consumer's `T` the walk's representation (`fill_walk`); a walk of positions whose root is unknown at the call is refused. (WP-S2r)
- **S2r-2** Over a walk of a list it owns, a consumer's writing callback stays refused on Rust (design §5.4 rule 2's sharing; `each_mut` keeps its slots). (WP-S2r)
- **S2r-3** A result `List<T in xs>` over positions is copied flat (O(k)). (WP-S2r)
- **S2r-4** A type argument holding writable projections beside a free position is spelled `_`. (WP-S2r)
- **S2r-5** A callback's rootless answer variable takes the root of the position it is answered from (`free_ret_root`). (WP-S2r)

**WP-S2**

- **S2-1** A lambda's written parameter type does not bind a bare `T` an argument binds to a projection of it (`map(hurt, (pl: Mut Player) -> …)` takes the projection, lent; `lambda_lent_written`). (orchestrator, WP-S2)
- **S2-2** `update` stays unslotted (positions do not borrow their root); design §5.4 rule 2's sentence withdrawn; `each_mut` keeps its slots. (orchestrator, WP-S2)
- **S2-3** A read-only `(x: T)` beside `List<T in ?root>` is given the materialized element, `(x: Mut T)` the place. (orchestrator, WP-S2)
- **S2-4** A lent element is not answered (`lent_elem_params`, `proj-consume:moved` with the `copy(…)` hint); giving it away inside the body falls to the kept-parameter rule. (orchestrator, WP-S2)
- **S2-7** A walk of positions made where nothing copies each position out is refused on Rust (`FreeRefusal::Held`, `rs-canbe-proj:unsupported`). (WP-S2)

**WP-S3**

- **S3-1** A slot an implicit group writes is bound by the group before an unbound slot is taken for `None` (`group_slots`). (WP-S3)
- **S3-2** A value in root slots the result names only is answered as derived (`in_slots_only`); body slots set aside while a field type lowers (`struct_field_ty`). (WP-S3)
- **S3-3** A signature is lowered as written when a parameter the result does not name writes binders at the roots of a struct handing a root (`binder_at_struct_root`, `hands_a_root`); structs holding their roots keep the old reading. (WP-S3)
- **S3-5** Rust: which structs take a hidden root is read off their declared roots (`slots::handed_roots`); a rootless struct keeping a step takes none, its call over the caller's places `rs-generic-proj:shape`. (WP-S3)
- **S3-6** Rust: a type variable under a struct's handed root is slotted (`Slotted::handed_vars`); the emitted std code is the baseline's with `__B_`/`__b_` renamed. (WP-S3)

**WP-S4**

- **S4-2** The docs say where the build is short of design §5.4: LANGUAGE_SPEC [proj-type-var] says an unslotted `each_mut` of a program's own checks (Rust refuses it, Kotlin runs it). (WP-S4)
- **S4-3** `heal_all(ps: List<Mut Player in ?root>)` stays slotted in Projections.md: over a concrete element type a slot is what lets one function take owned players and places alike. (WP-S4)

**WP-I**

- **I3** A host over a concrete element type stays refused on Rust (`rs-host-abi:concrete-element`) until the generic rendering exists for Salvo fns and hosts together. (WP-I)
- **I4** A slotted `List<Mut T in ?r>` group beside a writing callback takes no root, for a host as for a Salvo fn: a list of positions given to it is `rs-pos-list:unsupported`. (WP-I)

**WP-F-late**

- **FL1** A group member's result is read off its signature as written (`slotted_fit`), slots bound against the position's argument types. (WP-F-late, FL1)
- **FL2** A `RootParam(i)` read back is the roots argument `i`'s type names (a view's roots, a projection's outermost link); a place argument leaves it unsaid. (FL1)
- **FL3** A lambda over a view with several roots is lent "one of" them (a write through it is refused); only a view holding nothing but places in its roots lends them, over `Mapping` the lambda stays rootless. (FL1)
- **FL4** A writable lambda parameter has no written spelling for `type?`'s annotation, so the test asserts the read-only and `map` cases only. (FL1)
- **FL5** A parameter naming another parameter as a root is linked to it (held, unknown path), not anchored. (FL2)
- **FL6** A literal's field given a re-typed read leaves the root unsaid; only a computed value or a literal is an owned temporary, `None`. (FL3)
- **FL7** A literal's root given by an unwritten field is the spread's value's, or `None` where a default gives it; a root a field names deeper than its own projection is not read off the values. (FL3)
- **FL8** A struct all of whose roots a substitution dropped stays unsaid, not `None`; a root written or bound `None` stays `None`. (FL3)
- **FL9** `None` touching a type's `(` is a root (`Pair<Int, Int>(None, None)`). (FL3)
- **FL12** A binder written once at a view's root is a slot (`binder_at_view_root`), outside fn types and only for a parameter the result does not name; a callee's unbound slot of the same name is not the body's. (FL4b)
- **FL13** A copy of a view parameter keeps its slot (`the_cursor_reassigned` writes its two cursors with one slot). (FL4b)
- **FL14** A walk lends its callback the root its `Next` claim projects (`element_roots`) only for `X in r` with `r` a declared root; the claim is found by the group's name `Next`, not resolved. (FL4b)
- **FL15** A field read off a value that is no place is where the nearest projecting base is (`field_base_roots`), at a call's argument only; the field's own roots win. (FL4b)
- **FL16** A computed owned container whose elements are all in roots its type names is a temporary root (`owns_what_it_names`). (FL4b)
- **FL17** A literal's deeper root is read off the value's type only where its held fate links reach it. (FL4b)
- **FL18** A `waitfor` reply type left rootless is not rooted (it is `proj-send:view` already); the entry-gate assertion skips a body with errors. (FL4b)
- **FL19** The constant root is spelled so no name can take it: `'static`, then `const` (user, 2026-11-24); a join keeps it (`Str in (xs | const)`). (FL4c, WP-IN)
- **FL20** A view of a literal bound directly stays refused (`let a = substr("hello", 1, 3)`, "a view of a temporary"); a pick of it is bound. (FL4c)
- **FL21** A fn type's result is not checked for unsaid view roots (the user's answer 3 is about its parameters). (FL4c)
- **FL22** A copy's link is the view's link to each local root its type names (`copied_view_roots`), none to the view itself. (FL4c)
- **FL23** A local rooted only in the constant root widens at an assignment (`widen_const_rooted`); a local whose type the program wrote does not; the fn-type view parameter's message shows the struct's own slot names. (FL4c; the first-write parts retired by WP-RB)
- **FL24** A copy shares every part typed as a projection below the copied value (`part_plan`), not only a view's own fields; only the field case is in the test data. (FL4e)
- **FL25** A fn type's root binder is bound by any parameter's type outside fn types' results, and by an implicit group's arguments; one written in fn types' results alone is refused. (FL4e)
- **FL26** A field destructured out of a `None` root is a place in the value's own place links' ultimate roots. (FL4e)
- **FL27** A call through any computed callee borrows as a local fn value's call does (`record_fn_value_borrows`): `h.pick(d)` is `(Str in d)?`. (FL4f)
- **FL28** A value's result rooted in `#i` fits a fn type whose parameter `i` views named places, read as those places (`fn_result_as_expected`); where the expected result names a parameter the value's must name the same one. (FL4f)
- **FL29** A field whose declared type leaves a view's roots unsaid is in the place it is a field of (`held.cur` is `Cursor(held)`). (FL4f)
- **FL32** An argument-less call assigned to an inferred local takes the local's roots where its type leaves them unsaid (`b = Mut List()`); its gates are defensive, untested. (FL4f)
- **FL33** A source the body names only as `copy(c)`'s argument gives the call's own temporary root; one used otherwise gives the join of its argument's roots and that root (`source_places`); what was bound before the sources were typed is learned again (`relearn_from_sources`). (FL4g)
- **FL38** A rootless projection is open, not a wildcard: any links fit it, it fits none where a root is asked, in an invariant position it takes the roots it meets. (FL5)
- **FL39** A fn's parameters are contravariant in their links (`links_fit`, `fn_param_fits`); types stay invariant there. (FL5)
- **FL40** Transitional: a callback parameter the position leaves rootless takes the value's (`fn_param_fits`). (FL5)
- **FL41** A fn value's type names a slot by the parameters whose types name it (`pick(a: Str in ?r, b: Str in ?r)` is `-> Str in (#0 | #1)`, `slots_unsaid`); a fit reads the slots precisely (`slotted_ret`). (FL5)
- **FL42** An obligation's candidate whose result is in its view parameter is in that view's roots (true of iterators). (FL5)
- **FL43** A root not yet inferred passes (`link_fits` over `Ty::Unknown`); an obligation's candidate root renamed to `#i` is not checked to be that parameter's; the entry gate does not look at `Unknown` roots nor report the expression's span. (FL5)
- **FL44** The block-lambda branch for a rootless `return` is deleted. (FL5)

**WP-Q**

- **Q2** A callback's type holds what it names whether or not its body uses its parameter (Q-G6 read literally): `each_with(hurt, (p) -> { let _n = 1 }, first)` is `proj-independent:shared`. (WP-Q)
- **Q3** One place handed to two unslotted parameters, one a writing callback, is refused (rule 2: `with_mut<T>(x: Mut T, f: (y: Mut T))`). (WP-Q)
- **Q4** Positions borrow nothing (`positions_only`): a fn value writing a root beside a list of positions in it shares nothing. (WP-Q)
- **Q5** A kept `List<Mut T>` parameter writes its argument's roots only against what a fn value reaches by name. (WP-Q)
- **Q6** A `use` also holds what a call handed its instance consumed, when the effect has a member that consumes a parameter (`link_use_holders`, `effect_may_keep`). (WP-Q)
- **Q7** A new id `fate-poison:handler` (the `use`'s instance is compiler-named). (WP-Q)
- **Q8** What a lambda writes is the mutations recorded while its body is checked plus what the fn values it calls or captures write (`FateLink::writes`); a fn parameter writes what its type names writably. (WP-Q)
- **Q9** A holder gains a stored value's links at the call, not from its binding; a store inside a lambda body lands where the lambda is made. (WP-Q)
- **Q10** A struct literal storing a fn value holds its captures; a returned one does not. (WP-Q)
- **Q11** `rs-generic-proj:kept-callback` retired into `rs-generic-proj:shape`, not into a checker refusal: kept closures over the caller's places are accepted and run on Kotlin, refused on Rust. (WP-Q)
- **Q12** A fn whose `return` mentions one of its fn parameters takes all its fn parameters owned (`returns_a_fn_param`). (WP-Q)

**WP-N**

- **N1** Instance binding is read off the `iter` fill, not the obligation clause; `List` and `Deque` declare `: Iter<self, XIter<T>(self), T in self>`, read by nothing yet. (WP-N)
- **N2** Only an owned source the body alone mints from binds (`only_minted_from`, `source_places`); anything else leaves read-only elements. (WP-N)
- **N3** `Set`, `SortedSet`, `Str`, `Bytes` and the buffers keep rootless instances; `Map` gets none (the DECISION in "Questions"). (WP-N)
- **N4** A `?Iter<C, It, T in ?e>` binds its slot as `?Next<It, T in ?e>` does (`next_spread_pairs`). (WP-N)
- **N5** Rust: a read-only walk of an owned source renders as borrows; a list of positions as a source and a writing walk over a source are refusals with ids. (WP-N)

**WP-S5**

- **S5-1** A struct root holding no place is `None` as far as `Mapping` needed it (`Mapping<…>(squad, squad, None)`); a struct whose roots are all `None` stays rootless, and a written `Pair<Int, Int>(None, None)` is still rootless; no other site swept. (WP-S5)
- **S5-2** A position is in one container: handles joined across roots are a read-only projection, `Mut` kept (`handle_as_proj`), so `pk(p, q).hp = 4` is now `proj-handle:several-roots`. (WP-S5)
- **S5-3** The joined result is linked to every argument that put a root in the join (`add_joined_root_links`). (WP-S5)
- **S5-4** Rust renders only the identity lambda over the elements' root; another callback answering a place there is `rs-iter-place:call`, one answering another root's places `rs-root-bundle:unsupported`. (WP-S5)
- **S5-5** A `for` over a pass whose `next` projects only over struct roots held as `None` owns its element (`answers_over_none_roots`). (WP-S5)
- **S5-6** The `None` struct root is an empty link at four sites (`unify`, `subst_vars_in`, `substitute_links`, `fill_roots_in`). (WP-S5)

**WP-M2**

- **M2-1** The position a locator's walk hands out is recovered from the borrow (`index_in`); a path type of another shape binds no position and answering the element is `rs-loc:returns-non-anchor-handle`. (WP-M2)
- **M2-2** A locator's walk maker and step are read off their signatures; no name, module or body looked at (`reversed(xs)` is searched too). (WP-M2)
- **M2-3** The subject is evaluated once; a subject indexed in place (`t.lists[i]`) is not searched, nor a name bound to the element and assigned again or captured. (WP-M2)
- **M2-4** A locator over a list of positions answers the stored position by signature (`paths::answers_own_element`); a slotted anchor or a callback over `T` stays `rs-pos-list:unsupported`. (WP-M2)

**WP-I2**

- **I2-1** A map's key is a place of its own step, `PStep::Key`, only where no place in the value has the element's type; otherwise a key-place locator is `rs-path:key-place`. (WP-I2)
- **I2-2** A `Placed` locator over a Copy scalar answers its path where the caller borrows the place (`index_locator`, `placed_path`). (WP-I2)
- **I2-3** `erase`/`unerase` left the run data's program host (a program's `canbe linear` `T` is not `'static`). (WP-I2)
- **I2-4** `GET_FN`, `GET_AT_FN`, `GET_PRESENT_FN` left `salvo_syntax::known` (std's line numbers shifted). (WP-I2)
- **I2-5** The runtime case of `rs-host-abi:static` has no test (reachable only from std). (WP-I2)

**WP-X**

- **X1** Rendered where the rendering was local, refused otherwise: `rs-fn-field:writes-capture`, `rs-handle:generic-use`, `rs-canbe-proj:elem-written` widened, `rs-slot-root:concrete-element`. (WP-X)
- **X2** What hands a fn parameter on (`hands_on_a_fn_param`), a whole-program fixpoint, over-approximate. (WP-X)
- **X3** An unused bound adaptor is dropped after its `let` only for a struct the bundle names (`names_bundled`). (WP-X)
- **X4** A string literal is passed as `"…"` only where the result's roots name the parameter. (WP-X)
- **X6** One commit for X1, X2 and X4 (they share `body.rs` and `messages.rs`). (WP-X)

**WP-K3**

- **K3-1** A struct declaring a field `Mut` is no key, at any depth and under type arguments; a `canbe Mut` field is not counted; the message names the field. (WP-K3)
- **K3-2** Not looked into: a fn type's parameters and result, a qualifier's arguments, a struct's roots; a recursive struct's fields are walked once. (WP-K3)
- **K3-3** A caller's type parameter anywhere in the binding (`Set<List<T>>`) is `not-declared` unless it says `!canbe Mut`. (WP-K3)
- **K3-4** One id `binds-mut`, the reason an argument (top, nested, a field); it suggests the key type. (WP-K3)

**WP-RB**

- **RB1** One id, the signature's: a body's rootless type is `proj-type:rootless` (a body message); in a signature a view's unsaid roots stay `proj-root-slot:unsaid`. (WP-RB)
- **RB2** Refused once the body is checked (`refuse_rootless_written`), over the lowered types, so the message shows the value's roots; the sites listed in the entry; a handler whose state initializer was refused spares its members the entry gate. (WP-RB)
- **RB3** A struct literal's head names no roots (`Cursor { … }`); only its type arguments are asked. (WP-RB)
- **RB4** Fn types inside a written type are asked (`let k: (Str in _) -> Bool` refused); WP-IN relies on no rootless projection type being writable. (WP-RB)
- **RB5** A shown type names only writable roots: no temporary, no slot; `const` since WP-IN (`roots_writable`). (WP-RB)
- **RB6** The constant root's open container retired: an inferred `Mut List(substr("a", 0, 1) ?: "")` is in `const` alone, a place's view stored later is `proj-type:root-mismatch`; `widen_const_rooted` for locals stays. (WP-RB)
- **RB7** A refused annotation still takes its initializer's unsaid roots for the rest of the body (one diagnostic). (WP-RB)
- **RB8** A slot the syntax refused in a body is not refused again (`Module::refused_slots`). (WP-RB)
- **RB9** A `copy` of a value whose type a body wrote with a root is linked to the local of that name (`copied_view_roots`). (WP-RB)
- **RB10** Messages: `var-no-widen:roots` lost its first-write form; `proj-local:root-mismatch` and `proj-root-slot:mismatch` say to leave the annotation off; no message suggests a rootless `proj` type. (WP-RB)

**WP-IN**

- **IN1** `_` parses as a root anywhere, "any root": in an `is` test the projection arm in any root; elsewhere refused by `proj-type:rootless`. (WP-IN)
- **IN2** `T in xs?` is refused (`proj-type:optional-unbracketed`, showing `(T in xs)?`) and read as the optional projection. (WP-IN)
- **IN3** `proj(…)` in a type is a plain parse error, no transitional message. (WP-IN)
- **IN4** `is Str in xs` compares roots by identity, link by link: it does not match an arm in `(xs | ys)`; an unknown name is `proj-mixed:unknown-root`; `is Str in None` is `is Str`. (WP-IN)
- **IN5** `const` names no parameter in a signature (`-> Str in const` is `proj-infer:not-a-param`); bodies may write it. (WP-IN)
- **IN6** A dump prints a position's container type after its roots (`Mut A in xs<List<Mut A>>`); `Ty::key_display` keeps the internal `proj X`. (WP-IN)
- **IN7** A deduction's projection entry takes one link (`=> .items: in (a | b)`), no `&` chain. (WP-IN)
- **IN8** `(T in a) in b` is refused (`proj-type:nested-in`, read as `T in a & b`). (WP-IN)

**WP-X2**

- **X2-1** An untyped lambda parameter at a call waits for the call: refused only if the call resolves with no new diagnostic; a bare type parameter is no fn type. (WP-X2)
- **X2-2** `largest` is refused on Rust (`rs-loc:handle-rebound`), not rendered: any whole assignment to a handle local is refused. (WP-X2)
- **X2-3** A handle and a borrow of one source join as the borrow (`join_narrowed`, `handle_as_proj`). (WP-X2)
- **X2-4** `h4` is refused on Rust (`rs-slot-root:element`): a union of a slot over `T` and bare `T` counts as a top-level slot occurrence. (WP-X2)
- **X2-5** The `next = step` gap was a premature binding: a read-back binding mentioning `?` is no longer taken (`learn_from_implicits_with`). (WP-X2)
- **X2-6** The recursion limit is refused, not rendered (`rs-fn-field:recursive-callback`); `Arc<dyn Fn + Send + Sync>` is the alternative left. (WP-X2)
- **X2-7** The Rust lambda-parameter rebinding is gone with [fn-param-const]. (WP-X2)

*Left out as confirmed, answered or moot* (the old lists' numbering):
WP-A2's calls 2, 3, 7; WP-B's 3, 4, 5 and its last (`root_bindings` left
to C1); WP-C1's 3, 4, 6; WP-C2's first slice 1 (answered, the callback
slot) and 3, its second run's sub-calls (std's slots since reduced by
WP-S), its third and fourth runs' 2 (accepted as transitional by the user,
retired by WP-S2) and 3 (Q-G1); C2's second part 1, 5; its third part 7;
WP-R's 4 (decided); WP-G's 4 (retired by WP-M and WP-M2) and 5 (fixed by
WP-X2); WP-F's 2, 3; WP-E's 4; WP-K's 1 and 5 (decided by the
user); WP-J1's 2, 8; WP-J5b's 6 (renders since WP-Q); WP-Q's 1 (WP-S5);
WP-F-late's 10, 11, 30, 31, 34–37 and the first-write parts of 23
(retired by WP-RB); WP-S's S0 call 2 (rooted by FL1); WP-S2's 5, 6 and
WP-S3's 4 (WP-S5); WP-S4's 1 (done by WP-P); WP-I's 1, 2 (answered
2026-11-24); WP-D's 4, 9, 10; WP-C3's 5 (fixed by WP-J1); WP-X's 5
(answered); WP-L2's (moot with WP-L3); the orchestrator's calls after
FL4d (confirmed by the user after FL4f). P1's calls of the explicit-roots
run are superseded by the build: the lowering and rootless locals are
gone, `copy` keeps its slot (user, 2026-11-20), and its collapse call is
FL6's open item above.

#### Before the build: the explicit-roots run and the 2026-11-17 batch

From the 2026-11-17 projections follow-up batch (WIP.md, retired at the
batch's end; COMPLETED.md's "Design record: the projections follow-up
batch"). Its agent's calls and DECISIONs below remain the user's to
confirm or decide.

**The user's answers of 2026-11-18** (K1–K5, D1, D2, the implicits and
linear questions, and the agreed items) are built: the K-batch, R1–R8,
COMPLETED.md's "The projections K-batch" entry and the entries under it.
What they left is below, piece by piece ("R*n*'s agent's calls", "R*n*
left"); the two DECISIONs R5 raised (a fn type's result roots by parameter,
overlapping runs in two root slots of one view) are under "R5's agent's
calls".

The explicit-roots run (P1–P6, 2026-11-18 to 2026-11-21) built the
model of 2026-11-18 (COMPLETED.md "Design record: roots in types", "The
model of 2026-11-18") as a lowering onto the old opt-in, then stopped for
roots in the checker's types. What its packages left, and the R-batch's
items, follow as they were recorded; where the roots-in-types build closed
one, its entry says so.

**Built 2026-11-18 (P3, COMPLETED.md, [proj-write-claims]):** point 18
(a write through a projection mutates every real link of its chain; the
`Sorted` repro of "Found 2026-11-18" is closed).

P3's agent's calls (explicit-roots run), to confirm:

- **A plain write strips dependent claims** (the agent's reading in the
  user answers): `p.hp = 1` through `get(squad, 0)` strips every
  `Idx(squad)`, whichever element it names. std, the examples and
  `modules/aws` needed nothing; five test programs that wrote by a proven
  index and then used the index again needed it proven again (see the
  DECISION below).
- **A collapsed chain's list is not a link**: after `q := get(hurt, j)` a
  write through `q` mutates `squad` only, so `hurt` keeps its state
  qualifiers and `Idx(hurt)`, as it is not poisoned either.
- **A callee's `preserve` covers the argument only**: the roots behind a
  lent projection get no `preserve` (a callee preserving `Idx` for a
  handle `h := get(lists, 0)` keeps `Idx(h)` and strips `Idx(lists)`).
- **A callee that may write an argument's elements counts as writing
  them**: a call passing a value whose type arguments carry `Mut`
  (`List<Mut P>`) to a parameter whose written type arguments carry `Mut`
  (`update`'s `list: List<Mut T>`), or to a callee taking a callback with
  a `Mut` parameter, drops the argument's state qualifiers and strips its
  dependent claims, keeping what the callee preserves: `update(xs, i, f)`
  drops `Sorted` and `NonEmpty` and keeps `Idx(xs)`. The test is on the
  signature's shape, whatever the body does.
- **Any `Mut` lend of a value holding writable positions** (a list of
  places, a view with a writable field) counts as a write through them,
  whatever the callee does: `add(hurt, …)` drops `squad`'s `Sorted` and
  `NonEmpty` and strips `Idx(squad)` (Projections.md: "whether or not it
  does so on a given run"). A finer rule needs the callee to say it does
  not write through its elements.

**DECISION (raised by P3's agent, explicit-roots run): a write by a proven
index loses the proof.** With point 18 as built, `if i is Idx(xs) { let a
= get(xs, i); a.hp = 1; println(get(xs, i).hp) }` is refused: the write
strips `Idx(xs)`, so the second `get` is the optional one. Five test
programs did exactly this and were rewritten to prove the index again
after each write (`run/regressions/the_defect_round_of_2026_09_25.sv`'s
`the_total_at`, `deque_handles_and_the_total_map_at` (a `KeyOf(m)` after
`v.n = …`) and `the_update_family`; the Rust `emit/handles/lending_paths.sv`
`the_total_at`; and `check/elem_distinct/elem_distinct.sv`'s two `duel`
calls). Options: (a) keep it (sound, simple, the user's rule as read; the
cost is a re-proof after a write, or `update`); (b) a `preserve` on a
direct write, spelled at the write (new syntax); (c) dependent claims kept
by writes that are not shape changes, i.e. point 9's split back for
dependent claims only, with state qualifiers still dropped. Agent's lean:
(c), since an element write moves no position, so no `Idx`/`KeyOf` claim
can be falsified by it, and (a) makes every index-driven update loop
re-prove. Built: (a).

P3 left:

- **A fn's own `preserve` promise is checked only at calls passing the
  parameter**, not at writes through a projection of it: `update`'s body
  writes through `f(get(list, index))` and promises `preserve Idx`
  unchecked against that write.
- **A call through a fn value is not counted as an element write**: the
  rule above lives in the declared-fn argument loop only, so passing
  `update` as a value and calling it keeps the argument's `Sorted`.
- **An `&&` narrowing loses both claims when one is stripped, in a
  collapsed chain**: `let hurt = filter(squad, …); if j is Idx(hurt) && k
  is Idx(squad) { let q = get(hurt, j); q.hp = 5; type?(j) }` reports
  `Int` for `j`, where nested `if`s keep `Idx(hurt)` (not traced; a
  `remove_first` on an unrelated list keeps the other conjunct's claim).

**Built 2026-11-18 (P5, partly; COMPLETED.md, [iter-yield-proj]
[rs-iter-place]):** point 15's struct form for std's iterators (rooted
`ListIter<T>(l)` and the rest), elements living in the source (advancing
poisons nothing handed out), and places handed out by a `for` over an
iterator (Kotlin; refused on Rust); point 14's refusal of a bare type
variable at a struct type declaring roots (`proj-type-var:rooted`).

P5's agent's calls (explicit-roots run), to confirm:

- **"Elements live in the source" is decided by the view's declaration,
  not by the written slot**: a projection answered by a call taking a view
  `Mut` (an advancing call) whose struct declares roots and has no field
  but projections into them, Copy scalars and fns carries the view's
  links and not a link to the view. The written `in ?l` and `in p`
  lower alike (the checker has no slots), so the struct shape is what
  makes it sound: such a view owns nothing a projection could point into.
  A read-only locator over a view (`get(w: Window<T>, i) -> T in w`)
  keeps its link to the view, as before (dropping it lost the sibling
  rule's spare of `w` for a write through the element).
- **A write through an iterator's element spares the iterator** (the
  element's link names the pass among its `views`; the handle-write path
  spares every view it names): an iterator over a place holds a borrow of
  its shape, which an element write leaves as it was.
- **Rust reads through the borrow it has**: a `next` result and what is
  narrowed from it are spelled with their `ref` read-only
  (`FnState::iter_places`), and a field write through one is
  `rs-iter-place:unsupported` where the walk is not held as positions
  (P4's walks, P4b's adaptors and [rs-root-bundle] render the rest);
  so is lending one to a `Mut` parameter (`heal(p)`). A write reached
  another way (an alias bound by destructuring, a callback) is not traced
  and would reach rustc.
- **std's iterators over a snapshot stay rootless** (`MapKeyIter`,
  `SetIter`: they own a copied list), and so do the element structs
  `Enumerated`, `MapEntry` and seq.sv's adaptors.

P5 left:

- ~~**Point 14 is built only for struct types declaring roots**
  (`proj-type-var:rooted`)~~ (moot: point 14's refusal is retired by
  WP-C3, type variables binding any type): a bare `T` bound to a list of projections
  (`List<Str in _>`, roots in a type argument) is not refused when only
  lent, since the checker's types carry no roots to read (the DECISION
  "roots in the checker's types").
- **Not built**: the consumers' `?Next<It, T in ?e>` element roots
  (`filter(iter(hurt), …)` answers a `List<… in it>` linked to `hurt`).
  *(Point 17's `List<E> : Iter<self, ListIter<E>(self), E in self>` and
  `total` over sources: built by WP-N, COMPLETED.md.)* (`each_mut` and
  Rust positions for written walks: P4, COMPLETED.md 2026-11-21; adaptors
  over them: P4b, [rs-root-bundle].) The `rs-canbe-proj:unsupported` refusal
  "answers them held inside a value" stands where the walk is not bound or
  handed to a writing callback.

**Built 2026-11-18 (P5b, COMPLETED.md, [iter-yield-proj] [rs-iter-place]
[rs-loop-temp]):** the adaptor-element hole of "P5 left" is closed: an
adaptor holds the view it is moved, so `for p in filtering(iter(squad), …)
{ p.hp = 10 }` writes into `squad` (claims dropped, projections of it
poisoned) on Kotlin and is `rs-iter-place:unsupported` on Rust; read-only
adaptor walks over struct and string lists run on both backends.

P5b's agent's calls (explicit-roots run), to confirm:

- **The hole was not the lowering**: `?Next<It, T in ?e>` binds `T` to
  the projection type as `T canbe proj` did (`filtering(iter(squad), …)` is
  a `Filtering<ListIter<Mut Player>, Mut Player in _>`). The adaptor call
  moved its view (`=> !it`) and recorded no borrow, so the `for` took the
  adaptor for an owned temporary pass and stripped the element's `proj`.
  Built: a call that consumes an argument holding borrows (held links, or
  a view of a temporary) into a result whose type names that argument's
  type variable answers a value holding what the argument held
  (`Borrow::moved`), whatever the callee's body does. A callee that drops
  the view and answers something unrelated of the same type variable would
  be linked conservatively.
- **A local holding only held borrows moves as an owned object into a
  consuming parameter whose type variable the result names** (`let it =
  iter(xs); filtering(it, …)`, `detach(first)`): before P5b this was
  `fate-derived-readonly:shares-fate`, and std's own doc example
  (`detach(first)` in seq.sv) needed it once adaptors carried links. Into
  any other consuming parameter, or where another `Mut` or fn parameter
  names the same type variable, it stays refused.
- **A consumed argument holding borrows is linked to a result the
  instantiation makes hold borrows** even when no type variable is shared
  (`last<It, T>(it: It(?i), ?Next<It, T in ?e>) -> T? => !it`), as the
  kept ones already were.
- **Only a fn named `next` answers places in its view's roots**
  (`answers_places_in_roots`): the Rust backend reads a `next` result
  through the iterator's borrow by that name ([rs-iter-place]); another
  advancing fn over a rooted view still answers a read-only borrow. An
  adaptor's own `next` (`next(filtering(…))`) answers a read-only borrow
  too: the adaptor holds its source as a field, not a projection.
- **An adaptor over a temporary may be driven, not bound**
  (`proj-anywhere:temporary` on `let f = filtering(iter(List(…)), …)`, as
  for `iter(List(…))` itself), and its elements stay read-only borrows.

P5b left:

- **A list collected from an iterator over places is a list of borrows**
  (`filter(iter(squad), …)`, `to_list(taking(iter(squad), 2))`): writing
  through its elements is `proj-handle:no-place-write`, conservatively.
  Point 15's consumer element roots would make them places.
- **Two places `next` answered from one iterator are not apart**: after
  `let a = next(it); let b = next(it)`, a write through `a` poisons `b`
  (`fate-poison:shared-root`), conservatively: their links reach the list
  at no known position. Advancing between them (`a` written before `b` is
  taken) runs.
- ~~**Item 2 of P5b not reached**: (c) point 17's container instances and
  a generic `for x in c` over a list of places~~ (built by WP-N, Kotlin;
  Rust refuses a list of positions as a source, "WP-N left"). ((b)
  `each_mut`: built by P4, both backends.)

(P5b's two flow-pass defects — a narrowed projection surviving a change
to its root, and a source changed inside its own loop — are closed:
COMPLETED.md, 2026-11-20, P5c.)

P5c's agent's calls (explicit-roots run), to confirm:

- **A change to what a `for` walks, inside the loop, is refused when the
  loop may step again** (`fate-poison:loop-source`), for a list walked in
  place, an iterator or adaptor over it, a map, and a field walked in
  place; `break`/`return` right after the change stands. Writes through
  any element handle into the walked list (the loop's element or another
  one) spare the pass: they are not shape changes of it. Conservative where Kotlin
  would run it (an `add` that the loop then walks over).
- **A temporary list holding borrows is not a view of their roots for its
  pass** (`for p in zip(names, tags) { add(tags, …) }` stands, as it ran
  before on both backends): the pass walks the loop's own list.

**Built 2026-11-20 (P6, COMPLETED.md, [platform-proj]; its Rust wrapping, `rs-host-wrap`, and `platform-proj:salvo-root`/`concrete-element` were replaced by WP-I, [rs-host-abi]):**
point 12: the host never resolves a projection; places are opaque to host
code (std's and a user's), R6's capability test and chain rule are retired,
callbacks over a host's `T` are wrapped (Rust: positions as the host's `T`),
`platform-proj:concrete-element` and `platform-proj:salvo-root` refuse what
the host could not answer or read; `sort`/`mut_sort`/`binary_search` over
places run on both backends.

P6's agent's calls (explicit-roots run), to confirm:

- **A projection rooted in a Salvo struct is refused in a host signature,
  read-only too** (`platform-proj:salvo-root`), as Projections.md's target
  text says: `platform fn peek(b: Box) -> Str in b` ran on both
  backends before (a `&str` borrowed from a field on Rust); its run case now
  answers into a `Str`. A root is accepted when its parameter's type is an
  `intrinsic type` or a `platform type` (std's or a user's).
- **A top-level projection parameter is materialized, not refused**:
  `platform fn hp(u: Unit in ?r)` is accepted (a lent value, as a plain
  `u: Unit`); only a projection below the top level of a parameter's type
  (a list's, an array's, a tuple's element, a type argument) is
  `concrete-element`. Fn types inside a parameter are not looked into.
- **A named fn over the plain element fills a callback or an implicit over
  places**, through a new read rule: a place (`ref`) read by a plain
  parameter drops `Mut` with the `proj` (`types::read_of_borrow`). A `Mut`
  *borrow* (an iterator-collected `Mut List<Str> in _`) stays invariant, so
  `kept_borrow_slots.sv`'s `any(big, peek)` is still `no-overload`.
- *(Retired by WP-I, which renders host calls as Salvo calls.)* **Rust refuses what a wrapper cannot express** (`rs-pos-list:host`, with
  the reason; Kotlin runs them): an element beside the list, a callback
  answering, keeping or consuming a `T`, a writing callback beside another
  over the same `T`, one callback writing two elements, one callback over
  two lists of positions, a callback computed by an expression the call
  would have to run ahead of earlier arguments (only a lambda, a named fn
  or a local is wrapped), and a result holding `T` other than as a list of
  them (a host's `final_of(hurt) -> (T in ?root & xs)?` would hand
  back a bare position).
- **A writable place is no key** (`col-key-place:writable`, new; retired by
  WP-K for `T !canbe Mut`, [generic-canbe-mut]): the R6 capability
  test refused places reaching a host's `?hash`/`?eq`; with it gone, a
  named `hash`/`eq`/`cmp` over the plain element resolves at a place type
  too, so a `Set`, a map's key or a `SortedSet` of places would be
  constructible and a write through a place would change a key's hash.
  Refused at the call whose signature names a container keyed by slots over
  the place's type variable (`Set()`, `Mut Map<…>()`, `put`, `to_set`); a
  `Sorted` claim is not a key (a write drops it, [proj-write-claims]), so
  `sort` takes places.

P6 left:

- *(A user's host cannot clone a `T` on Rust: closed. WP-I bound a host's
  `T` `Clone` as a Salvo fn's, and WP-I2 left a `canbe linear` one
  unbounded, as a Salvo fn's; COMPLETED.md.)*
- **`binary_search(s, q)` with `q` a bound `get` handle** is
  `rs-canbe-proj:unsupported` ("takes one of its elements in another
  parameter"): `position_in` reads only an element the `for` binds; Kotlin
  runs it. `for f in s { binary_search(s, f) }` renders.
- **A callback receiving projections** (`(x: T in ?root)`, handed the
  root by the wrapper) is not built: `host_positions` refuses a callback
  taking a `T` other than bare; P4's root bundle.
- **A list of places given to an effect member on Rust** is
  `rs-pos-list:unsupported` ("passed to an effect member"): the member-call
  path does not wrap callbacks (its handler may be host code); the checker
  accepts it and Kotlin runs it.
- **A root typed by an alias of a platform type** (`type Squad =
  List<Unit>`) is `platform-proj:salvo-root`: the check reads the written
  name, not the alias's body.
- **A host answering one of its places on Rust** (`final_of` above) needs
  the answered position resolved at the root after the call (point 12's
  "a chain through opaque elements is fine").

**Built 2026-11-21 (P4, COMPLETED.md, [rs-iter-place] [iter-yield-proj]):**
point 15's Rust part for walks that are not adaptors: a bound `iter(xs)` /
`reversed(xs)` whose places are written walks positions (`for p in
iter(squad) { p.hp = … }`, `next(it)` results), and std's `each_mut` writes
through a walk's elements on both backends (Rust wraps its callback).

P4's agent's calls (explicit-roots run), to confirm:

- **The root bundle was not built; per-slot roots stay, and a written walk
  steps through a copy of its source's positions.** The bundle (point 16)
  is an ABI change across every generic std fn, every adaptor's stored
  callbacks and every `?Next` fill; the piece's budget reached the walks
  that need none of that. The copy is O(n) where the walk is bound; a
  read-only walk keeps its borrow. Positions stay `usize` (no `Pos`).
- **A lambda parameter at a `(x: Mut T)` callback position is a place**
  when its type is a writable projection, it is not lent read-only
  ([proj-generic-lend]), and no argument before it walks a list of borrows
  (`each_mut(iter(picked), …)` over `filter(iter(xs), …)`'s answer stays
  `proj-handle:no-place-write`). The write is counted at the call, which
  lends the walk mutably; a lambda stored and called elsewhere with places
  is not looked into.
- **A walk is positions only where every use is one the emitter renders**
  (`positioned_walks`): given to an adaptor, captured, returned or
  reassigned, it keeps its borrow and a write through it is refused as
  before (`rs-iter-place:unsupported`).
- **`rs-iter-place:call`** (new): a walk of places handed to a generic fn
  whose callback writes the elements, in a shape the wrapper cannot render
  (two callbacks over the elements, a kept one, one answering an element,
  the walk or an element elsewhere, a step other than its own `next`, a
  result holding them).

P4 left:

- *(The root bundle and writes through adaptors' elements on Rust: built,
  P4b, COMPLETED.md 2026-11-21, [rs-root-bundle]; what it left is under "P4b
  left".)*
- The decided **two root slots of one view proven apart** (option (a)):
  not reached; Rust refusal 6 stands. (*Point 17: built by WP-N.*)
- **P6 left's Rust items** were not reached (a user host cloning `T`, a
  host answering one of its places, effect members given places).
- **`each_mut` over a list of lists** (`each_mut(iter(xs), (l) -> add(l,
  0))`, `xs: Mut List<Mut List<Int>>`): the lambda's `add` is typed over an
  unknown element (Kotlin: `Any` given where `MutableList<Int>` is expected,
  kotlinc fails; Rust: "a value of type `?` reached rust code generation").
  Found by P4, not fixed.
- **Two places one walk's `next` answered** are still not apart (P5b
  left); on Rust they are two positions into one root, which the walk's
  rendering would allow once the checker does.

P4b's agent's calls (explicit-roots run), to confirm:

- **Only the iterator world is bundled** ([rs-root-bundle]): a fn stepping
  an iterator over a slotted type parameter, or taking or answering an
  adaptor struct (a struct keeping a step). Every fn with a slot, as point
  16 says, would bundle map and set fns too, whose `?hash`/`?eq` reach the
  host: the host takes no bundle, so each callback would capture it, and
  two captures of one `&mut` bundle are E0524. List-rooted fns keep their
  roots one per slot (`__r{k}_`, [rs-canbe-proj]).
- **No `Select<B>` selectors and no `Pos` newtype**: only the closures a
  caller writes resolve positions, and they know the bundle's layout; no
  generic body reads it, so nothing generic has to pick an entry, and
  position and owned-element `Proj` impls are never asked to coexist.
- **The bundle is `&mut` when a callback writes through a type parameter
  of the fn** (`(x: Mut T)`, or `(d: Mut D)` of a sink: conservative), else
  `&`; a step `(s: Mut It) -> Emitted T | Finished` only reads it.
- **The bundle is the root itself, not a tuple of borrows**: an adaptor
  stores callbacks typed over the bundle, so a tuple `(&'a Vec<P>,)` would
  put `'a` into the adaptor's type and keep the root borrowed for the
  adaptor's whole life, against the loop body's writes; a lifetime-free
  root type is borrowed per step. A call handed two walks of writable places is refused
  (`rs-iter-place:call`; none in the repository; Kotlin runs it).
- **A written walk still steps through a copy of its positions** (O(n),
  P4's rendering): a walk answering positions by value from an index would
  be a second element shape (`usize` beside `&usize` from a list of
  positions) through every wrapper and step; the bundle does not need it.
- **`infer_nested_borrows` and `hoist_borrowed_temps` stay**: they serve
  read-only adaptor walks, which still borrow their source.

P4b left:

- **An adaptor over a walk bound first** (`let it = iter(squad); for p in
  filtering(it, …) { p.hp = 1 }`) is `rs-iter-place:unsupported` (Kotlin
  runs it): `positioned_walks` holds a bound walk as positions only when
  it is stepped or handed to a writing bundled fn, not moved into an
  adaptor. Run data none; emit data
  `iteration/sequences.sv#an_adaptor_over_a_walk_bound_first_is_refused`.
- P4's defect `each_mut(iter(xs), (l) -> add(l, 0))` over `Mut
  List<Mut List<Int>>` was not reached. (*Point 17: built by WP-N.*)
- **A named fn or a local fn value as `each_mut`'s callback over places**
  (`each_mut(iter(squad), heal)` with `heal(p: Mut Player)`) is the
  checker's `implicit` error on both backends ("no `next` fits": the
  callback binds `T = Mut Player`, not the projection); only lambdas reach
  the emitter. The Rust walk call already renders such callbacks without a
  bundle of their own (`walk_cb_args`), untested.

*(Found 2026-11-18 (after the K-batch): both defects closed by P2a,
COMPLETED.md 2026-11-21. A bound handle given to an anchored parameter
renders on Rust, and so does a `for`'s element; a projection local
reassigned from a `for` element is derived.)*

P2a's agent's calls (explicit-roots run), to confirm:

- **The bound-handle defect had already closed**: `let p = get(squad, 0)
  ?: unreachable!(); bump(squad, p)` rendered on Rust at HEAD (narrowed,
  parameter and field-path roots too). What was left was a `for`'s
  element (`for x in squad { bump(squad, x) }`, a spanless
  `proj-anchor:not-into-anchor`) and any `for` over writable elements
  whose body names the list (raw rustc E0502 through `iter_mut()`).
  Built: such a loop goes by position on Rust ([rs-path]); the anchor
  refusal has the argument's span (`ModuleEmitter::error_at`). Rust's
  other refusals stay spanless; only this one was asked for.
- **An alias link to a local whose block has ended is transparent in
  the derivation check** (`check_derived_return_value`): the links a value
  carried when bound are copied beside the link to the local, so after a
  loop `best` still derives from `names`. A *borrow* of a gone local
  (`best = get(tmp, 0) ?: best` with `tmp` declared in a block) still
  fails the check, and an owned local aliased past its block is refused at
  the assignment (`proj-type:named-escapes`). Only the derivation check
  reads links this way.
- **Rootless projection types are refused outside signatures** in a
  struct's fields and obligations, a handler's state fields, a `let`'s
  written type, a call's (and a `?.` call's) written type arguments and a
  struct literal's written type (`proj-type:rootless`, its message naming
  what may be written there); a type test, a type assertion, a `waitfor`
  reply type, a lambda's written parameter types and a field default's
  expression are not looked at. A refused rootless local type is kept as
  written (the old rootless meaning), so a struct literal's
  `Wrap<Str in _> { … }` also reports `proj-infer:struct-type-arg`.
  `proj-root-slot:writable-unrooted` is retired (subsumed).
- **A result's root slot must be bound by a parameter**
  (`proj-root-slot:unbound`, new): `-> Holder(?z)` with no parameter's
  type naming `?z` is refused.
- **std's element structs are rooted** (`Enumerated<T>(l)`,
  `MapEntry<K, V>(m)`), and so are `StrIter(s)` and
  `SortedMapEntriesIter<K, V>(m)`; their `next`s take and answer root
  slots (`p: Mut ListEnumerateIter<T in ?root>(?l)) -> Emitted
  Enumerated<T in ?root>(?l)`). A root slot counts as a root only on a
  struct with no fn slots (`split_roots`): beside fn slots (`Lookup<K,
  V>(?hash, ?eq)`) a binder stays a fn slot, so a view with fn slots
  takes written roots or none.
- **User iterator structs in tests are rooted, so their consumers are
  slotted** (`take<It>(it: Mut It(?i), …)`): a struct with roots does not
  bind a bare type variable ([proj-type-var]). On Rust such consumers
  take the root bundle (`&__R0_`, [rs-root-bundle]); two emit
  expectations changed accordingly.
- *(An `iter fn`'s generated pass struct kept rootless borrows: rooted by
  WP-F's first slice, COMPLETED.md.)*
- **Programs whose meaning changed** (a root written in a local's type is
  a declared lend): `orders` in `run/deductions/a_re_pointed_view_one_rust_variable_per_live_ran.sv`
  and in the Rust emit `deductions/views.sv`: `let a: Mut List<Str in ws> = Mut List()` holds a borrow of `ws` from its declaration, where
  the rootless list was owned until assigned; both still run and emit as
  before. `check/places/projections.sv`'s `views` names `in (xs | d)` (a
  named value lent to it must be among the roots written). Deleted:
  `check/places/root_slots.sv`'s `a_field_naming_no_root_holds_every_root`
  (a rootless field beside rooted ones holding every root: such a field
  no longer exists), replaced by a refusal case. The Rust emit
  `per_position.sv` loop-temporary case roots `saved` at a named list
  (`in start`): no root names a temporary.

P2a left:

- **`for i in indices(squad) { bump(squad, get(squad, i)) }`** (any
  anchored write by index inside a walk of `indices`) is a raw rustc
  E0502; Kotlin runs it. `IndicesIter` borrows the list while the body
  takes `&mut squad`. Needs `indices`/`rev_indices` walked as a range on
  Rust.
- ~~**A projection of a temporary may be assigned to a rooted local**~~:
  refused by the checker since WP-F's slice F2c (`saved = k` is
  `var-no-widen:assign-mismatch`: `k` is in the root `label(i)`,
  [proj-root-temp]; checker data places/call_roots.sv). Left: `let k =
  substr(label(i), 0, 1) ?: ""` still binds a pick of a temporary's
  projection past its statement (the Rust backend hoists the temporary,
  [rs-loop-temp]), as before; point 8 wanted it refused, Q-F1 kept the
  binding forms as they were. `rs-loop-temp:loop-owner` is now reached by
  no test (its one case moved to checker data); the guard stays.

Q1a's agent's calls, to confirm (COMPLETED.md's three Q1a entries):

- **std's element `disjoint` is an intrinsic the checker limits**
  (`Checker::check_elem_disjoint`), not a signature: no type says "a
  writable element projection" (projection-ness lives in fate links), and
  `(a: Mut T in _, b: Mut T in _)` fits no `?disjoint: (T, T) -> Bool`.
  The limit is "both `Mut`, neither a view (a struct with roots)", so two
  owned `Mut` values pass too, where identity is exact; only projections
  were asked for. It applies at an `is Disjoint` test and at a call by
  name (`disjoint(a, b)`).
- **"No fitting `disjoint`" is `proj-disjoint:no-test`**, never the
  ordinary `implicit-resolve:no-fit`: std's identity test is generic, so it
  always fits by type and the checker refuses it afterwards, naming the
  type and the remedy. A refused test still narrows its body as if the
  claim held (one mistake, one diagnostic).
- **A scalar is refused before any `disjoint` is looked up**, so a user
  `fn disjoint(a: Int, b: Int)` does not make `n is Disjoint(m)` legal.
- **`expr-scope:leading-dot` refuses every statement that begins with `.`
  inside a scope**, the block's first included and one on the line of its
  `{` (`if c { .pos }` as a value block, `{ .pos = 0 }`): with a leading
  `.` continuing the line before, the first statement is the only one that
  could begin with a dot, and accepting it there alone would make the rule
  depend on position. Outside every scope nothing changed (`.name` there
  is `expr-scope:dot-outside`, `.Thing` the expected-type shorthand).

Not built:

- **A note on a continuation `.name` inside a scope that fails on the line
  above** (Q1a item 5, "if it is cheap"): `p.tag = n\n.shift(1)` is
  `p.tag = n.shift(1)`, and `let n = 1\n.pos = 2` is the parse error
  "expected expression, found `=`", neither naming the remedy (write the
  subject out). Not cheap: a diagnostic has no notes (`diag::Diagnostic`
  is one span and one message), and the checker cannot tell a
  continuation field read from a same-line one (the parser does not mark
  it). It needs a note list on `Diagnostic` (rendered by the CLI and the
  LSP, and a test-data annotation for it) and a parser mark on
  `Expr::Field` for a newline continuation inside a scope, which the
  field-resolution errors and the parser's own "expected expression"
  after a continuation would consult.

Q1b's agent's calls, to confirm (COMPLETED.md's Q1b entries):

- *(An owned value free in a read-only result, and a place joined into a
  projection copied on Rust: superseded by K4 (C), built in R2. Only a
  literal is free in a read-only result, and a join of a projection and a
  named value keeps both arms.)*
- *(The owner is per site: closed in R3. The held-value owner went with
  `Slot`, and the one per-site owner left, the [rs-loop-temp] temporary,
  is refused in a loop that assigns a projection local declared outside
  it, `rs-loop-temp:loop-owner`: COMPLETED.md's R3 entry.)*

*(May an anonymous union be printed: yes, arm by arm through the
dispatch, decided by the user's D2 and built in R7: COMPLETED.md.)*

*(Q1b's two Rust defects, a pick over a view of a temporary as an argument
and `*saved = e`, were fixed in Q3b-2: COMPLETED.md.)*

Q2 found, not fixed (COMPLETED.md's Q2 entries):

- *(Both fields of a `Split` at one call, `both(s.left, s.right)`, pass
  and run on both backends since R4: COMPLETED.md.)*
- *(Rust: a view parameter anchored by its struct's root, `w:
  Window<T>(d)`, renders since Q3b-3: COMPLETED.md.)*

- *(A pick with a literal default as a read-only result passes since R2;
  a computed default needs the mixed result type: COMPLETED.md.)*
- *(Rust: a `Str` pick stored in a generic `T in _` field is refused
  since Q3b-2, `rs-proj-generic:str-field`; "Q3b-2 left" below.)*

Q1b part 2 left (COMPLETED.md's Q1b part 2 entry):

- *(Rust's `Slot` was built in Q3b-2 and removed in R3: COMPLETED.md.)*
- *(A `Str` field given a projection is `proj-consume:moved` since R2:
  COMPLETED.md.)*

Q3a's agent's calls, to confirm (COMPLETED.md's Q3a entry):

- **A `canbe proj` parameter of the caller passed on to a platform
  function's `canbe proj` one is accepted** at the definition: the
  platform rule refuses places it can see (a concrete `Mut X in c`
  argument), and leaves a type parameter to its own callers, so std's
  `next(ListIter)` and `count` may call the platform `get`/`size`. Q3b-1
  decided the writable instantiation: **refused at the instantiating
  call**, as `platform-proj:writable-held`, naming the chain (agreed
  2026-11-18; *built 2026-11-18, R6*: COMPLETED.md's R6 entry).
- **A member call is host code when any `platform handler` of its effect
  exists** in the program, since the call cannot know which handler serves
  it; *(since P6, 2026-11-20, host code holds places as opaque elements:
  [platform-proj])*.

R1's agent's calls, to confirm (COMPLETED.md's R1 entry):

- **The opt-ins are order-free**: `T canbe proj | linear` is accepted as
  `T canbe linear | proj`; a second `canbe` (`T canbe linear canbe proj`)
  is the parse error `syntax-expected:token` ("expected `|`"), reported
  once.
- **An implicit's mention of a bare kept value parameter's type stays
  lent**: in `total<C, It, T>(c: C, ?iter: (c: C) -> Mut It, ?Next<It,
  T>)`, `It` and `T` are held (they need `canbe proj`) and `C` is not, as
  the iterator `?iter` mints is the body's while `c` is only handed to the
  implicit. Every combinator over `?Iter<C, It, T>` now needs `It canbe
  proj`, since the iterator of even an owned list is a view of it.
- **K5 (a) applies to any `T` with `Mut`**, not only places: `each(squad,
  (p) -> { p.hp = 9 })` with `f: (x: T)` at `T = Mut Player` is refused
  too (it was rustc's E0594 on Rust, and Kotlin wrote the element). It
  applies where `T` is an element the callee hands the callback (inside a
  value parameter's type, or an implicit group's), not to an accumulator
  met only bare (`reduce`'s `init: A`, which a lambda may write). Only
  lambdas are checked; a named fn passed there is fitted by type.

R2's agent's calls, to confirm (2026-11-18; COMPLETED.md's R2 entry):

- **A named value in a join keeps its own arm**: `let d = label(n)` then
  `get(xs, i) ?: d` is `Str in xs | Str`, not the `Str in (xs | d)` the
  owner rule suggested: a join sees its arms' types, and a `Str` that is a
  name and one that was computed are one type there. A literal still folds
  (the join is told which of its tails are literals).
- **A named owned value given to a projection slot is moved in or
  borrowed, as the slot already took a name**: `add(views, d)` moves `d`
  into the list (the call consumes its element, so `d` is gone after it,
  and on Rust the list is a list of `Slot`s); `Holder { elem: d }` and
  `let v: Str in xs = d` take it as a struct field and a local always
  took a name (a field borrows it, a local holds it). A name is an owner
  only outside a result: `return d` from `-> Str in xs` is
  `proj-type:owned-value`, since a local dies with the call. *(R3
  tightened "moved in": the name is lent, a root of the slot; "R3's
  agent's calls" below.)*
- **A named mixed value is an owner too**: `let e = get(xs, 9) ?:
  label(4)` then `add(views, e)` into a `Mut List<Str in xs>` is
  accepted (the name holds its owned arm), while the same pick written in
  place is refused. Returned from `-> Str in xs` it is refused.
- **`proj-type:linear-owned` is kept**, as the more specific error for a
  linear value, which no name rescues; `proj-type:owned-value` is the new
  id for every other owned value with no owner.
- **A mixed type is one whose union has an arm that may hold a projection
  beside a value arm holding none** (`ir::flow::is_mixed`): `Str in xs
  | Int` is mixed too, so its `Int` arm reads after a change to `xs`. An arm
  may hold one when its type spells a `proj`, is a view struct or a type
  variable; and a value is poisoned on its arms only when every link the
  change reaches is a view's (a held borrow, a struct literal's field or a
  lending call's result, poisons it wholly, its tag test included).
- **Rust reuses `rs-proj-position:unsupported`** for a mixed value read
  after a change to its root (its message speaks of positions), rather than
  a new id: R3 lifts both together.
- **A root written in a local's type arguments is a declared lend**: `let
  views: Mut List<Str in xs> = Mut List()` is linked to `xs` from its
  declaration, so a change to `xs` poisons it even while it is empty (it
  was not linked at all, and rustc refused the later read).

R2 left (2026-11-18; COMPLETED.md's R2 entry):

- **Per-arm poisoning through containers and fields.** A `Mut
  List<Str in xs | Str>` after `add(xs, …)` cannot be used whole, so it
  cannot be walked either, and its elements' owned arms cannot be read:
  `let vs: Mut List<Str in xs | Str> = Mut List(); add(vs, label(1));
  add(xs, "c"); for v in vs { if v is Str { println(v) } }` is
  `fate-poison:shared-root` at `vs`. A struct whose mixed field holds a
  projection (`struct Mixed { elem: Str in _ | Str }`, `let m = Mixed {
  elem: get(xs, 0) ?: unreachable!() }`) is poisoned whole: even the tag
  test `m.elem is Str` after `add(xs, "c")` is refused. Needs the flow pass
  to poison a container's element positions per arm (a `for` over the list
  reading the tag of each element), which [fate-position]'s positions do
  not spell.
- *(A loop's value is linked to its roots since R4: COMPLETED.md.)*
- *(A mixed value prints since R7: `println(get(xs, 0) ?: label(1))`
  dispatches over its arms, COMPLETED.md's R7 entry.)*
- *(Rust `Slot` and the hoisted owner: removed in R3, with positions and
  named values as roots of their slots: COMPLETED.md's R3 entry.)*

R3's agent's calls, to confirm (2026-11-18; COMPLETED.md's R3 entry):

- **Positions per spared local, not per type**: the conversion to
  positions happens where a spared local (one the flow pass reads only by
  per-position or per-arm precision, `Decision::spared_locals`) is bound;
  parameters and results keep their borrows, so there is one Rust type per
  Salvo type at every fn boundary. Per type would need the roots beside
  every parameter and a path type per root slot, the "paths everywhere"
  costs in Projection-Rendering.md.
- **A named value stored in a projection slot is a root of it**: lent, not
  moved (`add(views, d)` leaves `d` usable). It must not outlive the
  holder (`proj-type:named-escapes`), and a declared root list must name it
  (`Mut List<Str in (xs | d)>`, else `proj-local:root-mismatch`).

R3 left (2026-11-18; COMPLETED.md's R3 entry):

- **Not held as positions, so the fn is still refused on Rust**
  (`rs-proj-position:unsupported`; Kotlin runs all): a tuple of projection
  locals `(a, b)`, a pick straight out of a call's list (`get(zip(…),
  0)`), map values, a reader's result, and a spared local in a handler
  member or `init`.
- **`List<Str in (xs | ys)>` and cross-root picks stay borrows**: a single
  projection over two roots is never partly usable (a change to either
  root may reach any element), which is the reading taken of the user's
  rule that a value naming several roots is positions.
- *(A list declared `Mut List<Str in _>` is linked to what is stored in
  it since R4, and so is a call's result that holds what it stored
  (`List(p)`, unlinked too): COMPLETED.md.)*

R5's agent's calls, to confirm (2026-11-18; COMPLETED.md's R5 entries):

- **A view's carried path is erased, and any two compare equal**: a view
  struct some fn answers over a field of its root holds a
  `crate::seq::Root` per slot (a variant index and up to 8 positions; a
  path type needing more is refused at emission) rather than a typed path, since the path's type
  depends on the parameter's type, which the struct's declaration does
  not know; its `PartialEq` is always true, so a view's equality stays
  what it views. Making the struct generic over its path type instead
  would put a type parameter on every view-taking signature.
- **A view carrying its path is read off the name it is bound to**: a
  call answering one whose returns agree on no path of fields, given
  straight to another call or put in a list or optional before it is
  bound, is refused (`rs-view:unsupported`) rather than hoisted.

R5 left (2026-11-18; COMPLETED.md's R5 entries):

- **A view carrying its path given straight to a call**: `bump(pick(o,
  false))` (pick's returns over `o.a` / `o.b`) is `rs-view:unsupported`;
  binding it first works. Needs the argument hoisted so its path can be
  read off it (emit data
  `handles/views.sv#a_view_carrying_its_path_given_where_it_is_answered_is_refused`).
- **One root slot whose writable fields have different types** (refusal
  1, `struct Both<T>(d) { deque: Mut Deque<T> in d, items: Mut
  Array<T> in d }`, emit data `a_view_with_writable_fields_of_two_types_is_refused`)
  is still refused: the slot's root is one place seen two ways, so its
  Rust type is not either field's. The carried path does not reach it:
  the struct would need a type parameter per slot for its root (and the
  fields' paths from it as `Path<R, Deque<T>>` / `Path<R, [T]>`), so every
  fn taking the view becomes generic over it. A Rust rendering change,
  but one that reshapes every view signature; not started. Until then
  R4/Q3b-6's agent's call ("a view's root is taken to be its writable
  fields' type") stands.
- **A view of a view over several roots** (`fn first_of(p: Pair<Int,
  Int>) -> Run<Int>(p)` returning `Run { items: p.first }`) is still
  refused: which of `p`'s slots the result looks into is a fact of the
  fn's returns (as `view_ret_steps` is), derivable from the IR; the
  caller would then take that slot's root, and the callee's return check
  that slot's hidden root.
- *(A fn type's result roots by parameter (option (a), decided
  2026-11-18): built by WP-E of the roots-in-types build, COMPLETED.md.
  Rust renders a fn value answering a view over two roots since WP-J's
  J7.)*
- **Decided (user, 2026-11-18): option (a), proven apart. May two root
  slots of one view be given overlapping runs of one root?** `let p = Pair { first: xs[0..3], second: xs[2..4] }`
  then a call writing through both is refused on Rust (refusal 6, emit
  data `a_view_whose_two_roots_are_one_written_is_refused`) and runs on
  Kotlin, which aliases (`11 2 103 4`). Rust can split the root along the
  two runs (`salvo_split_ranges`, the view's positions rebased into the
  parts) only where the runs are apart, so parity needs a rule: (a) the
  checker asks for the two slots of one view over one root to be proven
  apart (`Disjoint`, as two writable handles at one call are), or (b)
  both backends check the runs apart where the view is given to a
  writing call, Kotlin trapping as Rust's split does, or (c) keep the
  Rust refusal. Recommendation: (a), which keeps the check static; it is
  a language rule, so the user's call.

R4's agent's calls, to confirm (2026-11-18; COMPLETED.md's R4 entry):

- **K2 (b) concerns views that can write their root, decided by type**:
  two views of one root at one call are refused when either has a writable
  projection field (however deep); two read-only views share freely. A
  writable view beside a read-only view of the same root is refused too.
- **A writable view takes its root mutably at a call**, whatever its
  parameter's mode, so a projection of the root beside it
  (`f(window(q, 0), get(q.items, 0) ?: unreachable!())`) is
  `proj-independent:shared` (Kotlin printed the callee's write through the
  view in the independent parameter; rustc refused).
- **A view a parameter consumes is not written by the call**: `List(a, b)`
  of two windows of one deque stores them and is accepted, as before.
- **In an anchored body, a write through one view spares the parameters
  anchored with it** (the views themselves, not positions taken through
  them), as anchored handles spare each other; without it the remedy K2
  (b) names could not write both.
- **"The call rule not looking into nested view structs" was read as**
  `struct Holder<T> { w: Window<T> }` (a struct holding a view, no roots
  of its own) not counting as a view: it passed a generic without `canbe
  proj`, and a writable nested view was not counted writable. Both now
  count, through `struct_holds_projection`.
- **`(x: Mut T)` at a `T` with no `Mut` is refused whatever the argument**
  (`proj-generic-lend:not-writable`), Copy scalars included, where `T` is
  an element of a non-fn value parameter and no parameter writes `Mut T`.
- **A stored projection links its list from the list's declaration**, as a
  declared root list does: a change to the root before the first store
  poisons the list too (conservative; there is no flow fact for a link
  made at a call).

R4 left (2026-11-18; COMPLETED.md's R4 entry):

- **`proj-generic-lend:not-writable` stops at a generic caller**: `fn
  g<U canbe proj>(xs: Mut List<U>) { each_mut(xs, (p) -> { … }) }` passes
  (the binding is `U`), and `g(plain)` is not refused. Needs a per-fn
  summary of the type parameters a body hands to a `Mut` callback.
- **The two-views rule looks at a struct's declaration only**: `is_view`
  does not walk type arguments, so two `List<Window<…>>` of one root (or
  a generic struct whose `T` is a view) at one call's non-consuming
  parameters are not refused; Rust's defensive `rs-view:unsupported` or
  rustc stands behind it. Walk `Ty::Named` arguments, unions and tuples as
  `ty_is_or_holds_projection` does, after a meaning sweep.
- **`break q` of a `for` element consumes the iterated list**: `let k =
  for q in qs { if q == "b" { break q } } else { "none" }` then a use of
  `qs` is `flow-use-after-move:consumed` (pre-existing; the `break`'s
  `fate_move` treats the element's root as moved).
- *(R1's named fn at `(x: Mut T)` over places and Rust's
  `rs-canbe-proj:elem-written` are unchanged: "R1 left" below; the first
  is not cheap, since the fit would let `Mut Player` take a place and Rust
  would need an adapter resolving the position at its root.)*

R1 left (2026-11-18; COMPLETED.md's R1 entry):

- *(An element of a `List<T>` at a `T` with no `Mut` handed to `x: Mut
  T` is refused at the call since R4, `proj-generic-lend:not-writable`:
  COMPLETED.md; what it left is "R4 left" above.)*
- **Rust: a read-only `List<T>` whose elements are handed to a writing
  position** is `rs-canbe-proj:elem-written` (Kotlin runs it): the list
  must be walked with `iter_mut()`, and core lends a `List<T>` parameter
  immutably by its type (`param_mode::kept_mode`). The roadmap's own
  example (`fn each<T canbe proj>(xs: List<T>, f: (x: Mut T) -> None)`) is
  this shape; `Mut List<T>` runs on both. Needs core to lend such a
  parameter mutably (a Salvo fact: the body writes its elements), which
  the defect above also wants settled.
- **A named fn passed to `(x: Mut T)` at a place**: `each_mut(hurt,
  bump)` with `fn bump(p: Mut Player)` and `hurt` a list of places is
  "no matching overload" (`Mut Player` does not fit `Mut Player in _` as a
  fn value's parameter); a lambda checks.
- *(`check_proj_instantiation`'s "no callback over `T`" test now looks
  into fn types and slots: R6, COMPLETED.md's R6 entry.)*

*(R6's agent's calls and "R6 left" are retired with R6's capability test
and chain rule: P6, 2026-11-20, COMPLETED.md; what stands of them is in
"P6's agent's calls" and "P6 left" above.)*

R7's agent's calls, to confirm (2026-11-18; COMPLETED.md's R7 entry):

- **A fn value written by name is not dispatched**: `apply(u, show)` at
  `(x: A | B) -> Str` with only `show(A)` and `show(B)` stays the fn
  value's refusal. D2 named implicits ("automatically selected lambdas");
  a name written by the user is found by its type ([fn-value]). The
  dispatch is one helper (`arm_dispatch_fill`) a fn value could call.
- **An arm whose fill is ambiguous reports that ambiguity**
  (`fn-overload-ambiguous:implicit`), not `call-union-arms:unresolved`:
  "no `to_str` takes `A`" would be wrong there.
- **A binder position is not dispatched** (`?hash` of a keyed container):
  its fill is an identity the container's type carries [cmp-carry], which
  a dispatching lambda is not.
- **An arm whose `to_str` is found but whose own implicits cannot be
  filled reports that chain** (`implicit-recursive:incomplete`), as an
  ambiguous arm reports its ambiguity.
- **The [implicit-fit] probe counts a union position as fillable when one
  value arm is**, mirroring a call's "viable try": a candidate whose other
  arms have no fill then reports `call-union-arms:unresolved` at the
  call, rather than dropping out as `implicit-fit:no-fill`.
- **Only a position with exactly one parameter over a union of two or
  more value arms is dispatched**, and not one whose fn type performs an
  effect variable's row (`?Next<It, T, [E]>`-like): the dispatching lambda
  is not adapted to pass a pack on, so such a position keeps its refusal
  rather than risk wrong code.

R7 left (2026-11-18; COMPLETED.md's R7 entry):

- **A fn value whose union parameter is ordered differently is passed
  without an adapter** (pre-existing): with `type Shape = Int | Str` and
  `fn to_str(s: Shape)`, `println(c)` for `c: "a" | Int` (runtime `Str |
  Int`) fills `?to_str` with `to_str@main` taking `Int | Str`, and kotlinc
  refuses `::toStr` for the position (`inapplicable candidate(s): fun
  toStr(s: Union2<Int, String>)`). An interpolation of the same value is
  rewrapped since R7 (`Key::INTERP_TEXT`'s conversion); a fn value needs a
  lambda that rewraps its argument.

Q3b-1's agent's calls, to confirm (COMPLETED.md's Q3b-1 entry):

- **A nested `T in c` is a position only over a `canbe proj` `T`**
  held by `c` as its element (`filter`'s `Mut List<T in list>`), in the
  result and in a body local's annotation; over a parameter without the
  opt-in it stays a borrow (`zip<T, U>`), since such a body cannot hold
  places. In a `canbe proj` body a `for` over `c` binds positions over
  `T`, and a position over a bare `T` and a borrow of it are one type until
  a call instantiates `T`.
- *(std's container primitives may hold places: generalized by the user's
  D1 (a), 2026-11-18, to every platform function whose host body gets no
  capability over the held `T`; built in R6, COMPLETED.md's R6 entry.)*
- **A projection local stored into a projection slot is held, not moved**
  (`add(out, x)` with `x` a `for` element or a pick, into a `Mut
  List<T in xs>`); before, only a non-identifier expression could be.
- **Rust: one reflexive impl** `impl<E> Proj<(), E> for E` serves owned
  values and borrows (a borrow's element is the `&X` itself), with no
  separate `Proj<(), X> for &X`: two impls would make `E` ambiguous at a
  call whose turbofish leaves it `_`. Q3b-2's `Slot` reads through this
  impl too (its element the `Slot`, which derefs to the value).
- **Rust: a list of `Mut` elements given to a rooted fn whose result holds
  its places is passed as its own positions** (`&(0..squad.len()).collect::<Vec<usize>>()`
  with the list as root), so `filter` has one shape; the index list costs
  one allocation of the list's length.
- **Rust: a list-of-places parameter's hidden root is always `&mut`**, and
  the parameter itself renders `&mut Vec<usize>` when the body writes
  through its elements (its inferred contract).

Q3b-1 left (not built):

- *(Built 2026-11-18, R1: a lambda in an `x: Mut T` slot at a position or
  at `T = Mut X` checks and runs on both backends over a `Mut List<T>`;
  a writing lambda at an `(x: T)` callback is the checker's
  `proj-generic-lend:writing-callback`. COMPLETED.md; "R1 left" above.)*
- *(Built, Q3b-4: `enumerate(hurt)` as a `for`'s subject and
  `contains(hurt, p)` over a list of positions, COMPLETED.md.)* Positions
  held inside any other rooted fn's result stay refused
  (`rs-canbe-proj:unsupported`).
- **The call rule does not look into a struct's fields' structs**: a
  struct holding a view struct (not a `proj` field itself) is not counted
  (`ast_holds_projection` reads the fields' written types only).

Q3b-2's agent's calls, to confirm (COMPLETED.md's Q3b-2 entry):

- *(The `Holds` bound and a string literal as `Slot::Borrowed`:
  superseded in R3, which removed `Slot`: COMPLETED.md's R3 entry.)*
- **The two rustc-refused programs not fixed are refused** (the task
  allowed either): a `Str` pick in a generic `T in _` field at `T = Str`
  (`rs-proj-generic:str-field`) and a writing lambda at a bare-`T` callback
  over places (`rs-canbe-proj:unsupported`). Both run on Kotlin.
- *(The result of a fn answering a `Slot`: superseded in R3, which
  removed `Slot`.)*

Q3b-2 left (not built on Rust; Kotlin runs all):

- *(A union's or an optional's projection arm of a struct's field: built,
  Q3b-5, COMPLETED.md. A list of union projections: §0ce "Q3b-5 left".)*
- *(Lists of `Slot`s, results answering one, and an owned value inside a
  returned join (`rs-proj-slot:unsupported`, `rs-proj-owner:unsupported`):
  superseded in R3, which removed `Slot` and the hidden owner; since R2 an
  owned value enters a projection slot only through an owner or a mixed
  type: COMPLETED.md's R3 entry.)*
- **A `Str` pick in a generic `T in _` field at `T = Str`**
  (`rs-proj-generic:str-field`): the field is `&String`, the pick `&str`.
  Rendering it needs the pick to keep the `&String` it reads from the list,
  or the field generic over a `?Sized` element.


Q3b-5 left (not built on Rust; Kotlin runs all). Built in Q3b-5
(COMPLETED.md): a union's or an optional's projection arm of a struct's
field given an owned value (`Slot` inside the union), and the two
rustc-refused programs Q3b-4 found (an index that reads its container,
hoisted; a scalar in a generic `T in _` field, a `Slot` owning it; `Slot`
removed in R3). In the
order they should be built:

- *(Views over several root slots, roots of two types, and a view over a
  field of its root: built, Q3b-6, COMPLETED.md.)* What Q3b-6 left on Rust
  (`rs-view:unsupported`; Kotlin runs all):
  - **One root slot whose writable fields have different types**
    (`struct Both<T>(d) { deque: Mut Deque<T> in d, items: Mut
    Array<T> in d }`): one root seen two ways. Rendering it needs the root
    generic over its type (`Proj<R, Deque<T>>`), each field's path then
    from that root, which the struct's declaration does not know.
  - **A fn value answering a view over several roots**, and **a view of a
    view over several roots** (which one the result looks into).
  - **Two root slots of one view given one root and written** (`Pair {
    first: xs[0..2], second: xs[2..4] }`): `&mut` twice. Needs the root
    split along the two slots' runs (`salvo_split_ranges` on the root, each
    part passed as its slot's root, refused where the result borrows the
    view), with Kotlin checking the runs apart as it does two slices; the
    split was planned for two views at one call, which K2 (b) made the
    checker's instead (R4).
- *(Two views of one root written at one call, `swap_runs(a, b)`:
  superseded by K2 (b), built in R4. Such a call is the checker's
  `proj-independent:two-views` unless both parameters are anchored in the
  root, and anchored views take the root once on Rust, so neither the run
  split nor moving `compute_view_writes` into core is needed for it.
  COMPLETED.md's R4 entry.)*
- *(An owned union stored whole into a union projection field, and a list
  of union or optional projections given an owned value
  (`rs-proj-slot:unsupported`, both planned over `Slot`): superseded. Since
  R2 an owned value enters such a slot only through an owner or a mixed
  type; R3 removed `Slot`, and a named value lent into a list of union
  projections, `add(vs, d)` into `Mut List<Str in (xs | d) | Int>`, runs
  on both backends: COMPLETED.md's R3 entry.)*

Q5's agent's calls, to confirm (COMPLETED.md's Q5 entry):

- **A view's own fields stand after a change to its root**: a
  `Window<T>(d)`'s `len` is the window's, and only `deque` (the field
  projecting `d`) is poisoned by a change to `d`; a use of the whole window
  is poisoned as before. Read off "each field answers to its own root" for
  a field that answers to none.
- **Rust refuses a fn whose read stands only by per-position poisoning**
  (`rs-proj-position:unsupported`), the whole fn, rather than rendering it:
  a value holding several roots has one lifetime there, so rustc refuses
  every such read (E0502). Kotlin runs them. Run data for the zip and
  `Pair` reads is Kotlin-only for that reason.
- **A view call answers an element when its signature says so**: a
  derived return of the element type of a `List`/`Deque`/`Array` parameter
  (`get(list: List<T>, i) -> (T in list)?`) is that list's element, so
  `get(pairs, 0)` holds `ys` at `.1`; any other derived return holds what
  its argument holds, whole.
- **The event named is the latest**, at a position as for a whole
  poisoning.

Q5 left (not built):

- **Rust: a lifetime per root** for values holding several (`zip<'a, 'b>`
  answering `Vec<(&'a T, &'b U)>`, `Pair<'a, 'b, T, U>`), so a value read
  out of the untouched position before the change compiles; a read of the
  value itself after the change stays refused (rustc keeps every region of
  a live value's type live).
- **Positions inside a user struct's type argument or a map** are the whole
  value (`Box<T in xs>`, `Map<K, V in ys>`): no field or entry step is
  recorded for them.

Q3b-6's agent's calls, to confirm (COMPLETED.md's Q3b-6 entry):

- **Every root slot of a view is a root of its own on Rust**, also where
  two slots share a type (Q3b-5 rendered such a struct with one root and
  required its views to look into one root): `Pair<T, U>(a, b)` takes
  `__vr0_` and `__vr0_1_`. Two slots given one root and written are
  refused, as two views of one root at one call are.
- **A fn answering a view over a field of its root says so by its
  returns**: the field path below the parameter its result names that
  every return takes (fields alone; a literal or a call answering such a
  view), read off the IR before emission and checked at each return. A
  path that differs between returns, or is not fields alone, is refused
  rather than carried in the view.
- **A written view parameter lends every slot `&mut`**: the "written
  through" fixpoint (`compute_view_writes`) stays per parameter, not per
  slot (over-approximate: a slot only read is lent `&mut`).
- **A view over a field given to an anchored view parameter is refused**
  (`rs-view:unsupported`), since the callee resolves it at the anchor
  whole; so is one whose roots the emitter does not know there (found in
  review: it might be over a field). The checker already refuses the
  shapes probed (`ws[0]`, a `for` element over a list literal). Found in Q3b-6: a view literal over `o.inner` given to one was
  already rendered resolving at `o` (rustc's E0609 on `o.items`, or the
  wrong place where `o` has a field of that name), and fns answering
  views over a field would have made it common.

Q3b-4's agent's calls, to confirm (COMPLETED.md's Q3b-4 entry):

- **A fn value's view roots are always `&mut`**: a fn type cannot say
  whether a value written for it writes through the view, so its root is
  lent `&mut`, and a view handed to a fn value's call counts as written
  (over-approximate: a root counted as written is only lent `&mut` where
  `&` would do; a view's root is always a `Mut` value).
- **A fn type answering a view resolves it at one parameter**: the one
  its contract lends, else its one borrowed parameter; a fn type that
  names neither is refused (`rs-view:unsupported`).
- **A lambda reaching a root its call lends alongside is refused**
  (`apply(w, (v) -> { fill(v, 7); show(q) })` with `w` a view of `q`):
  the closure would capture `q` while the call lends it `&mut`. Routing
  the lambda's reads through the root parameter it is given would render
  it; refused for now (`rs-view:unsupported`).
- **An `enumerate` pair over positions is only read through its fields**
  (`e.index`, `e.elem…`); one used whole (`let f = e`, passed on) is
  refused (`rs-canbe-proj:unsupported`), since it would carry the
  position where the element is meant.

Q3b-3's agent's calls, to confirm (COMPLETED.md's Q3b-3 entry):

- **A view parameter is read (`&V`) even when lent mutably**, unless its
  type is `Mut`: writing through a view changes its root, which comes
  alongside `&mut`, never its positions. Callers pass `&w` (golden
  `bump(&w, &mut q)`).
- **A view's root is `&mut` by a whole-program fixpoint**
  (`compute_view_writes`) rather than by the parameter's mode: a view
  whose type arguments carry no `Mut` (`Run<Int>`) is lent read-only by
  [fn-param-mode], yet written through its writable field; before Q3b-3
  such a fn was rustc's E0596. Recorded as a backend fact; core's
  parameter modes are unchanged.

### 0cd — What P5 left (2026-11-17, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

**The user's answers of 2026-11-17** (to build in the next batch; the
items below that they settle say so):

- **§0ca's DECISION: option (a) agreed**: built by Q1b (COMPLETED.md
  2026-11-17), with defect 9b.
- **One `filter`** (option (2)): a nested `T in c` over a type
  parameter is a position, as Q2 already makes a top-level one, so the
  generic `filter` answers positions at `T = Mut X` and the second overload
  goes. Built after item 7 (lists of positions passed to fns).
- **Local aliases may come back later as their own feature** (user,
  2026-11-17), not as a kind of projection: recorded under "Recorded, not
  scheduled".
- **The §0cd leftovers**: the agent's proposals of 2026-11-17 are agreed
  ("most"; exceptions to be named). *(Per-position poisoning, per field for
  struct roots too, came after them: built in Q5, COMPLETED.md.)*

P5 (writable views) was built in parts. P5a (a
list of positions used only where Rust renders it) is built
([rs-pos-list]; COMPLETED.md's entry of that day). Left from P5a:

- *(A list of positions passed to a fn, Q3b-1, and `enumerate(hurt)`,
  Q3b-4: built, COMPLETED.md.)*

P5b (root slots on structs, rooted `proj` type arguments on user structs)
is built ([proj-root-slot], [proj-type-arg], [proj-field], [proj-infer]).
Agent's calls, to confirm:

- **Roots come first in a struct's parentheses**, before its fn slots,
  and a use names them first, all or none: `Lookup<K, V>(m, ?hash)`. A
  struct's `n` roots are its use's leading bare names
  (`Check::split_roots`), so a use that leaves the roots off and writes a
  bare fn identity for a slot (`Lookup<K, V>(my_hash)`) would read it as a
  root: such a struct's slots are filled with `?binder`s or by name.
- **A result's roots become its written lends in the parser**
  (`parser::struct_root_names`): every bare name in a result type's
  value-argument blocks that names a parameter. A fn identity never names a
  parameter (an identity is a declaration), so this cannot mistake a slot
  for a root. Fn types do the same since Q2 (their own named parameters).
- **The type does not carry its roots**: the lends and fate links do, as
  for nested roots. A `let`'s written roots are checked as a set against
  the value's fate roots (`proj-root-slot:mismatch`), not field by field.
- *(A written root on a parameter's struct is an anchor since Q2:
  COMPLETED.md.)*

Left from P5b:

- **DECISION: Projections.md's `struct HashMap<K, V>(?hash, ?eq)`.** A
  struct's fn slot is declared with its type (`?hash: (K) -> Long`); the
  short `?hash` form is not the root-slot parser change (a root has no
  type, a slot needs one) and does not parse. Options: (a) give the page's
  example the full form (agent recommends: no new rule); (b) let a
  declaration's `?name` take its type from the fn of that name the
  declaration sees, as an unwritten slot is resolved by name
  [type-slot-resolve]. The use form `Lookup<K, V>(m, ?hash)` parses and
  works. Since the docs consolidation (2026-11-17) the page writes the
  full form, which is valid under either option; (b) would only add the
  short one.

P5c-1 (writable views, checker side) is built ([proj-root-slot],
[rs-view]): a writable projection field names a declared root
(a rootless field is `proj-type:rootless` since P2a); a fn answering `-> Window<T>(d)`
lends `d` (`check::locates_in`); the fate rules already make the view lend
its root, be poisoned by its root's shape changes, poison the root's other
projections (other views included) on a write through one of its
elements, and refuse a view of a local returned or a view moved in as a
key. Both backends run Projections.md's `Window` (run data
`handles/root_slots.sv`); on Rust since P5c-2b, as positions with the root
alongside ([rs-view]). Agent's calls, to confirm:

- **A view's limits are the borrow rules' ids**, not ids of their own:
  returning a view of a local is `proj-infer:local-borrow`, a view as a map
  key `fate-derived-readonly:shares-fate` (a view cannot be moved). Sent
  to an actor (probed in Q3a): see [proj-send].
- **Projections.md's `Window` example was wrong in two places**, fixed:
  `get` answered `Mut T in w` over a deque whose elements are `T` (the
  `Mut` comes from the element, so it is `T in w`), and `get(back, 0) =
  7` assigned a whole `Int` element through a projection (no writable
  scalar projection exists; the page now writes `p.hp = 7` on a
  `Deque<Mut Player>`).

P5c-2a (the checker half of what P5 had left) is built ([fate-elem-distinct],
[qual-depend-field], [var-let-destructure], [proj-field], [qual-whynot];
COMPLETED.md's entry of that day): `Disjoint` between views spares the
positions each answers (`FateLink::view`); Projections.md's `Split` and
`split_at` check as written (a `Disjoint` about a `Mut … in _` sibling is
allowed, the literal binds the stored local's own identity, a literal
missing the proof is `qual-depend-field:unproven-claim`, `assert!`'s
default message says "the value" for a subject whose `to_str` cannot be
filled); `let { left, right } = split_at(xs, at)` binds positions with the
claim between them; a generic literal holding a projection (`Box { item:
get(xs, 0) … }`) is linked to its root. Agent's calls, to confirm:

- *(A position carries the whole chain of views since Q2, so a claim
  about a sub-window is seen: COMPLETED.md.)*
- **A view changed in place loses its `Disjoint` claims**
  (`strip_view_disjoint`), since what it looks at may have moved.
- **Only a `Disjoint` of the sibling itself exempts a `Mut … in _` sibling**
  from `qual-depend-field:mutable-sibling`; a claim about its contents
  (`at: Idx(items) Int` over `items: Mut List<T> in a`) is still
  refused, since a writable list can change size through the projection.
- **`qual-depend-field:unproven-claim` replaces the generic mismatch for
  every sibling claim a literal's value fits but for**, the existing
  `Cursor { str: s, pos: i }` cases included (three check-data
  annotations changed).
- **The default message interpolates the subject when it can**, and says
  "the value" when its `to_str` cannot be filled, rather than never
  interpolating an `is` test's operands: the rule [qual-whynot] already
  had ("the value" when there is no text form), now kept when the text
  form only fits by name.
- **A destructured writable field's borrow of the root is the root's data**
  (no longer held), so a write through it is a write to the root; a
  `Disjoint` claim about a sibling the pattern does not bind keeps its
  old rooting (the source's field), which no `is` test relates.

Left from P5c-2a:

- *(A field read of a writable projection field is a place since Q2:
  COMPLETED.md; what is left of it is in §0ce.)*

What P5 has left (P5c-2b), in the order it should be built (items 1–3
were P5c-2a's):

4. *(Built, P5c-2b: `Split` and `split_at` in `std.core.array`, the merge
   sort run data over them, COMPLETED.md.)*
5. *(Built, P5c-2b: the Rust rendering of views, [rs-view]; a view of a
   view and views held in a struct, a list or an optional built in Q3b-3,
   COMPLETED.md.)* What it still refuses (`rs-view:unsupported`) is in
   §0ce's "Q3b-5 left". Agent's call, to confirm (still standing after
   Q3b-6, now per root slot): **a view's root is taken to be its writable
   fields' type**, so the path from the root is empty or one array run,
   decided by the field type alone. Q3b-6 kept it rather than rendering
   the root generic: a view over a field of its root (`Window { deque:
   d.inner }`) is rooted at the field, `d.inner`, which the caller passes
   (resolving the path at the root), and several slots are one root each.
   What it still refuses is one slot whose fields have two types.
6. *(Built, P5c-2b: the overlap trap on Kotlin, `salvoApart`,
   COMPLETED.md.)*
7. *(`get(hurt, i)` built, P5c-2b; passing a list of positions to a fn
   built, Q3b-1, [rs-canbe-proj]; `enumerate(hurt)` built, Q3b-4.)*

### 0cc — What P4b left (2026-11-17, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

P4b-1 (roots on nested positions, `holds` retired) is built ([proj-infer],
[proj-anywhere], [proj-type-arg]; COMPLETED.md's entry of that day,
piece P4b). Agent's calls, to confirm:

- **The retired `holds` clause is a plain parse error**, not a dedicated
  "`holds` is gone" message (since WP-IN, `proj(…)` in a type does not
  parse at all).
- **A root naming no parameter is dropped from the synthesized lends** in
  the parser and reported once by the checker (`proj-infer:not-a-param`).

P4b-2 (lists of writable projections, the sibling rule, picks as places)
is built ([proj-type-arg], [place], [rs-pos-list]). Agent's calls, to
confirm:

- *(The second `filter` overload is gone: Q3b-1 made the one `filter`,
  §0ce. A nested `T in xs` over a `canbe proj` `T` is a position since.)*
- **The sibling rule spares the value the acting handle is an element of**,
  for every root that value holds projections into.
- **A pick target is bound in a block by the expansion** (`{ let
  __place… = pick; __place….hp = 5 }`), not given a place form of its own.

Left (P4b-2):

- *(Per-position poisoning for nested roots: built in Q5, COMPLETED.md.)*
- **The Rust backend renders a list of positions bound from a call
  answering one** (walked, measured, read by `get`, passed on since Q3b-1).
  Built in Salvo outside a `canbe proj` body (`let out: Mut List<Mut X in xs> = Mut List(); add(out, x)`) or bound otherwise it is refused
  (`rs-pos-list:unsupported`). Kotlin runs them all.
- **A `type?` annotation cannot state a list of positions** (as §0ca says
  of a slice): the check data tests writability by a write.
- **A list of writable projections into a struct root or a map** has no
  producer yet; the Rust rendering assumes a list root (`usize`).

Found, not fixed:

- **`add(out, (x, y))` moves `x` and `y`** into a `Mut List<(T in _, proj
  U)>` (`fate-derived-readonly:shares-fate`, `proj-consume:moved`): a
  generic parameter's expected type does not reach the tuple literal, so its
  elements are stores. `let pair: (T in _, U in _) = (x, y); add(out, pair)`
  works (the annotated literal borrows its projection elements). The same
  call with a bare projection (`add(out, x)`) is fine.
- **A position stored into a list of borrows is refused**: `add(out,
  (get(xs, i), y))` in a generic `zip` reports `proj-consume:moved` for the
  `get` (a generic `get` answers a position, which cannot be given away),
  though a read-only store of it is a borrow. The loop element `x` works.

### 0cb — What P4a left (2026-11-17, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

P4a (user-written locators) is built ([place], [col-locate], [rs-path],
[rs-loc], [rs-elem-mut]; COMPLETED.md's entry of that day,
piece P4a). Agent's calls, to confirm:

- **A name bound to an array element is a position on Rust only when it is
  written through or lent `Mut`**; read only, it stays a copy of the
  element (as before), which the checker's poisoning keeps unobservable.
  Rebound or captured by a lambda as well, it is refused
  (`rs-path:element-rebound`) rather than rendered as a copy.
- ~~A search loop over a container of the program's own is recognized by
  its `iter`'s body~~: replaced by WP-M2 (a locator's `for` goes through
  the walk's own steps, the positions recovered from what they hand out).
- **A kept parameter of any type instantiated at a `Mut` type argument is
  lent mutably** (`param_mode::type_has_elem_mut`; it was `List` and arrays
  only): `fn heal_first(list: ArrayList<Mut Player>)` writing through its
  `get` was rustc's E0596. A `Map<K, Mut V>` or `Set<Mut T>` parameter is
  lent `&mut` too now; no run-data program's generated code changed.
- **An index answered by a locator is checked at the locator's line**, so
  an `ArrayList` whose `len` exceeds its array traps with Salvo's message
  there, not at a later use.

Found, not fixed:

- **`iter(list.items[0..list.len])` in a fn answering the iterator is a
  rustc error** (E0596 and E0515: the slice argument is materialized `&mut`
  and hoisted into a local the iterator borrows). Kotlin runs it. The run
  data's `ArrayList` iterates `iter(list.items)` (its `len` equals the
  array's size). A locator's `for` over such a container already finds
  the position (WP-M2: the walk hands out a place in `list.items`, whose
  index is absolute) once the `iter` itself compiles.
- ~~A pick is not a place~~: fixed by P4b-2 (§0cc).
- **Writing through a loop element of a kept `Array<Mut P>` parameter is
  refused** (`for e in a { e.hp = … }`: "it was bound from `a` and shares
  its fate"), though Projections.md says the `Mut` comes from the element.
  Probably the same for `List<Mut P>`; not probed further.
- **`let w = k.inner` under an element name is a consuming read in the IR**
  (`!read k.inner`) with no move reported, while `let w = p.inner` of a
  plain local moves (later reads of `p.inner` are refused). Rust now renders
  the first as a path; which of the two the language means is open.


### 0ca — What P2b left (2026-11-16/17, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

P2b-1 (array slices) is built ([col-slice], [type-array], [place],
[proj-disjoint], [rs-path], [kt-array]; COMPLETED.md's entry of that day,
piece P2b-1), and P2b-2 (string slices, 2026-11-17: [str-slice],
[rs-str-borrow], [kt-str-slice]); P2b-2's own calls and leftovers are the
last block of this entry.

Agent's calls, to confirm:

- **The range step lowers to a std locator**, `std.core.array`'s public
  `range_step(arr, a, b)`, in the expansion (`desugar::LowerSugar`); the
  checker reports a range step on a non-array as `col-index-resolve`. A
  user may call `range_step` by name. The alternative is an IR node of its
  own, which every phase and both emitters would have had to learn; as a
  locator call it is "another locator's result", so a user locator's
  `return list.items[from..to]` needs nothing more (P4a built the index
  step on a field, §0cb).
- **`a > b` traps**, with the subscript's message, as Rust's slicing does.
- **`array_of` and `array_by` answer `Mut Array<T>`**: a new array is the
  caller's own, and there is no other way to get a `Mut` one (no
  `Mut array_of(…)` form; `let a: Mut Array<Int> = array_of(…)` is refused,
  as for every non-`Mut` value). Nested, `array_of(array_of(1))` is an
  `Array<Mut Array<Int>>`, so an annotation `Array<Array<Int>>` no longer
  fits (one check-data case changed). The alternative is a `Mut` variant of
  the constructors.
- **`arr[i] = v` needs a `Mut Array`** (`type-array:immutable-write`):
  before, every array could be written, and a write through a kept
  `Array<T>` parameter was rustc's E0596. Four test sites declared the
  array `Mut` (or relied on `array_of`'s `Mut` result).
- **A locator lends a `Mut` parameter rather than mutating it**
  (`check::locates_in`): taking `slice(xs, 0, 2)` of a `Mut List` is no
  write to `xs`; writes through the slice are.
- **Kotlin arrays are `MutableList<T>`** ([kt-array]), slices
  `salvo.SalvoSlice` (the backing list with a start and an end), not
  `subList`: `subList` hides its offset, which `Disjoint` needs. Host
  functions that took `Array<T>` take `List<T>`.
- **Rust borrows every array as `&[T]` / `&mut [T]`**, so a whole `Vec` and
  a run of one pass alike; an owned copy is `.to_vec()`.
- **The trap location of `slice(arr, …)` on an array is std's** (it is
  Salvo over the range step), while `arr[a..b]` and `slice(list, …)` name
  the user's line.

Not built, and why:

- **`split_at` and `Split<T>(a)`** (Projections.md "Two slices at once"):
  moved to §0cd (items 2–5). Today the halves are two range steps and a
  proof, `assert!(right is Disjoint(left))`, which establishes the claim
  for the rest of the block (check data `collections/slices.sv`, run data
  `collections/slices.sv`'s merge sort).
- **`binary_search` over a `Sorted Array<T>`**: the in-place `sort` answers
  `None` and establishes no `Sorted` claim (a deduction `=> array: +Sorted`
  on an in-place sort is the open question), so nothing could call it.

Found, not fixed:

- **A slice passed to a generic `T` parameter is a rustc type mismatch.**
  `fn show<T>(x: T) …; show(slice(xs))`: `T` is `Vec<i32>`, the argument
  `&[i32]`. Kotlin runs it. A borrowed array parameter is now `&[T]` too,
  so `fn f(a: Array<Int>) { show(a) }` meets the same. `b is Disjoint(a)`
  over slices is special-cased (`salvo_disjoint`); the general fix is open
  (copying would make identity tests wrong).
- **Binding a local to an array element and writing through it** was lost
  on Rust: fixed by P4a (§0cb, COMPLETED.md 2026-11-17).
- **`Disjoint` over arrays of a zero-sized element type diverges**: Rust
  compares addresses, which a zero-sized element does not have, so two
  overlapping non-empty runs of an `Array<Empty>` (an empty struct) are
  "disjoint" on Rust and not on Kotlin.
- **A `type?` annotation cannot state a writable position**: `//~
  type[Mut Array<Int> in xs]` is "held by no annotation" for a slice of
  a `Mut List` (the position's internal qualifier is not the written
  `proj`). The check data tests writability by a write instead.
- **A user's generic `disjoint` over arrays tests identity**: `fn
  g<T>(a: T, b: T) -> Bool { return disjoint(a, b) }` resolves std's
  identity overload inside `g`, so two overlapping slices are "disjoint"
  (two `SalvoSlice`s are different objects). Part of §0by's DECISION on what
  may replace the element test.
P2b-2's agent's calls, to confirm:

- **Every read-only borrow of a string is `&str` on Rust, not only a
  written `Str in _`**: kept `Str` parameters too, and a fn type's lent
  `Str` parameter, so a slice passes wherever a string is read
  ([rs-str-borrow]). Keeping kept parameters `&String` would have made
  every slice passed to `size`, `to_upper` or a user fn a copy. The host's
  string functions, the effect traits' members and the filesystem host
  take `&str`; a user's platform file taking `&String` must take `&str`
  (four test hosts were rewritten).
- **A `&str` at a generic `&T` slot instantiated `T = Str` is copied**,
  `&(a).to_string()`: a generic body takes `&T` with `T: Sized`, and Rust
  has no `&String` of a slice. It costs an allocation per such argument
  (`bigger<T>(a, b)` over two kept `Str` parameters, a `Map<Str, V>`
  lookup with a kept key, an `Idx(str)` test on a kept string). The
  alternative is retagging the call at `T = Str in _` (`&&str` slots,
  results copied once where Salvo's type is owned), which the
  [rs-proj-arm] machinery does for `?Next` already: worth building if the
  copies show up. The other direction is free: a callee's `&String` result
  is re-borrowed `&str` (`String::as_str`, arm by arm, and a
  `.into_iter().map(String::as_str).collect()` for a `Vec`, which
  reallocates the vector of references).
- **Kotlin's slice is `substring`** ([kt-str-slice]): it copies on the
  JVM, which cannot be observed for an immutable `String`; there is no
  view type in the runtime.
- **Only `substr` became a slice.** `trim`, `trim_start`, `trim_end`,
  `trim_prefix`, `trim_suffix` (each one host call that could answer
  `&str` on Rust) and `split_once` / `split_last` (a tuple of two slices,
  `(Str in str, Str in str)?`) are candidates; each would need its
  callers swept the same way. `split`'s and `lines`' elements stay owned
  ([str-mut-results]).
- **The total `substr` cannot be made to trap from a checked program**:
  its `SpanOf` claim is poisoned by any change to the string, so the trap
  behind its `?: unreachable!()` is unreachable; the run data tests the
  optional form's `None` instead.

P2b-2's open items:

- **A slice passed for a generic container's element is refused**:
  `contains(seen, word)` over a `Mut Set<Str>` with `word` a slice reports
  "`seen` holds a borrowed value … where `contains` expects an owned one"
  (`T` is inferred `Str in _` from the element); `contains(seen,
  copy(word))` works. The same as P2b-1's slices at a generic `T`.
- **Astral-plane text**: `substr` counts UTF-16 units on Kotlin and code
  points on Rust, as `size` and `char_at` already do ([kt-mut-str]'s
  note); the run data uses BMP text only.

### 0bz — What P3 left (2026-11-16, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

Built 2026-11-16 ([proj-handle], [col-locate], [proj-root], [proj-consume],
[proj-local], [proj-readonly]; COMPLETED.md's entry of that day,
piece P3). The agent's calls, to confirm:

- **`fns Ref` is `fns Get<C, L, T> { fn get(c: C, l: L) -> (T in c)? }`**
  (named `Locator` by P3; renamed `Get` by the user, 2026-11-17).
  The member is `get` (Q11), the group is named for what it supplies, and
  `T` is the element type as written, so an algorithm that writes asks for
  `?Get<C, L, Mut Counter>` where it wrote `?Ref<C, L, Counter>`.
- **Positions are marked by a syntactic pass** (`salvo_syntax::positions`,
  run by `expand` after the desugarings), which renames a position's `proj`
  to the internal `ref` (it filled in unwritten roots until WP-F). Its
  diagnostic (`proj-root:several`) is an expansion diagnostic, so it stops
  the checking of its program as a parse error does. Moving it into the
  checker would report it beside everything else.
- **`first` and `last` on a list and a deque are Salvo locators** delegating
  to `get`, no longer platform fns, so they answer positions too.
- **A join of several values is no place**: `if c { get(xs, 0) ?: … } else
  { b }` answers a borrow, readable only (`join_union`).
- **An owned value under a written local root** (`let s: Str in xs =
  "x"`) is `proj-local:root-mismatch`, as a projection of another value is.
- **Writing through a union element's position narrowed by `is`** is
  refused (`proj-handle:narrowed-union-write`); reading works. The entry
  "Writing through a union element's projection narrowed by `is`" below
  says what building it takes.

Found, not fixed:

- **Open defect (predates P3): a write through `get` inside `for i in
  indices(xs)` is E0502 on Rust.** `for i in indices(squad) { let h =
  get(squad, i); h.hp = 0 }`: the `IndicesIter` borrows `squad` for the
  loop and the write takes `&mut squad[h]`. Kotlin runs it. The same with
  HEAD's `at`. Iterating `indices` by value (a range) would fix it.
- **A read-only use of `get` on a `List<Mut X>` parameter lends the list
  mutably on Rust** (`lent_mut`, as `at` did): the locator's root is lent
  mutably wherever its element is `Mut`, whether or not the caller writes.
  Per-binding mode inference ([rs-elem-mut]) could lend it `&` when no
  write follows. More programs reach it now that `get` is the locator.
- **[rs-cmp-deref] has lost its producer**: the total `get` was the lending
  call whose scalar result needed a deref; as a locator its scalar is read
  through its position. The rule stays for any other lending call.

### 0by — What `Array<T>` and `Disjoint` left (2026-11-15, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

Built 2026-11-15 ([type-array], [proj-disjoint]; COMPLETED.md's entry of
that day, piece P2a).

- **Agent's call, to confirm: `Array` is reserved, not shadowable.** The
  parser reads every type written `Array` as the array type and refuses a
  declaration of that name (`type-array:reserved-name`), except a
  namespace's member (`Json.Array`, which the user's demo declares), always
  named through its namespace; a bare `Array` inside that namespace's body
  is the array type, not the member. The prompt asked to
  match what `List` does, and a user `struct List` shadows std's; but
  `Array` is compiler-known rather than a std declaration, the parser has no
  scope to shadow it in, and a user `struct Array` already broke Kotlin
  before this change (it shadows `kotlin.Array`, which every variadic
  emits). The alternative: keep the name a `Type::Named` through the parser
  and map it to the array type in the checker unless a declaration named
  `Array` is visible, plus a Kotlin derived-name refusal for that
  declaration.
- **Agent's call, to confirm: `Disjoint`'s implicit lives on `qualifies`,
  not in the header.** Q3's
  sketch was `qualifier Disjoint<T>(a: T, ?disjoint: (T, T) -> Bool)`; a
  qualifier's header holds one kind of slot [qual-depend], so the implicit
  is `qualifies`'s, as `Idx`'s `?size` is. Nothing about it is written in a
  type either way.
- *(Both DECISIONs answered by the user 2026-11-17 and built: a user
  `disjoint` may replace std's test, option (a); a scalar `Disjoint` is
  refused, `proj-disjoint:scalar`. COMPLETED.md's entry of that day.)*

### 0bx — What `scope` blocks left (2026-11-15, scopes-and-projections run)

From the scopes-and-projections run (2026-11-15/17; COMPLETED.md's
"Design record: scopes and projections"). Its agent's calls and
DECISIONs below remain the user's to confirm or decide.

Built 2026-11-15 ([expr-scope]; COMPLETED.md's entry of that day). It voids
the old §0bw (the place aliases it retired).

- **Agent's calls, to confirm**:
  1. *(Answered by the user 2026-11-17 and built: a leading `.` always
     continues, [expr-scope]; COMPLETED.md's entry of that day.)*
  2. Inside a scope over a *place*, `.Thing` keeps the expected-type rule
     and hides an enclosing namespace scope's members.
  3. `.name` in a namespace scope that is not called (`.x` with `x` a fn)
     is written `Json.x` and means whatever that path means; nothing refuses
     it.
  4. A scope whose body uses none of its subject's members is a warning
     (`expr-scope:unused`), not an error, as an unused local is; it is what
     makes a misspelt, unused subject visible at all.
  5. A scope's subject may be a `.name` of the enclosing scope (`scope
     .cursor { … }`): a field path off the outer subject, so a place.
     The design (COMPLETED.md's scopes-and-projections record) did not say
     either way.
- **LSP completion after a lone `.` inside a scope** is not built. Today
  the leading-dot completion offers namespaced type names there (the
  `.Thing` shorthand's). What it needs: find the innermost enclosing `scope`
  in the text before the cursor (brace-matched, skipping strings and
  comments), patch the probe with the subject in the dot's place, and offer
  the subject's fields (the receiver branch) or, over a namespace, its
  members (`namespace_member_items`).
- **A leading-dot type-named call `.S(…)` resolves nowhere** (found
  2026-11-15, not new): `return .Circle(2)` with a `fn Circle` in `namespace
  Shape` and an expected `Shape.Circle` is `name-resolve:unknown-type`
  ("unknown qualifier `.Circle`"), in a scope or not. The parser writes the
  callee as an `Ident` named by `type_fn_key`, which neither the
  expected-type rule nor a scope's namespace mark reaches.
- **The `.pos` hover** reads fn bodies only (`scoped_dot_hover` walks
  `Item::Fn`): a scope in a handler member or an effect's default body
  hovers as the field.
- **A scope's subject is copied per use with the head's inner spans**: for
  `scope p.inner { … }` every `.n` holds a `p.inner` whose inner nodes share
  the head's spans, so a rename of field `inner` may see the head once per
  use. Not seen to matter yet.

### 0bv — What maps iterating their entries left (2026-11-14)

Built 2026-11-14 ([col-map-iter]; COMPLETED.md's entry of that day): a
`for` over a `Map` or a `SortedMap` yields `MapEntry<K, V>`, `m.keys()` is
a `MapKeyIter` and `values(m)` stays.

- **Agent's calls, to confirm:**
  1. **`entries(m)` is removed**, since it was the same walk as `for e in
     m`; `iter(m)` is the explicit spelling, as for every other source
     (the user's one-way principle). Option: keep `entries` as an alias.
  2. **`keys` walks a snapshot** (`MapKeyIter`, a copy of the keys, O(n)
     when made), as before and as `SetIter` does, so a loop over it may
     remove entries; it is the only map walk that does not borrow. Option:
     a borrowing `MapKeyIter` (`proj` map, slot position, `K in _`
     elements), which copies nothing but forbids changing the map in the
     loop. Recommendation: keep the snapshot, since "remove what matches"
     is the common key-only loop.
  3. **The maps are no longer `iterable platform type`s**: a host loop
     would have to build Salvo's `MapEntry`, so a `for` over a map calls
     std's `iter` and `next` on both backends, one platform call per slot.
     The host `each`/`each_mut`/`into_each` for both maps are gone, and
     `SortedSet`'s lost their `_sorted_set` suffix.
  4. **A map of linear values cannot walk its entries**, as `entries`
     could not: the iterator's `V` is not `canbe linear` (a struct holding
     `V in _` of a `canbe linear` `V` needs a discharger). Its keys walk as
     before. The refusal is reported twice, for `iter` and for `next`, as
     `entries` and `next` were.
- **No `values` for `SortedMap`**: only `Map` has one, as before. Add it
  when wanted (a `SortedMapValuesIter` over `value_at`).
- **Open defect: a borrowed key binds a generic `K` to `K in _`.** In a
  generic fn, `get(b, e.key)` with `e: MapEntry<K, V>` infers `get`'s `K` as
  `K in _` and then refuses `b` ("holds a borrowed value where `get` expects
  an owned one"); std's `eq` for both maps writes `get<K, V>(b, key)`.
  Pre-existing (HEAD's `entries(a)` refused the same). Repro:
  ```salvo
  fn same<K, V>(a: Map<K, V>(?hash, ?eq), b: Map<K, V>(?hash, ?eq)) -> Bool => a, b {
      for e in a {
          if get(b, e.key) is None {
              return false
          }
      }
      return true
  }
  ```
- **Open defect: a write to a container inside a walk over it is not always
  refused.** `for e in m { put(m, "x", e.value) }` over a `Mut Map` (and
  `for x in iter(xs) { add(xs, x) }` over a `Mut List`) checks; rustc then
  refuses the emitted borrow (E0502), and Kotlin runs it, walking the slots
  the `put` appended. `remove` in the same place is refused
  (`proj-handle:plain-projection-mutated`, check data
  `collections/walks.sv`), with a message about projections rather than the
  walk. Pre-existing: HEAD's `for k in m { put(m, …) }` and `entries(m)`
  behaved the same. The fix is the borrow the iterator holds (a
  `holds` clause naming `p`, a projection field) barring every `Mut` use of the source while the
  loop lives, with a message naming the loop.
- **Open defect (Rust): a loop over a temporary of an iterable platform
  type without type parameters calls `into_each`**, which
  [platform-iterable] asks only of a type with parameters, so the host's
  missing fn is rustc's E0425. Repro: run data
  `platform/boundary.sv#two_iterable_platform_types_in_one_module` with `for
  x in bag_of(3, 4)` in place of the bound `b`. Either ask `into_each` of
  every iterable platform type or loop over `each` of a temporary.
- **Open defect (Rust): `to_list` over an iterator of owned elements fails
  rustc.** `to_list(m.keys())` (or `to_list(iter(set))`, pre-existing)
  answers `Mut List<T in _>`, which the call site types `Vec<&String>`
  while the generic body builds `Vec<T>` (`Vec<String>`): E0308. Kotlin is
  fine. Until fixed, std's docs and tests collect keys with a loop.
  Repro: `let s = Set("a")`, `let it = iter(s)`, `let xs = to_list(it)`,
  then `for x in xs { println(x) }`, under `salvo run --backend rust`.

### 0bu — What calls over a union's arms left (2026-11-14)

Built 2026-11-14 ([call-union-arms]; COMPLETED.md's entry of that day): a
call, an operator or a field read that no callee takes a union operand
whole for is dispatched over the operand's arms, and `?.` (and `?>`) reuse
it. It replaced the per-arm `?.` of `3a27546d` and closed that work's
§0br. The user confirmed §0br's rules (the union-wide callee wins; per-arm
only after a resolution refusal; no arm resolving keeps the refusal; one
diagnostic names the failing arms; fields dispatch too).

- **The agent's calls inside the rule, to confirm**:
  1. **Several union operands**: each is tried *alone* (never in
     combination; a copy of the node is not dispatched again), and the
     dispatch is taken only when exactly one try resolves on an arm other
     than `None`. `ab?.h(cd?.f())` needs this: `h(A, Int | Str | None)` takes
     the second operand whole. With no try or several, the refusal stands,
     saying that only one operand is dispatched over
     (`call_union_arms_several`). The strict reading ("two union operands:
     refuse") would have refused that program.
  2. **Evaluation order**: a dispatch reads its operand before the other
     operands, so it is tried for the first operand (any expression, bound
     once when it is not a place) or for a place after operands that are
     places or literals. `f(next(), u)` keeps its refusal with a note
     (`call_union_arms_order`). See the DECISION below for lifting it.
  3. **`None`**: a try whose failing arms are only `None` keeps the node's
     own refusal (with W1's "narrow it first" hint on an operator); a try
     where only `None` resolves (through std's `eq<T>(T?, T?)`, as `maybe ==
     "x"` would) is not viable.
  4. **Operators take part** (they are the calls they name): `+ - * / % **`,
     the comparisons and unary `-`; not `&&`/`||`/`!`. Check data that
     asserted `call-resolve:no-overload` for `v + 1` on an `Int | Str` now
     asserts `call-union-arms:unresolved` (`flow/path_joins.sv`,
     `flow/loop_fixpoint.sv`).
  5. **Plain field reads dispatch** (`u.x` with `x` on every arm), as a
     value: the checker's and the IR builder's `place_of` say a dispatched
     read is no place, and an assignment, a step or a re-typing target is
     checked with no field on its path dispatched (`check_place_target`), so
     `u.x = 1` stays `struct-field-resolve:not-a-struct`. A `Mut` handle
     read this way (`grow(m.items)`) is mutated through, as a handle is.
  6. **Implicits are not dispatched**: a generic callee whose implicit
     misses at the union (`display<T>(t: T, ?show: (T) -> Str)` on an `A |
     B`) took the union whole, and its `implicit-resolve:no-fit` stands.
  7. **Named arguments** are not operands a call is dispatched over.
- **DECISION: dispatch after operands that compute.** `f(next(), u)` could
  run by binding every operand up to the dispatched one to a name first
  (`let a = next(); when u { … f(a, u) … }`), which keeps the order exactly.
  Options: (a) leave the refusal and its note (today); (b) bind the
  operands before it, which changes how they are passed (a `let` owns what
  an argument might only borrow) and needs the deductions and the flow pass
  to agree. Recommendation: (a) until a program needs it.
- **The language server sees one callee per dispatched node**: the copies'
  rows sit at the written node's range, so references and rename count
  them once (`Span::uncopied`), but go-to on a dispatched callee lands on
  whichever per-arm overload it meets first, and hover shows one copy's
  facts. A node inside another dispatched node shows the enclosing node's
  copies' facts, and its own typed-dump mark is left out.
- **Open defect (pre-existing, found 2026-11-14): a move through a `when`'s
  bound name is not a move of the parameter for the default deduction.**
  `fn k(p: A?) -> Str? { return p?.take() }` with `take(a: A) => !a`
  reports nothing, as `when q = p { is A { take(q) } … }` does not, while
  `when p { is A { take(p) } … }` reports `deduce-default:kept-by-default-
  moved`. `deduce.rs`'s walk does not follow a `when` binding back to its
  subject. A dispatch over a non-place first operand binds it the same way.
  A probe ran on Rust with the caller's value still readable after the
  call, so it looks like a missing report rather than wrong code; the fix
  is to treat a consuming use of a `when`'s binding as a use of a parameter
  subject.
- **Bounds**: a node gets at most 63 copies over all its tries, nested at
  most 5 copies deep (`Span::COPY_ARMS`, `COPY_DEPTH`: a copy's number holds
  every enclosing copy's); past them the node keeps its refusal.
- **The checker's dispatch `when`s are leaked** (`Box::leak`, one per try
  per check): the checker borrows the tree for the program's lifetime.
  Small, but a language-server session rechecking such a file grows by a
  copy of the node per keystroke. A per-program arena would end it.

### 0bm — What value-position narrowing left (2026-11-13)

Built 2026-11-13 ([op-bool-narrow]; COMPLETED.md's entry of that day).

- **DECISION: an `is` binding in a value position**: `let ok = x is Str s
  && s.size() > 0` reports `s` unresolved, as it always has; a condition's
  `&&` hands the binding on to its right side and branch. Handing it on in a
  value too means deciding its scope there (the right side only, surely) and
  lowering it: the IR's value-position test binds nothing today (`in_condition`
  is false, `is_test`), so the checker alone accepting it would emit a name
  no backend declares.

### 0bl — What tuple assignment left (2026-11-12)

Built 2026-11-12 ([assign-tuple]; COMPLETED.md's entry of that day).

- **DECISION: the agent's calls inside tuple assignment, to confirm**: (1)
  subscripts that may name one element (`(xs[i], xs[j])`) are accepted and
  written left to right, the later value winning where they meet; only the
  same name or the same literal twice is refused; (2) a subscript may not
  read a place the same assignment writes, or a part of one (`(xs[i], i)`,
  `(xs[c.at], c)`, `assign-tuple:index-written`), while another field of
  a written value is fine (`(c.items[c.at], c.count)`), which is what
  makes "the same name" a sound test; (3) the short form's base must be a place whose subscripts
  are names or literals, since it is written once per field
  (`assign-tuple:short-base`), and a short form of one field (`p.(a)`) is
  refused rather than read as `p.a`; (4) a statement writing a refused
  short form is read as nothing, as a refused compound one is; (5) a field
  write (of one place or several, or a step) now ends every local's claim
  about the field, a soundness fix found on the way ([qual-depend-field]).
- **Open defect: a `proj` field of a parameter written from a borrowed
  parameter fails rustc** (single assignments and tuple ones alike, found
  2026-11-12 writing the run data): the parameter `h: Mut H<'_>` and `s:
  &String` get unrelated lifetimes, so `h.s = s` is "lifetime may not live
  long enough". Kotlin runs it. The run data writes the claimed pair in
  `main` for that reason. Repro:
  ```salvo
  struct H canbe Mut {
      s: Str in _
      n: Int
  }

  fn set(h: Mut H, s: Str) [] -> None => h: Mut, s {
      h.s = s
  }
  ```
- **The checker's message for a place's mismatch is a variable's**: a
  field element whose value does not fit reports `var-no-widen:assign-
  mismatch`, "a variable's type can never widen", as a single field
  assignment always has.

### 0bk — What `do` loops left (2026-11-12)

Built 2026-11-12 ([loop-do], [kt-do-while], [rs-do-while]; COMPLETED.md's
entry of that day).

- **DECISION: the agent's calls inside `do` loops, to confirm**: (1) the
  `while` must be on the line of the body's `}` (or of the `...`), since a
  `while` starting a line is a loop of its own (`loop-do:missing-while`);
  (2) an `is` binding in the condition (`while x is T t`) is refused,
  `loop-do:binding`, since nothing runs after the condition to read it; (3)
  a `do` loop as a block's last line is not refused: the block's value is
  `None`; only a `do` where an expression starts is `loop-do:value`; (4) a
  `do` loop never ends a path for [fn-must-return] or [expr-dead-code], even
  when its body returns on every path, and `do { … } while true` is not
  `Never` [loop-never]; (5) the body is walked until what it knows at its
  head stops changing, as a `while`'s is (since 2026-11-14 [flow-join]; it
  was at most twice until then); (6) where the entry and
  the back edge disagree on a variable's base, the body sees the union of
  the two in the declared union's order, the one join every site uses since
  2026-11-14 [flow-join] (it was the declared type, `merge_paths`, until
  then).
- **Recorded, not scheduled: a `do` loop with a value** (the user's "for
  now", 2026-11-12): its value would be the last body's tail or a `break
  value`, never `None` from not running.
- The name capture this section listed (a narrowing `v~2` spelled like a
  program's `v_2`) is fixed: COMPLETED.md's [name-reserved] entry of
  2026-11-13.

### 0bj — What block expressions and comptime value heads left (2026-11-12)

Built 2026-11-12 ([expr-block], [comptime-value]; COMPLETED.md's entry of
that day).

- **DECISION: the agent's calls inside block expressions, to confirm** (the
  collection-literal hint this list began with is settled: the user removed
  it, 2026-11-13): (1) a block inside an interpolation is allowed (`"${ { b }
  }"`, printed `"${{ b }}"`); (2) `salvo fmt` breaks a one-line `{ x }` as it
  breaks every body (an `if` arm's included), keeping one line only inside
  an interpolation; (3) `{}` is an empty block valued `None` (it was the
  collection-literal error); (4) a block is a postfix base only in
  parentheses when printed, as an `if` is (`({ a }).f()`); the parser
  accepts `{ a }.f()`.
- **DECISION: the agent's calls inside comptime value heads, to confirm**:
  (1) at the template's declaration the value has no type (a template's body
  is not type-checked there, as a `[when]` statement's arms are not); (2) a
  kept arm that refuses reports the refusal only, no second id; (3) only
  `[if]` and the `[when]` forms are values, `[for]` and `[let]` not; (4) the
  id for an `[if]` with no `else` that keeps nothing is
  `comptime-value:no-branch`; (5) a head that is the last line of a value
  head's kept body is a value too (`[if a] { x } else { [if b] { y } }`,
  Salvo's comptime else-if), but one ending an ordinary `if` or `when` arm,
  or an arm of a `[when value]`, stays a statement head, as before: kept, its
  last line is the arm's value; keeping nothing, the arm's value is `None`.
- **A block whose first line is a re-typing expression** (`{ x: -Q` / `… }`)
  reads as a bare struct literal with a field `x`, since `ident:` opens one.
  Nothing writes it (the statement form is `x := -Q`); a fix would look past
  the `:` for a `-` or `+`.

### 0bi — What the `println<T>` overload left (2026-11-11)

Found landing the user's `println<T>(value: T, ?to_str: (T) -> Str)`
[std-console] (COMPLETED.md).

- **DECISION: `println(u)` of a union whose arms each have a text form.**
  `"${u}"` renders an `Int | Str` arm by arm [interp-to-str], but
  `println(u)` is `implicit-fit:no-fill`: an implicit `?to_str: (Int | Str)
  -> Str` is filled by a function of that name and type, and an anonymous
  union (`T?` included) cannot have one outside std [op-unique-shape]; a
  named union prints through the `to_str` it declares. The options: leave it
  (documented in `docs/language/Data-and-Types.md` and the doc comment), or
  have an implicit `to_str` position over a union take the arm-by-arm
  rendering interpolation uses, which would make `println(u)` say what
  `println("${u}")` does for every type.
- **Open defect: an override naming an implicit does not drop the overloads
  that lack it.** `println("hi", to_str = shout)` is
  `implicit-override:no-implicit` ("`println` has no implicit parameter
  named `to_str`"): `println(message: Str)` wins the ranking on the
  argument and is then refused for the override, though
  `println<T>(value: T, ?to_str: …)` takes it. With an `Int` argument
  (`println(42, to_str = hex)`) the call checks. [implicit-fit] drops a
  candidate whose implicits nothing fills; a named implicit argument its
  signature does not have is a reason of the same kind. Repro: any `Str`
  argument with `to_str = f`.
- **`modules/aws`'s host project is stale** (`modules/aws/check.sh host`):
  the generated ABI mirrors of std's `string`, `runtime`, `actor` and the
  scheduler under `modules/aws/salvo/platform/` differ from what `salvo
  platform generate` writes now. Not from the `println` overload (std's
  console has no platform surface it changed); from earlier std changes.
  Regenerate with `salvo platform generate --backend '*'` in
  `modules/aws`, and run `check.sh host` with the SDKs available.

### 0bh — What `type?` and `type!(x: T)` left (2026-11-11)

Found building [type-query] and [type-assert] (COMPLETED.md).

- **DECISION: the agent's calls inside the user's decisions, to confirm.**
  (a) A local named only in `type?(x)` or `type!(x: T)` is still
  *unused* ([var-unused]: neither reads it). (b) `type!(x: T, "why")` is
  refused (`type-assert:message`): the check never fails at run time, so a
  message would never be shown; the alternative is to show it in the
  compile error. (c) Union arms compare in any order (`same_type`, which
  the data runner's `//~ type[T]` uses too): `Int | Str` is `Str | Int`,
  though arm order is the runtime arm identity [type-union-arm-identity];
  the alternative is positional arms. (d) A subscript (`xs[i]`) is not a
  place for these forms (`Place::narrowable`), since its index is an
  expression that would have to be checked; the alternative is to accept
  it and report the element type. (e) `assert!(x: T)` is not a parse
  error: with the `:` form gone, its condition is the re-typing `x: T`
  [qual-retype], as before `type?` existed, so a non-`Bool` place is
  `expr-cond-bool:not-bool` and `assert!(flag: Bool)` is an ordinary
  run-time assertion of `flag`. Making it a parse error would need the
  special case the rename removed.
- **Open defect: a claim a call returns through a held borrow is about the
  wrong value**: over `fn by_return(cursor: Cursor) -> Idx(cursor.str) Int`,
  a caller's `let c2 = Cursor { str: text, pos: 0 as! Idx(text) }` then
  `read_char(c2.str, by_return(c2))` (`read_char(str: Str, index: Idx(str)
  Int)`) finds no overload: the substituted claim is `c2` at `str`
  (`substitute_value_refs` steps below the argument's identity), while
  `c2.str` is `text` itself, the borrow the literal's `proj` field holds
  [qual-depend-field]. With `cursor` a parameter of the caller the two
  agree. The substitution should root the whole path as
  `claim_identity_of_path` does. Found 2026-11-11 building the join.
- **A substituted claim prints the callee's spelling**: the same call's
  result is `Idx(cursor.str) Int` at a caller that has no `cursor`
  (`type?` shows it; identity is unaffected). The join now respells what
  it joins (`respell_claims`); a call result could take the argument's
  spelling the same way.
- **A written union of two claims of one shape is usable only whole**:
  `x: Idx(a.str) Int | Idx(b.str) Int` is kept (a join no longer builds
  one, but a written type does), and it can be passed on, but no `is` test
  separates its arms (`x is Idx(a.str) Int` matches both, so `type?` still
  shows the union and a `when` over it reports the second branch dead), no
  `Int` parameter takes it (`call-resolve:no-overload`), `x + 1` finds no
  `plus`, and `(x: Int)` is refused (`qual-retype:union-base`). Both arms
  are one runtime `Int`; whether such a type should be allowed at all, or
  read as its join (`Int`), is open. Found 2026-11-11 with the join rule
  (COMPLETED.md).
- **A `type?` in a comptime-expanded fn reports once per copy**, under each
  copy's origin prefix (`check_type_query` pushes directly; warnings in a
  copy are held and merged by `copy_warnings`). Not probed with a test;
  the data runner does not judge an annotation there (its verdicts are
  for a `type?` written in the file), so such a report matches none.
- **Not built**: `type?` of an expression's type (a call's result) — the
  user's decision is places only; a hover already shows a sub-expression's.

### 0bf — What named-union bodies left (2026-11-10)

Found building [type-union-body] (COMPLETED.md); none is new with the body
— each reproduces with the fn at top level, or on a struct.

- **Open defect: a stamped `to_str` of a union whose arm has none calls
  itself** (silently wrong code). `struct Circle { r: Int }` `struct Square
  { side: Int }` `type Shape = Circle | Square : ToStr<self> by auto`, then
  `println("${a}")` with `let a: Shape = Circle { r: 2 }` — a stack overflow
  on both backends: the template's per-arm `to_str(value_1)` finds no
  `to_str(Circle)` and widens the arm back to `Shape`, reaching the stamped
  fn itself. The stamp should report the arm with no `to_str`, as a struct
  field with none is reported [comptime-instantiate]; the same likely holds
  for `cmp`, `eq` and `hash` over an arm without its own.
- **Open defect: a fn value with a `proj` union parameter, called with an
  arm**, does not widen the argument. `struct A { x: Int }` `struct B {}`
  `type AB = A | B` `fn name(v: AB in _) -> Str { … }`, then `let f = name`
  and `f(B {})`: rustc "expected `&Union2<…>`, found `&B`", kotlinc
  "argument type mismatch". With `v: AB` (owned) it runs.
- **Open defect: a temporary passed to a `proj` union parameter.** `type SI
  = Str | Int` `fn describe(v: SI in _) -> Str { … }`, `describe("a")`:
  rustc E0716 (`{ let __v = &(String::from("a")); Union2::U1(__v) }` — the
  borrow outlives the block), kotlinc "argument type mismatch" (no union
  wrap). A `let w: SI = "a"` then `describe(w)` runs.
- **A `T in _` parameter does not meet an obligation member** (`fn
  to_str(p: P in _) -> Str` for `: ToStr<self>` is
  `group-obligation:no-member`, on a struct and on a named union alike),
  though a `proj` reader is what such a member wants to be. Probably a
  **DECISION**: whether a member `to_str(value: T)` is met by a fn taking
  `T in _`, or the group should say `proj`.
- **Naming a type's fn that does not exist** (`nothing@P(p)`, `nothing@Mark`)
  reports "no effect named `P`" (or, as a value, the effect-member
  diagnostic), where [fn-attached] says it should say where such a fn would
  live.
- **A private type's body fn used from another module** is
  `call-resolve:unknown-fn` with "write `export` in front of that
  declaration", which for a body fn is a parse error
  (`fn-attached:export-inside-body`): the note should say to export the type
  (`Resolution::export_note`).

### 0bd — Defects the std documentation rewrite found (2026-10-30)

Writing and checking an example for every std module ([doc-example]) turned
these up. Repros are as found; the first three
are wrong behaviour, the rest rough edges.

- **A union's `Ordered<self> by auto` recurses forever when an arm has no
  `cmp`** [backend-never-wrong]. Accepted without a word, and the stamped
  `cmp` calls itself for two values of the same arm (a stack overflow on
  Rust; Kotlin's output has `cmp(Union2.U1(a), Union2.U1(b))` inside `cmp`).
  `Eq<self> by auto` and `ToStr<self> by auto` do the same over arms with no
  `eq`/`to_str`. It should be the missing-member error a struct field gets.
  ```
  struct Manual { note: Str }
  struct Imported { feed: Str, n: Int }
  type Source = Manual | Imported : Ordered<self> by auto
  fn f(a: Source, b: Source) [] -> Bool => a, b { return a < b }
  // f(Manual { note: "b" }, Manual { note: "a" }) never returns
  ```
- **A host stream's short read ends a fixed-width read** (`std.stream`). The
  host's `read_bytes` may answer fewer bytes than asked before the end (the
  read-ahead alone, or one host read), and `read_int`/`read_long`/`read_value`
  take a short answer for the end: after `read_line` of `"a\n"` and
  `read_bytes(s, 8188)` over 8188 `x`s, `read_int` on the four bytes that
  follow fails with "the stream ended inside a number". `read_fixed` should
  loop until it has its width or an empty answer. (`read_bytes`'s doc now
  says only an empty answer is the end.)
- **Kotlin: a pool with a fault sink does not compile.** `pool(2, sink)`
  emits a `poolWithSink` lambda naming `__Msg_Faults` and `Fault`, which
  kotlinc cannot resolve; Rust runs it. No test drives a fault sink end to
  end. Repro: the `Faults` example in `std.core.actor`'s docs.
- **Kotlin's sorted search is a scan.** `binary_search` and `add_sorted`'s
  lower bound use `indexOfFirst` in `lib/platform/std/core/list.kt` (O(n));
  Rust bisects. The docs state both costs; bisect on Kotlin too.
- **An untyped lambda's `proj` element misleads an implicit.**
  `filter_to(Mut List<Int>(), iter(xs), (x) -> x > 2)` fails "no `add` fits
  `(Mut List<Int>, proj ?) -> None`", and `partition(nums, (x) -> x % 2 ==
  0)` fails "`nums` holds a borrowed value … expects an owned one"; with
  `(x: Int) ->` both pass. Infer the lambda's parameter as the element's
  value type, or say "annotate the lambda's parameter".
- **`to_list(range(0, 3))` is refused as a view of a temporary**, though a
  range computes its elements and nothing borrows the temporary.
- **Not a defect, possibly a DECISION**: Salvo has no hex integer literals
  (`0xCA` is "invalid numeric literal"); std's byte examples write decimals.

The narrative rewrite of `docs/language/` (same day) checked every example it
touched and found these:

- **`waitfor` cannot infer a reply sent to the handler's own servant.** In a
  mixed handler, `fn next() -> Int { return waitfor got { advance(got) } }`,
  with `send fn advance(out: Reply<Int>)` a member of the same handler, fails
  "cannot tell what `got` waits for" (and with `advance@self(got)`), though
  [waitfor-infer] reads every member of the name. `waitfor got:
  Reply<Int>` works; so does inference over an address send.
- **A concrete `: Iter<self, ListIter<Int>, Int>` finds no `next`.** `struct
  Bag : Iter<self, ListIter<Int>, Int>` with `fn iter(bag: Bag) -> Mut
  ListIter<Int>` is refused ("no visible `next` matches `fn next(Mut
  ListIter<Int>) -> Emitted Int | Finished`"), while the generic `Bag<T> :
  Iter<self, ListIter<T>, T>` is accepted: the concrete clause is not matched
  against std's generic `next<T>` (nor modulo `proj`).
- **`?:` and a loop's value over overlapping arms.** A loop's inferred value
  type puts `None` first (`None | Int`), so `found ?: 0` keeps the `None` arm
  ("expected `Int`, found `Int?`"); `for w in words { if … { break w } } else
  { "(none)" }` over `Str in _` elements fails "matches multiple arms of
  `None | Str in _ | Str`"; `binary_search(words, "kiwi") ?: -1` fails
  "matches multiple arms of `Idx(list) Int | Int`"; and
  `"${parse_level("mid") ?: "none"}"` over a literal union fails "matches
  multiple arms of `"low" | Str`". Annotating the subject first works.
- **A struct literal does not infer its effect variable from a lambda
  field.** `fire(Later { run: () -> println("x") })` fails "no handler for
  effect `Console`" inside the lambda; `Later<[Console]> { … }` works.
- **Rust: `unreachable else` warnings in generated code.** A test using
  `std.time` prints four rustc warnings from `let
  crate::std_time::__Msg_TimerCtl::Advance(by) = __msg else { unreachable!()
  }`: a one-variant message enum makes the pattern irrefutable. Emit a plain
  `let` (or `match`) for a single-variant enum.
- **Message text**: `fn point_hash(p: Point) -> Long by hash@auto` (the
  template's parameter is `value`) says "as `hash`'s `hash` names it", where
  it means `auto`'s, and reports it twice; a dot-call reader under a `ref`
  signature (`return a.b.c.get(index)`) names "`the callee`" rather than
  `get`; a call of another module's private fn whose name std.core also
  overloads (`times`) says "no matching overload" rather than "not
  exported"; `salvo dump --phase type-check --rows` prints `(2 + 3) * b.v`
  as `` `2 + 3) * b.v` ``.
- **A question, possibly a DECISION**: inside `namespace Environment { … }`
  a sibling is not found by its bare name (`+Tag Str` is "unknown
  qualifier"; `Environment.Tag` works). That fits the flattening model of
  [mod-namespace], and Modules.md now says so; whether bare sibling names
  should resolve is the user's call.

### 0ae — Recorded, not scheduled: per-declaration reuse in the check cache (measured 2026-10-28, A4)

The language server's `CheckCache` [lsp-check-cache] reuses an unedited
*file*'s rows; the edited file is walked whole. Reusing its unedited
declarations' rows too ([decl-rows] gives the partition) was measured at
A4 (debug, `tools/lsp-timing.py`; per-declaration walk costs from
temporary instrumentation of `check_module`): the walk it would save is
`examples/cluster` 4.4ms of bodies over 28 items (the edited `main` is
~1ms of it) against a ~43ms edit; `modules/aws` ~1ms (`s3.sv`'s header cost
is its file-level platform boundary, which a declaration cache would not
reuse); a 1,654-line one-file project (`lib/std/args.sv` as `main.sv`)
16.2ms over 74 items against a ~76ms edit. The costs it adds: inserting the
reused rows (~1.4ms on that file, as the per-file insert costs now) and
moving their spans. Not built, because the gate cases gain less than their
run-to-run spread and what it needs is large:

- every span in a reused row re-derived from the current tree: a key's
  origin (by node id, a per-declaration node → span table built from
  `Module::node_ranges` and the numbering), and the positions inside values
  (`DefSite`, `LocalDecl`, `ImplicitParam::span`,
  `handler_deps`, diagnostics) by the body's growth, as
  `remap` moves another file's definition sites today, and `Span::node`
  ordinals shifted by the edited declaration's node count;
- a file's walk split per declaration: `check_module`'s file-level work
  (renames, case clashes, doc tags, scalar moves, module `use`s, the
  platform boundary, `finish_fate`'s flush) apart from each item's, and per
  declaration step logs for what is order-dependent within a file
  (diagnostics, the ordered tables, `written_types`' if-absent rows,
  `carried_identities`' first writer, ROADMAP 0r's minters).

Worth it when one-file projects of that size are common, or as part of the
typed form (Stage D), whose per-declaration storage makes the second half
moot. On that file the IR (built and analyzed whole every edit, 28ms) costs
more than the walk would save.

### 0ar — Open defects the test-data migration found (2026-10-28, TESTS.md T1)

Moving the checker tests onto the real std and exact annotations (every
diagnostic named) surfaced reports the old tests never looked at. Each case
below stays a Rust test, as it was, until fixed (the file and test named);
repros are over the real std.

- **One mistake, several diagnostics** [type-unknown-lenient]:
  - past a parse error, the recovered AST cascades: `self.note(x)` adds
    `effect-available:own-effect` and `effect-member-call:arg-count`; a
    `[for]`/`refuse!` outside a comptime fn adds the internal
    `comptime-inline:not-expanded` (two parse-only tests kept);
  - also noted, annotated as they are: a non-scalar `NonEmpty` view returned
    owned reports `fate-derived-readonly:view-moved` and
    `fn-syntax:return-mismatch`; a value fitting no union arm reports
    `type-union:no-arm` and the return mismatch; a sourceless `proj` return
    reports `proj-infer:return-no-source` and the IR's `view-moved`.
- **More of the same, from wave 2** (each kept test named):
  - `export linear intrinsic type Handle<T> = Int` reports `type-alias:linear-alias`
    and `linear-opaque:no-discharger` for the refused alias
    (`linear_group_tests::an_alias_cannot_be_declared_linear`, parse-only);
  - two `iter fn`s sharing a state name report `mod-collision:duplicate` and
    `fn-overload-return:duplicate-fn` for the generated `next`
    (`iter_fn_tests::a_state_name_collides_with_a_type`);
  - `when o { is Ok {…} else {…} }` reports `when-union-subject:else` and
    `when-exhaustive:missing-arms` for the arm the `else` meant to cover;
  - `use Echo<Str>(1)` reports `effect-handler-generics:arg-mismatch` beside
    `:conflict` (`implicit_tests::written_type_arguments_must_agree_…`);
  - `list_size@core.list(xs)` on a renamed fn warns `fn-overload-at:not-needed`
    beside `fn-rename:at-on-renamed` (`overload_tests::a_renamed_name_takes_…`);
  - in a parameter type, a local as an identity adds the annotation
    mismatch and warns the local unused; `fn bad<T, ?cmp: …>` reports two
    slot errors; `to_set(List())` reports `call-type-args:cannot-infer`
    twice, for `List`'s `T` and `to_set`'s (`carry_tests`);
  - a linear key (`Set(h)` for a `linear struct Handle`) reports the
    missing `hash` beside the two `linear-generics` refusals and the variadic
    one (`collection_tests::a_linear_element_is_refused_…`); the struct key's
    `eq` is no longer reported after its `hash` (2026-10-30).
- **And from wave 3**:
  - past the parse error, `return v!` adds the return mismatch (parse-only
    test kept);
  - a member call through
    a two-face spawn's tuple reports three errors
    (`multi_effect_tests::several_faces_answer_a_tuple_…`); a cyclic alias
    pair is reported at both declarations and again at a use, and `[Ordered
    App]` adds a no-handler error at the body (two `alias_tests`);
  - `by nowhere` on `: Hashed<self>` reports `obligation-by:names-nothing`
    once per member it would stamp (`hash`, then `eq`);
  - also noted, annotated as they are: a prerequisite cycle is reported once
    per effect on it; a poisoned handle is reported at each use on one line
    (`d.hp = d.hp + 1` gives two).
- **Message text to fix** (the id is right; annotated as it is): a
  dropped `Reply<Int>`'s hint names `on_idle`/`watch` (dischargers listed
  by type name, not instantiation).
- **Behaviour worth a look**: `=> !a` on an `Int` warns
  "changes nothing" yet decides whether the fn fits a keeping `?add`.
- **Smaller**: an effect member with a gained qualifier
  (`fn poke2(s: Mut Store<Int>) [] -> None => s: Stocked Mut`) is not refused
  as a bodiless gain, though `deduce.rs` says it should be (callers do not
  gain it, so no wrong code); a local whose only read is calling it (`n()`)
  warns unused; a servant forwarding a received reply through a dependency
  call (`draw(out)`) needs no `defer`, through a held handle it does.
- **From the run data (TESTS.md C3)**:
  - **The run-data format cannot say** an argument holding a space, an
    environment variable, or a CR on stdin; the tests needing them stay in
    `run_tests.rs` (`run_builds_and_runs_with_each_backend` and
    `build_produces_a_runnable_artifact_…`, which hold those programs since
    2026-10-29).
- **From the second wave (parser and salvo-core tests to ids)**:
  - **a missing diagnostic?** `handler Working() for Work` with no `Work`
    declared reports nothing, in a file whose parse error elsewhere still
    lets `fn-uniform:unknown-fn` through (`check/syntax/expressions.sv#the_receiver_form_is_not_the_self_send`);
  - **inconsistent**: a top-level `refn` reports `qual-refn-scope:top-level-refn`
    only when its qualifier is unsigned, not for the effects, return-type or
    missing-clause shapes;
  - **parse-recovery cascades** (all annotated in `check/syntax/`): `g() is
    "json" | "text"` with `g` undeclared reports `call-resolve:unknown-fn`
    twice; `external`/`define`
    declarations recover into checked declarations (`effect-handler-multi:missing-member`
    ×3, `fn-must-return`); a terminal `if … ...` then `elif` gives three
    errors; `"${size("a)} z"` gives three; `let a: [x.type] = p` outside a
    comptime fn adds the unknown type and the return mismatch at `return a`; `is` alone in a
    handler body is called a bare state field.

### 0ba — Recorded, not scheduled: a reference's target by node (D2 navigation refs, 2026-10-30)

`Checked::refs` (`Ref::Def`, `Ref::Field`) names a target as a `DefSite`,
a file and a byte span. When an edit shifts the target in another file,
the check cache moves every such span by the edits in the bodies
(`check_cache::remap_sites`), and gives up the cached rows when one cannot
be moved. A target held as the declaration's (or field's) name node
instead, the way the declaration tables are keyed (`Key::name_of`), would
not move with an edit, and `remap_sites` would go; the language server
would turn the node into a position against the current tree when it
answers. Recorded with the `refs` merge (user, 2026-10-30, item 10), not
built: a field's name node needs its own identity, and the readers
(hover, go-to-definition, rename) compare sites, so they change with it.

### 0as — What member calls and uniform calls left (B3.4, 2026-10-28)

the pipeline record §II.10 P19 is built; these are its recorded leftovers.

- **Two available effects' same-named members** are ranked as one set at an
  implicit position, while a bare *call* still refuses them (D15; left by
  B3.1, whose binder question 0af the user settled 2026-10-30).

- **Member values** (user, 2026-10-28: a future change): `c.bump` without a
  call, as a fn value that sends to `c`, and generally `x.f` read for a
  member of an `eff[E]`. Today a send member is reached only by calling it.
- **A receiver that is not a place** has its member looked up only when no
  function, local or implicit of the name exists, because its type is known
  only by checking it, and it is checked once. So `get(addrs, 0).bump(1)`
  with a `fn bump(c: eff[Counter], n: Int)` in scope is the uniform call, where
  a `let` first makes it the send, with the shadow warning. Fixing it means
  typing the receiver before choosing (a speculative check, or the typed
  pass of the pipeline record's stage C).
- **The shadow warning under `?.`** can only be silenced by writing the
  narrowing out (`if a is T { (a.f)(x) }`): `?.(f)` is not syntax (user's
  option (a)).
- **Sites that read a `Field` callee as receiver-first** without asking which
  call it was: `deduce.rs` `call`, `lends.rs`, `reach.rs`, the fate links and
  the `waitfor` binder inference in `check.rs`. Keyed facts keep a uniform
  call right; a member call through a field could be misread there (none
  found). Piece 5 or stage C should give them the checker's answer.

### 0at — What one selection for members and fns left (B3.5, 2026-10-28)

- **`call-resolve:no-overload` names no candidates**, for fns as before and
  now for members too, where `effect-member-overload:no-fit` named the
  effect (`no overload of `Fs.close` takes (Int)`). A candidate list in the
  message would serve both.

### 0au — What one selection for sends and mints left (B3.7, 2026-10-28)

the pipeline record B3.7 built D18 (a), D24 (a) and the uniform call reaching a
handler's own `send fn`. Cut, each refused with a diagnostic rather than
emitted wrong:

- **A send to an overloaded member of this actor**: a self-send, a servant
  send and a member mint name their member (`SelfSend { member: String }`,
  `ReplyTarget::Member(String)`, the `__Priv_`/`__Cont_` variants and both
  backends' resume tables by plain name), so a name overloaded in the
  handler is refused (`actor-send-fn:overloaded-own`); a handler's private
  sends are still refused overloading at the declaration
  (`actor-mixed-handler:overloaded-send`). Lifting it means carrying the
  member's index through the IR's `SelfSend`/`ReplyTarget::Member` and naming
  the continuation and private variants by `effect_member_name`. Since
  2026-11-05 one actor effect's send members are never overloaded
  [actor-message], so the overload comes only from two faces declaring one
  name; such a member has no continuation variant at all (the IR and both
  backends skip it), which is right while no mint can target it.
- **A send's message shape**: defaults, named arguments, implicit and
  variadic parameters on a send member are refused at the send
  (`actor-send-fn:message-shape`): the IR's `Send`/`SelfSend` carry the
  written arguments, and the backends zip them with the parameters. Filling
  them is `args_for` at the send.
- **A mint's ranking is its own** (`free_send_target`): typed captures, the
  token's type from the position, `most_specific`; the call's
  `select_among` cannot take a parameter with no argument yet.

### 0av — What the round-trip check for calls left (B4, 2026-10-28)

the pipeline record B4 built [round-trip] over the examples and the corpus (P5 (b)).

- **What the printer skips**, having no surface spelling (D4 added
  operators, interpolated parts and inferred types, COMPLETED.md
  2026-10-30): `for` (the calls it names are marked in the typed dump,
  not written); calls through a local or a field (an operator or a part
  through the enclosing fn's own implicit too); sends, mints and a call
  whose last argument is a `replyto`; a renamed name; `throw`; a forwarded
  implicit; a type with no source form (qualified other than `Mut T`, a
  borrow, a fn type); an operator whose operand widens [op-promote], since a
  written call widens nothing (P11); stamped code, which the round trip
  writes as the `by` that asked for it (2026-11-09: a stamped body is no
  source of its file — its names resolve in its template's, its copies are
  scopes spliced flat — so its choices are dumped but not round-tripped; a
  fix would print each copy as a scope of its own and every template name
  with a selector that reaches it, private ones included, which Salvo
  cannot spell).
- **What `salvo fmt` still needs** (user direction 2026-11-09: a formatter
  is the printer over the parsed tree, as Go's is; the user's decisions of
  2026-11-11 are COMPLETED.md's formatter record, which each stage below
  cites). Built: the parser's tree is the source as written
  [syntax-lowered], with its grouping parentheses [expr-group] and its
  literals' spellings [lit-spelling] (stage D), its comments and blank
  lines beside it [fmt-comments] [fmt-blank-lines] (stage E), and the
  printer writes it back [ast-print], breaking lines at 120 and where the
  author broke them [fmt-width] [fmt-author-breaks] (stage F), and `salvo
  fmt`, the language server's document formatting and the shared import
  sort run it [cli-fmt] [lsp-format] [fmt-imports] (stage G), and std, the
  examples, `bench/` and `modules/aws` are formatted with it (stage H) — every `.sv`
  file of the repository that parses prints keeping every comment, parses
  back to the same tree and prints the same again, and the fixtures
  (`crates/salvo-core/tests/print/{sugar,spellings,comments,breaks}.sv`)
  print back to their own text byte for byte. Left, in the stages the user
  set:
  * **DECISION: the agent's calls inside stage E, to confirm** (built
    2026-11-11, COMPLETED.md's stage-E entry): (1) comments live beside the
    tree (`Module::trivia`), not on nodes; (2) two one-line declarations
    written on consecutive lines (imports, aliases, a body-less fn) keep no
    blank line between them, where every other pair of declarations gets
    one (read from the printed shape since stage F); (3) a module-level
    `use` prints where it was written, no longer after the imports; (4) a
    body's members print in their written order, no longer fields, then
    fns, then refns; (5) the dumps show the comments, and a lowered module
    printed as source shows none.
  * **DECISION: the agent's calls inside stage F, to confirm** (built
    2026-11-12, COMPLETED.md's stage-F entry): (1) only a source printing
    breaks lines; a dump, `expr_text`, `type_text` and `${…}` stay on one
    line; (2) a broken `if`/`while` condition's continuation lines sit one
    level in, the body's indentation too (`if a` / `    && b {` /
    `    body`), where Kotlin's style indents a continuation two levels (with
    the operator leading since 2026-11-12, the continuation is told from the
    body by its first token as well); (3) a `.` chain at depth 0 breaks only
    where it is a statement slot's whole expression, so `!x.f().g()` or `a +
    x.f().g()` breaks its calls' arguments instead; (4) one `.f(…)` call on
    a value breaks its arguments, not before its `.`; (5) the width breaks
    outermost first, so `show(List("-v", …))` too wide prints `show(` /
    `List(` / one item per line, never the "hugged" `show(List(` rustfmt
    and Kotlin write; (6) a fn header too wide breaks its parameters before
    it moves its deduction clause to its own line (both are tried outermost
    first, and the parameters come first).
  * **DECISION: the agent's calls inside the leading-operator change, to
    confirm** (built 2026-11-12, COMPLETED.md's entry of that day; the
    operator tiers decided later that day settled the rest): (1) after a
    line-leading `.` link a leading `||` or `&&` continues the bracketed
    whole (`xs` / `.is_empty()` / `|| ok` is `(xs.is_empty()) || ok`); (2)
    nothing continues a value-less `return`, `break` or `continue`.
  * **DECISION: the agent's calls inside the operator tiers, to confirm**
    (built 2026-11-12, COMPLETED.md's entry "The operators break lines by
    tier"): (1) a statement that begins with a tier-3 operator other than
    `-` is its own error, `expr-wrap:tier3-leading`, naming the fix, where
    it was "expected expression, found `==`" (`-` begins a negation, as
    decided); (2) a trailing tier-3 operator's operand is read from the
    next line after the error, so the slip is reported once; (3) settled by
    the user 2026-11-12: an `is` head's parentheses are recorded and printed
    as written (COMPLETED.md's entry of that day); (4) inside brackets an author's
    broken tier-3 run prints its operator leading each line, one level in,
    as tiers 1 and 2 do; (5) the width breaks nothing inside a tier-3
    expression, a union or an `is` head either (a call's arguments there
    included), so such a line prints long; a block inside one breaks as
    any unit; (6) the repository walk's width check exempts a line held
    long by a tier-3 operator token or a `|`: one outside every bracket
    opened on the line, or inside one whose item holding it would not fit
    on a line of its own (`<` and `>` not counted, since generics write
    them; a `-` or an `is` only after an operand).
  * **Left by the leading-operator change** (2026-11-12): comments inside a
    chain still move to the statement's end (`a // c` / `|| b` prints `a`
    / `|| b // c`), as they did for every chain before.
  * **Not broken yet** (stage F): a declaration's generic parameters
    (`fn f<A, B>`), a `refn`'s parameters, an effect list (`[A, B]`,
    `eff[…]`, a projection's `x[A]`) and a test kind's arguments print on
    one line at any width; none in the repository is too wide today.
  * **Comments the printer moves** (stage E, 2026-11-11): a comment with no
    slot moves to the next one, so one among a declaration's generic
    parameters prints after the declaration (`fn f<A,` / `// c` / `B>()`).
    Stage F gave a deduction clause on a line of its own its slot: the
    comments above it stay above it, as
    `crates/salvo-core/tests/check/deduce/reapply.sv` writes its `//~`
    annotations.
  * **Docs printed twice for a member on its container's line**: the parser
    gives `actor effect E { send fn f() }`'s docs to the effect *and* to
    `f` (the member's line is the comment's next line), so the printing
    writes the run above both. Four test-data files do it
    (`DOCS_ON_A_SHARED_LINE` in `print_tests.rs`). Refusing members on one
    line (below) ends it, or the doc rule could take docs only for a
    declaration that starts its line, as fields already do.
  * **DECISION: the agent's calls inside stage G, to confirm** (built
    2026-11-12, COMPLETED.md's stage-G entry): (1) every formatting is
    checked before it is written (it parses, to the same tree with the
    imports sorted, and keeps the same comments) and refused as a formatter
    defect otherwise; (2) a directory named is walked whole but for hidden
    and cache directories (nested projects and `.svignore` apply only to
    the project's own tree, with no paths); a named file that is no `.sv`
    is refused; there is no `--src`; (3) the messages: `--check` lists paths
    on stdout and a count on stderr (`fmt: N of M files would be
    reformatted`), a write ends with `fmt: reformatted N of M files`,
    failures add `fmt: K files left as written`; every failure is exit 1;
    stdin's diagnostics name it `<stdin>`; (4) the sort is textual over the
    printed text and leaves the imports as written when a declaration or a
    heading comment (one with a blank line after it) stands among them, or
    when sorting would bring a comment to the top of a file with nothing
    above its imports (it would become the module's docs); (5) the language
    server answers an unparseable document with a null result rather than
    an error, and organize-imports now sorts imports that have comments
    (it used to leave such a run unsorted).
  * **Test data is not formatted yet** (stage H, 2026-11-12, formatted
    std, the examples, `bench/` and `modules/aws`'s hand-written sources,
    COMPLETED.md's stage-H entry): `salvo fmt --check crates` lists 344 of
    482 files and leaves 41 as written (the test data meant not to parse,
    and the four `DOCS_ON_A_SHARED_LINE` files, refused until the item
    below is fixed). The checker data's `//~` annotations name the line
    below them and the corpus and print fixtures are the printer's own
    expectations, so formatting them is a sweep with the tests that read
    them, file by file; the print fixtures
    (`crates/salvo-core/tests/print/**`) stay as written by design.
    `demo/` is the user's.
  * **Open defect: a checked type's text groups no fn type arm** (found
    2026-11-12 closing the fn-arm decision, COMPLETED.md): diagnostics and
    hovers print a `Ty` through its `Display` (`types.rs`), not the printer,
    and it writes a union's arms bare (an array's element is bracketed,
    `Array<…>`), so
    `y: (() -> Int) | Int` assigned to a `Str` reports "found `() -> Int |
    Int`", which reads as a fn returning `Int | Int`, and `x: Int | () ->
    Int` reports "found `Int | () -> Int`", and `(() -> Int)?`
    reports `() -> Int?` (`T | None` prints as `T?`), a fn returning `Int?`.
    Repro, under `salvo analyze`:
    ```salvo
    fn g(x: Int | () -> Int, y: (() -> Int) | Int) -> None {
        let z: Str = x
        let w: Str = y
    }
    ```
    The printer's rule
    ([ast-print]) is the fix: a fn type arm, and a union or a fn type under
    `?`, in parentheses.
  * **DECISION: an order the printer does not keep** (found by stage H; the
    tree does not record it, so the output check passes): a fn's
    deduction clause prints before an implicit's (`=>[add] dest: Mut, !elem
    => !dest, it: Mut, f` became `=> !dest, it: Mut, f =>[add] dest: Mut,
    !elem` in `seq.sv`'s `map_to` and `filter_to`). Keep the canonical
    form, or record the written order in the tree as the literals'
    spellings are. (A deduction entry's `+Q` before its kept claims and a
    handler's brackets were decided 2026-11-12, COMPLETED.md.)
  * **Spellings not kept yet** [lit-spelling]: a literal type's
    (`InRange(-1_000, 5)`, `x is "a\'b"`: `TypeLit` and the `is` chain's
    type-ref name hold the value only) and a compile-time expression's
    literals (`[if n == 1_000]`: `CompExpr::Int`, `Char`, `Str`). Both print
    in the printer's spelling, which parses to the same value; giving them a
    spelling is the same field the expression literals have.
- **DECISION: the agent's calls inside the spacing rule's second round, to
  confirm** (built 2026-11-12, COMPLETED.md's entry of that day): (1) the
  `<` slip is its own id, `syntax-space:before-type-args`, beside
  `before-args`; (2) `replyto!` is a form whose suffix is part of the name,
  like the ones the user listed (`replyto ! k(…)` was accepted; now
  `inside-name`, read as the form); `as!` and `as?` were too, and are
  `inside-operator` since the operator rule below; (3) a slotless
  qualifier's type arguments are counted
  (`qual-value-arg:partial-type-args`, or `qual-value-arg:no-type-args`
  for one that declares none), and a type with no fn slots given a `(…)`
  block is `qual-depend:no-value-args`; (4) a bare dependent qualifier in
  a type (`InRange Int`) is refused as an unfilled one is.
- **Members on one line** (left by [stmt-line], 2026-11-11): a statement,
  and a module's or a namespace's declaration, now starts on its own line,
  but a declaration's member lists are separate loops (an effect's, a
  handler's, a struct's, a qualifier's, a platform type's, a `fns`
  group's) and still accept `handler H for E { fn a() {…} fn b() {…} }`.
  Refusing it is `Parser::end_of_line` in each of those loops, minding the
  comma-separated field lists that legitimately share a line.
- **Where it does not run**: 5 of
  the corpus's 6 files do not check (it is the parser's corpus of
  language-page examples: unknown effects, missing type arguments, an
  `intrinsic` outside std), so the round trip runs on `structs.sv` alone,
  which the checker accepts (its use-after-move errors are the IR's
  analyses, which the round trip does not run).

### 0ax — Names still read program-wide (the pipeline record C1.1, 2026-10-29)

C1.1 moved the last program-wide lookups of a *written* name to keys. One
remains, a design question rather than a lookup to swap (the IR's
`member_ref_by_name` went with "Record what each call is in one table", and
qualifiers took keys 2026-10-31, [qual-identity]):

- **Two claims of one name read alike in a diagnostic** (left by
  [qual-identity], 2026-10-31): a program's `NonEmpty for List<T>` beside
  std's generic one gives "no matching overload for `need(Mut NonEmpty
  List<Int>)`" where the argument holds std's `NonEmpty` and `need` wants the
  program's. The hover already writes the keyed one `Name@module`; a
  diagnostic could do the same where two keys of one name meet in it.
  `tests/check/qualifiers/qualifiers.sv` holds the repro.
- **Deadlock's inputs name handlers and tasks by written name**
  (`waitfor_sites`, `handler_constructs`, `actor_gates`, `actor_sends`,
  `task_mints`, the graph's node names): two modules' handlers of one name
  are one node. Stage E1 rebuilds those inputs as per-declaration summaries,
  which is where they take ids.

C1.2 and C1.3 (2026-10-29) bound every written type-position and
value-position name where it is written [name-table]. What still goes through
the checker's own scopes:

- **Locals, by name.** The checker's `LocalVar` frames are keyed by name and
  its flow state (narrowing, fate links, captures) follows them; resolution's
  binding for each read is checked against them in a debug build. Stamped
  copies no longer need it (the pipeline record C3.2 made them scopes, 2026-10-30);
  reading by binding is now D2's, when the checker writes the typed form.
- **Unresolved-name diagnostics**, type and value. The checker reports them
  at declaration sites and positions it validates; a complete walk reaches
  more positions (C1.2's differential: group arguments like `: Ordered<self>`,
  names in patterns, value blocks), and a value name's verdict needs what
  only the checker knows: the effects available in the body (members reach
  it through the effect list, an alias or a prerequisite), the handler's own
  `send` members, a façade's confined state. Moving them means stating each
  position first; not scheduled. A qualifier's
declaration is still found as the *first* of its name's overload set where a
subject is not in hand (`written_qual_decl`, `qual_decl`): the generics and
`comptime` flag of a name declared over several subjects are read off
whichever comes first.

### 0an — The `for` header's calls apply no argument contract (B3.3d, 2026-10-28)

Recorded, not a decision: the `next`/`iter` a `for` names are resolved,
ranked, filled and recorded as calls, but what a call does to its argument
places (consumption, the `Mut` mutation of a root, removal sets, derived
links, temporary-view checks) is not applied at them — driving keeps its own
rules for the subject ([iter-drive-in-place], [proj-type], [iter-for-elem-write]).
They agree on every program the suite checks (the differential); folding the
loop's rules into the call's contract would make the header a written
`let it = Mut e; loop { when next(it) … }` (the pipeline record §II.6), and belongs to
the typed partial IR (Stage D).

### 0e — Deferred wakes (recorded 2026-10-03, DECISION, needs a design session)

**What it is.** When a message makes an actor runnable, the scheduler unparks
an idle worker of the actor's pool (an *immediate* wake, today's behaviour).
A *deferred* wake skips that when the sender is itself an activation on the
same pool: the enqueue only counts the item, and when the activation
finishes, its own thread takes one item and wakes one idle worker for each
further one. Measured 2026-10-03 on ping-pong (two actors on one 2-thread
pool, 10⁶ round trips): Rust about 450 → 290 ms, Kotlin about 500 → 300 ms.
With immediate wakes the sender's thread and the woken one race for the one
item, so every message tends to cross threads and pay a park and an unpark.
Fan-out from one actor keeps its parallelism (the wakes happen at the
activation's end).

**The cost.** An activation that sends to its own pool and then blocks
outside a `waitfor` (a slow synchronous platform call) holds that work until
it returns, though a worker is idle; and if it blocks on something only that
work would produce, through host code, it hangs. Salvo code cannot build that
cycle, since its waits go through `waitfor`, which serves the pool.

**Why it was not taken** (user decision 2026-10-03): the scheduling an actor
gets would then depend on which pool it was placed on, which is decided
elsewhere (`spawn … on p`), so the semantics would be hidden from the actor's
implementation. Built, measured, and reverted to immediate wakes.

**The suggestion to evaluate:** deferred wakes, flushed before blocking. The
emitter knows every call to a platform fn or platform handler member; inside
an activation it emits a `flush_wakes()` before each (a no-op when nothing is
deferred), so pure Salvo work keeps the gain and a host call never holds work
back. Open questions for the session: whether a hidden scheduling difference
remains (an activation spinning in pure Salvo for a long time still delays
the work), whether the rule can be stated so an actor author can reason about
it, and the alternative of Go-style timed affinity (wake at once, but a woken
thread leaves the item alone for a few microseconds so its sender can take
it).

### 2 — What the network sequence left (complete 2026-09-27)

COMPLETED.md's log has one entry per step ("The network sequence, step ①" …
"step ⑧"). What the sequence left behind, by step — each a leftover, none a
blocker:

- **① wire/transport**: `delay(node, d)` on `MemNetwork`; a `.test.sv` annex
  for `net` (test bodies have no `spawn`); the multi-face stateful monitor gap,
  which is why the double is two pieces.
- **② codecs**: keyed containers have no wire form; a generic `T` is refused at
  `encode`; Kotlin tuples past `Triple` have no codec.
- **③ routable addrs**: several remote senders may over-subscribe a mailbox by
  one each (the initial grant is "at least one"); a malformed remote answer is
  dropped silently.
- **④ node groups**: the partition/unreachable policy for gossip (a failed
  `deliver` → `left(n, "unreachable")`); the shared secret/TLS half of N-6 at
  the handshake; `HeartbeatNodeGroup` over a `Ddb` platform handler as the
  interop example.
- **⑥ claims** (2026-11-05, replacing `any`): a lambda whose expected fn
  type names an effect sees it with no claims (a fn type carries none), so a
  lambda body cannot call a callee asking for a claim even where the scope
  around it could; a `with` clause item's claims are not checked against the
  dependency it satisfies (a scope-resolved dependency's are).
- **Qualifier implication, second stage** (decided shape, the routes record §12):
  implication through a slot's type, `qualifier Idx(c: NonEmpty C) for Int`
  — a claim on the `Int` implying one on the slot's value — with dependent
  stripping both ways ([qual-depend]): mutating `c` drops the implied fact,
  and dropping `NonEmpty` from `c` drops the `Idx`. The same-subject stage
  is built ([qual-imply], 2026-11-05). Recorded gaps of that stage: a
  handle's claims are covariant inside a type argument (`claims_drop`), so
  a `Mut List<eff[Ordered R]>` passed as `Mut List<eff[R]>` may be given a
  bare handle that is later read back as `Ordered`; and a constructor `as
  Q` is trusted for what `Q` implies, as for `Q`.
- **⑦ picks**: consistent hashing for `Sharded` (today `key mod n` over the
  ordered view, so a join reshuffles most keys); the `ShardKeyOrdered` claim
  for a program relying on `Sharded`'s per-key ordering is piece (d) of
  the routes record; a router over a group whose replica is on another node sees an
  empty view and waits. **The deadlock graph does not see through a generic
  router** (2026-11-05, the routes record (c)): the derived route's graph rows went
  with it, so a `Sharded(group)` is an ordinary handler node whose `send`
  to the members is not an edge; a wait cycle closing through a router and
  back is missed. Remedy: an edge from a handler whose `sent` `send`s
  to an `eff[ActorGroup<E>]` parameter onto `E`'s spawned handlers, the way
  the route rows did. Two instances of an
  erased effect (`Pick<A>`, `Pick<B>`) cannot share a scope — a function per
  policy is the pattern, and lifting it means keeping a phantom on the erased
  trait plus a marker type per effect on the Rust side.
- **the tidy-up (2026-09-27)**: a mixed handler has no `init` block yet. The mixed servant / private-member unification
  (below) is unchanged.
- **⑧ the example**: `examples/cluster/` ships an election by host order behind
  `Leader`, not Raft. **Raft as a flagship example is still to be written** —
  terms, votes, heartbeats over `Timer`, a replicated log — and wants a
  deterministic clock across nodes first (virtual time is per process today,
  and messages between virtual nodes run on other threads).

Both groups stay **actors until the sugar pass** (section 13), which thereby
gains two concrete targets: `members()` as a plain read (the answering stub)
and `replyto` onto another actor's member (the remote mint). Recorded gap: the
deadlock graph is per program, so a wait cycle closing through a handler in
*another* program of the same node group is invisible — the same shape as the
"over types, not instances" gap, same deferred remedy.

### 2c — After `protocol<E>`: fused emission back, effect variables' rest, `decode` as an implicit

The `actor_group`-over-`?protocol` round (COMPLETED.md, 2026-09-28 evening)
left three follow-ups the user has asked for, in this order.

- **Revisit fused effect emission** (user, 2026-09-28: "I'm happy to revisit
  the effect fusion — I personally find it more readable — but after the
  `protocol<E>` work"). One shape for effects chose one handle parameter per effect over the
  fused `__fx` value for uniformity while the shapes were being settled; with
  the handle keyed on statefulness and named after the effect, the question
  is whether a fn declaring `[A, B]` should take one fused parameter again,
  and what that does to claims [effect-claim], forwarding into spawns, and the deadlock
  graph. The shapes that were deleted, and why, are in COMPLETED.md's
  "One shape for effects" entry — read it before redesigning. Decided apart
  from effect variables (user decision 2026-10-30): their pack exists only at
  a variable's own parameter, so either outcome works with it. **DECISION**
  on the shape before code.
- **Effect variables, the rest** — built (COMPLETED.md, 2026-10-30): `[E]`
  on fns, structs and `fns` groups, std's callbacks, the lazy adaptors,
  `array_by`, and the iteration groups (effectful iterators drive every
  combinator). The
  private ordering primitives (`sort_by`, `insert_sorted_by`,
  `search_sorted_by`) are fed implicits only, and test's `trapped_by` its own
  lambda: none needs one. `Ordered`, `Eq`, `Hashed` and `ToStr` declare no
  variable (a hash or a comparison that performs effects is not wanted);
  `map_to`/`filter_to` stay pure. A `by` obligation's arguments are all
  `self`, so it cannot write a row (`Loud<self, [Console]> by derive` is
  `obligation-by:group-arg-not-self`); allowing a row there is open, with no
  user yet. Left:
  1. **A generic struct's fn field called at a concrete type fails rustc**
     (found 2026-10-30, not an effect-variable defect): the stored fn renders
     `Arc<dyn Fn(&T) -> T>` (a type variable is never known to be `Copy`,
     [rs-fn-param-convention]), and a call at `T = Int` passes the value
     (`__callee_1(b.v)`, E0308; rustc suggests `&b.v`). Repro: `struct
     Boxed<T> { v: T, run: (x: T) -> T }`, `fn fire(b: Boxed<Int>) -> Int =>
     b { return b.run(b.v) }`, called with `Boxed<Int> { v: 3, run: (x) -> x
     * 2 }`; Kotlin prints `6`.
  2. **Building an array in a generic body fails on Kotlin**: `array_of(a,
     b)` and `array_by(n, f)` with element type `T` emit `arrayOf<T>(…)` /
     `Array<T>(n) { … }`, and kotlinc refuses both ("cannot use 'T' as
     reified type parameter"). Repro: `fn pair<T>(a: T, b: T) -> Array<T> => !a,
     !b { return array_of(a, b) }`, or `fn mk<T, [E]>(n: Int, f: (x: Int)
     [E] -> T) -> Array<T> => f { return array_by(n, f) }`, called at `Int`;
     Rust runs both. Erasing (`arrayOf<Any?>(…) as Array<T>`) compiles but
     throws `ClassCastException` at a concrete caller, so the fix is a
     Salvo diagnostic (an array built at an opaque element type) — or the
     array lowering a boxed one on Kotlin. There is no list-to-array
     conversion (user decision 2026-10-30): `array_by` taking an effect
     variable covered what it was wanted for.
  3. **An actor effect back out of `eff[E]`** is refused
     (`effect-var:actor-handle`): a returned `eff[E]`, a struct's `eff[E]`
     field read. Going in is converted (2026-10-30). The way out needs an
     address from an actor's instance, which the stub holds but nothing
     reads back.
  4. **A throw through a variable** is refused (`effect-var:throw`). Lifting
     it needs a generic "may throw" answer on Rust ([rs-throw-controlflow]);
     the user saw no gain in a `[E canbe Throw]` over a written `Throw<X>`
     (2026-10-30), which works, a generic `X` included (2026-10-30).
  5. **A pure fn value without a wrapper** — held until it bites (user
     decision 2026-10-30, option (a)). What is wrapped: a value that is not
     a lambda — a named fn, a fn parameter, a field, a call's result — that
     performs fewer effects than the slot it fills: a pure `double` where
     `E` binds nothing, and equally a pure `double` sharing `E` with a
     lambda that prints (it gets a `Console`-taking adapter). The callee
     calls it with its pack first, so the IR's pack adapter takes the pack
     and drops it. A lambda is not wrapped (it takes the pack as an unused
     parameter, `__leff0`). With effectful implicits, a pure iterator's
     `next` filling `?Next<It, T, [E]>` is such a value: Rust already wraps
     every implicit in a closure, Kotlin's `::next` becomes an adapter, one
     extra direct call per element. The options weighed:
     - **(a) Keep the wrapper** (chosen). No new machinery.
     - **(b) A pure instantiation**: emit, beside a fn generic over `E`, a
       copy at `E = []` with the pack parameter and the callbacks' pack
       arguments removed. It removes the adapter only where the whole
       variable binds nothing, so a pure iterator beside an effectful `f`
       keeps it unless the implicit has its own variable (`?Next<It, T,
       [F]>`, up to four copies per combinator). Costs: a copy of every
       effect-polymorphic fn some caller uses purely, transitively, and a
       rule for fn *values* of such fns (`let m = map`) and for structs
       (`Mapping<…, []>`'s stored `f` would change type with the binding).
     - **(c) Move the pack last**: does not help — a pure fn of arity n is
       still not a fn of arity n + 1 on either backend.
     - **(d) Erase an empty pack in the emitters only**: a variable bound
       to `[]` still has its slot in the callee's signature; not separable
       from (b).
     The way out if profiling finds the adapter in a hot loop: (b), with a
     separate variable for the implicit.
- **`decode<T>` as an implicit** — scheduled with §0j step 9: codecs become
  comptime Salvo fns, and the stamped codec is this implicit. The reasoning
  stands — the other intrinsic whose lowering reads
  its type argument, and the same shape as `?hash`/`?eq`: `?decode: (Bytes)
  -> T?` filled by the compiler-derived codec at the concrete call. Worth it
  beyond surface area: today `decode` in a generic body is refused by the
  *emitter* ("needs a concrete type argument"), a [backend-never-wrong] soft
  spot; as an implicit it becomes ordinary colouring ("add `?decode` to your
  signature"), and Kotlin — which cannot monomorphize — gets the codec passed
  in, which is its honest lowering anyway. After it, no user-visible
  intrinsic reads a type argument.

### Messages over several protocols: generic routers and `show` (designed 2026-11-05, not built)

The plain case is built: a handler of several faces takes them with a
`sent` each, or with one `sent(m: message[A, B])` [actor-sent].
What is designed and left, with logging as the motivating example:

```salvo
handler Logging<[E]>(inner: eff[E], ?show: (m: message[E]) -> Str) [Console] for E {
    mailbox { capacity: 32 }
    send fn sent(m: message[E]) => !m {
        println("-> ${show(m)}")
        send(inner, m)
    }
}

import std.log
fn show(m: message[Inventory, Payments]) [] -> Str => m by log    // "Payments.Charge { cents: 300 }"

use Logging(eff[inv, pay])     // E = [Inventory, Payments]: serves both, logs both
```

The plan, each step usable once it lands:

1. **A message `send` to a handle of several effects**: `send(eff[inv,
   pay], m)` switches over `m`'s arms and sends each through the handle of
   its arm's effect (`handle_leaves`); today the program narrows and sends
   per face itself.
2. **`message[E]` over an effect variable** standing for a set of effects:
   the union of each one's messages, as `message[A, B]` is for effects
   written out (built 2026-11-05).
3. **Generic handlers over a set of protocols**: `handler H<[E]>(…) for E`,
   a face that is an effect variable, serving every effect of the set; IR
   Phase 0 builds one per set it is used at (`Logging__Inventory_Payments`),
   the set read off the handle as an `eff[E]` parameter's is. The
   single-protocol `handler H<E>(…) for E` stays.
4. **Describing a message from a generic body**: the implicit `?show` found
   at the `use`, stamped per protocol or set by a std comptime template (as
   `Sharded`'s `?key` is by `std.net.shard`), a `Reply` field shown as
   `reply`; no compiler knowledge. Rejected: arms deriving `to_str`, which
   makes the compiler declare an obligation on its generated structs and
   still needs an implicit over `message[E]` in the generic body.
   **DECISION**: whether std ships the template (`std.log`?) and a
   `Logging` handler.

Recorded with it: a variable face beside fixed ones (`for E, Admin`) is
refused at first; logging the *answers* (minting a reply of the router's
own, sending it on, relaying the answer) is writable by hand with `replyto`
and not generically — later.

### Messages: a loose end of the routes work (2026-11-05)

- **A generic fn's message `send` is refused late.** `fn relay<E>(to:
  eff[E], m: message[E]) => send(to, m)` checks clean and is refused by the
  backends as an unsupported IR node (no protocol to switch on); the checker
  could say it at the call, naming a handler `for E` as the way.


- **Unmeasured: a message value per send.** A `sent` handler builds the
  arm before its body runs (IR Phase 1c), where a written send member does
  not; probably small beside the mailbox's own enum, never measured.

### 2c — Comptime, the rest of the decided design (first slice built 2026-09-28; round 8 built 2026-09-29)

Seven rounds of user decisions (2026-09-28; COMPLETED.md's log, "Comptime, first
slice") and the first slice built the
same day: `comptime fn` with `<T is Struct>`/`<T is Union>` bounds and concrete comptime fns,
`by X` on obligation clauses (structs and `type` declarations) and on fn
declarations, `[for …]`/`[if …]`/`[when …]` (kinds `struct`, `union`,
`tuple`, `fn`, `opaque` = `basic` | `generic`), `v.[field]`, `[field]:` in a
literal, `refuse!`, `T.name`/`field.name`/`field.type`/`field.index`/
`field.first`/`field.last`, `std.core.auto` with `cmp`/`eq`/`hash`/`to_str` for
structs and unions, `auto` deleted, [interp-struct] made opt-in. Round 8
(2026-09-29) respelled it — `comptime fn/struct/type`, `<T is Struct>`,
bracketed heads, `refuse!(…)` — declared the model in `std.core.comptime` as
compile-time-only structs with `Type` a union the kind `when` dispatches over,
and added hover inside comptime fn bodies. What the decided design still owes,
in build order:

- **Comptime helpers written in Salvo, and ordinary fns at compile time**
  (the routes record §11 tiers (ii) and (iii); user decision 2026-11-05: heads start
  limited to tier (i), the `comptime intrinsic fn`s of `std.core.comptime`,
  [comptime-eval-fns]). Tier (ii): a `comptime fn` over model types,
  evaluated by the evaluator and never emitted. **DECISION**: how a helper
  is told apart from an expanded-in-place `comptime fn` (which becomes an
  ordinary fn): "a comptime fn whose signature mentions a model type is a
  helper" (one rule, since model types are refused in ordinary positions;
  recommended) or a spelling of its own. Recursion would need a fuel limit or
  an acyclic call graph. Tier (iii): any ordinary fn in a head needs the
  checker's answer for the call and an interpreter of checked code, so a
  reordered pipeline with std's own stamping cycle broken; it is also what
  §"Constants: literal establishment" needs.

- **Tuples in comptime: what [comptime-tuple] (2026-11-09) left.**
  `Tuple.elems: List<Type>` is declared in `std.core.comptime` and was never
  built: `T.elems` is `comptime-eval:no-property` ("a `Type` has no
  `.elems`"), so `T.indices` (whose `index.type` is each element's type) is
  the one way to walk a tuple. `std.core.auto` has no `<T is Tuple>`
  templates (tuples have std identities already). The agent's calls under
  the user's design, to confirm: a `type` naming a tuple (`type Pair = (Int,
  Int)`) is a tuple target, and so is a clause on it; the bound `T` of a
  tuple has no `.name`/`.docs`/`.mutable` (refused, rather than the type's
  text); `[when index.type]` in a stamped fn is refused like `[when
  field.type]`; an `Index` has no `.name` (so `[when index.name]` is
  refused); and nothing stamps a tuple template at an ordinary call, as
  nothing does a struct one (a template's comptime call does, [comptime-call]).

- **Obligation clauses on platform types** (decided for `intrinsic type`
  2026-09-28; the collections became platform types and, per §0j, `Set`/`Map`/
  the sorted pair become Salvo structs, whose clauses are ordinary). For
  `List`: `platform type List<T> canbe Mut : Hashed<self>,
  Ordered<self>, ToStr<self>` with the container identities written **in
  Salvo** in `std.core.list` (`fn eq<T>(a: List<T>, b:
  List<T>, ?Eq<T>)`), the scalars keeping their `intrinsic fn`s and declaring
  them (`intrinsic type Int : Ordered<self>, Hashed<self>, ToStr<self>`), and
  `ToStr<self>` on `List` rendering each element with its own `to_str`. Needs
  the relaxation above and recursive implicit resolution (section 6); it is
  §0j step 8. Until
  then the **interim** structural `cmp`/`eq`/`hash` intrinsics over `List` and
  2-/3-tuples in std stand in — they relaxed the recorded "tuple key
  refused by name" limitation on both backends, and an element struct's *own*
  `cmp` is still not consulted inside a list (the Rust backend keeps
  `Hash`/`Ord` derives on structs that have the functions for exactly this).
  Landing it deletes those intrinsics and the conditional derives, which is
  what makes §0j's host-equality rule hold.
- **`by` at a call** (ROADMAP §2c, decided in outline; **DECISIONS** open):
  `Mut Set(hash by auto, eq by auto)` stamps the implicit at the type the call
  binds — a third `by` site, emitted in the calling module once per (comptime
  fn, type), paired by [implicit-with], printed as the stamped root.
  Researched 2026-10-20 (user: research only, not built — COMPLETED.md's
  2026-10-20 comptime entry, design record): today's equivalent is one line
  (`fn my_hash(p: P) -> Long by hash@auto`, then `hash = my_hash`), and
  tuples already have identities in std (`std.core.basic`, `std.core.compare`)
  since 2026-10-06, so the
  feature is a convenience. The decisions it would need:
  1. **The identity it carries into a type.** Identities are names
     (`FnId { name, at }`) compared and printed by name, and a binder later
     calls through whatever the name resolves to in the *reading* module —
     a call-site stamp has no importable name. Options: `hash@auto` (a
     template, not callable), `hash@P` (wrong once `P` has its own), a new
     identity keyed by (comptime fn, type), or a mangled name. Whether
     `Set(hash by auto)` equals `Set(hash = my_hash)` with `my_hash` itself
     `by hash@auto`; whether two modules' stamps of one (fn, type) are one
     identity (only sound if both resolve each field's `hash` alike, and
     [implicit-resolve] is per-module); how a receiving module calls it
     (re-stamp per module, a global synthetic module, carry a declaration
     key, or forbid crossing modules). An identity now names its declaring
     module and resolves there (2026-10-20, [cmp-carry]), which answers the
     receiving-module question for named fns; a call-site stamp has no
     declaring module of its own yet.
  2. **Where the stamp lives**, kept out of the calling module's overload
     set (or it becomes the default `?hash` and collides with a
     hand-written `hash(P)`), its export, and whether it is refused beside an
     existing `hash@P`.
  3. **When it is stamped**: the expansion runs before resolution and knows
     no call-site types. A checker-driven second round (std cache and LSP
     seams), a required written type (`Mut Set<P>(hash by auto)`), or that
     desugared to a hidden `fn … by hash@auto` (the cheapest).
  4. **Generic and non-struct targets**: a `<T is Tuple>` template exists
     since 2026-11-09 [comptime-tuple], stamped through a `fn … by`
     declaration at the tuple type, or from inside another template by a
     comptime call [comptime-call], whose hidden fn (generated name, outside
     every overload set, memoized per (template, type) in the stamping
     module) is a precedent for decision 2; a generic
     struct's stamp fits a keyed slot since 2026-10-20, so a generic stamp
     at a call is a real option.
  5. **[implicit-with] pairing**: whether "stamped" is a source of its own,
     or a group spelling (`Hashed by auto`) fills the whole group at once.
  6. **Typed overrides first**: a callee with two same-named implicits makes
     a bare `hash by auto` ambiguous; and whether it applies at the top level
     only or down a resolution chain (the tree identity of §6).
  7. Printing, diagnostics inside the stamp reported at the call, LSP
     hover/go-to on `auto`, and emission once per (fn, type, module).
- **Typed implicit overrides** (ROADMAP §2c, decided): `to_str(xs,
  to_str: (Person) -> Str = short_name)` — an override keyed by name *and type*,
  consumed at whichever level of a resolution chain it fits (unused: error),
  also the spelling for two same-named implicits at different types; makes the
  carried identity a **tree** printed only where a level is not the canonical
  default (section 6's decision 3). Needs section 6.
- **The `json` module** (`Json` union per SERDE.md SD-1, `to_json`/`from_json`
  comptime fns spelled `by json`, tag rules per SD-4) — waits on SERDE.md's SD-1 and
  SD-4 decisions and on section 6 for container fields.

Known and recorded: two `to_str` overloads that both fit a *narrowed* value
(`to_str(Manual)` beside a stamped `to_str(Source)` where `value: Source` is
narrowed to `Manual`) make `${value}` ambiguous at the interpolation while
`to_str(value)` resolves by [fn-overload-rank]; the comptime fn bodies therefore call
`to_str@[site](value)` rather than interpolating an arm. Pre-existing
[implicit-resolve] locality, not a comptime defect.

**Left by the pipeline record step 6's scoped lookups (2026-10-20).** The expansion
resolves the unstamped program and reads each name through the scope of the
file that wrote it (C3.3a, 2026-10-30, which retired the program-wide
ladder); these stay open:

- **A renamed root** (`import geo.Pt as GPt`, then `[for f in GPt.fields]`)
  is still refused: the world's tables are keyed by declared name, and the
  root test is `contains_key`. Wants the alias → declaration mapping kept in
  the per-file names.
- **The fn reading of `by f` ignores visibility**: a private comptime fn of
  an unimported module is found.
- **`generic_needs` and `group_for` hard-code** member → group
  (`cmp` → `Ordered`, …).
- **Defect, found writing the tests**: `type T = Str | Int : ToStr<self> by
  auto` warns "this code is unreachable" in the stamped `to_str` — `std.core.auto`'s
  union template ends in `return ""` after an exhaustive `[when value]`.
- **The signature/body split** (the pipeline record §5: `by` declares the member
  signatures in 02-resolve-03, bodies stamped in 02-resolve-04) waits on step
  8's stable ids and declaration-relative spans; a stamped member already has
  the signature it is declared with (built 2026-10-14, COMPLETED.md). Left
  beside it: a written `fn … by X` at a generic **`type`** (a union, or an
  alias of a tuple: `fn to_json<A>(t: Opt<A>, ?to_json: (A) -> Str) by
  to_json`) is still refused, `comptime-generic:generic-type-target`, since
  `arms_of_type` reads a union's arms off its declaration without
  substituting the written arguments (a generic struct's fields are
  substituted; a written tuple at the declaration's own parameters and a
  generic struct stamp since 2026-11-09, with the implicits the declaration
  writes, COMPLETED.md); and `Stamper::member_decl` clears a
  group member's own type parameters (no std group has a generic member, and
  no template for one could be written yet).

### 2d — Fix alongside the `lib/std/args` work: defects found 2026-10-20

Found while designing and building `lib/std/args` (COMPLETED.md, "Design record:
command-line parsing") and the `[if]` scoping fix; the user asked
(2026-10-20) for each to be fixed **in general**, not only where the args
design touches it, and scheduled **alongside the planned `lib/std/args` derive
and comptime work**. None is a decision except where marked. Each was
reproduced in a scratch project; the repros are below.

- **6.** **`?:` on an optional literal union picks one literal (DECISION).** Found
   2026-10-20 building 1.7. The positional pick keeps the subject's first
   *declared* arm [op-elvis], so `parse_output(s) ?: "text"` with
   `parse_output: (Str) -> ("json" | "text")?` picks `"json"` alone and leaves
   `"text" | None` to the right side. But the literals are one runtime arm
   [type-union-arm-identity], so no runtime test can tell `"json"` from `"text"`
   without comparing values, and the right side's `"text"` is typed `Str`
   (the expected type is not passed to it), so the join is `"json" | Str`:
   `let o = Opts { output: parse_output("json") ?: "text" }` is refused with
   "a value of type `"json"` matches multiple arms of `"json" | Str`".
   Repro: that program, with `struct Opts { output: "json" | "text" =
   "text" }`. Options: (a) the pick keeps a **base's literals together**, as
   the runtime arm does (`"json" | "text"` picked, `None` left) — the
   reading the derive needs; (b) keep the declared-arm pick and add a value
   test for a literal arm. Also: pass the expected type to the right side,
   so a literal there is a literal of the union. Recommendation: (a), plus
   the expected type. Until decided, the derive narrows with `!is None`.

- **7.** **A generic caller and callee sharing a type parameter's name misinfer a
   forwarded implicit.** Found 2026-10-20 building `Errs` (1.10). Repro:
   `fn g2<E>(a: NonEmpty List<E>, ?copy: (v: E) -> E) [] -> NonEmpty List<E>
   => !a { return a }` and `fn h2<E>(x: NonEmpty List<E>, ?copy: (v: E) ->
   E) [] -> NonEmpty List<E> => !x { return g2(x) }`: "expected return type
   `NonEmpty List<E>`, found `NonEmpty List<proj ?>`". Renaming `g2`'s
   parameter to `X` compiles. [implicit-infer]'s `learn_from_implicits_once`
   treats the caller's `Var("E")` as the callee's unbound `E` and learns it
   from a visible `copy` instead of the forwarded `?copy`. Fix: substitute
   the callee's generics apart from the caller's before inference, or learn
   from a forwarded own implicit first. `std.core.result`'s `joined` names its
   parameter `X` until then.

- **8.** **A written key differs under the CLI build** (left by
   [type-identity], 2026-10-20), **unexplained**: with the
   wire predicates reading keys through `Checked::written_key`, the CLI
   build (`salvo compile` of `examples/time`, embedded std) judged runtime's
   `WaiterMint { token: Token }` by `args.lex`'s `Token`, while the
   in-process build from disk (`every_examples_checked_in_kotlin_is_current`)
   judged it right. So for that reference `written_key` returned the written
   name under the CLI. Suspects: the std cache seeding `Checked` from
   another tree (address miss), and the by-span fallback
   (`type_ref_span_keys`), keyed by span and name but not file, which drops
   an entry two references disagree on. Emitters read `written_key`, so a
   clashing name in emitted code may be affected the same way. Repro: route
   `wire::approx_ty`'s key through `ctx.checked.written_key` and compile
   `examples/time`.

- **9.** **`?: unreachable!(…)` is not the old `!`** (left by [assert-op],
   2026-10-20): it keeps the subject's **first** value arm,
   where `!` kept every non-`None` arm, so on a union with several value arms
   (`A | B | None`) it is not the old assertion; such sites narrow with
   `assert!(x !is None)` instead. A single expression form that drops only
   `None` does not exist, deliberately (user decision 2026-10-20).

- **9e.** **A general `state` effect (DECISION, to design).** Found 2026-10-20 while
   designing named iterator state (the pipeline record 4.1, "The general form"): a
   `state` statement that brings a struct into scope for the rest of a block,
   like `use` (`state Cursor { src: text, at: 0 }`), and `[state S]` on a fn
   that needs a caller's state, read bare as a step body reads its own.
   Uses: helpers of an `iter fn`'s step, helpers of a handler's members, and
   threading a cursor or machine (a parser), the classic state effect (Koka's
   `state<s>`, Haskell's `State s`). Open: two states of one type in scope
   (refused, as [effect-use-no-dup]); a lambda reaching a state (its type carries
   `[state S]`); states and actors (not shareable); reading the final state
   after the block. The named `iter fn` and handler states (built 2026-10-20,
   [iter-fn] [handler-state-name]; `HandlerDecl.state_name` is recorded and unread)
   are written so that this can extend them.

- **10.** **Template code meets the stamping file's rules** (left by
    [comptime-hygiene]): the same-file and same-module rules a stamped body may meet inside
    template code — [struct-opaque] field access on a template-private
    struct, the `own_qualifiers` constructor rule, the [linear-group]
    same-file discharger — still key on the stamping file, so a derive's
    private *types* would be refused there; `args` keeps its types exported.
    `refine` (refinements per file) and `reach` read the site file's scope.

- **14.** **Kotlin types the emitter writes bare** (left by
    [kt-stdlib-qualified], 2026-10-20): the Kotlin *types* the
    emitter writes bare (`String`, `Int`, `Long`, `Boolean`, `Unit`,
    `MutableList`, `StringBuilder`, `AssertionError`) can be shadowed the same
    way by a program's `struct String` in the same package. Untested; most
    shapes would be a kotlinc error rather than wrong code, but that is not
    established. Qualify them (`kotlin.String`, …) or reserve the names.

### 3 — Recorded: the restrictive reading of a fn-typed slot's lend

Both defects of the 2026-09-25 round are closed — a bare generic struct literal
now determines its type arguments [struct-literal-arg], and a fn-typed slot whose
return is opaque now **infers** its lend [proj-infer-fn-type] (both 2026-09-26,
COMPLETED.md's log).

What the second one left open, deliberately, is the reading it chose *against*:

- **A slot could state that its fn does *not* lend.** `(c: C) -> Mut It` would
  then mean "the iterator must not borrow the container", and implicit resolution
  would refuse `std.core.list`'s borrowing `iter` for it — naming the candidate —
  while accepting `std.core.set`'s snapshotting one. The machinery
  is already there: resolution **already** compares a candidate's contract against
  a slot's and refuses a mismatch (probed 2026-09-26: a keep/consume mismatch is
  reported with both remedies named), so adding the lend to that comparison is
  small.
- **Why it was not taken**: the restrictive reading buys nothing observable
  today. The two things it would protect — mutating or consuming the container
  while the iterator is live, and the iterator outliving the container — are both accepted
  under *either* reading (probed), and in a generic body there is nothing an
  opaque `C` can be done to anyway. So the restriction would have cost an
  annotation on the language's most ordinary generic-iteration signature to
  express a property nothing yet depends on.
- **The trigger for revisiting**: a program that *needs* an iterator independent of
  its container — one that stores it, returns it past the container's life, or
  sends it to another thread ([actor-sendable] refuses a borrowing iterator, so a
  task or actor taking an iterator is the likely first customer). When that appears,
  the restrictive slot becomes worth stating, and the shape is above. Note the
  matching must be **directional**: a lending slot still accepts a non-lending
  candidate, so it is subtyping on the contract rather than equality.

### 4 — What the project manifest left (built 2026-09-29)

COMPLETED.md's log has the entry. Left behind, none blocking: `salvo lock` as an explicit command was not added
(a build writes the file); the `--target` flag under `backend = "*"` is
per-backend for `run`/`test` (suffixed) and refused for `compile`; only a build
(`compile`, `run`, `test`) reconciles `salvo.lock` — `analyze` and the language
server read the manifest but never write the lock, so an editor session cannot
produce one. Dependencies between projects, parked here as out of scope, got
their first slice on 2026-09-29 ([manifest-deps]: `[dependencies]` + `[build]
modules`, `modules/aws/` consumed by its `examples/profile/`; COMPLETED.md has
the entry). **What that slice left for later**: transitive dependencies (a
dependency's own `[dependencies]` are not followed), version ranges and
resolution, a fetcher that fills `salvo_modules/` from anywhere, a dependency's
own `.svignore` and companions beyond `platform/`.

### 4b — What the first dependency left of the language (decided 2026-09-29)

`modules/aws/DESIGN.md` records the design (user decisions D1–D8 that day):
services generated from the public Smithy models by a `smithy-build` plugin
living in `modules/aws/codegen/`, wrapping aws-sdk-kotlin and aws-sdk-rust through
generated platform handlers (the `smithy-dafny` pattern), non-blocking by taking
a `Reply` and returning at once, streaming bodies through one std effect. The
module is a *user* of Salvo and must not extend the CLI. Its three
AWS-neutral extensions are built; below is what they left, and the
extensions recorded since.

- **1.** **Host dependencies of platform code** (built 2026-09-29), left: a lock
   for host versions, repositories besides Maven Central.
- **2.** **Host-completed continuations** (built 2026-09-29), left: a host reply
   to a remote-minted token (the typed wire path), and detecting a lost
   reply on Kotlin.
- **3.** **`std.stream`** (built 2026-09-29), left: the writer pair for Salvo-produced bodies a host consumes,
   asynchronous `Lines`, a consumer-only face, and `MemStreams` for a test with
   no filesystem (DESIGN §9).
- **4.** **Provider-checked stream handles** (DESIGN §9, decision 10 of 2026-09-29's
   second sitting). A `MemFs` stream handed to `HostByteSource` traps at
   runtime; the user wants the compiler to see it. Sketch to start from: a
   handle carries its **domain** as a provenance qualifier (`Host InStream`,
   `Mem InStream`), each handler declares the domain its handles live in, and
   at a `use` the effects in scope must agree on one — an error at the binding,
   not at the read. **DECISION** at implementation time: qualifier vs. a type
   parameter on the effect vs. a property of the handler declaration, and how a
   program that legitimately mixes domains says so. Not blocking §4b 1–3.
- **6.** **Handler bundles** (recorded 2026-09-29, **DECISION**, not scheduled). A
   production composition root binds a whole collection of handlers, and the
   stream layering makes even a host filesystem four lines (`use
   HostRawStreams()`, `use DefaultStreams()`, `use HostRawFs()`, `use
   DefaultFs()`). A named bundle — one declaration that binds several handlers
   in dependency order — would make that one `use`. First customer: streams +
   fs; the shape (a declaration form, a fn that `use`s, how a bundle composes
   with `with` and interception) is the user's call when it is picked up.
- **7.** **Program end on the JVM** (found 2026-09-30, **DECISION**: to be designed
   fully before building). A Rust program ends when `main` returns; a Kotlin
   program ends when the JVM's last non-daemon thread does, so a host library
   holding one keeps the process alive after `main` — OkHttp, under
   aws-sdk-kotlin, for 60s after its last call. The stopgap is in the aws glue
   (`salvoCloseWhenMainEnds`: a daemon thread joins `main` and closes the SDK
   client). The general fix is the Kotlin runtime ending the process when the
   Salvo program is done (`exitProcess` after `main`). To settle: what "done"
   means when actors, spawned pools or host-completed replies are still
   outstanding (today's rule on each backend, and whether the two agree);
   whether host code gets a shutdown hook (closing clients, flushing) before
   the exit; the exit status (a fault that reached the sink, a trap); and the
   cost — every emitted `main` changes, so every golden and example tree.

Outside the compiler, the `aws` module (COMPLETED.md has its entries) left
(DESIGN §9): multipart upload for a body of unknown length, Smithy unions,
paginators and waiters, more S3 operations (buckets, listing).

### 4c — What unions of literals left (built 2026-09-30)

`Byte` literals, which need literal syntax first [type-literal].

### 5 — Consistency passes the 2026-09-26 ambiguity round left

Two narrower questions, both downstream of "refuse to choose" (COMPLETED.md's
log for the round itself).

- **A `@mod` selector for "this file's module"?** Identical-signature
  shadowing stays an ambiguity (user, 2026-09-26), and its remedy is
  `f@<this module's path>(…)`, and there is no shorthand — `@mod` does not
  exist, and `@mod`/`@import` as *rung* keywords were rejected 2026-09-07
  because they ask the reader to know which rung a name arrived on. A `@mod`
  (or `@self`) meaning **"this file's module"** is narrower than what was
  rejected: one fixed meaning, no rung to know, and it stays short where a
  module path does not (`size@orders.pricing(xs)`). Options: leave it (the path
  is explicit and greppable, and a call needing the selector is rare by
  design); add `@mod`; or add `@self`, which already means "this handler" for a
  send [actor-self-send] and would then mean two things. Recommendation: leave
  it until a real program reads badly — the trigger is narrow enough that the
  evidence may never arrive.
- **The rest of the resolution-by-position rules.** The round covered calls and
  refinements, and implicit resolution followed on 2026-10-14 (it is a call's
  rule now, COMPLETED.md). A pass over the spec should list every remaining
  resolution-by-position rule and decide each — separating *silent winners* from
  *designed shadowing* (a later `use` shadowing an earlier handler is interception
  semantics [effect-intercept], and a fn-typed local shadowing a name outright is
  the caller's explicit choice). Known still to walk the rung ladder, found
  2026-10-14: a `replyto`/mint's `send fn` target (`free_send_target`); a written
  identity's fallback when resolution cannot decide (`written_declaration`);
  and which candidate *leads* the arguments' expected types at a call (the top
  rung, [fn-overload-rank]'s "lead", a hint only).

### 6 — Recursive implicit resolution (decided 2026-09-28, partly built 2026-10-06: what is left is item 8 of 0j)

[implicit-resolve] **skips a candidate that itself needs implicits**, so
`fn eq<T>(a: List<T>, b: List<T>, ?Eq<T>)` can never be what a `Set<List<Person>>`
resolves, and the container identities have to be structural host intrinsics
(the interim ones std carried since 2026-09-28, see section 2c). The
lift has two halves: resolution — `resolve_implicit_fn_at`'s one-line skip
becomes a recursive resolution — and emission — a filled implicit that itself
needs implicits is handed its own, so `ImplicitArg::Resolved` needs nested
arguments and both backends' adapter closures pass them. The second is the
larger.

**The six decisions, all made** (user, 2026-09-28, comptime rounds 3–7;
COMPLETED.md's comptime entry holds the argument):

1. A candidate whose own implicits cannot be filled is **an error naming the
   chain** (`cmp for (Int, Foo) needs cmp for Foo: none in scope`) — never a
   silent non-candidate (SFINAE). (The "unless another candidate resolves
   fully, in which case that one wins" of 2026-09-28 is superseded: since
   2026-10-14 the candidate is chosen first, by a call's rule, and only its
   implicits are filled.)
2. **Depth cap 8**, worded "it nests more than 8 levels deep (the `cmp` for
   `?cmp: …` needs implicits of its own)", with the chain and "pass `cmp = …`
   explicitly"; a chain that needs itself is refused at once as a cycle, with
   the chain printed (the message's shape: [implicit-recursive], 2026-10-14).
3. **The carried identity is a tree** [cmp-carry], compared as one — two sets
   over `(Int, Person)` keyed by different `Person` hashes are different types —
   and **printed only where a level is not the canonical default**, so
   `Set<List<Person>>` prints bare in the ordinary case and as
   `Set<List<Person>>(hash@List(id_hash), eq@List(same_id))` when the user
   wrote the leaf. (Round 6 reversed the earlier "canonical by construction"
   choice once the typed override below could produce a non-canonical leaf.)
4. **`with` pairing propagates** [implicit-with]: `Hashed<(A, B)>` fills
   `Hashed<A>` as a pair; half a pair at any level is the existing error.
5. **std owns container identity**, in Salvo: obligation clauses on the
   platform type `List` (section 2c) and ordinary Salvo instances on the
   `Set`/`Map`/sorted platform types; the interim intrinsics and the Rust
   backend's conditional derives are deleted when it lands, and `xs == ys` on
   two `List<Person>` then consults `Person`'s declared `eq`.
6. Recursion applies **everywhere resolution runs**: calls, picks,
   interpolation's `to_str` lookup, and the copies inside a comptime fn.

Waiting on it: `Checked<T>`'s `to_str` [type-checked], `expect_eq` on a generic
container [interp-to-str], property testing's `?generate`, section 2c's
`intrinsic type` clauses, typed overrides and `json` over container fields.

### 7 — Qualifiers are droppable, then variance

- **Open defect: a qualifier dropped inside a branch that narrowed the same
  variable comes back at the branch's end** (found 2026-10-30 building
  [qual-retype], not reproduced as wrong code): `with_narrows` restores a
  narrowed root's flow type when the branch closes, whatever the branch did to
  it, so in `if x is NonEmpty { x := -Mut }` (or a call there whose clause
  drops `Mut`) `x` is `Mut` again after the `if`. Regaining a claim the value
  still has is sound for a re-typing (it writes nothing); for a call that
  mutated it, the claim it dropped is restored too. The fix is a join of the
  branch's exit state with the restored one rather than a plain restore.
- **An inferred type argument is not widened by the expected type** — found
  while building step 1(b), and the same invariance in a narrower place.
  `checked<T>(value: T)` binds `T` from the argument, so
  `checked(NotFound { … })` is a `Checked<NotFound>` and the expected
  `Checked<FsError>` does not widen it — not through a `let` annotation either
  (probed). std therefore names the argument at all 35 construction sites,
  `checked<FsError>(NotFound { … })`, which is explicit and costs a word. The
  declared-position widening that the old `FsError { kind: … }` relied on still
  works; what does not is *seeding a type variable* from the expectation. The
  keyed-container work seeds a callee's type parameters from the expected type
  already, so the machinery is there — the question is whether an expectation
  may pick a **supertype** for an inferred argument, which is the same question
  variance asks and should be answered with it. **A small DECISION**: widen
  (unify against the expectation's arms, so `checked(NotFound { … })` at a
  `Checked<FsError>` position infers `FsError`), or leave the explicit form as
  the one way and keep this recorded as intended.
- **DECISION — variance on generic parameters** (user direction 2026-09-23). A
  `List<NonEmpty List<Int>>` is not a `List<List<Int>>` today, so a constructor
  call cannot fill a plain type-argument position. The direction is `in`/`out`
  declaration-site variance as C# and Kotlin have it. What has to be decided with
  it: declaration-site or use-site (recommendation: declaration-site first,
  because std's containers are where it pays); what `Mut` does to it (a
  `Mut List<T>` cannot be covariant in `T` — the classic array-store hole — so the
  natural rule is that covariance holds only while the value is not `Mut`);
  whether qualifiers on a type argument are a **separate, narrower** rule worth
  pricing first (the case that raised this needs only `NonEmpty List<Int>` →
  `List<Int>` *inside* a type argument, which is qualifier-dropping at depth); and
  that the emitted Rust must not depend on it, since Rust has no variance.
  **Whatever is chosen must include a way to declare a type parameter
  invariant** (user, 2026-11-05): property testing's `Gen<T>` (COMPLETED.md's
  design record of property tests) relies on `Gen<Int>` and `Gen<Positive Int>` being unrelated types.
  That is what lets R-2 [fn-overload-return] accept both generators and makes
  resolution pick exactly one. A `Gen` inferred covariant would let a
  narrower generator fill a wider position, which silently tests less.
  **Projections at depth belong to the same rule** (user, 2026-11-17): with
  `T <: T in _` (a read-only projection is the wider type), a read-only
  `List<T>` used where a `List<T in _>` is read is sound, and `Mut
  List<T>` as `Mut List<T in _>` is the array-store hole; `List<T in _> <:
  List<T>` is false whatever variance is chosen (a `List<T>` gives owned
  elements away). Today [proj-type] refuses even the sound read-only case
  (`ProjBlock::Nested`: "different Rust types"), which is Rust's
  representation, not Salvo's meaning. Price it with the qualifiers-at-depth
  rule; the Rust spelling (e.g. a read-only `List<Str in _>` parameter
  generic over `Borrow<str>`) is a backend task.
- **DECISION — the mirror of [fn-kept-borrow]** (found 2026-10-14): should a fn
  whose parameter is a borrow (`fn longer(s: Str in _) -> Bool`) fit a slot
  that passes an owned value (`(Str) -> Bool`, e.g. `any(ws, longer)` over a
  `List<Str>`)? The caller would lend the value for the call, which is safe: a
  `proj` parameter cannot outlive the call, and the caller keeps ownership. On
  Rust it needs an adapter passing `&x` (the reverse of the one
  [fn-kept-borrow] uses); Kotlin needs nothing. Options: (a) allow it, for
  symmetry with [fn-kept-borrow]; (b) keep refusing it, the remedy being a
  lambda (`(s) -> longer(s)`). Agent's lean: (a).
- **Open defect: a `Map` keyed by borrows cannot be built from borrowed
  values** (noticed 2026-10-14, not investigated): building a `Map<Str in _,
  …>` from tuples whose `Str in _` component comes from a view (`("ab", h)`
  style entries over a `List<Str in _>`) is refused with "cannot store a
  projection", though a `Set<Str in _>` and a `Map<Str in _, V>`'s lookups now
  resolve their implicits ([fn-kept-borrow]). Find whether the refusal is the
  [proj-type] store rule applying where the container itself is a view (then
  the rule should let a view container store views of a source that outlives
  it), or a missing case.
- **Open defect: `SortedSet(...vs)` over a view list finds no overload**
  (noticed 2026-10-14, not investigated): spreading a `List<Str in _>` into
  `SortedSet(...)` is "no matching overload", while the same over a
  `List<Str>` works and `cmp` of `Str` now fills a `Str in _` position
  ([fn-kept-borrow]). Likely the spread constructor's element type is matched
  invariantly against `Str in _`; reproduce, then decide whether it is the
  constructor's signature or the spread's typing.

### 8 — Mutating through a union arm (DECISION)

One shape is **refused on Rust and accepted on Kotlin**, which is a divergence
closed by restriction on one side and therefore a decision rather than a resting
place:

```
fn bump(o: Ok Mut List<Int> | Err Str) [] -> None {
    if o is Ok {
        add(o, 7)          // Kotlin: mutates the caller's list
    }                      // Rust: reported — `o` is read-only here
}
```

The parameter renders `&Union2<…>` because an arm's `Mut` is not a claim about
`o`, and **nothing can ask for the `&mut`**: a written `=> o: Mut` is refused
("a deduction may preserve or drop qualifiers, not add them"). So the question is
what a `Mut` arm means for the *parameter* that carries it.

- **(a) The arm's `Mut` makes the parameter mutable.** Cost: the Rust signature
  then disagrees with the checker's contract, which still says the parameter is a
  kept read — and two arguments naming the same place, which the checker permits
  as two reads, become two `&mut` borrows and an E0499 on a program Salvo
  accepted. Teaching the fate analysis about that is the real scope.
- **(b) Admit the deduction.** Relax "may not add qualifiers" so `=> o: Mut` is
  legal when `Mut` is present on an arm, and let inference write it from the body.
  Cost: a written deduction now means "through an arm", a new reading of the
  clause; benefit: the contract stays visible in the signature, which is what
  deductions are for.
- **(c) Keep the refusal, and refuse it in the *checker*** so both backends say
  the same thing. Cost: a Kotlin program stops compiling; benefit: one story, and
  the remedy (take the payload as its own `Mut List<T>` parameter) is one line.

**Recommendation: (b)**, with (c) as the fallback. (a) is the one to avoid: it
makes the two sides of the compiler disagree about what a signature means, which
is how the original defect happened.

### 9 — Testing, beyond the MVP (decided 2026-09-23, not built)

The framework's core is built and `salvo test` runs std's own suite. What was
deliberately cut, in the order the decisions put it:

- **`context` scopes** — decided in shape (TF-9): nesting plus per-test re-run
  initialization (`use`s and `let`s that run again for every test, so no
  cross-test state is expressible), with the test's id joining the context names.
  Three sub-calls ride the implementation: statements **preamble-only**
  (recommended, error otherwise), a preamble may do **anything a test body may**,
  and a **childless context warns**. The lowering is per-test inlining, which
  makes isolation true by construction.
- **Defect: a `while` in a `try` block, in a unit body, emits invalid Rust**
  (found 2026-11-05 writing docs/language/Test-Kinds.md). Repro: a
  `comptime fn` test kind whose template is `let outcome = try { let i = 0;
  while i < times { [test.body]() ; i = i + 1 } }` — rustc rejects
  `let mut __loop_1: () = None;` (E0308). Moving the `try` inside the loop
  works.

- **LSP refactorings: what is left** (2026-11-05; items 1–4 and 11 are built,
  [lsp-quickfix]): extract function (ownership decides the parameter
  qualifiers and the effects decide the list, so the result has to be
  checked, not guessed), inline variable/function, change signature (call
  sites through `fn_refs`), conversions between equivalent forms (`if` chain
  to `when`), move declaration to another module, extract a test kind (needs
  the shared test-support tree). Known limits of what is built: organize
  imports removes nothing while the program has errors; a module rename
  refuses a module with a directory of submodules; a message arm written as
  a bare `Reserve` is renamed only where the checker records it; a missing
  `Ordered`/`Hashed` obligation fix is offered only for a struct with no
  obligation that has no `by`.

- **Spreads: tuple `(T, ...S)` and union `T | ...S`, and implicits for them**
  (punted 2026-11-09, user). What exists: the union spread in a *signature*
  (`...T | Box<C>`, [type-union-spread]); a generic fn over `T | ...S` that
  fills `?to_json: (T) -> Str, ?to_json: (S) -> Str` type-checks, and the
  recursion over the span works (two same-named implicits). What is open:
  - *Union*: the Rust emission of such a fn (the defect right below);
    `when value { is T … is S … }` over a span uses `is S` (not a `...S`
    pattern); which arm `T` takes when the union has several (any valid split
    is acceptable, but the order is unspecified).
  - *Tuple*: `(T, ...S)` splits positionally, so inference is the easy part
    (`T` is the first element, `S` the rest, a one-element rest being the bare
    type as a union span of one is). The costs are elsewhere: a tuple-tail
    value expression (`rest` of `t`, a copy per level, so O(n²), and an
    ownership question for linear elements), a rule for the one-element tail
    (a 1-tuple does not exist), and a backend representation for a generic
    tuple of unknown arity (Rust has no generic over arity, so each
    instantiation would be emitted on its own). Today's route to an
    arity-generic tuple fn is one generic overload per arity with a same-named
    implicit per element (std's `to_str`, `eq`, `cmp`, `hash`), and the
    comptime route below (a stamp at a generic tuple).

- **Comptime call: what is left** (built 2026-11-09, [comptime-call]; the
  record is COMPLETED.md's entry of that day). Not built: a hover on the
  bracketed name showing the picked template (the LSP shows nothing there).
  **Agent's calls, to confirm:** (a) the template is stamped at the type of
  the call's *first* argument; (b) retired: the call is spelled `[f(…)]`
  since 2026-11-09, so it no longer overlaps the splice call `[x](…)`; (c) the subject of a `[when
  value]` is the arm's type in that arm's copy, but a runtime `if v is X`
  narrows nothing the expansion sees, so `[f(v)]` there stamps at `v`'s
  declared type (in a union template, itself: a run-time loop); (d) the
  hidden fn's name is `__salvo_comptime_<module>_<name>_<n>`, the compiler's
  `__salvo_` prefix, which a program could spell; (e) the templates are the
  ones the file writing the call sees (a nested template's own imports),
  where a `by`'s are the stamping file's.

- **Defect: a generic `T | ...S` fn called with a nullable or nested union
  emits Rust that does not compile** (found 2026-11-05 trying the demo's
  `to_json`). It type-checks. Repro: `fn to_json<T, S>(value: T | ...S,
  ?to_json: (T) -> Str, ?to_json: (S) -> Str) -> Str { when value { is T {
  value.to_json() } is S { to_json(value) } } }` with `to_json(Str)`,
  `to_json(Int)` and `to_json(None)` overloads, called with a `Str?` and a
  `Str | Int | None`: the generic is emitted over `Union2<T, S>` while the
  caller holds an `Option<String>` / `Option<Union2<String, i32>>` (rustc
  E0308). The generic's union parameter needs the representation of the
  instantiated union, not a fixed `UnionN`. Kotlin not tried.

- **Test kinds: what is left** (built 2026-11-05, [test-kind]): a shared
  test-support tree / annex-to-annex import so a user kind can be shared
  between annexes (next); hygiene for template locals against user
  parameter names (decision 7, not built: agent's call, to confirm).

- **Property testing: what is left** (built 2026-11-05, [test-property]; the
  record is COMPLETED.md's "Design record: property tests").
  - **Agent's calls made during the unattended run, for the user to
    confirm:**
    - (a) Implicit parameters don't separate return-type alternatives
      [fn-overload-return].
    - (b) Among several fitting results, the one concrete result wins (its own
      item below).
    - (c) A place argument for a parameter-filled value slot stays a
      dependent claim; 9.3 had proposed refusing it.
    - (d) A `let` annotation's place is rooted to the local in scope
      [qual-depend].
    - (e) The property keeps the parameters other parameters' claims name.
    - (f) A recursive union biases toward its first arm with depth (its own
      item below).
    - (g) `constant(v)` is cut.
    - (h) `Char` stays within the BMP.
    - (i) Linear parameters are deferred (its own item below).
  - **Actor properties** (decision 13; the design is in the record):
    - `spawn` in a property body;
    - a trap boundary that admits a spawning body (a block form, or
      shrinking across processes);
    - scheduling choices as draws, so interleavings shrink.

    Until then a spawning body gets the ordinary `spawn`-capability errors,
    not a message saying property tests can't spawn yet.
  - **Linear parameters** (round 4's 9.2) need two features first: a `Gen`
    of a linear type (`Gen<T canbe linear>`, with combinators to match), and
    a lambda that consumes a linear capture ("not supported yet" today).
  - **Generators not offered yet**: `Set`, `Map`, tuples (two implicits of
    one name), `KeyOf`, `constant(v)` (the Kotlin `copy` defect below). A
    derived struct whose field has a qualifier with slots (`InRange`) has no
    zero-argument generator to draw it with.
  - **A better "no generator" message**: today it is `gen()`'s ambiguity
    listing every return type. It could name the declaration to write
    (`fn gen() -> Gen<Box> by random`).
  - Not in v1: a regression file of failing seeds.
  - Defects the probes found, still open:
    - **Rust: a `Throw` through an effect variable is refused.** Repro: a
      `fn check<T, [E]>(runs: Int, property: (x: T) [E] -> None) [E]` called
      with a lambda that calls `expect_eq` inside a `[Throw<Failure>]` fn.
      The checker accepts it and Kotlin runs it. The Rust emitter reports
      `throw:outside-try` (`propagate` in `ir_emit/body.rs`, where `throws`
      is `None` because the row is a variable).
    - **Kotlin: `copy` of a generic `T` has no plan** (`kt-copy:no-plan`).
      Repro: `fn constant<T>(v: T) -> Gen<T> { return Gen<T> { run: (rng:
      Rng) -> copy(v) } }`. The checker accepts it and Rust clones.
    - **Kotlin: `let v: Str = get(xs, i)` with a total `get` over `List<Str>`
      is refused**: "expected `Str`, found `Str in _`". The checker accepts
      it and Rust runs it.
    - **Not covered by the fn-value fix:** a named `[spawn]` fn filling an
      *implicit* is not checked yet.
    - **A `try` around a fn-typed parameter's call finds nothing to throw
      when the enclosing fn writes `[Throw<M>]` itself.** Found writing
      `check`; worked around with the `[]` helper `checked`. Not reduced.
- **Return-type overloads: rank by specificity, not "mentions no type
  variable"** (agent's call (b) of the property-test run, 2026-11-05, to think
  about on its own). When an expected type fits several overloads that differ
  only in result, `pick_by_return` takes the one whose result mentions no type
  variable (`check.rs`), the concrete-beats-generic rule of [fn-overload-rank]
  applied crudely. Two concrete results stay ambiguous, and a generic one that
  is strictly more specific than another generic one is not recognised. The
  right form reuses the per-slot ranking (`types::spec_cmp`) on the result.
  Found because a declared `gen() -> Gen<Shape>` must beat std's `gen<T>() ->
  Gen<T?>` at a `Gen<Shape>` position when `Shape` is an optional union.
- **Derived generators for recursive types** (agent's call (f), 2026-11-05).
  The `by random` derive for a named union draws an arm evenly, but chooses
  the **first** arm more often the deeper the value is nested, and always from
  depth 8. A probe (`Tree = Branch | Leaf`, `Branch { kids: List<Tree> }`, the
  recursive arm first) terminates on both backends, because every recursion
  cycle passes through a `List` today (direct recursion is ROADMAP §17) and
  lists draw empty from depth 5. So the bias is not what makes it finite, and
  [prop-derive]'s old wording ("its base case goes first") overstated it.
  Decide: keep the bias, or drop it and rely on the list cutoff; and what the
  derive should do when direct recursion is allowed (choose the arms that do
  not mention the union once past the cap, found by a comptime walk).
- **Linear parameters in property tests** (agent's call (i), 2026-11-05).
  Round 4 asked that the user discharge a linear parameter in the test. That
  needs a `Gen` of a linear type (`Gen<T canbe linear>`, with the combinators
  to match: `map` consumes its generators already) and a lambda that consumes a
  linear capture ("not supported yet" today), which `trapped_by_once`'s
  closure needs. A user-written test kind (COMPLETED.md, test kinds) could draw and
  discharge linear values without the closure, which may be the better route.
- **Actor testing helpers** (TF-6): `settle(p)`/`expect_settled(p)` over
  [actor-on-idle], a recording `Probe<M>` handler, `expect_fault(target, body)`
  over [actor-watch]. Needs `spawn` added to [test-body]'s implicit powers, and
  the harness's default fault sink to record rather than print. No test scheduler
  (rejected as out of scale).
- **The blackbox tier** (TF-2's `tests/` tree): ordinary modules that `import`
  what they test and see only exports.
- **`--isolate`, `--timeout`, crash recovery** (TF-4): one process per test, a
  per-test wall-clock kill, automatic re-run of a crashed batch's remainder. The
  MVP runs everything in one process and reports a test that died (`DIED`).
- **Smaller leftovers**: the annex's one-way visibility holds by construction but
  is not *checked*; the report has no `--format json` for editors; a test's stderr
  is attributed by arrival [test-output], so a line written just before a
  verdict can land under the next test; `Console` has no unbuffered `read` (a
  chunk, or the rest of standard input) beside `readln` [std-console] — asked
  2026-10-20, not decided; nothing
  migrates the compiler's own e2e suite onto `salvo test` (user decision: leave
  it).

### 10 — The assertion trap policy (A-6, decided 2026-09-23, not built)

One failure class still takes the hosts' behaviour (a subscript out of range
traps with Salvo's message since 2026-10-30, and integers wrap [op-wrap]):

- **Division by zero** → trap with our message; both hosts already trap, only the
  text differs.

### 11 — One read, one mode: the rendering that reports a reference

Folded into §0j step 12 (2026-10-05): the ownership plan's per-read table
tells each site what a read produces, which is the information this section
asks the rendering to report. The record below stays as that step's first
customer.

Three slices landed 2026-09-23 [rs-read-mode]; what is left is the **refactor the
section is named after**. The slices work because their sites know the shape they
will get and can ask a predicate first (`owned_optional_local`,
`narrowed_borrow`). The general case cannot: a site that wants `&T` writes
`&{code}`, and if `{code}` is already a `&T` the result is `&&T`. The durable
answer is for the rendering to answer *what it produced* (`Rendered { code,
is_ref }`) so a site can decide whether to add the `&`.

The site waiting on it is **interpolation**, the most common read position in the
tree, which still clones every narrowed or `!`-ed value:

```rust
// lib/std/test.sv's expect_trap_with, where the same `trap` two lines up borrows
format!("… got `{}`: {}", trap.as_ref().unwrap().clone(), label.clone())
```

`emit_interp_value` cannot simply switch to `emit_read`: its native branch would
take the reference happily (`format!("{}", &String)` displays), but the two
`to_str` branches in the same function write `to_str(&{arg})` and
`{place}.{field}` — three questions to the predicate in one function, which is
precisely the shape that wants the rendering to answer for itself.

Worth finishing because it is the last **systematic** copy nobody wrote,
`[copy-opt-in]` is a stated principle rather than an aspiration, and it is
measurable: `examples/*/rust/**` carries the clones, so the diff *is* the
benefit. Two recorded items are the same missing information in other clothes:
the temporary-subject `for` loop, and the copy an adapter closure makes of a
returned projection.

### 12 — Effect transformers (E3 step 4)

The last rung of the handler-control arc. A **transformer** is an effect member
that runs a fn-typed parameter with *additional* effects available — its body
having registered handlers for them. `Retry`, `Timeout` and async are all that
shape, and `try` could be re-expressed as a library transformer if it reads
better than the intrinsic.

- **The gate is already built**: step 3 made fn-type effect lists real and threads
  effects *into* a fn value instead of capturing them [fn-effects]. What remains is
  the surface.
- **No silent colouring** (user decision 2026-09-04): the ability to not resume is
  declared on the effect member, never discovered from the handler.
- **Async is explicitly not part of this arc**: it arrives later as an explicit
  effect, likely a compiler intrinsic, not as an `async`/`suspend` transform of
  the whole program.
- **Multi-shot resumption is closed on principle**: resuming twice duplicates a
  use obligation, so it cannot coexist with `Linear`. (Neither target offers it
  either.)

Two related recorded items: a **handler cannot dispatch to itself** — inside a
member the bare member name is already taken (it means the handler registered
*before* this one [effect-intercept]), so self-dispatch needs a different
spelling, and that spelling is a language call (`self.bump()`, `bump@self()`, …);
the workaround (a free fn both members call) is what std does and has cost
nothing. And **two cuts inside the effect fusion** stay *reported* rather than
mis-emitted [rs-effect-fusion]: a dependent handler using its own generic
parameters in a member signature, and a `use` whose effect instance is still
generic.

### 13 — The sugar pass (after the explicit surface, decided 2026-09-15)

Phase 5 delivered the **explicit** actor surface (tokens and reply parameters
written out); every layer of sugar above it is a later item with its own decision
surface. What is already decided, so the pass starts from a plan:

- **Per-kind `-> T`** (EU-6): plain effects unchanged forever; inside an
  `actor effect`, `fn m(a) -> T` means an implicit trailing `Reply<T>`,
  fulfil-at-every-return, and caller-side call syntax = auto-mint + gate. This is
  why `send fn` stayed explicit: the non-send forms are stated *against* it.
- **The generalized mint** (EU-7b): `replyto k(c)` resolves lexically against the
  enclosing handler, else through the effect list as a *remote* mint — a curried,
  capacity-reserved, one-shot send, with reservation at mint time so discharge
  never blocks, and mint sites contributing deadlock edges like sends.
- **Two stub readings appear here, and only here.** An answering member cannot
  have one implementation for both bindings: from an actor the call parks, from
  synchronous code it must block.
- Then the rest of the tower, each its own call: `then`/`then!`, `defer`,
  merge/join, the gate's member-set generalization.
- [fate-lambda] belongs here — no first-pass form crosses a closure. The recorded
  refinement is `move`-closure emission with hoisted clones, plus a treatment for
  captured effect-handler locals.

### 14 — Shared mutable state: `Cell` (DECISION)

Deferred until after actors deliberately, because the OTP answer is that actors
own their state and message-pass — which may remove the motivation. The full
design (a capability *qualifier* rather than a container type, the representation
per backend, why it cannot panic, the rules it drags in, and the producer case
that is its hardest customer) is recorded in COMPLETED.md's "Shared mutable state
(`Cell`)" section, moved there with this consolidation. The question to answer
first is whether shared mutable state joins the language at all.

When it is taken, it should be decided **on one table** with the rest of the
sharing story: shared-immutable versus shared-mutable, invalidation-checked
versus unchecked (today's fate links, frozen `Reg`, `canbe` groups, `Cell`) —
with the observation that `proj` is the degenerate group (a read-only member of a
singleton group under maximal invalidation sensitivity), so the two are points on
one dial rather than two features.

### 15 — Writable projections: what is left

The handle design (`ref(c)` until P3, now writable `Mut T in c`) is built through to element containers and
unions of borrows (2026-10-10, COMPLETED.md's "Handles are storage paths"
entries and its "Design record: group borrowing", which retired
GROUP_BORROWING.md; [rs-path], [proj-anchor], [proj-disjoint],
[fate-elem-distinct], [proj-opt-slot], [rs-opt-borrow]). What is left:

0. **Follow-up to "positions are preserved, never recovered"** (landed
   2026-10-10, COMPLETED.md's entry of that name; to discuss, not scheduled):
   an opt-in slot-map container if recursive types or performance ever need
   O(1) handles (no region over ordinary containers: see the entry for
   why). The two other follow-ups were settled by P3 (2026-11-16): `ref`
   merged into `Mut … in _`, and the face is one per fn, by declared type
   (docs/compiler/Projection-Rendering.md).
1. **Recursive containers** (a type holding its own element type) have no
   finite path: refused, and waiting on the recursive-types work (item 17).
2. **Open defect: a read through a field of a nested `get` fails rustc**
   (found 2026-10-10). The Rust emitter clones the field into a temporary
   and borrows from it, which rustc refuses (E0597) — loud, not silent:

   ```
   struct Track { plays: Int }
   struct Album { tracks: List<Track> }
   let albums: List<Album> = List(Album { tracks: List(Track { plays: 1 }) })
   println("${(get((get(albums, 0) ?: unreachable!()).tracks, 0) ?: unreachable!()).plays}")   // rustc: `__tmp1` does not live long enough
   ```

   Binding the outer `get` first works. The fix is a borrow of the field
   (`&__proj.tracks`), not a clone of it.
3. **Multi-arm `Mut` unions have rough edges in the checker** (found
   2026-10-10, while testing [proj-opt-slot]): `=> x: Mut` is refused on a
   `Mut A | Mut B` parameter ("deduction keeps qualifier `Mut`, which is
   not declared"), and the calls after it then report `no matching
   overload for bump(Mut (Mut A | Mut B))` — the qualifier wrapped around
   the union a second time. Writing `=> x: None` works. `Mut T?` and the
   `Ok Mut X | Err E` shape need no workaround.
4. **Type arguments are not inferred from an in-scope implicit** (found
   2026-10-10). Inside `fn bump_at<C, L>(c: C, l: L, ?Get<C, L, Mut Counter>)`,
   calling `fn outer_at<C, L, T>(c: C, l: L, ?Get<C, L, T>) -> (T in c)?`
   as `outer_at(c, l)` reports "cannot infer type argument `T`": `T`
   appears only in the implicit and the return type, and the in-scope
   `?Get<C, L, Mut Counter>` that fills it is not consulted.
   `outer_at<C, L, Counter>(c, l)` works. Inferring from the implicit that
   fills the group would remove the annotation.
5. **Overload ranking prefers a wrap over an exact fit** (found 2026-10-10).
   With `fn f<T>(x: T)` and `fn f<T>(x: T?)`, `f("a")` picks the optional
   form: by signature `T?` is the more specific pattern. An exact-fit-first
   rule (drop candidates that must wrap a present argument into an optional
   when another fits as it is) fixes it; prototyped and reverted, since it
   is a ranking rule — **DECISION**.
6. **Open defect: a read-only loop over a `List<Mut T>` field borrows
   mutably on Rust** (found 2026-10-10, predates the `ref` work):

   ```
   struct Player canbe Mut { goals: Int }
   struct League canbe Mut { bench: List<Mut Player> }
   fn most_goals(l: League) -> Int => l {
       let best = -1
       for p in l.bench { if p.goals > best { best = p.goals } }
       return best
   }   // rustc E0596: `for mut p in (&mut l.bench).iter_mut()` over `&League`
   ```

   The loop element is typed as a position (`proj … Mut`), so `vec_iter` picks
   `iter_mut`; whether it is written should come from per-binding mutation
   inference ([rs-elem-mut]).
7. **Latent defect: `resolve_split` over a `VecDeque`** (found 2026-10-10): the
   generated `Proj` impls split with `salvo_pair_mut(&mut c[..], …)`, which
   a `VecDeque` cannot take; rustc errors once a program has `Deque` handles
   and a fn generic over a handle's container. `make_contiguous()` (indices
   are what paths hold) would fix it.

### 16 — Composing iterators: stages over a generic source (after the redesign)

The iterator redesign (COMPLETED.md, 2026-09-27) settled §16's *spelling*: a
stage is an `iter fn`. Over a **concrete** source it works today —

```
iter fn evens(xs: List<Int>) -> Emitted Int | Finished {
    state Evens { inner: Mut ListIter<Int> = iter(xs) }
    …
}
```

— nothing is minted until the call, per drive, so replay is free, and
`for n in doubled(evens(xs))` chains. What is **not built** is the generic
stage, in either of its two forms, both refused today at the `iter fn`:

- **over a generic source**: `iter fn evens<C, It>(c: C, ?Iter<C, It, Int>)`
  with `state Evens { inner: Mut It = iter(c) }`;
- **over an iterator**: `iter fn doubled<It>(it: Mut It, ?Next<It, Int>)`,
  the position *consumed* into the struct (today every `iter fn` parameter is
  borrowed and read-only).

Both need the same two things (ITER_REDUX.md, round 6): the generated `next`
carries the **forwarded implicits** (`?Next<It, Int>` on the hidden `next`,
forwarded by whoever drives it), and the [group-obligation] match **ignores
trailing implicit parameters** when checking the hidden struct's `: Next<self,
T>` — implicits are the callee's business, resolved at the call, not part of
the member's shape. The alternative is storing the inner `next` as a fn-valued
field, which nothing lowers since §0j step 7 removed the stored-implicit
convention for keyed containers, so the implicit-on-`next` form is the one. A hand-written generic stage (`struct
MapIter<It, T, U> : Next<self, U>` with `next(p, ?Next<It, T>)`) hits the same
obligation gap today, so this is a prerequisite rather than a cost of the sugar.

What falls out once it lands: pipelines as values (`let pipeline = c ->
doubled(evens(c))`, passed as `total(xs, iter = pipeline)`); `zip`, `chain`,
`take` as `iter fn`s with iterator parameters and no hand-written struct; the
two-sources case (`?Iter<A, T>, ?Iter<B, T>` — two implicits named `iter` and
two named `next` at different types) as the first thing to test.

What stays parked: a stage over a **linear** iterator (`Lines`). The hidden
struct would have to be `linear` with a discharger, and the user decided
(2026-09-27) no discharger is generated — a discharger would have to be a
member of the group to be consistent — so that iterator is written by hand,
and generic code that may receive one takes the discharger as a callback
[linear-generics]. Sendability of a composed iterator is unchanged.

**Cleanup riding along**: the internal names still say "pass" (`PassDriver`,
`pass_driver_of`, `for_drivers`' doc; `PassMember` and `pass_elem_ty` went
with B3.3d) and the
dead residue of the deleted `yield fn` origin machinery is still in the tree
(`ORIGIN_PASS_PREFIX` and `pass_or_origin_elem_ty`'s origin branch;
`PassDriver.origin`, the checker's driven-origin check and its
`iter-fn:origin-mutated` message went with D2, 2026-10-30). Rename and delete in one change, cutting by function rather than by
region (the 2026-09-10 lesson).

**Riding along, decided 2026-09-28 (comptime rounds 3 and 7):** two implicits of
**one name at different types** — `fn say_hello<T, S>(it: T | S, ?to_str: (T) ->
Str, ?to_str: (S) -> Str)` — are legal (the "two implicits named `iter` at
different types" this section already anticipates); the **override spelling** is
the typed one section 2c lists (`to_str: (Person) -> Str = f`), with two of the
same name *and* type being one binding [cmp-binder]; what is left to decide is
the **interpolation lowering** — `${it}` with `it: T | S` becomes a `when` over
the union's arms choosing the implicit per arm, which a union value's runtime arm
index permits [type-union-arm-identity] — and whether [interp-to-str] extends to one
`to_str` per arm.

### 17 — Recursive types (DECISION, end of the queue)

Investigated 2026-09-12; nothing needs it, and List-mediated recursion covers its
customers (trees, ASTs, JSON) meanwhile. §0j's sorted containers confirm it: a
tree there is an arena (`List<Node>` with `Int` children), which is the fast
layout on both hosts anyway. Where it stands: nothing rejects a
recursive type, so `struct Node { value: Int, next: Node | None }` passes the
checker, runs on Kotlin and dies at rustc with E0072 — an accept/reject
divergence. Recursion **through `List<T>` already works end to end on both
backends**.

- **Step 1, the diagnostic** (a defect fix, independent of the feature): an SCC
  walk over the type graph (struct fields, union arms, alias expansions;
  `List`/array/fn-typed edges do **not** count — they indirect already) and an
  error at the declaration naming the field that closes the cycle, with the
  `List<T>` encoding as the named remedy. [type-no-cycle] landed the declaration
  refusal for the *direct* case 2026-09-25; the union-arm case is what is left.
- **Step 2, the feature**: a boxing rule for the Rust backend — where the box goes
  (minimal-edge boxing, the presumption), transparency at every use site (literals
  wrap, reads autoderef, matches need explicit derefs since box patterns are not
  stable, partial moves keep working, `Mut` paths get `&mut` via `DerefMut`,
  `copy` deep-clones), and **non-regular (polymorphic) recursion refused in
  Salvo** — a type may recurse only at its own instantiation, or Rust
  monomorphizes forever while Kotlin's erasure accepts it.
- **The semantic edges**, each a small language call: **constructibility**
  (`struct A { a: A }` has no base case — refuse cycles with no optional/union
  escape arm, recommended); **depth, not cycles** (values are acyclic, so
  `to_str`/equality/drop terminate, but each recurses per node and a 100k chain
  overflows generated `toString`/derived `Drop` — accept-and-document for v1);
  **linearity stays out** (refuse recursion + linearity in one declaration for
  v1); and an `iter fn` over a recursive subject snapshots per field, which is a
  deep copy.

### 5 — LSP responsiveness: what is left (user decisions 2026-10-10; phases 1–3 built, 4 recorded, 5 open)

**Superseding design in progress:** the pipeline record (2026-10-20) reorganizes the
compiler into phases with per-file and per-declaration caching and early
cutoff, which would replace phase 4's std-only summary with the general
mechanism. Decided (rounds R1–R5); its §7 is the plan of work.

Phases 1–3 are built (COMPLETED.md, 2026-10-10: [lsp-debounce],
[lsp-parse-cache], [deduce-std-explicit], [std-cache]; the std front shared
across analyses, [lsp-std-front], 2026-10-20). Left of phase 3: a
dependency's own fns are still inferred (they check as project files), so
extending [deduce-std-explicit] to a `std = true` dependency would let the
cache cover it too; and an **unverified concern** (2026-10-20): the cache's
gate does not look at a project module under `core.` that is no std module
(`src/core/x.sv`): `std.core.*` is implicitly visible in every file, std's
included, so such a module could change what std's own names resolve to
while the cache stands in for std's check. Not reproduced.

- **4.** **(Future, recorded.) std as a precompiled library — Option B.** A's larger
   successor: give the front-half a real std-as-a-crate boundary, with std
   checked once into an **owned, index-free** interface summary (contracts
   keyed by module path + item name, not file index) that `resolve`/`check`
   consult, so a project analysis never puts std files in its `Program` at all.
   Persists across compiler runs (keyed by the embedded-std hash) and helps
   multi-project workspaces. A large front-half refactor — it touches the
   "Salvo sees everything in one program" assumption (for std only, which is
   fixed) and needs a path-based parallel to the `FnKey`-keyed tables. Not
   worth it over A until cross-run persistence or workspace scale demands it;
   recorded so A's seam is designed without foreclosing it.
   Its first step (std's modules parsed and expanded once per session) is
   built; std's files are still in every `Program`, and resolution still
   builds their scopes per analysis (~10ms of an edit).

- **5.** **(Follow-on, for `salvo build` — not the LSP.)** Once step 3's annotation
   guarantee holds, std's *IR* is a pure function of std's sources too, which
   is the property the Kotlin std **classes** cache
   (`salvo-backend-kotlin/src/stdlib.rs`, `[kt-std-library]`) relies on today
   by the weaker "verify byte-identical or recompile whole" fallback. Promote
   that cache to a sound IR-keyed std cache, and give the Rust backend an
   equivalent (which §0h already notes needs std's Rust output to stop
   depending on the program first). Step 3 has landed, so this is unblocked.

### 0bs — What keys defined by implicits left (2026-11-14)

Built 2026-11-14 ([col-key-eligible] [type-slot-resolve]; COMPLETED.md's
entry of that day).

- **DECISION — a parameter's unwritten slot is a pattern, and the body
  resolves it by name: silently wrong** (pre-existing, reproduced
  2026-11-14). [cmp-carry] reads a written slot list as a pattern, so a
  parameter `s: Set<Int>` accepts a `Set<Int>(mod_hash, mod_eq)`; inside
  the body an operation resolves `hash` at `Int` by name and finds std's.
  Repro (probed on Rust):
  ```salvo
  fn mod_hash(v: Int) [] -> Long => v { return to_long(v % 2) }
  fn mod_eq(a: Int, b: Int) [] -> Bool => a, b { return a % 2 == b % 2 }
  fn has(s: Set<Int>, x: Int) [] -> Bool => s, x { return contains(s, x) }

  fn main() [use] -> None {
      use StdConsole()
      let s = Mut Set<Int>(hash = mod_hash, eq = mod_eq)
      add(s, 1)
      println("${has(s, 3)} ${contains(s, 3)}")   // prints "false true"
  }
  ```
  Options: (a) a **type's** unwritten slot at concrete type arguments means
  the by-name identity, so `has(s, 3)` is refused as a mismatch (`Set<Int>`
  is `Set<Int>(hash@Int, eq@Int)`; the pattern reading stays for
  qualifiers, for a `let` annotation and for slots over a type parameter);
  (b) keep the pattern and make such a parameter forward the argument's
  identity (an implicit binder the caller fills), so `has` uses
  `mod_hash`. **Recommendation: (a)**: it is what [type-slot-resolve]
  already says the type means where it is written, a checker-only change,
  and (b) is spelled `Set<Int>(?hash, ?eq)` today. Never silently wrong
  either way.
- **A lambda's parameter types and a call's explicit type arguments are not
  walked by `validate_type`** (pre-existing, seen 2026-11-14): `(t:
  Set<Double>) -> size(t)` and `id<List<Set<Double>>>(List())` report
  nothing at the type, where a signature's `Set<Double>` is
  `type-slot-resolve:no-fit`. Not unsound (no such value can be built
  without an identity, and an operation on one resolves its own), but the
  other declaration-site checks (`[linear-composite]`, effect rows) skip
  those positions too. Walk them.
- **Agent's call, to confirm: a qualifier's slots stay patterns**, so a
  `Sorted List<T>` claim asks nothing of `T` where it is written
  (`Sorted List<Double>` and a list of a struct with no `cmp` are
  accepted). Until 2026-11-14 the elements had to be orderable by the
  hard-coded key list. The alternative is resolving a qualifier's unwritten
  slots where it is written too, which would refuse `Heap Mut List<P>` for a
  `P` with no `cmp` of its own though a heap built with `cmp = by_age` is
  one.

### 0bt — Open defect: an un-typed argument to a lone generic cascades (found 2026-11-14)

Pre-existing (reproduced 2026-11-14 on the commit before W3), against
[type-unknown-lenient]. With `fn lone<T>(a: T?, b: T?, ?lone: (T, T) ->
Bool) [] -> Bool => a, b { return a is None && b is None }`, the call
`lone(nowhere, nowhere)` reports the two unknown names and then
`implicit-recursive:incomplete` ("`?lone: (??, ??) -> Bool` … needs itself,
a cycle; chain: `(??, ??)` → `(None, None)` → `(?, ?)` → `(?, ?)`"). The
implicit should be left alone when its wanted type mentions an un-inferred
part, as the ambiguity is (std's operators do not show it: `nowhere == 1`
reports one error, since many `eq`s suppress it as an ambiguity).
`needs_itself` refuses to match an un-inferred type, so it neither causes
nor hides this.

## Recorded, not scheduled

- **A by-name capture handed too** (user likes it, later; the roots-in-types
  record §5.4 "Parked", COMPLETED.md): a by-name capture whose root is also handed through a
  parameter slot could be handed too (`(q) -> q.hp < squad[0].hp`
  against `x: T in ?l` with `?l := squad`), rather than held.

- **Local aliases as their own feature** (user, 2026-11-17, "maybe it
  would be better to bring back local aliases as their own thing, but we
  can do that later"). W7 (`4c8b8637`, retired by `scope` in `77a7e6cb`)
  built them as `let pos = ref p.pos` / `let { ref pos } = p`, a by-name
  substitution of the place at every use (`desugar::lower_aliases`); the
  substitution was sound and both backends agreed, but it borrowed the
  projection vocabulary (`ref`/`proj`), which made a third kind of "value
  over there". What a fresh design should settle: a spelling that is not a
  projection word; which places qualify (W7: field paths off a local or
  parameter, no index); whether the base may move or be reassigned while
  the alias lives (W7: no); how it relates to `scope` (a scope names a
  subject, an alias names one place) and to a statement-leading `.` (an
  alias is a plain name, so it can start a line).
- **Parked by the scopes-and-projections run** (2026-11-15/17; the
  reasoning is COMPLETED.md's "Design record: scopes and projections"):
  - **Field-set projections**: a projection onto several fields of one
    struct, sketched `fn advance(c: proj(p) Mut { str, pos })` before
    projections were written `T in root` (the spelling is the user's to
    choose), the cross-function
    form of `scope parsing` (Matsakis's view types; fields are disjoint by
    name). Design the path type so a step may select several positions.
    Key-range views over a sorted map (`subMap`, `BTreeMap::range`) are the
    next case after it. Projections.md "What a projection is not, yet".
  - **`Arena<T>` and `Key<T>` in std**: moved to ARENAs.md (2026-11-18),
    the option-space document for arenas, keys and generational checks.
  - **Multi-dimensional arrays** (user, Q8: parked): a native `Array<T, N>`
    with `m[i, j]` and strided sub-rectangles, versus a `Grid<T>` written in
    std over a flat `Array<T>` as a writable view (possible since P5). The
    agent leaned to `Grid` in std, with `Array<T, N>` as sugar if wanted.
  - **std's platform containers in Salvo** (user, Q7: "yes for now"):
    `List`/`Map`/`Deque`/`Str` stay platform locators whose position each
    backend writes; rewriting them in Salvo over `Array<T>` (as
    Projections.md's `ArrayList` and `HashMap` show is possible) is the
    user's later project.
  - **`add` preserving projections**: refused by the user's Q1 answer
    (every shape change poisons). Possible soundly only if every projection
    is a path ("paths everywhere"); reopen then, from
    docs/compiler/Projection-Rendering.md, which records the costs.

- **A join under a written union of claims** (user, 2026-11-11: refused,
  may come back with a good use case): `let y: Idx(a.str) Int | Idx(b.str)
  Int = if c { a.pos } else { b.pos }` is refused, since a join never reads
  its expected type; such a union stays a legal type (a parameter, passing
  either claim to it).

- **An emitter decisions pass** (user, 2026-10-30: "I expect that there will
  be a sizable pass on emitter decisions, so I'm postponing it"): what the
  D2 merges left wordier or vestigial in the generated code, to be decided
  together rather than one merge at a time. So far: Kotlin spells a lowered
  pick or safe navigation (`?:`, `?.`, `?>`, now `when`s) as a `when`/`if`
  chain where it used to write the native operator; the IR's `Spawn.deps`
  is always empty (a spawn's dependencies are its handler `Construct`'s
  fields since the construction merge) and can go.

- **`x.(F)(a)` for `(F)(x, a)`** (user, 2026-10-28: left out of P19): a
  spelling that calls an arbitrary fn expression with the receiver first,
  e.g. `x.(e.something)()`. Today it is written `(e.something)(x)`.

- **What a language-server edit still costs** (the pipeline record step 8, measured
  2026-10-20, debug, `tools/lsp-timing.py`; ~28–39ms on `examples/cluster`,
  ~40ms on `modules/aws`), largest first:
  1. std's resolution, redone every analysis. Its scopes are the front's
     since 2026-10-30 (by id, viewed: the pipeline record C4); left of it, measured
     the same day on `examples/cluster` (debug): the name binding over std's
     bodies and signatures (`resolve: names`, ~11ms of ~12), the core base a
     project file's scope starts from (built from std's modules per
     analysis), and the address and id maps over std's declarations
     (`resolve: scope ids`, ~3ms with the debug build's check). Sharing the
     names needs `Names<'p>` by id too.
  1b. A program's resolution builds again every scope that took in a module
     comptime changed (gained a clause's members, lost its templates:
     the pipeline record C4 B). Without the std front that is every scope (std's
     core modules gain members), so a one-shot build resolves its scopes
     twice, once for the interfaces and once after stamping (~14 and ~16ms
     on `examples/cluster`, debug). Adding the members to the built scopes
     instead — `add_items` replayed over what each scope took from the
     module, the fn entries put where a build would put them — would build
     them once. Through the front no scope is built twice.
  2. The std seed: `check_once` clones std's whole `Checked` (~5ms) to add the
     project's rows. Needs a layered `Checked` (std's rows read through), or
     a cache that hands its rows out without copying.
  3. `ddb.sv`'s platform boundary (~10ms when walked): `boundary_plan` recurses
     through DynamoDB's nested types for every platform fn, unmemoized (the
     per-file cache hides it unless `ddb.sv` is edited).
  4. A module comptime stamps into is a new module every analysis, so its file
     is always walked (`modules/aws`'s `aws.sv`); a stamped module equal to the
     last one could keep its `Arc`.
  5. The per-file cache's insert clones every cached row (~1.6ms on aws).
- **Per-declaration checker caching** (the pipeline record §7 step 8's second level):
  measured not worth building yet — it saves at most the edited file's own
  walk (~6ms on cluster, ~4ms on aws) and needs rows partitioned by
  declaration inside a file (stamps and route stubs sit past the file's end),
  spans relative to their declaration and stable declaration ids. Revisit when
  single files grow large or the costs above are gone.

- **`lib/std/args`, the features deferred** (from the CLI design record,
  2026-10-20): a `--no-x` form for a defaulted `Bool` (AP-11); `--version`
  (Q17 (c): until asked for; a manifest version or a `Version("1.2")`
  qualifier were the options); options accepted after a sub-command's name
  (`global`, D-3); prefixed flattened groups (`Prefixed("net")`, D-5); a
  valued selector for an exclusive group (`--source url`, D-6);
  provenance-tagged scalar arms (`source: FromUrl Str | FromFile Str` as
  `--from-url V`, §10.3); long-name, metavariable and environment overrides
  (`Long`, `Meta`, `Env` comptime qualifiers, §10.1); config files and shell
  completion (§6); a public combinator API under the derive (Q12 (a));
  declared rules between flags (§5.3); `FieldOf<T>`, a type naming a
  struct's field names (X8).

- **Return-type overloading, the two places it does not reach** (recorded
  2026-10-20 with [fn-overload-return]): effect members still overload by
  parameters only ([effect-member-overload]; `effect_member_index` and the
  member-signature check key on parameters), and `rename fn` names an
  overload by its parameter list, so it cannot single out one of a set that
  differs only in return type. Both would need a spelling decision (a
  `-> R` in the rename's signature, say).

Each was considered and deliberately parked. Nothing here is blocking, and
several are "revisit only if a customer appears".

- **A mixed-element collection constructor that infers a union element**
  (found 2026-10-12, while retiring collection literals). The old literal
  `[1, "a"]` inferred `List<Int | Str>` via bespoke `mk_union` checker logic.
  The replacement constructor `List(1, "a")` goes through the `...rest: Array<T>`
  variadic, which unifies `T` against each argument and does not widen to a
  union, so it fails overload resolution even with an explicit
  `List<Int | Str>` annotation. Build such a collection element-by-element
  (`add`), or type the first binding to the union. If this proves common,
  options: a variadic that unions its argument types under an explicit union
  element type, or a dedicated multi-type constructor. The variadic
  constructors always had this limitation; only the retired literals papered
  over it.

- **The whole program in the host project** (user, 2026-10-01; ABI D4).
  The alternative to generating only the declarations the platform surface
  reaches: write the entire emitted program into the platform root as
  `*.sv.*`, so the host project is exactly the build's compilation. No
  closure to compute or keep in step with the emitter, at the cost of every
  function body in the root and a much larger checked-in diff per change.

- **Full Salvo expressions in splice holes** (user decision 2026-09-30:
  revisit if splices prove themselves at the small scale). Today a hole
  holds a closed set of emission-dependent spellings with host code only at
  the leaves; the general form would type-check Salvo embedded in host text,
  with typed escapes back to it.

- **Whether the monitor spawn of a plain-effect handler stays** (user
  decision 2026-09-28: keep the split as is for now). `spawn H()` where every
  face of `H` is a plain effect answers an `Eff<E>` and shares one locked
  instance [actor-monitor-handler]; it was the only way to share a stateful plain
  handler between spawns until [effect-handle] made every `use` a handle and
  [actor-spawn-inherit] hands the scope's bindings to a child. What it still buys
  is a plain-effect instance as a **first-class value** (storable, sendable
  in a message, passable in `with`); nothing in std or the examples uses it
  that way. Options if it is revisited: keep as the addr-producing form (two
  spellings for one shape, plus the by-name refusals — `on`, multi-face,
  `mailbox` — that exist to keep it honest); restrict `spawn` to actor
  effects; or restrict it and give `use` a value form, which folds into the
  pending `using` rename in [actor-use-addr]. Decide together with lock-free
  scope-local bindings below, which touches the same shape.

- **Implicit comptime fn resolution** (2026-09-28, comptime round 5, punted): an
  implicit that finds no candidate for a tuple could stamp `std.core.auto`'s comptime fn
  without being asked, making `Mut Set()` over a tuple work bare. Deferred
  because it is the one place a comptime fn would apply without a `by`, which round
  1 decided against for everything else; the remedy `hash by auto, eq by auto`
  at the call (section 2c) is one line, and the missing-identity diagnostic
  should name it.

- **A `for` element of a union-typed list does not fit a kept *owned*
  parameter of that union** (found 2026-09-29 building §4b item 5; narrowed
  2026-11-10). **DECISION** (option (2) of the borrowed-union round, the
  user's to make): should a `(A | B) in _` fill a kept `A | B` parameter, as
  a top-level `X in _` fills a kept `X` [proj-type]? Repro: `struct A {}`
  `struct B {}` `type AB = A | B` `fn d(x: AB) [] -> Str => x { return "x"
  }`, then `for c in List<AB>(A {}, B {}) { d(c) }` — "no matching overload
  for `d((A | B) in _)`". Writing the parameter `AB in _` works on both
  backends since 2026-11-10 ([when-proj-subject]: the Rust lend of a
  borrowed union is `(c).as_ref()`), and a `when` over it narrows to
  borrowed arms. If (2) is taken, the fit is `arg_fits_param`'s kept,
  non-`Mut` rule extended to a borrowed union, and Rust's lend is the same
  `as_ref`. A caution the user raised (2026-11-10): taking (2) must not read
  as `(A | B) in _ <: A | B` — it is not a subtype; an `A | B` may hold a
  `Mut` field that a borrow does not let anyone write. What (2) would extend
  is the kept, non-`Mut` *call-site* fit [proj-type] (a top-level `X in _`
  fills a kept `X` because the callee only reads), and that fit checks the
  parameter's type for `Mut`, not whether the callee mutates through a
  `Mut`-typed field of it; settle that first (it applies to `A in _ → A` on
  structs today).

- **Writing through a union element's projection narrowed by `is`**
  (found 2026-11-10 as an open defect, [when-proj-subject] round; narrowed
  2026-11-16 by P3). Reading works on both backends: `let h = get(xs, 0) ?:
  unreachable!()` over a `List<Mut A | Mut B>`, then `if h is A {
  println("${h.x}") }` (Rust matches the arm out of the place, `match
  &xs[__h1__] { Union2::U1(__v_) => __v_, … }`). A **write** through the
  narrowed name (`h.x = 5`, `bump(h)` to a `Mut A`) is refused,
  `proj-handle:narrowed-union-write`, since a Rust path says nothing about
  the arm and a `&mut` match held across the block conflicts with reads of
  `xs`. `when` over the same position is refused
  (`when-proj-subject:mutable`) for the same reason. To build: a path step
  for "this arm" in [rs-path], with ROADMAP §8. Related: a `List<Mut AB>`
  over an alias `type AB = A | B` is refused ("`Mut` does not apply to `A |
  B`").

- **Lock-free scope-local bindings** (2026-09-28, the one item left of the
  lock-free pass the one-shape decision deferred; the stateless half landed
  the same afternoon — a stateless handler, the send stub and the mixed façade
  hold no lock, [rs-handle]/[kt-handle]). A *stateful* `use` whose binding no
  spawn, task or dependent handler captures could skip the mutex; this is
  what `use local` used to select by hand. Emission-only, invisible to a
  program. The design, so it need not be re-derived:
  - *The callee never notices.* `draw() [Random]` is `fn draw(random:
    &Random)` and `random.next()` matches on the handle's arm at runtime, so
    a lock-free binding is one more arm (`Local(…)`) chosen at the `use`
    site; `draw` compiles unchanged, and the invariant that a fn's signature
    never depends on its callers holds.
  - *"Nothing captures it" is transitive.* The binding is live across every
    fn reachable from the scope, any of which may spawn a handler inheriting
    `[Random]` or mint a task capturing it. So the property is a call-graph
    fixpoint over the capture sites the checker already records (`constructions`'
    dependencies, a task mint's `effects_passed`) — the shape the deleted
    `handle_requirements`/`call_edges` propagation had.
  - *The handle must stay `Send + Sync`.* Spawns clone handles across
    threads and `Random` is one type for every binding, so a
    `Local(Rc<RefCell<H>>)` arm would make every `Random` `!Send`. The
    options are an `unsafe impl Send` on the local arm's wrapper justified by
    the checker's proof that a `Local` handle never reaches a spawn (a user
    call — unsafe resting on a static analysis), or a lighter single-thread
    lock. On Kotlin none of this arises: skip `__Mon_E`, bind raw.
  - *Why parked*: the saving is an uncontended mutex per call on stateful,
    never-shared bindings; the cost is a whole-program analysis plus either
    an unsafe assertion or a new lock flavour. Build it when a program shows
    that mutex mattering.
- **Eager handle cloning**: `Stamped::new(logger.clone(), clock.clone())`
  bumps two `Arc`s per `use`; fine, noted.
- **The erased-sibling refusal** (`Pick<A>` beside `Pick<B>` in one scope,
  [effect-generic-decl]) was kept through the one-shape change. Its original
  reason — two `__Has_Pick` impls colliding on one fusion struct — is gone,
  and the emitters resolve a call by instance, so lifting it is probably a
  matter of deleting `refuse_erased_sibling` and its test and restoring
  `examples/cluster/`'s `two_ids`/`shop` to inline blocks. Left because the
  two erased handles are still two handlers of one *type* in one scope
  (`__Handle_Pick`), and the cluster example reads fine as two functions;
  try it when the example next changes.

- **Unify the mixed servant with private send members** (2026-09-27). A mixed
  handler's servant emits a handler-keyed `__Msg_H` and calls its members
  directly from `resume`; a private send member of an actor handler now does
  the same through `__Priv_H` [actor-private-send]. They are one mechanism
  in two emitter paths (`emit_mixed_actor_parts` beside `emit_actor_body`);
  re-expressing the servant as "a handler with no actor faces and only private
  members" would delete the first. Churn in two emitters, three goldens and
  `examples/`, for no behaviour — do it when one of the paths next needs a
  change.

- **Value-level parity for hash and random.** Callable `hash` lowers to each
  backend's **native** hashing, so hash *values* diverge across backends —
  accepted deliberately, on the analogy of random numbers. The shape and the
  high-level guarantees are identical (`eq(a,b)` ⇒ `hash(a) == hash(b)` within one
  execution). The possible future reversal, for hash and random *together*:
  language-defined algorithms implemented identically in both runtimes (the
  rejected sketch: FNV-1a 64 over a canonical byte encoding). Until then a program
  must not print or persist a hash value and expect cross-backend identity.
- **`on_idle`'s predicate (DECISION).** The hook fires on the strict quiescence
  condition while the deadlock report fires on a weaker one, so a program stuck
  *with a parked frame* gets the report and exit 1 where the relaxed reading would
  let it react. One line in each runtime either way; the argument for relaxing is
  consistency, the argument against is that `on_idle`'s meaning drifts toward
  "nobody can move", which is the report's job.
- **`size(Str)` outside ASCII (DECISION).** Kotlin lowers it to `String.length`
  (UTF-16 code units), Rust to `chars().count()` (code points), so
  `println("${size("a😀b")}")` prints 3 on Rust and 4 on Kotlin. Needs a decision
  about what a `Str` index *means*, then one lowering per backend. `byte_size` is
  parity-safe by construction and is what the filesystem uses.
- **Intersection types (DECISION)** — whether `Eff<A & B>`-style types join the
  language; recorded 2026-09-17 when the tuple form shipped instead.
- **`const` bindings** — announced (user intent 2026-09-19), not designed. Its
  first customer is recorded: the shareable-handler taxonomy's rung 1 keys on "no
  mutable state", which today means "no fields, no `Mut` constructor parameters";
  `const` immutable fields would join the allowance.
- **Locators through opaque anchors, branded tokens, and the bounds-check
  mitigation ladder** — the group-borrowing ladder's recorded refinements, with
  GhostCell declined on the record (a brand is a scope-bound *lifetime* and actor
  state escapes every scope) and raw pointers / `RefCell` rejected. In
  COMPLETED.md's log for 2026-09-24/25.
- **In-place writes during iteration** — refused by the driven-origins rule
  [iter-fn]. The contents-versus-replacement distinction [deduce-field] is what
  would license it, and the locator model already makes the shape renderable.
- **Field-set inference for [deduce-field]**, and qualifiers on struct fields:
  v1/v2 are written-only, so an unannotated fn keeps the conservative whole-value
  event.
- **`once` inference**, **returning/storing capture-carrying closures**,
  **exactly-once closures consuming a linear capture**, **reassignable borrowed
  locals** (accumulator bodies under a projected return), **same-call borrow/move
  (E0505 shape)**, **the internal qualifier unification**, **L5 field-disjoint
  precision**, **`NotEq` over any `?eq`-capable subject**, **link parameters**
  (with the nested-`proj` source they would make real), and **type-mention tracing
  for instantiation links** — all unforced, each recorded with its shape where its
  rule lives.
- **The linear instantiation ban misses generic effect members** — a hole in what
  shipped: `[linear-generics]` is checked in `resolve_named_call`, and an effect
  member's own generics are not covered, so a linear value can be smuggled
  through one.
- **Struct patterns have no `..` rest and bind no projection** (patterns nest
  both ways since 2026-11-14, COMPLETED.md).
- **A struct pattern's field label is no reference** (found 2026-11-14,
  pre-existing): `pattern_bindings` records no field ref for `f.field`, so in
  `let { from: { x } } = seg` hovering `from` shows the whole pattern's type,
  go-to-definition on it finds nothing, and renaming `Segment.from` leaves
  the label behind (which then fails to check). A struct literal's labels
  are references (`record_field_ref`); a pattern's should be too. Locals
  have no go-to-definition or rename at all ([lsp-rename] covers
  declarations), so a pattern's bound names, at any depth, only hover.
- **A generic `List<T>` cannot be interpolated** [interp-to-str] — waits on
  step 5's lift plus `implicit_args` being keyed by something an interpolation
  has.
- **Emission marks everything public**, by decision: [mod-export] is a checker
  rule. Narrowing generated visibility would buy dead-code warnings the suite
  already tolerates and needs the reachability pass to agree.
- **No re-export**, so a facade module declares wrappers; the spelling would be
  `export import a.B`, currently a targeted parse error. And **no example shows
  `export`**, because every program in `examples/` is a single file — a two-file
  example would fix that and would be the tree's first multi-module one.
- **Where dot-notation is normalized** [fn-uniform] — scheduled with §0j step 13
  (the lowering pass is the normalization pass below). The receiver-as-argument-0
  rewrite happens twice and never in the AST, so anything inspecting the *written*
  expression must re-derive the shift (one defect came from exactly that). Two
  shapes when it is picked up: record the normalized argument list per call span
  in a side table (cheap), or a real normalization pass after types are known
  (removes the duplication). It cannot move into `salvo-syntax`: the name must
  resolve, and an `Eff<E>` receiver is not argument 0.
- **Actor-surface prose is owed in `docs/language/`.** Every actor rule is in
  LANGUAGE_SPEC.md, and docs/language/ has the "Where work runs" and "Time"
  chapters — both of which assume vocabulary the document never introduces
  (`actor effect`, `send fn`, `spawn`, `Eff`, `replyto`/`waitfor`, `watch`).
- **Actor leftovers, each with a named trigger**: a self-send into a full own
  mailbox wedges and `k@self` deliberately contributes no deadlock edge
  (**DECISION** when it matters); the deadlock graph is over actor *types*, not
  instances, so a chain of same-protocol workers reads as a self-loop
  (stratification and the timeout form wait for observed false positives —
  writable now that `Timer` exists); the report names actors by index rather than
  by handler and member; a one-thread pool whose occupant sends into a full
  mailbox on that same pool still hangs (only the `main` case is caught); a `use`
  site does not check the `[spawn]` capability; a main-pool task whose answer
  arrives after `main`'s last wait never runs, silently; an effectful discharger
  cannot `drain` a container; `on_idle`'s
  refinements (per-pool firing, naming who is parked, a many-shot form); FC-7 host
  bridging; and the `[waitfor]` spawn-placement diagnostic still states a hazard
  the pump rule removed.
- **Router in-edge leftovers** (found 2026-10-26, with the router in-edges):
  the occupancy report's wording explains a *mixed handler's* façade ("a
  sync member of a mixed handler parks its caller until the servant
  answers") even when the occupied node is a router or a priced shareable
  handler's lock, where what happens is that the caller runs the member on
  its own thread under the lock.
- **Multi-effect and mixed-handler leftovers**: a same-named member across two
  faces still needs `@Effect` at the call even where the parameters distinguish it
  ([effect-at] keys on the name); a dependent multi-face handler is untested;
  overloaded servant members and several faces on a mixed handler are
  first-slice cuts (dependencies were lifted 2026-10-20); one lock behind several faces has no backend
  representation; generic-instance dependencies stay fusion-pinned (the
  representation now exists, so lifting the `handler_handle_deps` exclusion is
  engineering); a `with` item may not have dependencies of its own, and `main`'s
  platform-effect parameters cannot be captured as handles.
- **`local` inference** — the checker writing `local` for you, lifting the
  virality down local-trafficking call chains (the deduction pattern: written
  validates, unwritten infers). **Note (user, 2026-09-26): the meaning of `local`
  is itself being revisited** — a round of questions about `println`'s
  `local Console` dependency was deferred with "I might have misunderstood what
  `local` means", so re-read [use-local] and [effect-local] with the user before
  building anything here.
- **`fn qualifies@Positive`** — migrating qualifier bodies' `fn qualifies` to the
  `@`-scoped shape canonicals used. Note that the shape it would migrate *to*
  changed on 2026-09-26 [fn-attached], so this is now "should a qualifier's
  `qualifies` be declared on its subject type?" and wants re-deciding rather than
  implementing. Handler members stay put: they interact with handler state.
- **Constants: literal establishment and constant subtyping** — the refinement
  round's two remainders. Literal establishment is `listen(8080)` proving itself
  (compile-time evaluation of `qualifies`); constant subtyping is
  `InRange(10, 20)` fitting an `InRange(0, 100)` position, which needs
  per-qualifier semantics for what the constants *mean* — **DECISION**-shaped
  when it is wanted.
- **`enumerate`'s claimed `index` field and a claimed `keys` iterator** — left out of
  claim minting by design: a dependent claim on a struct field names a value the
  struct does not contain, and the map iterator walks a key snapshot. The snapshot
  form (`keys -> List<KeyOf(map) K>`) waits for step 6's variance round.
- **The `Bytes` span twin** needs same-name-different-subject value slots.
- **Binding a view of a temporary** is refused for now (user, 2026-09-11); the
  possible automation is hoisting the temporary into a fresh local, which is what
  the user writes today — not free of judgement, since the temporary then lives to
  the end of the block and a hoist inside a loop changes how often it is built.
- **A runtime file name colliding with an emitted std module** — emission
  refuses when two files claim one path [backend-companion]; the
  workaround is still a rename each time — `hosttime.{rs,kt}`, now
  `throwsignal.kt`. The durable fix, unscheduled: namespace the runtime under
  `salvo_rt/`, which touches every golden, every example and the documented
  `kotlinc`/`rustc` invocations, so it wants its own slice. §0j steps 5, 7 and
  9 move most runtime files into std, which may leave too little to be worth
  it.
- **`to_str(Duration)` stops at seconds**, and there is no `to_str` for `Instant`
  or `Tick`: a wall-clock text form is a date (the calendar layer's), and a
  monotonic reading has no rendering beyond its number. **Cancellation is not in
  the timer surface** (recorded by decision), and **the wall-clock layer is
  designed but unbuilt** — `DateTime` as the calendar view of an `Instant` in a
  zone, `Period`, the two bridges, and a `WallClock` effect whose member must
  **not** be named `now`.
- **The unified test clock fakes `Ticker`; the `Clock` face is untested**, and a
  handler that waits on a *positive* deadline still wedges a `ManualTime` test —
  though it now says so, via the deadlock report. Every clock reading through the
  unified form is a round trip, which is the stance's remaining cost.
  Scheduler-owned virtual time now exists under `test actor` [test-actor];
  whether `ManualTime` and the unified test clock stay, for plain tests, or
  the `time` example moves to an actor test, is open (asked 2026-10-03).
- **`test actor` follow-ups**: services other than the scheduler and the
  timers keep their state across actor tests (the routing table, the stream
  table), which a test using `MemTransport` could notice; `test property`
  will generate the seed. `std.test`'s `trapped_by` and the runtime's
  `guarded` are still two primitives (item 0, point 4).
- **The parked-obligation gap in the deadlock graph**: an actor gated on a token a
  *task* must discharge has a wait-for edge pointing at no effect node.
- **Array elements never narrow**, **deduction inference does not track
  bare-parameter value flow out of branch/loop tails as a move**, **module
  reachability is conservative for non-fn names**, **a private type in an
  exported signature is an opaque type and nothing checks the author meant it**,
  **struct destructuring ignores predicate-qualifier field overrides**,
  **repeating the *same* qualifier in a nested group needs an annotated
  intermediate `let`**, **`Byte` is not operator-numeric**, and **generic
  (`Ty::Var`) operands stay lenient** — each documented where its rule lives.
- **LSP**: `[symbol]` resolution is name-based over the AST rather than
  import-visibility-exact [doc-symbol-ref]; incremental analysis and a cached
  std front-half are now scheduled (section 5); no
  `positionEncoding` negotiation for UTF-8-native clients; signature *hover*
  covers fn decls only (effect members and define fns have no `FnKey`); the
  def-site table is name-keyed, so go-to-definition on a shared effect-member
  name lands on one declaration; and hovering a fate *root* to see what derives
  from it is not built.
- **Fresh-suite speed, remaining steps toward ~10–15s**: the CLI suites (each
  spawns `salvo run`/`compile` and pays its own kotlinc), the rust codegen suite
  (a shared-runtime batch or precompiled `libcore`), and running the batched
  Kotlin programs in one JVM instead of one `kotlin` launch each. Past those the
  floor is the matrix size itself.
- **Generic `is`/`!is` constraints** (parked idea, user 2026-11-14): bounds
  on a type parameter such as `K !is Union | None` and `canbe linear & Mut`,
  over kinds (`Struct`, `Union`, `Tuple`, `Opaque`, `FnType`) plus `None`.
  Defaults allow everything, `!is` excludes, and `canbe` stays for the
  off-by-default permissions. At most one `is`/`!is` test (a `|` list) and
  one `canbe` list (`&`) per parameter. Not needed now that keys are to be
  defined by implicits (a type is a key when its container's `?hash`/`?eq`
  or `?cmp` slots resolve at it).
- **Kotlin `Bytes` as two cases** (user 2026-11-14): a mutable and an
  immutable `Bytes` on Kotlin, so a `Bytes` key cannot change under a map
  once std declares `hash(Bytes)`.
- **The container-name sites that are not about keys** (user 2026-11-14):
  the host boundary (`boundary_plan`, the canonical maps), copy plans
  (`copyplan.rs`), the wire format (`wire.rs`), the explanations in
  `linear_position_reason`, the IR's builtin list (`ir/build/erased.rs`) and
  the Rust path step (`ir_emit/paths.rs`) name std's containers for their
  runtime shape. Make them declarative in std some day, as keys are to be.
