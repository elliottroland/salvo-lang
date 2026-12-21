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
the first comptime slice (`comptime fn` and `by auto/`, replacing `auto`: the
structural `cmp`/`eq`/`hash`/`to_str` are std functions over the fields of any
struct or the arms of any union).
Twelve worked examples in `examples/` carry the checked-in generated code for both
targets and the output they print; the first dependency, `modules/aws/`, keeps
its four (`profile`, `sqs`, `s3`, `ddb`) and its own checks (`modules/aws/check.sh`)
outside the compiler's tests. Projections' roots are part of the checker's types (the
roots-in-types build, 2026-11-25; what it left is §0ce). 816 tests green
(nextest, `55f2d6fc`, 2026-11-25); std's own Salvo tests run inside one of them.

## The sequence

### Done: naming

Built and retired (2027-01-04): module paths with `/`, unique full names, constructors, namespaces, no `@`. The record is COMPLETED.md (the decision-log entry "The naming rework" and "Design record: naming");
what it left is §0ek.

### Done: error traces

Built and retired (2026-12-22): a failure carries the path it travelled, `throw(m, cause = r)` chains a caught failure, `ErrorTrace.from(r)` reads the trace, generated Kotlin returns a
`salvo.Try` as Rust returns a `ControlFlow`, and `salvo test` prints the trace under a failed test. The record is COMPLETED.md (the decision-log entry "Error traces" and "Design
record: error traces"); what it left is §0de, and the parked follow-ons are under "Recorded, not scheduled".

### Then: call ambiguity, call-argument lifting and `over` as sugar

After naming and error traces (both done); the user wants the three designed together (2026-12-17):

- **Call arguments lift into a union**, as returns, annotated lets, fields and defaults already do ([union-lift]): with `type J = Number Int | Text Str` and `fn k(j: J)`, `k(5)` calls `k(Number 5)` (today `call-resolve:no-overload`). A lift ranks as conversions do, below an exact match ([fn-overload-rank]). User decision.
- **`over` is only syntactic sugar**: each leaf is exactly the `when` a user could write, with no rule of its own. Today an `over` leaf's argument may be read as the arm's payload ([union-arm-reading]'s exception, `ConvertStep::UnwrapArm`, ranked by [union-rank-payload]: `over_part_as_payload` / `over_part_as_union` in check.rs), which a written `if x is Number { g(x) }` refuses. Direction: `desugar::over_when` builds leaves with binders (`x is #{over} x_p`, the call passing `x_p` where the chosen overload takes the payload and `x` where it takes the arm), and the exception goes. Revisit [call-over-leaf]'s strictness and [call-over-unit]'s tag answers in that light.
- **Joins need a ceiling or tags (user decision 2026-12-17; narrows NV2/NV3's [type-union-join]).** Values of different types are not joined into a union by finding a declared union in scope. A join happens only where (1) a ceiling is written: the call's type argument (`pick<IntOrStr>(1, "s", c)`), the call's or the branches' expected type (`let a: IntOrStr = if c { 1 } else { "s" }`, `let x: IntOrStr = pick(1, "s", c)`), or the return type of the function the value is returned from; or (2) the values carry their arms' tags (`pick(Ok 1, Err "x", c)` is `Result<Int, Str>`; `Err(Empty)` beside a `Result<Int, E>`; `Good 1` with `Bad "x"` is `V.(Good | Bad)`). Unions of one declaration with different type arguments merge (`Result<Int, Never>.Ok` with `Result<Never, Int>.Err` is `Result<Int, Int>`), each type argument by the same rule (`Never` with `T` is `T`). **Option is the exception**, as `T?` already is in syntax: a plain `T` meeting `None` is `T?` (`if c { 1 } else { None }`, `pick(1, None, c)`). Refused without a ceiling: plain values of different types (`if c { 1 } else { "s" }`, `pick(1, "s", c)`, with a diagnostic that asks for the type) and a tagged value beside a plain one (`if c { Ok 1 } else { 5 }`: `Result<Int, Never>` against `Int`). Explicit tags include (user, 2026-12-17): **an arm's generated tag written bare**, `if c { Int 1 } else { Long 5L }`, which joins into the one union in scope holding both arms (`Number`; two such unions are an error asking for `Number.Int`); today `Int 1` is "`Int` is not a tag" and only `Number.Int 1` works; and **the union's own name as the tag** wherever the arm is unambiguous, `Number 1` and `Number 5L` (a lift into the one accepting arm, as [union-lift] does at a typed position; two accepting arms are an error naming them); today "`Number` is not a tag". A name that is both a type with constructors and a tag or a union (`T(x)` is also the constructor sugar, decision 11 of the naming build; parentheses do not tell a tag's payload from arguments) is refused as ambiguous where both readings fit (user, 2026-12-17, (a)): `Circle(c)` with a constructor `Circle.new` and a generated tag `Circle` of `Shape` asks for `Circle.new(c)` or `Shape.Circle c`. Removes the lookup of declared unions in the join (`select_holding`, `join_in_visible`) and the per-place `JoinScope` NV3 built for it. The `pick(1, None, c)` bullet above becomes this rule's Option exception, still needing the arm-wise/join split in `unify_inner`.
- **`::` reads a one-arm value as its payload (user decision 2026-12-17; reverses the eighty-sixth batch's question 108 (a)).** On a value known to be one arm (narrowed, or declared as the arm, `J.Number`), `j :: Str` reads the payload and converts it as any value converts (`n :: Number` lifts the `Int` payload); `j ::` takes the target from the expected type (`let s: Str = j ::`, `return j ::`), and with no expected type is the payload itself (`let p = j ::`, the way to a struct-like arm's anonymous payload without a binder). A written type the payload does not convert into is refused; so is a value whose arm is not known (`x :: Int` with `x: J`). Where the payload type is also what `::` would widen the arm to (`type Json = Wrap Json | …`, `w: Json.Wrap`, `w :: Json`), the payload reading wins: `::` is the written conversion. The "bind the payload first" diagnostic ([union-arm-reading]) names `::` as a remedy. This gives the `over`-as-sugar work a written spelling where a leaf's call takes the payload.
- **Function-call ambiguity in general**: the user wants to rethink how ambiguity is handled (G5, the silent pick, is made an error in naming P2); the `over` change may be made with it.
- **`pick(1, None, c)` and the unifier's two kinds of meeting** (left by NV3, 2026-12-17, [type-union-join]): `pick(1, None, c)` is refused though `if c { 1 } else { None }` is an `Int?`. A type variable met by several arguments should join (as branches do), but the unifier also meets `None` as an arm of an optional pattern (`flat<T>(t: T??)` over `get(xs, i)`'s `Int??`), where joining binds `T` to an optional and `flat(get(xs, i))` becomes `Int??` (std's doc example of `flat`). Fix: tell the join (several arguments, one variable) apart from the arm-wise match (one argument's arms against a union pattern, which stays exact) in `unify_inner`'s union forms. Written `pick<Int?>(1, None, c)` works.


### Then: comptime developer experience (user, 2026-12-21)

After the call-ambiguity item. Writing a reverse of `to_json` (`from_json` in the user's demo/json.sv) surfaced these; its TODO comments are the starting list: hover does not work inside comptime bodies for ordinary types and bindings (`value` in a `[when field.type]` arm); no completion of `[…]` splices (`[from_json_inner(...)]`) or of `refuse!`; a non-exhaustive `[when field.type]` should be reported; a missing `from_json` for a field's type should be reported at the declaration rather than at the stamp; `[site]` should default to the functions visible at the stamping site rather than read as ambiguous (the need to write `map/get` or `Throw.throw`); `repr` needing an explicit `copy`; errors reported at the stamp point at the template, not at what the user wrote (`this check can never succeed` for `value is Number num` where `value` is `Json in json | Null`; a `?:` default `Json.Null` turning an optional into a union with `Null`). Also from the same work: the compiler overflowed its stack on a recursive union reached through a subset parameter (fixed, 2e1e02386).

### Then: actor faults name their actor and member (error traces Q6)

After the call-ambiguity item (user, 2026-12-17). Today an actor that traps with nobody watching prints `salvo: an uncaught fault on pool 1: salvo: negative at main:7:9`, naming the trap but not which actor or member ran, nor who sent the message. Add the actor's name and the member to the fault line (`… on pool 1 in Worker.double: …`), perhaps the sender.

### 0ek — Left by the naming rework (2027-01)

Each item has its repro or the place to look. None is a regression; the build's own gates are green.

- **The language server re-parses every namespace file on each request** (`lsp/namespace.rs` `headers` / `headers_in`). Flattening drops a `namespace` block's header from the AST, so the server re-runs
  `salvo_syntax::parse_module` over every file whose text contains `namespace ` (std's included) per hover, definition, reference or rename of a namespace. Repro: hover or rename on a namespace segment of a full name in a project of many files and read the
  time in the server's request log; cost grows with the files that contain the word. Fix: keep the headers beside the analysis (keyed by the file's content, as the
  `CheckCache` keys a file), or extend `Module.blocks` (block paths only today, no header spans) with the header's span.
- **Completion after a `/` that follows an operand offers nothing** (`slash_path_before` in `lsp.rs`: a `/` after `)`, `]`, a quote, or a name and a space is division by the spacing rule). Repro: in
  `fn f(xs: List<Int>) -> Int { return size(xs) /` ask for completion at the end of the line. By design, since `a / b` is division, but a module path started after such a token (`... + std/`) works only
  when the `/` touches its first segment. Revisit if users hit it; the lexer's rule is not the thing to change.
- **A parenthesised face does not take sends** (found by naming P4d3; the entry is further down, under "Left by the message-set build").
- **The unnamed bare own call inside a lambda is refused** (`handler-own-call:in-lambda`, decision 19), for a plain and a `send fn` member alike. A user question: allow it for a plain member
  (`() -> label(n)` inside a handler) by capturing the handler, or keep refusing.
- **`message[E]` has no name for its union** (decision 13): its arms are `Inventory.Reserve`, the set itself is not nameable as `Inventory.Message`. Left for the user to reconsider.
- **Which builtin heads may start a dotted head** is open: `is_builtin_head` accepts `Array`, `Mut` and `TupleN` (std writes `fn Array.range_step`, `fn Mut.range_step`, and the tuples' `Tuple2` to `Tuple6`); a user's `fn Map.f` on std's
  type is a foreign head. Whether other provided types (`Int`, `Str`) should be heads outside std is the user's.
- **Constructors reach bare names like any namespaced function** (Q-U (a)): with `fn empty() -> Bool` in scope, `empty()` ranks against every constructor in scope and an ambiguity is an error naming them. The
  user asked to revisit if it bites in practice. The declaration-time ambiguity check of `[ctor-fn]` is conservative (parameter types and arities; `canbe` bounds and named arguments are not read), so it may refuse a
  pair no program calls.
- **LSP hover and completion of the type-call sugar's constructors**: P4c listed them for P9; hover resolves them through their keys (`Str.Mut.*`, P9 slice 2), and completion of `List(`'s constructor forms was not probed. Check before closing.
- **`salvo fmt` cannot add a trailing `/`** to a module named on its own (it is syntactic and does not know a module from a member); it keeps a written mark. The migration tool did the one-time rewrite.
- **Kotlin**: `kt-handler-faces` refuses a generic face and a method that serves no face; one face object per face copies a flat method that serves several faces (as Rust's impls do). The emitter's
  `emit_struct_namespace` (struct-reopening with a same-named block's members) has had no program since P4f2 (a block cannot share a type's name); delete it once a grep and the Kotlin goldens confirm it.
- **A namespaced `comptime intrinsic fn`** is not found by `comptime_intrinsic` / `runtime_fn` in `comptime.rs`, which look a scope up by exact name (they were not given the tail lookup the other comptime
  readers have, `base_name`). No std function is declared so (checked by reading, not by a probe); `fn Struct.cmp<T is Struct>` (a comptime head) works. Fix when one is declared.
- **`salvo-core`'s lowering error for `**` names the member `"pow"`** (`ir/build/body/exprs.rs`, message only) while the function is `Double.pow_double`.
- **A flat handler method's signature is not compared with its member's** is §0ea ("Handler method signatures are checked only in a namespace"). **A member parameter named `h` breaks Rust's generated effect wrapper** is in the same §0ea entry.

### 0ea — Handler method signatures are checked only in a namespace (found by naming P4b, 2026-12-19)

A flat handler method is matched to an effect's member by name (and, among overloads, by written parameter types), and its own signature is not
compared with the member's: `handler Flat for A { fn close(s: Str) -> Int … }` over `A.close(s: Int) -> Int` passes the checker and the target
compiler reports a result mismatch only. P4b checks the signature of a method written in an effect's namespace (`handler-member-ns:signature`) and
leaves the flat form alone, since the leniency also covers an alias spelled differently on each side. Fix: the same lowered comparison for a flat
method that matches exactly one member. Also: a member parameter named `h` breaks Rust's generated effect wrapper (`h.lock().unwrap().close(h)`
passes the wrapper's own `h`); repro `effect Fs { fn close(h: Int) -> Int }` with any handler, `use` and a call.

### 0dn — A one-other-arm `None` declaration (recorded 2026-12, N17b-3 S4m2)

**DECISION.** `type K = Num Int | None` is `Option` of its one arm's payload, so it reads as `Int?` and `Num` is
no arm of a type of its own, where `Count = Num Int` is its own type ([union-nominal]). Whether the `None` form
should be its own type too is the user's call; nothing changed in S4m2.

### 0du — Left by N17b-3 S4m3: declarations still structural, and a printed part that does not read back (2027-01-01)

- **Still the structural expansion**: nothing is left of a claim below an arm (S4f gave `Held Circle | Words
  List<NonEmpty Str>`, `Good NonEmpty Str | Int` a ceiling, [union-ceiling]); a declaration's body the
  model has no ceiling for is the anonymous set of its arms (`Ty::anon_union`, N17b-3 S9).
- **An empty row below an arm** (`type Box<...E> = Kept Outcome<Int, ...E> | Empty`, check `named_unions/rows.sv`
  `zero`): `Box<>` stays structural. Taking the whole ceiling needs `UnionInfo::arm_ty` to drop the arms of a
  payload's row bound to `Never` (`Kept`'s payload must read `Outcome.Done Int`, not `Outcome<Int, Never>` with
  `Fail` held), with check cases on the payload (`when` with only `is Done`, `is Fail` refused, the payload passed
  to `Outcome<Int>`), and the whole printed `Box<>`.
- **`Mixed."x"` does not read back.** `type?` of a `Mixed = "x" | "y" | Fst Int` narrowed by `is "x"` prints
  `Mixed."x"`, but the written annotation `Mixed."x"` lowers to another type (check data `named_unions/
  literal_arm_ceiling.sv` avoids it). Repro: `//~ type[Mixed."x"]` above `type?(m)` inside `if m is "x"`.

### 0dw — Mutual recursion between declared unions (found by N17b-3 S4e-1, 2027-02; refused by N23f)

`type Tree = Node Forest | Tip Leaf` with `type Forest = Many List<Tree> | Empty` is refused, `union-decl:mutual-recursion` (before, each
body expanded the other until the depth guard, a meaningless wire error and an `analyze` that ran past 120 s or never ended). The refusal
sets `Declared::recursive` on each declaration of a cycle so that it lowers finitely; one more error (`union-decl:not-yet`, "using
the union `Tree`, declared with a recursive payload and a row…") follows at the use inside the other declaration. To *accept* such
a pair, the self-recursion machinery (`UnionInfo::is_recursive`, `unfold_self`, `lower_recursive_union`, the IR's recursive arms) is
to be generalized from "a payload names its own union" to a cycle over the declaration graph (`ceiling::analyze`'s `recursive`),
with the references inside a cycle kept as names; a struct in the cycle (`struct Forest { trees: List<Tree> }`) works today.

### 0ei — Left by N23a (2027-02-26)

- **N23a: the end gates of the package are left.** A write through a binder of a `for` element over a list of `Mut`-armed unions
  is `proj-handle:no-place-write` (the element has no position); lifting it needs positions for union elements.
- **Defect: a parameter written `Option.Some Int` takes no value.** `fn some(x: Option.Some Int)`: `some(2)`, `some(Some 2)`
  and a narrowed `o: Int?` under `if o is Some` are all `no matching overload for some(Int)`, and `let s: Option.Some Int = 2`
  is `expected Some Int, found Int` (loud). Found writing N23a's acceptance 17, which is check data for that subject.
- **Defect: an `is` binder whose name starts with `_` is read as a type.** `if v is Done _again { … }` and `is Lit _n { … }`
  in a `when` are `comptime-hygiene:generated-name` plus `name-resolve:unknown-type-or-qualifier` (the name after the tag is
  parsed as a chained type), although `let Done _first = v` is accepted and `_name` is the documented way to mark an unused
  local.
- **Acceptance 18's boxed `Mut` arm cannot be written**: `struct Node canbe Mut { left: Tree, n: Int }` with `type Tree = Leaf |
  Mut Node` is refused (`Node` contains itself through `left`), so the run case `write_through_a_recursive_arm_and_an_optional_subject`
  (recursion through a `List<Tree>`) is the nearest program.
- **Defect: no poison through a lambda call.** `let h = Mut H { … }; let flip = () -> { h = Mut H { … } }; let c = h.c; c.r = 2;
  flip(); println("${c.r}")` is accepted (the same with `if a is Circle c` over a local `flip` reassigns); Kotlin prints the old
  payload, Rust fails to compile any read of a variable a live closure captured mutably (E0503, also without binders).
- **Defect: assigning a projection's own name is accepted, with backend-dependent results** (found while planning N23, 2.2b).
  `let first = get(squad, 0) ?: unreachable!(); first = Mut Player { name: "Zed", hp: 99 }` with `squad: Mut List<Mut Player>`
  is accepted by the checker ([proj-local] says the local owns what it is given); it never writes `squad[0]`. Kotlin re-binds the
  local; Rust refuses the `get` case at emission (`rs-loc:handle-rebound`) and emits wrong code for the field case
  (`let q = t.p; q = …` is a rustc E0308). Projections.md says "you cannot assign a new value to `b` as a whole"; the checker
  enforces it for arm binders only (`binder-projection:assigned-whole`). Decide: refuse for every projection (sweep) or define it.
- **Defect: `for x in xs { x = x + 1 }` over a list of scalars does not compile on Kotlin** (`'val' cannot be reassigned`); on
  Rust it changes only the copy and leaves `xs` as it was. A scalar element is a copy (QS, `[copy-scalar-free]`), so the
  program should mean the same on both.

### 0ej — Left by N23c (2027-02)

- **Transitional: a payload-less arm (and a row arm, a union of one arm) may still be read as the payload** (`allowed_payload_read` in
  `check.rs`). The literal arms' part of the allowance went with question 105 (b); nothing decides the rest yet.
- **Defect F1: a written `U.Arm` of an auto-tagged arm inside a tag payload type becomes its payload.** With
  `type Json = Str | Num Int | Nul`, `fn f(j: Json) -> Ok Json.Str | Err Int` is typed `Result<Str, Int>` (check: `type?(f(x))`),
  while the value `Json.Str x` stays the arm, so `Ok Json.Str x` is a payload read. The demo's JSON cases write the payload type
  (`Ok Str`) for now.
- **Finding: the unwrap spellings are gone, not refused by a message of their own.** `U.*` and `x :: -Expr.*` are parse errors;
  `x :: -Tag` parses as a claim drop and is `qual-retype:tag-not-claim`; `x ::= U.Tag` is the plain conversion
  (`qual-retype:missing-arms` from a wider union).

### 0eg — Defects found while writing the named-unions design record (2027-02-25)

- **`is A | B` with one listed arm already handled is refused** although another listed arm can still pass.
  `type Number = Int | Long | Double`; `if n is Int { return 1 }` then `if n is Int | Long { return 2 }` is
  `is-union:no-arm-matches` (so is `n is Long | Double` after `Int` and `Long` were handled). docs/language/Unions.md says
  `is A | B` means the tests joined with `||` and that a test the name may still pass stays accepted: the set as a whole may
  still pass, so the refusal contradicts the second sentence ([is-impossible], N22's check). Either the set is tested as one
  (accepted while any listed arm can pass, the handled ones dropped silently or with a warning), or each joined test must be
  possible (refused as today, and the docs say so); the first reading is the docs'.
- **A `for` over a `List` of a union with `Mut` arms, passing each element to a fn that writes through an arm, analyzes clean
  and fails in rustc** (E0596, "cannot borrow `*s` as mutable, as it is behind a `&` reference"; loud, not silent):
  ```salvo
  struct Circle canbe Mut { r: Int }
  struct Square canbe Mut { side: Int }
  type Shapes = Mut Circle | Mut Square
  fn grow(s: Shapes) -> None { when s { is Circle { s.r = s.r + 1 } is Square { s.side = s.side + 1 } } }
  fn grow_all(shapes: List<Shapes>) -> None { for s in shapes { grow(s) } }
  ```
  `salvo run` on Rust. Either the checker refuses the call through a read-only `for` binding, or the Rust emitter borrows the
  element mutably (iterating `iter_mut()` when the body writes through it).

### 0ef — Left by N19 (2027-02-22)

(The twenty-first batch's three questions, tags beside types, were decided in the named-unions design record's seventy-seventh batch and
built by N19b: COMPLETED.md, 2027-02-25.) Leftovers: `salvo fmt` was not run over `modules/aws/salvo` (generated; it drops struct field commas the generator
writes) nor over the test data (306 of 404 check files and 268 of 311 run files would change: they are deliberately terse,
and the formatter's expansion of one-line blocks would move `//~` annotations); the tag index builds a second `UnionTable`
per analysis and walks every project file for a rename (unmeasured); hover and rename do not find a bare use of a tag that
is also a type's name, which only the expected type reads as the tag (`UnionTable::tag_sites` looks without one).

### 0ed — Left by the named-union builds (2027-02)

The check-phase structural unions S4f part 2b listed (sets with an arm that names a place, `copy`'s merge, a declared
body read as a type, `Box<>`) are anonymous sets since N17b-3 S9 (`Ty::anon_union`; the `Ty::Union` variant is gone,
COMPLETED.md). Nothing below depends on that.

**Found by N23f (fn values in arms), both loud on Rust, Kotlin runs them:** a capturing closure bound to a local and then held in a
declared arm (`let f = () -> base + 1; let a: Verdict<() -> Int> = Good(f)`) is rustc E0373 (the local closure borrows `base`
and the `Arc` is `'static`; the same literal written in the arm is `move`); and an arm that is an optional fn
(`type Slot = Held (() -> Int)? | Empty`, `Held(() -> k * 2)`) builds `Some(closure)` without the `Arc` (E0308) and calls the
narrowed optional as `h()` (E0618).

**Left by the message-set build (2027-02), re-checked by N23f:** the three shapes (a handler generic over its face, a narrowed
`message[A, B]`, a nested message set narrowed below its outer arm) no longer reproduce a rustc error: a generic relay forwards the
whole `message[E]` (its `Reply` arm included) and compiles, and a free union or a set held in a named union narrowed with
`is` forwards by the arms it holds on both backends (run data `actors/messages.sv`). A `when` over a free union with the `Reply`
arm handled in another arm now passes the linear check and compiles on both backends (COMPLETED.md, 2027-03-05).
- **A `when` over a named union holding a set (`type ShopOrInt = message[Shop] | Int`) does not reach into the set's arms** (`is .Add |
  .Clear` and `is Shop.Add` are "matches no remaining union arm"): the `when` side's reach (`when_reach_in`) covers rows of free
  unions only. The same shape written as nested `if x is Shop.Add | Shop.Clear { … } else { if x is Shop.Report r { … } }` is
  "`x` still owns a linear value" at the end, since two `is` tests are no exhaustiveness proof.

- **A parenthesised face does not take sends** (found by naming P4d3, 2026-12-17): in `handler H for Ordered (A), B { … }`, a send through the face (`A.put_via`) reports "no handler for effect `A`"; the unparenthesised `for Ordered A, B` works. The builder's face list now reads parenthesised faces as the checker's `handler_faces` does; the send path does not.

**Left by NV3 (2026-12-17, [type-union-join]):**
- **A generic struct literal whose fields are tag applications infers no type argument** (pre-existing, found by NV3):
  `struct Pair<T> { a: T, b: T }`, `let p = Pair { a: Ok 1, b: Ok 2 }` is a `Pair` with no argument, and the generated code is
  refused by both toolchains (rustc E0107 "missing generics for struct `Pair`"; Kotlin "a value of type `Int | Str` reached
  kotlin code generation" for `Pair { a: Ok 1, b: Err "x" }`). A field of a bare `T` gets no binding from a `Ty::Tagged`
  value (`check_struct_lit_typed`, the `unify(&pattern, &vty, &mut inferred)` after each field); goes with the `Ty::Tagged`
  removal below. Never-wrong-code: it should at least be refused by the checker.

**Left by the bare-tag build (2027-02, COMPLETED.md):**
- A tag *applied* with no expected type (`let x = Bad y`, `List(Bad y)`) is still typed as the tag over its payload
  (`Ty::Tagged`: `find_tag`, `check_tag_application`, `tag_applied`), so `List(Bad x)` is no `List<Bad X>` (List is
  invariant) and needs the annotation; this already held for `List<Verdict<X>.Bad>`. Goes with the `Ty::Tagged`
  removal. Repro: `let vs = List(Bad("a" :: StrOrBool))` passed to `fn f(vs: List<Bad (Str | Bool)>)` over `type
  Verdict<T> = Bad T | Int`.

**Left by N20 (2027-03):**
- **A kept parameter's optional `Mut` field, held in a local and tested, writes through** (found by N24, older than it): with
  `fn f(t: Team) { let m = t.maybe; if m is Mut Player b { b.hp = 3 } }` (`maybe: (Mut Player)?` a field of the kept `t`) analyzes
  clean, where `m.hp = 3` is `fate-derived-readonly:shares-fate`. The binder of a derived local's `Mut` arm writes without the
  derived-readonly check. `check/places/field_locals.sv` pins the refusal on the direct write only.
- **A `when` over a borrowed element narrowed to one arm is refused** (found by N24c, older than it): with `type R = Good BadOrInt |
  Fail Str`, `for r in rs { if r is Fail { continue } when r { is Good Bad { … } is Good Int i { … } } }` over a `List<R>` is
  `when-union-subject:not-a-union` ("found `Good ((BadOrInt) in rs)`"): the narrowed borrow is typed as the tag over a borrowed
  payload, not as the one-arm subset `[when-own-arm]` reads. Loud. `if r is Good Bad` works there.
- **`show(x) over T | None` with an implicit is accepted and does not compile** (found by N24, older than it): with `fn show<T>(x: T,
  ?show: (T) -> Str) -> Str`, `fn show(x: Int) -> Str`, `fn show(x: None) -> Str` and `fn pick<T>(x: T?, ?show: (T) -> Str) -> Str {
  return show(x) over T | None }`, `salvo analyze` is clean; Rust stops with "a value of type `?` reached rust code generation" and
  Kotlin emits `show__None_(null)` into a `Unit` parameter (and `pick(null, ::show__T_)` for the filled implicit). The `None` part's
  leaf is typed `?` (unresolved) in the checker, yet no diagnostic is reported. Repro dir was `tmp/n24b`.
- **A consumed linear optional reports a leak after an `is None` exit** (found by N24, older than it): `fn f(o: Lin?) { if o is None
  { return } return eat(o) }` reports leak-at-exit for `o`.
- **The IR table field `positional_only`** (`ir/unions.rs`, shown in the dump as `[positional-only]`, tested by `ir_union_tests.rs`) is
  vestigial: no backend reads it any more. Remove it with its tests and the `[ir-union-tables]` sentence.
- **Labels in code that no spec defines** (older than the named-unions build; found by the N20 audit): `actor-effect`, `actor-spawn`,
  `canbe-linear`, `cli-facts`, `cmp-auto`, `comptime-hidden`, `effect-fn-deps`, `fate-move`, `generic-arity`, `intrinsic-std-only`,
  `ir-actor-glue`, `kt-runtime`, `proj-slot-store`, `qual-value-args`, `rs-copy-by-value`, `state-take`, `struct-lit`, `unify-checker`
  (and the LSP's `lsp-*` tags). Each needs a rule in LANGUAGE_SPEC.md or its tag removed. Rules defined in a spec that no code
  carries (about 60, mostly `kt-*` and `rs-*`) were not audited.

### 0dv — Left by N17b-3 S4d-2: values owned on some path (`Str in (xs | None)`, 2027-01)

- **Open defect: `Cow` shapes rustc refuses.** Four run cases are Kotlin-only (`// BACKENDS: kotlin`) until
  the Rust emitter spells them: run `types/mixed_unions.sv` `a_slot_over_the_union_answers_and_shows_it` (a
  slot-answering generic `pick(u, w)` over mixed arguments answers the `&str` its top-level slot renders; the
  `let k` is a `Cow`, E0308), `a_place_in_a_list_of_mixed_values_is_the_element` (`second(ms)` over a
  `List<Str in (xs | None)>` materializes `Some(&ms[i])`, a `&Cow`, where the optional `Cow` is wanted, E0308),
  `an_optional_mixed_value_compares_by_value` (std's `eq` over `(Str in (xs | None))?` is given `o.clone()`
  where its lent `Option<&str>` is wanted: the `as_deref` lend in `lent_arg_at` is not reached), and run
  `types/root_slots.sv` `a_map_collects_mixed_values` (`map(ms, (v) -> v)` answers `&*v` from a closure whose
  lifetime rustc cannot tie, "lifetime may not live long enough"). All are rustc errors, never wrong output
  (each checked by hand on 2027-01-02: three E0308, one lifetime error); no test pins the refusal yet, which a
  Rust emitter diagnostic for these shapes would replace.
- **Dead backend code.** `[rs-mixed-arg]` (Rust `ir_emit/mixed.rs`, its three call sites in `body.rs`'s call
  emission, `RootBinding.arms` where only mixed values set it) and `[kt-mixed-arg]` (Kotlin `mixed_elem_args`,
  `mixed_elem`, `mixed_value` in `ir_emit/mod.rs`) read unions whose arms are alike but for a projection, which no
  longer exist. Delete them with their rules and emit data.
- **A list's place of a value owned on some path collapses to the value's roots.** `normalize_chain` drops the
  outer link of `Str in (xs | None) & ms`, so an element read off a `List<Str in (xs | None)>` is `Str in (xs |
  None)`, not in `ms` where the element was owned; a change to `ms` therefore does not poison it in the checker.
  Kotlin is right regardless (the element is an immutable object); Rust's borrow of `ms` makes rustc refuse a
  program that changes `ms` while it lives. Keeping the chain needs the fate links of a deduced call
  (`second(ms) => xs`) to reach `ms` (`add_joined_root_links` does not), which was tried and reverted.
- *(Closed by N17b-4: `v is Str` on a value owned on some path warns, `proj-mixed:always-true`; a named
  value owned on some path enters a list that names it as a root, `add(named, e)`. COMPLETED.md.)*
- **`ROADMAP.md` entries older than this one still spell the old union** (`Str in xs | Str`: §0ct's `by auto/`
  note, and the entries near "`let s = second(ms)`", "`get(xs, i) ?: d`", "`List<Str in xs | Str>` after
  `add(xs, …)`" and the Kotlin "`let t = second(ms)`" defect). Each describes the arm-by-arm reading; re-read
  each against `Str in (xs | None)` and close or rewrite it.

### 0dw — Left by N17b-4 and N17b-5: writable projections owned on some path or naming a value (`Mut T in (c | None)`, `Mut T in (c | o)`, 2027-01)

- **Rust holds one only in a local or a fn's answer** ([rs-proj-held]): a struct field of this type is
  refused (`rs-proj-held:shape`: its root is a slot of the struct, whose container type the declaration does
  not know, so no position type exists; a field would need the struct generic over its container's path
  type, or the view machinery carrying a `Held` beside its root slot), and a list of them is refused with every
  list of writable projections built by `add` ([rs-pos-list]). Run data `types/mixed_writable.sv`
  `a_struct_field_writes_through_each_path`, `a_list_element_writes_through_each_path`,
  `a_list_element_of_a_container_and_a_named_value_is_written_through` are Kotlin-only.
  Also refused there: a held local assigned whole or captured by a lambda.
- **Open defect (Rust, found here, not caused by it): a locator that writes through its own answer before
  returning it** (`fn pick(squad: Mut List<Mut Player>, i: Int) -> Mut Player in squad => squad: Mut { let p =
  get(squad, i) ?: unreachable!(); p.hp = p.hp + 1; return p }`) lends its anchor `&Vec` (`decls.rs`: a
  locator's anchor is always `PassMode::Lent`), so the write is rustc's E0596. Plain positions and `Held`
  answers alike; never wrong output.
- **Rust: a generic call joining a position and a named value at a callee with a callback over its
  variable** (`pick_by(p, d, (x, y) -> x.hp > y.hp)` over `fn pick_by<T>(a: T in ?r, b: T in ?r, better: (x:
  T in ?r, y: T in ?r) -> Bool) -> T in ?r`, `d: Mut Player`) is `rs-proj-held:shape` (N17d-3): the callee is
  made at the `Held`, and the callback would be handed it where it reads a place; the call-site callbacks over
  positions (`free_callbacks`) would need a `Held` case resolving each argument in its container or its name.
  Read-only uses are refused too, since the join is writable whatever the use. Kotlin runs it. Repro: emit
  data `types/held.sv` `a_slot_join_with_a_named_value_at_a_callee_with_a_callback_is_refused`.
- **Rust answers a join naming a local only whole or held writable** (N17b-5): `let r = get(xs, i) ?: d;
  return r` from `-> Str in (xs | None)` is `rs-proj-mixed:named-local` (the `&str` does not say whether it
  borrows `d`; `return get(xs, i) ?: d` works), and a locator answering a field of its anchor as the named path
  (`get(t.squad, i) ?: t.p` from `-> Mut Player in (t | None)`) is `rs-proj-held:shape`. Kotlin runs both.
  Repros: emit data `types/held.sv`'s two refusal cases.
- **A declared union's arm loses a `None` root** (found here, read-only too): `type View2(r) = At (Player in
  (r | None)) | Gone` used as `View2(squad)` is `At Player in squad | Gone` (`type?`), so an owned value is
  refused where the declaration accepts one. Not wrong output (the owner checks refuse), but the declaration's
  meaning is lost at substitution; `Spot(r) = At (Mut Player in (r | None)) | Gone` likewise, and its IR body
  is `?`. Rust refuses such an arm if it ever arrives (`rs-proj-held:shape`).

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
   become a platform fn of `std/core/string` once interpolation lowers through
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
     member's message as a fn, `Faults.faulted: (Fault) -> Msg<Faults>`,
     with a new `Msg<E>` type the runtime carries as `Dyn` (a private member
     would still need `self.k(…)`, so `watch_control` stays out unless the
     top-level rule bends); (c) change how a sink and a control channel
     receive their payload (e.g. a re-armed reply token per delivery), a std
     API change to `Faults` and the groups.
   - i. **Implicits on stamped fns for generic structs** [comptime-generic],
     left: a stamp with implicits cannot be passed as a fn value (a
     `Set<Wrapper<Str>>`'s `hash`) until step 8. (The generic union with a
     generic struct arm, `type Either<A> = Box<A> | Int : ToStr<self> by
     auto/`, works since 2026-10-06.)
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
     still records the flat `List.hash`, and the element's `hash` is resolved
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
   `runtime/routing.sv`) as comptime fns over fields and arms, the `by auto/`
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
- `examples/actors` calls `drop(boom)` on an `Int`; `std/core/seq`'s `drop` is not
  emitted there, so Rust's prelude `drop` runs (same effect on an `Int`, and
  it was so under the globs too). Worth a check that a resolved Salvo fn the
  program calls is always emitted.

### 0dq — Left by N16a, iterators step with `T?` (2026-12-31)

- **Open with the user:** a `next` rooted in a parameter that owns its data is a locator; `here(..) -> (T in ?l)?` is a step on Rust; `iter-step-call:advances-nothing` accepts any effectful call (`for l in readln()` loops until `None`).

- **Defect (pre-existing):** Rust: a nested `when` over `(Str | Int)?` gives E0308. The same holds of a
  `Result<Str, Str>?`: `when s { is None {..} is Ok | Err { when s { is Ok {..} is Err {..} } } }` emits the inner
  switch's arm tests as `Some(Result::Ok(_))` over the already-narrowed `Result` (E0308); Kotlin runs it. The `if s is None
  {..} else {..}` form works on both.
- **Defect (pre-existing):** `to_list(mapping(iter_fn(..), f))` reports "view of a temporary".
- **Defect (pre-existing):** mapping to a computed `Str` yields `List<Str in _>`.
- **Defect (pre-existing):** `let o: (Str in names)? = if n is Some { n } else { None }` reports `proj-local:root-mismatch`.

### 0cj — What tagged types left for the declared-tags plan (the named-unions design record packages 6a-i and 6a-ii, 2026-12-05)

Packages 6a-i and 6a-ii built `Ty::Tagged` in the checker and its lowering (COMPLETED.md,
2026-12-05); the named-unions plan's N3 retired the `tag` item (tags are declared in unions).
Transitional refusals still in place, and the plan package that removes each:
`union-decl:tag-taken` (a tag told by its written name across the program, as Phase 1's
`tag-decl:taken` was; when tags are keyed by their union), `union-tag-payload:not-yet` (N5c2; N5c1 lifted it for a `Mut` at the top of a payload).
(`union-tag-payload:nested-conversion` was removed by N6b: a payload is rebuilt inside its arm.) For 6b's list:

- The one-line claim predicates on `Ty` (`is_proj`, `is_ref`, `effect_claims`, `strip_erased_quals`)
  and `moves_for_free` see through tags (package 6b-1). `is_bool` and `is_basic` do not; the
  places they answered for were decided by the user (thirty-second batch (4)) and built by N14e:
  a condition reads a one-arm subset or a tag over a `Bool` as its payload, and `s == u` lifts a
  proper subset into its union beside it.
  The checker's shape reads of actual values moved to `shape()` in 6b-2, and the borrow, `Mut`,
  `proj`, linear and `once` readers in 6b-3 (notes/UT-6b-3.md: what moved, what was found fail-open,
  what is kept and why). Still on the top of a type, for 6b-4: the narrowing and flow joins' claim
  algebra (`meet_quals_deep`, `common_claims`, `strip_dependent_deep`, `unify`'s quals), the
  dependent claims (`Idx`, `KeyOf`, `Disjoint`), `for_next_state`, the `have` names of a call's
  contract (`apply_call_contract`, `resolve_named_call`) and `emitted_arm_ty`; the
  `tag-payload` refusals keep them safe until then. Loud today, to become check-data cases when
  the refusal goes (probes `notes/UT-6b3-probes/`): `is Disjoint(a)` on a tagged handle
  (`implicit-resolve:no-fit`), `is_borrowed_union` on a tag over `proj (A | B)` and the
  `spread_union_quals` callers that match its result against a union's arms (package 8), an implicit
  `hash` for a tag (`to_set(hurt)` over `List<Good (Mut P in xs)>`, packages 7 and 8), `-> Good (Mut X
  in c)` written with a group (`positions::lower` marks a position on the flat form only, 6c).
- **Defect (pre-existing, silent):** `for e in xs` with `xs: List<Good Int>` gives `e` the type
  `Unknown`, so `let n: Str = e` in the body is accepted: `emitted_arm_ty` reads the element
  of `next`'s `T?` result (N16a), and a tag over the element lands inside the tag.
  Package 9 (the iterator family on tags) fixes it; a for over a list of tags is not checked before.
- Unary `-g` for `g: Good Int` (`op-unique-shape:outside-home`) and `"a" + g` for `g: Good Str`
  (`call-resolve:no-overload`) are refused although `Good x + 1` is accepted [union-unwrap]: the
  unique-shape home rule and the overload fit read the tagged operand (package 7, overloads and
  tags).
- `wire.rs::canonical_ty` hashes a tag as its payload, so `Good Int | Bad Str` and `Bad Int |
  Good Str` hash alike (the named-unions design record section 3 item 9: tag names are not in the protocol hash
  in Phase 1).
- `over` does not carve a tag over a union yet: `plain(g) over *` for `g: Good (Int | Str)`
  is not offered in the `type-union:no-whole` hint (package 8).
- A tag-application value of a literal is its base (`Good "a"` is a `Good Str`), so it does
  not fit a `Good "a" | Bad "b"` parameter (`lit(Good "a")` is `call-resolve:no-overload`);
  the literal is kept where a plain literal's would be in package 7 (arm inference) or 6c.
- `is Int` on a `Good Int | Bad Int | Int` matches all three arms (a tag is transparent to a
  type check); package 8 decides whether a plain type check selects only untagged arms.
- Unit tags have no `eq`, `hash` or `to_str` (package 8's comptime templates); `t == Timeout`
  is `call-resolve:no-overload`.

### 0ck — Open defect: narrowing after a branch picks the first of two same-typed arms on Kotlin (found 2026-12-05)

`fn h(r: Ok Int | Err Int) -> Int { if r is Ok { return 1 }; return r + 100 }` called with
`err(3)` throws `ClassCastException` (`Union2$U2` cast to `Union2$U1`) on Kotlin, and prints
103 on Rust; the baseline compiler before the declared-tags work does the same, and declared
tags reach it the same way (`Good Int | Bad Int`, `Good (Bad Int) | Bad (Good Int)`). The
narrowing after the branch is `Stmt::Narrow { because: After { .. } }` typed at the erased arm
(`Int`), which no longer says which of the two `Int` arms is left; Kotlin's `narrow_code` then
takes the first arm equal by erasure. Loud (an exception), not wrong output. Fix in core: carry
the remaining arm (an index, or the erased type with its clash tag kept) on the narrowing, so
both backends read it as they read `Justification::Arm`. Repro as above; `when` arms are not
affected.

### 0cl — Open defect: `x is Str` on a plain `Int` is decided true (found 2026-12-05)

`let x: Int = 3; if x is Str { println("yes") }` prints `yes` on both backends: a check of a
non-union subject that is not a qualifier test records no runtime test, and the IR reads a
missing test as decided statically, true. A tagged subject is refused when the check can never
pass (`[union-tag-test]`, package 6a-ii); a plain one should be too (`is-union:no-arm-matches`, or a
dedicated id), with a sweep for tests that rely on it.

### 0cm — Open defect: a `when` arm over a tagged `None` traps on Rust (found 2026-12-05)

`fn present(r: Ok None | Int) -> Str { return when r { is Ok { "ok" } is Int { "int" } } }`
called with `ok(None)` stops with `unreachable union arm` on Rust (the arm's binding is emitted
as a `match` whose every arm is `unreachable!`); the baseline compiler before the declared-tags
work does the same, and `Good None | Int` reaches it too. Kotlin runs it. Loud. `if r is Int`
works on both, which is what `run/tags/payload.sv` uses.

### 0cp — Left by N5a, a named union as one arm (2026-12-06)

- **`is` reaches one named union deep** (cut, the named-unions design record 4.3 says the tags are reachable): `o is UnexpectedEnd` on `Outer = Code
  | Bool` with `Code = ParseError | Timeout` is `is-union:no-arm-matches`; test `o is Code` first. A flat union read back two named
  unions deep (`Outer?` narrowed past `None` into `Outer`), and an arm entering a named-union arm by a tag dropped, are
  `union-nominal:nested-rewrap` until a conversion builds the nesting in steps (the backends wrap one level from the shapes).
- **Three readings of "a named union of its own"**: the checker's (`Checker::whole_ceiling`, `plain_union_arm`), `unique_shape.rs`'s
  `Ctx::nominal`/`plain_top` and `comptime.rs`'s `World::is_nominal_body`/`arm_has_claim_below`. Since N5c1 they agree that `Mut` at an
  arm's top and a claim with no arguments at a tagged arm's top stay in the payload, and since N5c2 a union generic over a root is a type
  of its own in the checker and `unique_shape` (`comptime.rs` does not read roots yet); a dependent claim or a claim below the top keeps
  the union structural. One AST predicate for all three is still the better fix.
- **`Key3?` with `Key3 = Plain | Json` (two unions of the same arms) spells both out as `Num | Txt | None`** (T3, until N7a's
  `Option<Key3>`): a `Key3` passed through it loses which arm it was; reading it back as a `Key3` is refused as ambiguous
  (`union-arm-entry:several`), so no wrong value, but the information is gone.
- **A written set the lookup gives a named union is read per arm by the operator placement** unless an arm names the union
  (`StrOrInt.(Str | Int)`): `fn to_str(x: Str | Int)` beside `type StrOrInt = Str | Int` is refused although `x` is a `StrOrInt`
  (a false refusal; `unique_shape.rs` runs before the checker's lookup).

### 0cr — Left by N5c1, `Mut` on a union value (2026-12-06)

- **`if t is Mut A a { add(a.xs, 5) }` over an owned local that is not `Mut`** (owner N13a2; predates N5c1, legacy unions too:
  `let t = take(true)` with `-> Mut A | Int | None`): the binding is `match &t { … }`, and rustc refuses the write behind `&`. Loud.
- **A narrowed `Good List<Mut P>` on Rust** (owner N13a2): since N6a2 lifted `union-tag-payload:mut-below-top`, `fn total(v: Good
  List<Mut P> | Bad Str) { if v is Good { for p in v { … } } }` checks, runs on Kotlin and fails rustc (`E0596`: the narrowed binding is a
  `&` of the union, `iter_mut` needs `&mut`); the plain `List<Mut P>` twin runs on both. Pinned `BACKENDS: kotlin` in
  `run/named_unions/unwrap_mut.sv`.
- **A function type's result that would be lifted** (`() -> Int` where `() -> Number` is wanted) is accepted by the checker for a named fn
  (a lambda is coerced at its body); the toolchains refuse the named one. Loud. Left by N6c (a result that needs a lift is compared
  by `no_rebuild` where a lambda's inferred type is, which broke `h4(a, (y) -> Out copy(y))`); unassigned.
- **`run/regressions/the_defect_round_of_2026_09_25.sv#unions_of_borrows`** (both backends) is `union-set:none` for the written
  `Mut A | Mut B` (N5c3: declare `type MAB = Mut A | Mut B`); a red the N5c3 count of seven did not include. Owner N5c3's follow-up.
- **`rs-opt-borrow:mut-copy` is reachable again** (owner N13a2): the checker no longer refuses an owned copy of a
  narrowed union of declared `Mut` arms (`fate-derived-readonly:shares-fate` read `Mut A | Mut B`, which N5c3 removed), so
  `emit/unions/over.sv#an_owned_copy_of_the_narrowed_subject_is_refused` pins Rust's refusal (`let v = u` after `bump(u) over
  MPQ else { return }`, then `v` written); Kotlin runs it. `rs-mut-field:copied-binding` still has no union test.
- **A generic union with a `Mut` arm over a variable** (`type Three<T> = Gen Mut T | IsA A`) lent where its variable is bound
  has no Rust test since N5c3 removed `Mut Three<T>`; N13a2 re-checks `rs-opt-borrow:cannot-lend` against the declared form.

### 0dw — Left by N17e's first part (2027-01-08)

- **A fn-typed value's call is not judged by `[call-over-leaf]`** (`select_overload` only): `f(v) over *`
  where `f` is a parameter of fn type taking all of `V` is accepted.
- *(N17d-2 built the tag argument under an expected one-arm element and the borrowed one-arm value into its union:
  COMPLETED.md, 2027-01-10.)*

### 0eb — Left by N17f slice 4 (2027-01-17)

- **A call on a union picks an overload on a smaller declared union and fails to convert**: with `type AB = A | B`,
  `type AnyABC = A | B | C`, `fn AB.f(x: AB) -> Int`, `fn AnyABC.f(x: AnyABC) -> Str` and `abc() -> AnyABC`, `f(abc())` is `the C arm of
  AnyABC has no arm of AB to go into` (union-arm-entry:no-arm) rather than `f(AnyABC)`, the exact candidate. Found while
  rewriting `conversions/retype_expected.sv`; not caused by slice 4 (it changes no selection).

### 0ea — Left by N17f slice 3, `Option` as a named union (2027-01-16)

- **`is Int` before `is Count` in a `when` over `type U = Int | Count Int` is refused** ("this `when` branch matches no
  remaining union arm" on the `is Count` branch): `is Int` matches the `Count Int` arm too ([union-tag-test]), so it takes
  both; with `is Count` first both branches are accepted, and `if u is Int` narrows neither side. The rule works as written;
  the message could say that the earlier type test already took the tagged arm.
- **A narrowed `Mut` field of an optional ends its narrowing at a write**: with `struct S canbe Mut { f: Int? }`, `if s.f is Int
  { s.f++  return s.f }` is `expected return type Int, found Int?` (also at e20e692b7).

### 0dz — Left by N17f slice 2, narrowed views (2027-01-14)

- **A view's root is the variable's name**, not its local id: a shadowing `let` of the same name inside the narrowed
  scope would print (and match in `type!`) as the inner variable. Ranking does not read the root.

### 0dy — Left by N17f slice 1, `?|` marked arms (2027-01-12)

- **Unreachable prefix-`?` spellings**: the parser builds a `Type::Marked` only as a later arm of a declaration's arm list,
  yet `print.rs`'s lone-`Marked` branch and `Type`'s `Display` still write `?T`, and `ceiling.rs` (`declares_marks`, the
  lone-alias `Type::Marked` cases) and `ast.rs`'s `alias_is_union` still accept a lone marked alias. Remove them (or assert)
  with the next package that touches those readers. `check.rs`'s `validate_type` already asserts in debug builds.
- **`paren_is_whole_alias` counts `<` and `>` as generic brackets**: if type positions ever hold a comparison, a tuple comma
  after it would be missed.

### 0dx — Left by N17d-2 (2027-01-10)

- **A lambda whose thrown row is inferred, called inside a `try`, is refused on Rust at emit** ("a throw outside a
  `try` in a fn that does not throw"; Kotlin runs it). Found building N17d-4; the same in a test body. Repro, with
  `quiet() [Throw<Quiet>]` declared: `fn main() [use] { let r = try { let f = () -> { quiet() }  f() } }` on
  `--backend rust`. The lambda's own `Throw` is missing from the IR type the Rust emitter reads
  (`fn_type_throws`) where the lambda is bound by `let` with no expected type.
- **An expected type binds only where it gives a union to enter** (`binds_a_union`): an argument hint (a tuple, a
  nested call, a tag's payload call) is passed only when the type the expected type binds holds a union, a one-arm
  slot or an arm of one. Passing every hint (`Ok(copy(buf))` with `Bytes`, `good(Mut List(0))` with a claimed union,
  `Pos(Num 3)` in the call form) recorded a second conversion at the argument (`drop_mut(drop_mut(…))`,
  `Num(Num(3))`) or refused a program; the narrow rule keeps every existing program's output (compare-generated). The
  double conversion is the defect behind it (a call checked against an expected type records a conversion at its own
  span that the argument's pairing records again); found, not fixed.
### 0du — Left by N17c (2027-01-06)

- **`add(xs, r)` for an `xs` of the wider row** (`List<Result<Int, ParseError | IoError>>` and an `r: Result<Int,
  ParseError>`): `call-resolve:no-overload`; the bare `T` bound by `xs` does not take `r` widened. N17c tried allowing
  `row_widening` against the bound `T` in `select_among_typed`'s first pass and the call was still refused earlier;
  not located. Loud.
- **DECISION: a narrowed arm whose tag the outer union also carries** (`r: Result.Err Str` returned into
  `Result<Result<Int, Str>, Int>`) enters the outer `Err` arm by its tag and is refused (`type-union:no-arm`: `Str` is
  no `Int`); only the `Ok` arm holds it. Options: (a) as now, the tag decides, and the program writes `Ok r`; (b) the arm
  that holds the value wins when the tag's arm cannot. Recommendation (a): a tag the reader sees should not change
  meaning by payload type. Check data `named_unions/lift_layers_more.sv`.
- **A join of `Good(Bad 1)` and `X` into `type Mark = Good Inner | X`** (`type Inner = Bad Int | Fine Str`) is refused at
  the join ("no union in scope holds them all") even in return position, where `Ok 1`/`Err Empty` joins work because a
  generic union holds them. Loud; predates N17c.
- **`is Disjoint(a)` on tagged writable projections and `to_set` over tagged `Mut` elements** still add a `no-fit`
  beside what the plain twin reports (`Good Mut P in es` is no `Mut P in es` for the implicit `disjoint`); both loud.
- **A written set of tags over `Mut` or linear payloads that no union holds** is `union-set:cannot-infer` where the
  plain set is `union-set:none`; loud.

### 0cs — Left by N5c2, projection and dependent arms (2026-12-06)

Each is loud: a tagged program refused where its plain twin is accepted, or refused with another id. Every repro declares
`type Verdict<T> = Good T | Bad T`; the plain twin drops the tags.
- **`is Disjoint(a)` on a tagged value, and `to_set` over tagged `Mut` elements,** add `implicit-resolve:no-fit` beside what the plain
  twin reports (left loud by the named-unions design record 6b-3; N6c did not take it; unassigned).
- **A written set of tags over `Mut` or linear payloads that no union holds** (`fn f(xs: Mut List<Good Str | Bad Int>)` beside
  `Verdict<T>`, whose arms take one `T`) is `union-set:cannot-infer` where the plain set is `union-set:none` (N6c did not take it; unassigned).
- **A tagged borrow of a local returned** (the named-unions design record 6b-3 probe t7, `return Good(get(xs, 0) ?: unreachable!())` of a local `xs`
  from a fn whose result names a parameter's slot) is `fn-syntax:return-mismatch` and `proj-infer:local-borrow` where the plain twin
  is `proj-consume:moved`.
- **A union over a root has no `eq`**: `a == b` over two `Text(xs)` is `call-resolve:no-overload`, as for any named union without
  `by auto/`, where the inferred mixed value (`Str in xs | Str`) compares as the value it holds (owner N9d; `by auto/` on tagged unions
  is built since N8c, but not tried on a union over a root).
- **A lambda capturing a projection escapes its root** (predates N5c2, plain and tagged alike): `struct Probe { f: () -> Int }`,
  `fn captured() -> Probe { let local = List("q"); let t = get(local, 0) ?: unreachable!(); return Probe { f: () -> size(t) } }` is
  accepted; rustc refuses it (E0515, E0597) and Kotlin runs it. The checker should refuse it as `proj-infer:local-borrow` (owner: the
  projections lane, unscheduled).
- **deduce.rs's `names_rooted_union` matches a union over a root by bare name** across every module (the checker's resolves the
  reference): a same-named root-generic union in another module would make a struct field a borrow for the deductions only. Fold it
  into the one AST predicate of 0cp's "three readings".

### 0ct — Left by N6a1, lifting, joins and widening in a ceiling (2026-12-07)

- **`::` on a literal is refused** (left by N6a1b, narrowed by N11a): `conv("y" ::)` and `"y" :: Lit1` for `type Lit1 = "x" | "y" | Fst Int | Snd Int`
  are refused (`no matching overload`, `qual-retype:no-conversion`: the literal is typed `Str`). N11a made them unnecessary: a bare
  `conv("y")` is accepted, since a literal is its own subset and no lift. Whether `::` on a literal should also pick the literal arm
  is a language call (the user's); the recommendation is to leave it refused.
- **A kept union parameter assigned to an owned local** (`fn same(x: Any3) -> Int { let w: Any3 = A { n: 0 }; w = x; return 1 }`) emits
  `w = x.clone()` of the borrowed `Union3<&A, &B, &C>` on Rust: rustc refuses (E0308), Kotlin runs. Predates N6a1 (the same for one
  type); a subset widening into it is the same shape. Loud. Owner N13a1 (kept unions on Rust).
- **Joins the model gives no ceiling yet** stay structural: a join with `None` (`None` and `Owned x` still need `::` into `Text(xs)?`),
  a `Mut`, a claim, a literal or a type variable among the branch types (owners N7a for `None`, N17a for claims).

- **Early returns on row arms do not narrow what is left** (left by N14e). In `fn show(r: Outcome<Long, Slow | Gone>)`,
  `if r is Slow { return … }` then `if r is Gone { return … }` leaves `r` typed `Outcome<Long, Gone | Slow>`, not `Done Long`
  (`type?(r)`), so `"done ${r}"` after them has no text form; a `when` over the three arms works
  (`run/named_unions/propagate.sv`).
- **A bare `::` argument fits any union parameter in selection** (left by N14e): `g(e ::)` for `fn g(n: Number)` and `e` a
  narrowed `FsError` is selected, then refused (`union-arm-entry:no-arm`); beside `to_str(FsError)` the call `to_str(e ::)` was
  ambiguous with `to_str(Number)` (std's `fs.sv` doc example now writes `to_str(e)`, a lift). Selection should test
  `converts_by_arms` before counting the candidate.
- **A whole-union candidate that cannot take the union still decides the diagnostic** (left by N14e): with `Number`'s `to_str`
  in std, `to_str(u)` for `u: Good Int | Bad Int` is `type-widen:explicit` naming `Number` (and its `::` remedy cannot work:
  two arms into one), where `type-union:no-whole` naming `over` would help; `println(r)` for `r: Result<Int, Int>` says "the
  `to_str` in scope is `(Number) -> Str`" (`implicit-resolve:no-fit`). Diagnostics only; nothing is accepted.
- **`salvo fmt` moves a comment written between a union's arms inside parentheses** after the declaration (left by N14e; a declaration's arm list without parentheses keeps them since N19): `type AV = ( // a\n S
  Str // b\n | N Str )` prints the arms bare with the two comments below it, so a doc comment on an arm does not survive a
  format and a file holding one is not its own print (`print_tests`). The aws generator writes the arms' descriptions in the
  union's doc comment instead.

### 0dg — Left by N11b, `Other` as a tag (2026-12-25)

- **A named union in a Rust host position** is refused, `rs-platform-factory:named-like-type` (its factories would be named like the
  type), for any named union of several runtime arms (`type Shape = Circle | Square`, and `"a" | Other Str | Valid Str`); a literal
  union of one runtime arm crosses as its base. The open-arm-beside-a-tag program of `run/platform/boundary.sv` is Kotlin-only
  until the factories get a name of their own (N15a, host positions of named unions).

### 0de — Left by N10a and error traces, `Throw` on both backends (2026-12-21, 2027-03)

- **Rust: a `break` or `continue` inside a `try` body does not compile** (found by K1, 2027-03): the `try` is a labelled block and rustc
  refuses an unlabelled `break` or `continue` through one (E0695). Repro: `for i in List(0, 1, 2) { let r = try { if i == 1 { continue }; check(i) }; … }`,
  pinned for Kotlin by `run/throwing/kotlin_returns.sv#break_and_continue_inside_a_try` (`BACKENDS: kotlin`); the fix is to label the loop and emit
  `continue 'loopN`. Remove the mark when it lands.
- **Rust: a list of throwing fn values written by name does not compile** (found by K1, 2027-03): `List(ok_step, bad_step)` with
  `fn ok_step() [Throw<Str>] -> None` and the list typed `List<() [Throw<Str>] -> None>` becomes closures answering the bare value, so rustc
  reports E0308 (`expected Arc<dyn Fn() -> ControlFlow<String>>, found closure`). Pinned for Kotlin by
  `run/throwing/kotlin_returns.sv#a_throwing_fn_value_called_from_a_for_variable` (`BACKENDS: kotlin`); remove the mark when it lands.
- **Kotlin: a lambda or fn value filling a throwing slot elsewhere than a call argument, a `let` with a written type, a `return` or a body's
  value** (a struct field, an element of a list literal, an assignment, the branch of an `if` or `when` that is itself the argument) takes its `Try` from its own type, so a value that throws nothing
  fails kotlinc where the slot throws. Loud, never wrong code; the slot would be passed down as `slot_expr` does for the contexts above.
- **A row-generic function cannot pass its fn value on to another row-generic function** (found by error traces T2, 2026-12-21):
  `fn outer<T, ...E>(f: () [Throw<...E>] -> T) [Throw<...E>] -> T => f { return inner(f) }`, with `inner` of the same signature, is
  `call-resolve:no-overload` (`no matching overload for inner(() [Throw<E>] -> T)`); `inner(() -> f())` checks. Loud.
- **`try` over a call answering a projection is an internal error** (found by error traces T2, 2026-12-21):
  `fn pick(xs: List<Str>) [Throw<Str>] -> Str in xs => xs { … }` then `let r = try { pick(xs) }` reports "the type of `r`
  (Result<Str in xs, Str>) names the root `xs`, which its fate links do not reach". Loud.
- **Kotlin: a primitive-specialised answer for a throwing function** (user, Hard stop 1, 2026-12-20): `salvo.Try<Int, M>` boxes its `Int` through the
  `Any?`; a `ContinueInt`-style specialisation would remove the box for a hot primitive-returning throwing function that the JIT does not inline
  (E0: 7x of the exception shape without inlining, 2.3x with it; the real generated loop 3.5x without inlining, 1.0x with it). Build it only if such a loop shows up.
- **Platform functions that throw** (user, Q-G (b), 2026-12-20; (a) was chosen "for now, rethink if it bites"): a `platform fn` or `intrinsic fn` may declare no effect, so a host
  function reports failure by returning a `Result` it builds, which has no trace, and the trace of a failure from the host starts at the Salvo call that turns it into a throw
  (`read(p) ?: throw(_)`). Repro: `platform fn host_fail() [Throw<Str>] -> Int` is refused ("may not declare effects: its body is host code"). Allowing it would let a host file
  return `ControlFlow<Thrown<M>, T>` (Rust) or a `salvo.Try` (Kotlin) through helpers (`Thrown::new(m)`, `salvo.Thrown(m, …)`) and add a host ABI shape; nothing in std uses it.
  Rethink if a host function's failure needs its own place in a trace.
- **Rust: a lambda that throws nothing in a list of throwing fn values does not compile** (found by error traces T5, 2026-12-22): `let fs: List<() [Throw<Str>] -> None> = List(() -> { })` then `for f in fs { let _r = try { f() } }` fails rustc (E0308, `expected ControlFlow<Thrown<String>>, found ()`: the lambda is emitted answering the bare
  value in the list literal's argument); Kotlin runs it. Same family as the list-of-named-fns item above.
- **A lambda's inferred return type is not converted to the `Result` it is passed as** (found by error traces T6, 2026-12-22): `apply((n) -> { if n < 0 { return Err "x" }; Ok n }, 1)`
  with `fn apply(f: (Int) -> Result<Int, Str>, n: Int) -> Result<Int, Str>` fails rustc on Rust (E0308: the block's final `Ok n` is emitted as the bare `n`), and `apply((n) -> Err "x", 1)`
  emits the lambda returning `String`. A lambda that writes its `Result` out with a typed local (`let r: Result<Int, Str> = Ok n` then `r`) works; `run/error_trace/returned.sv` does so.
- **The `CarryTrace` rebuild with no `Err` narrowing behind it is untested** (error traces T3b, `ir/trace.rs` `pass_expr`): the builder wraps a read of a narrowed `Result`
  in `CarryTrace` with the narrowing's local as the provisional source, and `bind_traces` removes the node (`None => *e = *value`) when no narrowing selecting `Err` binds a
  trace, and for a `Place` source. No program in `run/error_trace/narrowed_err.sv` reaches those two arms, so they have no test; they are the safe fallback (a trace-less
  rebuild, never a wrong trace). Add a case if a justification other than the five `bind_traces` decodes ever narrows a `Result` to `Err`.
- **Three edges of the trace binding that no program reaches today** (error traces T1, 2026-12-21; none reproduced, each a place a future change could expose): (1) a write to a
  narrowed `Result`'s place through anything but an assignment or a `Mut` argument (a handler's state, a closure that writes it) does not end the narrowing's say in
  `ir/trace.rs`, so a later `cause = r` could read the old binding; (2) a `Result` narrowed by a justification other than `Arm`, `Test`, `Cond`, `After` or `Held` (a claim, a
  loop value) selects no arm, so its `cause` stays a place read and its `?: throw(_)` becomes a fresh throw; none narrows a `Result` to `Err` today; (3) a call the checker
  synthesizes through a path not recorded in `Checked::throw_calls` would have no element (a `for`'s `next` and an interpolated `to_str` are covered).
- **A push past the trace cap is O(64)** (reviewer suggestion in T2, kept as planned): the Rust runtime's `Trace::push` beyond 64 elements rebuilds the outer 47 over the shared
  innermost 16, and Kotlin's `tracePush` does the same, so a recursion deeper than 64 pays 47 node allocations per call on the failure path. Repro: a 10^5-deep recursion that
  throws at the bottom (`run/error_trace/deep_recursion.sv` is 10^4). An O(1) push would keep a ring of the outer 47 in a node with a start index; build it if a deep failing
  recursion shows in a profile.

### 0dd — Left by N9c, the `Result` sweep outside run data (2026-12-19)

- **Left for N10b's second slice** (general-qualifier uses of `Ok`; the `try` programs are done): `check/subject/subject.sv` (`Ok Filled Box`), `qualifiers/qualifiers.sv`, `syntax/spacing.sv`,
  `places/write_field_state.sv`, `over/parts.sv`, `unique_shape/union_homes.sv` (`Good T | Ok T`), print and corpus syntax samples.
  Files that declare their own `qualifier Ok/Err` stay as they are.
- **Old `Ok`/`Err` provenance forms in prose** (N17c did the pages' qualifier examples): LANGUAGE_SPEC.md still
  describes `Ok`/`Err` as qualifiers in a few rules (`[ctor-sugar]` near the `Ok(value)` splice, `[qual-group]`'s
  lowering), and `docs/language/Data-and-Types.md`, `Effects-and-Handlers.md` and both BACKEND_SPECs were checked and
  hold only valid tag forms (`Ok Int | Err Str`). Owner: unassigned.

- **A loop value joining an `Ok(n)` claim with a `Result` value is emitted wrongly** (found by N9d; loud on Kotlin, a kotlinc type error):
  `let v: Result<Int, Str> = while n < 3 { if n == 2 { break Ok(n) }; n++; failed("x") } else { failed("e") }` with `fn failed(w: Str) ->
  Result<Int, Str>` joins `+Ok Int` and `Result<Int, Str>` into `Union3<Int, Str, Int>` and assigns a `Union3` to the `Union2` loop
  variable. The emit and golden programs write `done(n)` instead. Owner: N10b (the claim goes there) or N12.

### 0db — Left by N8d, ranking and the stamp selector (2026-12-17)

- **An unknown argument at a parameter with a dependent claim is reported again by the call**: `written_union(a, b, nope)` for
  `x: ByA Idx(a.str) Int | ByB Idx(b.str) Int` gives the unknown name and `call-resolve:no-overload` for `written_union(…, ?)`
  ([type-unknown-lenient] holds elsewhere). Since N8d a tag argument the parameter's type refuses (`ByA 3` there) reaches the call
  as such an unknown argument, so `check/flow/joins.sv` annotates both errors. Loud; no owner.

### 0ds — Left by the recursive-union crash fix (2026-12-31)

- A written subset of a union that names itself in the arm written is `union-set:none`: with `type W = Arr List<W> | Text Str
  | Nothing`, `let y: W.(Arr List<W> | Nothing) = Nothing` is refused ("no union in scope has the arms"), where `V.(Arr2
  List<Int> | Nothing2)` of a union that does not name itself is accepted. The value a join gives (`if c { Arr(List<W>()) }
  else { Nothing }`) is that subset and works; only the spelling is refused, so `type?` of it cannot be annotated. Loud; found
  by the same fix, not looked into.

### 0dt — Left by N17d, the demo's JSON TODOs (2027-01-01)

- **Confirm: a function declared for a unit arm wins over the tag's answer in an `over` leaf.** Built so (review finding):
  with `fn to_str(n: Json.Null) -> Str { "null" }` in scope, `to_str(j) over *` calls it for `Null` rather than answering
  `"Null"`; the forty-eighth batch said the leaf is answered "with no call" and did not say whether a declared function wins.
  The alternative is to answer always, which would silently skip the declared function.
- **The demo's `json.sv:183` is the demo's own**: `next_str` answers `Ok Json`, so `key` is a `Json`, and `put` over a
  `Map<Str, Json>` wants a `Str`. With `next_str` answering `Ok Json.Str`, `put(map, key, value)` reads `key` as its `Str` (check
  data `named_unions/demo_json.sv`).

### 0dr — Not built from Q58: a candidate whose own implicit only it answers (2026-12-31)

- Q58 (a) lets a function declared for a type fill an implicit for that type, from inside its own body. Built where the function
  takes no implicits of its own (a recursive union's `to_str`, `eq`, `by auto/`; check data `named_unions/recursive_self_fill.sv`).
  A candidate whose own implicit needs itself at the same type (`fn show(x: Foo, ?show: (Foo) -> Str)` filling `shout`'s
  `?show`) is still `implicit-resolve:no-fit` "needs itself there, a cycle": tying that knot needs a self-referential fill
  (`ImplicitArg::Resolved::nested` pointing back at itself) that neither emitter builds. Whether Q58 covers this case is for
  the user to confirm before it is built.

### 0dm — Left by N17b-3 S4a: `qual-retype:arms-merge` has no test (2026-12-31)

- A re-typing that merges two arms by dropping a claim (`o :: Good` on `Good Surname Person | Good Person`) was its only test, and
  that set is no longer writable: two arms of one type that differ only by claims need tags, and a written set of claimed arms needs
  a declaration of them [union-claim-arm]. The diagnostic (`messages.rs`, LANGUAGE_SPEC [qual-retype]) may now be reachable only
  through a free union, none of which carries claims yet. Still open after S9 (the variant is gone; the check
  reads `mk_union`'s anonymous set): prove it unreachable and remove it, or write the free-union test.

### 0dl — Left by N13b: Rust lends of unions holding `Mut` below an arm (2026-12-31)

(A binding of a `List<Mut P>` or a struct field of the enum shape handed to a writer: fixed, COMPLETED.md 2026-12-31 "A binding
of a value holding `Mut` elements is the place".)

- **Loud on Rust: an optional holding `Mut` elements written through its narrowed arm** (`fn f(o: List<Mut P>?) { if o is
  List<Mut P> { for p in o { p.n += 1 } } }`, and the same on a local) is `rs-mut-field:shared-borrow`: the arm of an optional
  is bound by `as_ref().unwrap()`; Kotlin runs it. Needs the arm bound from `as_mut()` when the walk writes.

Owner: unassigned (Rust backend).

### 0cz — Left by N8a, rows and free unions (2026-12-13)

- **A function generic over a row that adds members to it** (`fn timed<T, ...E>(r: Result<T, ...E>) -> Result<T, ...E | Timeout>`) is
  generated on both backends since N13c: Rust rebuilds the nested row at the call (`rs-row-grow`). Left: a call whose result still holds
  the row variable (a generic body that calls a growing fn and tests or returns the result) is refused on Rust, `rs-row-grow:open`; the
  fix is to carry the row's members as a value or stamp the generic per member set (a proposal for N13d: a stamped copy per distinct row binding).
- **A row-generic call with a row of no types cannot infer the row**: `same(r)` with `r: Outcome<Int>` (a one-arm subset) is
  `call-resolve:cannot-infer` for `E`. N8c tried binding `E` to no types: the checker then accepts it, but the one-arm subset is its
  payload at run time (`Int`) while the generic body takes the whole union (`Union2<T, E>`), and rustc and kotlinc refuse the call.
  Needs a boundary conversion (the payload wrapped into the arm going in, read out coming back); same owner.
- **Joining two instances of one union** (`if c { narrow(1) } else { wide(2) }` over `Outcome<Int, A>` and `Outcome<Int, A | B>`)
  reports `a union holds one payload type per tag` and a generic `add(xs, r ::)` into a `List` of the wider instance is
  `call-resolve:no-overload` (as for two named unions): a rebuild at a join or a generic parameter is not built. Loud; no owner.
- **On Kotlin (N14c):** a row that grows in a signature or a local is generated (a free union is its member's own object, so the body
  rebuilds nothing; `Gate::growing_rows`). A row of no types is still not inferred at a row-generic call on
  Kotlin: the one-arm subset is its payload (`Int`) while the generic body takes the whole `Outcome<T, E>` class, so the call needs the
  payload wrapped into the arm going in and read out coming back (and the checker bound `E` to no types, which Rust cannot spell yet).
  Owner: the package that builds the Rust call-boundary conversion.
- **Std names taken as tags**: `NotFound`, `Missing`, `End` are std types or claims, so a test union cannot declare them as
  tags (`union-decl:tag-taken`). (`Other` is a tag since N11b.)
- **A project type named like one of std's payload-less tags makes std fail to check** (found by error traces T2, 2026-12-21): a tag is
  told apart by its written name across the program, so a project `struct End` takes the name from `std/stream`'s `Read` tag `End`
  and every program reports "the standard library does not check with this program". Loud, and against std being a fixed point.
  std's `ErrorTraceElementKind` writes its tags self-qualified (`ErrorTraceElementKind.Thrown`), which is immune; the other std unit
  tags (`End`, `Busy`, `Unknown`, `Retire`, …) are not. Fixed for good when tags are keyed by their union; until then, std's unit tags
  could all be written self-qualified.

### 0do — Left by N14f-2c, a one-arm subset is its union at run time (2026-12-31)

All are loud (a refusal or a toolchain error) unless marked; none is silently wrong.

- **Transitional: `Ty::tagged_arm` excludes four cases (user, 42nd batch (49)).** `Option`'s `Some`, a payload-less arm, a row arm, and a
  union whose other arms are all empty rows stay their payload at run time. Each is lifted when the emitters spell that arm as a
  union value (a payload-less arm has no field to unwrap; a row arm's payload is a type variable). LANGUAGE_SPEC `[union-unwrap]`
  states the list.
- **A one-arm subset of a union with a literal arm stays its payload, and that payload's type reaches the emitters unspelled.**
  `type Mixed = "x" | "y" | Fst Int | Snd Int`, `fn fst(n: Int) [] -> Mixed.Fst { return n }`: rustc sees `-> Mixed.Fst`, kotlinc
  `unresolved reference 'Mixed'` (present before 2c). The literals collapse into one base arm at run time, so a declared position is
  no runtime position; `Ty::tagged_arm` excludes such a union (a fifth exclusion) until the arm nodes carry
  `literal::runtime_arm`'s position. Found by the 2c-iii review, which predicted the swap (`Fst` read back as `Snd`) the exclusion prevents.
- **A one-arm subset in a message or host signature is refused** (`union-wire:subset-not-yet`, N15a owns it). The representation is now
  the union's, so N15a's job is the decode check (the tag must be the arm's), not a new form.
- **A one-arm param whose payload is itself a union is refused** ("fits only arm by arm"; also before 2c). **A tag does not wrap a
  payload union** (`Wide.Good 5`; see 0dn).
- **Covariant `List<one-arm>` into `List<union>` is not built**, and `List(a)` never takes the expected element type, so a
  `List<Text.Plain>` is built element by element.
- **A fn arm of any union on Rust (`Arc`) and a user tag named `Idle` (collides with std: `is Idle` never succeeds)** are older defects found
  while writing the run cases.
- **Possible, unconfirmed:** `takes_payload` may misjudge a callee type parameter that shares a caller's name; a later
  `converts.insert` may overwrite a recorded `UnwrapArm`. No program found; look first if a double unwrap/wrap appears.
- **Rust trap text of an unwrap built by the pre-pass (`salvo-backend/src/arms.rs`) has an empty location.** Polish.

### 0dp — Left by N15a, subsets at the wire positions nothing checks (2026-12-31)

All are loud (`union-wire:subset-not-yet`, `kt-wire:generic-member-name`) or fail closed, none silently wrong. A host result, a hosted `Reply`,
`decode<T>` and a struct's or array's subset arguments are built (COMPLETED, N15a part 2).

- **A `Reply<Subset>` parameter of a message** is refused: the answer is decoded where the reply is awaited (`waitfor`, a task, a parked
  continuation), whose decoder is built from the erased payload type. It would take the allowance on those three nodes.
- **A subset as the argument of a named union (`Result<Ping | Pong, Str>`) or inside an arm's payload** is refused: a payload is read per arm
  (`Name::Arm(p)` on Rust, the arm's class on Kotlin), which an `Allow` over names does not describe. An `Allow::Arms(tag, payload allowance)` with the union's key would.
  A recursive struct through the argument is refused at the eight-deep limit.
- **At the host boundary, a subset inside a union's payload, and a subset of a union with no wire form,** are refused (the check reads arms by name through the wire's codecs).
- **A member that mentions a type variable is refused on Kotlin** (`kt-wire:generic-member-name`); Rust names it at the instantiation. (The nested-union naming divergence this item used to list did not reproduce.)
- **A one-arm subset of a transparent arm (`Number.Int`) is held as its payload and not tested on the wire.**
- **The decoder compares each arm's `__name_()` in turn** (a `String` per arm); a static name per arm would avoid the allocation.
- **Open defect (found by N15b, loud, present before it): a block lambda whose tail is a bare value, passed where a callee's variable no result
  observes is its return** (`fn run<T>(n: Int, f: (n: Int) -> T) -> Str`, `run(5, (n: Int) -> { let m = n + 0; m })`): Kotlin writes
  `fun(n: Int): Any { val m = …; m }` with no `return` and kotlinc refuses it ("missing return statement"); Rust runs it.
- **Open defect (found by N15b, loud, present before it): a lambda after a fn value that picks the second of two overloads is typed against
  nothing.** `then_int(f: (x: Int) -> Int, g: (x: Int) -> Int)` and `then_int(f: (x: Str) -> Str, g: (x: Str) -> Str)`: `then_int(ints, (x) -> x + 1)`
  checks, `then_int(strs, (x) -> "${x}!")` is `no matching overload for then_int((Str) -> Str, (?) -> Str)`.

### 0dn — Left by N14f-2b, 2c-i and 2c-ii, the IR carries every arm reading (2026-12-31)

What the rest of N14f-2c (one representation for a one-arm value) needs to know; the nodes are now live: since 2c-iii a one-arm value is its union at run time (§0do).

- **A narrowed name is the arm and its reads record the unwrap; a binding is the payload (built, 2c-ii).** `narrowed_local`
  already binds the narrowing at the type of the read (the checker's arm type, erased), so under 2c-iii's one representation it
  is the arm with no change here; a binding (`is Neg child`) is the payload, taken out by its `Stmt::Narrow`, with no conversion at
  its reads (`ir_union_tests`: one unwrap per read, none at a binding's).
- **The nodes are built and looked through (2c-i).** Every site that decides something about a read (`Expr::through_arm`, or the
  wrapper-peeling loops that now list both nodes) sees the read under an arm node; a walker that visits every node does not, since
  it reaches the read itself. 2c-iii, which makes the nodes do something, must revisit each `through_arm` site: where it looks
  through, the decision is about the payload's read, which is right for a move or a leak and has to be checked for a borrow of a
  tagged value. Since 2c-iii-a the nodes carry their own types (an unwrap the payload, a wrap the arm); they print alike until the representation flips. **Both emitters are blind to the nodes**: every
  emitter fn taking an `&Expr` starts with `let e = e.through_arm();` (Rust and Kotlin `ir_emit/`); 2c-iii
  removes them where the node must be rendered, and the decisions that then see a node (lent calls, `force_pos` keys,
  `bound_anchors`, a `DropMut` over a call) need the payload-aware rule.
- **Not built over a module `use`'s instance**: `build/decls.rs`'s face rename matches the instance read by value; an effect
  instance is never one arm, so no unwrap is recorded there.
- **A place read (`o.x`) and a call of a fn-valued local** lower their subject as a place, so no node is built there;
  2c-iii needs a place step that reads the payload of an arm (or the narrowed name bound as the payload's place).
- **A step's write-back (built, 2c-ii)** is a `WrapArm` at the step's `Key::STEP_BACK`: the old value is read through an unwrap, and
  the stepped payload is wrapped where it enters the arm the place holds (a narrowed local, or storage with no `step_writes`
  entry). Where the place reads narrowed, the storage write keeps the `step_writes` conversion (`WrapUnion` from the payload),
  which 2c-iii may simplify to the arm itself. A step used as a value is the arm in both paths (the narrowed path wraps its
  temporary, the plain path reads the place), so its consumer's recorded unwrap applies once. Since 2c-iii-a the step's temporaries and its operator nodes are typed as the payload (the plain path's
  `__old`, which holds the place's read, stays the arm). 2c-iii-b: `narrowed_local`'s re-narrowing decision (`same_repr(bound.ty, logical)`) must
  compare the stored arm with the union once the flip makes the two types differ.
- **Not checked by the builder**: an interpolation through the fn's own implicit `to_str`, a return and a struct literal's field;
  only the checker's `note_arm_slot` records those.
- **Open defect: a payload union is not wrapped where a tag constructs its arm.** `type IS = Int | Str`, `type Wide = Wrapped IS |
  Empty`, `fn g() -> Wide.Wrapped { return Wrapped(3) }`: Rust fails in rustc (`expected IS, found i32` at `return 3i32`), Kotlin
  with "a value of type `Int | Str` reached kotlin code generation". Loud, not silently wrong; binding the payload first
  (`let v: IS = 3`, `return Wrapped(v)`) works. Found building 2c-i; present before it.

### 0dm — Left by N14f-3, a narrowed name keeps its arm (2026-12-31)

All are loud (a refusal or a toolchain error), none silently wrong.

- **Open defect: a user `qualifier Ok<T> for T` breaks std.** The program is that one declaration plus a `main`: `salvo analyze` reports
  `union-decl:not-yet` for std's `Result` ("declared with `?` arms the type cannot hold") and 914 errors in std. Std's `Result` arms
  resolve `Ok` through the user's qualifier of the same name. A user name must not shadow std's inside std ([std-is-fixed-point]).
  Since std's `Result` has a `to_str`, a program that declares its own `qualifier Ok`, `qualifier Err` and `type Result` meets it at
  every interpolation; the run and emit cases that did were renamed (`Okay`, `Error`, `Outcome`).
- **A bare tag as a return type does not wrap a bare value.** `type Verdict = Good Int | Bad Str`, `fn mk(n: Int) [] -> Good Int { return n }`
  is `expected return type `Good Int`, found `Int``, though a bare value enters the one tagged arm of a union-typed result
  [union-lift]. Loud; write `return Good(n)`.
- **A `Copy` payload returned from a kept parameter after narrowing counts as a move.** `fn pass(v: Verdict) [] -> Int { if v is Good { return v } return 0 }`
  is "`v` is kept by default, but the body moves it": `v` is read as its `Int` there, and returning an `Int` copies. The checker's
  move record at the narrowed read does not look at the payload's `Copy`. Loud; write `=> !v` or `return copy(v)`.
- **Unwrapping a value of several arms that share a payload is not built** (`x :: -V.(A | B)` on a `V.(A Int | B Int)`,
  `x :: -V.*` on a whole union whose arms all hold an `Int`): `union-narrow:unwrap-several`. It needs a conversion step that reads
  each arm's payload (a `match` on Rust, a `when` on Kotlin); one arm is free today, since a one-arm subset is its payload at run time.
- **Open defect (found by N14f-2a): a template's bare tag is unknown when the stamping site declares a union of the same name.**
  `deriv.sv`: `export type Either<A, B> = Left A | Right B`, a comptime fn stamped by `deriv` writing `let e: Either<Int, Str> = Left 1`;
  `main.sv` declares its own `type Either<A, B> = Other A | Another B` and stamps it on a struct: `name-resolve:unknown-type-or-qualifier`
  for `Left`. Loud; writing the tag through its union (`Either.Left 1`) works. Tag lookup in a stamp is not read in the template's scope
  ([comptime-hygiene]).
- **A narrowed `Result<Int>` (an empty row) is a bare tag, not a subset.** `if r is Ok { takes(r) }` with `fn takes<E>(x: Result<Int,
  E>.Ok)` is `call-resolve:no-overload`, since the narrowed `r` is `Ok Int` with no ceiling to bind `E` from; the hole variables
  N14f-2a removed refused it too. A `let o: Result<Int> = Ok(1)` passes (`Result.Ok Int`, `E` bound to `Never`).
- **A group of a recursive union's arms does not resolve** (left by N14f-1): `fn k(x: Expr.(Lit | Neg))` for
  `type Expr = Lit Int | Neg Expr | Pos Expr` is `union-set:none`; `V.(A | B)` on a union that does not hold itself works, and so
  does `Expr.Neg` alone. Found writing `x :: -Expr.(Neg | Pos)`; the check data uses a non-recursive union for the group forms.
- **`type?()` of a value of a recursive union overflows a test thread's stack.** In `check_data` (whose threads have Rust's 2 MiB
  default), `type Expr = Lit Int | Neg Expr | Pos Expr` with `if e is Neg { let a = e :: Expr.Neg; type?(a) }` aborts the binary;
  `salvo analyze` on the same program prints the type. The annotation's comparison or printing recurses through the union; the
  check data avoids `type?` on `Expr` for it.
- **An `is Int n` arm after `is Count` on `Int | Count Int` leaves `n` unbound in the IR** (`main.sv: unresolved identifier n` at
  emission, both backends). `is Int` matches a `Count Int` arm too (a tag is transparent to a type test [union-tag-test]), so the
  test's arms and the binding's arm disagree. `is Int { … }` without a binding works.

### 0dh — Left by N14b and N14c, Kotlin free unions (2026-12)

- **Open defect, loud on both backends (found by N17b-2, present before it): a one-arm member whose payload is a union.**
  `type IS = Int | Str`, `type Wrap = W IS`, `Outcome<Int, Wrap | Timeout>`: Kotlin `kt-ir:unrenderable-type` (`Int | Str`),
  rustc E0308. Kotlin boxes only a one-arm member whose payload is not a union. Owner: unassigned.
- **Open defect, loud (found by N17b-2): `encode` of a `for` loop's element on Rust.** `for row in rows { encode(row) }` over a
  `List<Row>` passes `&row` where `salvo_encode` takes `&T` with `T: __Wire_`, so rustc reports E0277 (`&Row: __Wire_` is not
  satisfied); Kotlin runs it. Owner: unassigned (Rust backend).
- **A join of two one-arm unions of one tag and payload is their tag** (`if c { count(1) } else { other(1) }` is `Num Int`): a join
  spells named unions out (T3), so the two declarations meet as one tagged type. Loud downstream (the value lifts into neither `Count |
  Other` member, `union-arm-entry:several`), but a nominal join would name both; it belongs with the named join of T3.
- **`==` on a named union of one-arm unions** (`type Both = Count | Other`) resolves to std's `eq` over `Number` and is refused
  (`Both would be widened to Number`): such a union has no `eq` of its own until it derives one.
- **A throw row that grows** (`[Throw<A | ...E>]`) is still refused on Kotlin as on Rust (`union-row:grow-not-yet`): the signal's tag
  for the added members is not worked out.

### 0cy — Left by N7c and N14b, nested optionals (2026-12-12, updated 2026-12 by N14b)

The checker types nested optionals since N7c; Kotlin spells them since N14b ([kt-option-box]) and Rust since N13c (`Option<Option<T>>`). Built by N14b (shared, nested subjects only): an `is` that reaches
into the payload is a test per level (`nested_option_test`), a value entering a nested optional is lifted one `WrapOption` per level
(`lift_into_nested_option`, `option_levels`), and `Some` over a payload that may be `None` is a `Present` in the IR (`tagged`). What
is left:
- **A three-level check after an inner one is refused:** `x is Int` on an `Int???` once `is Some Some None` was tested is
  `is-union:no-arm-matches`.
- **An `is` test through three named-union tags is refused** (found by N24c): with `type Inner = Bad | Int`, `type Mid = Wrapped Inner |
  Other Str`, `type Top = Outer Mid | Plain Str`, `t is Outer Wrapped Bad` is `is-union:no-arm-matches`, where `when t { is Outer
  Wrapped Bad { … } … }` reaches all three levels (N24c's chain heads). `reach_through` (the `is` side) reaches one level of a named
  union; `chain_find` (the `when` side) goes to any depth. Give the `is` test the same chain.
- **`None?` (an `Option<None>`)**: `x is Some` and `x is Some None` on one are `is-union:no-arm-matches`; `x is None` works.
- **`Some None` as an operand** (left by N14d): an operator's operands are typed with no expected type, so `t == Some None` for a `t: Int???` reads `Some None` as a `None?` and is refused (`type-widen:explicit`, `None?` widened to `Int???`). Loud; `let s: Int??? = Some None` then `t == s` works. Typing an operand against the other operand's type would give it its level.
- **Fn values over nested optionals do not check**: passing `fn lift(x: Int?) -> Int??` where `(x: Int?) -> Int??` is expected is
  `expected (Int?) -> Int??, found (Int?) -> Int??`, and a generic `fn twice<T>(f: (x: T) -> T?, x: T)` at `T = Int?` is
  `call-resolve:no-overload`. Loud; the Kotlin spelling of such a fn value is untested.
- **Kotlin (N14b):** a generic call whose result Kotlin types from the expected type alone loses that inference under the `as Any?`
  read (`first_of(List<None>())` is a kotlinc "cannot infer `T`"; binding the argument first works). Loud. A `copy` of a boxing
  optional whose payload copies member by member is refused (`kt-option-box:unsupported`).
- **Kotlin host ABI (N14b):** a program's generic platform fn over a `T?` is refused at a call whose type argument may be `None`
  or is a type variable (a generic wrapper over it is refused even where every instance is safe), and a generic platform effect
  with a `T?` member is refused whole. A per-instantiation check would let more through.
- **Rust: `G 3` into `type Wide = G (IntOrStr?) | None`** (a tag over an optional of a named union, in a union with a `None` arm of its own, so a nested optional) builds the payload as `Some(3i32)` where `Some(Some(IntOrStr::Int(3)))` is wanted (rustc E0308; Kotlin runs it). The plain value `let b: IntOrStr?? = 3` and the same tag in a union with no `None` arm (`G (IntOrStr?) | Other Int`) are right on both. Loud. The lift to the nested optional counts the tag's arm payload as already converted (`lift_into_nested_option`), but the payload's `3` records `make_union[Int]` (a union of the one arm) where the optional of the union is wanted.
- **Flow joins over a nested optional give its declared type** whenever the paths differ.
- **Walkers that rebuild a type from its `union_view` with `Ty::union_of` flatten a nested optional**: grep `union_of(` over a
  `union_view`'s arms before trusting a nested type at the IR.
- **Member calls** (`CalleeKind::Member`) are not checked for a type variable their body holds under `?` (Rust only now).
- **`Ctx::option_vars` over-refuses** on Rust (Kotlin skips the refusals).
- **The wire** has no form for `Some None` (N15a); Kotlin's codecs of a nested optional are not built or tested.

### 0cx — Left by N7b, `?` arms (2026-12-11)

- **`arm-marked:borrowed`** (transitional): a pick over a named union borrowed from a container (`for e in xs` over `List<Either<Int, Str>>`)
  is refused, since the kept side of a borrowed subset is a claim-qualified union that no join unwraps; `copy(e) ?: d` works. A checker join, not emitter work: N13b (the Rust borrowed unions) left it; owner unassigned.
- **A `?.` whose link returns a plain value** (`c?.n` over `Fine Box ?| Oops Str`, `n: Int`) is `union-join:none` today: the result `Int` and the
  marked `Oops Str` share no ceiling. Whether the `Int` may lift into a marked tagged arm of the union (`?| Count Int`) or the join must be spelled
  is an open language question for the user (N8a's free unions are only row arguments and `Int` is no member, so they do not make `Int | Oops Str` a type).
- **A `when` head `is Bad Str`** on a `Bad (Str | Bool)` still reports `when-exhaustive:dead-branch` (the reach-through is built for `is` only); the `when` form needs the tag head first (`is Bad { … }`, then `is Str` inside).

### 0ci — Open defect: a duplicated assignment target evaluates its subscript twice (found 2026-12-05)

`x += e` and `place ::= L` are lowered by writing the target twice (`x = x + e`, `place = place ::
L`), on the ground that a place has nothing to evaluate twice ([op-compound]). A subscript does:

```salvo
fn at(i: Int) [Console] -> Int {
    println("index ${i}")
    return i
}
// `xs[at(0)] += 1` on an `Array<Int>` prints `index 0` twice (Rust, checked 2026-12-05).
```

An effectful or costly index runs twice, and an index that answers differently each time reads one
element and writes another. Found by package 3b's review (`xs[i] ::= Str` is now an assignment). The
fix is the lowering's: bind an index that is not a name or a literal first, as a pick root is bound
(`bind_pick_target`), or refuse one.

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

iter fn firsts(n: Int) -> Str {
    state Firsts { s = counts(n).at }
    return None
}

iter fn counts(n: Int) -> Int {
    state Counts { at = 0 }
    if at >= n { return None }
    at = at + 1
    return at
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
- **The `@whynot` message** is assembled by the IR from the doc template,
  a presentation question rather than a re-derivation (D3.3).
- **What the round trip still skips** [round-trip]: `for` (its calls are
  only marked in the typed dump), an operator whose operand widens
  [op-promote], qualified types other than `Mut T`; see 0av.

### 0bc — What the generic `NonEmpty` left (2026-10-30)

`NonEmpty` is one `qualifier NonEmpty<T canbe linear> for T` in
`std/core/nonempty`, refined in each type's body [qual-refn-type]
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
- A `std/core` signature edit still walks and builds everything (~720ms),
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

### 0ch — What unions and `over` left (built 2026-12-02 to 2026-12-03)

The union work is built: `over` with named part lists and the `f over P` function value ([call-over],
[call-over-cells], [over-fn-value]), the per-arm placement rule for operators on unions
([union-arm-home]), order-independent arm identity and stamps at an anonymous union
([comptime-union-flat] [comptime-union-identity] [comptime-union-anonymous]), warnings for possible
infinite recursion ([fn-recursion-same] [fn-recursion-cycle] [fn-recursion-always]), and three defects.
Its record is COMPLETED.md "Design record: unions and `over`" (the design, the user's decisions Q1 to
Q14, the review rounds, what each package built); `docs/language/Unions.md` describes the result, with
*(new)* on the parked design below. What is open:

**Left by the function-value form** (package 10, 2026-12-03):
- **`f over P` outside a call's argument** (`let h = f over Json | Str`, a default value) is refused,
  `call-over:fn-value-place`: write the lambda. Not designed further.
- **`over` on operators** (`a == b over …`) is refused: write `eq(a, b) over …`. Deferred, since an
  operator's own precedence would decide what `over` binds to.
- **A fn-valued argument checked before the argument that binds its slot's types**
  (`apply2(show over A | B, u)` with `apply2<T, R>(g: (v: T) -> R, x: T)`) is
  `call-over:fn-value-untyped` (the user, Q3). Checking fn-valued arguments after the arguments that
  bind their types would accept it, and would also close the lambda defect below ("A lambda checked
  before the argument that binds its slot is not checked at all").
- **A send through the form says two things**: `poke_with(u, bump over Int | Str)` with `bump` a send
  member reports `call-over:send` and, since a send consumes its argument and the slot keeps it,
  `call-over:fn-value-consumes` (one mistake, two diagnostics; the lambda written by hand says the same).
  Repro: `tests/check/over/fn_values.sv`, case `sends`.
- **An enclosing type variable spelled like the callee's**: a named argument's slot (an implicit's
  override) whose parameter type is a callee variable no argument bound, spelled like one of the
  enclosing fn's own (`T` in both), is typed against the enclosing `T` instead of refused
  (`check/over.rs` `mentions_unknown_var` tells them apart by name; the positional path, which knows
  the lead's generics, is exact). As an untyped lambda is there, so not wrong code: the call's own
  unification then refuses a mismatch.

**Found by the named part lists** (package 9, 2026-12-03):
- **One name may be two kinds of type in a module.** `struct Foo {}` beside `type Foo = Int | Str` (or
  beside `effects Foo = [Console]`) checks clean: each kind has its own collision key in
  `resolve.rs` `non_fn_names`, and which declaration a use means depends on the table read first
  ([type-name-shadow] handles only a `std/core` one). A part list is refused beside any of them
  (`mod-collision:part-list`); the types and effects among themselves are not.

**Left by the placement rule** (package 4, 2026-12-02):
- **The `==` refusal names the wrong remedy on a union.** `a == b` over `Str | Int` says "declare a
  `eq` for it, or ask for the structural one with `: …<self> by auto/` where the type is declared"
  (`call-resolve:no-overload`); for a union of other files' arms neither is possible. The remedy there
  is a named function passed explicitly, or (once built) `over`. Repro:
  `tests/check/unique_shape/union_homes.sv`, case `an_imported_named_union_carries_no_operator_by_auto`.
- **A fn value over a union, at a slot over the same union in another order, is not converted on
  Rust**: `fn to_str(s: A | B)` filling `println`'s `?to_str` for a `B | A` value calls
  `to_str(__a0_)` with the `Union2<&B, &A>` unconverted (rustc E0308; Kotlin runs). Passed **explicitly**
  (`println(c, to_str = show)` with `show(s: Int | Str)` and `c: "a" | Int`), it fails on both
  backends (rustc E0308; kotlinc "inapplicable candidate" for `::show`). Loud, not wrong. Repro: run
  data `functions/fn_values_over_union_parameters.sv`, case `a union parameter ordered differently`
  (Kotlin only until fixed; drop its `// BACKENDS: kotlin`), and the explicit form above. Package 2's
  `fn_value_adapter` covers the Kotlin implicit fill only.
- **A refused stamp's body is still checked** (one mistake, two diagnostics). `type Key = Json | Str
  : Eq<self> by auto/` with no `eq(Json, Json)` reports `union-arm-home:by-clause` and also the stamped
  body's `call-resolve:no-overload` for `eq(Num | Txt | Nul, …)` (`Json`'s component; the union's own
  `eq`, the old fallback, is a candidate nowhere now). Repro: drop `export fn eq(a: Json, b: Json)`
  from case `refused_where_an_arm_is_another_files` of `tests/check/unique_shape/union_homes.sv`.
  Fix: skip the body of a stamp `unique_shape` refused, as the checker skips a refused fn's uses.

**Left by the stamps at a union** (package 5, 2026-12-03):
- **A union written out over the declaration's own type parameter is not a stamp target**: `fn f<V>(a:
  V | Int, b: V | Int) -> Int by auto/cmp` is refused (`fn-by:generic-union`). Supporting it needs what a
  generic struct target has ([comptime-generic]): the implicits the copies call at `V`, written in the
  declaration. Repro: `tests/check/comptime/union_name.sv`, `over_generic`.

**Left by the recursion warnings** (package 11, 2026-12-03):
- **A stamp's arm label quotes badly.** A diagnostic in an arm's copy reads "in `eq` from `auto` for
  `A | B arm `A``: …" (the label `A | B arm `A`` inside the prefix's own backticks, and the union
  spelled out where it has a name); "for `U`'s arm `A`" was meant. `comptime.rs` builds the label
  (`format!("{} arm `{}`", …)`, twice) and `origin::render` wraps every label in backticks, some of
  which carry their own. Repro: `tests/check/functions/recursion.sv`, case `stamps`, with `-v`.
- **The unconditional-recursion warning has no notes**: diagnostics carry none, so it names the lines
  of the recursive calls in its text instead of a note at each.

**Left by the `over` checker** (package 7, 2026-12-03):
- **`salvo analyze` reports no IR builder error** (the builder's errors were never reported by the
  analyses, `ir/analyze.rs` `_build_errors`). Since package 8 lowers `over`, only an internal error
  (`call-over:no-plan`) or another refusal of the builder is unseen. Since package 7 the flow and linear
  checks also skip a declaration the builder could not build whole (`ir/gate.rs` `Checkable::check`, in
  a clean program too), so `salvo analyze` and the LSP say nothing at all of such a declaration, its flow
  and linear mistakes included, until it builds.

**Left by the `over` lowering** (package 8, 2026-12-03):
- **The copy budget** (`Span::COPY_ARMS` = 63 copies of a node, `COPY_DEPTH` = 5 levels): an `over` of
  more than 63 leaves is `call-over:too-many-cells` (`(*, *)` over two unions of eight arms is 64), and
  one nested deeper than three levels `call-over:too-deep`. Widening the copy numbering (its bits in
  `Span`) lifts both.
- **A test on a name after its narrowing binding is read reads that binding at the declared union's
  type** (both backends; hand-written `when`s too, so not `over`'s). After `let v = m` reads `m`
  narrowed to several arms, the IR binds the narrowing (`narrow m~4: Mut P | Mut Q = m`), and a later
  `when { m is P { … } … }` tests `read m~4` with the declared union's arm indices and type
  (`expr_subject` takes `flow_stored`'s type but the current binding's local): kotlinc "check for
  instance is always 'false'" (reported as an error, so `salvo run` stops), rustc E0308. Loud on both,
  never run. Reading the storage instead conflicts with the binding's
  live borrows on Rust; remapping the indices onto the binding's union is the likely fix. Repro: `struct
  P canbe Mut { n: Int }`, `struct Q canbe Mut { s: Str }`, `fn keep(v: Mut P | Mut Q) {}`, `fn show(p:
  P) -> Str`, and in `main`: `let m: Mut P | Mut Q | Int = Mut P { n: 1 }`, `if m is Int { return }`,
  `let v = m`, `keep(v)`, `println(when { m is P { show(m) } else { "?" } })`.
- **Two uses of one `Mut` narrowing fail rustc** (hand-written too): with `u: Mut P | Mut Q | Int` a
  kept parameter narrowed by `if u is Int { return }` (or `bump(u) over Mut P | Mut Q else { return }`),
  `let v = u`, `grow(v)`, `grow(u)` moves the narrowing's borrows into `v` and then reads them again:
  rustc E0382 (Kotlin runs, `v` and `u` one value). A `Mut` narrowing read twice after a `let` needs a
  reborrow, or `rs-opt-borrow:mut-copy` when `v` must own (it is when reassigned).

#### The parked union design (DISPATCH_OVER section 11, moved here when it retired)

Everything in this section is design from `UNION_DISPATCH.md` and `SUB_UNION_DISPATCH.md` that this work does not
build and does not contradict. It was copied into DISPATCH_OVER.md so those files could be deleted, and moved here, verbatim, when
that document retired; `Unions.md` keeps the pieces users would see as *(new)* drafts: which unions fit
where (11.5 6.1, 6.4 and 6.7), re-typing a union and what cannot be converted (11.5 6.4 and 6.5; the
collapse where the target type is written, 6.3, is built), tags that never meet (11.3), promotion at a call (11.4; answers P11) and two bare
type variables splitting a union (11.5 6.6). Common types and groups (11.2) have no section there. **Reading notes.** Section numbers inside the copied text (for example "section 7", "10.1",
"D21") refer to `UNION_DISPATCH.md` as it was, and are kept so the text stays as written; they do not refer to
DISPATCH_OVER. Where the copied text speaks of dispatching over every combination of arms, of stamped dispatch
functions, or of the common-type `eq` family, those parts were **rejected** (DISPATCH_OVER section 12, in COMPLETED.md's design record); `over` replaces them.
Where it speaks of groups by common type, this work compares arms exactly as they are.

##### 11.1 The earlier design's decisions (was UNION_DISPATCH.md section 2)

*Status: the union-type, qualifier, promotion and compile-time-function decisions are parked; the ones about
dispatch (D21, D20), `std`'s `eq` family and operators on named unions were superseded by DISPATCH_OVER sections 4 to 8 (COMPLETED.md's design record).*

The user's calls, 2026-11-27/28 (quoted where the wording matters).

**Union types**

- **D1 subtyping:** "Given union types U and V, we have U <: V iff for every arm u of U there is an
  arm v of V such that u <: v. A singular type is treated as a trivial union." Arms may be reordered,
  widened, and duplicated by qualifier; mutual subtypes need not be the same type.
- **D2 one type for `eq`:** "we will accept unions on any param so long as we can generalize all params
  to one of the param types", never to a third type that covers both. **D3:** on a tie, the first
  applicable argument's type.
- **D4** `A | B` and `B | A` are the same type; `?:` reads "the order in the declaration". (Inside type
  arguments, places and borrows this waits for the representation item.)
- **D6** containers stay invariant: no union subtyping inside type arguments.
- **Named unions stay structural** (2026-11-28, superseding the nominal design of revisions 7–9): a
  named union is an alias of its arms with a body of functions, as today, and two named unions of the
  same arms are one type. "If a user needs something nominal, they should wrap the union in a struct of
  their own." Explicit re-typing is allowed (`s = s :: Shape`).
- **Sub-union dispatch is deferred** (2026-11-28): reaching `f(Json)` from a `Json | Str` by dispatching
  over the largest sub-unions some candidate takes whole ("parts"), and grouping a union comparison the
  same way, are written up in SUB_UNION_DISPATCH.md (deleted; its content is 11.8 and 11.9 here) and are not this piece:
  "there is promise in this approach, but I also think we should defer it, largely because the
  rewrapping seems to require a copy()".
- **No collapse at dispatch:** "we shouldn't ever collapse a union, but rather rely on the per-arm
  dispatch … We will still happily drop qualifiers, so that Err Int can be given to f(Int). But we
  won't collapse unions anymore." Collapse happens where the target type is written: "explicit typing
  (like `let s: Str = u`) and retyping can safely collapse"; lambda returns follow function returns;
  for a branch "the join should collapse"; defaults collapse ("like a 'let'"); `throw` is a function and
  follows call rules. Literal unions keep collapsing.
- **Two bare variable arms** (`f<T, S>(x: T | S)` given `Str | Int`) are refused, asking for explicit
  type arguments: "We should always refuse to guess and force the user to specify."

**Qualifiers and tags**

- **Qualifiers select overloads; they do not steer dispatch:** "when there is an eq(Int, Int), then we're
  saying that the equality of ints doesn't depend on the tags … Qualifiers still play a role in overload
  selection, but not in dispatch."
- **`Ok !canbe Err`:** a common type keeps apart incompatible tags only, "reintroducing the `Ok !canbe
  Err` behavior rather than applying to all provenance qualifiers". std's union `hash` refuses unions
  whose arms do not split into common type groups.
- **Homes:** an unnamed union's operator may be declared in a file that is the home of every arm,
  including "the modules which define the qualifiers"; a single tagged variable (`Mine T`) gets its
  qualifier's home too.

**Dispatch**

- **D21 every combination of arms needs a function:** "there must be f(A, C), f(A, D), f(B, C), f(B,
  D)"; no `NoCase`. `f(Ok Json | Err ParseError, Ok Json)` needs `f(Err ParseError, Ok Json)` too.
- **D9 promotion:** within a class, also at function calls ("passing an int to a function with no int
  overloads can promote it to a long").
- **D20** dispatch functions are stamped as real functions ("really just auto-generated functions"),
  including in generic bodies. A linear operand consumed in one combination and kept in another is
  refused: "I want dispatches to compile in a predictable way".

**Compile-time functions**

- **Three forms:** `comptime fn` with a kind bound is a template, only available at compile time
  (through `by`); a plain `fn` with a kind-bounded type parameter is a callable generic ("the fn with
  the kind bound is a natural way of spelling a callable function"); a plain `fn` with bracketed
  constructs in its body replaces the unbounded `comptime fn`, "so that `comptime fn` always means
  something only available at compile time" (as Zig marks constructs, not functions). `std/core/auto`
  stays in core.
- **Callable forms resolve where they are written:** "callable comptime fns (of both types) are really
  just 'functions' with extra capabilities, and so it stands to reason that they should be stamped out
  into a single place which shares what it can 'see' with where the comptime version was written. This
  is how 'normal' functions work … if some module wants to expose an implementation of eq for its
  privately visible types, it will need to stamp out a version of a function and export it, or the
  target comptime function will need to expose implicit parameters which the caller can provide." An
  identity that depends on what a body happened to call is ruled out ("dependent upon things the user
  can't see"). Implicits per arm group use the existing `[...for …] { … }` form over
  `T.common_type_groups`.
- **`Union.name: Str?`**, `None` for a union written out ("we should have that in the comptime to be
  able to distinguish between anon vs named unions"; wanted "regardless of the rest"). With structural
  unions it is the alias the type was spelled with, for messages and generated text, never identity.

**Operators and std**

- **Operators are their functions' whole shape**, return type included.
- **std's `eq` family:** a callable `fn eq<T is Union>(a: T, b: T)` retiring `eq<T>(a: T?, b: T?)`; the
  user's pair `eq<T, S>(a: T, b: T | ...S, …)` and its mirror, `T` possibly a whole union; `limit == cap`
  with `cap: Positive Int | None` should work; `eq<T>(a: T, b: None)` and its mirror, and `eq(None,
  None)` always `true`; `std/core/result`'s `eq` over `Ok T | Err S` (the user's sketch). A union
  operator and an arm's operator that both apply stay ambiguous.
- **`None`:** `eq`, `hash`, `cmp`, not `to_str`; interpolating an optional stays refused.
- **Terms:** **common type** (`has_common_type`, `common_type`) and **common type group**. Joins are
  unchanged.

**Round 8's questions** (the agent's recommendations, adopted 2026-11-28 for the docs draft; the user
confirms or changes them when reviewing it)

- **Q1 and Q3** (named unions at run time; their `==`) are moot: named unions are structural. A named
  union compares as any union does (10.1), and declares an exact `eq` when it wants another.
- **Q2: the `None` functions are bounded to non-union kinds** and answer `false` without a test (10.1); a
  bare `T` compared with `None` in generic code is refused.
- **Q4: process:** no further whole-document review round; then the `docs/language/` draft for the
  user's review; then the build, a step at a time, with a focused review per step.

##### 11.2 Common types and groups (was UNION_DISPATCH.md section 3)

*Status: parked. This work compares arms exactly as they are and gives the user the grouping (`over`), so
common-type groups are not used by `over`, `eq` or `hash`.*

Two types (or two arms of unions) **have a common type** when:

- **their bases are equal**, counting the numeric types of one class as one base (`Int` with `Long` at
  `Long`; `Float` with `Double` at `Double`; never an integer with a float; `Byte` with neither) and a
  literal as its base (`"a"` with `Str` at `Str`). Type arguments stay invariant (`Box<Int>` and
  `Box<Long>` have none). A tag's payload is one base: two
  payloads have a common type when they are the same type or one converts into the other (section 6),
  at the wider;
- **no two of their tags are incompatible** (section 4); the common type keeps the tags both carry and
  drops the rest;
- **state qualifiers drop minimally**: the common type keeps the claims both imply (`[qual-imply]`; a
  qualifier with arguments only where they are equal);
- **their roots join** (`Str in xs` with `Str in ys` at `Str in (xs | ys)`); where no join is defined, the
  roots must be equal.

In one union, the **common type groups** are the sets of arms that have a common type with each other.
They **split** the union when every arm is in exactly one group, which holds unless one arm relates two
that do not relate to each other: `Ok Int | Err Int | Int` (`Int` with both tags, the tags not with
each other), or overlapping payload unions. Common types are used only by std's structural functions
(section 9), through compile-time `has_common_type`, `common_type` and `T.common_type_groups` (8.4).

##### 11.3 Tags (was UNION_DISPATCH.md section 4)

*Status: parked.*

`provenance qualifier Ok<T> for T !canbe Err` declares `Ok` and `Err` **incompatible**, in both
directions (writing it on one side is enough). The clause follows the subject (`for T`), so it is told
apart from a generic bound (`K !canbe Mut`) by position; it names provenance qualifiers only; a
qualifier's own file declares it. An incompatible pair:

- **never stacks** (`Ok Err Int` is refused at the type; `ok<T>` at `T = Err Str` gives the payload `Ok
  (Err Str)`, not a stack);
- **has no common type** (section 3), so std's structural functions keep `Ok 1` and `Err 1` apart.

Nothing else: tags never steer dispatch or conversions. std declares `Ok`, `Err` and `Errs` mutually
incompatible (`std/core/result`); `Thrown`,
`Authenticated`, `EnvironmentId`, `Ordered`, `ShardKeyOrdered` and `Dedicated` stay compatible. This
amends `[qual-subject]`'s "Composes without `with`" bullet for declared pairs.

##### 11.4 Promotion at calls (was UNION_DISPATCH.md section 5)

*Status: parked.*

A call's arguments are promoted within their class **only when no candidate fits without promotion**: a
fourth step after `[fn-overload]`'s three, so ranking never compares an exact candidate with a promoted
one; promoted candidates that both fit rank as usual, and are ambiguous when neither is more specific. A
single value promotes into a union parameter's arm the same way (`i == ml` with `i: Int`, `ml: Long?`,
accepted today, stays accepted). Promotion is never between the integer and the float classes, never of
a union's own arms (dispatch promotes per combination), and never applies to a function value passed by
name, an implicit fill, or a `Mut` or borrowed argument (a promoted value is a copy). Binding a shared
type variable (6.6) promotes the same way: `max(i, l)` binds `T = Long`. Kotlin renders a promoted
argument with an explicit `.toLong()`/`.toDouble()`, as `[kt-op-promote]` does an operator's operand.
This amends `[op-promote]` (the operator's "lowering before the call" is replaced by the call's
fallback), `[op-pow]` (`Float ** Int` reaches `pow(Double, Int)`), `[fn-overload]` and `[kt-op-promote]`,
and answers ROADMAP's open item P11.

##### 11.5 Union types and conversions (was UNION_DISPATCH.md section 6)

*Status: parked. Its mentions of dispatch ("the call is dispatched over the arms instead") read as today's
`[union-refusal]` or an explicit `over`; the conversion, collapse, re-typing and type-variable binding rules
are unchanged.*

###### 6.1 Subtyping

`U <: V` iff every arm of `U` is a subtype of some arm of `V` (D1); a non-union type is a one-arm union.
Arm subtyping is the existing relation (dropping droppable qualifiers, tags included; widening roots; a
literal into its base; `None` into an optional), with one refinement: each arm of `U` has a **unique
most specific** accepting arm in `V` (6.4). (This makes subtyping non-transitive in a corner, `P Q Str
<: P Str <: P Str | Q Str` while `P Q Str` into `P Str | Q Str` is ambiguous: the cost of never
guessing an arm.)

###### 6.2 Named unions

Unchanged, and structural: `type S = A | B` names the union `A | B` (`[type-alias]`), and may declare
functions in a body (`[type-union-body]`); inside another union it contributes its arms
(`[op-elvis-last]`), so `Json?` is `Json`'s six arms and `None`. Its functions are found as today, by the
arm set; a call over a union that holds those arms and more dispatches arm by arm (reaching them from
a wider union is SUB_UNION_DISPATCH.md).
A type that needs an identity of its own is a struct wrapping the union.

###### 6.3 Where a union may collapse

**Superseded (N6b, U8):** the multi-arm collapse below is removed; a union of several arms is no value
of a non-union type, and only a one-arm subset gives its payload ([union-convert], [union-unwrap]).
The text is kept as the record of what Phase 1 built.

A **collapse** is a conversion of a union that sends two of its arms into one arm of the target
(`NonEmpty Str | Str` into `Str`; `Ok Int | Err Int` into `Int`).

- **Allowed where the user writes the target type for the value:** a `let`/`const` annotation, an
  assignment to a local (its type written or inferred from its first value, user decision 2026-12), a
  `return` against the declared return type (a lambda's
  return against its written or expected return type), a field of a written type (a struct literal's
  field, an assignment to a typed field), a default, and a re-typing (6.5). A branch value (`if`,
  `when`, `?:`) under such a type collapses **at the join**: the join is computed as today and then
  converted. **Built**, the re-typing included (the named-unions design record packages 1b, 3 and 4a, the collapse rule N6b removed,
  `[qual-retype]`).
- **At a call only with `::`** (an argument against a parameter): a union that fits a parameter that
  is no union only arm by arm is `type-union:no-whole` (built, the named-unions design record package 4a,
  `[type-union]`), collapsed with `f(x ::)` or run per arm with `over`. A single value still drops its
  qualifiers into a parameter (`Err Int` passes to `f(Int)`).
- **Refused where a function value is fitted** (a function passed by name, an implicit fill, a lambda's
  parameter): there is no call to dispatch.
- **Literal unions keep collapsing** everywhere, as `[type-literal]` says today (their arms share one
  runtime arm).

A conversion that is not a collapse (each arm into an arm of its own: `Str | Int` into `Int | Str`,
`NonEmpty Str | Positive Int` into `Str | Int`, `Ok Int | None` into `Int?`) is allowed everywhere.

###### 6.4 Converting a value

A converted value goes into its **most specific accepting arm**, and the arm map of a re-wrap is
computed in core and spelled by each backend: **built** (the named-unions design record package 1a, `[union-arm-entry]`,
`[ir-coerce]`), and so is the `Collapse` step at a written target (package 1b; removed by N6b). What
is left of this section: the refusals below. A conversion copies one
value. It is done for a value passed, returned or bound, and refused (with its own id) for a place (a
`Mut` union, a borrowed union, a locator's answer), for a union inside a type argument, for a linear or
non-copyable arm at a kept parameter (Rust would clone; a copyable arm re-wraps, fixing the rustc
failure ROADMAP §0cf records), and at a kept parameter whose root reaches the result.

###### 6.5 Re-typing

**Built** (the named-unions design record package 3, `[qual-retype]`): `e :: T` with a written type of any shape, and the
bare `e ::` to the expected type, convert (widen, collapse, reorder, enter a union); `takes(r :: Int)`
collapses; a `Mut` or borrowed union, a container, arms with no home and a bare type variable are
refused. `place ::= L` is the assignment `place = place :: L` (package 3b): a drop or keep list on the
place itself re-types it, and a written type or the bare form converts and writes back. What is left:
- **Option, not built: a backend spelling a `Mut` drop with a fresh binding.** The IR's `Retype`
  statement leaves the spelling to each backend ([ir-retype]); both spell a `Mut` drop as nothing, and
  every later read converts (on Kotlin a `StringBuilder`'s `.toString()` at each read that needs a
  `String`). A backend could instead bind once (a Kotlin `val s2 = s.toString()` after `s ::= -Mut`)
  and read the binding, which saves a conversion per read; it would rename the place's later reads in
  the emitter. Not built: no measurement says the per-read conversion costs anything.
- **Question for the user (package 3b):** the bare `s ::=` (`s = s ::`) forgets a narrowing, as decided,
  while a bare `::` value of another place (`_l = r ::`, `v = copy(p) ::`) leaves the local reading
  as the value written (`r`'s narrower type), as package 3 built. Whether every bare assignment should
  read as the local's type is not decided.
- **`::` against an operator or a `for`**: an own implicit that takes a union only arm by arm is
  `type-union:no-whole` (package 4a), but a bare `::` operand (`(u ::) == w`) is
  `qual-retype:no-expected`: operands are typed before any parameter is known, though the hint names
  `x ::`. Today the type is written (`(u :: Int) == w`); converting the bare operand at the chosen
  implicit (as `check_fn_value_args` does for a call by name) is not built.
- **Open defect (found by package 3):** a keep list's base written without its type arguments is
  refused, though `[qual-retype]` allows it: `xs :: List` (or `xs ::= NonEmpty List`) on an `xs:
  List<Int>` reports `qual-value-arg:type-arg-count`, from `parse_check`'s `lower_base_ref`. No program
  in the repository writes it; `check/conversions/retype_expected.sv` pins it. Fix: lower a re-typing's
  base with the value's own arguments when none are written.

###### 6.6 Binding type variables

A type variable several parameters mention **bare** (`eq<T>(a: T, b: T)`) binds, in this order:

1. **from an invariant position**, if one mentions it (`List<T>`, `Ok T` inside a union, a fn
   parameter's type): that fixes `T` exactly, and every bare argument must then convert into it
   (`add(list, narrowed)` binds `T` from `list` and converts `narrowed`);
2. otherwise to the **first argument's type, in parameter order, that every other bare argument
   converts into** at a call (no collapse; D2, D3; parameter order, so a named argument does not change
   it). "Converts" includes [union-lift]'s lift into a tagged arm. If none does, it binds by promotion (section
   5); otherwise the candidate does not fit.

Then the binding is substituted into the union positions, and a spread takes the arms the fixed arms do
not (`[type-union-spread]`: each fixed arm captures one argument arm, the spread one or more). A
candidate whose binding fails at any step does not fit (an error only when it is the lone candidate).
This amends the call rules' `unify` bullet (LANGUAGE_SPEC ~5602): between mutual subtypes, the first in
parameter order. Two bare variable arms (`f<T, S>(x: T | S)` given `Str | Int`) have two bindings (D4):
refused, asking for explicit type arguments (this changes
`run/regressions/the_defect_round_of_2026_09_25.sv` `two_generic_union_arms`). So is a lone variable arm
beside a spread with nothing else binding it (`f<T, S>(x: T | ...S)` given `Str | Int`); in the pair
(10.1) `T` is bound bare by the other parameter first.

###### 6.7 Inside type arguments

Unchanged (D6): type arguments are invariant (the variance DECISION stays open, ROADMAP §7); a read-only
container's element roots widen (`[var-local-widen]`); a union inside a type argument fits only the same
spelling until the representation item.

##### 11.6 Compile-time function forms (was UNION_DISPATCH.md section 8)

*Status: parked, except that `Union.name: Str?` (8.4) is adopted (section 8). The callable generic over a kind
and spliced parameter lists were not adopted; the `std/core/auto` templates stay templates.*

###### 8.1 Three forms

| declared as | is | resolves names |
|---|---|---|
| `comptime fn cmp<T is Struct>(…)`, or with a compile-time typed parameter (`comptime fn plain(test: Test, …)`, `[test-kind]`) | a **template**: only at compile time, stamped at a `by` (or a compile-time call inside another template, or per `test` block); never a call candidate | at the stamping site (`[comptime-hygiene]`: `[site]/name`) |
| `fn eq<T is Union>(…)` | a **callable generic over a kind**, stamped per type arguments at each call and implicit fill | where it is written |
| `fn reading_columns()` with `[…]` in its body | an **ordinary function**, its brackets expanded once where it is declared | where it is written |

`comptime fn` always means "only available at compile time", as `comptime struct` and `comptime type`
(std's `Field`, `Union`, `Kind`) do. A `comptime fn` with neither a kind bound nor a compile-time typed
parameter (today's "expanded in place" form) becomes a plain `fn`; every such declaration in the
repository is rewritten (no compatibility). Bracketed constructs (`[for]`, `[if]`, `[when]`, splices)
become legal in any function body; a bracket whose root is not known where it is expanded is an error at
the bracket. This amends `[comptime-bound]`, `[comptime-generic-fn]` ("any `<…>` that is not a kind bound
is an ordinary generics list"), `[comptime-inline]` (`[site]/name` only in templates; the `site-in-place`
and `outside-compfn` diagnostics), `[comptime-call]`, `[comptime-instantiate]` and `[implicit-fn-only]`.

###### 8.2 Callable generics over a kind

- **They resolve where they are written**, as any function does, and are **stamped in their own
  module**: `basic/eq` names the stamp. What they cannot see comes in through **implicit parameters**,
  filled at the call site. A module exposing an operation for its private types exports a function, or
  the generic declares an implicit its callers fill.
- **Identity**: a stamp is its declaration and its type arguments (as spelled, until the representation
  item), a new `FnId` variant; it may fill identity slots, so `Set<Int?>`'s `?eq`/`?hash` is the union
  `eq`'s stamp at `Int?` with its implicit fills (`eq(Int, Int)`, `None`'s `eq`), all functions the user
  can see.
- **Fit**: it fits a position only if its stamp succeeds, probed as implicits are (`[implicit-fit]`), so
  a `refuse!` or a missing implicit inside it makes it not fit; past the probe's depth limit the fit is an
  **error**, not a non-fit. This amends `[implicit-fit]`'s "by shape only".
- **Ranking**: a kind-bounded type variable ranks above an unbounded one in the same slot (`show<T is
  Union>(x: T)` over `show<T>(x: T, ?to_str)` for a union), amending `[fn-overload-rank]` rule 1.
- **Inside a generic body** a call to one is stamped generic, its implicits filled by the body's
  (`[implicit-resolve-body]`); `has_common_type` between type-variable arms is true only for the same
  variable.
- **Where a stamp is emitted** (std is built once as a library; a stamp at a user's type is emitted with
  the program but resolves in std's module) is a step-4 question (section 12).

###### 8.3 Spliced parameter lists

A kind-bounded function's signature may compute parameters from its type argument with the existing
list form, `[...for …] { … }` (`[comptime-list-for]`, today in struct literals and argument lists):

```salvo
export fn eq<T is Union>(
    a: T, b: T,
    [...for group in T.common_type_groups] {
        ?eq: (x: [group.common_type], y: [group.common_type]) -> Bool
    },
) [] -> Bool => a, b
```

Each spliced implicit is filled at the call site like any implicit; inside the body, a call at one
group's common type reaches that group's implicit. A callable generic calling another at its own `T`
(`hash` calling `eq`, or a wrapper forwarding to `eq<T is Union>`) fills the callee's spliced implicits
from its own, group by group, since both splice over the same `T.common_type_groups`. This extends
`[comptime-list-for]` to parameter lists.

###### 8.4 What compile-time code knows about unions

The `Union` kind (`std/core/comptime`) gains `name: Str?`, `None` for an anonymous union (today `name:
Str`, documented as "a named union type"); `T is Union` matches both. `T.common_type_groups` lists the
groups (section 3), each with its `arms` and its `common_type`; arm binders gain `[if
x.has_common_type(y)]` and `[x.common_type(y)]`; a value converts to the common type implicitly at the
call of the common type's function (an explicit `as!` if a need appears). Inside `refuse!`, `${T.name}`
is read under an `[if T.name !is None]` that narrows it. `name` is the alias the union was spelled with
where the template or generic was reached (`by auto/` in `Json`'s body sees `"Json"`); a union written out
has `None`. It is for messages and generated text: two spellings of one union type are one type.

##### 11.7 Not in this work (was UNION_DISPATCH.md section 13)

- **The union representation**: one layout per union type, so `List<A | B>` and `List<B | A>` are one
  type (a canonical runtime arm order; a state qualifier making a runtime arm only for same-base
  duplicates, keeping `Sorted`/`Heap` claims; untagged variable arms in generic code; the wire codecs). "We can tackle it next, after this first piece is in."
- **Nested optionals in generic code**: since N7c the checker types `T?` at an optional `T` as `Option<Option<…>>`
  everywhere and code generation refuses it (`option:nested-not-yet`: a value, local, field or signature holding one, a
  generic struct at an optional parameter its fields put under `?`, a call instantiating a type variable its callee's
  code, body included, holds under `?` at an optional `T`; ROADMAP 0cy);
  inside generic code it must be two levels (a loop over `remove_last(xs) ?: break` at `T = Int?` must
  not stop at a stored `None`), which Rust does and Kotlin does not (`list.sv:326`). The boundary, the
  Kotlin encoding (depth-indexed sentinels) and the Kotlin hosts answering a `T?` are that item's design.
  "That example illustrates nicely why we need the sentinel value. We should keep it somewhere in the
  docs."
- **Imports changing what an operator means**: an attached function travels by import, so `"${mk()}"`
  uses a named union's own `to_str` only where its type is imported (verified).
- **Excluding non-transitive equality by construction** (already in ROADMAP).

##### 11.8 The copying of a sub-union (was UNION_DISPATCH.md section 14, second item)

**Resolved since (2026-11-29 to 2026-12-02; kept below as the record).** Commit 880f5daf holds a union narrowed
to several arms as a union of borrows on Rust (no clone; `Mut` writes reach the original; run data
`crates/salvo-cli/tests/run/types/narrow_several_arms.sv`), and the lent form (COMPLETED.md "Design record: the lent
form", BACKEND_SPEC.rust.md `[rs-lent]`) lends a generic `T | S` slot bound at `T = A | B` without a copy. So an
`over` leaf at a multi-arm part (`f(Json)` from a `Json | Str`) copies nothing on either backend. What remains on
Rust are refusals, not copies: `rs-narrow-mut:sub-union`, `rs-opt-borrow:mut-copy` (for example `let v = u` after
`f(u) over Json else { return }` with `u` a `Mut` union), and ROADMAP §0cg's open items. 11.9 is the analysis from
before the fix.

- **Copying a sub-union** (the user, 2026-11-28: "let's dig into this copying problem because I didn't
  realize it was that pervasive"): under the flat layout, a value of a wider union handed to a function
  over a sub-union of it (`show(Json)` from a `Json | Str`, by narrowing, by parts, or through a generic
  `T | S`) must be rebuilt in the sub-union's layout; on Rust, for a borrowed parameter, that is a
  clone. Investigated 2026-11-28 (SUB_UNION_DISPATCH.md section 4, ROADMAP §0cf): Kotlin re-wraps
  shallowly; Rust deep-copies every narrowing to several arms today, and loses writes through a `Mut`
  one, though none of those needs a copy (a union of borrows re-wraps by moving its references). What
  needs a design is a plain generic whose type variable binds a union of several arms at a borrowed
  position. The fix comes before the pieces above that depend on it.

##### 11.9 What the Rust conversion costs (was SUB_UNION_DISPATCH.md section 4)

Investigated 2026-11-28 with a scratch program (structs `A`, `B`, `C`, `A` holding a `Mut List<Int>`;
`show(v: A | B)`, `grow(v: Mut A | Mut B)`), on both backends. ROADMAP §0cf has the repros.

- **Kotlin re-wraps shallowly**: a new union wrapper around the same arm object. Correct and cheap in
  every case tried, writes included.
- **Rust deep-copies every narrowing to several arms today**, and the copy is the emitter's, not the
  language's. The narrowed name is bound by `convert_union(…, own = true)`, which clones each arm into
  an owned union, and the call then lends the clone: a kept parameter (`Union3<&A, &B, &C>`, each `&A`
  cloned), an owned local (`match u.clone()`), a borrowed `for` element (the whole union cloned), and an
  optional (`Option<Union2<&A, &B>>` cloned into `Union2<A, B>`; the earlier note here that optionals
  cost nothing was wrong).
- **For `Mut` it is silently wrong**: the write goes to the clone. `if u is Mut A | Mut B { grow(u) }`,
  the same `when` head, and `if o !is None { grow(o) }` all leave the original unchanged on Rust.
- **None of those needs a copy.** A kept union is already a union of borrows (`[rs-opt-borrow]`), so the
  narrowed value re-wraps by moving its references (`Union3::U1(__v_) => Union2::U1(__v_)`, `&mut`s
  reborrowed); an owned or borrowed union is matched by reference into a union of borrows. That is a
  Rust spelling fix, under no new language rule.
- **What does need one, or a design:** a generic `T | S` whose `T` binds a union of several arms at a
  borrowed position. `[rs-opt-borrow]` keeps such a parameter `&Union2<T, S>`, so the call needs an
  owned `Union2<Union2<A, B>, C>` to borrow; today it fails rustc E0308 instead. The ways out: clone
  (correct, slow); instantiate the Rust `T` at the view type `Union2<&A, &B>` where the body only
  borrows `T`; or stamp such calls in Salvo, so the body is not generic in Rust. Storing the narrowed
  value somewhere owned copies, as for any borrowed value.

So parts (section 2) and named groups (`eq<Json, Str>`) cost a copy only through a plain generic, once
the narrowing is fixed.


### 0cf — Open defects in union conversions (found 2026-11-28)

Most are [backend-never-wrong] violations today. §0ch's parked design, 11.5 (its 6.4), designs the
conversion fix; the copying the earlier investigation found (§0ch, 11.8 and 11.9) is gone since commit
880f5daf and the lent form.

- **A re-lend bound to a local is refused on Rust** (package 4a-ii): `let w: Mut A | Mut B | Mut C = v ::`
  with `v: Mut A | Mut B` is accepted by the checker (the `::` re-lends the place) and runs on Kotlin, but
  the Rust backend refuses the binding with `rs-mut-field:copied-binding` (a binding of a place holding a
  `Mut` field that is not read as the place). Calls (`grow3(v ::)`) are lent on both. Whether the binding
  should see through the re-wrap of a place, or the checker should refuse it, is open.
- **Own implicits before declared fns for an arm-wise fit** (package 4a): `to_str(u)` with an own
  `?to_str: (Int) -> Str` and a declared `to_str` that takes the union whole is
  `type-union:no-whole`, since the call goes through the implicit when its arguments fit it; falling
  through to the declared fns first would accept it. Not met in the repository.
- **`if v is A | B` does not narrow a borrowed `for` element** over a `List<A | B | C>`: `show(v)` then
  reports "no `show` takes `C`". `when v { is A | B { … } is C { } }` narrows it.
- **On Rust, a field of a `when` arm narrowed out of an owned local fails rustc when lent `Mut`**
  (found 2026-11-29, building the several-arm narrowing; loud, not wrong). `let loc: Mut A | Mut B =
  Mut A { xs: Mut List(1) }` then `when loc { is A { add(loc.xs, 1) } is B { } }`: the arm binds `let
  mut loc__3_ = match &loc { … => __v_, … }` and `&mut loc__3_.xs` is E0596. The scan
  (`ir_emit/body.rs` `scan`) records only a *bare* name lent `Mut` (`lent_mut`) or a field assigned
  (`written_through`), not a field lent `Mut`; counting it there is right but the scan's sets are
  keyed by the IR local's name, which two branches may share (`p` in `std/runtime`'s `put_value`
  turned `parker.as_ref()` into `as_mut()`), so the fix wants per-binding identities first.
- **On Rust, an arm of a dispatched call that leaves a type variable unbound fails rustc** (found
  2026-12-03, DISPATCH_OVER package 3; loud, not wrong). `fn two<T, S>(x: T | S) -> Str` and `t: A
  | B | Str`: `two(t) over *` runs the three arms (two bare variable arms take one arm each), and
  the `A` arm's call `two(A)` binds `T = A` and leaves `S` unbound; Kotlin runs, rustc stops at E0283
  "cannot infer type of the type parameter `S`". The checker should either bind an unbound variable of
  a union parameter to `Never` or refuse the call.
- **On Rust, a span slot that is kept but not lent copies its argument** (found 2026-12-03, package
  3). `fn g<T, C>(x: T | Box<C>)` (or `...T | Box<C>`) kept, called with `w: Str | Int | Box<A>`: the
  callee takes `&Union2<Union2<T>, Box<C>>`, which owns its arms, so the caller regroups a clone of `w`
  and lends that (`&(match w.clone() { … })`). Correct for a read; a `Mut` slot is passed the regrouped
  value unborrowed (not tried; the emitter does not lend it `&mut`, so rustc should refuse it rather
  than lose writes). Lending each arm needs the slot in a lent form of its own.

### 0cg — What the lent form left on Rust (built 2026-11-29 to 2026-12-02)

The lent form is built ([rs-lent]; COMPLETED.md "Design record: the lent form" has the problem, the
user's rule and decisions, the trait and the seven packages): a generic body holds a kept `T` as
`crate::lent::Ref<'a, T>` / `Mut<'a, T>` and never clones to lend one. What is open:

- **Lent results that still answer an owned `T`**: a lent result over `T?` (`-> (T in ?r)?`), a
  mixed one (`-> T in ?s | T`) and one answering a fn value's result (`h3`'s `return f(x)`) keep the
  owned `T`, `Own::own` of the lent value: a copy of a reference at every binding seen, a clone at an
  owned binding (IMPLICIT_CLONING.md §3.3).
- **The last use of a `Mut` lent value reborrows** (`<T as LentMut>::reborrow(&mut v)`) where a move
  would do: harmless, cosmetic; a move needs a liveness pass over loops, branches and captures.
- **A held lent answer whose source is written while it is read is refused**, `rs-lent:written-source`
  (2026-12-02; it failed rustc E0506 before, and was silently a copy before package 5): `let x = Mut A
  { n: 1 }`, `let q = pick(x, y, true)`, `x.n = 2`, `println("${q.n}")` (Kotlin prints `2`). Rust
  needs the answer as something re-resolved after the write (a choice among the source locals, as
  [rs-generic-proj] makes a position for a writable binding) to render it. The analysis reads the let's
  block statement by statement (a loop as a whole, a branch by its conditions and then arm by arm), so
  a write through an alias bound earlier (`let z = x`, then `z.n = 2`) and a read and a write in one
  plain statement are not caught: those stay rustc errors (E0506, E0502), never wrong output.
- **Plain borrows at a read-only projection binding where fn types are handed a bundle of roots**
  ([rs-root-bundle]): `mapping`'s `f` at `T = &Player` takes `&&Player` and its closure peels `let q
  = *q;` (emit data `iteration/rooted_adaptors.sv#a_mapping_answering_places_of_another_list_takes_both_roots`).
  Lending there means the bundled structs' fn fields and step callbacks take lent forms
  (`Fn(&E, Ref<'_, T>, &__R0_)`, `Mut<'_, It>`) and std's adaptor bodies lend at each call; tried in
  package 6 and left, as it changes every adaptor and the bundled walk protocol. Callbacks over a rooted
  variable's elements (`elem(&*__r0_)`) keep `&E` too: the element is `?Sized` (`str`), which has no
  lent form.

### 0ce — Roots in types: what is left (the roots-in-types build, 2026-11-21 to 2026-11-25)

The roots-in-types build put a projection's roots into the checker's
types, let type variables bind projections, and rendered both on Rust.
Its record is COMPLETED.md "Design record: roots in types" (the model, the
user's decisions, the options rejected) and "Design record: the
roots-in-types build" (the packages and their commits); each package's
decision-log entry has the detail. This section is what the build left:
the questions for the user, the open defects and gaps by area, and the
transitional items still standing (the agent's calls were accepted by the
user, 2026-11-26; COMPLETED.md records them). What the explicit-roots run and the 2026-11-17 batch left
before the build is at the end ("Before the build").

#### Decided, being built

Each item below was a question for the user, decided 2026-11-26, and is being built (batch U2–U7,
`notes/batch-2026-11-26.md`); the package that builds it removes its entry.

- *(Answered: `Map` gets no `Iter` instance for now, user 2026-11-24;
  added when a program needs one. Two temporaries are two roots, user
  2026-11-21: rebinding an inferred local to another temporary's
  projection stays refused.)*

#### Open defects and gaps

**Checker: roots and fate links.**

- **A `let` of a mapping answering places of another list is an internal
  error** (found by U7, 2026-11-26; both backends): `let b0 = get(bench, 0)
  ?: return` then `let m = mapping(iter(squad), (q) -> b0)` reports
  "internal error: the type of `m` (Mut Mapping<…>(squad, squad, bench))
  names the root `bench`, which its fate links do not reach" (so does
  `(q) -> get(bench, q.hp) ?: q`). The same mapping walked where it is made
  (`for p in mapping(…)`, `walk(mapping(…), f)`) runs on both. The binding's
  fate links miss the root the lambda's capture brings in. The Rust side
  is ready for it (`tuple_made` checks a local is stepped over the bundle
  it was made with).
- **A program naming a compiler-generated implicit panics the checker**
  (found by U7, 2026-11-26): a fn taking two `?Next<…>` implicits whose body
  writes `copy(next__1)` (the second one's generated name) panics in
  check.rs, "[name-table] `next__1` … resolution bound it to None, the
  checker's scopes to Some(…)", instead of reporting an unknown name. Two
  `?Next` implicits cannot be told apart in a body today.
- **A lambda passed as an iterator's step does not fix the element type**
  (found by U7, 2026-11-26): `fn chaining<I, J, T, [E]>(a: I(?i), b: J(?j),
  sa: (s: Mut I(?i)) [E] -> (T in ?e)?, sb: …)` called
  `chaining(iter(squad), iter(team), (s) -> next(s), (s) -> next(s))`
  leaves `T` unknown (`Emitted ?`), and both backends fail (kotlinc's
  return type mismatch, Rust's "a value of type `?` reached rust code
  generation") instead of the checker inferring `T` from the lambdas'
  answers or asking for it.

- **To probe: a call's read-only parameter widens a list of writable
  lists** (found reviewing U3, 2026-11-26): `arg_fits_param` lets a kept
  argument fit by `widens_nested_proj` when the parameter has no `Mut` at
  its top (`carries_mut`), so a `List<Mut List<Str in (a | b)>>`
  parameter may take a named `List<Mut List<Str in a>>`, whose elements
  `get` hands out writable. A local's annotation refuses it
  (`Checker::writable_container`, [var-local-widen]); whether a callee can
  write a `b` element into the caller's list through it is not probed.

- **A view bound from a block over a local viewing a place is refused**
  (found by U6, 2026-11-26; a false refusal, as before U6): `let it =
  iter({ let c = b; c.all })` is `proj-anywhere:temporary`. The block's
  local `c` is linked to `b`, but it is out of scope where the call's
  links are rooted, so `arg_link_roots` knows no root for the tail and
  `links_for_value` no link (following the local's value gave the type `b`
  and a fate-link coverage internal error). `{ let xs = b.all; xs }`, whose
  type says `in b`, is accepted.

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
  - **The `let`/`return` exemptions** (C2's third part): at a `let`,
    a value whose type says where it is (top projections, or a place
    read's inferred view) is now checked against the written roots like
    a supertype in the checker (W1, F2: `Checker::refuse_root_outside`);
    what is left is a value whose type does not say it precisely (a
    slot, a temporary, no top projection), still left to the fate links
    through `unsay_top_links`, and the `return`, still checked by links
    (`proj-readonly-return`, which refuses a sibling field and another
    root already). Moving those to the checker is the diagnostic sweep
    this item described (every `//~ error[proj-readonly-return:…]` site
    would report from the checker). Not started.
  - **The `proj?` fallback to fate links** (`ProjProbe::roots`): where the
    place's type names a slot (a parameter's `in ?r`), `proj?` still
    reports the links' roots; it is reached only for slots and unsaid
    struct roots. Not started.
- **`proj?` below a call's position** (WP-F's slice F3): `proj?(q.name)`
  over `q = get(squad, 0)` reports `squad live`, and `n = p.name` (`Str
  in squad` since U2) reports `squad at .name[?]`, where the value sits at
  `[?].name` (the probe does not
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
- **A field bound by destructuring is still typed as the field** (U2's
  D11 left it, 2026-11-26; a [backend-never-wrong] defect, as the `let who
  = o.customer` case was): `fn g(o: O) -> Str in o { let { name } = o;
  return name }` over a kept `o` is accepted (`name: Str`), and Rust
  clones the field and returns `&name`, E0515. `Checker::field_view` views
  name patterns only; a struct or tuple pattern would view each binding's
  field the same way (`declare_pattern`'s field types), with Rust binding
  each as a borrow of its field.
- **Found by U2, at 65072d6d too** (not caused by D11):
  - **A `get` view captured by a kept closure fails rustc's lifetime
    check**: `fn job(xs: List<Str>) -> Job { let n = get(xs, 0) ?:
    unreachable!(); return Job { run: () -> size(n) } }` (`struct Job {
    run: () -> Int }`) renders `let mut n: &str = …` and the closure's
    `n.clone()` is still a `&str` in an `Arc<dyn Fn>` (`'static`). A field
    view is spared since U2 (left unannotated when captured, so the clone
    is the `String`); the same for a `get` result would annotate or
    `to_owned()` the capture.
  - **A view returned from a variadic tail is E0515**: `fn first(...names:
    Array<Str>) -> Str in names { return names[0] }` is accepted, and Rust
    takes the tail by value, so `&names[…]` is a borrow of a local.
  - **An internal error over two calls**: a program calling both `fn
    a(...names: Array<Str>) -> Str in names { return names[0] }` (as
    `println(a("a", "b"))`) and `fn g<T>(b: Box<T>) -> T in b { return
    b.v }` (`struct Box<T> { v: T }`, as `println(g(bx))`) reports
    `proj-entry-gate`'s "this expression's type (Str in _) holds a
    projection that names no root" at `main`; either call alone is clean.
    And `g` alone is refused on Rust: "a locator returns something other
    than a handle of its anchor".
- **An optional writable view is not made** (U2's agent's call,
  2026-11-26): `let q = t.maybe` over `maybe: (Mut Player)?`, or over a
  `Team?` whose `Team` holds a `Mut` field, keeps the field's type, so a
  write through `q` stays the S1 error; `(Mut Player in t)?` rendered as
  a clone of the optional on Rust (E0308). Lifting it needs Rust to bind
  the optional's arm as a handle into `t.maybe`.
- **A local bound to a union field of several arms is the field's type**
  (U2's agent's call, 2026-11-26): `let k = o.kind` over `kind: Int |
  Str` keeps `Int | Str` (an optional is viewed: `(Str in o)?`); the
  projection would be the mixed `Int | Str in o`, whose Rust rendering
  (`mixed.rs`) was not tried here. Rust clones, so returning `k` as a
  view of `o` is refused, not miscompiled.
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
- **`type!` of an iterator's step result** (WP-C4 left): `type!(e: (Mut
  Player in squad)?)` over `next(iter(squad))` fails ("their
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

- **A fn-typed parameter stored twice fails rustc** (found by U7,
  2026-11-26; accepted, then rustc's E0382, a [backend-never-wrong] gap):
  a struct literal `Mut Chaining<…>(i, j, e) { …, step_a: copy(next),
  step_b: copy(next) }` in a fn taking `?Next<It, T in ?e, [E]>` renders
  both fields as `std::sync::Arc::new(next)` over the one `impl Fn`
  parameter, moved twice. `copy` of a fn value kept twice needs the
  parameter bound into an `Arc` once and cloned.
- **A fn over a struct handing its roots, not over `It(?i)`, is
  `rs-generic-proj:shape`** (found by U7, 2026-11-26; one root or several):
  `fn first_name<It, T, [E]>(m: Mut Mapping<It, T, Player, [E]>(?i, ?e,
  ?u)) [E] -> Str` called `first_name(mapping(iter(squad), (q) -> q))` is
  refused, "`It` is bound to `Mut ListIter<Player>(squad)`, which reaches
  the caller's places, and the callee may keep a fn value over it": `It`
  has no slot of its own there, so the predicates of [rs-generic-proj]
  count it as a free variable bound to a type with roots.

- **A locator writing through its own handle fails rustc** (found by U6,
  2026-11-26; accepted, then rustc's E0596, a [backend-never-wrong] gap):
  `fn firstp(ps: Mut List<Mut P>) -> (Mut P in ps)? => ps: Mut { let best =
  get(ps, 0) ?: return None; best.n = best.n + 100; return best }` renders
  `ps: &mut Vec<P>` but its body writes `ps[__h3__].n` through the `&`
  the locator's internal `get` lends. Kotlin runs it (102). Not probed:
  whether the plain `=> ps` deduction should be refused instead.

- **A write through what an effect member's step hands out**
  (U5, 2026-11-26) is `rs-iter-place:unsupported`: the member is called
  through its handler, which steps a walk holding a borrow of the list,
  and a member generic in what it walks is not dispatched at all on Rust
  ("has its own generic parameters"), so no member is handed a walk of
  positions; reads render. The same holds of a concrete step fn
  (`own_step(p: Mut ListIter<Mut Player>(?l))`). Rendering it needs a
  member generic in what it walks, dispatched with the positions' type.
  (U7 found such a member cannot be written yet on either backend: `fn
  walk<It, T>(it: Mut It(?i), f: (x: T) -> None, ?Next<It, T in ?e>) =>
  it: Mut, f` in an effect, called `walk(iter(squad), (p) -> { … })`, is
  refused by the checker, "no `next` fits `?next: (Mut
  ListIter<Player>(squad)) -> ??`": the member's
  implicit does not bind `T`.) Repro:
  `crates/salvo-cli/tests/run/effects/members_hand_out_places.sv`'s
  Kotlin-only programs.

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
- **What a `Mut` field written through a read-only value left** (U1,
  2026-11-26; [rs-mut-field]). Refused on Rust, run on Kotlin:
  `rs-mut-field:shared-borrow` (a write through, or a lend to a writer of,
  a local bound as a read-only borrow: an element `get` found over a
  `List<Team>` whose element type has no `Mut`, an optional or union
  parameter's narrowed arm, a lambda parameter, a handler member's
  parameter, since `ir::mut_fields` promotes only top-level fns),
  `rs-mut-field:copied-binding` (`let u = if c { t } else { s }` written
  into), `rs-mut-field:aliased` (`let u = t; u.p.hp = 1; println(t.p.hp);
  u.p.hp = 2`, `both(t, u)`), `rs-mut-field:borrow-live` (`let q = t.p;
  poke(t); println(q.hp)`), `rs-mut-field:fn-value` (`apply(t, poke)` at a
  read-only `(x: Team) -> None`), `rs-mut-field:kept-closure` (`Job { run:
  () -> { poke(t) } }`, or a kept closure over a value written in place
  after it is made). One is a false refusal: `let n = t.name; poke(t);
  println(n)` is `borrow-live` though `poke` can write only under `t.p`
  (`steps_overlap([], [name])`), where a copy of `n` would be exact. What
  would lift them: the checker knowing that
  `poke` writes `t` (below) would poison `q` at `poke(t)` on both backends
  (`q` is a projection of `t` since U2's D11, `Mut Player in t`); a fn type
  cannot say its parameter's `Mut` field is written, so a fn value of a
  promoted fn has no read-only spelling on Rust. Also left: effect and
  handler members are not promoted (U5's D4 is next to it).
- **Transitional: the write-based promotion runs over the IR, not in the
  checker** (U1's agent's call, 2026-11-26): `ir::mut_fields::promote` (run
  at the end of `build_files_gated`) decides parameter modes, which are a
  checker fact (`Checked::param_modes`, docs/compiler/Phases.md "The
  builder lowers; it does not decide"), and finds structs by key with a
  short-name fallback. So `Checked::param_modes` and the IR's parameters
  disagree on a parameter written through a `Mut` field, and the checker
  cannot use the fact (it would poison a borrow across `poke(t)`, the
  `borrow-live` case above). Remover: record the writes in the body pass
  (`path_enters_mut_field`'s events already reach `record_param_mutation`;
  calls passing a parameter on to a writing one need a per-call row) and
  promote in `param_mode::record` to a fixed point; the IR reads the mode.
- **A copy of a binding where the precedent's `Mut` elements are written**
  (found by U1's review, 2026-11-26; at 45597ca6 too; a
  [backend-never-wrong] defect): a captured alias of a read-only list of
  `Mut` elements is a clone on Rust, and a write into the elements through
  the original does not reach it:
  ```salvo
  fn heal(xs: List<Mut Player>) -> None { for p in xs { p.hp = 9 } }
  fn main() [use] -> None {
      use StdConsole()
      let xs = List(Mut Player { hp: 1 })
      let u = xs
      let g = () -> (get(u, 0) ?: unreachable!()).hp
      heal(xs)
      println("${g()}")    // Kotlin 9, Rust 1
  }
  ```
  `rs-mut-field:copied-binding` refuses the same shape for a struct
  holding a `Mut` field; the fix is the same check for a type holding
  `Mut` elements (`holds_mut_field`'s twin), or the checker poisoning `u`
  at `heal(xs)` (a call writing a list's `Mut` elements is no mutation
  event of the list today).
  **A stored closure has the same defect** (found 2026-11-29 by the
  implicit-cloning census, IMPLICIT_CLONING.md case 2): `let probe = Probe
  { f: () -> (get(ys, 0) ?: unreachable!()).hp }`, then `heal(ys)`, then
  `probe.f()` prints 1 on Rust and 9 on Kotlin; the closure clones `ys`,
  and `rs-mut-field:kept-closure` looks for `Mut` fields only, not `Mut`
  elements.
- **A stored closure capturing a kept `Str` fails rustc** (found
  2026-11-29 by the census, IMPLICIT_CLONING.md case 18): `fn make(name:
  Str) -> (n: Int) -> Int => name { return (n: Int) -> Int { return n +
  size(name) } }` emits `let mut name = name.clone(); move |…|` with `name:
  &str`, and `.clone()` of a `&str` is the reference, so rustc reports "`'1`
  must outlive `'static`"; Kotlin prints the right answer.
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
  `std_core_union::eq::<&T>(&Some(a.clone()), b, …)`, E0308). No remover.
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
- **`mapping` answering another place in its elements' root** (WP-S5
  left; `(q) -> if c { q } else { q }`) is `rs-iter-place:call`. (One
  answering places of another root renders since U7, the bundle of
  several roots, [rs-root-bundle].)
- **What the bundle of several roots leaves** (U7, 2026-11-26;
  [rs-root-bundle] "Several roots in it"): it renders read-only roots that
  are locals of the calling fn. Still `rs-root-bundle:unsupported`: such a
  struct made inside a generic fn over its own slots or inside a callback
  handed a bundle (`filtering(iter(squad), (q) -> count(mapping(iter(team),
  (t) -> b0)) > q.hp)`, emit data
  `iteration/rooted_adaptors.sv#a_bundle_of_two_roots_inside_a_callback_handed_one_is_refused`:
  the callback is a kept closure and cannot hold the roots; rendering it
  would hand the outer call's bundle the inner roots too), one in a kept
  closure handed no bundle (`Counter { f: (n) -> count(mapping(iter(team),
  (t) -> b0)) + n }`), and one over the parameters of a fn or handler
  member whose signature names roots (`swapped(squad, bench) -> Mut
  Mapping<…>(squad, squad, bench | squad)`: the struct crosses the
  signature, where the caller's names would order the tuple). Emit data
  for the four is in
  `iteration/rooted_adaptors.sv`. Refused but unreachable today: such a
  struct beside a walk of positions or written through (the checker
  refuses a writable place of another root in a producer's callback), and
  a local made over other roots stepped under a wider bundle (a `let` of
  such a struct is the checker's internal error above). The
  neighbouring refusals the bundle was meant for stay, each needing more
  than the tuple: `rs-slot-root:two-roots` (`heal_both`: one variable's
  positions in two lists, so a position would need a tag saying which
  root, the "one of" position), `rs-slot-root:shared` (`zip_heal`: a
  list-rooted fn takes one root per slot group at its declaration; sharing
  one `&mut` root needs list-rooted fns to take the per-call bundle
  instead, a change of their ABI), `rs-root-bundle:unsupported` at a call
  of a fn with several slot groups (`two(iter(xs), iter(ys), f)`: the
  caller would build each group's closures over its own root, or the
  groups would merge into one tuple at the declaration), U4's
  `rs-callback-as-is:owned-element` (no root involved: a generic fn walks
  an owned list `&`), and U5's write through an effect member's step
  (below; a member generic in what it walks is not dispatched on Rust).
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
  (narrowed by U6, 2026-11-26: a local holding a position assigned what is
  no other position in its sequence, `best = get(list, 1) ?: return None`,
  a captured one, or one a `let` gave a second name; a re-pointed position
  runs), `rs-fn-field:recursive-callback` (a closure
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

- **Kotlin: an empty list handed to a generic with a comparator infers
  `T` nullable** (found by U6, 2026-11-26; accepted, then kotlinc fails, a
  [backend-never-wrong] gap): `println(largest(List<Int>()) ?: -1)` over
  `fn largest<T>(list: List<T>, ?cmp: (a: T, b: T) -> Int) -> (T in
  list)?` emits `largest(salvo.std.core.list.List(), { a, b ->
  a.compareTo(b) })` with no type argument, so kotlinc infers `Int?` from
  the `Int?` binding ("only safe (?.) … calls are allowed on a nullable
  receiver"). Rust runs it (-1). The fix is likely a type argument on the
  empty `List()` (or on the call) where the element type is not inferable
  from the arguments.

- **A lambda's parameter assigned whole** is refused by the checker since
  WP-X2 ([fn-param-const]); nothing open here from the build.

#### U2's agent's calls

Calls U2 (D11, a local bound to a place is a projection) took that change
what programs are accepted (2026-11-26), for the user to confirm:

- **The view is made only where the binding can never take ownership**
  (`may_take_ownership` false: a kept parameter's field, a projection's,
  a capture's). A field of an owned local, or of a parameter the fn
  consumes, keeps the field's type, so `let c = o.customer; eat(c)` still
  moves the field out and `return c` from `-> Str` is still accepted.
- **Name patterns only, and a place with at least one step**: `let u = t`
  (a whole parameter) and `let { name } = o` keep their types (the latter
  is the open defect above).
- **Kept types**: a Copy scalar, a union of several value arms (an
  optional is viewed in its arm), a fn value, and a view whose type names
  its roots (`let c = held.cur` stays `Cursor(held)`, not `Cursor(held) in
  held`).
- **A `Mut` field gives a writable projection** (`ref`, `Mut Player in
  t`), which D1 implies: `let q = t.p; q.hp = 1` was the S1 error and now
  writes `t.p` on both backends.
- **A literal or a named value assigned to such a local is accepted**,
  as for a `get` result (Projections.md "Owned values in a projection's
  place"). This departs from D11's stated consequence ("`name = "anon"`
  is refused like a `get` result is"), whose premise does not hold: a
  `get` result takes a literal. An owned computed value (`name =
  to_str(3)`) is refused, `proj-local:place-bound`, naming `copy(…)`.
  Giving the local away (`return who` from `-> Str`, `add(out, n)`) was
  refused before (S1) and is refused now by its type
  (`proj-consume:moved`).

#### U3's agent's calls

Calls U3 (D2, widening at a `let` and an assignment) took that change what
programs are accepted (2026-11-26), for the user to confirm:

- **Assignment widens only a local**: a parameter, a handler's state
  field and a field place (`t.items = …`) keep exact subtyping. A field's
  read-only type could widen soundly too; it was left for a program that
  needs it.
- **An inferred local whose roots already cover the value takes a fresh
  value** (`let out = if pick { filter(mine, keep) } else { filter(ws,
  keep) }; out = filter(mine, keep)`): the widening is judged against the
  local's type, written or inferred, so [var-no-widen]'s "roots fixed at
  the initializer" still holds; a named place fits there too since W1
  (F3), as for an annotated local.
- **"Fresh" is `computes_new_value` and (`is_temporary` or
  `owns_what_it_names`)**, or a join of such tails: a struct literal or a
  call whose result is an owned container naming its roots counts, a
  call returning a projection or a view struct does not. A tuple's
  element the right side does not write out (`(xs, n) = pair()`) is not
  judged fresh, so it widens only a read-only container.

#### U4's agent's calls

Calls U4 (D3, a bare `(x: T)` callback gets `T` as it is) took that change
what programs are accepted (2026-11-26), for the user to confirm:

- **Rust refuses the owned case** (`rs-callback-as-is:owned-element`):
  `each(squad, (p) -> { p.hp = 9 })` over a `List<Mut Player>` runs on
  Kotlin only. Rendering it needs a second Rust instantiation of the
  generic fn with `xs: &mut Vec<T>` and `FnMut(&mut T)` (or `xs` promoted
  `&mut` for every caller), which U1's per-declaration promotion
  (`ir::mut_fields::promote`) cannot express. The position case
  (`each(hurt, …)`) renders, a fn value included.
- **A projection into several roots handed as it is is read only**:
  `both(squad, other, (p) -> { p.hp = 5 })` at `f: (x: T)`, `T := Mut
  Player in (squad | other)`, is `proj-handle:several-roots`, as a write
  through such a projection is anywhere (Projections.md). Kotlin could run
  it.
- **The call writes what a writing callback is handed**: a read-only
  borrow of `squad` taken before `each(hurt, writer)` or `each(squad,
  writer)` cannot be used after it (`fate-poison:shared-root`), and claims
  about its elements go; the lists of places handed to the call stand,
  other lists of positions into `squad` fall (as at a `for` writing
  through elements). A lambda writes what its body writes through; a
  named fn whatever its type says it may (`p: Mut Player` writes).
- **An unnamed fn type keeps no contract at a substitution**:
  `reduce`'s `(A, T) -> A` at `T := Mut Player` takes a writing lambda,
  but a named fn whose parameter is `Mut` is refused there
  (`call-resolve:no-overload`); naming the parameters (`(acc: A, x: T)`)
  would grant it.

#### U6's agent's calls

Calls U6 (D10, D12, D6) took that change what programs are accepted or how
they run (2026-11-26), for the user to confirm:

- **A re-pointed position moves its index** rather than becoming a `&T`:
  `largest` returns a position (`T::place_in(list, i)`), so `best = x`
  renders `__h3__ = __li4__;` and the local stays the position, reads and
  the return unchanged. The same holds of a **writable** position
  (`strongest(ps: Mut List<Mut P>)` with `best = x` over `for x in ps`),
  which now runs on Rust too. `rs-loc:handle-rebound` is left for a
  position assigned what is no other position in its sequence.
- **A join is a temporary where one of its tails is** (D10's rule, applied
  to `if`/`when` as to a pick): `let it = iter(if x { b.all } else {
  b.items ?: b.all })` binds a view in `b`; a join with a temporary tail
  (`b.items ?: List<Int>()`) is still refused when bound, as before.

#### U5's agent's calls

Calls U5 (D4, effect members hand out places like functions) took that
change what programs are accepted (2026-11-26), for the user to confirm:

- **A member a `platform handler` serves hands out no places**, as a
  `platform fn` does not (`hands_out_places`): over `platform handler
  HostStepper() for Stepper`, `b.hp = 20` through `step(it)`'s answer is
  `proj-handle:no-place-write`. [platform-proj] trusts a host locator
  (`-> Mut X in c`); a host *step* would be the first host place handed
  out of a walk, so it is left out until asked for.
- **A derived-return member's result is linked as a fn's is**: before, a
  member whose result names a parameter (`fn find(es: List<Mut P>) ->
  (Mut P in es)? => es`) recorded no borrow, so its handle had no fate
  link (`add(squad, …)` left it standing) and its type kept the member's
  parameter name (`(Mut P in es)?`, an internal error unless the caller's
  local was also called `es`). Now its roots are the argument's and it
  views it, as `pick(t, i) -> (Mut E in t)?` does. So a write to `t`
  (`t.name = "renamed"`) after two `member(t, i)` handles ends them, as it
  ends `pick`'s; `a_lending_member_through_a_struct_field` (run data,
  regressions, and the Rust emit data `handles/lending_paths.sv`, whose
  comment said the two handles "stay live across a write to the
  container's other field") moved its write after the handles. A
  declaration may now say which field it answers from (`-> (Mut E in
  t.members)?`, V4, [proj-root-path]); `in t` still means the whole of `t`.

#### What `alias` left (V3, 2026-11-27)

`alias` replaced `scope` (E5; [alias], COMPLETED.md's entry of that day).

- **Open, the user's**: `alias p = a.b[i]` (a dynamic step): (a) evaluate
  `i` once at the alias (a position), (b) re-evaluate at every use, (c)
  refuse. Built as (c), `alias:dynamic-step`, until answered.
- **LSP rename of an alias** is not built: renaming the name at its
  statement or a use does not reach the other uses (each use is a copy of
  the place, whose field takes the use's span). Renaming a *field* an alias
  names short (`alias { pos } = p`, field `pos` → `cursor`) rewrites the
  statement's entry and every use to `cursor`, which is right; for a
  renamed entry (`{ pos: at }`) it rewrites the uses `at` too, which is
  wrong. Both need the rename to know an alias's uses (the expansion could
  record them on the statement).
- **The alias hover reads fn bodies only** (`alias_hover` walks
  `Item::Fn`): an alias in a handler member, a test or an effect's default
  body hovers as the field.

#### V3's agent's calls

- **A use's diagnostics land on the use**: the copy's outermost node and
  last field take the written name's span, so a write the place does not
  allow is reported at `pos`, not at the statement; an unknown field is
  reported at the statement only (the checker skips the uses' copies).
- **An alias may not name its own root** (`alias { p } = p`,
  `alias:names-itself`): the alias would hide the variable its place is
  reached from.
- **An alias of an alias names the place under it** (`alias { inner } = p`
  then `alias { n } = inner` names `p.inner.n`).
- **A member call named after an alias of a fn-typed place is refused**
  (`alias:member-call`): `x.f(a)` is `f(x, a)` of a function `f`, where a
  `let f` holding a fn would be called; writing the place in was the other
  option, refused as a second meaning for `.f(…)`.
- **An alias name in a type's roots is the place's path** (`Str in s` is
  `Str in p.str`, since V4 [proj-root-path]), rather than an error.

#### What field paths as roots left (V4, 2026-11-27)

[proj-root-path] (E1, COMPLETED.md's entry of that day).

- **Several paths below one parameter view their shared part**: a call
  of `fn either(t: Team, …) -> (Player in (t.members | t.bench))?` is
  linked to `t` at the paths' common prefix (here the whole of `t`,
  `path_below_param`), so `t.name = …` ends its result although neither
  path is touched; a fate link has one path. The same holds for a value
  joined from two paths at a call (`pick2(get(t.members, 0),
  get(t.bench, 0), …)` through a slot, or `two(t, t, …)`): the links
  merge to the common prefix (`merge_reach_of`). Precise: a link per
  path. A parameter whose type names a path anchors at it (`p: Mut Player
  in t.members` is spared by `t.name = …`), but a parameter whose
  *element* type names one (`xs: List<Str in t.tags>`,
  [proj-root-subst]) still links to the whole of `t`.
- **A locator answering an `if` expression is refused on Rust**
  (`rs-loc:returns-non-anchor-handle`, before V4 too, with `in t`):
  `return if c { get(t.members, i) } else { get(t.bench, i) }` from a
  writable `(Mut Player in (t.members | t.bench))?`; two `return`s run.
- **Rust: a read-only view from a call is a borrow of the whole
  argument**: `let n = first_name(t) ?: return` over `-> (Str in
  t.names)?`, then `t.members = …`, then `n` is refused on Rust
  (`rs-mut-field:borrow-live`), which rustc would refuse too (the call
  borrows `*t`); Kotlin runs it. The same read written directly
  (`get(t.names, 0)`) is refused the same way, as before V4, though
  rustc would split the field borrows. Writable projections are
  positions and run on both.
- **A list of positions does not widen from a path to its variable**: an
  argument `Mut List<Mut Player in t.members>` at a parameter `List<Mut
  Player in t>` is `proj-type:root-mismatch` (a list of positions is in
  one container, and the IR's container for `t` would be `t`'s type).
- **A body's written root path is checked at a `let` annotation, an
  `is` test and a `proj!`** (`check_body_root_paths`); a path in a
  constructor's type argument or a lambda parameter's type is not
  resolved, so a misspelled field there is a root nothing fits.
- **Found by V4, at 6c2b4e5a too** (not caused by paths):
  - **`filter` over a field's writable list is E0308 on Rust**: `let both
    = filter(t.members, (q) -> q.hp > 0)` over a local `t: Mut Team`
    (`members: Mut List<Mut Player>`) renders `let both: Vec<usize> =
    filter…(&t.members, …)`, which answers `Vec<&Player>`.
  - **A generic view's `get` of its writable field is E0596 on Rust**:
    `fn first<T>(w: Window<T>(?d)) -> (T in w)? { return get(w.items,
    w.from) }` over `struct Window<T>(d) { items: Mut List<T> in d, from:
    Int }` takes the hidden root `&Vec<T>` and borrows it `&mut`.

#### V4's agent's calls

Calls that change what programs are accepted (2026-11-27), for the user
to confirm:

- **A place argument's root is its static path** (`get(t.members, 0)` is
  `Mut Player in t.members`, `let who = o.customer` is `Str in
  o.customer`), so an inferred container of such projections holds that
  path only: `let held = Mut List(get(t.members, 0) ?: …)` then
  `add(held, get(t.bench, 0) ?: …)` is refused where it was accepted (the
  annotation `Mut List<Mut Player in t>` takes both). This is what "a
  parameter slot binds a path argument's root" gives.
- **Paths below one variable are one container**: `Mut Player in
  (t.members | t.bench)` is writable (`proj-root:several` and
  `proj-handle:several-roots` count variables), and a slot joining the
  two is a position, as `in t` was.
- **A platform or intrinsic fn's roots name whole parameters**
  (`proj-root-path:platform`): a host answering a place in a path is not
  built.
- **Nothing infers a path in a signature**: a result's roots are
  written, and the lends [proj-infer] reads off a signature name
  parameters, so a body answering `get(t.members, i)` from `-> (Mut
  Player in t)?` stays a place anywhere in `t` for its callers.

#### W1's agent's calls

Calls W1 (F1–F4, 2026-11-27) took that change what programs are
accepted, for the user to confirm:

- **The `return` half of F2 is unchanged**: a projected result is
  checked by its links (`proj-readonly-return`), which already refuses a
  sibling field (`-> Str in o.note` returning `o.customer`) and another
  root.
- **A named place into a container of writable elements stays
  invariant** (`List<Mut List<Str in a>>` from a name is
  `var-local-widen:held-mut`): a `get` through a read-only alias hands
  out the place's element writable.
- **A view struct or pass bound from its local moves too**: the same rule
  covers every holder, so `let it2 = iter(xs)`'s copy `let it3 = it2`
  advanced (`for _s in it3`, a write) takes `it2` over, where a write
  through `it3` was `proj-readonly:projection-use`.

#### W2's agent's calls

Calls W2 (G1–G4, 2026-11-27) took that change what programs are
accepted, for the user to confirm:

- **A holder moves into a consuming call only where the parameter can keep
  it nowhere but in the result**: its type names a type variable or a
  root slot that no other parameter it may write names (a `Mut` at any
  depth, a struct declaring a `Mut` field, a fn type;
  `moves_nowhere_but_result`), and whose result names them too or holds
  no fn value and no type variable (a closure over the parameter could
  hold them unlinked). W3 (H2) added a store whose type names the roots.

#### Found by W2, not fixed

- **`moves_only_into_result` reads only a parameter's top `Mut`**: a pass
  moved into an adaptor beside a parameter typed `List<Mut List<It>>`, or
  a struct declaring a `Mut` field, naming the same type variable is
  treated as kept nowhere else. W2's `moves_nowhere_but_result` reads every
  depth (`Checker::may_write_through`); the older predicate was left as it
  was.

#### W3's agent's calls

Calls W3 (H1–H4, 2026-11-27) took that change what programs are
accepted, for the user to confirm:

- **An unannotated alias of an owned local's field ends at a contents
  write too**: retiring [deduce-field] v2's contents spare (H4) ends every
  binding of the field, not only a view: `let t = h.tags; add(h.tags, 2);
  size(t)` over an owned `h` is `fate-poison:shared-root`, where v2 ran it
  on both backends (a virtual place on Rust). One rule for a parameter's
  field (a view since U2, which Rust refused at lowering) and an owned
  local's. `examples/borrowing` section 5 reads `camp.banners` again after
  `hoist`, and the run case `handles/mutable_element_handles.sv#
  a_contents_mutation_handle` was deleted.
- **A store declares the views' roots only through a parameter or a
  linked local** (H2): the argument at every writable parameter naming the
  slot must be a parameter, or a local linked to each root, whose type
  names them (`Checker::declares_lend_of`). So `stash(out, keepers)`
  over `let keepers = Mut List<List<Str in mine>>()` is accepted (W2
  refused it), `stash_elem(out, h)` over `let h = List(Mut
  List<List<Str in mine>>())` stays refused (`h` is not linked to `mine`:
  the root is written in an argument's type, not `h`'s), and a view
  struct put into a map typed with its
  root (`views.sv#a_view_cannot_outlive_its_root_or_be_a_key`, `put(m,
  w, 1)`) stays `fate-derived-readonly:shares-fate`: `w` is a view, not a
  container of views.
- **The copy refusal reaches only views at or below the place** (H3):
  `let n = t.name; eat(t.name); size(n)` is
  `fate-partial-move:viewed-copy`; `eat(t.name); size(t.name)` stays a
  free copy, and so does a binding of a wider place (`let u = t; eat(t.name);
  size(u.name)`) and a `for` element whose field is handed over
  (`for r in rs { eat(r.name) }`, then `r` read).
- **The copy refusal holds at every consuming position, not only a call**
  (H3 named a consuming call): a struct literal's field (`Holder { s:
  t.name }`), a store (`add(out, t.name)`), a `return`/`break`/`yield`
  value, a spread and a `use` argument copy the place the same way, so a
  view of it read afterwards is `fate-partial-move:viewed-copy` there too,
  the remedy naming `copy(t.name)` (as `add`'s argument where the call
  has several). A `for` over the place itself handing it away inside is
  refused at the loop (its pass reads it).
- **A full projection annotation over a parameter's field is a view**
  (H1): `let j: Mut List<Int> in t = t.cells` over `t: Mut Grid` was
  `proj-handle:annotation-not-ref` (the same refusal the owned local
  had); it is now the writable view the roots-only annotation gives.

#### Found by W3, not fixed

- **A map of views does not render on Rust**: `put(m, 1, v)` into a `Mut
  Map<Int, Str in mine>` (or `List<Str in mine>` values) is
  `rs-generic-proj` ("`put`'s `V` is bound to `Str in mine` … the callee
  may keep a closure"), before W3 too; Kotlin runs it.
- **A view struct into a map typed with its root** stays refused (see the
  call above); whether a `Peek<Cell>(q)` key moved into `Mut
  Map<Peek<Cell>(q), Int>` should be a store that declares its root is
  open.
- **Rust still clones a field of immutable data handed to a consuming
  call** (`eat(t.name.clone())`): it is the copy Salvo means where no view
  reads the place (`eat(t.name); size(t.name)`, a kept parameter's field),
  so it stays; H3 only removed the case where a live view made it a silent
  copy.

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
| A mapping answering another place in the elements' root: `rs-iter-place:call` (places of another root: rendered by U7) | WP-S5 | no planned remover |
| `Placed`'s third marker `Lent` not built (an owned element's place as a borrow has no marker); a read-only projection binding spells `Owned`; locators over other anchors answer their path | WP-J4 | no planned remover |
| `rs-host-abi:concrete-element`; std's runtime half of `rs-host-abi:static` | WP-I | the generic rendering, after the build; the runtime half stays |
| `rs-slot-root:two-roots` and `:shared` | WP-J3 | no planned remover |
| `rs-root-bundle:unsupported` at a call of a fn with several slot groups that take a root | WP-J3 | no planned remover |
| A lambda answering a view that carries its path (`rs-view:unsupported`) | WP-J7 | no planned remover |
| The WP-X and WP-X2 Rust refusals ("Rust backend" above) | WP-X, WP-X2 | no planned remover |
| A list of positions as a generic source; a generic body writing a source it mints from | WP-N | no planned remover |
| A mismatch only in a value's own links at a `return`, or at a `let` annotation over a value whose type does not say where it is, left to the flow pass (`unsay_top_links`) | WP-C2 (narrowed by W1) | not scheduled (FL6 above) |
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
  when its type is a writable projection and no argument before it walks a list of borrows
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
  `&`; a step `(s: Mut It) -> T?` only reads it.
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
- *(K5 (a), a bare-`T` callback lends read-only, was replaced by
  [fn-callback-as-is], 2026-11-26 D3: COMPLETED.md.)*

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
  (`fn-overload-ambiguous:implicit`), not `interp-union:unresolved`:
  "no `to_str` takes `A`" would be wrong there.
- **A binder position is not dispatched** (`?hash` of a keyed container):
  its fill is an identity the container's type carries [cmp-carry], which
  a dispatching lambda is not.
- **An arm whose `to_str` is found but whose own implicits cannot be
  filled reports that chain** (`implicit-recursive:incomplete`), as an
  ambiguous arm reports its ambiguity.
- **The [implicit-fit] probe counts a union position as fillable when one
  value arm is**, mirroring a call's "viable try": a candidate whose other
  arms have no fill then reports `interp-union:unresolved` at the
  call, rather than dropping out as `implicit-fit:no-fill`.
- **Only a position with exactly one parameter over a union of two or
  more value arms is dispatched**, and not one whose fn type performs an
  effect variable's row (`?Next<It, T, [E]>`-like): the dispatching lambda
  is not adapted to pass a pack on, so such a position keeps its refusal
  rather than risk wrong code.

R7 left (2026-11-18; COMPLETED.md's R7 entry): its one item, a fn value
whose union parameter is ordered differently passed without an adapter on
Kotlin, was fixed 2026-12-02 ([kt-fn-value-adapt]).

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
  a writing lambda at an `(x: T)` callback is handed `T` as it is since
  U4 [fn-callback-as-is]. COMPLETED.md; "R1 left" above.)*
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

4. *(Built, P5c-2b: `Split` and `split_at` in `std/core/array`, the merge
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

- **The range step lowers to a std locator**, `std/core/array`'s public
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

### 0bx — The leading-dot shorthand's call form (2026-11-15)

- **A leading-dot type-named call `.S(…)` resolves nowhere** (found
  2026-11-15, not new): `return .Circle(2)` with a `fn Circle` in `namespace
  Shape` and an expected `Shape.Circle` is `name-resolve:unknown-type`
  ("unknown qualifier `.Circle`"). The parser writes the callee as an
  `Ident` named by `type_fn_key`, which the expected-type rule does not
  reach. (The `scope` blocks this section also tracked were replaced by
  `alias`, 2026-11-27: §0ce "What `alias` left".)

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

### 0bu — What per-arm dispatch left (2026-11-14, narrowed 2026-12-05)

Built 2026-11-14 ([union-refusal]; COMPLETED.md's entry of that day), and since
the named-unions design record packages 4b, 4c and 4e nothing but an interpolation is applied to a union's
arms with no `over`: a call and an implicit fill are carved with `over`, and an operator, a
field read and the link of a `?.` or `?>` ask for narrowing when no function takes the union
whole (COMPLETED.md, 2026-12-05). Package 4d deleted the per-arm machinery for calls,
operators, field reads and links, and package 4e took the implicit fills out of it
(COMPLETED.md, 2026-12-05); what is left here is what it leaves open.

- **Open defect (pre-existing, found 2026-11-14): a move through a `when`'s
  bound name is not a move of the parameter for the default deduction.**
  `fn k(p: A?) -> Str? { return p?.take() }` with `take(a: A) => !a`
  reports nothing, as `when q = p { is A { take(q) } … }` does not, while
  `when p { is A { take(p) } … }` reports `deduce-default:kept-by-default-
  moved`. `deduce.rs`'s walk does not follow a `when` binding back to its
  subject.
  A probe ran on Rust with the caller's value still readable after the
  call, so it looks like a missing report rather than wrong code; the fix
  is to treat a consuming use of a `when`'s binding as a use of a parameter
  subject.
- **A Rust backend gap found by the 4c sweep**: narrowing a union of `Mut` arms and writing through the
  narrowed arm (`when m { is P { m.items.add(5) } … }` with `m: Mut P | Mut Q`) emits `&mut m__3_.items`
  over a `&` binding, which rustc refuses (E0596); Kotlin runs it. A call carved with `over`
  (`m.bump() over *`) is fine. Also on Rust, `over *` on a subject narrowed by a several-arm head of an
  optional (`when m { is A | B { shout(m) over * } … }` with `m: A | B | None`) tests `m` as an `Option`
  in the narrowed branch (E0308). Both are loud rustc errors, not wrong code.

- **Open defect (found by the 4e sweep): `over *` on a subject narrowed by an `else` of an `is None` test emits an empty
  condition on Kotlin.** `let t = second(ms)` (`t: (Str in xs | Str)?`), then `if t is None { println("none") } else {
  println(t) over * }` emits `if (()) {` (kotlinc: "Expecting an expression"); a loud error, not wrong code. The same call
  written with `"${t}"` runs. Also, `over *` on a *view* of a union (`s: (Str in xs | Str) in ms`) treats the view as one
  opaque arm, so a call that needs its arms (`println(s) over *`) is refused (`implicit-fit:no-fill`); the 4e sweep
  interpolates those (`println("${s}")`, `run/types/mixed_unions.sv`).

- **Open defect (pre-existing, more visible since 4c): a refused `?.` or `?>` link leaves `? | None`, which
  cascades.** The link's `Unknown` joins the pass-through arm, so `maybe(o ?> f(_))` (`maybe` over
  `Int | Str | None`) also reports "a value of type `?` fits several arms", and `"${o?.f()}"` reports "cannot
  interpolate a value that may be `None` (its type is `??`)". Repro: `fn main(o: A | B | None)` with only `f(A)` and
  `f(B)`, then `let _a = maybe(o ?> f(_))`. One mistake should be one diagnostic ([type-unknown-lenient]): the join
  of an `Unknown` arm should be `Unknown`.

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

### 0bi — What the `println<T>` overload left (2026-11-11)

Found landing the user's `println<T>(value: T, ?to_str: (T) -> Str)`
[std-console] (COMPLETED.md).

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
  it and report the element type. (e) `assert!(x: T)` is a parse
  error, `type-assert:in-assert`, whose hint names `type!(x: T)` (it was the
  re-typing `x: T` as the condition until the named-unions design record package 4b).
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
  `plus`, though `x :: Int` collapses it (package 3). Both arms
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
  { side: Int }` `type Shape = Circle | Square : ToStr<self> by auto/`, then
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
- **Naming a type's fn that does not exist** (`P.nothing(p)`, `Mark.nothing`)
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
these up. Repros are as found; the first two
are wrong behaviour, the rest rough edges. (The first one found, a union's
`by auto/` recursing forever at an arm with no function of its own, is now a
warning: COMPLETED.md, 2026-12-03.)

- **A host stream's short read ends a fixed-width read** (`std/stream`). The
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
  end. Repro: the `Faults` example in `std/core/actor`'s docs.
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
  "cannot tell what `got` waits for" (and with `self.advance(got)`), though
  [waitfor-infer] reads every member of the name. `waitfor got:
  Reply<Int>` works; so does inference over an address send.
- **A concrete `: Iter<self, ListIter<Int>, Int>` finds no `next`.** `struct
  Bag : Iter<self, ListIter<Int>, Int>` with `fn iter(bag: Bag) -> Mut
  ListIter<Int>` is refused ("no visible `next` matches `fn next(Mut
  ListIter<Int>) -> Int?`"), while the generic `Bag<T> :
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
  `std/time` prints four rustc warnings from `let
  crate::std_time::__Msg_TimerCtl::Advance(by) = __msg else { unreachable!()
  }`: a one-variant message enum makes the pattern irrefutable. Emit a plain
  `let` (or `match`) for a single-variant enum.
- **Message text**: `fn point_hash(p: Point) -> Long by auto/hash` (the
  template's parameter is `value`) says "as `hash`'s `hash` names it", where
  it means `auto`'s, and reports it twice; a dot-call reader under a `ref`
  signature (`return a.b.c.get(index)`) names "`the callee`" rather than
  `get`; a call of another module's private fn whose name std/core also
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

import std/log/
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
   `Sharded`'s `?key` is by `std/net/shard`), a `Reply` field shown as
   `reply`; no compiler knowledge. Rejected: arms deriving `to_str`, which
   makes the compiler declare an obligation on its generated structs and
   still needs an implicit over `message[E]` in the generic body.
   **DECISION**: whether std ships the template (`std/log`?) and a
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
`field.first`/`field.last`, `std/core/auto` with `cmp`/`eq`/`hash`/`to_str` for
structs and unions, `auto` deleted, [interp-struct] made opt-in. Round 8
(2026-09-29) respelled it — `comptime fn/struct/type`, `<T is Struct>`,
bracketed heads, `refuse!(…)` — declared the model in `std/core/comptime` as
compile-time-only structs with `Type` a union the kind `when` dispatches over,
and added hover inside comptime fn bodies. What the decided design still owes,
in build order:

- **Comptime helpers written in Salvo, and ordinary fns at compile time**
  (the routes record §11 tiers (ii) and (iii); user decision 2026-11-05: heads start
  limited to tier (i), the `comptime intrinsic fn`s of `std/core/comptime`,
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
  `Tuple.elems: List<Type>` is declared in `std/core/comptime` and was never
  built: `T.elems` is `comptime-eval:no-property` ("a `Type` has no
  `.elems`"), so `T.indices` (whose `index.type` is each element's type) is
  the one way to walk a tuple. `std/core/auto` has no `<T is Tuple>`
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
  Salvo** in `std/core/list` (`fn eq<T>(a: List<T>, b:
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
  `Mut Set(hash by auto/, eq by auto/)` stamps the implicit at the type the call
  binds — a third `by` site, emitted in the calling module once per (comptime
  fn, type), paired by [implicit-with], printed as the stamped root.
  Researched 2026-10-20 (user: research only, not built — COMPLETED.md's
  2026-10-20 comptime entry, design record): today's equivalent is one line
  (`fn my_hash(p: P) -> Long by auto/hash`, then `hash = my_hash`), and
  tuples already have identities in std (`std/core/basic`, `std/core/compare`)
  since 2026-10-06, so the
  feature is a convenience. The decisions it would need:
  1. **The identity it carries into a type.** Identities are names
     (`FnId { name, at }`) compared and printed by name, and a binder later
     calls through whatever the name resolves to in the *reading* module —
     a call-site stamp has no importable name. Options: `auto/hash` (a
     template, not callable), `P.hash` (wrong once `P` has its own), a new
     identity keyed by (comptime fn, type), or a mangled name. Whether
     `Set(hash by auto/)` equals `Set(hash = my_hash)` with `my_hash` itself
     `by auto/hash`; whether two modules' stamps of one (fn, type) are one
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
     existing `P.hash`.
  3. **When it is stamped**: the expansion runs before resolution and knows
     no call-site types. A checker-driven second round (std cache and LSP
     seams), a required written type (`Mut Set<P>(hash by auto/)`), or that
     desugared to a hidden `fn … by auto/hash` (the cheapest).
  4. **Generic and non-struct targets**: a `<T is Tuple>` template exists
     since 2026-11-09 [comptime-tuple], stamped through a `fn … by`
     declaration at the tuple type, or from inside another template by a
     comptime call [comptime-call], whose hidden fn (generated name, outside
     every overload set, memoized per (template, type) in the stamping
     module) is a precedent for decision 2; a generic
     struct's stamp fits a keyed slot since 2026-10-20, so a generic stamp
     at a call is a real option.
  5. **[implicit-with] pairing**: whether "stamped" is a source of its own,
     or a group spelling (`Hashed by auto/`) fills the whole group at once.
  6. **Typed overrides first**: a callee with two same-named implicits makes
     a bare `hash by auto/` ambiguous; and whether it applies at the top level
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
`[site]/to_str(value)` rather than interpolating an arm. Pre-existing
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
  auto/` warns "this code is unreachable" in the stamped `to_str` — `std/core/auto`'s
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
   from a forwarded own implicit first. `std/core/result`'s `joined` names its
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
   clashing name in emitted code may be affected the same way. (The wire
   predicates have read the checker's rows since N17b-3 S4e-1, 2027-01-19, and
   `examples/time` emits as before, so the old repro no longer exists; the
   by-span fallback is still the suspect.)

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
  would refuse `std/core/list`'s borrowing `iter` for it — naming the candidate —
  while accepting `std/core/set`'s snapshotting one. The machinery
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
- **3.** **`std/stream`** (built 2026-09-29), left: the writer pair for Salvo-produced bodies a host consumes,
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
  (or `self.k(…)`) meaning **"this file's module"** is narrower than what was
  rejected: one fixed meaning, no rung to know, and it stays short where a
  module path does not (`orders/pricing/size(xs)`). Options: leave it (the path
  is explicit and greppable, and a call needing the selector is rare by
  design); add `@mod`; or add `self.k(…)`, which already means "this handler" for a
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
   `Set<List<Person>>(List.hash(id_hash), List.eq(same_id))` when the user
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
  it, so in `if x is NonEmpty { x ::= -Mut }` (or a call there whose clause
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
  cycle passes through a `List` in that probe (direct recursion is built since N13c) and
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

A related recorded item: **two cuts inside the effect fusion** stay *reported* rather than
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
iter fn evens(xs: List<Int>) -> Int {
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

### 17 — Left by recursive unions (N13c, 2026-12-31)

Recursive named unions are built ([union-recursive], [rs-union-recursive]; COMPLETED.md 2026-12-31). Left:

- **Rust conversions of a boxed arm**: a rewrap, a row growth or a conversion between two unions that names a boxed variant
  with its payload is refused (`rs-union-recursive:not-yet`); only building an arm and narrowing to one box and unbox.
- **Depth**: values are acyclic, so `to_str`, equality and drop end, but each recurses per node; a long chain (100k levels)
  overflows the stack in derived code on both hosts. Accepted for now.
- **Linearity and recursion in one declaration** are not checked together; a linear arm in a recursive union is untested.
- **A recursive union with a row parameter, roots or `?` arms that build no ceiling** stays `union-decl:not-yet`.
- **A name narrowed past an exit to an arm that holds its own union** (`if e !is Neg { return 0 }` then `eval(e)`) is refused,
  `union-recursive:narrow-after`: the IR's narrowing after a branch names no arm, and the arm's payload has the union's own
  type, so neither the IR nor a backend can tell it from the whole value. Fix: carry the arm on the `After` narrowing.
- **Open defect, not recursion's: a name narrowed to a one-arm subset, as the payload of a tag over an optional of a union**
  (`type Inner = Num Int | Neg Int`, `type Outer = Wrap Inner? | Bare Int`, `if i is Neg { return Wrap i }`) is wrapped in
  `Some` twice on Rust (`Wrap(Some(Neg(Some(i))))`, a rustc error; Kotlin is right). Present on main before N13c.
- **Open defect: a tag application nested in a tag over an optional of a recursive union** (`Wrap(Neg(Num 2))` on `type Expr =
  Num Int | Neg Expr | Wrap Expr?`) gets no lift into the union: Rust emits `Wrap(Box::new(Some(2i32)))` and kotlinc fails
  (both loud). Bound through a local (`let n: Expr = Neg(Num 2)`, `Wrap n`) it runs.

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
(`src/core/x.sv`): `std/core/*` is implicitly visible in every file, std's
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
  is `Set<Int>(Int.hash, Int.eq)`; the pattern reading stays for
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

- **Parked by error traces** (user, 2026-12-17 and 2026-12-20; the record is COMPLETED.md "Design record: error traces"):
  - **A caller-location implicit** (Q5 (a): not now). A compiler-filled `Location` parameter, as Koka's `?kk-file-line` and Swift's `#line` do, so a trap in a helper
    (`halve`, a custom assertion, a std `?: unreachable!()`) names the call that was wrong and not the `assert!` inside the helper. A trace says where a failure travelled,
    not whom to blame for a trap; the two compose.
  - **A trace printer for `salvo run`.** A failure that ends a program is a trap or an uncaught actor fault, neither of which carries a trace today; a `try` at the top of
    `main` whose `Err` the program prints reads the trace with `ErrorTrace.from(r)?.to_str()` itself. Nothing prints one for the user.
  - **A std helper for the context pattern.** Throwing.md shows `throw(ConfigError { path, why }, cause = result)` written by hand at each layer; a std function that wraps a
    `Result`'s failure with context was left out (a std API decision).
  - **Actor faults** name their actor and member: the item "Then: actor faults name their actor and member" above.

- **Kotlin union arms allocate on every write** (user, 2026-12, to revisit after the named-unions build is done). A union arm is an
  immutable `data class X(override val value: …)`, so assigning a union variable (`o = n + 1` after `o is Int n`) builds a new arm and
  `copy(o)` shares the object. That keeps value semantics without copying on `copy`, but every assignment of a scalar arm allocates.
  Rethink the Kotlin rendering (mutable arms with copy-on-duplicate, inline/value classes for scalar arms, or another encoding).

- **Excluding non-transitive equality by construction** (user, 2026-11-28, from the union
  dispatch design, now §0ch's parked design, 11.7): with incompatible provenance tags (`provenance qualifier
  Ok<T> for T !canbe Err`), equality over a union holding an untagged arm and two incompatible
  tagged arms of one base is not transitive (`eq(ok(1), 1)` and `eq(1, err(1))` are `true`,
  `ok(1)` and `err(1)` unequal), so a `Set<Ok Int | Err Int | Int>` misbehaves. No rule is
  hardcoded for collections; instead the language should let a container exclude such element
  types by construction, the way `!canbe Mut` excludes `Mut` (a bound on `T` saying its equality
  is an equivalence). Not designed yet.

- **A by-name capture handed too** (user likes it, later; the roots-in-types
  record §5.4 "Parked", COMPLETED.md): a by-name capture whose root is also handed through a
  parameter slot could be handed too (`(q) -> q.hp < squad[0].hp`
  against `x: T in ?l` with `?l := squad`), rather than held.

- **Parked by the scopes-and-projections run** (2026-11-15/17; the
  reasoning is COMPLETED.md's "Design record: scopes and projections"):
  - **Field-set projections**: a projection onto several fields of one
    struct, spelled `fn advance(c: Mut { str, pos } in p)` (user,
    2026-11-26), the cross-function
    form of `alias { str, pos } = parsing` (Matsakis's view types; fields are disjoint by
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

- **Within-effect overload machinery** (P8b made two members of one name in an
  effect an error): `effect_member_name`'s suffixing and `effect_member_index`'s
  match by written parameter types in both backends and the checker can no longer
  be reached by a program; remove them.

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
  implicit that finds no candidate for a tuple could stamp `std/core/auto`'s comptime fn
  without being asked, making `Mut Set()` over a tuple work bare. Deferred
  because it is the one place a comptime fn would apply without a `by`, which round
  1 decided against for everything else; the remedy `hash by auto/, eq by auto/`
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
- **`const` struct fields** — announced (user intent 2026-09-19), not designed;
  `const` *locals* landed 2026-11-27 ([let-const], COMPLETED.md). Its first
  customer is recorded: the shareable-handler taxonomy's rung 1 keys on "no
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
  mailbox wedges and `self.k` deliberately contributes no deadlock edge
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
  workaround is still a rename each time — `hosttime.{rs,kt}`, then
  `throwsignal.kt` (now `try.kt`). The durable fix, unscheduled: namespace the runtime under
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
  will generate the seed. `std/test`'s `trapped_by` and the runtime's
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
