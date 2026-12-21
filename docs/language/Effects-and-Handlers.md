# Effects and handlers

## Overview

Almost everything a program does besides transforming data, such as
printing, reading a file, asking the time or drawing a random number, goes
through an **effect**. An effect is a named set of operations, like an
interface. A **handler** implements it. A function that needs an effect
declares it in square brackets in its signature, and whoever calls the
function supplies a handler by registering it with `use`:

```salvo
// An effect which can generate values of type T.
effect Random<T> {
    fn next_random() -> T
}

// A handler which returns successive values in an array, and loops back when done.
handler CyclicRandom<T>(values: Array<T>) for Random<T> {
    state {
        i = 0
    }

    // Every member of the effect must be defined. In this case just `next_random`.
    fn next_random() -> T {
        i = (i + 1) % values.size()
        return values[i]
    }
}

// Declares what it needs: a Random<Int> and a Console.
fn age_prediction(person: Surname Person) [Random<Int>, Console] -> None => person {
    // next_random() is accessible because of the Random<Int> effect
    let years: Int = next_random()

    // println() is accessible because of the Console effect
    println("In ${years} years, ${full_name(person)} will be ${person.age + years}")
}

fn main() [use] -> None {
    // Register handlers for the rest of this function.
    use StdConsole()
    use CyclicRandom(array_of(1,2,3,4))

    // Here we can call next_random(), and functions that declare Random<Int>.
    let num = next_random()
}
```

If you know **algebraic effects** from Koka, OCaml 5 or Unison, this is the
same shape: operations declared apart from their implementation, a handler
installed around the code that performs them, and the effects a function
performs written in its type. Salvo's version is simpler for now. A handler's
member runs and returns to its caller, like a method on an object; no
handler captures or resumes a continuation. The one operation that does not
return is `throw`, which is built on the same declarations
([Throwing](Throwing.md)).

If you know **dependency injection**, an effect is the interface, a handler
is the implementation, and `use` is the binding. The difference is that the
wiring is checked: a function's effect list says exactly which capabilities
it may use, a call compiles only where each of them is bound, and a test
swaps in a handler of its own without a container or a mock framework.

The rest of this page covers, in order: declaring effects and writing
handlers; registering them with `use`; calling their members; handlers that
need other effects, including interception; groups of effects; handing a
bound handler to other code as a value (`eff[E]`); and sharing a handler
between threads. Actors, handlers that run on their own with a mailbox, are
covered in [Concurrency](Concurrency.md).

## Declaring an effect

