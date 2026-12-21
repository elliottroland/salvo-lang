# Error traces: where did this failure come from?

Status: decided in section 0 (user, 2026-12-17); not built. Before that it was a design-space document, and every
language-surface question is the user's call (AGENTS.md, "Language-design
decisions belong to the user"). Written 2026-12-17 against the working tree
at that date. Output marked **mock-up** is not produced by the compiler;
output marked **verified** was produced by `target/debug/salvo` on a scratch
program during this work.

## 0. Decisions (user, 2026-12-17)

- **Q1 (b):** record the error trace and make it available whenever Salvo runs, in tests and in production, not only in `salvo test` reports.
- **Q2a C2:** the trace travels with the failure (Rust's `Break` payload, Kotlin's carrier) and stays in the caught `Err` as a hidden field; nothing is cleared; a stored `Result` keeps its origin.
- **Q2b (a), spelled `cause`:** `throw(pretty_err(str, err), cause = result)` starts a new trace with the caught failure's trace below it as its cause; `throw(m)` starts a trace; `?: throw(_)` continues one.
- **Q2c (a):** a `Result` sent in an actor message drops its trace at the wire.
- **Q3, revised:** Kotlin stops relying on exceptions for throws. Generated Kotlin uses a Salvo-specific sealed `ControlFlow`/`Result` interface, as Rust returns `ControlFlow`, so both backends propagate the same way, the hops are recorded at the same call sites, and the behaviour is visible in platform functions too. (Replaces option (a); option (d) of section 5.3b, chosen.)
- **Q4 (b):** programs read the trace with `error_trace(r)`, returning an `ErrorTrace`, a type of its own with a readable `to_str`; this is also how the behaviour is tested.
- **Q5 (a):** no caller-location implicit now.
- **Q6:** actor faults (naming the actor and member in a fault line) are scheduled after the item that follows error traces in ROADMAP (call ambiguity, lifting and `over` as sugar).
- **Q7 (a):** recording is emitted in every program (follows from Q1 (b)).
- **Q8 (a):** Throwing.md gets a short section on the context pattern.

## 1. Summary

**The problem.** A Salvo failure carries a message and, for traps, one
location. A `throw` carries no location at all. When the user's JSON parser
failed a test with `Expected end of JSON definition`, nothing said which of
the many `throw` sites ran, which function called it, or which test line
started it. The user fell back on `println` calls inside the parser (they are
still in `demo/json.sv`).

**What "stack trace" means varies by language.**

1. A snapshot of the whole call stack, taken when the error object is built
   (Java, JavaScript) or when a panic starts (Go, Rust with
   `RUST_BACKTRACE`).
2. The path the error travelled while unwinding, from the throw to the
   catching frame (Python tracebacks, .NET, OCaml backtraces, Zig error
   return traces). This is a trace of the *error*, not of the *program*.
3. A trace the programmer writes: context strings or wrapped causes
   (Go `%w`, Rust `anyhow::Context`, Roc `? |_| Tag`, Python `add_note`).

Beside them sit three smaller tools: a source location passed as a value
(Swift's `#line`, `std::source_location`, Koka's `?kk-file-line`, Rust's
`#[track_caller]`), an implicit call stack that functions opt into (Haskell
`HasCallStack`), and runtime spans (`tracing`, OpenTelemetry).

**Why a stack trace fits Salvo badly.**

- Rust, the default backend, has no unwinding for a `throw`: a throwing
  function returns `ControlFlow::Break(message)`. There is no stack to
  capture at the moment that matters, and a native `Backtrace` would point
  into generated `.rs` files.
- Kotlin throws a deliberately stackless `ThrowSignal`. Turning stacks on
  would give frames that name generated `.kt` lines, and the two backends
  would print different traces. Salvo's examples and `expected.txt` files
  are identical on both backends.
- A Salvo `throw` can never escape to `main` ([throw-not-main]) and cannot
  cross an actor member. It always lands in a `try`. The part of the stack
  *above* that `try` is irrelevant to the error. Only the path from the
  throw to the `try` matters, which is family 2.

**The central question** (Q1 in section 6): should Salvo give a failure the
path it travelled (family 2, in Salvo terms, identical on both backends),
and where should that path show up first: only in `salvo test` failure
reports, or as a language-level feature programs can read?

**What decides it.** Rust already has exactly
one place where a throw is propagated. It is the `Break` arm of the
`match` the emitter writes around every call to a throwing function
(`propagate` in `crates/salvo-backend-rust/src/ir_emit/body.rs`). So a
Zig-style trace costs nothing on the success path on Rust. Kotlin has no
such place today, because propagation is invisible unwinding; that is where
the real cost of the idea lies.

**Where the path is kept** is the second choice (Q2a). It can sit in a
per-thread buffer that needs a clearing rule (option C). It can also travel
with the failure and stay in the caught `Err` as a hidden field (option C2,
section 5.3a). Under C2 nothing is cleared, and the `throw` form decides:
`throw(m)` starts a path, `?: throw(_)` continues one, and a cause form
chains a new message to a caught failure.

## 2. Salvo today

### 2.1 What the language says

- `throw(m)` has type `Never` and moves `m` into the outcome. A function that
  may throw declares `[Throw<M>]` and keeps its own return type
  (docs/language/Throwing.md, [throw-row]).
- A throw lands in the innermost `try`, which is an expression of type
  `Result<T, M>`. `r ?: throw(_)` throws the removed `Err` payload again
  ([throw-try], [throw-try-innermost]). The `Err` arm "holds nothing but the
  message" ([throw-try]).
- `Throw` has no handlers, so no effect handler can intercept, wrap or
  rethrow a throw. The only "catch and rethrow" is a `try` followed by
  `throw(_)` or a new `throw`.
- `main` cannot declare `[Throw<M>]` ([throw-not-main]), and a throw cannot
  cross an actor member (lib/std/core/actor.sv, module comment). So an
  *uncaught throw* does not exist in a Salvo program. What exists is a throw
  caught by a `try`, and a throw caught by the test harness.
- A trap (`assert!`, `unreachable!`, `todo!`, an index out of range) is a
  different mechanism: always on, text `salvo: <what> at <module>:<line>:<col>`,
  identical on both backends, while the mechanism stays each host's own trap
  ([assert-trap], [rs-assert-trap], [kt-assert-trap]). The location is the
  module path, not a file name, so that output does not depend on the loader.

### 2.2 What a failure prints (verified)

All of this was run on scratch programs under `tmp/erri/` (since deleted)
with the checked-in `target/debug/salvo`.

| Failure | Rust backend | Kotlin backend | Location? |
|---|---|---|---|
| `?: unreachable!("no fifth")` in `main` | `panicked at tmp/…/main.rs:72:13:` then `salvo: no fifth at main:15:26` | `java.lang.AssertionError: salvo: no fifth at main:15:26`, then `at salvo.main.MainKt.main(main.kt:33)` | The Salvo text carries `main:15:26`. The host line points into **generated** code. |
| `assert!(cond, "need three")` | same shape, `salvo: need three at main:4:5` | same shape | same |
| `throw("too big: 3")` three calls deep, caught by `try` in `main`, printed with `${r}` | `too big: 3` | `too big: 3` | **None.** |
| Test body throws a `Bad { pos, message }` that has no `to_str` | `test m :: throws a bad ... FAILED` then `Bad` | same | None, and the payload's fields are lost (the message is the type's name). |
| `expect_eq(1, 2)` fails | `expected 2, got 1` | same | **None.** Two `expect_eq` lines in one test are indistinguishable. |
| Actor member traps (`assert!(n >= 0, "negative")`), nobody watching | `salvo: an uncaught fault on pool 1: salvo: negative at main:7:9`, preceded by Rust's own panic header | same salvo line, no host trace | Trap location only. Who sent the message is not reported. |

The actor row ends with `salvo: deadlock: nothing can run while main waits`,
because the scratch `main` was still waiting for the reply. That is
unrelated to tracing.

`Exit.reason`, the text a supervisor receives when an actor dies, is "the
host's account of the fault" and "its text differs between backends. Print
it; do not branch on it" (lib/std/core/actor.sv, `Exit`). So Salvo already
tolerates host-flavoured failure text in the one place where nothing is
compared.

The JSON case, **verified** by copying `demo/json.sv` into a scratch
directory with a test `parse_json("1 2")`:

```text
test json :: trailing ... FAILED
    Expected end of JSON definition:
`1 2`
   ^
```

(The `println("parse_json: …")` lines in the parser also show, which is the
workaround in use.) The message is good here, but it has no location.
`UnexpectedEnd`, which a truncated input produces, is thrown from seven
different sites in `demo/json.sv` and prints the same text at every one of
them. The failing test above throws `InvalidValue` instead, which is the
same problem in a milder form: one message, and the user still needed to know
which function produced it and which line of the test started it.

### 2.3 Why the user's JSON case is hard

`parse_json(Str)` in `demo/json.sv` is a typical two-layer design:

```salvo
// demo/json.sv:99-111, abridged (two TODO comments left out)
export fn parse_json(str: Str) [Console, Throw<Str>] -> Json {
    let result: Result<Json, JsonParseError> = if str.size() == 0 {
        Err(Empty :: JsonParseError)
    } else {
        try { parse_json(Mut ParsingJson { str, pos: 0 }) }      // line 105
    }
    when result {
        is Ok json { return json }
        is Err err { throw(pretty_err(str, err)) }               // line 109
    }
}
```

The inner parser throws a `JsonParseError` at, say, line 145. The outer
function catches it with `try`, formats it into a `Str`, and throws that.
The thrown *value* changes type and text. Any design that follows only "the
value being thrown" loses the inner throw at the `try`. A useful design has
to follow the *event* across the catch and the new throw, the way Zig's
error return trace does (section 3.4).

### 2.4 What each backend's lowering makes cheap or expensive

