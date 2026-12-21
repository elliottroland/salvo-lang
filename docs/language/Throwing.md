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
  nothing but the message: a body that already returns a `Result` gives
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

### What starts, continues and chains a trace

**What is written decides.** A `throw` starts a new trace unless it is told to
continue or chain one.

- `throw(m)` starts a trace. That includes `is Err e { throw(e) }`: the
  payload `e` is a plain value, and the `throw` does not look for where it came
  from.
- `r ?: throw(_)` **continues** the trace of `r`: the new trace is `r`'s with
  a `Rethrow` element added. When `r` has no trace (a `Result` written by hand,
  `Err "x"`), there is nothing to continue and the `throw` starts one.
- A message that is more than `_` starts a trace, even when it mentions `_`:
  `r ?: throw("while loading: ${_}")` and `r ?: throw(wrap(_))` are new throws.
  To keep the old path under a new message, name `r` with `cause`.
- `throw(m, cause = r)` starts a trace whose **cause** is the trace of `r`.

`cause` is a named argument of `throw` and nothing else: `throw(m, r)` and a
`cause` anywhere but a `throw` are errors. It takes any `Result`, whatever its
value type and error row, and reads it without consuming it, so the same
`Result` may be the cause of several throws and stays usable where it was. A
value that is not a `Result` (`cause = "text"`) is an error. A `Result`
whose payload is linear cannot be a cause while that payload is live across the `throw`, as
no linear value can ([Linear values and throws](#linear-values-and-throws)).

The compiler cannot see where `pretty_err(str, err)` came from, so a plain
`throw` after catching a failure starts a trace of its own with one element;
`cause = result` is how the earlier path is kept. When the throw is inside the
`Err` arm that matched `result`, `cause = result` still reads the trace
`result` carried: matching on `Err` binds the payload and leaves the trace
alone.

## How the backends implement it

Both backends implement throwing without colouring any function the author
did not annotate: a function that declares `[Throw<M>]` returns its outcome, and
a throw is a plain return. Rust returns `ControlFlow<M, T>`, and each call of such
a function passes the message on with `?`-style propagation. Kotlin returns a
`salvo.Try<T, M>`, which holds the value or the message, and each call site returns
the message on to the innermost `try` or out of the function. A function value of a throwing type
returns the same outcome, and a throw inside a lambda leaves that lambda.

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
