# Salvo

Salvo is an experimental high-level programming language with C-like syntax
that transpiles to **Kotlin** and **Rust**. It supports the
transition from the JVM to a non-garbage-collected language by letting one
codebase target both worlds — with no explicit pointers, references,
ownership, or borrowing in the source.

**Salvo** is an acronym for the values the language is designed to support:

- **S**implicity — a small, imperative core; minimal control flow.
- **A**ffordancy — the type system exposes what you can *do* with data,
  via qualifiers like `NonEmpty List<T>` or `Mut List<T>`.
- **L**ocality — no hidden state: effects make dependencies explicit and
  handlers are registered in scope with `use`.
- **V**erifiability — strong static types, exhaustive `when` over unions,
  checked effects, and deductions that let backends compile to safe Rust.
- **O**rthogonality — features compose instead of overlapping: structs hold
  data, functions define behavior, qualifiers refine types, effects carry
  capabilities.

The compiler is written in Rust. See [docs/language/](docs/language/) for the full
specification, [examples/](examples/) for programs that compile and run today —
each checked in with the Rust and Kotlin the compiler generated for it and the
output it prints — [ROADMAP.md](ROADMAP.md) for what is still to come, and
[COMPLETED.md](COMPLETED.md) for what is built and why.

## Building

```bash
cargo build        # build the compiler
cargo test         # run the test suite

# A project is a directory with a `salvo.toml`:
#
#   [project]
#   name = "my_project"
#   version = "0.1.0"
#
#   [build]
#   src = "salvo"        # the source root (default: the manifest's directory)
#   backend = "rust"     # or "kotlin", or "*" for both
#   modules = "salvo_modules"   # where dependencies live (only with [dependencies])
#   platform = "salvo/platform" # host implementation files — required
#                               # when there are any; `[rust]`/`[kotlin] platform`
#                               # give a backend its own
#
#   [dependencies]
#   aws = "0.1.0"        # salvo_modules/aws/salvo.toml, at that version
#
#   [rust]
#   crates = { aws-sdk-s3 = "1.0" }     # host libraries the platform/ code needs;
#   [kotlin]                            # with crates declared, Rust builds via cargo
#   artifacts = ["aws.sdk.kotlin:s3:1.9.11"]  # resolved by Gradle for the classpath
#   libs = "lib/kotlin"                 # a directory of jars for the classpath
#   # `[rust] cargo` / `[kotlin] gradle` name the tools (default: on PATH)
#
# Every command reads it, so from inside the project the commands below need
# no flags; a flag given on the command line wins over the manifest.
cargo run -- run
cargo run -- compile           # into `[rust] target` / `[kotlin] target`

# Or say everything on the command line (requires the backend's toolchain on
# PATH). `--backend` defaults to rust, as it does for `salvo test`:
cargo run -- run --src ./my_project
cargo run -- run --backend kotlin --src ./my_project

# `--main` names the file holding `main`, which is how you pick between
# several entry points; on its own it also implies its own directory as the
# source directory. Pass both to start at a file in a subdirectory:
cargo run -- run --backend rust --src ./my_project --main ./my_project/bin/tool.sv

# Output goes to `.salvo_tmp_run` and is cleaned up afterwards; `--target DIR`
# and `--clean-target before` change where and whether.

# Type-check a directory of .sv sources without generating code:
cargo run -- analyze --src ./my_project              # or --format json
cargo run -- -v analyze --src ./my_project           # each diagnostic with its id, error[rule:name]

# Format .sv files in place (it only parses; inside a project, no path means
# its whole source tree; `--check` lists what would change and fails; `-`
# formats stdin to stdout):
cargo run -- fmt ./my_project
cargo run -- fmt --check ./my_project

# Run the tests a source tree declares (`test "name" { ... }` blocks in
# `<module>.test.sv` files beside the modules they test):
cargo run -- test --src ./my_project                 # or --list, or a filter
# `--target DIR` and `--clean-target before|both` work here too.
cargo run -- test --src lib                          # the standard library's own

# Generate the implementation skeletons into each backend's platform root —
# an implementation file (`<m>.kt` / `.rs`) for platform handlers and
# platform fns (written once, never overwritten):
cargo run -- platform generate --backend kotlin --src ./my_project

# Start a language server (LSP over stdio) for editor integration:
cargo run -- lsp
# A VS Code extension bundling syntax highlighting and the language server
# lives in vscode/ — see vscode/README.md.

# Or generate the target sources and build them yourself:
cargo run -- compile --backend kotlin --src ./my_project --target ./out
kotlinc out/*.kt out/core/*.kt -d classes && kotlin -cp classes salvo.main.MainKt

cargo run -- compile --backend rust --src ./my_project --target ./out_rs
rustc --edition 2021 out_rs/main.rs -o program && ./program
```

