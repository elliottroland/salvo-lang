# Error traces: build plan

The plan for building the decisions of ERROR_TRACES.md section 0 (user, 2026-12-17). It follows AGENTS.md, "Large changes: plan, review, then build". Written 2026-12-20 against main at da4962c85, with the naming build at P8c landed and P9, P10 not yet done. **Status: Hard stops 0b and 1 passed (2026-12-20); the revisions they brought are in section 0a, which wins over the older text below where they differ. Revised after review rounds 1 and 2 (see notes/ERROR_TRACES-plan-review.md); the user answered section 0's questions on 2026-12-20 (`notes/ET-answers.md`) and Hard stop 0 passed that day; the answers are applied below.** The work runs on `main`: no project branch, no final merge. Internal compiler names (the IR type `Hop` of a recorded site, the Rust constants `HOP`, `HOP_CALL`, `HOP_CAUGHT`, the runtime node field `hop`) keep the old word; the std type, its field and its prose say "element". Nothing in this file changes the compiler. **The build starts after the naming merge** (the naming build done and retired, COMPLETED.md "The naming rework"; `main` clean); every Salvo example below is written in the naming build's syntax (`import std/throw/`, `Type.fn`, `self.k`, module paths with `/`, unique full names).

Evidence marks: **run** (a scratch program with `target/debug/salvo` on 2026-12-20, deleted afterwards), **grep** (read in the tree today), **spec** (read in docs or specs), **unverified**. The binary in `target/` may predate the naming syntax, so scratch programs were written in the syntax it accepts; they check lowering, not spelling.

## 0. Resume here / Summary for approval

### 0a. Revisions after Hard stops 0b and 1 (user, 2026-12-20; they win over the text below)

**Hard stops 0b and 1 passed on 2026-12-20.** D0's docs were read (feedback applied, below) and E0's numbers were read; Q-F is answered. The text below still says `ControlFlow`, `Break`, `Continue`, `elided` and `…` in places; read them as follows.

- **Q-F: the value class.** A throwing function on Kotlin returns `salvo.Try<T, M>`: an `@JvmInline value class` over one `Any?` (success holds the value itself, failure holds a `salvo.Thrown<M>` marker with the message and the trace), written in this order (success type first, as Salvo's `Result<T, E>`). The emitter has a **forwarding rule**: where a call's result is returned unchanged and the caller's `T` and `M` match, the callee's `Try` is forwarded as is (no unwrap, no rewrap). Primitive-specialised returns (`ContinueInt` style) are deferred; ROADMAP records them for a hot primitive-returning throwing loop. The no-inlining row of E0 is a worst case, not a veto. Host `.kt` files that touch throws use non-mangled helpers (an extension function on a value class gets a mangled name). Everywhere this plan says Kotlin `salvo.ControlFlow`, `Continue`, `Break` read `salvo.Try`, the success value, and `salvo.Thrown`; Rust keeps `ControlFlow<Thrown<M>, T>`.
- **Names.** `Try` and `Thrown<M>` (a message plus its trace) are the carrier names on both backends: Kotlin's failure marker, Rust's `Break` payload.
- **E0's findings that change the plan.**
  1. *Harness elements land in the user's annex* (`k/test`, at the test block's name), not in `std/test/kinds`. T1 marks (`site: None`, or a marked site) the nodes copied from a stamped test kind (`origin::stamp_of` knows) so the harness's own call and `try` record no element; **T4 drops its "drop the harness's elements by module" step**, since nothing is recorded for them. T1's acceptance names it: a stamped body's sites; T4's CLI tests show no harness element.
  2. *Trap places already print `/`* (`std/core/list:153:12`, `k/test:3:12`). T2's Q-B work is to pin it with a test, not to change `trap_location`.
  3. *A throw inside a non-inline lambda* returns that lambda's own `Try`; kotlinc refuses `return@try`, `break` and `continue` across a non-inline lambda, which matches Salvo (the same on Rust closures). `kotlin_returns.sv` covers it.
  4. *`Thrown<M>` on Rust:* a throwing function's `ControlFlow` grows by 8 bytes when `T` is smaller than the message and not at all when `T` is a `Result`, a list or a larger value; only an `Int` message with a small `T` grows by 16 (E0 item 6). T2 reports the largest example before and after.
  5. *The remote-proxy wire test:* a `Result` keeps its trace through a local send even on a protocol with a wire form (both backends, E0 item 5); only encoding for a remote proxy drops it. T2's `wire_drop.sv` must use a remote proxy (the network area's memtransport cases), and `[error-trace-wire]` says so.
  6. *Measured costs.* Std's Kotlin bytecode grows 0.06% (K1) to 0.14% (T3) (std throws in 7 places); a user throwing call site grows by about 107 bytes with the value class; the 15% veto is not approached.