An effect lists its members, each a function signature without a body. For
example, printing to the console is managed by an effect (std's
[`Console`](../../lib/std/core/console.sv#effect-console) has more members):

```salvo
effect Console {
    fn println(message: Str) -> None => message
}
```

A member with no return type returns `None`, as a function does, so
`fn println(message: Str) => message` declares the same member. Its
deduction clause is still required: with no body there is nothing to infer
it from (see [Deductions and ownership](Deductions-and-Ownership.md)).

An effect may take type parameters, as a function does. A member that
keys a set or a map by one needs the parameter to be
`!canbe Mut`, as a generic function's would (see
[What a type parameter may not stand for](Generics-and-Aliases.md#what-a-type-parameter-may-not-stand-for-canbe-mut)),
and so does a handler's:

```salvo
effect Registry<T !canbe Mut> {
    fn all() -> Set<T>
}
```

The effect is then never given a `Mut` type: `[Registry<Mut Player>]` and
`use` of a handler of it at `Mut Player` are errors.

## Writing a handler

A handler names the effect it implements in its `for` clause and defines
every member. It may take constructor parameters, and it may keep **state**,
declared in a `state { … }` block:

- In `CyclicRandom` above, `values` is a constructor parameter and `i` is a
  state field, initialised at construction.
- A field may write its type (`i: Int = 0`) or let it be inferred from the
  initialiser (`i = 0`), the same choice a `let` binding has.
- An initialiser may read the constructor parameters, and nothing else;
  anything a handler must *do* as it starts goes in an
  [`init` block](#starting-up-init-and-selfface).
- The state is named by the handler (`CyclicRandom`). A handler that shares
  its name with a type names its state itself: `state Tally { … }`.
- The constructor parameters, the state fields and every member's parameters
  and locals are one set of names: a member reads all of them bare, so none
  may repeat another.

## Registering a handler with `use`

`use` registers a handler in the current context, for the rest of the
enclosing block. It works much like `with` in Koka and `use` in Gleam:

```salvo
fn main() [use] -> None {
    // Register the CyclicRandom as the implementation of Random<Int> for the rest of this function.
    // A later `use` for the same effect shadows this one from that point on.
    use CyclicRandom(array_of(1,2,3,4))

    // Here we can call the function next_random()
    let num = next_random()
}
```

The effects a function depends on are declared in the square brackets before
its arrow. `use` is itself a capability: `main` (the entry point of any
Salvo program) declares the special `use` effect, which is what allows it to
use the `use` keyword. A function that does not declare it cannot register
handlers. If the square brackets are not present in a function declaration,
the list is empty and the function is "pure".

`main` declares only what the host gives it, `use` and `spawn` (for
[actors](Concurrency.md)). Nothing calls `main`, so nothing could hand it a
handler: `fn main() [Console]` is an error that says to declare `[use]` and
register a handler of `Console` inside.

**Shadowing.** A `use` for an effect instance already in scope is not an
error. It takes over for the rest of the block, and the handler it shadowed
answers again when that block ends. Shadowing needs no relationship between
the two (registering a second, unrelated `Greeter` simply replaces the
first), and the innermost registration always wins, exactly as a shadowing
local variable does. [Interception](#handlers-with-dependencies-and-interception)
builds on this.

**Generic handlers.** A generic handler can be registered at a type by
writing it on the `use`:

```salvo
handler Plain<T> for Show<T> { ... }

use Plain<Int>()        // registers `Show<Int>`
```

For a handler with a constructor argument the type is usually implied by it
(`use Prefixed("p")`), and writing it as well is fine as long as the two
agree: a disagreement is an error rather than one quietly winning. A handler
with *no* argument has nothing to imply it, so there the written form is the
only way.

A handler's type arguments never reach the caller's places: `use
Keep<Str in xs>()`, or `use Seeded(get(xs, 0) ?: "")` inferring a
projection, is an error that points at `copy(…)`. The handler's state lives
for the whole `use`, so it would keep a view of `xs` while the code beside
it changes `xs`. Inside a generic function, `use Keep<T>()` is fine even
where the caller binds `T` to a projection, since the `use` ends before the
call returns ([Projections and generics](Projections.md#projections-and-generics)).

## Effects are capabilities, not values

An effect names a *capability*, not a type of values. It can appear in a
function's effect list and in a handler's `for` clause, and nowhere else: a
struct field, parameter, return type or `let` annotation of effect type is a
compile-time error. Handlers are not values either: you reach a handler by
calling the effect's members, not by holding the handler.

```salvo
let c: Console = StdConsole()   // error: `Console` is an effect, not a data type
let h = StdConsole()            // error: `StdConsole` is a handler, not a value
use StdConsole()                // this is how you register it
println("...")                  // and this is how you use it
```

What a program *can* hold is a **handle** to a handler that `use` has bound,
typed `eff[E]`; see [Handing a handler on](#handing-a-handler-on-effe).

## Calling effect members

A member is called like a function. When calling a function, all its effects
either need to be `use`d or be declared in the calling function's effect
dependencies.

Two instances of one generic effect can be in the dependencies, so long as
they have different type arguments. The expected type, or a type argument on
the call, picks between them:

```salvo
fn random_numbers() [Random<Int>, Random<Double>] -> None {
    // Ambiguous: will result in compile-time error
    let number = next_random()

    // Will use Random<Int> handler
    let int: Int = next_random()

    // Will use Random<Double> handler
    let double: Double = next_random()

    // The type can also be specified in the function call
    let number = next_random<Int>()
}
```

A member's own type parameters follow a function's rules: a projection binds
one only where a root slot is written on it (see
[Projections and generics](Projections.md#projections-and-generics)). When a
`platform handler` serves the effect, its members are host code and follow
a platform function's rules: the host holds projections as opaque elements
and never resolves one, and a member answering a projection answers it into
a value of a platform type (see
[Platform functions](Projections.md#platform-functions)).

## Two effects, one member name

Different effects may declare the same member name: `close` on a file system
and `close` on a network effect is the natural spelling, not a collision. A
bare call sees the members of every effect that has a handler in scope, and
the argument types choose among them like any overloads. When two of them
take the same arguments, the call picks its effect by naming it, the way
a module path picks a module's overload:

```salvo
fn shut(h: Int) [Fs] -> Str {
    return close(h)          // only Fs is available here: unambiguous
}

fn both(h: Int) [Fs, Net] -> None {
    close(h)                 // ERROR: Fs's and Net's `close(Int)` both fit
    Fs.close(h)              // explicit: the Fs member
    h.(Net.close)()          // dot form, like any member call
}
```

The head before the `.` is capitalized, which is what distinguishes an effect
from a module path (`core/list/size(xs)`). A generic effect's instance is
pinned by the call's type arguments, exactly as without the name:
`Random.next_random<Int>()`.

**Members as function values.** A member is also a value wherever a function
type is expected, by its bare name or with the effect's name: `on_point(show, p)`
passes the `show` of the effect in scope, as a function bound to that
handler, when the position's type picks it over any function named `show`;
`Fmt.show` names it outright. Away from such a position (`let v = show`) a
member is not a value.

**One member name per effect.** An effect is the namespace of its members, so a
member name is declared once in it, whatever its parameters. A second member of
the name is `fn-unique:duplicate-name`, naming the effect:

```salvo
effect Files {
    fn close(s: InStream) -> Result<None, Checked<FsError>> => !s
    fn close(s: OutStream) -> Result<None, Checked<FsError>> => !s   // error: two `close` in `Files`
}
```

std's own [`Streams`](../../lib/std/stream.sv#effect-streams) names the pairs that
differ only by `InStream` against `OutStream`, or by a `Mut Bytes` against a
`Mut Str` buffer, apart (`in_close` and `out_close`, `in_position` and
`out_position`, `read_to_bytes` and `read_to_str`), as are a handler's methods
that implement them. Two members with the same name *and* the same parameter
types are the same error in its older form: no call could tell them apart.
Across effects the name may recur, and the selector composes with the arguments:
`Fs.close(…)` picks the effect, and a bare `close(…)` ranks the members of every
effect in scope by their arguments.

**Not an actor effect's send members.** Each `send fn` of an `actor effect`
is also a struct of its own, its message (`Inventory.Reserve` for `reserve`,
see [Concurrency](Concurrency.md)), named after the member. Two send members
of one actor effect therefore take two names, and names that stay distinct
in CamelCase (`get_all` and `getAll` would both be `GetAll`). Two actor
effects may each have a `send fn` of one name: each has its own messages.

**Members and functions.** A member and an ordinary **function** may also
share a name, and they are one ranked set at a call. std's own filesystem names
its members apart (`in_close` and `out_close` on
[`Streams`](../../lib/std/stream.sv#effect-streams)) and keeps `close` for the
function that closes a `Lines` iterator.

```salvo
fn close(p: Lines) [Fs] -> Result<None, Checked<FsError>> => !p {         // a function
    return in_close(p.s)                                         // ...calling the member
}
```

The argument types decide, ranked exactly as two function overloads are: the
more specific signature wins, so a concrete function beats a generic member.
A member call is an ordinary call in every other way too: its parameters may
have defaults, be named at the call, or end in a variadic tail, as a
function's may. Two rules keep it predictable:

* **Availability first.** A member is a candidate only where its effect has a
  handler in scope. Without one, the name is the function, no effect name needed.
  That is what lets you write a `close` of your own in a program that never
  opens a file.
* **A tie is an error.** If both sides fit and neither is more specific, the
  call must say which it means: `Fs.close(…)` for the member,
  `my/module/close(…)` for the function. Nothing is preferred silently.

## Handlers with dependencies, and interception

A handler may need an effect of its own to do its job. It declares that the
way a function does, with an effect list before the `for` clause, and the
compiler supplies it where the handler is registered. Callers never mention
it:

```salvo
handler ConsoleLogger [Console] for Logger {
    fn log(message: Str) -> None => message {
        println("LOG: ${message}")      // Console reaches the body
    }
}

fn main() [use] -> None {
    use StdConsole
    use ConsoleLogger                   // the Console is not written here
    log("hello")
}
```

Code inside a handler reaches a dependency the way all Salvo code reaches an
effect, by calling its members, so the list says only *what the handler
needs to run*, which is exactly what a function's effect list says. A
dependency may also be given a name, `[log: Logger]`, and then called through
it, `log.log(message)`. The name is how a handler tells two instances of one
generic effect apart:

```salvo
handler Splitting [ints: Store<Int>, flags: Store<Bool>] for Both {
    fn both(n: Int, b: Bool) -> None {
        ints.put(n)
        flags.put(b)
    }
}
```

A dependency's name is read bare in the member bodies, like a constructor
parameter or a state field, so it cannot share a name with either.

The dependency is declared on the *handler*, not on the effect: two
implementations of one effect need different things, and a `Logger` that
writes to a file has no business making every `Logger` mention a console. A
`use` whose dependency has no handler in scope is an error that names it, so
a dependency is always registered before its dependent. That is also why
dependency cycles need no separate check: `A` needing `B` and `B` needing `A`
fails at whichever is registered first.

### Interception

The list may name **the very effect the handler implements**. That is
*interception*: a handler that wraps the one already in scope. Such a
dependency must be named, and the wrapped handler is called through the
name, because a bare `greet(name)` inside the handler is the handler's own
member (see the next section). An unnamed one is an error that shows the
named form.

```salvo
handler Loud [inner: Greeter] for Greeter {
    fn greet(name: Str) -> Str => name {
        return "${inner.greet(name)}!"        // the *wrapped* greeter
    }
}

fn main() [use] -> None {
    use StdConsole
    use Plain                           // greet -> "hello world"
    use Loud                            // greet -> "hello world!"
    println(greet("world"))
}
```

The rule that makes this well-defined is that such a dependency **binds
strictly outward**: it is the instance registered *before* this `use`, never
the handler being registered. So a call inside `Loud.greet` goes one layer
out rather than back to itself, interceptors stack (`use Loud` twice gives
`"hello world!!"`), and the acyclicity argument is untouched: every
dependency still points at an earlier registration. Registering an
interceptor with nothing to intercept is an error that says so.

Interception is what makes a *policy* handler writable in Salvo: a
restricting file system that checks paths and then delegates (std's
[`RestrictedFs`](../../lib/std/fs/restricted.sv#handler-restrictedfs)), a
logging or retrying handler over whatever was there before, a test double
wrapped around a real implementation. It is per instance of a generic effect,
so intercepting `Store<Int>` leaves `Store<Str>` alone.

Interception rests on [shadowing](#registering-a-handler-with-use): the
interceptor shadows the handler it wraps for the rest of the block.

### A handler calls its own members

A bare call inside a handler reaches **the handler's own member** of that
name first. It runs inline, in the current activation, on the same state:

```salvo
handler Counting for Calc {
    state {
        count: Int = 0
    }
    fn double(n: Int) -> Int {
        count = count + 1
        return n + n
    }
    fn quad(n: Int) -> Int {
        return double(double(n))        // this handler's `double`, twice
    }
}
```

A name the handler has no member for resolves as it does anywhere else: the
effects in scope, then functions. A local of the name still comes first. This
is the same rule as a method calling a sibling method in Kotlin or Java (an
implicit `this`). A bare call of an own `send fn` is the same call as
`self.k(…)`: it schedules the member, an enqueue on the actor's mailbox when
the handler is spawned and the inline call when it is `use`-bound
([Concurrency](Concurrency.md)).

`self.k(…)` names the handler's own member `k` of any kind: a plain member
runs inline, a `send fn` is scheduled. A bare `k(…)` where the handler has a
member `k` and a function `k` in scope that could take the call's arguments is
ambiguous, and the error names both spellings (a function of the name that
takes other argument types does not compete, so a member named like a std
function needs no `self.`):

```salvo
fn width(n: Int) -> Str { return "free${n}" }

handler Plain for Calc {
    fn width(n: Int) -> Int { return n }
    fn twice(n: Int) -> Int { return self.width(n) + self.width(n) }  // the member
    fn label(n: Int) -> Str { return main/width(n) }                  // the function
}
```

A lambda cannot call an own member, bare or through `self`: a function value
runs wherever it is called, and the member runs on this activation's handler.

## Prerequisites: an effect that needs another in scope

Some capabilities only make sense beside another one. A filesystem that opens
files hands back streams, and the streams are read through a separate
[`Streams`](../../lib/std/stream.sv#effect-streams) effect, so every function
that uses the filesystem needs both. An effect can say so once, in the same
bracketed list a handler uses for its dependencies:

```salvo
export effect Fs [Streams] {
    fn open_read(path: Str) -> Result<InStream, Checked<FsError>> => path
}
```

`Streams` is a **prerequisite** of `Fs`. Three things follow:

* **Wherever `Fs` is, `Streams` is.** A function declaring `[Fs]` may call
  `Streams` members, and so may a function value of type
  `(Str) [Fs] -> Str`. Prerequisites are transitive, and the implied effect
  is the one `Fs`'s own module named: it is available even in a module that
  never imports it, and a module declaring an unrelated `Streams` of its own
  does not change which one it is.
* **Every handler of `Fs` reaches `Streams`** as though it had declared the
  dependency: `handler MemFs for Fs` may call `from_bytes` without writing
  `[Streams]`.
* **Binding an `Fs` handler needs a `Streams` already bound**, exactly as a
  dependent handler does, and the error names the prerequisite: `use` a
  `Streams` handler first (std's
  [`DefaultStreams`](../../lib/std/stream/host.sv#handler-defaultstreams)),
  then `use DefaultFs()`.

A prerequisite is not inheritance. A handler of `Fs` does not implement
`Streams`; it uses the one bound around it. That is the point: every producer
of streams (the filesystem, a network client, a test's buffers) mints into
the same `Streams` instance, so one stream type is read the same way whoever
opened it. A handler that wants to supply the prerequisite itself wears both
faces (`for Fs, Streams`, see [One handler, several
effects](#one-handler-several-effects)) and then depends on nothing for it.

The rules at the declaration:

- a prerequisite names a plain effect (not `use` or `spawn`, and with no claim);
- an exported effect's prerequisites are exported too, since every module
  naming the effect needs them;
- the prerequisites may not form a cycle;
- actor effects neither have nor are prerequisites, for now.

## Naming a group: effect aliases

A signature that keeps repeating the same handful of effects can name them
once:

```salvo
effects IO = [Console, Fs, Streams]

fn serve(request: Str) [IO, Throw<Str>] -> Str => request {
    // may use Console, Fs, Streams, and throw, and nothing else
}
```

`effects IO = [...]` declares an **alias**: shorthand for its member list
anywhere an effect list appears, which is a function's effects, a function
type's, a handler's dependency list, and an effect's prerequisites.
`[IO, Throw<Str>]` means `[Console, Fs, Streams, Throw<Str>]`. The alias adds
nothing a signature could not have written out by hand, and a function with
`[IO]` can perform exactly the effects `IO` lists and no others.

An alias is a *set of effects*, so its members are plain named effects, or
other aliases, which expand in turn (`effects All = [IO, Clock]`), with
cycles refused. What an alias cannot contain is `use`, `spawn`, or a claim
(`Ordered Console`): those are a function's capability to register handlers
and a claim about the binding of one effect, not effects a group stands for.
For the same reason `Ordered IO` is not a thing you can write at a call site:
write the claim on the individual effect.

An alias is exported like anything else (`export effects IO = [...]`) and
imported by name (`import caps/IO`). Using it pulls in whatever its members
need, so a consumer writes `[IO]` without importing each effect separately.
The members are the effects the alias's own module named, whatever those
names mean in the consumer's module.

## Handing a handler on: `eff[E]`

A bound handler is a value. `use H()` is an expression: it registers the
handler for the rest of the scope **and** yields a handle to it, typed
`eff[E]`, a first-class value you can bind, return, and pass.

```salvo
fn clock() [use] -> eff[Clock] {
    return use TickingClock()   // registered here, and handed back
}

fn report(c: eff[Clock]) [use] -> Int => c {
    use c                        // bind the handed-in handle
    return now()
}
```

`eff[E]` is the type of a handle to the effect `E`; `eff[A, B]` is a handle
carrying several. The set is flat, so `eff[A, B]` and `eff[B, A]` are one
type, and an alias expands into it: `eff[IO]` is `eff[Console, Fs, Streams]`.
An actor's address is the same type
([`Eff`](../../lib/std/core/actor.sv#type-addr), see
[Concurrency](Concurrency.md)).

A handle is freely shareable, which is what makes handing one to another
thread safe: a stateful handler's handle carries a lock, exactly as a `use`
of it does. Binding a handle and constructing one register the *same*
monitor, so `use c` over a handed-in handle behaves identically to
`use TickingClock()` in place.

**Wider fits narrower.** A wider handle satisfies a narrower requirement:
pass an `eff[Clock, Beep]` where `eff[Clock]` is wanted and it fits, carrying
more than the callee asked for. That is the same direction the rest of the
effect system runs, where a scope with more effects calls a function needing
fewer.

**Projecting and merging.** The one thing a handle cannot bridge is an
effect it does not carry: `use c` makes exactly `E`'s members callable, and
nothing else.

- A multi-effect handle `eff[A, B]` is a tuple of single handles: `use H()`
  of a multi-face handler yields `(eff[A], eff[B])`, which you destructure or
  bind whole (`use e` binds every effect in it).
- To pull one handle back out of a multi-effect one (an actor's address,
  say), **project** it by name: `e[A]` copies the `A` handle, `e[IO]` the
  handles an alias names.
- To go the other way, and assemble a unified handle from several you hold,
  **merge** them: `eff[clock, logger]` is one `eff[Clock, Log]`.
- `eff[*]` bundles every handle currently in scope, which is how a
  composition root hands its whole capability set to the code it starts.

`eff[]` is the handle over no effects, the empty tuple; merging nothing gives
one. And a function generic over a *set* of effects,
`fn later<[E]>(fx: eff[E], f: () [E] -> None)`, takes `eff[E]`: the handle
over whatever the call binds `E` to, which `use fx` binds in the body
([Effect variables](Lambdas-and-Variadics.md#effect-variables-e)).

## Every binding is a handle

```salvo
use Counting()          // a handle: callees receive it, spawns and handlers capture it

fn tally(n: Int) [Tally] -> None {
    …                   // receives the handle of whatever `Tally` is bound
}
```

A `use` makes one value, the **handle** of the instance, and everything
downstream is that value or a copy of it: a function's `[E]` parameter, a
dependent handler's captured dependency, a spawn's or task's inherited
effect, a fn value's effect. There is one shape for all of them. A `use` of
an addr or of a spawn expression is already a handle.

**Stateless and stateful.** The one thing a handle asks of a handler is
whether it is **stateful**.

- A stateless handler (no `state` fields, no `replyto` mint, no stored
  function value) runs its members on the shared instance with nothing held:
  `StdConsole`, a pure forwarder, the send stub behind a bound `eff[E]`, a
  mixed handler's façade.
- A stateful one runs them under a lock through its handle: a
  [**monitor**](#monitors-sharing-a-plain-effect-handler), in effect
  `let h = spawn H(args); use h`. So two spawns capturing the same stateful
  binding share its state, exactly as they would through an addr.

The distinction is read off the declaration and is the same on both
backends; a `platform handler` states it with `threadsafe`
([Backends](Backends.md)), since the compiler cannot see a host's fields.

**Why.** The motivating goal is *spawn-inheritance*: for
`spawn H on pool(2)` to pick up the scope's effects without re-declaration, a
bare `[E]` in a signature has to be something that may cross a seam, and a
handle is. Since every binding is one, nothing has to be annotated to be
inherited, captured, or handed to a scheduled body, and a function called
from inside a lambda declares `[E]` like any other.

A dependent handler captures its dependencies as handles **at
construction**: from a binding in the same function, or from an effect the
function received through its own signature (see [Inheriting the
scope](#inheriting-the-scope-and-overriding-it-with-with)).
[`DefaultFs [RawFs]`](../../lib/std/fs/host.sv#handler-defaultfs) is an
ordinary dependent handler over a platform handler.

**In the generated code** the handle carries the effect's name:
`fn work(console: &Console)` on Rust, `fun work(console: Console)` on
Kotlin. The mangled names (`__Stateless_E_`, `__Stateful_E_`, `__Mon_E_`) are
the traits and wrappers behind it.

## Starting up: `init` and `self`

A handler's state fields have initialisers, but an initialiser is an
expression that sees only the constructor parameters. Anything a handler must
*do* as it starts, such as registering itself somewhere or computing state
from a dependency, goes in its **`init` block**, which runs once, first:

```salvo
handler Working(registry: eff[Registry], who: Str) for Worker {
    mailbox { capacity: 8 }
    state {
        started: Int = 0
    }
    init {
        started = 1
        registry.register(self)              // this actor's own address
    }
    send fn work(out: Reply<Str>) => !out { out.send("${who} (started ${started})") }
}
```

- For a spawned handler, `init` is the actor's **first activation**: the
  spawn enqueues it before it hands the address back, so nothing anyone
  sends can overtake it, and it runs on the actor's pool like every member.
- For a `use`-bound handler it runs inline, right after construction, like a
  constructor body.
- It sees constructor parameters, state and the handler's dependencies,
  declares no effects, and is checked as a member. It is in fact a private
  send member named `init` that only the runtime sends.

`self` is the handler's own address under every actor face it implements,
`eff[F1, …, Fn]`, legal in `init` and in send members. It is how an actor
hands itself to something else (a registry, a group, the runtime's peer
events) without the spawner having to pass the address back in a first
message. Handles fit by set-subsumption, so `self` goes wherever one of its
faces is wanted (`registry.register(self)` above, where `register` takes an
`eff[Worker]`), and `self[Face]` projects one face out, as `e[Face]` does on
any handle. A plain face is not in `self` (a monitor has no address), and a
handler with no actor face has no `self`. A handler that names its own
address is spawn-only, because a `use`-bound instance has none; the `use`
says so, as it does for a handler that parks with `replyto`.

`self.k(args)` on a `send fn` is a send to the handler's own mailbox: the
current activation finishes, then `k` runs as its own, and a bare `k(args)` of
an own `send fn` means the same. On a plain member `self.k(args)` is the inline
call. Where two methods of the handler share a
base name the effect is written, `self.(Ask.arrived)(out)`. In a `use`-bound
handler there is no mailbox, and `self.k(args)` is the inline member call.

## One handler, several effects

A handler may implement more than one effect, and the effects are simply
listed: `handler H() for Public, Admin`. It stays one handler with one piece
of state. What it gains is a *face* per effect, which is how a public
protocol and an administrative one share an implementation without a second
handler forwarding into the first.

```salvo
effect Tally { fn bump(n: Int) -> None }
effect Stats { fn total() -> Int }

handler Counting() for Tally, Stats {
    state {
        sum: Int = 0
    }

    fn bump(n: Int) { sum = sum + n }
    fn total() -> Int { return sum }
}

fn main() [use] {
    use Counting()          // registers *both* effects
    bump(2)
    println("${total()}")
}
```

One `use` binds every face, so a function declaring `[Tally]` and one
declaring `[Stats]` both reach this instance. For an actor the same
declaration is what makes least authority ordinary: `spawn` answers **one
addr per face**, in declaration order, so who holds which face decides what
they may do.

```salvo
let (timer, ctl) = spawn ManualTime() on pool(1)
//   ^eff[Timer]  ^eff[TimerCtl]: code holding `timer` cannot name `advance`
```

([`ManualTime`](../../lib/std/time.sv#handler-manualtime) is std's test
clock.) A single face answers a bare `eff[E]`; several answer a tuple.

The rules the list brings with it are the ones you would guess:

- every member of every effect must be implemented;
- each effect may be named once;
- the effects must be of one kind, all `actor effect`s or none, because a
  handler is bound one way or the other.

Where two of the effects declare the same member *name*, one handler method
may implement both when their signatures are identical, or each is written in
its effect's namespace when they differ. A handler
that needs a method for one effect alone writes it in that effect's
namespace, since an effect is the namespace of its members: `fn A.close` is the
method for the member `close` of `A` and for no other effect's.

```salvo
effect A {
    fn close(s: Int) -> Int
}

effect B {
    fn close(s: Int) -> Str
}

handler Both(base: Int) for A, B {
    state {
        closed: Int = 0
    }
    fn A.close(s: Int) -> Int {
        closed = closed + 1
        return s + base
    }
    fn B.close(s: Int) -> Str {
        return "closed ${s} after ${closed}"
    }
}
```

This is how two effects whose members take the same parameters and differ in
their results are handled together: no single flat `close` could answer for
both, and two flat ones could not be told apart. The head must name an
effect in the handler's `for` list, and the member must be one of that
effect's; the method has the member's signature. Each member has one method:
a flat `close` that fits `A.close` beside `fn A.close` is an error, and a
member left without a method is reported by its full name (`B.close(Int)`).
A flat method keeps its meaning, implementing every member of the handler's
effects that it fits. A `send fn` member of an `actor effect` is written the
same way, and a handler that holds `send fn` members, an actor's or a mixed
handler's, may write any of its methods in an effect's namespace. The head must
agree with the member's kind: `fn Counter.bump` for a `send` member and
`send fn Plain.total` for a plain one are errors, and a flat `fn bump` does not
answer a `send fn bump` of an effect either: a `send` member is answered by a
`send fn`, flat or in the namespace. A `replyto` or a self-send that must pick
between two methods of one base name names the effect, `replyto Counter.bump(…)`
and `self.(Counter.bump)(…)`; one method of the base name keeps the short form
(see [Concurrency](Concurrency.md)). Callers still pick the face
with `@` where two effects in scope declare the name, exactly as in
[Two effects, one member name](#two-effects-one-member-name).

```salvo
actor effect Counter {
    send fn bump(n: Int)
}

actor effect Logger {
    send fn bump(msg: Str) => !msg
}

handler Both() for Ordered Counter, Logger {
    mailbox { capacity: 8 }
    state { sum: Int = 0, log: Str = "" }
    send fn Counter.bump(n: Int) { sum = sum + n }
    send fn Logger.bump(msg: Str) { log = "${log}${msg};" }
}
```

Each effect's messages are its own (`Counter.Bump` and `Logger.Bump`), so the two
`bump`s are two messages answered by two methods, with state shared as in any
handler.

## Monitors: sharing a plain-effect handler

A handler of a *plain* effect can also be spawned. That does not make it an
actor (there is no mailbox and no messages); it makes it a **monitor**, in
the sense of Java's `synchronized` object: one shared instance behind a lock,
whose members run on the callers' threads under mutual exclusion. The spawn
answers the same `eff[E]` an actor spawn answers, the handle is freely
copyable and sendable, and `use` binds it like any handle. So a caller of
`next()` never learns whether the `Random` in scope is a scope-local handler
or a monitor three threads share.

```salvo
effect Random {
    fn next() -> Int
}

handler CyclicRandom(seed: Int) for Random {
    state {
        cursor: Int = 0
    }
    fn next() -> Int {
        cursor = (cursor * 31 + seed) % 100000
        return cursor
    }
}

fn main() [use, spawn] {
    let rng = spawn CyclicRandom(12345)   // one shared instance, no `on`:
    use rng                               // a monitor runs on its callers' threads
    let n = next()                        // lock, advance, unlock
    let child = spawn Worker() with rng    // the same instance, from another thread
}
```

**Dependencies.** A monitor may declare dependencies. They are captured as
**handles at construction**, resolved from the enclosing scope exactly as a
`use` resolves them, so the bindings are fixed for the instance's life. The
availability rule keeps the capture acyclic: a dependency was bound before
this handler, so no lock order can cycle by construction. Where a member
*can* wait (a dependency with mixed handlers, a `waitfor` in a member), the
wait is **priced, not refused**: the handler gets a node in the same deadlock
graph actors use (`H's lock`), and a cycle through held locks is reported
before it runs.

**Monitor or actor.** A monitor serializes with a lock where an actor
serializes with a mailbox, and one piece of state can be under only one of
them. So a handler is one or the other, read off its shape: mutable state
with `send fn` members is an actor's, mutable state with only plain members
shares as a monitor. Monitors fit passive shared state: counters, caches,
configuration, cursors, `Random`. A generic effect instance shares like any
other: `handler CyclicRandom for Random<Int>` gets a monitor of
`Random<Int>`, so genericity costs nothing here.

## Mixed handlers: a servant behind a plain effect

The other way to share mutable state keeps a mailbox. A handler of a plain
effect may declare `send fn` members beside its plain ones, and the two
halves divide the work:

- the send members and the state form the **servant**: an ordinary actor
  over a handler-local protocol, with a `mailbox` like any other;
- the plain members form the **façade**, running on the caller's thread: a
  façade member sends to its own servant and waits for the answer.

```salvo
handler CyclicRandom(seed: Int) for Random {
    mailbox { capacity: 8 }
    state {
        cursor: Int = 0                      // the servant's, and only the servant's
    }

    send fn advance(out: Reply<Int>) => !out {
        cursor = (cursor * 31 + seed) % 100000
        send(out, cursor)
    }

    fn next() -> Int {                       // the façade: the caller's thread
        return waitfor got: Reply<Int> {
            advance(got)                     // a send to its own servant
        }
    }
}

fn main() [use, spawn] {
    let rng = spawn CyclicRandom(12345)      // one servant; the handle is the façade
    use rng
    let n = next()                           // send, wait, answer; the wait needs no declaration
}
```

A `waitfor` names its token, and the token's type may be left out where it
can be read off the send the block makes (`waitfor got { … }`, see
[Concurrency](Concurrency.md)). Write the type out, as here, where several
members of that name would make it ambiguous, which is an error naming that
remedy.

**State is confined.** Only send members touch it, so every access is a
serialized activation, and a sync member that reads a field is refused by
name: its environment is its own parameters, the constructor parameters, and
sends to its own servant. Nothing here declares `waitfor`: a call occupying
its thread until it returns is what a call is, and the façade's wait serves
its pool while it waits. What a caller of `next()` can never learn is whether
the `Random` in scope is a scope-local handler, a monitor, or three threads'
shared servant, which is the point.

**Sibling sends.** Send members reach their siblings the same way: a bare
call naming another of the handler's `send fn` members enqueues on the
servant's own mailbox ("finish this activation, then that one"), so a request
can travel member to member without leaving the actor. `self.k(…)` is the
explicit spelling of the same send, available in either member kind, and it
is how the call says what it means where a bare name would be ambiguous with
an effect member in scope.

**Dependencies.** A mixed handler may declare dependencies like any handler
(`handler Counted(seed: Int) [Console, Label] for Random`), and they belong
to the servant: its send members call them, the spawn supplies them as an
actor spawn does (a `with` item, or the spawning scope's own instance), and
the façade carries none. A sync member that calls one is refused with the
remedy (send to a member that does). A send member whose sibling shares a
name with a dependency's member says which it means: `self.k(…)` for its own
and `Label.k(…)` for the dependency's.

**Spawn-only, and answering in the activation.** A mixed handler is
spawn-only (`use` would leave its sends nowhere to arrive). By default its
servant answers every request within the activation that received it, which
is what makes a façade's wait end after one straight-line activation rather
than after an event that may never come. A send member that declares `defer`
on a reply parameter opts out of that default: the answer may outlive the
activation, forwarded to another actor whose discharge ends the caller's
wait, or parked in a continuation on one of the servant's own members with
`replyto`, exactly as an actor parks. The deadlock graph prices the
deferral.

## Inheriting the scope, and overriding it with `with`

A spawned handler **inherits its dependencies from the spawning scope**. A
handler declares what it needs, the spawn says where it runs, and the wiring
in between is the compiler's:

```salvo
handler Drawing() [Random] for Drawer { … }

fn main() [use, spawn] {
    use CyclicRandom(7)                   // one shared instance
    let d = spawn Drawing() on pool(1)    // …inherited, with nothing written
}
```

A bare `[Random]` is a handle, so the scope's registration can be captured
and travel with the child. This is checked one function at a time, with no
whole-program analysis and no runtime check. (Before every binding was a
handle, every dependency had to be written at every spawn.)

Two candidate instances in scope is an ambiguity the compiler will not guess
at, and nothing in scope is an error; the diagnostic names both ways to fix
it.

**`with`.** Where the scope's instance is *not* what a handler should get,
`with` names what it should:

```salvo
use Plain
use Loud with Formal()        // Loud wraps this fresh Formal, not the Plain in scope
let d = spawn Drawing() with FixedRandom() on pool(1)
```

A `with` item is a **private instance**: constructed at the clause, owned by
the handler or child it is given to, shared with nothing. The clause is
*partial*: items satisfy the dependencies they match, and the rest still
inherit. It may supply the self-dependency, which is the one case where an
interceptor wraps something other than what it shadows. The clause chooses
*which* instance; how it is bound is not its business.

**Received effects.** The same lift applies to `use` inside a function that
*received* the effects it wires:

```salvo
fn interception() [Logger, Clock, use] -> None {
    use Stamped                 // captures handles for Logger and Clock:
    work("stamped")             // both arrived through this signature
}
```

The effects a function receives *are* handles (on the Kotlin backend an
object reference, on the Rust backend a cloneable wrapper), so capturing one
costs a copy and nothing else.

## Claims: `[Ordered E]` and `for Ordered E`

A bare `[E]` assumes nothing about the binding it is given: it may be one
instance, or a router spreading the sends over a fleet. A function written
`bump(2); bump(3); total(out)` relies on more than that — that `E` is *one*
instance, so its sends arrive in order and see the same state — and says so
with a **claim** before the effect:

```salvo
handler Counting() for Ordered Counter {             // one instance: claims Ordered
    mailbox { capacity: 16 }
    state { sum: Int = 0 }
    send fn bump(n: Int) { sum = sum + n }
    send fn total(out: Reply<Int>) => !out { out.send(sum) }
}

fn tally(ns: List<Int>) [Ordered Counter] -> Int => ns {   // needs ONE Counter, in order
    for n in ns { bump(n) }
    return waitfor out: Reply<Int> { total(out) }
}

fn poke() [Counter] -> None { bump(3) }              // any Counter will do

use Spraying(a, b)       // a router: claims nothing
poke()                   // fine
tally(List(1, 2))        // error: `tally` requires `[Ordered Counter]`, but the
                         //        binding of `Counter` here claims nothing
```

- **A claim is a provenance qualifier declared `for Effect`**:
  [`Ordered`](../../lib/std/core/actor.sv#qualifier-ordered) (one instance,
  sends in order) and
  [`ShardKeyOrdered`](../../lib/std/core/actor.sv#qualifier-shardkeyordered)
  (sends with the same shard key reach the same instance, in order) are std's,
  `Ordered` implying `ShardKeyOrdered` (`provenance qualifier Ordered for
  ShardKeyOrdered Effect`, see [one qualifier implying
  another](Qualifiers.md#one-qualifier-implying-another)), and a program
  declares its own the same way (`provenance qualifier Durable for
  Effect`).
- **A handler makes claims on its face** (`for Ordered Counter`), and the
  compiler takes its word: nothing is granted, not even to a single actor.
  A `use` of it binds the claims; a `spawn` of it answers a handle carrying
  them, `eff[Ordered Counter]`, and `use` of that handle binds them too.
- **A function asks for claims in its effect list** (`[Ordered Counter]`),
  and a call needs a binding making every claim asked for. It is viral
  downward: a body holding a bare `[Counter]` may call `poke`, never `tally`.
  A handler's dependency may ask for claims the same way.
- **A handle carries its claims** inside the brackets, and a handle with
  more claims fits where one with fewer is wanted, never the reverse.
- A claim is written on one effect: not on an alias, an effect variable, a
  prerequisite, or in a fn type (the function that calls the value writes it).

A claim is about the guarantee the binding gives, not about where the
instances are: a local group of a hundred on `pool(4)` claims nothing; a single
actor on another machine, reached through its `eff[Ordered E]` handle, still
claims `Ordered`. Groups of actors across machines, and std's routing
handlers, are in [Concurrency](Concurrency.md#one-member-of-many-claims).

## Effects in std

std declares its capabilities as effects of this kind. A program binds std's
handlers for them (in `main`, usually), and a test can bind its own instead:

- [`Console`](../../lib/std/core/console.sv#effect-console), with
  [`StdConsole`](../../lib/std/core/console.sv#handler-stdconsole);
- [`Args`](../../lib/std/args.sv#effect-args),
  [`Process`](../../lib/std/process.sv#effect-process) and
  [`Env`](../../lib/std/env.sv#effect-env), for
  [command-line tools](Command-Line.md#the-raw-arguments-exit-and-environment);
- [`Fs`](../../lib/std/fs.sv#effect-fs) and
  [`Streams`](../../lib/std/stream.sv#effect-streams) ([Files](Files.md));
- [`Clock`](../../lib/std/time.sv#effect-clock) and
  [`Timer`](../../lib/std/time.sv#effect-timer) ([Time](Time.md));
- [`Random`](../../lib/std/random.sv#effect-random);
- [`Throw`](../../lib/std/throw.sv#effect-throw), which has no handler
  ([Throwing](Throwing.md)).
