# Throwing

## Overview

Most languages report a failure in one of two ways. An **exception** (Java,
Kotlin, Python) leaves the function at once and unwinds to whoever catches
it, so the code in between stays clean, but usually nothing in a signature
says it can happen (Java's checked exceptions are the rare case that does).
A **result value**
(Rust's `Result`, Salvo's [`Result<T, E>`](../../lib/std/core/result.sv#type-result),
a union of `Ok T` and `Err E`) is returned like any other value,
so the signature says it all, but every caller has to unwrap or forward it.

Salvo's `throw` takes the control flow of an exception and the honesty of a
result. It is an effect ([Effects and handlers](Effects-and-Handlers.md)), so
a function that may throw says so in its effect list, and keeps its own
return type:

```salvo
import std/throw/

fn parse(line: Str) [Throw<Str>] -> Int {
    if size(line) == 0 {
        throw("empty line")        // does not return
    }
    return size(line)
}
```

`parse` returns `Int`, not a `Result`: no `Result` plumbing, no
unwrapping at each call. A function that calls `parse` either declares
`[Throw<Str>]` too, passing the throw on, or *delimits* it with `try`, which
turns the throw back into a value:

```salvo
let outcome = try {
    let n = parse(line)
    n * 2
}
// outcome: Result<Int, Str>

when outcome {
    is Ok doubled {
        println("length doubled: ${doubled}")
    }
    is Err why {
        println("could not parse: ${why}")
    }
}
```

The outcome is a [`Result`](../../lib/std/core/result.sv#type-result), so
it is matched, returned and passed like any other: `is`, `when`, `?:` and
exhaustiveness work on it as they do on a `Result<Int, Str>` a function
returned.

## The `Throw` effect

An effect handler normally *resumes*: the operation runs and control comes
back to the caller. `throw` is the other option: it does not come back. It
is declared in the standard library as an ordinary effect, in a module of its
own ([`std/throw`](../../lib/std/throw.sv)) that you import:

```salvo
effect Throw<...M> {
    fn throw(message: ...M) -> Never => !message
}
```

`import std/throw/` brings [`Throw`](../../lib/std/throw.sv#effect-throw),
so a program that never throws links none of it. A test annex is the exception: the harness, not the
author, puts `[Throw<Failure>]` on a test body, so a test file behaves as if
it had written the import (see [Testing](Testing.md)). A test body may throw any error, not only a `Failure`: any
thrown value fails the test, with the value's text as its message.

`throw` returns `Never`, the bottom type, so the code after it never runs,
which is what keeps the frames in between silent. The message is moved into
the outcome.

`Throw` has **no handlers**: `handler X for Throw<Str>` is an error. What
provides the effect is an enclosing `try`, or a caller that declares
`[Throw<M>]` in turn. A throw's message type must fit where it lands: a
`Str` throw inside a function declaring `[Throw<Int>]` is an error naming
both.

## Throwing several types

`M` is a *row*, like the error side of a
[`Result`](../../lib/std/core/result.sv#type-result): one type, or a free
union of named types ([Unions](Unions.md)) that a function may throw any of:

```salvo
struct ParseError { at: Int }
struct HttpError { code: Int }

fn parse(line: Str) [Throw<ParseError>] -> Int { … }
fn fetch(url: Str) [Throw<HttpError>] -> Str { … }

fn load(url: Str) [Throw<ParseError | HttpError>] -> Int {
    return parse(fetch(url))
}
```

- **A row covers the throws of its members.** A call to a function that
  declares `[Throw<A>]` is covered by a caller declaring `[Throw<B>]` when
  every member of `A` is a member of `B`: `load` may call `parse` and
  `fetch`, and a caller declaring `[Throw<ParseError | HttpError | Timeout>]`
  may call `load`. A member the caller's row does not list is an error that
  names it. One type that is no member type (a `Str`, a named union) is
  covered by the same type, or by a union that has it as an arm.
- **One `Throw` per effect list.** `[Throw<ParseError>, Throw<HttpError>]` is
  an error naming the merged form, `[Throw<ParseError | HttpError>]`.
- **The members are named types.** `Throw<Str | Int>` is an error: `Str` and
  `Int` cannot be told apart as members of a free union, so the error asks
  for a named union (`type Failure = Str | Int`, then `Throw<Failure>`).
  `Throw<>` is an error too: a function that throws nothing declares no
  `Throw`.
- **A throw passed on is rebuilt into the caller's row**, as a value returned
  into a wider `Result` is: the message keeps its member, whatever the order
  the rows list their members in.
- **From a `Result` to a throw**: `r ?: throw(_)` throws the removed `Err`
  arm's payload, a free union's members included, into the row where it
  lands.

  ```salvo
  fn total(r: Result<Int, ParseError | HttpError>) [Throw<ParseError | HttpError>] -> Int {
      return r ?: throw(_)
  }
  ```

## Delimiting with `try`

`try { … }` is a **compiler intrinsic** rather than an effect: there is no
`Try` handler to register, just as there is nothing to register for loops or
`if`. It is an expression of type `Result<T, M>`, where `T` is the body's
value type and `M` the message type: the body's value is the `Ok` arm and a
throw that lands in it the `Err` arm. So a `try` turns a throw back into the
value a caller can return, and `?: throw(_)` turns it into a throw again:

```salvo
fn load_or_err(url: Str) [] -> Result<Int, ParseError | HttpError> {
    return try { load(url) }
}

fn load_again(url: Str) [Throw<ParseError | HttpError>] -> Int {
    return load_or_err(url) ?: throw(_)
}
```

## Rules and caveats

- **`M` is the set of the message types the body can throw with.** A body
  that throws with a `ParseError` in one place and an `HttpError` in another
  yields `Result<T, ParseError | HttpError>`, a free union of the two; a call
  that throws a row contributes each of its members. With one message type
  it stays bare. Two types that form no free union (a `Str` from one call and
  an `Int` from another) are an error asking for a named union, as
  `Throw<Str | Int>` is.
- **A `when` reads the members beside `Ok`.** On a
  `Result<Int, ParseError | HttpError>`, `is ParseError` and `is HttpError`
  are heads of their own, as on any `Result` whose row is a free union.
- **A throw lands in the innermost `try`.** There are no labelled throws; a
  nested delimiter takes its own body's throws and lets an outer one pass
  through.
- **A `return` inside a `try` returns from the enclosing function**: the
  delimiter catches throws, not returns.
- **A throw is a path out of the body.** What follows the `try` is reached
  from the end of its body and from every place that throws, so a guard
  that throws narrows the rest of the body, not what follows the `try`:
  ```salvo
  let r = try {
      if v is None {          // `v` is an `Int?`
          throw("absent")
      }
      v + 1                   // `v` is an `Int` here
  }
  // `v` is what it was before the `try` here: the throw skipped the guard
  ```
  A call throws after its arguments run, so a write in an argument is on
  the throw's path.
- **A `try` whose body cannot throw is an error.** Nothing can produce the
  `Err` arm, so the `try` is dead scaffolding; the diagnostic says to drop
  it.
- **`main` cannot declare `[Throw<M>]`**: there is no caller to receive the
  throw, so the delimiter has to be inside.
- **A `try` catches every throw that lands in it**, and its `Err` arm holds
  nothing but the message and the hidden trace ([Where a failure came from](#where-a-failure-came-from)): a body that already returns a `Result` gives
  `Result<Result<Int, Str>, M>`, whose `Ok` arm is the body's `Result`
  (bind it at that type to read it: `let inner: Result<Int, Str> = outcome`).
  The authority to throw is `[Throw<M>]` availability alone; an `Err` made by
  hand is an ordinary value.

## Linear values and throws

**Nothing linear may be live across a call that may throw.** The code after
the call does not run on the throw path, so the obligation would be owed on a
path with no code left to discharge it (see [Linear types](Linear-Types.md)).
Release the value before the call, or move it onward so the obligation
travels with it.

Salvo once had a third option, `defer`: a block spliced in at every exit,
including the throw path. It was removed because linearity is what *checks*
the obligation, so a construct that discharged it out of sight was a partial
solution to a problem already solved.

## Where a failure came from

**A failure carries the path it travelled.** A `throw` records where it was
thrown, every call that passed it on records its call site, the `try`
that caught it records itself, and a function that returns a failing `Result`
records where it returned it. The path is kept with the failure, so it is
still there when the caught `Result` is stored, returned or thrown again, and
a program can read it and a test report prints it. Recording runs only when a
failure travels: a call that returns normally pays nothing.

```text
// config.sv
 1  import std/throw/
 2
 3  fn read_port(text: Str) [Throw<Str>] -> Int {
 4      let n = parse_int(text)
 5      if n is Some port { return port }
 6      throw("not a number: ${text}")
 7  }
 8
 9  fn load(text: Str) [Throw<Str>] -> Int {
10      return read_port(text)
11  }

// config.test.sv
 1  test "loads a port" {
 2      let port = load("80x")
 3      expect_eq(port, 80)
 4  }
```

`salvo test` reports the failure with the path under the message
([Testing](Testing.md#what-a-failure-reports)):

```text
test config :: loads a port ... FAILED
    not a number: 80x
    thrown    config:6:5        in config/read_port
    called    config:10:12      in config/load
    called    config/test:2:16  in test "loads a port"
```

The elements are listed innermost first, in the order the failure travelled:
the `throw` at line 6, the call of `read_port` at line 10, and the call of
`load` in the test that made it. The text comes from the compiler and is the
same on the Rust and the Kotlin backend. A program reads the same trace with
[`ErrorTrace.from`](#reading-a-trace).

### The elements

A trace is a list of **elements**, each an `ErrorTraceElement` with three fields:

- `kind`, an `ErrorTraceElementKind`: `Thrown`, `Called`, `Caught`,
  `Rethrown` or `Returned`, printed `thrown`, `called`, `caught`, `rethrown`
  and `returned`.
- `at`, the place in source, `module:line:col`. The module is spelled as in an
  import, with `/` between its segments (`std/core/list:153:12`), and the
  test annex of `config` is `config/test`.
- `function`, the full name of the function that contains the place
  (`config/read_port`, `json/ParsingJson.parse`). A lambda is
  `<function>.<lambda>`, and a test body is `test "name"`.

| Kind | Added by |
|---|---|
| `Thrown` | a `throw` that starts a trace |
| `Called` | a call of a throwing function or fn value that passes the failure on, at the call |
| `Caught` | the `try` that catches the failure |
| `Rethrown` | `r ?: throw(_)`, which continues the trace of `r` |
| `Returned` | a `return`, or the final expression of a lambda, that hands a failing `Result` to the caller |

A call that does not throw adds nothing, and neither does a function that
only declares `[Throw<M>]`: an element is made where a failure moves.

**A returned `Result`.** A function or lambda whose return type is std's
`Result` adds a `Returned` element when it returns an `Err`: at the `return`
keyword, or at the start of a lambda's final expression. An `Err` written by
hand starts its trace there, so `ErrorTrace.from` answers a trace for it from
that point on.

```text
fn parse(text: Str) -> Result<Int, Str> {
    if size(text) == 0 {
        return Err "empty"            // returned  parser:3:9  in parser/parse
    }
    return Ok size(text)
}

fn load(text: Str) -> Result<Int, Str> {
    return parse(text)                // returned  parser:9:5  in parser/load
}
```

An `Ok` adds nothing. Only a `return` records: storing a `Result` in a field or
a list, passing it as an argument and reading it from a variable add nothing,
and neither does a function whose return type is a type variable
(`fn id<T>(x: T) -> T`), the free union `Ok T | Err E` or an optional
`Result<T, E>?`.

### What starts, continues and chains a trace

**What is written decides.** A `throw` starts a new trace unless it is told to
continue or chain one.

- `throw(m)` starts a trace. That includes `is Err e { throw(e) }`: the
  payload `e` is a plain value, and the `throw` does not look for where it came
  from.
- `r ?: throw(_)` **continues** the trace of `r`: the new trace is `r`'s with
  a `Rethrown` element added. When `r` has no trace (a `Result` written by hand,
  `Err "x"`), there is nothing to continue and the `throw` starts one: the
  trace then starts with one `Thrown` element at that line.
- A message that is more than `_` starts a trace, even when it mentions `_`:
  `r ?: throw("while loading: ${_}")` and `r ?: throw(wrap(_))` are new throws.
  To keep the old path under a new message, name `r` with `cause`.
- `throw(m, cause = r)` starts a trace whose **cause** is the trace of `r`.

```text
// config.sv, continued
13  fn load_checked(text: Str) [Throw<Str>] -> Int {
14      let result = try { read_port(text) }
15      when result {
16          is Ok port { return port }
17          is Err why { throw("bad config: ${why}", cause = result) }
18      }
19  }
```

A test whose second line is `let port = load_checked("80x")` reports both paths, the new
failure first and its cause under `caused by:`:

```text
thrown    config:17:22      in config/load_checked
called    config/test:2:16  in test "loads a port"
caused by:
thrown    config:6:5    in config/read_port
called    config:14:24  in config/load_checked
caught    config:14:18  in config/load_checked
```

`cause` is a named argument of `throw` and nothing else: `throw(m, r)` and a
`cause` anywhere but a `throw` are errors. It takes any `Result`, whatever its
value type and error row, and reads it without consuming it, so the same
`Result` may be the cause of several throws and stays usable where it was. A
value that is not a `Result` (`cause = "text"`) is an error. A cause that is
an `Ok`, or an `Err` with no trace, adds no cause to the new trace. A `Result`
whose payload is linear cannot be a cause while that payload is live across the `throw`, as
no linear value can ([Linear values and throws](#linear-values-and-throws)).

The compiler cannot see where `pretty_err(str, err)` came from, so a plain
`throw` after catching a failure starts a trace of its own with one element;
`cause = result` is how the earlier path is kept. When the throw is inside the
`Err` arm that matched `result`, `cause = result` still reads the trace
`result` carried: matching on `Err` binds the payload and leaves the trace
alone.

### Reading a trace

```salvo
fn ErrorTrace.from<T, ...E>(r: Result<T, ...E>) -> ErrorTrace?
```

`ErrorTrace.from(r)` answers an `ErrorTrace?` for any `Result`: the
trace its `Err` carries, or `None` for an `Ok` and for an `Err` built by hand.
It does not consume `r`.

```salvo
let made = try { load("80x") }
let by_hand: Result<Int, Str> = Err "x"
ErrorTrace.from(made)       // Some(trace)
ErrorTrace.from(by_hand)    // None
```

An `ErrorTrace` has these fields and one method:

- `elements: List<ErrorTraceElement>`: the elements, innermost first.
- `omitted: Int`: how many elements were not kept (see below).
- `cause: ErrorTrace?`: the trace this one was chained to by `cause =`.
- `causes_omitted: Int`: how many older causes of the chain were not kept.
- `to_str()`: the report text, one line per element.

`t.elements[0].kind` and `t.elements.size()` read like any list. A test may
assert on the elements it expects.

**The report format.** `to_str` writes one line per element: the kind, the
place, and `in` with the function, in three columns. The kind column is nine
characters wide, and the place column is as wide as the trace's longest place
plus two. A cause follows after a `caused by:` line, flush left like the
elements, and its lines are in the same layout. Long traces are cut as
described below, and the cut shows as a line of three dots between the elements
kept (`... 1203 elements ...`, or `... 1 element ...` for one). When the chain of
causes was cut too, the last line is `... 2 causes ...` (`... 1 cause ...` for
one). The text is ASCII only and has no trailing newline.

```salvo
import std/throw/

fn down(n: Int) [Throw<Str>] -> Int {
    if n > 0 {
        return down(n - 1)
    }
    throw("bottom")
}

fn start() [Throw<Str>] -> Int {
    return down(10000)
}
```

A test that calls it on its second line reports the trace below:

```salvo
test "goes deep" {
    let n = start()
    expect_eq(n, 0)
}
```

The repeated `call` lines are shortened here: the report prints 16 elements
before the cut line and 47 after it.

```text
thrown    deep:7:5        in deep/down
called    deep:5:16       in deep/down
called    deep:5:16       in deep/down
... 9940 elements ...
called    deep:5:16       in deep/down
called    deep:11:12      in deep/start
called    deep/test:2:13  in test "goes deep"
```

**Caps.** A trace of up to 64 elements is kept whole. A longer one keeps the
innermost 16 and the outermost 47, with `omitted` counting the rest (in the recursion above, 10 000 calls
deep, the 10 003 elements recorded become the 63 kept and `omitted` is 9 940).
Keeping the outermost elements shows who started the work, and the innermost
where it failed. A chain of causes keeps the 16 newest, and `causes_omitted`
counts those dropped, so a loop that chains each failure to the previous one
stays bounded. Both caps bound what is stored, and so what is printed.

### Where the trace is kept

- **In flight**, the trace travels with the failure from the `throw` to the
  `try`. A call that returns normally records nothing.
- **After the `try`**, it stays in the `Err` of the `Result` the `try`
  made, as a hidden field of std's [`Result`](../../lib/std/core/result.sv#type-result).
  The field is not part of the value:
  - Equality, hashing and ordering ignore it: an `Err "x"` with a trace equals
    a hand-built `Err "x"`, hashes like it and sorts with it. `when` and `is`
    do not see it either.
  - `copy` shares it (a trace is never changed once built), so copying a
    `Result` stays cheap, and two copies that are thrown again start separate
    traces from the same cause.
  - A `Result<Int, A>` widened to `Result<Int, A | B>` keeps it, as does a std
    function that forwards an `Err` it received.
  - `is Err e` binds the payload only: `e` is the message, and the trace stays
    in the `Result`. Interpolating a `Result` (`"${r}"`) prints `Err(x)`, never the trace.
  - A `Result` made by hand has none, and so does the free union `Ok T | Err E`
    ([Unions](Unions.md)), a type of its own: converting a `Result` into that
    union drops the trace, and converting back gives a hand-built `Err`.
- **An actor message** keeps it when the actor is on the same machine, and
  drops it when the message goes to an actor on another node, where the
  `Result` is encoded as its payload. A trace read from a `Result` that arrived
  over the network is `None`.

A trace holds only text of source places and function names, never values, so
it never keeps a linear value alive and does not change what may be live
across a throw.

### Traps have no trace

A trap (`assert!`, `unreachable!`, an index out of range) ends the program
with `salvo: <what> at module:line:col` and carries no trace: it is not a
`throw`, and nothing catches it but the test harness
([Assertions](Testing.md#assertions)). The place is spelled with `/` like an element's.

## Adding context to a failure

A trace says **where** a failure travelled. It does not say **what the
program was doing**, and a message that names the file, the row or the
request is often worth more than a location. Adding that is ordinary Salvo,
with no feature behind it: catch the failure where the context is known, and
throw something that holds both.

```salvo
struct ConfigError {
    path: Str
    why: Str
}

fn load_config(path: Str) [Throw<ConfigError>] -> Config => !path {
    let result = try { read_config(path) }
    when result {
        is Ok config { return config }
        is Err why { throw(ConfigError { path, why }) }
    }
}
```

The callers of `load_config` get a `ConfigError` they can match on, with the
original message as a field, and the same pattern works at each layer that
knows something its caller does not. Two things combine well:

- Give the error a `to_str` that reads as a sentence
  (`config.sv: not a number: 80x`), and the test report prints it as the
  failure message.
- Add `cause = result` to the `throw`, and the report shows where the inner
  failure travelled below the new one.

```salvo
is Err why { throw(ConfigError { path, why }, cause = result) }
```

Use the pattern for meaning and the trace for location; neither replaces the other.

## How the backends implement it

Both backends implement throwing without colouring any function the author
did not annotate: a function that declares `[Throw<M>]` returns its outcome, and
a throw is a plain return. Rust returns a `ControlFlow` whose `Break` holds the message
and its trace, and each call of such a function passes the failure on with
`?`-style propagation. Kotlin returns a `salvo.Try<T, M>`, which holds the value or a
marker with the message and its trace, and each call site returns the failure on to the
innermost `try` or out of the function. Both add the call's element to the trace on the
failure path only. A function value of a throwing type returns the same outcome, and a
throw inside a lambda leaves that lambda.

## Every error, not the first

`throw` stops at the first failure, and so does a `Result<T, E>`.
When the user should see every problem at once (each bad flag, each invalid
row), [`std/core/result`](../../lib/std/core/result.sv) has an accumulating
outcome, `Result<T, NonEmpty List<E>>`, and combinators that keep collecting
after a failure:

```salvo
fn port(s: Str) [] -> Result<Int, NonEmpty List<Str>> => s {
    let n = parse_int(s)
    if n is Some i {
        return Ok(i)
    }
    return Err(List("not a port: ${s}"))
}

map2(port("x"), name(""), (p: Int, n: Str) -> "${n}:${p}")
// Err ["not a port: x", "empty name"]
```

`Err(List(e))` is the failure with one
error, [`both(a, b)`](../../lib/std/core/result.sv#fn-both) pairs two values,
and [`map2(a, b, f)`](../../lib/std/core/result.sv#fn-map2) combines them;
when both sides failed, the result holds `a`'s errors and then `b`'s.
[Command-line tools](Command-Line.md#errors) use this outcome to report every
bad argument at once.