- **D0 feedback (Hard stop 0b), applied to the docs and binding on the code.** (1) A trace of up to 64 elements prints whole; a longer one keeps 16 innermost and 47 outermost and prints a line `... N elements ...` (`... 1 element ...`) where it was cut. (2) `caused by:` is flush left. (3) No user-visible word "elided" and ASCII only in every printed text: a cut cause chain ends `... N causes ...` (`... 1 cause ...`); the fields are `omitted` and `causes_omitted` (the plan's `elided`, `causes_elided`). (4) `?: throw(_)` on a hand-built `Err` starts a trace with a `Throw` element. (5) Element places: Call at the callee's start, Caught at `try`, Throw at `throw`.

### What gets built

```salvo
import std/throw/

// A failure carries the path it travelled. A caught `Err` keeps it in a hidden field.
fn parse(str: Str) [Throw<Str>] -> Json {
    let result = try { ParsingJson.parse(Mut ParsingJson { str, pos: 0 }) }
    when result {
        is Ok json { return json }
        // a new failure whose cause is the caught one; its trace is kept below
        is Err err { throw(pretty_err(str, err), cause = result) }
    }
}

fn load(path: Str) [Throw<Str>] -> Json {
    let r = try { parse(read(path)) }
    return r ?: throw(_)                   // continues r's trace, adds a `rethrow` element
}

test "trailing" {
    let r = try { load("a.json") }
    println("${ErrorTrace.from(r)}")           // ErrorTrace? : None for an Ok or a hand-built Err
}
```

- **Recording.** `throw(m)` starts a trace; each call of a throwing function that passes the failure on adds an element; the `try` that catches it adds one; `?: throw(_)` continues the trace; `throw(m, cause = r)` starts a trace whose cause is `r`'s. An element is a constant string (kind, `module:line:col`, enclosing function), so the text is the compiler's and is identical on both backends. Recording runs only on the failure path.
- **Store (C2).** The trace travels in the failure (`ControlFlow::Break(Thrown<M>)` on Rust, `salvo.Break` on Kotlin) and stays in the caught `Err` of std's `Result` as a hidden field. A trace is an immutable shared list, so `copy` shares it. Equality, hashing and ordering ignore it; a hand-built `Err(x)` has none.
- **Kotlin stops using exceptions for throws.** A throwing function returns `salvo.ControlFlow<M, T>` as Rust returns `ControlFlow<M, T>`; each throwing call site propagates the way Rust's `Break` arm does. `ThrowSignal`, the message tags and the generic re-tag wrapper are retired; the message is converted into the landing row at each element as Rust does (`into_union`).
- **Reading.** `ErrorTrace.from(r)` in `std/throw/` returns an `ErrorTrace?` (a struct of elements and an optional cause, with a `to_str`). `salvo test` prints it as detail lines under a failed test.
- **Docs.** Throwing.md gets "Where a failure came from" and the context-pattern section (decision Q8); Testing.md's "What a failure reports"; LANGUAGE_SPEC rules `[error-trace*]`; backend specs.

### Package order

| # | Package | Ends how | Stop |
|---|---|---|---|
| D0 | **Docs first.** Throwing.md ("Where a failure came from", the Q8 context pattern), Testing.md's report format, the `[error-trace*]` rules, std's doc comments as declaration stubs committed in `docs/compiler/error-trace-std-stubs.md`; no compiler change | docs in the working tree, uncommitted (each package commits the part it makes true); exit gates in D0 below (wiki regenerated, doc-example checks, docs tests) | **Hard stop 0b**: the user reads them |
| E0 | Spikes and measurements, no compiler change committed (item 5, the Kotlin in-process send, runs **first**, before Hard stop 0b): Kotlin returned-result encodings (sealed class against sentinel) timed on a throwing-call loop; the `try` lowering with `break`/`continue`/`finally` in kotlinc 2.4; bytecode growth of std's Kotlin output; what `origin::landing` gives a stamped test body's call. Numbers in `notes/ET-E0.md` | numbers | **Hard stop 1**: the user reads the numbers and settles Q-F (and Q-E if E0 refutes it) |
| K1 | Kotlin returns `ControlFlow` (no traces yet): fn types, calls, `try`, fn values, generic rows; `ThrowSignal`, tags and the re-tag wrapper deleted; every existing throwing test passes unchanged; `[kt-throw-return]` | green | |
| T1 | Core: the `cause` argument of `throw`; IR facts `Throw.origin`, `Throw.cause`, `site` on throwing calls and `try`; the trace read of a narrowed or moved payload; every IR walker visits the new reads; `ir::trace` label and site text; both backends ignore the new fields (no backend-spec rule: nothing is emitted) | green | |
| T2 | Rust: `Thrown<M>`, the trace runtime, the hidden field of `Result`'s `Err`, elements, wire drop; std's `ErrorTrace`, `ErrorTraceElement`, `ErrorTrace.from` with its Rust intrinsic and `to_str` (the D0 stubs, moved verbatim); owns the `ABI_REVISION` bump; the trap spelling of Q-B; `[rs-trace-thrown]`, `[rs-trace-hidden-field]` | Rust green; Kotlin parity cases marked `BACKENDS: rust` | |
| T3 | Kotlin: the same on `salvo.Break` and `Result.Err`'s body property; the Kotlin intrinsic; regenerates `lib/platform` again; the `BACKENDS: rust` marks removed; `[kt-trace]` | green, fresh run | **Hard stop 2**: both backends print identical traces; the user reads the report format on real failures |
| T4 | The harness: `Failed.detail` from the trace in the three test kinds, the report, `expect_eq` and the JSON case in a golden; `[error-trace-test]` implementation tags | green | |
| T5 | **Reconciles** D0's docs with what was built (examples flipped to checked, numbers from E0, any drift), ROADMAP, COMPLETED; ERROR_TRACES.md and this plan retired | green, full run | **Hard stop 3** at the end (no merge) |

**Entry rule for every package: Hard stop 0 is settled** (Q-A to Q-E, Q-G, Q-H, Q-I, Q-J are answered in this file or in `notes/ET-answers.md`). T1 and T2 (and so T3 to T5) additionally require D0 approved at Hard stop 0b; E0 runs in parallel with D0. K1 and T1 touch different code and run in parallel (worktree lanes, AGENTS.md step 7). T2 needs T1; T3 needs K1, T1 and T2's runtime shape; T4 needs T2 and T3. The work is on `main`: no project branch, no final merge (user, 2026-12-20). **Red between packages is allowed** (user rule for builds): expected red windows are only T2 to T3 (the two backends differ in trace parity cases, which are marked, so the suite stays green) and any package whose reviewer round is pending. D0 is not committed on its own (the yes/no line below, answered no): its text stays in the working tree for Hard stop 0b, and each package commits the part it makes true, so main never carries docs ahead of code. Full gates (warm `cargo nextest run --no-fail-fast`, warning-free `cargo build`) at the end of K1, T1, T2, T3, T4, T5; one `SALVO_E2E_FRESH=1` run at the end of T3 and at T5, because K1 and T3 change what both toolchains compile.

**Yes/no for the user: answered no (2026-12-20).** D0 is not a docs-only commit and there is no `error-traces` branch. D0's text is written in the working tree and read there at Hard stop 0b; T1 and T2 commit their parts (the `cause` rules and the `throw`/checker text with T1; the reader, stubs moved into std, `Result` and trace text with T2); T5 reconciles the rest.

### Questions the user must answer before code

Each has options, a recommendation and an example. Q-A to Q-C, Q-I and Q-J are the language- and std-visible ones; Q-D to Q-H shape the build. **All of them were answered on 2026-12-20 (Hard stop 0 passed; each answer is marked on its question below and recorded in `notes/ET-answers.md`); Q-F is answered with E0's veto thresholds, so E0's numbers confirm it rather than open it.** Section 0 of ERROR_TRACES.md fixed the decisions Q1 to Q8; the questions below are the ones the plan found open, and one of them (Q-G (a)) departs from that section's wording, flagged where it occurs.

**Answered (Q-A): as recommended, (a).**

**Q-A. What does an `ErrorTrace` print, and what does `salvo test` show?** Innermost first; `kind`, `module:line:col`, `in` the enclosing function's full name (naming Q-E spelling); a cause prints under `caused by:`. The harness shows it as detail lines under the failure.

- (a) One line per element, kind first, aligned. For the example above under `salvo test`:

  ```text
  test json :: trailing ... FAILED
      Expected end of JSON definition:
  `1 2`
     ^
      throw    json:145:9       in json/ParsingJson.next_json
      call     json:105:15      in json/ParsingJson.parse
      caught   json:105:9       in json/parse
      throw    json:109:22      in json/parse
      call     json.test:3:15   in test "trailing"
  ```

  With the cause form the outer failure prints first and the cause under `caused by:`; a trace longer than 64 elements prints its innermost 16 and outermost 47 elements with `… 1203 elements elided …` between (the stored form is capped the same way, so deep recursion is bounded).
- (b) The Zig layout: location first, the source line indented under it. Needs the source text at run time, which Salvo does not embed. Not recommended.
- (c) One line, `a <- b <- c`: no room for locations. Not recommended.

**Recommendation (a).** `to_str` is Salvo code in std, so both backends print the same text by construction. The element kinds are `throw`, `call`, `caught`, `rethrow`; a lambda is `in json/parse.<lambda>`; the test body is `in test "trailing"`; the harness's own elements (`std/test/kinds`) are dropped from the report.

**Answered (Q-B): as recommended, (a).**

**Q-B. The element's module spelling, and the traps.** Traps print `salvo: … at std.core.list:153:12` today (Testing.md line 533; `trap_location` renders the module with `.`; the naming build does not touch it, **grep**). Hops use the naming build's `/` (`std/core/list:153:12`).

- (a) Elements with `/`, and traps change to `/` in the same package (one function, `ir::trap_location`; about 150 snapshot, test and doc lines that spell a trap location).
- (b) Elements with `/`, traps keep `.`: two spellings of one location in one failure report.

```salvo
test "a" { expect_eq(1, 2) }           // failure report element:  std/test:148:9
test "b" { let xs = [1]; let _ = xs[3] } // trap:  salvo: index out of bounds at std/core/list:153:12
```

Under (a) both lines use `/`. Under (b) the first prints `std/test:148:9` and the second `std.core.list:153:12`, in one report.

**Recommendation (a):** one location spelling, one change. The trap spelling change is made in T2 (the first package whose report prints an element); D0 documents the `/` spelling in Testing.md.

**Answered (Q-C): as recommended, (a), with one change: the reader is `ErrorTrace.from(r)`, a dotted function in `ErrorTrace`'s namespace (`fn ErrorTrace.from<T, ...E>(r: Result<T, ...E>) -> ErrorTrace?`), not a free `error_trace(r)`. It is not a `constructor fn` because it returns an optional.**

**Q-C. What `ErrorTrace.from(r)` answers, and which throws continue.**

- (a) `ErrorTrace?`: `None` for an `Ok` and for a hand-built `Err(x)`; `?: throw(_)` on a hand-built `Err` starts a trace at that site (the report still shows one element). `throw(m)` always starts one, also `is Err e { throw(e) }` (decision Q2b: what is written wins; `cause = result` or `?: throw(_)` is how to keep a path). Which messages continue is Q-J.
- (b) An empty `ErrorTrace` (no elements, `to_str` says `no trace recorded`) instead of `None`.

```salvo
let a: Result<Int, Str> = Err "x"          // hand-built
ErrorTrace.from(a)                              // (a): None    (b): ErrorTrace with no elements
let b = try { fail() }
ErrorTrace.from(b)?.to_str()                    // the elements
```

**Recommendation (a):** "no trace" and "a trace" are different facts, and `?:` supplies a default where one is wanted.

**Answered (Q-D): as recommended, (a).**

**Q-D. What carries the hidden field, and what it does to layout.**

- (a) Only std's `Result` (`known::RESULT_TYPE`, the same compiler-known union `try` produces): its single physical `Err` arm gets the trace. On Rust the enum becomes `Err(E, Trace)` with `Trace` one pointer (`Option<Arc<Node>>`, niche 8 bytes): a `Result<i32, String>` grows from 24 to 32 bytes. On Kotlin `Err` gets a body property `var trace`, so `equals`, `hashCode` and `copy` of the data class ignore it and `Err(v)` still compiles. Rebuilding conversions (a `Result<Int, A>` widened into `Result<Int, A | B>`) copy it.
- (b) Every union arm named `Err`. (c) An opt-in marker on the union. Both widen the change to user types with no use today.

```salvo
let r = try { fail() }            // Result<Int, Str> with a trace (hidden)
let both = [r, r]                 // copy: both elements share one trace
r == Err "x"                      // true: equality, hash and order ignore the trace
when r { is Err e { println(e) } }   // e is the payload only; the trace stays in r
println("${r}")                   // Err(x): interpolation prints no trace
```

Where the hidden field is carried or dropped (decided with this question; D0 documents it):
- **Carried:** `copy`, a lent form of the `Result` (`lent_enum_decl` mirrors the field), `rewrap` and the widening of a `Result<Int, A>` into `Result<Int, A | B>`, and a std function that forwards an existing `Err` (T2 audits each `Err(x)` rebuild in `result.sv`, `both` at ~190 to 244 included, and lists in `notes/ET-T2.md` which forward and which construct; the rule: forward the received `Err`'s trace, construct no trace).
- **Dropped:** a pattern binding (`is Err e` binds the payload), interpolation, a hand-built `Err(x)`, a wire-form send (Q-E), and the conversion of a `Result` into a **free union** `Ok T | Err E`, which is a separate enum with no hidden field (the reverse direction yields a hand-built, trace-less `Err`).

**Recommendation (a).** Host code builds `Err` in 7 Rust and 13 Kotlin places (**grep**, `lib/platform`, excluding generated `*.sv.*`): Rust ones become `Result::err(x)` (no trace); `ABI_REVISION` (`crates/salvo-core/src/abi.rs`) is bumped and the generated files regenerated.

**Answered (Q-E): as recommended, (a); E0 item 5 checks the Kotlin premise.**

**Q-E. A `Result` sent in a message.** Decision Q2c says it drops its trace "at the wire". **grep:** a send is `salvo_send(target, Box::new(msg))` (the value moves, nothing encodes) unless the protocol has a wire form (`protocol_hash`), where `salvo_send_wire` encodes. So only wire-form protocols drop; an in-process send keeps the trace in the moved value, on both backends.

- (a) As decided, literally: the codec writes the payload and reads back an `Err` with no trace; in-process sends keep the trace. Identical on both backends if Kotlin's in-process send also moves the value (**unverified**, checked in T3).
- (b) Strip on every send: needs a deep walk of every message value. Not recommended.

```salvo
// schematic; actor spelling per docs/language/Actors.md
let r = try { fail() }
send(worker, Report(r))        // worker prints ErrorTrace.from(msg.r):
                               //   plain protocol:      Some(trace)  (value moved in a Box / the same object)
                               //   wire-form protocol:  None         (the codec writes the payload only)
```

**Recommendation (a).** The text of `ErrorTrace.from` on a received `Result` then depends on the protocol (wire form or not): say so in Throwing.md. Whether Kotlin's in-process send moves the value is checked in E0 item 5, which needs no compiler code (a scratch actor program in `tmp/`), so it **runs before Hard stop 0b** and D0's Q-E text is written from its result (`notes/ET-E0.md`); if it copies through a codec, Q-E reopens at Hard stop 0, before D0 is read.

**Answered (Q-F), final at Hard stop 1 (2026-12-20): the value class `salvo.Try<T, M>` (section 0a); the sealed `ControlFlow` below was the first answer and E0 measured it past the 3× veto on the realistic row (5.4×), the value class at 2.3× (Int) and 1.0× to 1.5× (reference returns). Primitive specialisation deferred.** The text below is the question as first asked.

**Q-F. The Kotlin encoding of a returned result.** For `fn load(p: Str) [Throw<Str>] -> Int`:

- (a) A sealed class, `salvo.ControlFlow<B, C>` with `Continue(value)` and `Break(message, trace)`: well typed, the same shape as Rust; every successful call of a throwing function allocates a `Continue` (the JIT may remove it), and a primitive `T` is boxed in it.
- (b) A sentinel: the function returns `Any?` and a `salvo.Break` instance means failure: no allocation on success, a primitive `T` is boxed through `Any?`, and the cast at each call site is unchecked by kotlinc (a missed check is a `ClassCastException`, not a compile error).

**Recommendation (a), with E0's numbers as the veto**: keep (a) unless a loop of 10^8 throwing calls is more than 3× slower than today's exception encoding on its success path, or std's Kotlin bytecode grows more than 15% (**the user's thresholds, 2026-12-20**). Only four std files declare `Throw` (`throw.sv`, `test.sv`, `test/property.sv`, `args.sv`, **grep**), and `[E]` cannot bind a throw (`effect-var:throw`, **grep**), so no std loop calls a throwing function today; the cost lands on user programs that throw. The emitter keeps two helpers (`cf_continue`, `cf_unwrap`) so (b) is a local change if the numbers ask for it.

**Answered (Q-G): (a) for now; rethink if it bites.**

**Q-G. Platform functions.** **Option (a) below departs from ERROR_TRACES.md section 0's Q3 wording** ("visible in platform functions too"): under (a) a platform function does not take part in tracing at all; the trace starts at the Salvo call that turns its `Result` into a throw. Today a `platform fn` may not declare effects (**run**: "`platform fn host_fail` may not declare effects: its body is host code"), so none can declare `[Throw<M>]`; host files report failure by returning a `Result` they build (the 7 + 13 sites of Q-D), and the generated host ABI for `Result` follows Q-D. A host function that calls a Salvo callback sees a plain return, because a callback parameter cannot throw (`[E]` cannot carry `Throw`; **grep**: the `inline` host functions in `platform/std/core/map.kt` take hash and equality callbacks that cannot throw).

- (a) Keep it: nothing in the host sees `ControlFlow`; a failure stays a `Result` value, built by a host helper with no trace; a std wrapper that turns it into a throw starts the trace at its `?: throw(_)`.
- (b) Allow `[Throw<M>]` on `platform fn` and `intrinsic fn`: the host returns `ControlFlow<Thrown<M>, T>` (Rust) or `salvo.ControlFlow` (Kotlin) through helpers `Thrown::new(m)` and `salvo.Break(m)`. No std function would use it; it is a new capability with no user.

```salvo
platform fn read_file(path: Str) -> Result<Str, Str>        // host builds Err("no such file"): no trace
fn load(p: Str) [Throw<Str>] -> Str { return read_file(p) ?: throw(_) }
                                // (a): the trace starts here, one element at this line
// (b) would also allow:  platform fn read_file(path: Str) [Throw<Str>] -> Str   (refused today)
```

**Recommendation (a).** Nothing exercises (b), and (b) adds a host ABI shape to maintain. If you meant (b), say so and K1 and T2 each gain a package item.

**Answered (Q-H): as recommended, (a).**

**Q-H. The checker side of `cause`.** `throw(m, cause = r)`: `r` is any `Result<T, ...E>` (any `T`, any error row), read without consuming; a non-`Result` is `throw-cause:not-result`; `cause` is named only; an `Ok` cause adds nothing. A `Result` whose payload is linear is refused as everywhere a linear value is live across a throw ([Throwing.md, Linear values and throws](docs/language/Throwing.md)).

- (a) A checker rule on the `throw` call (it is already special-cased as `CalleeKind::Throw`), with a documented second parameter on `std/throw/`'s `throw`.
- (b) A real second parameter on the `Throw` effect member: `fn throw<T, ...E>(message: ...M, cause: Result<T, ...E>? = None) -> Never`.

```salvo
throw("bad", cause = r)        // (a) and (b) accept the same call; they differ in how `throw`'s signature is documented
```

**Recommendation (a):** the member's row parameters make (b) a generic member of an effect, which the language has no other case of.

**Answered (Q-I): as recommended, with `Hop` renamed `ErrorTraceElement`, held in the field `elements` of `ErrorTrace` (`t.elements`, `t.elements.size()`); the kind union is `ErrorTraceElementKind` (arms `Throw`, `Call`, `Caught`, `Rethrow`); the field is `function`; cap 64 (innermost 16, outermost 47) with `elided: Int`; the cause chain is capped at 16 with `causes_elided`.**

**Q-I. The std API of `ErrorTrace` and `ErrorTraceElement`.** These are public std types, so their shape is a std API decision. The sketch of section 4 is:

```salvo
export struct ErrorTraceElement { kind: Str, at: Str, fn: Str }
export struct ErrorTrace { elements: List<ErrorTraceElement>, cause: ErrorTrace? }
```

Four sub-questions:

1. **`kind`: a `Str` or a union?** (a) `Str`: the text an element is stored as. (b) a named union `ErrorTraceElementKind` with arms `Throw`, `Call`, `Caught`, `Rethrow`, so `when element.kind` is exhaustive and a new kind is a compile error in every user `when`. *Recommend (b)*; `to_str` maps arms to the printed words. Example: `when h.kind { is Throw { "throw" } is Call { "call" } ... }`.
2. **Is the element list public?** (a) `elements: List<ErrorTraceElement>` public, innermost first. (b) private, read through `elements()` iterating `ErrorTraceElement` and `ErrorTrace.depth()`. *Recommend (a)*: a test may assert on elements (`ErrorTrace.from(r)?.elements[0].kind`); the cost is that the cap below is observable.
3. **The cap.** 64 elements, split innermost 16 and outermost 47 and one elision marker, observable as `elements.size()` and a new field `elided: Int`:

   ```salvo
   fn down(n: Int) [Throw<Str>] -> Int { if n == 0 { throw("bottom") } return down(n - 1) }
   let t = ErrorTrace.from(try { down(10000) })?
   t.elements.size()       // 63: the innermost 16 and the outermost 47 (the elision marker is `elided`, not an element)
   t.elided            // 9939: 10002 recorded elements (1 throw, 10000 call, 1 caught) minus the 63 kept; deep_recursion.sv pins it
   ```

   Options: (a) 64 with 16/47; (b) 128 with 32/95; (c) uncapped, rejected (a 10^6-deep recursion stores 10^6 nodes). *Recommend (a); the numbers are the user's call.* Keeping the outermost 47 shows who started the work, the innermost 16 where it failed.
4. **The `fn` field.** `fn` lexes as the keyword, so `element.fn` does not parse. Options: `function`, `scope`, `in_fn`. *Recommend `function`.* The name appears in the spec, the docs and `to_str`.

**Cause chains.** The cap above is per trace. A retry loop `loop { let r = try { step() }; if r is Err { prev = r } ... throw("again", cause = prev) }` links each failure's trace to the previous one, so the chain grows with the retries even though each trace is capped. Options: (a) cap the chain at 16 causes (the newest kept, the older dropped and counted in `causes_elided`); (b) no cap, document that a loop that chains causes keeps all of them alive (as a linked error chain does in any language). *Recommend (a)*, for the same reason as the element cap.

**Answered (Q-J): as recommended, (a): only a message exactly `_` continues; harness-synthesised rethrows always continue.**

**Q-J. What continues a trace.** `?: throw(_)` continues `r`'s trace. What about other throws that use `_`?

```salvo
fn a() [Throw<Str>] -> Int { let r = try { b() }; return r ?: throw(_) }              // continues
fn c() [Throw<Str>] -> Int { let r = try { b() }; return r ?: throw(wrap(_)) }        // ?
fn d() [Throw<Str>] -> Int { let r = try { b() }; return r ?: throw("ctx: ${_}") }    // ?
fn e() [Throw<Str>] -> Int { let r = try { b() }; return r ?: throw("ctx: ${_}", cause = r) } // new trace, caused by r's
```

- (a) Only a message that is exactly `_` continues; `c` and `d` start a new trace whose origin is `fresh`, with one `throw` element at that line, and `e` is how to keep the old path under a new message. Decision Q2b's rule (what is written wins), applied literally.
- (b) Any message that mentions `_` continues. A rewrapped message then carries a path that `to_str` shows under a message it does not describe.
- (c) Every `?: throw(...)` continues.

*Recommend (a).* **Compiler-synthesised escapes** (a `[test]` body's escaped throw, `test_escape`, with its Rethrow, Fill and Name texts) are not written by the user: they always continue the outcome's trace (`Continue(__outcome)`), so a failure's path survives the harness filling in a message. Say if you want them to follow (a)'s literal rule instead.

### Hard stops

0. **Passed 2026-12-20.** The user settled Q-A, Q-B, Q-C, Q-D, Q-E, Q-G, Q-H, Q-I, Q-J (the section 0 list above; Q-F waits for E0's numbers). Answers are recorded in `notes/ET-answers.md` and as edits to this file. Every package's entry names this stop.
0b. **Passed 2026-12-20**, feedback applied (section 0a). After D0 (and E0 item 5, which has already answered Q-E): the user reads Throwing.md, Testing.md, the `[error-trace*]` rules and the std doc stubs as the specification the code will be built to.
1. **Passed 2026-12-20.** After E0: the numbers; Q-F settled as the value class; Q-E not refuted.
2. After T3: both backends print identical traces; the format on real failures (Q-A) re-read by the user.
3. After T5, before the plan retires (there is no merge: the work is on `main`).

Anything language-surface found mid-package stops the package, writes `notes/ET-<package>.md`, keeps the tree and asks.

## 1. Starting state and preconditions

- `main` after the naming merge (the naming build done and retired: the `Names-and-Modules` docs, `salvo fmt`, dumps in the `/` spelling). Today (**grep**) the tree has uncommitted naming-era edits and untracked `demo/`, `.vscode/`, `SLICES.md`, `DATA_STACKS.md`, `PROJ_TODO.md`, `tmp-clean.log`, which this build never touches; any uncommitted work is moved to a local `wip/<name>` branch, never stashed.
- The work is on `main` (no branch, no merge); each package commits green (or marked) states with explicit paths; nothing is pushed. `tmp/` is emptied after each commit except `tmp/timelog.txt`; resumable notes go in `notes/ET-<package>.md` (gitignored). Lane worktrees under `target/wt-<lane>` for K1 and T1.
- kotlinc 2.4.0 on JRE 26 is installed (**run**), so the Kotlin toolchain tests run.
- The user's `demo/json.sv` is read only. Its two `parse_json` functions need distinct full names after the naming build ([fn-unique]); the examples here call the inner one `ParsingJson.parse`.

## 2. Verification of ERROR_TRACES.md against today's code

| Claim in the survey | Today | Verdict |
|---|---|---|
| Rust `propagate` in `body.rs` ≈ 8175 | `fn propagate` at **8203** (`return ControlFlow::Break({conv})`, or `break 'tryN Err(..)`) | drift +28 |
| Rust call lowering ≈ 9433 | `propagate` has **three** callers: **4177** (the `Throw` arm: it *starts* a trace), **8710** (a fn-typed local's call) and **9474** (a named call): the last two *pass one on* (the survey names one site) | drift, three sites |
| `try` on Rust: labelled block | `ExprKind::Try` at `body.rs:4182`, `'tryN_` label, `Err` built with `arm_path` | holds |
| Kotlin `Throw` arm ≈ 2226, `signal_of` ≈ 2318 | `Throw` arm **2294**, `signal_of` **2388**, `try_expr` **~2412** (catch at 2489), re-tag wrapper **2622** (survey: 2552) | drift +68 to +70 |
| `ThrowSignal` extends `RuntimeException(null, null, false, false)`, `runtime/throwsignal.kt` | holds (5 lines); named in `mod.rs`, `emit.rs`, `messages.rs`, two Kotlin test files | holds |
| `Expr.span` on every node; `Assert`/`Unreachable` carry `at: String` | `nodes.rs:790` `Expr { ty, span, kind }`; `Assert`/`Unreachable` `at` at 930, 934; built by `ir::trap_location` (`ir/mod.rs:31`) through `origin::landing`, so a copied or stamped node lands where a diagnostic would | holds, and `trap_location` is the reusable site text |
| `Throw { message }` | `nodes.rs:925`; built at `ir/build/body/exprs.rs:2256` and by `test_escape` at 1421 | holds |
| `r ?: throw(_)` throws "the removed `Err` payload" | **run** (`dump --phase generate-ir`): a `switch` whose else arm does `narrow __rest1_: Str = r` then `throw(read __rest1_)`. The `Throw` node does not name `r` | **new fact**: T1 must add the origin to `Throw`, since the narrowed payload has lost the trace |
| `Result` is `Ok T ?| Err ...E`, `result.sv:118` | holds; **run**: Rust `pub enum Result<T, E> { Ok(T), Err(E) }` with derives `Clone, Debug, PartialEq`; Kotlin `sealed interface Result<out T, out E>` with `data class Ok/Err(val value)`. A row of several error types is one `Err(E)` whose `E` is a free-union enum | holds; the physical `Err` is one arm |
| Kotlin `try` is `try { … } catch (__signal_: salvo.ThrowSignal)` and the arm is chosen by `tag` | holds, plus `kt-throw-tag` (union arms thrown by arm) and `kt-throw-generic` (re-tag) | holds; both go with K1 |
| "Kotlin's `inline` std functions pass a lambda's throw for free" (5.3b) | **stale.** The Kotlin emitter writes no `inline`; the host `inline` functions (`platform/std/core/map.kt`) take hash and equality callbacks that cannot throw, because `[E]` cannot carry `Throw` (`effect-var:throw`) | the "every effect-generic std function must propagate" cost does not exist |
| "Host `.kt` files that call Salvo callbacks would follow suit; how many was not checked" | **grep**: none take a throwing callback | none |
| "Whether any `platform fn` may declare `[Throw<M>]`" (7) | **run**: refused, "may not declare effects" | answered (Q-G) |
| The test harness reads the outcome off a `try` and prints detail lines | `std/test/kinds.sv` (`plain` 40–60, `actor` 68–79, `property` 102–118) wrap `[test.body]()` in `try`; `Failed { message, detail }` at `test.sv:295`; `print_verdict` prints `##salvo-test detail …` lines (`test.sv:459`), which `crates/salvo-test/src/report.rs:283` shows under the test | holds; the `detail` list is the slot the trace goes in |
| `expect_eq` throws at `std.test:148:9` | `throw(Failure {` at `lib/std/test.sv:148:9`; the module is `std/test` after naming | holds, spelling per Q-B |
| JSON case at `demo/json.sv` 99–111 (throws at 105, 109, 145) | the demo moved: `parse_json(Str)` at **132**, the inner `try` at **138**, the outer `throw(pretty_err(..))` at **142**, the inner `parse_json` at **171**, its `throw` at **178** | stale line numbers; the mock-ups here use the file's current ones only as examples |
| "two sites return a `try`, out of 151 `try`s" (5.3c) | **grep**: 143 `try {` over `lib`, `crates/*/tests` and `examples` | count drifted |
| Actor wire codec drops the trace | Rust `__enc_`/`__dec_` for `Result` (generated, `std/core/result.rs`) writes the payload only; Kotlin has a generated `ResultCodec`. But a local send is `salvo_send(.., Box::new(msg))` with no encoding | Q-E |
| `ROADMAP.md` lists Q1–Q8 as open | section 0 of ERROR_TRACES.md answers them; ROADMAP lines 75–81 still say "its questions are open" | stale (not edited here) |
| 5.3a and Q2b spell the cause form `from =` | decision Q2b: `cause` | the survey body is stale on the spelling |
| `error_path()` in Q4 | decision Q4: `ErrorTrace.from(r)` returning `ErrorTrace` | stale name in the body |

## 3. Code map (verified by grep, 2026-12-20; line numbers drift, names are the key)

**salvo-core**
- `crates/salvo-core/src/ir/nodes.rs`: `ExprKind::Throw { message }` (925), `Try { body }` (924), `Call` (847), `MemberCall` (850), `HandlerCall` (963), `OwnCall` (959), `Assert { at }` (930). `Expr.span` (790).
- `ir/build/body/exprs.rs`: `throw` callee at 2236–2257 (`CalleeKind::Throw`); `ExprKind::Try` built at 727; `test_escape` (~1385–1425, synthesised `Try`; the `Stmt::Narrow { from }` of the outcome at ~1406 and a `Throw` for each of the three `EscapeText` arms, Rethrow, Fill, Name); `fn location` (3888) over `ir::trap_location` (`ir/mod.rs:31`) over `origin::landing` (`origin.rs:25`).
- `types.rs:6926` `fn_type_throws`; `check.rs:~14800` `[throw-not-main]`; `check.rs:26374` the compiler-known `Result` lookup (`known::RESULT_TYPE`, `salvo-syntax/src/known.rs:49`).
- Diagnostics: `salvo-syntax/src/messages.rs` `throw_argument_count` (6629: "takes the throw message as its only argument"), `effect_var_throw` (772).
- `lib/std/throw.sv`: `effect Throw<...M> { fn throw(message: ...M) -> Never }`.

**Rust backend** (`crates/salvo-backend-rust/src/ir_emit/`)
- `body.rs:8203` `fn propagate`, three callers: `4177` (the `Throw` arm, which starts a trace), `8710` (fn-value call) and `9474` (named call), which pass a trace on; `4182` `Try`; `Stmt::Narrow` handling (`self.narrow`, ~2096), where the payload is moved out of the `Result`.
- **Every IR walker that visits `Throw` today** (T1 updates each, with a grep check): `ir/flow.rs` ~2264, ~2526, ~2798; `ir/build/refs.rs` ~364; `ir/dump.rs` ~707; Rust emitter `ir_emit/body.rs` ~889 (`walk_expr`, which must walk the new reads) and ~993 (the "diverges" test);  `walk.rs` ~170, ~552; `gate.rs` ~560; `ir/check.rs` ~516, ~581; `ir/build/body/exprs.rs` ~5136; plus the builder sites at ~2256 and `test_escape` (~1385 to 1425).
- `decls.rs:395–458, 2228, 2274` fn and fn-type signatures `-> ControlFlow<M, T>`; `decls.rs:622, 680` union enum emission; `mod.rs:1413–1460` `arm_path`, `arm_path_raw`, `arm_built` (21 + 3 users); `enums.rs`; `actors.rs:196` `send_call`.
- Runtime files emitted beside the program (`lent.rs`, `seq.rs`, `wire.rs`); the trace runtime joins them.

**Kotlin backend** (`crates/salvo-backend-kotlin/`)
- `src/ir_emit/mod.rs`: `Throw` 2294, `signal_of` 2388, `try_expr` ~2412, `call` 2573 with the re-tag wrapper 2603–2622, `call_inner` 2625, `Ty::Fn` 781, `Lambda` 2207; `ExprKind::Call/MemberCall/HandlerCall/OwnCall` 1948–2369; `free.rs:40` fn types; `sealed.rs` the `Result` sealed interface; `boundary.rs`.
- `runtime/throwsignal.kt`, `src/emit.rs:78–92` (`generate_throw_file`), `src/messages.rs` (`kt-throw-generic:*`), `tests/codegen_tests.rs:896`, `tests/emit/throwing/throw.sv`, `tests/runtime_tests.rs`.
- `BACKEND_SPEC.kotlin.md` [throw] [kt-throw-signal] [kt-throw-tag] [kt-throw-generic] (905–990), [kt-exit-finally] (849).

**std and tests**
- `lib/std/core/result.sv:118`; `lib/std/throw.sv`; `lib/std/test.sv` (`Failure` 89, `expect_eq` 145, `Failed` 295, `print_verdict` 459); `lib/std/test/kinds.sv`; `lib/std/test/property.sv`; `crates/salvo-test/src/harness.rs` (protocol lines), `report.rs:283`.
- Host: `lib/platform/std/**` (7 Rust and 13 Kotlin hand-written `Result` builds; generated `*.sv.rs`/`*.sv.kt`, regenerated by the test `the_checked_in_host_project_is_current`).
- Tests: run data `crates/salvo-cli/tests/run/throwing/` (2 files), `named_unions/throw_*.sv`, `effects/effect_variables.sv`; check data `crates/salvo-core/tests/check/throws/`; emit data `crates/salvo-backend-{rust,kotlin}/tests/emit/throwing/`.
- Docs: `docs/language/Throwing.md` (239 lines), `Testing.md` ("How a test fails" 110, "What a failure reports" 526); LANGUAGE_SPEC `[throw]`, `[throw-row]`, `[throw-try]`, `[throw-try-innermost]`, `[throw-not-main]`, `[assert-trap]`; `BACKEND_SPEC.rust.md` `[rs-throw-controlflow]`.

## 4. Design of the build

**An element** is one constant string, `kind US at US in`, where US is U+001F: `"call\u{1f}json:105:15\u{1f}json/ParsingJson.parse"`. The compiler writes it (core renders `at` with `trap_location`, `in` with the enclosing function's full name; a lambda is `<fn>.<lambda>`, a test body `test "name"`); a backend emits only the literal. No table, no per-site object: a Rust `&'static str`, a Kotlin string constant. `ErrorTrace`'s `to_str` splits it.

**A trace** is an immutable linked list: `Trace = Option<Arc<Node>>` on Rust, a `salvo.Trace?` object on Kotlin, `Node { @@element@@, prev, depth, cause }` with the cause held on the `throw` element's node. Pushing allocates one node, only on the failure path; two copies of a `Result` that rethrow independently do not disturb each other (a mutable buffer would). A trace stores at most 64 elements: past 64, the push rebuilds the list keeping the innermost 16 and outermost 47 with a counted elision node (O(64) per push beyond the cap), and `Drop` on Rust is iterative so a 10^6-deep recursion cannot overflow the stack.

**Rust.** `ControlFlow<M, T>` becomes `ControlFlow<Thrown<M>, T>` with `Thrown<M> { msg: M, trace: Trace }`. `throw(m)`: `return Break(Thrown::start(conv, HOP))`. A call: `Break(__m_) => return Break(__m_.pass(INTO, HOP_CALL))` (`pass` converts the message with the existing `into_union` text and pushes). A `try`: `Break(__m_) => break 'tryN Result::Err(conv, __m_.trace.push(HOP_CAUGHT))`. `r ?: throw(_)`: the trace is read from `r` **before** the `Stmt::Narrow` that moves the payload out (T1's rule below) and continues with a `rethrow` element; with no trace it starts one. `throw(m, cause = r)`: `Thrown::start_with_cause(conv, HOP, trace_of(&r))`. The success path gains nothing.

**Kotlin.** `sealed interface ControlFlow<out B, out C>` with `Continue<C>(value)` and `Break<B>(message, trace)`; a throwing function returns `ControlFlow<M, T>`; a fn type with `Throw<M>` returns the same; a call is `when (val r = f(a)) { is Continue -> r.value; is Break -> return r.pass(INTO, HOP) }` (a `return` is an expression, so it fits any position, as Rust's `match` does); a `try` is `kotlin.run<Result<T, M>> try1@{ … return@try1 Result.Err(…).withTrace(…) }` (E0 checks `break`, `continue` and `finally` from inside). `Result.Err` gets `var trace: Trace? = null` in its body, so the data class's `equals`, `hashCode` and `toString` ignore it and constructors stay as they are. Traps remain exceptions (`AssertionError`); the actor runtime's `catch (t: Throwable)` sites (`platform/std/runtime.kt` 63, 86, 161) see only traps and need no change (**grep**: no reference to `ThrowSignal` in `lib/platform` or `runtime/scheduler.kt`).

**Reading a trace after the payload is narrowed or moved.** `when result { is Err err { throw(pretty_err(str, err), cause = result) } }` and `r ?: throw(_)` (which lowers to a `switch` whose else arm does `narrow __rest1_ = r` and throws `read __rest1_`) both read `r`'s trace after the arm moved the payload out. The rule (a core fact, `[error-trace-store]`): **the trace of a `Result` is the value of its hidden field at the moment its `Err` arm was selected; the narrow binds it, and a later `cause = r` or `?: throw(_)` origin in that arm reads that binding, never the moved `r`.** T1 gives the IR the means (below); T2 and T3 spell it (Rust reads and clones the trace `Arc` before the `Stmt::Narrow`; Kotlin reads the body property).

**A cause chain** is capped like a trace if Q-I (a) is chosen: the node stores its chain depth, and starting a trace with a cause at depth 16 drops the oldest cause and counts it in `causes_elided`.

**`Thrown<M>` size.** `Thrown<M> { msg, trace }` adds one pointer to the `Break` payload of every throwing function's `ControlFlow`; E0 measures `size_of::<ControlFlow<Thrown<M>, T>>()` against today's for `M = Str`, a 3-arm union row, and a `Result`-sized `T`, and reports the change.

**Core facts** (AGENTS.md: core states, backends spell): the IR carries `Throw { message, origin: Fresh | Continue(TraceSource), cause: Option<TraceSource>, site }` (`TraceSource`, specified next), `site: Option<Hop>` on a call that may throw (the builder knows from the callee's signature or the fn value's type) and on `Try`. A backend that ignores them is still correct, which is how K1 and T1 stay green apart.

**`TraceSource`** is `Local(Local) | Place(Place)`, and it is what a wrong program would slip through, so its rules are fixed here:
1. **Which source.** A continuation (`?: throw(_)`) and a `cause = r` inside the arm that narrowed `r` read the narrow's `trace` binding: always a `Local`. A `cause = r` elsewhere is a `Place`, restricted to an **index-free place** (a local, or fields of one: `r`, `a.r`).
2. **A non-place `cause`** (`throw("ctx", cause = try { step() })`, `cause = load()`): the builder binds the expression to a compiler `Let` (`__causeN`, in written argument order, owning the temporary `Result`) and the source is that `Local`. It never reads a place, so nothing is moved or read twice. A linear payload is refused as for any `cause`.
3. **An indexed place** (`cause = xs[i]`, `cause = m[k]`; `Index(e)` steps hold expressions) is bound to a compiler `Let` as rule 2 binds a non-place `cause` (round 3: no refusal, so decision Q2b's "`cause = r` for any `Result`" holds as written; the cost is an eager trace read of the element instead of an in-place borrow). So no `TraceSource::Place` holds an expression, and no walker needs to walk one; a continuation (`xs[0] ?: throw(_)`) uses the narrow's local as before.
4. **Matching a `Narrow` to a `Throw`** is by place equality (`same_place`, the existing comparison), never by root: `a.r` and `a.s` are different places, so `when a.r { is Err e { throw(m, cause = a.s) } }` reads `a.s` as its own `Place` and not `a.r`'s binding.
5. **Its type.** The `trace: Option<Local>` of a `Narrow`, and `__causeN`'s trace read, are locals of the IR-only type `Ty::Trace`: no Salvo spelling, never in a signature, never inferred for a user binding; Copy-like (an immutable shared handle: not linear, no drop obligation in `ir/flow`), rendered `Trace` on Rust and `salvo.Trace?` on Kotlin. `ir/check` and `ir/flow` see a declared local of that type. On Rust the trace is `Option<Arc<Node>>` (`Clone`, not `Copy`): the emitter clones the `Arc` at every read of a `Ty::Trace` local, so a narrow's trace read by both an origin and a `cause` is two clones, never a move (T2's `cause_sources.sv` pins it).

**std** (the shape the user settled at Q-I). In `std/throw/`: `export struct ErrorTraceElement { kind: ErrorTraceElementKind, at: Str, function: Str }`, `export union ErrorTraceElementKind { Throw, Call, Caught, Rethrow }`, `export struct ErrorTrace { elements: List<ErrorTraceElement>, elided: Int, cause: ErrorTrace?, causes_elided: Int }` (the declaration syntax is whatever the naming build's union and struct syntax is; the stubs spell it), `export intrinsic fn ErrorTrace.from<T, ...E>(r: Result<T, ...E>) -> ErrorTrace?` (a dotted function in `ErrorTrace`'s namespace; not a `constructor fn`, since it returns an optional), `to_str` in Salvo (the format of Q-A, so one definition for both backends), and an element-list constructor so a format golden is a pure Salvo test.

## 5. Traceability

| Decision (ERROR_TRACES.md §0) | Built by |
|---|---|
| Q1 (b): recorded and available whenever Salvo runs | T2, T3 (`ErrorTrace.from`), T4 |
| Q2a C2: trace in the failure, hidden `Err` field, nothing cleared | T2 (Rust), T3 (Kotlin); Q-D |
| Q2b `cause`: `throw(m)` starts, `?: throw(_)` continues, `cause =` chains | D0 (text), T1 (checker, IR, the narrowed-payload rule), T2, T3; Q-C, Q-H, Q-J |
| `ErrorTrace` / `ErrorTraceElement` API, caps | D0 (stubs), T2 (std), T3; Q-I |
| Q2c: a `Result` sent drops its trace at the wire | T2, T3; Q-E |
| Q3: Kotlin returns `ControlFlow`, `[kt-throw-signal]` retired | K1; Q-F, Q-G |
| Q4 (b): `ErrorTrace.from(r)`, `ErrorTrace` with `to_str`; also the test of the behaviour | T2, T3, T4; Q-A |
| Q5 (a): no caller-location implicit | out of scope (no work) |
| Q6: actor faults after the item that follows error traces | out of scope; ROADMAP keeps it (T5) |
| Q7 (a): recording in every program | T2, T3 (no mode switch) |
| Q8 (a): Throwing.md context pattern | D0 (written), T5 (reconciled) |
| `salvo test` prints the trace under a failure | D0 (format text), T4; Q-A |

## 6. Work packages

Each package ends with `cargo build` warning-free and the stated gate; each lands its docs and spec text with its code (AGENTS.md). Tests are named in advance.

### D0. Docs first

Entry: Hard stop 0 settled (the answers fix every sentence below). No compiler code; this package is why the surface is written before it is built (AGENTS.md: docs and spec first for a language feature).
Code (docs only, in the working tree, **not committed** by D0: the user reads them there at Hard stop 0b and each package commits the part it makes true):
- `docs/language/Throwing.md`: a section "Where a failure came from" (what an element is, what starts, passes on and continues a trace per Q-J, what `cause` does, `ErrorTrace.from(r)` and its `None` cases per Q-C, what is carried and dropped per Q-D and Q-E, the caps per Q-I, the free-union and wire caveats) and the Q8 context pattern (decision Q8 (a)); the backend paragraph ("How the backends implement it") is rewritten for Kotlin returning `ControlFlow` only at K1 and T5, not here.
- `docs/language/Testing.md`: "What a failure reports" gets the Q-A format, a worked `salvo test` output (the JSON example, the `expect_eq` example, a trap with no trace) and the Q-B location spelling.
- `LANGUAGE_SPEC.md`: the rules `[error-trace]`, `[error-trace-element]`, `[error-trace-store]` (including the narrowed-payload rule of section 4), `[error-trace-continue]` (Q-J), `[error-trace-cause]`, `[error-trace-read]`, `[error-trace-wire]`, `[error-trace-test]`, each stated fully and marked "not yet implemented" in a line the implementing package removes. Backend-spec rules are **not** written here: each backend package writes its own with its code, as K1 writes `[kt-throw-return]` (T2 `[rs-trace-thrown]`, `[rs-trace-hidden-field]`; T3 `[kt-trace]`).
- std doc comments, per AGENTS.md's documentation style, for `ErrorTraceElement`, `ErrorTraceElementKind` (if Q-I (b)), `ErrorTrace`, `ErrorTrace.from`, `to_str` and the `cause` argument of `throw`: written as **declaration stubs in `docs/compiler/error-trace-std-stubs.md`, left uncommitted in the working tree** (`notes/` is gitignored, so it cannot carry them; the declarations are not compilable before T2, so they cannot sit in `lib/std/throw.sv`, and the file is not under `docs/language/`, so the page index and wiki do not see it); T2 moves them from `docs/compiler/error-trace-std-stubs.md` into `std/throw/` verbatim and deletes that file, every example in them is type-checked then, and T2 deletes the stub file.
- Every Salvo example in the docs pages is written in the naming syntax. How the corpus and `tools/check-doc-examples.py` treat a fence that uses an unbuilt feature is checked first; where they would compile it, D0 uses the skipped (`no-check`) fence and T5 flips each to a checked one.
Acceptance: the docs pages render the same facts the plan states (each Q answer appears once); `grep -n '\[error-trace' LANGUAGE_SPEC.md` lists the eight labels; the docs describe no history ("the language used to…").
Exit (all three, because `docs_tests::the_wiki_is_current_when_present` runs `salvo docs --check` whenever `wiki/` exists, so any page edit is red until the wiki is regenerated):
1. `(cd lib && ../target/debug/salvo docs)` has run, and `salvo docs --check` passes;
2. `python3 tools/check-doc-examples.py --code-unchanged` passes (D0 touches no std code line);
3. the docs tests pass: `cargo test -p salvo-cli --test docs_tests`, or a warm `cargo nextest run --no-fail-fast`. D0's edits can break these named ones: `the_wiki_is_current_when_present`, `std_docs_cite_rules_only_in_compilerrules` (no rule label in a comment's prose outside `@compilerrules`; this covers the stubs once T2 moves them, and D0 writes them to that rule), `every_diagnostic_id_names_a_defined_rule` and `every_backend_diagnostic_id_names_a_rule_of_its_backend` (they read the label lists of LANGUAGE_SPEC.md and the backend specs: a `* [error-trace*]` rule line must keep the `* [label]` shape and a label D0 renames must not be one a diagnostic id uses), `every_language_page_is_indexed`, and `std_doc_examples_check` (`salvo analyze` in `lib/`: unchanged, since the stubs are outside `lib/`).
Then a reviewer agent reads the docs. **Hard stop 0b.** T1 inherits a green tree.

### E0. Spikes (no commit of compiler code)

Entry: naming merged; Hard stop 0 settled. Parallel with D0. Code: scratch programs under `tmp/` only, deleted after; numbers in `notes/ET-E0.md`.
1. Kotlin, by hand: `fn f(n: Int) [Throw<Str>] -> Int` as (a) sealed `ControlFlow`, (b) sentinel `Any?`, (c) today's exception; time 10^8 calls on the success path, and on a 1-in-1000 failure path. Report ns/call and allocation (JFR or `-verbose:gc`).
2. A `try` as `kotlin.run<…> label@{ … }` containing `break`, `continue` and a `finally` that targets an outer loop, a `return` of the enclosing function, and a nested non-inline lambda: compile with kotlinc 2.4.
3. Build std's Kotlin output now and after a hand-edited copy of one throwing std function to the K1 shape; extrapolate the class-byte growth per throwing call site.
4. In the test harness's stamped `plain`, what `trap_location` gives the `[test.body]()` call node (it decides whether the harness must drop its own elements).
5. **Q-E on Kotlin:** a scratch actor program sends a `Result` (a) on a plain protocol and (b) on a wire-form protocol; does the receiver's object identity survive in (a) (an in-process send that moves, not one that encodes)? Report either way; a refutation reopens Q-E.
6. **`Thrown<M>` size** on `Break` (section 4): the three `size_of` numbers, with a `Trace` of one pointer.
Entry: Hard stop 0 settled. Gate: the numbers exist. **Hard stop 1.**

### K1. Kotlin returns `Try`

(Read `ControlFlow<M, T>` in this section as `salvo.Try<T, M>` with the failure marker `salvo.Thrown<M>`; section 0a.)

Entry: Hard stop 0 settled; E0 and Q-F settled (Hard stop 1). Parallel with T1 (separate worktree).
Code: `runtime/controlflow.kt` replaces `throwsignal.kt` (`generate_throw_file` renamed); `ir_emit/mod.rs`: fn and fn-type return types (781, `free.rs:40`) wrap `ControlFlow<M, T>` where `throws` is set (`ir_fn.throws`, `fn_type_throws`), `Throw` becomes `return Break(conv)` (a `return` inside `try`: `return@label`), calls, member calls, handler calls and own calls of a throwing callee get the `when` of §4, `try_expr` becomes the labelled `run`, the message is converted into the landing row with the existing union conversion (the Rust `into_union` role); `signal_of`, `signal_tag`, `arm_tags_distinct` (for throws), the re-tag wrapper and `kt-throw-generic:*` are deleted; a generic callee's row is substituted at the call as Rust does (`body.rs:9475`); fn values (`FnValue`, `::name` references) carry the wrapped return type; `[kt-exit-finally]` releases keep their `finally`. The Kotlin `Throw` arm is matched with `..` by K1 and by T1 (T1 adds fields to it; K1 does not name them), so the two lanes do not conflict. `crates/salvo-cli/tests/run/types/runtime_names.sv` declares a user `struct ThrowSignal` to check name clashes with the runtime file: K1 retargets it to the new runtime names (`ControlFlow`, `Break`, `Continue`).
**The `kt-throw-generic` refusals** (`kt_throw_generic_value`, `_holds`, `_unbound`) are deleted only together with run cases that prove what they refused: `Throw<List<E>>`, a generic throwing fn used as a value, and an unbound row. Any refusal a case cannot yet cover stays, with its label.
Grep checks: `grep -rn 'ThrowSignal\|signal_tag\|kt-throw-tag\|kt-throw-generic' crates lib docs LANGUAGE_SPEC.md BACKEND_SPEC.kotlin.md` is empty apart from COMPLETED.md's history; the generated std Kotlin contains no `catch (` of a Salvo signal.
Acceptance (named now):
- every existing test passes with unchanged expectations: `run/throwing/e3_step_2_throw_and_try.sv`, `throwing_fn_values_and_unions.sv`, `named_unions/throw_cover.sv`, `row_param_value.sv`, `one_arm_members.sv`, `effects/effect_variables.sv` (the `[E, Throw<X>]` cases), the check data under `check/throws/`, and the examples `throw-and-release`, `cli`;
- new run data `run/throwing/kotlin_returns.sv` (both backends, same stdout): a throw out of a loop body with `break` and `continue` inside the `try`; a release owed in a loop that runs while a throw passes ([kt-exit-finally]); a throw through three nested lambdas and a fn value passed by name; a generic `...E` callee called at two bindings; a recursion 10 000 deep that throws at the bottom; a `try` inside an actor member body that catches a throw from a helper; `Throw<List<E>>` thrown and caught; a generic throwing fn passed as a value;
- rewritten Kotlin goldens (`tests/snapshots/*effects*`, `codegen_tests.rs:896`, `emit/throwing/throw.sv`) reviewed line by line in the package's diff; `runtime_tests.rs` compiles the new runtime file;
- optional: `tools/compare-generated.py` on `examples` and `throwing` to see what moved.
Exit: `cargo build`, warm `cargo nextest run --no-fail-fast` green, `BACKEND_SPEC.kotlin.md` [throw] rewritten as `[kt-throw-return]` (K1 writes its rule with its code).

### T1. Core facts and the `cause` argument

Entry: naming merged; Hard stop 0 settled and D0 approved (Hard stop 0b). Parallel with K1.
Code: `check.rs` at the `CalleeKind::Throw` handling: an optional named `cause` argument typed as any `Result` (Q-H), read not consumed, refused when positional or when the type is not a `Result` (`throw-cause:not-result`, `throw-cause:positional`; the `throw:argument-count` text mentions it); `nodes.rs`: `Throw { message, origin, cause, site }` (the Kotlin emitter's `Throw` arm already matches with `..`), `site` on `Call`, `MemberCall`, `HandlerCall`, `OwnCall`, fn-value calls and `Try`; `ir/build/body/exprs.rs`: the builder fills them (the origin of `?: throw(_)` is the `from` place of the `Narrow` that bound `_`, the field `from` of `Stmt::Narrow` as built at `exprs.rs` ~1406; a `when`-arm `throw(e)` is `Fresh`; Q-J's rule decides which messages get `Continue`);
**The narrowed or moved payload.** A `Narrow` of a `Result`'s `Err` arm gains a binding of the trace it read (`trace: Option<Local>`, set when a `Throw` in the narrow's scope has an origin or cause naming that root); `TraceSource` is then `Place` or that `Local`, and the rule of section 4 holds: the trace is read before the narrow moves the payload, and `cause = result` after `is Err err { … }` reads the binding. A `Result` moved by anything else (`let r2 = r`) is the ordinary use-after-move error on a later `cause = r`. **Rust** emits the read ahead of the `Stmt::Narrow` (`self.narrow`, `body.rs` ~2096); T1 only produces the fact.
**`TraceSource` follows section 4's five rules** (a non-place `cause` bound to a compiler `Let`; an indexed place bound to a compiler `Let` like a non-place `cause`; a `Narrow` matched to a `Throw` by `same_place`; `Ty::Trace` for the trace local, so `ir/check` and `ir/flow` see a declared, typed local). **Every IR walker that visits `Throw` visits the new reads** of `origin` and `cause`: `ir/flow.rs` ~2264, ~2526, ~2798 (liveness and moves: the cause read is a non-consuming read of its place), `ir/build/refs.rs` ~364, `ir/walk.rs` ~170 and ~552, `ir/gate.rs` ~560, `ir/check.rs` ~516 and ~581 (the source is a declared, live local or an index-free place), `ir/dump.rs` ~707, `exprs.rs` ~5136, and in the Rust emitter `ir_emit/body.rs` ~889 (`walk_expr`: it must walk the `Let` bound to a non-place cause and visit the sources) and ~993 (the diverges test, `Throw { .. }`, stays correct). `test_escape` (~1385 to 1425) builds `Continue(__outcome)` for **all three** `EscapeText` arms, Rethrow, Fill and Name (the compiler's own escape, Q-J). a new `ir/trace.rs` with `fn site(kind, program, file, span, enclosing) -> Hop`; the enclosing-fn label from the builder's current fn (a test body's name for the stamped body); `ir::dump` prints the new fields; both backends ignore them.
Grep checks: every `ExprKind::Throw {` in core and both backends is updated (the list of sites is pasted in `notes/ET-T1.md`); `grep -rn 'ExprKind::Throw' crates/salvo-core/src` shows each walker above also naming `origin` or `cause` (or `..` with a comment saying why the walker ignores them: only the builder and Kotlin may); `salvo dump --phase generate-ir` shows `origin`, `cause` and `site`.
Acceptance:
- check data `crates/salvo-core/tests/check/throws/error_trace.sv`: `cause = r` accepted for `Result<Int, Str>` and `Result<Int, A | B>`; refused for a `Str` (`throw-cause:not-result`); refused positional; accepted inside the arm that narrowed `r`; **non-place causes**: `cause = try { step() }` and `cause = load()` accepted, each IR-dumped as a compiler `Let` whose local is the source; **indexed**: `cause = xs[0]` accepted, bound to a compiler `Let` (IR dump shows the `Let` and the local as the source); **place equality**: `when a.r { is Err e { throw(m, cause = a.s) } }` accepted and its IR dump shows `a.s` as its own `Place` while `cause = a.r` shows the narrow's binding; `when xs[0] { is Err e { throw(m, cause = xs[1]) } }` refused (indexed); refused when `r`'s payload is linear and live across the throw; **moved-payload forms**: `when result { is Err err { throw(pretty_err(str, err), cause = result) } }` accepted, and the same after a `let r2 = result` refused as a use after move; `throw(_)` messages unchanged; a `cause` outside a `throw` is an ordinary unknown argument;
- IR tests (a new `crates/salvo-core/tests/ir_trace_tests.rs` over `front::dump_ir`): `?: throw(_)` has `origin: Continue(<the narrow's trace local>)`, and `xs[0] ?: throw(_)` and `xs[1] ?: throw(_)` in one fn name two different trace locals;  `is Err e { throw(e) }` has `Fresh`; `throw(m, cause = r)` has `Cause`; every call to a throwing callee and a fn value that may throw has a `site`, no other call has one (counts equal the number of throwing callees); `Try` has one; a stamped test body's sites land where `origin::landing` says (the E0 finding pins this); **moved-payload `cause = r`**: the `Narrow` has a trace binding and the `Throw`'s `cause` names it (dump golden); **the walkers**: a program with a `cause = r` and a `?: throw(_)` run through flow (a `cause = r` of a consumed `r` is a flow error, a live `r` stays live until the throw), refs (the read is counted), walk, gate and `ir/check` (a source naming an undeclared local fails the IR check); `test_escape`'s three arms each have `Continue(__outcome)`;
- `cargo test -p salvo-core` green.
Exit: warm nextest green.

### T2. Rust recording, the hidden field, std's reader

Entry: T1; D0 approved; Hard stop 0 settled.
Code: runtime file `trace.rs` (`Trace`, `Node`, `Thrown<M>`, `start`, `start_with_cause`, `pass`, `push`, cap and iterative `Drop`, `PartialEq` always true, `Debug` empty, `Clone` shares the `Arc`); `decls.rs` signatures and fn types return `ControlFlow<Thrown<M>, T>`; `propagate` (8203) has three callers: the `Throw` arm (4180) uses it to *start* the trace, the two call sites (8710, 9474) *pass one on* with the call element; `Throw` emits `start` or `start_with_cause`; **the trace of `origin` and `cause` is read before the `Stmt::Narrow` moves the payload** (`self.narrow`, ~2096), into the binding T1 provides; `Try` (4182) pushes `caught` and builds `Err(conv, trace)`; `?: throw(_)` per `origin`; `decls.rs:622/680` and `mod.rs:1413–1460` give `Result`'s `Err` its second field (patterns `Err(v, ..)`, constructors `Err(v, Trace::none())`, rewrap copies it); the generated `Result` wire impl writes the payload and decodes with no trace; hand-written host files (7 sites) use `Result::err(x)`; T2 owns the `ABI_REVISION` bump (`crates/salvo-core/src/abi.rs`) and the stamp in the generated `result.sv.kt`, and regenerates `lib/platform` (`the_checked_in_host_project_is_current` says when it is stale; T3 regenerates it again for its own changes); the trap location spelling of Q-B (`ir::trap_location` and its snapshots, tests and docs lines); the hidden-field cases of Q-D (carry or drop per list); std: the D0 stubs (`docs/compiler/error-trace-std-stubs.md`) moved verbatim and the stub file deleted; std: `ErrorTraceElement`, `ErrorTrace`, `to_str`, `ErrorTrace.from` (intrinsic `ErrorTrace.from` in `intrinsics.rs`, `Result::Err(_, t)` to elements) in `std/throw/`.
Grep checks: no `Result::Err(` constructor or pattern in `crates/salvo-backend-rust/src` or `lib/platform` without the second field or `..`; `grep -rn 'ControlFlow<' crates/salvo-backend-rust/src` shows only `Thrown`.
Acceptance:
- Rust emit data `tests/emit/throwing/error_trace_moved.sv`: for the moved-payload form (`is Err err { throw(…, cause = result) }` and `?: throw(_)`), the emitted text reads the trace **before** the narrow that moves the payload (the check compares positions in the text), so T1's dump and T2's emission agree; a run case `error_trace/cause_moved.sv` runs it;
- Rust emit data `tests/emit/throwing/error_trace.sv`: the `Break` arm of a call contains one `.pass(` and the `Continue` arm nothing new; a throwing call's literal element appears once; a function with no throwing call has no element literal (**no recording code on the success path**);
- run data `crates/salvo-cli/tests/run/error_trace/` (new area; each with `// BACKENDS: rust` until T3 and a comment saying why): `throw_site.sv` (throw, call, caught elements in order), `rethrow.sv` (`?: throw(_)` continues; a hand-built `Err` starts), `cause.sv` (the JSON shape, two sections), `stored_result.sv` (a trace survives being stored in a list and a struct; `copy` shares), `widen.sv` (a `Result<Int, A>` widened into `Result<Int, A | B>` keeps its trace), `eq_hash_order.sv` (a traced `Err` equals, hashes and sorts as a hand-built one), `lambda_hops.sv` (`<lambda>` and a fn value), `generic_row.sv`, `deep_recursion.sv` (10 000 deep: the elision line and the bounded length), `cause_sources.sv` (`cause = try { step() }`, `cause = load()`: the two non-place sources; each prints the cause section), `field_places.sv` (`a.r` and `a.s` hold different traces; each `cause`/`?:` reads its own, printed), `list_places.sv` (`xs[0] ?: throw(_)` and `xs[1] ?: throw(_)` continue their own traces, printed), `wire_drop.sv` (a wire-form protocol drops it; a plain send keeps it, Q-E), `pattern_interp_copy.sv` (`is Err e` and `when` on a traced `Result` bind the payload only, `${r}` prints no trace, `copy` shares, a free union conversion drops it), `expr_position.sv` (calls inside an argument, an interpolation and a `?:`), `lambdas_fn_values.sv`, `generic_rows.sv`, `for_throwing_iterator.sv` (a `for` over an iterator whose `next` throws), `cause_chain_cap.sv` (the retry loop of Q-I);
- **parity**: every `run/error_trace/` case prints the full `to_str` of its traces (not a hash), and the runner compares both backends' stdout to one `expected` file per case; until T3 the Kotlin side is the marked `BACKENDS: rust`;
- T2 exit also shows a Kotlin program that imports `std/throw/` and never calls `ErrorTrace.from` still compiles and runs. **Verified by reading the emitter (2026-12-21):** Kotlin reports a missing lowering only where an intrinsic is *called*: `ir_emit/mod.rs` ~3055 (`platform_intrinsic_fn_unsupported_by_kotlin`, reached from `intrinsic_call`/the table lookup `crate::intrinsics::fn_call`), so an unused declaration is no error. **But the unit test `intrinsic_keys_complete` (`crates/salvo-backend-kotlin/src/intrinsics.rs` ~406) fails for any std intrinsic with no table arm**, so T2 adds `ErrorTrace.from` to that test's `LOWERED_BY_THE_EMITTER`-style exemption with a comment naming T3 (a transitional entry, below); T3 removes the exemption and adds the arm. A Kotlin program that *calls* `ErrorTrace.from` before T3 gets the existing error, never wrong output;
- a format golden in Salvo, `lib/std/throw.test.sv`, over hand-built elements (innermost first, cause section, elision line, alignment widths) with the exact text of Q-A;
- the `salvo-core` check data for the reader's types; `cargo test -p salvo-backend-rust`.
Exit: Rust side green; the parity cases are the marked ones only.

### T3. Kotlin recording

Entry: K1, T1, T2; Hard stop 0 settled; D0 approved.
Code: `controlflow.kt` gains `Trace`, `Node`, `Break.pass`, `Break.start`, the cap; `Result.Err` gets the body property and `withTrace`; the call, `Throw`, `try` and `?: throw(_)` emission of K1 gains the element literals and the trace plumbing (same element strings as Rust); the Kotlin intrinsic for `ErrorTrace.from`; the `ResultCodec` and `boundary.rs` build `Err` without a trace; 13 hand-written host sites unchanged by construction (the property defaults to null); the Kotlin in-process send is as E0 found it for Q-E; T3 regenerates `lib/platform` for its changes (the second regeneration after T2's); `[kt-trace]` is written with the code in `BACKEND_SPEC.kotlin.md`.
Acceptance: the T2 run data with `// BACKENDS: rust` removed (stdout identical on both backends); the Kotlin emit data mirrors T2's (`Continue` arm unchanged, one `.pass(` per element); the fresh run `SALVO_E2E_FRESH=1 cargo nextest run --no-fail-fast` green; the parity gate is the shared run-data stdout: each `run/error_trace/` case prints its full `to_str` and both backends match one expected file (no hashing).
Exit: green. **Hard stop 2.**

### T4. The harness and the report

Entry: T3; Hard stop 0 settled.
Code: `std/test/kinds.sv` (`plain`, `actor`, `property`): `Failed.detail` gains the trace lines, dropping the harness's own elements; `property` shows the trace of the shrunk failure's last attempt; `print_verdict` unchanged (it already prints detail lines); `crates/salvo-test/src/report.rs` indentation of detail confirmed against Q-A's example; a trap in a test keeps its `at module:line:col` and has no trace; `expect_eq`, `expect` and `expect_trap` get elements through the generic mechanism with no change.
Acceptance: CLI test `crates/salvo-cli/tests/test_command_tests.rs` gets `a_failed_expect_eq_prints_its_error_trace` (golden text of Q-A's `expect_eq` example, both backends), `a_json_style_cause_prints_both_sections`, `a_trap_prints_no_trace`, `a_property_failure_prints_the_trace_of_the_shrunk_case`; `cargo run -- test --src lib` green.
Exit: warm nextest green.

### T5. Reconcile, then retire

Entry: T4; Hard stop 0 settled and D0 approved (Hard stop 0b), as for every package. D0 wrote the docs and rules and the code packages wrote their backend rules, so T5 **only reconciles**. Code: compare D0's pages and rules with what was built and fix the drift (the E0 numbers, the final cap values, any detail a package changed with the user's say); flip D0's `no-check` fences to checked ones and remove each "not yet implemented" line from the `[error-trace*]` rules after confirming every rule is tagged on code and tests; Throwing.md's "How the backends implement it" (both return `ControlFlow`); `grep -rn` every removed label (`kt-throw-signal`, `kt-throw-tag`, `kt-throw-generic`); `Names-and-Modules` only if Q-B changes a spelling there; `salvo docs` in `lib/` and `tools/check-doc-examples.py --code-unchanged`; COMPLETED.md decision-log entry (decisions, numbers from E0, gotchas), test counts, and the line recording that D0 was never committed alone (the user answered no to the exception, 2026-12-20): its text sat in the working tree for Hard stop 0b and landed with T1 and T2, T5 committing the rest; ROADMAP.md: the "Then: error traces" item removed, actor faults (Q6) kept as the next item; delete ERROR_TRACES.md and this plan; confirm `docs/compiler/error-trace-std-stubs.md` is gone (T2 deleted it).
Exit: full fresh run green; the timelog report in the hand-off; **Hard stop 3**.

## 7. Dependency graph

```
Hard stop 0 -> D0 -> Hard stop 0b -> T1 -> T2 --\
            \-> E0 -> Hard stop 1 -> K1 ---------> T3 -> T4 -> T5
```
(T1 also needs only Hard stops 0 and 0b, not E0; K1 needs E0 and Q-F.)
D0 and E0 run in parallel. K1 and T1 are parallel lanes (different crates: the Kotlin emitter; core and the checker). T2 and K1 must not run in parallel with T3. Full-suite runs are staggered across lanes.

## 8. Transitional list

| Workaround | Introduced | Removed |
|---|---|---|
| `// BACKENDS: rust` on the `run/error_trace/` cases and on the std format intrinsic's Kotlin side | T2 | T3 |
| Kotlin ignores `Throw.origin` and the sites | T1 | T3 |
| `Thrown<M>` helper `Result::err` used by host files in place of the variant constructor | T2 | stays (host helper, not a workaround) |
| D0's `no-check` fences and "not yet implemented" rule lines | D0 | T5 |
| `docs/compiler/error-trace-std-stubs.md` stubs (not in `lib/`) | D0 | T2 |
| `ErrorTrace.from` exempted from the Kotlin `intrinsic_keys_complete` test; a Kotlin call is the existing "no lowering" error | T2 | T3 |
| Kotlin message conversion reuses the union rewrap text of K1 | K1 | stays |

## 9. Risks

- **Kotlin success-path cost** (an allocation per throwing call under Q-F (a)): measured in E0 and bounded by the threshold; user programs that throw in hot loops pay it.
- **Bytecode and Rust binary size.** Kotlin gains a `when` and a string constant per throwing call site; Rust gains one string literal and one `pass` call per site and 8 bytes per `Result`. E0 measures the Kotlin side; the Rust size is checked on the largest example in T2 (before and after, reported).
- **A rebuilding conversion that drops the trace.** Every place that rebuilds a `Result` arm (`arm_built`, `arm_path`, Kotlin `convert_union`/rewrap, `into_union`) must copy it; a missed one loses the trace silently, not wrongly. Gate: `widen.sv`, and a grep of every `Err(` construction in the emitters.
- **Linear values.** Traces hold strings and positions, never values. `cause = r` reads `r`; a linear payload is refused by the existing rule. `Arc` makes the trace `Send`, so a `Result` moved across threads is fine.
- **Stamps and comptime.** A site inside a stamped template lands where `origin::landing` puts a diagnostic ([node-origin]); the harness's elements in `std/test/kinds` are dropped by the harness by module. E0 item 4 pins what the test body's call lands on.
- **Recursion depth.** The 64-element cap bounds memory; iterative `Drop` bounds the stack on Rust; `deep_recursion.sv` covers both.
- **Kotlin lowering in expression position.** A `return` inside a `when` expression is a `Nothing` expression, so no hoist is needed; `try` as a labelled `run` depends on non-local `break`/`continue` in inline lambdas (stable since Kotlin 2.2, installed 2.4; E0 checks it) and fails loudly at compile time, never silently.
- **Wrong text per backend.** The one gate that catches it is the shared run-data stdout plus the hashed-trace parity check in T3.
- **Naming interplay.** Full names in `in` and the `/` module spelling follow the naming build; Q-B changes the trap spelling too.
- **Q-E semantics.** A `Result` sent to a plain (non-wire) protocol keeps its trace on Rust (moved in a `Box`); Kotlin must match: E0 item 5 checks it before the user settles Q-F, and a mismatch reopens Q-E.
- **A narrowed payload loses the trace.** If the trace is read after the move, `cause = r` and `?: throw(_)` would silently record nothing. Gates: T1's dump golden and walker tests, T2's `error_trace_moved.sv` position check and `cause_moved.sv`.
- **A walker that skips the new reads.** A missed `origin` or `cause` read in `flow.rs` could let a moved `r` be read. Gate: T1's grep check and the flow tests.
- **Refusals deleted too early.** K1 removing `kt-throw-generic` admits `Throw<List<E>>` and generic throwing fns as values; each deleted refusal needs its run case.
- **Unbounded cause chains** (Q-I): bounded only if Q-I (a); `cause_chain_cap.sv` covers it.
- **A `TraceSource` that reads the wrong place.** A root-only match, an index place holding an expression, or a non-place `cause` read twice would record another value's trace without any error. Gates: section 4's five rules, T1's place-equality, indexed and non-place cases, T2's `cause_sources.sv`, `field_places.sv`, `list_places.sv`.
- **Docs ahead of code.** D0's docs for unbuilt features sit uncommitted in the working tree until the package that builds each part commits it; T5 reconciles the remainder.
- **The ROADMAP follow-on** (actor faults, then call ambiguity and `over` as sugar) is untouched; the `ErrorTrace.from` surface adds no overload ambiguity (a single generic function).

## 10. Status

| Package | Status | Commit | Notes |
|---|---|---|---|
| D0 | done, uncommitted by design | | Hard stop 0b passed 2026-12-20 |
| E0 | done | | Hard stop 1 passed 2026-12-20; notes/ET-E0.md |
| K1 | done | 8374a5b6b | value class `Try<T, M>`; nextest 1098/1098; re-measured (notes/ET-K1.md) |
| T1 | done | 1d77200f5 | nextest 1114/1114; notes/ET-T1.md |
| T2 | done | 74f747334, 2e1e02386, 998419c9a | nextest 1114/1114; notes/ET-T2.md |
| T3 | done | cd28b601d | identical traces; hard stop 2 passed; T3b next |
| T4 | done | e15567d25 | T3b 90710241f before it; nextest 1121/1121 |
| T5 | running | | hard stop 3 |

## 11. How the plan retires

At T5: the decisions, the E0 numbers, the format and the gotchas move to COMPLETED.md ("Design record: error traces"); the rules to LANGUAGE_SPEC.md, `BACKEND_SPEC.rust.md` and `BACKEND_SPEC.kotlin.md`; what is parked (actor faults, a caller-location implicit, a `salvo run` trace printer, a std context helper) stays in ROADMAP.md; then ERROR_TRACES.md and this file are deleted, `notes/ET-*.md` removed, `tmp/` emptied (except `timelog.txt`) and worktrees pruned (no branch, so no merge).