| | Rust backend | Kotlin backend |
|---|---|---|
| Lowering of `throw(m)` | `return std::ops::ControlFlow::Break(m)`, or `break 'tryN Err(m)` inside a `try` ([rs-throw-controlflow]; `propagate`, `body.rs` ≈ line 8175) | `throw salvo.ThrowSignal(m, "<tag>")` (`ir_emit/mod.rs`: the `Throw` arm ≈ line 2226, the signal built by `signal_of` ≈ line 2318) |
| Lowering of a call to a throwing fn | `match f(..) { Continue(v) => v, Break(m) => <propagate> }`, written by the emitter at every such call (`body.rs` ≈ line 9433) | the plain call. An intermediate frame "does nothing at all" ([kt-throw-signal]) |
| Lowering of `try` | labelled block `'tryN: { … Ok(v) }` | `try { … } catch (__signal_: salvo.ThrowSignal) { … }` (`mod.rs` ≈ line 2419) |
| Stack at the throw | none; a throw is an ordinary return, so there is nothing to unwind or capture | none by design: `ThrowSignal` extends `RuntimeException(null, null, false, false)`, which turns the stack trace off (`runtime/throwsignal.kt`, BACKEND_SPEC.kotlin.md [kt-throw-signal]) |
| A hook at each hop of the propagation | **yes**: the `Break(__m_)` arm exists at every call, and runs only on the error path | **no**: nothing is emitted at intermediate frames. One catch-and-rethrow wrapper exists, for a generic callee whose thrown tag differs (`mod.rs` ≈ line 2552), so the pattern is not new to the emitter |
| A hook at the throw | yes | yes |
| A hook at the catch | yes (`try`'s `Err` arm) | yes (`catch`) |
| What a native trace would show | `std::backtrace::Backtrace` frames in generated `.rs` files. `#[track_caller]` gives a Rust `Location` in generated code. Neither names Salvo lines. | JVM frames in generated `.kt` files (`main.kt:33` above). Neither names Salvo lines. |
| Salvo location data available to the emitter | `Expr.span` on every IR node (`salvo-core/src/ir/nodes.rs`); `Throw { message }` has one, and `Assert`/`Unreachable` already carry a rendered `at: String` | same IR |

Two consequences carry through the rest of the document:

1. **Native traces do not name Salvo source.** Neither Rust nor the JVM can
   be told to report a Salvo line for a generated line without a source map
   (Kotlin has SMAP for its own inline functions; I did not verify that it
   can be used for foreign source. I know of no equivalent of C's `#line`
   directive in Rust, but did not verify that either). A
   Salvo-owned location, emitted as a constant the way `[assert-trap]` does,
   works on both.
2. **Salvo has the information, and has one hook on Rust.** Where a design
   needs a "record here" step, Rust has it on the error path for free,
   Kotlin does not.

## 3. Survey

Each entry says what the programmer writes, what they see, and what it
costs. "Verified" means I read the linked source in this session. "Not
verified" means the claim comes from my background knowledge and the link is
the place to check it.

### 3.1 Stack traces captured at throw or panic

**Java and Kotlin on the JVM.** The stack is captured when the `Throwable`
is *constructed*: every constructor calls `fillInStackTrace()`, except the
one that takes `writableStackTrace = false`
([Throwable javadoc](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Throwable.html),
verified). The javadoc's own example of when to turn it off is an exception
used as control flow between two subsystems, which is what Salvo's
`ThrowSignal` is.

```kotlin
fun parse(s: String): Int = s.toIntOrNull() ?: throw IllegalArgumentException("bad: $s")
// Exception in thread "main" java.lang.IllegalArgumentException: bad: x
//     at ParseKt.parse(Parse.kt:1)
//     at ParseKt.main(Parse.kt:3)
```

Cost: grows with stack depth, paid on every construction (not every
`throw`). The usual advice is not to use exceptions for control flow for
this reason. Causes chain through `getCause()` and print as `Caused by:`
(verified in the same javadoc).

**Python.** The traceback is *not* the whole stack. A traceback entry is
added for each frame the exception passes through while unwinding, from the
raise to the catch, so it is the propagation path at frame granularity. The
exception holds it in `__traceback__`; `add_note` (3.11) appends
programmer-written text that prints after the message
([BaseException docs](https://docs.python.org/3/library/exceptions.html),
verified for `__traceback__`, `add_note`, `__cause__`, `__context__`; the
"entries are added during unwinding" detail is not verified here).

```python
try:
    int("x")
except ValueError as e:
    e.add_note("while parsing the port")
    raise
# ValueError: invalid literal for int() with base 10: 'x'
# while parsing the port
```

Cost: one small object per frame crossed, only on the exceptional path. Python
also links an exception raised inside an `except` block to the one being
handled (`__context__`, printed as "During handling of the above exception,
another exception occurred"; not verified here). That is the nearest prior
art to the JSON case in section 2.3.

**JavaScript.** `Error` objects capture a stack string at construction
(V8's `Error.captureStackTrace`), and `new Error(msg, { cause })` (ES2022)
chains causes ([MDN: Error.cause](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Error/cause),
not verified). Throwing a non-`Error` (a string, a plain object) captures
nothing, which is a known source of untraceable failures.

**C# and .NET.** The runtime appends stack frames to the exception as it
unwinds (path semantics, like Python), and rethrowing with `throw;` keeps
them while `throw ex;` resets them. Async methods get logical "async stack
traces" assembled from the awaiting continuations rather than the thread
stack ([Exception.StackTrace](https://learn.microsoft.com/en-us/dotnet/api/system.exception.stacktrace),
not verified). Relevance to Salvo: the async case is the actor case. The
thread stack at the failure does not contain the logical caller.

**Go.** `error` values carry no stack. A `panic` prints the panicking
goroutine's stack and exits. Library code that wants stacks (`pkg/errors`)
captures them at error creation with `runtime.Callers`, at the cost of a
stack walk per error ([runtime/debug](https://pkg.go.dev/runtime/debug),
not verified).

Cost model of the family: a stack walk proportional to depth, paid per
error object (Java, JS) or per panic (Go). Not free on a hot error path.
Not deterministic across runtimes: frame names, inlining and line numbers are
the host's. Does not cross async boundaries without extra machinery
(.NET's async traces, Go's separate goroutine stacks).

### 3.2 Opt-in, environment-controlled backtraces: Rust

A Rust `panic!` always prints the message and the `Location` of the panic
(from `#[track_caller]` plumbing in the standard library). A backtrace is
printed only if `RUST_BACKTRACE=1` is set; we saw the hint in our own
output: `note: run with RUST_BACKTRACE=1 environment variable to display a
backtrace` (verified, section 2.2). `std::backtrace::Backtrace::capture()`
checks the same variables and returns a disabled value otherwise, so the
default cost is one cached environment check.

```rust
fn parse(s: &str) -> Result<i32, anyhow::Error> {
    s.parse::<i32>().with_context(|| format!("parsing {s:?}"))
}
// Error: parsing "x"
//
// Caused by:
//     invalid digit found in string
//
// Stack backtrace:   (only if RUST_BACKTRACE=1 or RUST_LIB_BACKTRACE=1)
```

`anyhow` captures a backtrace when an error is created if the underlying
error does not already provide one, controlled by `RUST_BACKTRACE` and
`RUST_LIB_BACKTRACE` ([anyhow docs](https://docs.rs/anyhow/latest/anyhow/),
verified).

**`#[track_caller]` and `Location::caller()`.** Not a trace: a function
marked `#[track_caller]` can read the `Location` of its *topmost tracked
caller*. The Reference describes it as an implicit parameter added to the
function's ABI, and notes the limit: a coercion to a function pointer
creates a shim that reports the definition site
([Reference: the track_caller attribute](https://doc.rust-lang.org/reference/attributes/codegen.html),
verified). It is how `unwrap()` and `expect()` report your line, not
theirs.

```rust
#[track_caller]
fn must_be_even(n: i32) {
    if n % 2 != 0 { panic!("odd: {n}"); }   // reports the *caller's* line
}
```

Cost: a hidden argument per tracked call, constant-folded to a static
`Location`. No cost when nothing is tracked.

### 3.3 Error values with programmer-written context, no stack

**Go.** `fmt.Errorf("decompress %v: %w", name, err)` builds an error whose
text is the chain and whose `Unwrap` returns `err`. `errors.Is` and
`errors.As` walk the chain
([Go 1.13 errors blog](https://go.dev/blog/go1.13-errors), verified). The
blog also states the design tension: wrapping exposes the inner error as
part of your API.

```go
if err := load(path); err != nil {
    return fmt.Errorf("loading config %q: %w", path, err)
}
// loading config "app.toml": open app.toml: no such file or directory
```

**Rust `anyhow::Context`.** `.context("…")` / `.with_context(|| …)` wraps
the error and prints a `Caused by:` list (verified, same page as above).

**Roc.** There is no exception and no trace. `Try(ok, err)` is a tag union
and `?` returns early. To change the error on the way out you write a
function or a tag after the `?`:
`U64.from_str(b) ? InvalidSecond` returns `Err(InvalidSecond(BadNumStr))`,
and `? |_| InvalidFirst` replaces it
([Roc langref: Error handling](https://roc-lang.org/docs/stable/langref/errors/),
verified). The programmer-chosen tag *is* the "where": each `?` can name
which step failed, and the type system forces the caller to deal with every
tag. A `crash` is for impossible states; "what happens after a crash is up
to the platform", and the page documents no location or trace for it.

**Zig** (also in 3.4) and **Swift** fit here for their error *values*: Swift
`throws` carries any `Error` value with no stack unless you add one.

Cost model: the context is a string or tag built on the error path only,
proportional to what the programmer writes. Deterministic. Crosses async and
actor boundaries because it is part of the value. Needs the programmer to
write it at every hop that matters, and is silent at hops where they did not.

### 3.4 Zig error return traces

Zig functions return error unions, `try` propagates, and the language keeps
a trace of the *return sites* an error passed through
([Zig langref: Error Return Traces](https://ziglang.org/documentation/master/),
verified). The langref's example is worth reading in full because it matches
the JSON case: function `bar` catches `error.FileNotFound` in a `switch` and
returns a different error, `PermissionDenied`. The trace printed for the
final error lists, in order, `bang1` (where `FileNotFound` was returned),
`baz`, `bang2` (where `PermissionDenied` was returned), `hello`, `bar`,
`foo`, `main`, each with `file:line:col`. The langref's own comment is that
"this is no stack trace": a stack trace of the same program would not
explain how control got from `bar` to `hello`.

```text
error: PermissionDenied
error_return_trace.zig:34:5: 0x12133dc in bang1 (error_return_trace.zig)
    return error.FileNotFound;
error_return_trace.zig:22:5: 0x1213437 in baz (error_return_trace.zig)
    try bang1();
error_return_trace.zig:38:5: 0x121347c in bang2 (error_return_trace.zig)
    return error.PermissionDenied;
...
```

(Shortened from the langref.) Zig records return addresses, so no source
text is needed at run time; lines are looked up from debug info when
printed.

**Cost model (from the langref, verified).**

- Enabled by default in debug builds and off in fast, safe and small builds.
  Shown when `main` returns an error, or when an error reaches
  `catch unreachable` under the default panic handler.
- No error returned: one memory write, in the first non-failable function
  that calls a failable one, to initialise a `StackTrace { index,
  instruction_addresses[N] }`. `N` is the maximum call depth found by
  call-graph analysis (recursion counts as 2).
- A pointer to that struct is passed as a hidden first parameter of every
  function that can return an error.
- Per error return: a call to `__zig_return_error` that stores the return
  address and bumps an index modulo `N` ("2 math operations plus some memory
  reads and writes").
- Code size: one call before each error `return`, with a plan to make it a
  tail call.

The ring buffer means a long path keeps only the last `N` hops, a bounded
cost.

**OCaml has a looser cousin.** `Printexc.record_backtrace true` (or
`OCAMLRUNPARAM=b`) makes the runtime record "the program locations where the
most-recently raised exception was raised and where it was propagated
through function calls". Recording is off unless asked for, and the
backtrace belongs to the thread, not to the exception
([Printexc](https://ocaml.org/manual/5.3/api/Printexc.html), verified). That
second point is the same staleness problem that section 5 has to solve:
"the last error" is a per-thread fact. I did not check whether native OCaml
records every propagated frame or only raise and re-raise points, so the
analogy to Zig's per-return log is looser than it looks.

### 3.5 Swift, and checked versus unchecked exceptions

**Swift.** `throws` is part of the signature and `try` marks each call that
may throw, as in Salvo. An `Error` is any value; the runtime captures no
stack. Typed throws arrived in Swift 6 (SE-0413; not verified here). When
the programmer wants to know where, they pass `#fileID` and `#line` as
default arguments and the *caller's* values arrive (see 3.9).

**Java checked exceptions** are the nearest analogue to the `[Throw<M>]`
effect: the signature lists what can come out. Java still captures a stack
for them. Kotlin has only unchecked exceptions. Neither says anything about
traces; the point is only that Salvo's `[Throw<M>]` marks exactly the
functions an error path can pass through. Section 5 uses that.

### 3.6 Effect languages: Koka, OCaml 5, and others

**Koka.** Exceptions are the `exn` effect: a function whose type has no
`exn` cannot throw an unhandled exception (the 2013 effects report states
this; [Leijen, "Koka: Programming with row-polymorphic effect types"](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/koka-effects-2013.pdf),
verified from the abstract). That is the same guarantee as Salvo's
`[Throw<M>]`.

For locations Koka has compile-time constants in `std/core/debug`:
`kk-file`, `kk-line`, `kk-file-line` and `kk-module`, each "replaced with"
the current file, line or module at compile time. Library functions take the
location as an *implicit parameter*: the documented signature is
`fun impossible(message : string, ?kk-file-line : string) : a`
([std/core/debug](https://koka-lang.github.io/koka/doc/std_core_debug.html),
verified). So `impossible("x")` reports the call site's `file:line` with no
extra argument written. The Koka book describes implicit parameters as
resolved by the compiler with unique solutions and scoping (search snippet of
[the book](https://koka-lang.github.io/koka/doc/book.html); I could not
fetch the section, so how a constant becomes the default is not verified).

What I could **not** verify: whether Koka's `throw` and `exn` carry a
location or a trace to the top-level handler. I found no documentation
saying they do, and I did not run Koka. Treat "Koka attaches nothing to
`exn`" as unconfirmed.

Why Koka matters for Salvo: it is a close relative, with
the caveat that Koka's `exn` can be handled and resumed-or-not by a handler
while Salvo's `Throw` has no handlers, so only the signature guarantee is the
same. A
`Location`-valued implicit parameter filled with the *call site* by the
compiler is Koka's answer to "where was I called from", and it composes with
effects.

**OCaml 5.** Effects and handlers exist, but exceptions are separate, and the
`Printexc` backtrace in 3.4 is what you get. Backtraces across fibers (an
effect handler running a continuation elsewhere) are a known awkward area; I
did not verify the current state.

**Eff, Unison, Frank.** Effect research languages and Unison's abilities
model `Exception`-like effects with handlers. I found nothing in them about
traces and did not verify either way; omitted from the comparison.

### 3.7 Roc: what location information exists

From the current Roc language reference (verified, the pages linked here):

- **Errors** are `Try` values; `?` returns early; a `?` followed by a
  function or tag rewrites the error
  ([Error handling](https://roc-lang.org/docs/stable/langref/errors/)).
  There is no trace. The answer to "which step failed" is the tag you chose.
- **`crash`** stops the program with a message. What follows "is determined
  by the platform". Integer overflow and division by zero crash too. No
  location is documented
  ([Statements: crash](https://roc-lang.org/docs/stable/langref/statements/)).
- **`dbg`** prints `[dbg] 42` style output to standard error, works on any
  type, and an optimised build warns about each `dbg` left in. The reference
  shows no location in that output (same page). Older Roc compilers printed a
  file and line; I did not verify that.
- **`expect`** at top level is a test run by `roc test`. A failure "shows the
  failing expression, along with the definition of referenced top-level
  (non-function) values", and the reference says showing the actual values is
  planned. The page's own workaround is a helper that calls `dbg` on the two
  values. Inline `expect` inside a function prints a failure and the program
  continues; it is omitted from optimised builds (same page).

So Roc's position is: typed error values, programmer-chosen tags, no trace,
and for tests it prints the source of the failing expression. That last point
is a different trick from every other language here: report the *expression*
rather than the *location*. (Salvo's `expect_eq` is a library function, so
it cannot see the expression's text; see section 5, option F.)

### 3.8 Erlang, Elixir and "let it crash"

An Erlang exception "consists of its class, an exit reason, and a stack
trace (which aids in finding the code location of the exception)"
([Erlang: Errors and error handling](https://www.erlang.org/doc/system/errors.html),
verified). When a process fails it stops and emits an exit signal, and
supervisors restart it. In Elixir the stacktrace is available only inside
`catch`/`rescue` as `__STACKTRACE__`
([Elixir Exception docs](https://hexdocs.pm/elixir/Exception.html); the
version I saw was 1.7, so check the current page). The trace is the failing process's own stack. As I recall, an `error`-class
failure reaches a linked or monitoring process as `{Reason, Stacktrace}`
(not verified here), so the stack of the failed process crosses to the
supervisor, but the identity of whoever sent the message that caused it does
not. A Salvo actor fault today gives the supervisor only the reason text.

Cost: the stack of one lightweight process, which is shallow by design.
Per-process, so it naturally survives "across actors" only as a field of the
exit signal. Not deterministic text.

### 3.9 Compile-time source locations as values

| Language | Spelling | Resolved where |
|---|---|---|
| Swift | the literals `#fileID`, `#line`, `#function` as default arguments | the caller, because defaults are evaluated at the call ([Swift forums](https://forums.swift.org/t/position-of-operator-usage-via-file-and-line/35397), search snippet) |
| C++20 | `std::source_location::current()` as a default argument | "the location of the call to `current()` at the call site" ([cppreference](https://en.cppreference.com/cpp/utility/source_location/current), verified from the snippet) |
| Rust | `#[track_caller]` + `Location::caller()` | the caller (3.2) |
| Koka | `?kk-file-line` implicit parameter | the call site (3.6) |
| C, many others | `__FILE__`, `__LINE__` | where it is written, so a helper must be a macro |
| Kotlin | no equivalent that I know of; not verified | |

All of them are *constants chosen at compile time and passed as data*. No
stack walk, no run-time cost beyond an argument, identical on every run and
every target. Their weakness is that the location is only as far up as you
asked: the function must take the parameter, and so must each function on
the way up to the place you care about.

### 3.10 Haskell `HasCallStack`

A function whose type has the constraint `HasCallStack` gets an implicit
`callStack`. At each call of such a function, the compiler pushes the *call
site* onto the callee's stack. The user guide's example: with `f` and `g`
both annotated, evaluating `g` prints `f, called at …` then `g, called at …`
([GHC User's Guide: HasCallStack](https://downloads.haskell.org/ghc/9.12.1-alpha3/docs/users_guide/exts/callstack.html),
verified). `error` prints the stack of annotated callers. Un-annotated
functions break the chain; the stack is "partial" by design. Its
representation is a list of `(function name, SrcLoc)` pairs
([GHC.Stack.Types, as mirrored in the base-4.14 docs](https://google.github.io/mlir-hs/base-4.14.1.0/GHC-Stack-Types.html),
verified; check the current base package).

```haskell
parseArray :: HasCallStack => Parser Json
parseArray = ... error "expected ']'"
-- CallStack (from HasCallStack):
--   error, called at Json.hs:88:17 in main:Json
--   parseArray, called at Json.hs:41:5 in main:Json
```

Cost: a stack list passed as a hidden parameter to every annotated call;
cost is proportional to annotated depth, paid on every call, error or not
(GHC may specialise or inline it away; not verified).

Relevance: this is the only mainstream design that makes the trace *part of
the type system* as an implicit parameter. The annotation burden is its main
criticism: you must write `HasCallStack` on every function you want in the
trace. In Salvo the annotation already exists for the purpose that matters:
`[Throw<M>]` is exactly "this function may be on an error path" (section 5).

### 3.11 Structured logging and tracing spans

Rust's `tracing` crate and OpenTelemetry record *spans*: named, nested
regions with fields, entered and exited by the program. A log line or error
inside a span is attributed to the span stack. `tracing-error`'s `SpanTrace`
captures the current span stack at error creation
([tracing](https://docs.rs/tracing/latest/tracing/), not verified).

```rust
#[tracing::instrument]
fn parse_array(input: &str) -> Result<Json, Error> { … }
// 2026-12-17T10:00:01Z ERROR parse_array{input="[1 2"}: expected ',' at 3
```

This answers "where did this come from" with *logical* locations that the
programmer named, and works across threads and services (OpenTelemetry
propagates a trace id in message headers). Cost: per span entered, on every
call; usually sampled or filtered by level. Output is timestamped and not
deterministic. In Salvo this family is a library on top of effects, not a
language feature (option G).

## 4. The families compared

| Family | What is recorded | Captured when | Cost (time, size) | Across actors / async | Deterministic | In tests | Rust / Kotlin mapping in Salvo |
|---|---|---|---|---|---|---|---|
| **Stack at construction or panic** (Java, JS, Go panic, Rust `RUST_BACKTRACE`) | The call stack, including frames above the catch | When the error object is built, or the panic starts | Stack walk per error, proportional to depth. Rust: off unless enabled. | No. Needs separate async-trace machinery | No: host frame names, inlining, line numbers | Would show generated-code frames | Rust: no stack at a `throw` (it is a return). Kotlin: would need stackful `ThrowSignal` and a generated-line to Salvo-line map. Differs per backend. |
| **Path through propagation** (Python, .NET, OCaml, Zig) | The sites between the throw and the catch | During unwinding or at each error return | Zig: ring buffer, one write on the success path in the first non-failable caller plus a hidden pointer parameter, a few operations per hop (3.4). OCaml: off by default | Per thread or per stack; across actors only if carried in a message | Yes if the sites are Salvo locations | Natural: print it when a test fails | Rust: hook exists in the `Break` arm. Kotlin: needs a catch-and-rethrow per call or per function. |
| **Programmer-written context** (Go `%w`, `anyhow::Context`, Roc `?` tags, Python `add_note`) | Only what the programmer wrote | On the error path where they wrote it | Cheap, error path only | Yes, it is part of the value | Yes | Appears in the message | A library pattern today. A std helper would be an API decision. |
| **Throw site only** (location of the `throw`, as a `#[track_caller]` panic or Salvo's `[assert-trap]`) | One location | At the throw | A constant per site | Yes if stored in the value; otherwise no | Yes | One line | Both backends can spell it as a constant. Needs somewhere to put it (section 5, B). |
| **Caller location as a value** (`#line`, `source_location`, `?kk-file-line`, `track_caller`) | One location, chosen by the caller | At compile time | An argument | Yes, it is data | Yes | Only if the failing function reports it | Needs a compiler-filled implicit parameter. A language extension. |
| **Implicit call stack** (`HasCallStack`) | A list of call sites for annotated functions | At each annotated call | A list push per annotated call, always | Only if carried explicitly | Yes | Prints with the error | The `[Throw<M>]` list already marks the functions. Cost on every call is avoidable, see C. |
| **Spans** (`tracing`, OpenTelemetry) | Named regions the programmer entered | At span entry | Per span, per call | Yes, designed for it (trace ids) | No (timestamps, ids) | Not by default | A library over effects. No language change. |

Reading the table for Salvo's constraints:

- *Deterministic and identical on both backends* rules out the first row as
  the user-visible output and favours rows 2, 3, 4 and 5.
- *Cost on the success path* favours Zig's design: the recording happens only
  where an error is already being returned.
- *Across actors* is not something any design here gives for free. Salvo
  already forbids a throw from crossing a member, so the question is only
  about faults (traps), section 5.

## 5. Options for Salvo

The options are building blocks; section 5.8 combines them. For each: what
the user's JSON test would print (**mock-up**), the cost, what it changes in
the language, what core versus each backend does, and how it interacts with
`try`, `Result`, actors, linear values and the host ABI. Because `Throw` has
no handlers, "a handler that catches and rethrows" in this section means a
`try` followed by `throw(_)` or by a new `throw`, which is the only way a
Salvo program can do it.

A note on the location text used throughout: `module:line:col`, the same as
`[assert-trap]`, so `json:145:9` and `json.test:3:15`. It does not depend on
how the file was loaded.

The mock-ups use the user's demo. `demo/json.sv` line 145 col 9 is the
`throw(InvalidValue …)`; line 105 col 15 is the inner `parse_json` call inside
`try`; line 109 col 22 is the new `throw(pretty_err(…))`. `json.test:3:15`
stands for the test body's call (the real number is whichever line the
failing test has).

### 5.0 What "core states the fact" means for each option

Per AGENTS.md ([backend-core-layers]): core holds Salvo facts, the backend
spells them. Two facts are candidates here.

- **A throw site** is a `(module, line, col)` plus the enclosing function's
  name. The IR already has it (`Expr.span` on `Throw` and on every `Call`).
- **A propagation hop** is a call to a throwing function, whose callee threw;
  and the `try` that caught it; and a `throw(_)` that threw it again. Core
  can state, backend-neutrally: "the *error path* of a failure is the
  ordered list of throw sites, propagation hops and catches the failure's
  event went through since the activation began or the path was last
  reported".

A backend then decides how to record it. A garbage-collected backend with
expression blocks would care about the hop recording because it has no
natural place for it, which is the Kotlin cost below. So the fact belongs in
core and the spelling in the backends.

### 5.1 Option A: a backend-native stack trace

*Idea:* on a failure that reaches the top, print the host's trace.

*Today:* traps already do (the Kotlin `at salvo.main.MainKt.main(main.kt:33)`
line; Rust's panic header). Throws never reach the top.

*For throws:* Kotlin would build `ThrowSignal` with a writable stack
(remove the `false, false` from `throwsignal.kt`), read it at the catch, and
print JVM frames. Rust has no stack to capture at a throw. It would call
`Backtrace::capture()` explicitly in `propagate`, so the first hop already
gives frames in generated `.rs`.

*Mock-up for the JSON test:* Kotlin prints `at salvo.json.JsonKt.parse_json(json.kt:211)`-style
frames in generated `.kt` line numbers; Rust prints `json.rs` lines. Not
comparable, not Salvo source.

*Cost:* Kotlin stack fill on every throw, and Salvo uses throws for ordinary
control flow, so this puts a price on every `try`. Rust: environment-gated.

*Surface change:* none, but output differs per backend, which Salvo's tests
cannot assert.

*Verdict:* worst fit. It answers a different question (where is the host
program) and the answer is in generated code. Keep it only as what traps
already show.

### 5.2 Option B: the throw site, attached to the failure

*Idea:* the compiler records where each `throw` is, and the failure carries
it.

*How it can be carried.* There are two ways, and the choice matters.

- **B1, in the value.** The `Err` arm of a `try` would hold the message plus
  a location. That changes what `try` produces (`[throw-try]` says the arm
  "holds nothing but the message"), changes `Throw<M>`'s row, the generated
  union and the actor wire format. It is a large language change. Not
  recommended.
- **B2, beside the value.** The throw writes the site into a per-thread slot
  (a `thread_local!` on Rust, a `ThreadLocal` or a field of the stackless
  signal on Kotlin) just before it leaves. The reader (the test harness, a
  report) reads the slot right after the catch. No type changes. This is what
  OCaml does for its backtraces (3.4).

*Mock-up (B2), the user's test:*

```text
test json :: trailing ... FAILED
    Expected end of JSON definition:
`1 2`
   ^
    thrown at json:109:22
```

That is the *outer* `throw(pretty_err(…))`, because it is the throw that
reached the harness. The informative site (`json:145:9`) was overwritten
when the parser threw again, so B alone does not solve the JSON case. It
does not solve `expect_eq` either: the site it would name is the `throw`
inside `std.test`, not the line of the test that called `expect_eq`. That is
the central limitation of "the throw site only".

*Cost:* one constant string and one slot write per throw. Always on is
acceptable.

*Surface change:* none for B2.

*Interactions:* `try`, `Result`: the slot is not part of the `Result`, so a
`Result` stored and thrown later reports the later site. Actors: a throw
cannot cross a member, and the slot is per thread; clear it at the start of
each activation. Linear values: no interaction, no value is stored. Host
ABI: none.

### 5.3 Option C: the error path, recorded at each hop (Zig-style)

*Idea:* record every hop the failure took (throw site, each call that
propagated it, the catching `try`, the `throw(_)` or new `throw` after it) in
a small per-thread ring buffer. Print it when a failure is reported.

*Mock-up for the JSON test (accumulate, do not clear at `try`):*

```text
test json :: trailing ... FAILED
    Expected end of JSON definition:
`1 2`
   ^
    error path (innermost first):
      throw    json:145:9      in parse_json(Mut ParsingJson)
      call     json:105:15     in parse_json(Str)
      caught   json:105:9      try in parse_json(Str)
      throw    json:109:22     in parse_json(Str)
      call     json.test:3:15  in test "trailing"
```

(`in <fn>` names the enclosing function; a lambda is `<lambda>`.) This tells
the user which `throw` ran (for a truncated input it would name one of the
seven `UnexpectedEnd` sites), and also that the message was rewritten at
line 109. For `expect_eq`:

```text
test calc :: sums ... FAILED
    expected 2, got 1
    error path:
      throw    std.test:148:9  in expect_eq
      call     calc.test:7:5   in test "sums"
```

That second case is the strongest use case outside JSON: today the failure
has no location at all (section 2.2).

*What is recorded and when the buffer is forgotten.* This is the design
choice that decides whether the feature is useful.

- *Accumulate across `try`.* Zig's langref example shows both the handled
  error's sites and the new error's sites in the one trace, so in that
  example a caught-and-replaced error is not lost (3.4). I did not verify
  whether Zig clears its trace for other forms of handling (I recall that it
  does for some), so "accumulate" is a design choice here, not a statement
  about Zig. The JSON case needs it.
- *Cost of accumulating:* a recovered error leaves hops in the buffer, so a
  later unrelated failure in the same activation would show stale hops.
  Mitigations, cheapest first: clear at the start of each test and each
  actor activation; cap the buffer (Zig's ring); mark each `throw` as the
  start of a *segment* so the printer can show only the last N segments;
  clear when a `try` completes on its `Ok` arm (adds a write on the success
  path, so it is the one choice that is not free).
- `throw(_)` is the existing "pass the error on" form (Q24 in the
  named-unions record, `[throw-row]`). It could be defined as "continues the
  segment", and any other `throw` as "starts a segment, and the previous one
  stays above it as the cause". That is Python's `__context__` rule using a
  syntactic marker Salvo already has.

*Cost.*

- **Rust:** none on the success path. The `Break(__m_)` arm that
  `propagate` already writes at every call to a throwing function gets one
  more statement: push a site id (a `u32` into a thread-local array, with a
  count). The throw itself and the `try`'s catch each push one. Binary size:
  one `u32` push per call site of a throwing function plus one static table
  of `"module:line:col in fn"` strings.
- **Kotlin:** nothing is emitted today at intermediate frames. Two spellings:
  1. *Per call site:* wrap each call to a throwing function in
     `try { f(..) } catch (s: ThrowSignal) { Trace.push(SITE); throw s }`.
     JVM exception tables cost nothing when no exception occurs (background
     knowledge, not measured here), and the
     signal is stackless, so a rethrow is cheap. The price is bytecode size
     and a heavier emitter: Kotlin's `try` is an expression, but each call
     is currently emitted as a plain expression in arbitrary positions, so
     the wrap has to preserve evaluation order. I did not check every
     emission site for that.
  2. *Per function:* one `catch` around the body of each function that
     declares `[Throw<M>]`, pushing the function's declaration site. Coarser
     (the line of the call inside the function is lost) and cheaper to emit.
- Both backends: the buffer is per OS thread. On the actor pools an
  activation runs to completion on one thread ([actor-kind]), so a
  thread-local buffer needs no lock.

*Deterministic:* yes, if each hop's text is a Salvo location. The two
backends must record the same hops. That is a testable requirement: a
run-data case could assert the trace text of a failing program on both
backends, the way it asserts stdout today.

*Surface change:* none if it is printed only. If programs can read it, a
std function and a `Trace` type appear (Q4).

*Interactions.*

- `try`, `Result`: `try` is a catch hop. A `Result` stored and thrown later
  restarts a segment at the new `throw`; the original site is lost unless the
  user kept it. This is the same limit as Zig's.
- Handler catch-and-rethrow: covered by accumulating.
- Actors: a throw cannot cross a member, so a path never crosses a message.
  Traps in actors are not throws and are not covered (Q6).
- Linear values: the buffer holds site ids, never values, so no obligation
  arises.
- Generated host ABI: unaffected. The buffer is internal to emitted code and
  std's runtime. A host function that fails is already a trap, outside this.
  (I did not check whether any `platform fn` can declare `[Throw<M>]`.)
- Generics and stamped code: a site inside a stamped template reports its
  template line, as `[assert-trap]` messages do today (not verified for
  stamps).

### 5.3a Option C2: the error path carried with the failure

Added 2026-12-17 after the user asked two questions about option C. The
first was whether the path could live in the error value, not in a separate
store that has to be cleared. The second was whether variants of `throw`
could say whether an error is fresh.

*Idea:* record the same hops as C, but keep them with the failure, not in a
per-thread buffer. The path is not part of `M`: `Throw<M>`, the type of
`try` and every program's view of `Result` stay as they are. This differs
from B1, which put a location in the visible `Err` payload. The path lives
in two places:

- **While the failure propagates**, in the channel each backend already
  has. On Rust, `ControlFlow::Break(m)` becomes `Break((m, path))`, where
  `path` is one pointer (a boxed growable list). On Kotlin, it is a field
  of `ThrowSignal`, which is already an object
  (`runtime/throwsignal.kt:4`, `ThrowSignal(payload, tag)`). The throw
  allocates the path, and each hop appends to it. The success path pays
  nothing on Rust beyond the wider `Break` payload.
- **After a `try` catches it**, in the `Err` arm of the `Result` the `try`
  produces, as a hidden field. `Result` is the std union `Ok T ?| Err ...E`
  (`lib/std/core/result.sv:118`), so this is a representation change to one
  compiler-known union. Equality, hashing and ordering ignore the field.
  Copying a `Result` shares the path and does not clone it. A `Result` built
  by hand (`Err(x)`) has no path.

*Which `throw` forms do what.* With the path in the value, nothing ever
needs clearing. Each `throw` form decides what the new failure carries:

- `throw(m)` starts a new path.
- `r ?: throw(_)` continues the path `r` carries. This is the existing
  "pass the error on" form ([throw-row]), so it needs no new syntax.
- **A cause form** starts a new path and keeps the caught failure's path
  below it as its cause. Python's `raise X from Y`, Rust's `.context()` and
  Go's `%w` are the models. The spelling is a language decision (Q2b).
  One possible spelling is `throw(m, from = r)`, where `r` is a `Result`
  whose `Err` arm holds a path.

*Why the cause form is needed.* The JSON case catches into a `Result`,
then throws a new message built from the payload (`demo/json.sv:99–111`):

```salvo
let result: Result<Json, JsonParseError> = … try { parse_json(Mut ParsingJson { … }) }
when result {
    is Ok json { return json }
    is Err err { throw(pretty_err(str, err)) }
}
```

`pretty_err(str, err)` is a new `Str`, and the compiler cannot know that it
came from `err`. Under C, this case works only because nothing cleared the
buffer between the catch and the rethrow. Under C2 a plain `throw` here
starts fresh and prints two hops. The author gets the five-hop path of
section 5.3 by writing the cause form:

```salvo
    is Err err { throw(pretty_err(str, err), from = result) }   // spelling open (Q2b)
```

*Mock-up for the JSON test with the cause form:*

```text
test json :: trailing ... FAILED
    Expected end of JSON definition:
`1 2`
   ^
    error path (innermost first):
      throw    json:109:22     in parse_json(Str)
      call     json.test:3:15  in test "trailing"
    caused by:
      throw    json:145:9      in parse_json(Mut ParsingJson)
      call     json:105:15     in parse_json(Str)
      caught   json:105:9      try in parse_json(Str)
```

An implicit rule would avoid the new form. For example: "a throw inside the
`Err` arm of a `when` over a `Result` that holds a path chains to it". That
is inference over the code's shape and reads differently from what is
written, so it is listed as an option, not recommended.

*What C2 fixes compared with C.*

- **No clearing rule.** An `Ok` holds no path and a new failure starts a
  new one, so stale hops from a recovered error cannot appear. Q2's options
  (a)–(c) do not arise.
- **A stored `Result` keeps its origin.** A `Result` thrown much later with
  `?: throw(_)` still names the original throw. Under C, the buffer would
  hold whatever ran in between.
- **No global state.** Nothing depends on an activation staying on one
  thread.

*What C2 costs compared with C.*

- One pointer wider: every Rust `Break` payload and every caught `Err` arm.
- An allocation per failure (the path list) instead of writes into a
  preallocated ring.
- A representation change to `Result` that both backends and the generated
  union code must follow.
- Without the cause form, the JSON case is no better than Q1(c).

*Interactions.*

- Actors: a `Result` sent in a message raises the question of whether its
  path is serialized or dropped (Q2c). A throw still cannot cross a member.
- Linear values: the path holds site ids, never values, so no obligation
  arises. Sharing the path when a `Result` is copied keeps `copy` cheap.
- Generated host ABI: a host function that returns a `Result` would need the
  hidden field, or a rule that host-built `Result`s carry none. Not checked.
- Kotlin: the per-call catch-append-rethrow of Q3(a) is still needed to
  record intermediate hops. C2 changes where the hops go, not how Kotlin
  sees them.

*Where the path could live, summarised.*

| Store | Clearing rule needed | Survives a stored `Result` | Cost |
|---|---|---|---|
| Per-thread buffer (C) | yes (Q2) | no | a write per hop; needs one activation per thread |
| In the propagating failure (C2) | no | n/a while in flight | one pointer in `Break` / a field on `ThrowSignal` |
| Hidden field of `Err` (C2) | no | yes | one pointer per caught `Err`; a `Result` representation change |
| Hidden parameter (Zig's form, via a compiler-filled implicit) | yes | no | a parameter on every call; unnecessary given the two above |

### 5.3b Kotlin: exceptions or returned results

The user also asked whether Kotlin could drop `ThrowSignal` and return
results as Rust does, so that both backends lower a throw the same way.
This is independent of C versus C2: under either, `ThrowSignal` can carry
the path or the buffer can be written from a catch.

- **Gain:** one propagation point per call on both backends, so Q3 becomes
  moot and the recording code is the same shape in both emitters.
- **Success-path cost on the JVM:** exceptions cost nothing until thrown
  (background knowledge, not measured). A returned result costs a check at
  every throwing call, and a sealed `Continue`/`Break` type allocates on
  every call. A sentinel encoding (`Any?` plus a `Failure` object) avoids
  the allocation but boxes primitive returns.
- **Higher-order code:** Kotlin's `inline` std functions pass a lambda's
  throw through for free today. With returned results, every effect-generic
  std function has to propagate explicitly, as the Rust emitter already
  does. Host `.kt` files that call Salvo callbacks would follow suit; how
  many there are was not checked.

Treated here as a separate representation question (Q3d), not a
prerequisite for traces.

### 5.3c Option C3: the path in a visible `Thrown` value

Added 2026-12-17 after the user asked whether the path could live in a
std value beside the error, `Thrown<…>`, which a `try` then holds in its
`Err` arm. This is C2 with the hidden field made a type: `try` produces
`Result<T, Thrown<…>>` and a program reads the path as a field. The
open choice is where the error row goes.

**(A) One `Thrown` per failure, over the whole row:**
`Result<T, Thrown<A, B>>`, with `Thrown` holding `error: ...E` and
`trace: Trace`.

- One path per failure, which is what a path is: a failure travels one way
  whatever its error type, and `?: throw(_)` carries the one value on.
- Narrowing by error type is one level down:
  `is Err t { when t.error { is A a { … } is B b { … } } }`. `Thrown` is a
  struct, not a union arm, so no chain head reaches inside it.
- **Needs a language extension (verified).** A row parameter is taken only
  by a `type`, an `effect` or a `fn` ("only a `type`, an `effect` or a `fn`
  takes a row parameter"), and `...E` goes only into a union's row argument,
  a tag's payload, a `Throw` entry or a fn parameter, not a struct field
  (nor a struct-like arm's field). A plain `struct Thrown<E> { error: E, … }`
  over a written union works, but a free union of named error types such as
  `A | B` cannot be written in a type position without declaring it ("no
  union in scope has the arms `A | B`").
- **Widening needs a rebuild (verified).** A user struct is covariant in a
  parameter it only reads ([union-variance]): `Thrown<E.(A1 | B1)>` passes
  where a `Thrown<E>` is read, on both backends. But `Thrown<E.A1>` (a
  one-arm subset, held as its payload) and `Thrown<A>` into a row holding
  `A` and `B` are refused inside a container, because they are not one value
  at run time. Joining two `try`s with different error types
  (`if c { try { fa() } } else { try { fb() } }`) or passing a narrower
  `Thrown` to a wider parameter would need a rebuilding conversion of
  `Thrown`, which [union-variance] refuses for containers today.

**(B) A row of `Thrown`s, one per error type:**
`Result<T, Thrown<A>, Thrown<B>>`.

- Joins work today: error rows join as the union of their members
  ([type-union-join]).
- Narrowing is one level: a type test on a row member,
  `is Err Thrown<A> t`.
- **Needs row mapping**, a type-level feature Salvo does not have: `try`
  over a body that throws the row `M` produces `...Thrown<M>`, one per
  member, and every generic function over `Result<T, ...E>` that catches or
  rethrows must spell the mapped row in its signature.
- The type says "one path per error type", which is not what happens, and
  every signature writes `Thrown` once per member.

**Against C2 (hidden field) plus a reader function.** Both forms make the
path a visible part of `try`'s type, so `Thrown` reaches every signature
that returns or passes on a `try` result, and a hand-built `Err(e)` is a
second kind of error result with no path. (Two sites in the repository
return a `try` today, out of 151 `try`s; tests compare a `try` against a
hand-built `Err` with `expect_eq`, which would need the error read out.)
C2 with a std reader (`trace(r)`, Q4 (b)) keeps `try` as `Result<T, E>` and
changes no signature; its price is a hidden field that equality, hashing
and the wire format must ignore.

| | C2 + reader | C3 (A) one `Thrown` | C3 (B) row of `Thrown`s |
|---|---|---|---|
| `try`'s type | `Result<T, E>` | `Result<T, Thrown<...E>>` | `Result<T, ...Thrown<E>>` |
| Path readable by a program | through `trace(r)` | `t.trace` | `t.trace` |
| New language feature | hidden field in `Err` | a row in a struct field, and a rebuilding conversion of `Thrown` | row mapping |
| Joins of two `try`s | as today | need the rebuild | work today |
| Narrowing by error type | as today | one level down (`t.error`) | as today, one level |
| Signatures touched | none | every one passing a `try` result | every one passing a `try` result |

**Assessment.** If the path is to be in the type, (A) is the better model:
one path per failure, and its two gaps (a row in a struct field, a rebuild
when a `Thrown` widens) are contained compiler work. (B) costs a type-level
feature for a model that misstates what a path is. Neither is cheaper for
users than C2 with a reader, which is still the recommendation (Q2a); C3 (A)
is the choice if the user wants the path explicit in types.

### 5.4 Option D: a `HasCallStack`-like implicit that functions opt into

*Idea:* a compiler-known implicit parameter, for example
`?loc: Location`, filled with the *call site* of whoever calls the function,
as Koka's `?kk-file-line` and Swift's `#line` default are.

```salvo
fn expect_even(n: Int, ?loc: Location) [Throw<Failure>] -> None {
    if n % 2 != 0 {
        throw(Failure { message: "odd: ${n} at ${loc}" })
    }
}
```

*How it fits Salvo's implicits.* A Salvo implicit is a function found *by
name* at the call site whose type fits (Implicit-Parameters.md). A
compiler-filled `Location` would be a new kind: a value no declaration
supplies. It is the one option here that needs a new resolver rule.

*Mock-up for the JSON test:* only functions that take `?loc` can report it;
the parser's `throw`s do not take one, so nothing changes until every parser
function is annotated and passes `loc` on, which is the `HasCallStack`
annotation burden. For `expect_eq`, one annotation in std fixes every
assertion.

*Cost:* an argument on every call of an annotated function, success or
failure (Rust's `#[track_caller]` makes it a hidden constant; Salvo would
have to pass it).

*Use cases beyond this one:* custom assertion helpers (Testing.md's
`expect_sorted`), library functions that trap on bad arguments and should
blame the caller (a trap in `halve` names the assert inside `halve`, not the
call), and std wrappers that end in `?: unreachable!()`, whose trap reports
the std location where it is written.

*Interactions:* `try`/`Result`: none. Actors: the location is data and
travels in a message if it is a struct field; sends are not calls with
implicits, so I would expect it to need care. Linear: none. Host ABI: a
`Location` struct appears in generated signatures. Backends: just a value, so
no backend change beyond emitting a constant.

*Verdict:* a good tool for trap reporting and assertion helpers, and a poor
fit for the JSON problem alone. If C exists, D is needed only for traps and
`track_caller`-style blame, which is a second reason to decide it separately
(Q5).

### 5.5 Option E: programmer-written context

*Idea:* no compiler support. The programmer adds context where it matters.

With what Salvo has today the JSON code could say, at the call that catches
the inner error:

```salvo
struct JsonContext { while_parsing: Str, cause: JsonParseError }

fn parse_array(parsing: Mut ParsingJson(?s)) [Console, Throw<JsonContext>] -> Json {
    return try { next_element(parsing) } ?: throw(JsonContext {
        while_parsing: "array element at ${parsing.pos}",
        cause: _,
    })
}
```

(Mock-up, not compiled. `_` is only the pass-through argument of
`throw(_)` today, not a value you can put in a field, so a real version
would bind the `Result` and `when` on its `Err` arm. `next_element` is
invented.) The point is the shape: a typed cause chain the
program can inspect, as in Go and Python, and Roc's `? Tag`.

*What the JSON test would print:* whatever message the author builds,
`Expected ',' while parsing array element at 12`. Deterministic, and
survives anything, including `Result`s stored for later and actor messages.

*Cost:* the author's time, and one extra throw row member per layer.

*Surface change:* none to the language. A std helper (a `Context<E>` struct
or a `context(…)` function) is an API-shape decision; leaving it as a
documented pattern is not.

*Limit:* it does not tell you about the sites you did not annotate. It is
the right tool for *meaning* ("while parsing array") and the wrong tool for
*location* (the machine can supply that for free).

### 5.6 Option F: a test-runner-only report

*Idea:* implement C (or B2) in emitted code and show the result only in
`salvo test` failure output. Nothing changes in the language or in a
program's own output. Programs outside tests print what they print now.

*Why this is a good first step:*

- The harness is the one place where every throw ends. A failing test is the
  exact moment the user asked about ("a test fails … and I could not tell
  where it came from").
- The stdout that run-data `expected.txt` files compare is the program's, not
  a test report, so a report format is not pinned by those files. I did not
  check whether a CLI test asserts on report text.
- The `std.test` harness already reads the outcome off a `try`
  (Testing.md, "How a test fails"), and prints a
  trap's `at module:line:col` today (Testing.md, "Traps in tests").

*Mock-up:* the `error path` block in 5.3, printed under the failure.

*Cost:* the same as C if emitted always. Alternative: emit the recording code
only for programs that are being tested (a test build), which keeps ordinary
binaries unchanged. Salvo has "no build modes" for assertions ([assert-trap],
user decision 2026-09-23, A-4), so a test-only emission is a different thing:
it changes observability, not behaviour. It is still a policy choice (Q7).

*Surface change:* none, apart from the report format.

### 5.7 Option G: debugger and tracing integration

*Idea:* give users the "where did this come from" answer through tooling
rather than through the language.

- **Debugger:** `salvo run` could emit debug info that maps generated lines
  to Salvo lines (Kotlin SMAP, line-mapping debug info on Rust). I did not
  verify what either toolchain supports for a foreign source language. It
  solves native traces (option A) rather than error paths.
- **Spans:** because Salvo has effects, a `Span` effect with a handler that
  collects names, and `use Span("parse_array") { … }`, can be written in std
  today with no language change, and a test handler can print the active spans
  on a failure. It is the Salvo-shaped version of `tracing`.
- **LSP:** a go-to-throw feature that lists every `throw` that can reach a
  given `[Throw<M>]` is static information the compiler has.

*Surface change:* none for spans (a library), tool work for the others.

*Verdict:* worth keeping on the list, not an answer to the immediate
question.

### 5.8 Combinations

| Combination | What the user gets | Surface change | Notes |
|---|---|---|---|
| **F + C** (recommended start) | The `error path` block under every failed test, on both backends, identical text | none | Kotlin cost is the open item (per call or per function, Q3). Programs can later opt in to reading it. |
| **F + C2** | The same block, with a `caused by:` section where the author wrote the cause form | a cause form of `throw`: DECISION (Q2b) | No clearing rule; a stored `Result` keeps its origin; one pointer wider `Break` and `Err` (5.3a). |
| C + std `trace()` API | The same, readable by programs (`salvo run` could print it for a top-level `try` result the author chooses) | a std function and type: DECISION | Needs a use case beyond tests (a CLI that reports its own failures). |
| B2 only | `thrown at <site>` of the last throw | none | Cheapest; fixes `expect_eq`'s lack of a line only if the site is the *call*, which B2 does not give (it gives the throw inside `expect_eq`). |
| C + D | C for throws; D for traps and caller blame | a compiler-filled `Location` implicit: DECISION | Justified by assertion helpers and std `unreachable!()` wrappers; do after C. |
| E alone | Typed context | none (pattern); a std helper is a DECISION | Complementary to everything else. |

## 6. Questions for the user

Each question is a decision for you. Q1 sets the direction. Q2, Q3, Q4 and
Q7 only matter if Q1 is (a) or (b). Q5, Q6 and Q8 are independent.

One requirement runs under Q1(a) and Q1(b): the path text must be identical
on both backends. Nothing enforces that today for failure reports. A run-data
case that asserts the path text of a failing program on both backends would
be the test, and it is part of the cost. (Q1(c) records one site, which has
the same requirement in a smaller form. Q1(e) is explicitly backend-specific
and Q1(d) records nothing.)

### Q1 (central). Should Salvo record the path a failure travelled, and where should it show first?

- **(a) Record the error path (option C) and show it only in `salvo test`
  failure reports (option F).** No language change. The JSON test would
  print:

  ```text
  test json :: trailing ... FAILED
      Expected end of JSON definition: …
      error path (innermost first):
        throw    json:145:9      in parse_json(Mut ParsingJson)
        call     json:105:15     in parse_json(Str)
        caught   json:105:9      try in parse_json(Str)
        throw    json:109:22     in parse_json(Str)
        call     json.test:3:15  in test "trailing"
  ```

  (Two functions are named `parse_json`; the parameter types tell them apart.
  The exact format is not part of the question.) This option bundles two things on purpose: C is the recording and F is
  where it first becomes visible. Choosing (a) does not rule out (b) later.
- **(b) Record it and make it a language feature programs can read**
  (`error_path()` in std, printed by `salvo run` as well). Needs a second use
  case, see Q4.
- **(c) Record only the throw site (option B2).** `thrown at json:109:22`.
  Cheapest, and for the JSON case it names the wrong site.
- **(d) Nothing in the compiler; document the context pattern (option E).**
- **(e) A native stack trace (option A).**

**Recommendation: (a).** It answers the request that started this document.
It has two use cases: the JSON failure, and every `expect_eq` failure, which
today has no location at all (section 2.2). It costs nothing on the success
path on Rust, needs no language-surface decision, and builds the recording
that (b) would need. (e) is the weakest fit because the frames name
generated files.

### Q2. Where is the recorded path stored, and what ends it?

Revised 2026-12-17 after option C2 (5.3a) was added. Q2a picks the store.
The clearing choices (Q2's original (a)–(c), kept below) apply only if Q2a
is the per-thread buffer. Q2b and Q2c apply only if it is C2.

#### Q2a. The store

- **(a) A per-thread buffer (option C)**, with a clearing rule from the list
  below.
- **(b) With the failure (option C2):** in the propagating failure, then in
  a hidden field of the caught `Err`. Nothing is cleared. `throw(m)` starts
  a path, `?: throw(_)` continues one, and a cause form chains.
- **(c) A per-thread buffer cleared by the `throw` form:** a plain
  `throw(m)` clears it, while `throw(_)` and a cause form keep it. This also
  removes the stale-hop problem, because every failure begins with a throw.
  But the cause form names the wrong path if anything else threw and
  recovered between the catch and the rethrow.
- **(d) In a visible `Thrown` value (option C3, section 5.3c):** `try`
  produces `Result<T, Thrown<...E>>` (one `Thrown` over the row) or
  `Result<T, ...Thrown<E>>` (a row of `Thrown`s). The path is a field
  programs read. Each form needs a language extension (a row in a struct
  field and a rebuilding conversion, or row mapping), and `Thrown` reaches
  every signature that passes a `try` result on.

**Recommendation: (b).** It is the only store under which every `throw` form
records the right path whatever ran in between, and it needs no global state.
Its costs are one pointer in each `Break` and caught `Err`, and a
representation change to `Result`. The JSON case needs the cause form.
With a std reader (Q4 (b)) it gives programs the path without (d)'s reach
into signatures; (d)'s one-`Thrown` form is the choice if the path should
be explicit in types.

#### Clearing rules, if Q2a is (a)

How hops are grouped when printed, and the size of the buffer, are
implementation details to settle in a plan.

- **(a) Never at a `try`.** The path accumulates until the harness reports
  it, and each new test or actor activation starts empty. The JSON path is
  the five lines in Q1(a).
- **(b) Clear at each `try`.** The JSON path becomes
  `throw json:109:22` and `call json.test:3:15`: the `try` at line 105 erases
  the inner throw. For this case that is no better than Q1(c).
- **(c) Clear when a `try` ends on its `Ok` arm.** Fewer stale hops after a
  recovered error, one extra write on every successful `try`.

**Recommendation: (a).** Keeping the handled error's hops is what makes a
caught-and-replaced error traceable, which is the JSON case. Stale hops after
a recovered error are the cost; (c) can be added later if they confuse
people.

#### Q2b. If C2: how is a cause written?

- **(a) An argument of `throw`:** `throw(pretty_err(str, err), from = result)`,
  where `result` is the `Result` whose `Err` arm holds the cause's path.
- **(b) A separate std function**, for example `rethrow(m, result)`.
- **(c) No written form; an implicit rule:** a throw inside the `Err` arm
  of a `when` over a path-holding `Result` chains to it.

**Recommendation: (a).** It keeps one throwing function and says the link
where it is made. (c) is inference over the code's shape, which goes against
what-is-written-wins. All three spellings are open.

#### Q2c. If C2: does a `Result` sent in an actor message keep its path?

- **(a) No.** The path is dropped at the wire. The receiver sees a `Result`
  with no path, as if it were built by hand.
- **(b) Yes.** The path is serialized with the message. The hops then name
  another actor's code, and the wire format grows.

**Recommendation: (a)** until a failure report across actors is asked for.

### Q3. How may the Kotlin backend record hops?

Rust already has the hook at each call. Kotlin needs new emission.

- **(a) Per call site:** wrap each call to a throwing function in a
  `try/catch` that pushes the site and rethrows. Same text as Rust. More
  bytecode. No run-time cost when nothing is thrown.
- **(b) Per function:** one `catch` around the body of each function that
  declares `[Throw<M>]`, pushing the function's declaration site. Less
  emission. The path then names functions, not call lines, so Rust must
  record the same coarser hops to keep the text identical. For the JSON
  case it would print:

  ```text
        throw    json:145:9      in parse_json(Mut ParsingJson)
        through  json:138:4      parse_json(Mut ParsingJson), declared here
        caught   json:105:9      try in parse_json(Str)
        throw    json:109:22     in parse_json(Str)
        through  json:99:11      parse_json(Str), declared here
        call     json.test:3:15  in test "trailing"     (the test body is a function too)
  ```
- **(c) Record only the throw and the catch** on both backends. Less
  emission than (a) or (b), but still a change: Kotlin emits no recording
  code at a throw or catch today. Loses every intermediate call.

**Recommendation: (a).** It is the only option that keeps call-line precision
on both backends, and it stands on that without a number. The first step of a
plan would still be to build std's Kotlin output with it and report the
bytecode growth, so you can veto it on size. If you do, the fallback is (b)
on both backends, not different traces per backend.

- **(d) Drop `ThrowSignal` and return results on Kotlin, as Rust does**
  (5.3b). Then both backends have one propagation point per call, and (a)
  comes for free. It costs a check, and possibly an allocation, at every
  throwing call on the JVM, and explicit propagation through every
  effect-generic std function. It is independent of the store chosen in
  Q2a. Not recommended as part of this work, but it could be its own
  representation item.

### Q4. Can a program read the path, or only the runtime and test harness?

- **(a) Only the harness and the runtime's own reports.** No std change.
- **(b) A std function** such as `error_path() -> Str`, callable in the `Err`
  arm of a `try`:

  ```salvo
  is Err err {
      println("failed: ${err}\n${error_path()}")
      throw(pretty_err(str, err))
  }
  ```

**Recommendation: (a).** The standing rule asks for a use case beyond the
motivating one. A command-line tool that prints its own failures would be one,
and I know of none in this repository. (b) is a std API shape, so it is your
decision when that use case exists.

### Q5. Should functions be able to ask for their caller's location (option D)?

- **(a) No, not now.** Traps keep `at module:line:col` of the written
  `assert!`.
- **(b) Yes: a compiler-filled implicit `?loc: Location`.**

  ```salvo
  fn halve(n: Int, ?loc: Location) -> Int {
      assert!(n % 2 == 0, "halving an odd number at ${loc}")   // spelling open
      return n / 2
  }
  ```

**Recommendation: (a) for now.** Option C already gives `expect_eq` a call
line, which covers the strongest use case. D helps traps in helpers, which is
a smaller problem. Revisit when a trap in a std wrapper is reported as a std
location and misleads someone. (A `#[track_caller]`-style attribute with no
visible parameter is a third spelling; I left it out because it is a second
language-surface decision on top of this one.)

### Q6. Should this work also cover actor faults?

Today an actor that traps with nobody watching prints
`salvo: an uncaught fault on pool 1: salvo: negative at main:7:9` (verified,
section 2.2). That names where the trap is, not which actor member ran or
who sent the message.

- **(a) Out of scope here.** Record "actor faults: add the actor and member
  name, perhaps the sender" in ROADMAP.md as its own item.
- **(b) In scope:** add the actor's name and the member to the fault line
  (`... on pool 1 in Worker.double: salvo: negative at main:7:9`).

**Recommendation: (a).** Faults are traps, not throws, so the error path of
Q1 does not apply to them. This is a separate feature, though a cheap one.

### Q7. Emit the recording in every program, or only in the program `salvo test` builds?

- **(a) Every program.** The same generated code everywhere.
- **(b) Only in the program `salvo test` builds.** Ordinary binaries are
  unchanged. A program's own behaviour is the same either way, only the
  failure report differs.

A run-time flag (`salvo run --error-path`) is not offered. It would make
the output depend on a mode, which conflicts with [assert-trap]'s decision
that Salvo has no build modes (A-4) and with identical output on both
backends.

**Recommendation: (a).** A feature that exists in
some builds ends up with a vocabulary nobody trusts, which is the reason
[assert-trap] gives. If you veto Q3(a) on size, (b) here is the fallback.

### Q8. Should Throwing.md show the context pattern (option E)?

- **(a) Add a short section to Throwing.md** showing how to wrap an inner
  error with context in today's Salvo. No std change, no language change.
- **(b) Add a std helper** (`Context<E>` or a `context(…)` function). A std
  API shape.
- **(c) Nothing.**

**Recommendation: (a).** Option E answers a different question (what the
program was doing, not where the code is), it works today, and the same
pattern appears in Go, Rust (`anyhow`), Python and Roc. It adds no
language feature, so the standing rule does not apply. A std helper (b) waits
for a second use.

## 7. Open items I could not verify

- Whether Koka's `throw` or `exn` handler carries a location to the
  top-level report. I read only the `std/core/debug` page.
- How Koka turns `kk-file-line` into the default of an implicit parameter
  (the book's section did not fetch).
- Whether current Roc compilers print a location with `dbg` (the langref does
  not), and what a `crash` prints.
- Python's frame-by-frame traceback growth, .NET's unwinding-time trace and
  async stack traces, Go's `runtime.Callers` cost, `tracing-error`: stated
  from background knowledge, with the doc link as the place to check.
- Whether Kotlin's SMAP or JVM debug attributes can attribute generated
  lines to Salvo source, and whether Rust debug info can.
- Whether any `platform fn` may declare `[Throw<M>]` (affects the host ABI
  note in 5.3).
- No timings were measured: every cost statement is structural (what runs on
  which path), not a benchmark.

## Sources

- ⚠️ External link — [Zig langref: Error Return Traces](https://ziglang.org/documentation/master/) — accessed 2026-12-17
- ⚠️ External link — [Roc langref: Error handling](https://roc-lang.org/docs/stable/langref/errors/) — accessed 2026-12-17
- ⚠️ External link — [Roc langref: Statements (dbg, expect, crash)](https://roc-lang.org/docs/stable/langref/statements/) — accessed 2026-12-17
- ⚠️ External link — [Koka std/core/debug](https://koka-lang.github.io/koka/doc/std_core_debug.html) — accessed 2026-12-17
- ⚠️ External link — [The Koka book](https://koka-lang.github.io/koka/doc/book.html) (search snippet only) — accessed 2026-12-17
- ⚠️ External link — [Koka: Programming with row-polymorphic effect types (MSR-TR-2013-79)](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/koka-effects-2013.pdf) (abstract only) — accessed 2026-12-17
- ⚠️ External link — [GHC User's Guide: HasCallStack](https://downloads.haskell.org/ghc/9.12.1-alpha3/docs/users_guide/exts/callstack.html) — accessed 2026-12-17
- ⚠️ External link — [GHC.Stack.Types](https://google.github.io/mlir-hs/base-4.14.1.0/GHC-Stack-Types.html) (search snippet) — accessed 2026-12-17
- ⚠️ External link — [anyhow docs](https://docs.rs/anyhow/latest/anyhow/) — accessed 2026-12-17
- ⚠️ External link — [Rust Reference: the track_caller attribute](https://doc.rust-lang.org/reference/attributes/codegen.html) — accessed 2026-12-17
- ⚠️ External link — [OCaml Printexc](https://ocaml.org/manual/5.3/api/Printexc.html) — accessed 2026-12-17
- ⚠️ External link — [Go 1.13 errors blog](https://go.dev/blog/go1.13-errors) — accessed 2026-12-17
- ⚠️ External link — [Python BaseException docs](https://docs.python.org/3/library/exceptions.html) — accessed 2026-12-17
- ⚠️ External link — [Java Throwable (SE 21)](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Throwable.html) — accessed 2026-12-17
- ⚠️ External link — [Erlang: Errors and error handling](https://www.erlang.org/doc/system/errors.html) (search snippet) — accessed 2026-12-17
- ⚠️ External link — [Elixir 1.7 Exception docs](https://elixir.hexdocs.pm/1.7.2/Exception.html) (search snippet) — accessed 2026-12-17
- ⚠️ External link — [cppreference: std::source_location::current](https://en.cppreference.com/cpp/utility/source_location/current) (search snippet) — accessed 2026-12-17
- ⚠️ External link — [Swift forums: #file and #line as default arguments](https://forums.swift.org/t/position-of-operator-usage-via-file-and-line/35397) (search snippet) — accessed 2026-12-17
- ⚠️ External link — not fetched, cited as places to check: [MDN Error.cause](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Error/cause), [.NET Exception.StackTrace](https://learn.microsoft.com/en-us/dotnet/api/system.exception.stacktrace), [Go runtime/debug](https://pkg.go.dev/runtime/debug), [tracing](https://docs.rs/tracing/latest/tracing/)
- Repository: AGENTS.md; docs/language/Throwing.md, Testing.md, Implicit-Parameters.md; LANGUAGE_SPEC.md ([throw-row], [throw-try], [throw-not-main], [assert-trap]); BACKEND_SPEC.kotlin.md ([kt-throw-signal]); `crates/salvo-backend-rust/src/ir_emit/body.rs` (`propagate`, call lowering); `crates/salvo-backend-kotlin/src/ir_emit/mod.rs` and `runtime/throwsignal.kt`; `crates/salvo-core/src/ir/nodes.rs`; lib/std/test.sv; lib/std/core/actor.sv; demo/json.sv, demo/json.test.sv (read only) — accessed 2026-12-17

## Review record

Reviewer: the `gpu-research` sub-agent (no `gpu-reviewer` agent was
available), read-only, instructed not to edit. Two rounds; a third was not
needed.

**Round 1** checked claims about Salvo against the docs, specs and emitters,
claims about other languages, and whether each question could be answered
from its own example. Findings and what was done:

- Kotlin throw-lowering line citation was imprecise: now cites the `Throw`
  arm and `signal_of` separately.
- The `demo/json.sv` snippet range was off by one and unlabelled as
  abridged: fixed.
- The "seven `UnexpectedEnd` sites" argument did not match the failing test,
  which throws `InvalidValue`: reworded in 2.2 and 5.3.
- The mock-ups left out the `call json:105:15` hop that the design itself
  would record: added everywhere, with parameter types to tell the two
  `parse_json` functions apart.
- Q3(c) wrongly said no Kotlin change; Q3(b)'s mock-up was inconsistent; a
  Kotlin catch-and-rethrow wrapper that already exists (`mod.rs` ≈ 2552) was
  not mentioned: all fixed.
- Unverified statements presented as fact were hedged or cited: the
  `expected.txt` remark, run-to-completion activations ([actor-kind]), Zig's
  clearing behaviour (the document now says "accumulate" is a design choice,
  not a statement about Zig), the Erlang stack-to-supervisor claim, `#line`
  (Swift literal versus C directive), Koka "same guarantee".
- Zig's cost row in section 4 overstated "nothing on the success path": now
  states the one write and the hidden parameter.
- Q2 bundled four decisions: narrowed to clearing only. Q5(c) smuggled a
  second language decision: moved into a parenthetical. Q6 (actor faults)
  and Q8 (docs) lacked a use case or were off topic: Q6 is now a scoping
  question, Q8 states that it adds no language feature. Q7's run-time flag
  conflicted with [assert-trap] A-4: removed as an option and explained.
- Style: announced counts and "the finding that shapes the answer" removed.

**Round 2** confirmed those fixes against the source and checked the
`json:line:col` positions (145:9, 105:15, 105:9, 109:22, `parse_json`
declarations at 99:11 and 138:4, `json.test:3:15`, `std.test:148:9` all
match). New findings and what was done:

- Summary said "Both backends" have one propagation hook while saying Kotlin
  has none: fixed to Rust.
- The section 6 preamble called Q7 independent although it depends on Q1 and
  Q3: regrouped. The "identical text" requirement was reworded to apply to
  Q1(a) and Q1(b) only.
- Q3 and Q7 recommendations leaned on a future measurement: each now states a
  recommendation that stands on its own, with the measurement as a way for
  you to veto on size.
- Q3(c) wording, the Q3(b) mock-up missing the test frame, unhedged `#line`
  and JVM exception-table remarks, an uncited harness remark, and the
  superlative "closest language" for Koka: fixed.

Left as is: line numbers cited with "≈" are approximate by design.