## A taste of Salvo

```
struct Person {
    name: Str,
    surname: Str? = None,   // Str? is shorthand for Option<Str>
    age: Int
}

// `Result` and its `Ok`/`Err` tags come from `std/core/result`; declaring
// your own pair of tags takes one line (`type Outcome = Good Int | Bad Str`).
fn check_age(person: Person) -> Result<Int, Str> {
    if person.age >= 0 {
        return Ok(person.age)
    }
    return Err("negative age")
}

fn describe(person: Person) [Console] {
    let result = check_age(person)
    when result {
        is Ok age {
            println("${person.name} is ${age}")        // age: the Int the Ok holds
        }
        is Err message {
            println("Error: ${message}")               // message: the Str the Err holds
        }
    }
}

fn main() [use] {
    use StdConsole()
    describe(Person {name: "Roland", age: 36})
}
```

## Features at a glance

- **Data**: structs (defaults, spread `...`, destructuring), tuples
  (destructuring and positional reads, `t.0`), immutable strings
  with `${}` interpolation — and `Mut Str` for building one, which reaches
  the whole immutable surface by dropping its `Mut`. `Bytes` is the same pair
  for binary data: a buffer you read, `Mut Bytes` to build one, `to_hex` and a
  strict UTF-8 bridge — not a `List<Byte>`, so an octet costs an octet.
- **Collections**: `List`, `Set`, `Map` and their sorted counterparts, each
  with a literal, and a `Deque` for queues — `[1, 2, 3]`, `{"a", "b"}`, `{"k": "v"}`, and `Mut` in
  front for a mutable one. `Set` and `Map` iterate in **insertion order on
  every backend**, so a program's output does not depend on the target it
  was compiled for. Comparison is a **capability**, not a built-in: `a == b` is
  `eq(a, b)` and `a < b` is `cmp(a, b) < 0`, so equality is opt-in and a type
  joins in by declaring the function — `: Hashed<self> by auto/` stamps `hash`
  and `eq`, `: Ordered<self> by auto/` a `cmp` too, checked where they are
  declared. What `by auto/` stamps is a **`comptime fn`** in the standard library: a
  function written once over the fields of any struct or the arms of any union
  (`[for field in T.fields] { … }`) and instantiated at your type, so the
  next structural function is a module rather than a compiler change — and
  nothing is stamped unless a type asks, so `: ToStr<self> by auto/` is how a
  struct prints in its literal's shape. A structure that *stays* ordered names the ordering it holds as a
  type argument (`Heap<T>(?cmp: (T, T) -> Int)`), so a heap built under one
  ordering is a different type from one built under another and the two refuse
  to mix — and a claim does the same, so a `Sorted` list is searched by the
  ordering that sorted it rather than by the host's. Arrays stay for fixed-size data and the variadic boundary.
- **Unions & optionals**: `type Shape = Circle | Rect` declares a named union, a
  type of its own whose arms may be tagged (`Good Int | Bad Str`) or declare
  their fields in place (`Failed { pos: Int, message: Str }`); a set written
  inline is a subset of the declared union that holds it. `T?` is std's
  `Option<T>`, an ordinary named union (no null value). A test narrows by
  flow — of variables and of field chains (`p.address.city`) — to a union's
  arm, and a binder (`is Circle c`) names the arm's payload as a projection
  of it; `when` is exhaustive, and `over` runs a call's function for
  whichever arm a value is in.
- **Qualifiers**: type-level annotations (`NonEmpty List<T>`, `Surname Person`) enabling
  overloading and precise checks (a claim is never a union's tag); `Mut` opts structs and
  types (`canbe Mut`) into mutability. `is` narrows a value to a more
  specific type, and `::` drops qualifiers from it as a deduction clause
  spells them (`read(p :: -Mut)` for one use, `o ::= -Valid` for the rest of its
  flow, which reads the union inside a `Valid (A | B)` claim). A qualifier is a claim about a
  value's *contents* (`NonEmpty`) or about where the *handle* came from
  (`provenance qualifier Authenticated for Request`) — only the former can
  be invalidated by mutation. A qualifier, or a type in its own body, can
  also state what functions do to a claim they do not know (`refn add(list:
  Mut List<T>, elem: T) => list: +NonEmpty`), which is how a mutating call
  keeps a property it has never heard of. Structs and qualifiers can be namespaced
  under a struct (`Environment.Id`), giving wrapper types without nesting.
- **Everything is an expression**: `if`/`when` produce values; branch types
  join to the declared union that holds them. `when` is always exhaustive — over a union's arms with a
  subject, or as a condition chain with a mandatory `else` when written
  without one (`when { n < 0 { … } else { … } }`), which is how a chain of
  conditions produces a value that is never absent. Conditions are `Bool`;
  there is no truthiness.
- **Functions**: overloading by argument types — every visible function
  competes, whichever module it comes from, and the most specific signature
  wins (a concrete type beats a type variable); an ambiguity is an error, and the
  caller picks with `core/list/size(xs)` or a namespace (`fn Lists.size(...)`) —
  dot-notation
  (`list.size()` ≡ `size(list)`), variadics, lambdas and generics.
  Iteration is ordinary Salvo: an **iterator struct** is a struct with a
  `next`, `for` is sugar for calling it until it answers `None`, an `iter fn` — any
  name, any parameters — writes the struct its `state Name { … }` block names,
  a type becomes a **source** by declaring `: Iter<self, It, T>`, and
  `map`/`filter`/`reduce` take an iterator — `fns Next<It, T>` and
  `fns Iter<C, It, T>` are bundles of implicit parameters, not traits, so a type
  of your own joins in by declaring one function.
- **Algebraic effects**: effects declare capabilities, handlers implement
  them, `use` registers handlers in scope — dependencies are always visible
  in signatures. A handler may itself depend on an effect (declared as an
  effect list on the handler, like a function's); the compiler supplies it
  from the enclosing scope, so callers never mention it. That effect may be
  **the one the handler implements**, which is interception: the
  dependency binds strictly outward, so a policy handler wraps the one
  already registered, and a later `use` shadows an earlier one. One handler may
  implement **several effects** (`for Timer, TimerCtl`): one state, one face per
  effect, which is how a public protocol and an administrative one share an
  implementation — and a `spawn` of one hands back an addr per face, so who holds
  which face decides what they may do. A function
  *value* that performs an effect declares it in its type
  (`(s: Str) [Logger] -> Str`), and the effect is supplied by whoever calls
  the value — so a higher-order function inherits its callback's effects
  and needs no annotation of its own. Underneath there is **one shape**:
  every binding is a handle, and a fn's `[A, B]` is one parameter per effect
  on both backends — a dependent handler holds its dependencies, a spawn
  inherits them, a task captures them, and nothing has to be annotated to
  cross a thread.
- **Actors**: an **actor** is an effect handler bound asynchronously — `spawn`
  instead of `use`. An `actor effect` declares the protocol (`send fn` members,
  which enqueue and answer nothing), a handler of it is ordinary Salvo, and
  `spawn Counting() on pool(2)` gives it a mailbox — whose depth the handler
  declares, `mailbox { capacity: 8 }` — and answers an
  `Eff<Counter>`; the `on` clause is optional, and omitted means the pool the
  spawn itself runs on, which in `main` is a pool `main` is the single worker
  of. Its state is its own and its members run one at a time, so
  the serialization *is* the mutual exclusion. An answer travels back through a
  **linear** one-shot `Reply<T>`: minted with `replyto`, which parks a
  continuation on one of your own members so no thread waits anywhere, and
  discharged exactly once because the compiler says so — and a **free
  `send fn`** is the same continuation without an actor behind it: work that
  runs by being scheduled, so an ordinary synchronous function can wire future
  work with `replyto` and return, on the pool it is running on unless an `on`
  clause says otherwise. Where a frame does mean
  to wait, `waitfor` is the bridge — no capability, no declaration: occupancy
  is inferred, priced by the deadlock graph, and reported by name at runtime.
  `thread()` answers a `Dedicated Pool` the `on` clause consumes, for work
  that *wants* a thread of its own. A wait serves its own pool while it waits rather than merely
  blocking on it. Actors depend on each
  other through ordinary effect lists (`use addr` binds one to a scope, so
  callers never learn their capability is an actor), hold queues of obligations
  in state, `watch` each other die, and a topology whose actors could wait for
  one another is reported *before* it runs — tasks included, since a task's
  sends count against whoever minted it. A fault nobody was watching reaches
  the pool's sink (`pool_with_sink(n, sink)`), or is named on stderr. The scheduler is written once, in Salvo,
  as std's `runtime` module over a small host layer, so the behaviour is
  identical on both backends; an actor test (`test actor "…"`) runs it on one
  thread with virtual time and a seed.
- **Across machines**: the network enters at the **actor group**, never at the
  spawn. Every actor is spawned by the node that hosts it; what crosses the
  wire is addresses and messages, in a canonical encoding Salvo owns — a
  Kotlin node and a Rust node are members of one group — and a type that
  cannot cross says so (`noremote`) and is refused where it would. `Eff<E>`
  is routable, `Reply<T>` answers across nodes, back-pressure is credit-based
  so a mailbox's `capacity` stays true, and compatibility is a hash per
  protocol compared at the handshake. Membership is two actor effects:
  `NodeGroup` (the machines — a fixed list or gossip over seeds) and
  `ActorGroup<E>` (the actors of one protocol across them, found by name).
  A node binds its transport and spawns its node group (which connects the
  node to the wire), opens an `actor_group<E>` per protocol, and `spawn H()
  on p in group` joins a member.
  A bare `[E]` assumes nothing about its binding — each send may go to a
  different member — while `[Ordered E]` asks for one instance in order, which
  a single actor claims (`for Ordered E`) and a router does not. A router
  binds a group as the protocol itself, sending each
  message to one member: `use LeastLoaded(group, true)`, `use Sharded(group)`
  by a `ShardKey`-marked argument, or `use Elected(group)` behind a `Leader`
  any election can serve. A router is an ordinary handler, written with
  `sent` and `send` over `message[E]`. The platform owns the
  transport only (`HostTcpTransport`, `threadsafe`), and `MemTransport` runs
  the whole thing in one process with partitions and departures, which is how
  `examples/cluster/` runs under the test suite.
- **Time**: `Duration` for a span, `Instant` for a wall-clock point and `Tick`
  for a monotonic one — kept apart so a deadline cannot be measured against a
  clock that NTP can step. Reading either clock is a capability (`Clock`,
  `Ticker`), sleeping is an `actor effect` (`Timer.after(wait, done)`) whose
  fire arrives as an ordinary message, and `ManualTime` is a pure-Salvo fake
  wearing two faces — so a test that would wait two seconds advances virtual
  time instead and always prints the same thing. The posture the module is built
  around is to **pass time rather than read it**: a fire carries the tick it came
  due at, and a function handed its times declares no effect and needs no fake at
  all. Where a reading must agree with a deadline, a six-line test clock over the
  timer makes them one virtual clock. Imported rather than implicit:
  `import std/time/` brings the whole module.
- **Non-resumption**: a function that may leave early declares
  `[Throw<Str>]` and keeps its own return type; `throw(message)` returns
  `Never`, so intermediate frames stay silent. The delimiter is
  `try { ... }`, whose value is a `Result<T, M>` — an ordinary union, so
  `when` reads it like any result.
- **Deductions**: a clause after the return type — `-> T => list: Mut` —
  describing what a function does to its parameters and what its result
  borrows of them; whatever it leaves unsaid is inferred from the body. The
  ownership contract for the Rust backend, and the one place Salvo states a
  borrow: `T in list` returns an element without copying it, a
  struct with `proj` fields is a view, and a copy happens only where the
  program writes `copy`.
- **Files and streams**: `std`'s filesystem is the whole language in one
  surface, imported rather than implicit (`import std/fs/`, with `std/fs/host`, `std/fs/mem`
  and `std/fs/restricted` beside it). Two effects, layered: **`Streams`** (`import
  std/stream/`) owns the linear `InStream`/`OutStream` tokens and every read and
  write on them — whoever opened the stream, a file or a network body — and
  **`Fs`** is the path operations, minting into the `Streams` in scope.
  `Streams` is a *prerequisite* of `Fs` (`effect Fs [Streams]`), so file code
  still declares `[Fs]` alone. A linear error a caller cannot drop in silence
  (`Checked<FsError>`, `Checked<StreamError>` — `ignore` it, or `detach` it to
  read or keep it), a `Lines` iterator for `for line in p`, one-shots
  (`read_to_str`, `read_lines`, `write_str`, `copy_file`) for the common case,
  bytes as themselves (`read_bytes`/`write_bytes` over `Bytes`, sharing one
  stream and one position with the text reads), a fill-a-buffer read for the
  loop that cannot afford a payload per step (`read_to`, `read_line_to`, and a
  `chunks` iterator), and exact byte offsets. The machine's streams and files
  are `platform handler`s at the bottom over one process-wide stream table;
  `MemFs` fakes both at once with no disk, and `RestrictedFs(root)` scopes a
  filesystem to one directory.
- **Interop**: a `platform handler` is a host implementation of an
  *ordinary* Salvo effect — registered with `use` like any handler, so the
  entry point stays put — and a `platform fn` a host implementation of one
  function. The compiler generates the interface and `salvo platform
  generate` writes the implementation skeleton, plain Kotlin or Rust, into the
  platform root `salvo.toml` names, so the *target's* compiler checks the two
  against each other. Every build also writes a host project there (Gradle
  files or a `Cargo.toml`, and the declarations the platform code uses), so
  the root opens in an IDE with nothing else built.
  That is the whole interop surface: std's own primitives are
  `intrinsic`, lowered by code inside each backend, and `intrinsic` is the
  compiler's to declare.
- **Modules**: a file is a module, and its declarations are **private to it
  unless they say `export`** — so a module's public surface is exactly what it
  writes down, and the standard library's own plumbing is unreachable rather
  than merely undocumented. A name arrives by being in your own file, by being
  exported from `std/core`, or by an `import` — of one name (`import std/time/Duration`)
  or of a whole module (`import std/time/` — that module, not the tree under it).
  Using a private name says so and names
  the fix, rather than claiming the name does not exist. A **dependency** is
  another project: named under `[dependencies]` in `salvo.toml`, found by name
  under the `[build] modules` directory at the version it declares, and its
  modules arrive by `import` like any other — paths from its own layout, no
  prefix, and no way to redefine the standard library on its users unless its
  own manifest says it is one. `modules/aws/` is the first, consumed by its
  own `modules/aws/examples/`.
- **Testing**: a test is a declaration named by a string —
  `test "an empty cart totals to zero" { ... }` — living in a companion file
  (`cart.test.sv` beside `cart.sv`) that is part of the module, so a test reaches
  its private declarations while nothing reaches the test. `salvo test` finds
  them, runs them and prints one report; assertions are ordinary functions that
  `throw`, so a vocabulary of your own is a function and nothing needs
  registering. A production build never loads a `.test.sv` file, so there is
  nothing to strip.
- **Documentation**: the `//` comment block above a declaration is its
  documentation — markdown, with `[symbol]` references to parameters,
  fields and types; struct fields, effect and handler members are
  documented individually, and a file's leading comment — one followed by a
  blank line or by the first `import` — documents the **module**, shown
  wherever the module is named (an import line, an `@module` selector). The
  language server shows these on hover, alongside a variable's type as
  narrowed at the cursor.

## Status

Work in progress, and deliberately unstable: the language is
experimental, so syntax and rules change without backwards-compatibility
guarantees — no deprecation periods, no dual-accepting grammars. Examples
in the repository and the specs are rewritten whenever a rule changes.
Both backends work end-to-end, verified by compiling and
running the output with `kotlinc` and `rustc`: the Rust backend derives
ownership mechanically — deductions decide whether parameters are moved or
borrowed (`&`/`&mut` via `Mut`), unions become enums, and effects become
traits. See [COMPLETED.md](COMPLETED.md) and [ROADMAP.md](ROADMAP.md) for details and
[AGENTS.md](AGENTS.md) if contributing.

## License

See [LICENSE](LICENSE).
