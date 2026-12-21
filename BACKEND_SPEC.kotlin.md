# Salvo Kotlin Backend Spec — Labeled Rules

The Kotlin interpretation of [LANGUAGE_SPEC.md](LANGUAGE_SPEC.md). Load
this file (only) when working on the Kotlin backend
(`crates/salvo-backend-kotlin`, `lib/std/**/*.kotlin.sv`).

Conventions:

* Rules repeated from LANGUAGE_SPEC.md keep their label; the sub-bullets
  here are the *Kotlin-specific* decisions, additive to the core rule.
* New Kotlin-only rules are prefixed `kt-`. Like all rule labels, they are
  referenced from code and tests (`grep -rn '\[kt-fn-mangling\]'`).

## Assertions

* [assert-trap] [kt-assert-trap] A failed assertion throws an
  **`AssertionError`** whose message is Salvo's: `expr ?: unreachable!()` lowers to
  `(x ?: throw AssertionError("salvo: value is absent at <module>:<line>:<col>"))`
  — not to `!!`, whose text is a bare `NullPointerException` — `assert!(c, m)` to
  `(if (!(c)) throw AssertionError("salvo: " + (m) + " at …") else Unit)`, and
  `unreachable!(m)` to the `throw` alone, which types as `Nothing` and so stands
  wherever a value is expected.
  * The `!!` that remains is the *implementation's* [kt-narrow-field-assert]: a
    narrowed field read where Kotlin's smart cast is unavailable, on a value the
    checker has already proved present. It can never fail, so it needs no message.
* [col-index-trap] [kt-index-trap] An array subscript is
  `xs[salvoIx(i, xs.size, "<module>:<line>:<col>")]` (`runtime/index.kt`,
  shipped when a program subscripts), which throws the Salvo text as an
  `AssertionError` instead of the JVM's `ArrayIndexOutOfBoundsException`.
  The array is a place (a local and field, tuple and index steps), so
  reading its size again evaluates nothing twice.

## Output layout

* [kt-package] Each module emits into its own Kotlin package
  `salvo.<module.path>` (`std/core/console` → `package salvo.std.core.console`),
  as `<module/path>.kt`. Cross-module name collisions are gone; the
  generated `unions.kt` lives in the root package `salvo`.
  * [mod-used-only] Only reachable modules that produce code are emitted;
    `unions.kt` is generated when any *emitted* file uses a wrapper size.
  * [kt-package-keyword] A path segment that is a **Kotlin keyword** is
    *mangled* with a trailing `_`, not backquoted: `package salvo.`throw``
    is accepted and then unreachable — `import salvo.`throw`.*` is
    "unresolved reference" — so escaping would ship code that does not
    compile [backend-never-wrong]. std's own `throw` module is the customer,
    found the day it left `std/core` (2026-09-26). Identifiers keep the backquote
    form; only path segments mangle, because a package is not an identifier
    position.
* [kt-ir] **The Kotlin emitter reads the IR** (IR record; the AST emitter it
  replaced was deleted 2026-10-06). It decides representation only — wrapper
  unions, `T?`, `StringBuilder`, `when`/`if` chains, `while (true)` loops,
  anonymous `fun`s for lambdas, `run {}` blocks for values, monitors, the
  actor classes and codecs — and every fact it renders (which declaration a
  reference names, which arm a narrowing reads, what a value's type is, what a
  boundary checks) is the IR's.
* [kt-imports] **References are fully qualified**, so a file imports
  nothing [kt-runtime-qualified]: a fn is `salvo.<module>.<fn>` — its
  own module's too [kt-decl-call-qualified] — a foreign type
  `salvo.<module>.<Type>`, and an aliased Salvo import leaves
  no trace (the reference is the declaration's own). A fn value of another
  module is a forwarding lambda, since a callable reference cannot name a
  package. (Before the IR the backend wrote one import per name, with
  renames for clashing names; qualification made all of that unnecessary.)
* [kt-decl-call-qualified] **Every call to a declared fn names its package**
  (2026-10-27, B1 census D11 and D13): `salvo.<module>.<fn>(…)`, the calling
  module's own fns included. Kotlin resolves a bare call to a local or
  parameter of that name holding a fn value (its `invoke`), or to a member
  of the enclosing class, before the package's fun, so a bare name could
  call something other than the declaration the checker chose: a `for` over
  a concrete pass inside a fn holding an implicit `?next` drove the
  implicit; `5.show()` and `main/show(5)` beside a local `show` called the
  local; a handler member calling the top-level fn of its own name recursed
  into itself — each where Rust, whose calls are `crate::` paths
  [rs-shadowed-call], called the declaration [backend-never-wrong]. A fn
  passed **by value** is `::name` at top level (a callable reference finds
  the package's fun even beside a local of the name) and a forwarding
  lambda inside a class body, where `::name` is the class's member. A call
  *through* a local (a fn value, an implicit) is the bare local. A Salvo
  local or parameter named `salvo`, `kotlin` or `java` — a root the
  qualified names go through — is emitted as `__l_<name>`, since it would
  otherwise capture every qualified name in its scope (kotlinc refused
  `salvo.main.f(salvo)`).
* [kt-fn-value-adapt] **A fn value whose parameter type differs in Kotlin
  from what its slot hands is a lambda that converts** (2026-12-02): `show(j:
  Json)` filling a `(v: Num) -> Str` (an implicit `?show` at `T := Num`,
  including one under an arm dispatch of a `(Json | Int)?`) or a `to_str(s:
  Int | Str)` filling a slot over the same arms in another order (`"a" |
  Int`, runtime `Str | Int`) is `{ __a0_: Num -> salvo.main.show(salvo.free.Free_Num_Txt.Num(__a0_)) }`,
  an arm wrapped into its union (`null` kept through `?.let`) or a union
  rewrapped [kt-union-convert]. A callable reference `::show` has the fn's
  own Kotlin type, which kotlinc refused for the slot. Non-generic,
  effect-free fns only; others keep the reference. Rust's fn values are
  closures that call through already ([rs-fn-param-convention]).
* [kt-stdlib-qualified] **The Kotlin stdlib the emitter calls is written
  qualified too** (2026-10-20, ROADMAP §2d item 14): `kotlin.run { … }` for a
  block in value position, `kotlin.error`, `kotlin.check`, `kotlin.TODO`,
  `kotlin.lazy`, `kotlin.Pair` / `kotlin.Triple` (tuples, as types and
  constructors) and `kotlin.collections.listOf` / `mutableMapOf`. Kotlin
  resolves a bare name to the file's own package before its default imports,
  so a program declaring `fn run` had its own `run` called by every
  value-position block — a stack overflow where Rust printed the answer
  [backend-never-wrong]. Extension calls (`x.let { … }`) need nothing: a
  Salvo fn is never an extension. Types the emitter writes bare (`String`,
  `Int`, `MutableList`) are not covered yet: ROADMAP records it.
* [kt-entry] `fn main() [use]` emits as `fun main()` with *no* effect
  parameters; the entry point is `salvo.<module>.MainKt` (`main.sv` →
  `salvo.main.MainKt`; the CLI prints it after compiling).
  * [cli-args] **When the program uses the `Args` effect**, the emitted entry
    is instead `fun main(args: Array<String>)`, and the body opens by
    capturing it — `salvo.SalvoArgs.set(args)` — beside the protocol prelude,
    before any user code runs. The JVM delivers argv only through this array
    (already program-name-excluded), and `args`'s `HostArgs` reads it
    back from the `salvo.SalvoArgs` holder (`runtime/hostargs.kt`, shipped
    only when the `RuntimeFeatures::args` flag is set; named to avoid
    colliding with the top-level `args` module's own emitted `args.kt`). The Salvo `main` signature
    is unchanged — this is purely the shape of the emitted entry. A program
    that does not use `Args` is byte-for-byte as before.
* [kt-build] **`salvo build` persists a jar + `sh` launcher** [cli-build].
  `compile(...)` (shared with `program_command`) runs `kotlinc` into the
  classes dir; `build_artifact` then packs those classes into
  `<out>/<name>.jar` with `jar --main-class <entry>`, and writes an executable
  `sh` launcher `<out>/<name>` running `java -cp "<abs classpath>" <entry>
  "$@"`. The classpath is **absolute** (the jar, the cached std library
  classes, host jars, and `kotlin-stdlib.jar`) so the launcher runs from any
  directory. `kotlin-stdlib.jar` is found beside the `kotlinc` on PATH
  (`../lib`, `../libexec/lib`, or `$KOTLIN_HOME/bin/..`); if it cannot be
  found the build errors rather than writing a launcher that fails at runtime
  [backend-never-wrong]. Only the program's own classes go *into* the jar —
  the std library classes stay shared on the classpath, so one std build
  serves many programs.
* [backend-companion] Companion `.kt` files next to a module's sources
  are copied verbatim into the output when the module is reachable. Because
  the file is emitted untouched, it must not collide with a module Salvo
  itself generates (an attempted overwrite is a codegen error — and since
  2026-09-26 *every* pair of emitted files claiming one path is refused at the
  end of emission, which is what catches a **runtime** file colliding with a
  std module: `throw.kt` met module `throw` and won it in silence, the second
  time that class of clobber bit): the Salvo
  module beside a companion therefore declares only names that produce no
  Kotlin of their own — `intrinsic` types, type
  aliases, qualifiers — so the companion is the sole source of that
  package's hand-written code. The platform host tree [platform-tree] is
  the same copy-verbatim mechanism, only generated by
  `salvo platform generate` rather than authored.

## Type mappings

* [op-elvis] [kt-elvis] `subject ?: rhs` is a `when` by the time a backend
  sees it [when-lowered], so it renders as any switch does: a Kotlin
  `when { test -> { … } else -> { … } }`, the kept arms' test in the first
  branch and `rhs` in the `else` [op-elvis-last]. On a `T?` the
  representation is a Kotlin nullable, so the test is a plain null check;
  on an `A | B | None` it is an `is` test of each kept wrapper arm
  (`x is Set.A || x is Set.B`), which a `null` fails. A `return` on the right is
  legal there for the same reason it is in Salvo [expr-escape].
* [op-safe-nav] [kt-safe-nav] A field-only `?.` chain renders as a **native Kotlin
  optional chain**: the lowered `when`'s `Switch` ([op-safe-nav], [when-lowered]) is
  recognized by its present arm's `Justification::SafeNav` and emitted as
  `receiver?.field?.field` — Kotlin's `?.` is already the whole short-circuit,
  so the `None` arm needs nothing. A `?.` **call** link does not fold into a
  native chain (a Salvo dot call is a free function, which `receiver?.m()`
  cannot spell), so it falls back to the generic `Switch` rendering — correct,
  if less idiomatic. So does a receiver stored as a wrapper of several value arms (a narrowed
  `Box | Num | None` read as stored, [op-safe-nav]): it is a `when` over the
  wrapper's tags.
* [expr-safe-pipe] The null-safe pipe `?>` lowers to the same reconstruction
  `Switch` shape as `?.`, but its present arm wraps an arbitrary pipe
  expression (`Present{…}`), not a `SafeNav`-justified field read, so the
  native-chain matcher never fires: `?>` always renders as the generic
  `Switch` (bind, `when`/`is`, `null` else) — correct output, carrying no
  backend rule of its own.
* [type-basic] Internal types map natively: `Str`→`String`,
  `Bool`→`Boolean`, `Int`/`Long`/`Float`/`Double`/`Char` keep
  their names, `Any`→`Any`, `Never`→**`Nothing`** — the JVM's bottom type keeps
  its own name (`emit_named_parts`).
* [kt-byte-unsigned] [type-byte] `Byte`→**`UByte`**, not the JVM's signed
  `Byte`. A Salvo `Byte` is an unsigned octet, and the JVM's is signed, so
  the naive mapping printed `-1` where Rust's `u8` printed `255` — a
  [backend-parity] break in the *text* a program produces. `UByte` is a
  stable value class (Kotlin 1.5+), it interpolates unsigned, and
  `to_byte`/`to_int` lower to `toUByte()`/`toInt()`, which agree with
  Rust's `as u8`/`as i32` case by case (low 8 bits kept, widened into
  0..255).
  * A `List<Byte>` would be a boxed `List<UByte>`, and a specialized
    `UByteArray` rendering is *not* available: `UByteArray` is not a
    `List<T>`, so it cannot reach std's generic list surface
    (`size<T>(List<T>)`, `get`, `add`, `iter`, `map`) on an erased-generics
    backend — verified with kotlinc 2.4 (`argument type mismatch: actual
    type is 'UByteArray', but 'List<T>' was expected`). That is why the byte
    payload is a type of its own [kt-bytes] rather than a rendering of a
    list (user decision 2026-09-15).
* [kt-deque] [col-deque] `Deque<T>` and `Mut Deque<T>` are both
  `kotlin.collections.ArrayDeque<T>` — one class, as for `Bytes` — so a
  `copy` of either is `ArrayDeque(d)` [kt-copy]; the surface is
  `addFirst`/`addLast`, `removeFirstOrNull`/`removeLastOrNull`, a bounds-
  checked `removeAt`, `getOrNull`/`firstOrNull`/`lastOrNull`.
* [kt-bytes] [type-bytes] (Since 2026-10-04 through std's host file
  `platform/core/bytes.kt`, whose `Bytes` and `MutBytes` alias the class
  below [platform-value-type]. In a host project a platform companion keeps
  its module path under `salvo/` — `salvo/core/bytes.sv.kt` — so it cannot
  collide with the runtime file of the same stem.)
  **`Bytes` and `Mut Bytes` both map to
  `salvo.SalvoBytes`**, a class shipped with the program
  (`runtime/bytes.kt`, emitted as `bytes.kt` whenever the program names the
  type — the `compare.kt` mechanism). One class for both shapes, so `Mut`
  needs no separate type and dropping it renders **nothing**: the
  `SortedSet`/`SortedMap` shape rather than the `StringBuilder` one
  [str-drop-mut].
  * What it is: a `ByteArray` plus a length (a growable byte buffer is not
    in the stdlib), with the unsigned reading applied at the boundary
    [kt-byte-unsigned].
  * `equals`/`hashCode` are **structural**, which is what makes `==` mean the
    same as on Rust's `Vec<u8>` [backend-parity] — a raw array would have
    compared by identity. It also carries `iterator()`, so `for b in data` is
    Kotlin's own loop [kt-iter-native], and `asString()` (strict UTF-8),
    `toHex()` and `toString()` (`[0, 255, 200]`, the text a `List<Byte>`
    printed).
  * `copy` is the copy constructor **for both shapes**: a plain `Bytes` may be
    the very object something else holds as a `Mut Bytes`, so identity would
    alias it [kt-copy].
  * An `Eff`/`Pool` is a scheduler index (an `Int`), so its copy is the
    reference itself — identity, like a scalar (found by `net`, 2026-09-26).
  * The constructors take an `Array<UByte>`, not a `vararg UByte`: a vararg of
    an unsigned type *is* a `UByteArray`, which still needs an
    `@ExperimentalUnsignedTypes` opt-in — at the *call site*, i.e. in
    generated code.
* [op-promote] Kotlin's own operator set covers the mixed widths
  (`Long.plus(Int)`, `Int.compareTo(Long)`, `Float.times(Double)`), so
  checker-recorded promotions (`ConvertStep::Promote`) emit **nothing**
  here — the step exists for Rust (mechanism differs, behaviour agrees).
* [type-lit-adopt] An adopted literal renders at its **checked** type — `1L`,
  `3.0`, `0.5f` — because Kotlin adopts less than Salvo does (a bare `1`
  initializes a `Long` `val` but does not conform to a `Long`
  *parameter*). [op-convert] lowers to `toInt()`/`toLong()`/`toFloat()`/
  `toDouble()`, whose semantics match Rust's `as` pairwise.
* [effect-at] Erased: the checker records the resolved effect per call
  (the `effects_passed` receiver), and emission is the ordinary member dispatch through
  the handler expression.
* [kt-mut-str] `Mut Str` maps to `StringBuilder`, through the same
  `intrinsics::mut_type_name` hook `Mut List<T>` → `MutableList<T>` uses
  [type-canbe-mut] — and it is the case that hook was *not* enough for:
  * `MutableList<T>` **is** a `List<T>`, so dropping `Mut` there is free.
    `StringBuilder` is not a `String`, so a drop emits `.toString()`
    ([str-drop-mut], `intrinsics::drop_mut_suffix`, applied to the
    checker's `ConvertStep::DropMut` — a bare name takes the suffix directly,
    anything else is parenthesized first). An optional `Mut Str` read
    where `Str?` is expected drops `Mut` on its present arm, `(v)?.toString()`
    (2026-10-10, [proj-opt-slot]: `show(get(ws, 0))` over a
    `List<Mut Str>` handed kotlinc a `StringBuilder?`).
  * `copy` of an optional copies its present arm, `(v)?.let { __c_ -> … }`,
    or is the value itself when the arm copies as itself; of a wrapper
    union, arm by arm (`v.let { when (it) { is Set.A -> … } }`)
    [proj-opt-slot]. A union whose arms are one type but for a projection, whose copy is
    one owned type, lands each arm's copy in the result's arm it is alike to
    (`(m).let { when (it) { is Set.A -> (it.value as
    String); … } }` for a `Str`), WP-C2's second part (2026-11-21). A value owned on
    some path (`Str in (xs | None)`, [proj-mixed]) is the value itself, and so is its copy.
  * A `BorrowAs` [proj-opt-slot] is the value itself — objects alias —
    except an arm whose `Mut` drop is a conversion (`Mut Str`), which
    converts, and an arm at another position in the target, which moves
    there (`borrow_as` in `ir_emit/mod.rs`).
  * `mut_str(...parts)` emits
    `StringBuilder(listOf(parts).joinToString(""))` — joined rather than
    appended one part at a time, so a `...spread` works through Kotlin's
    own spread operator [fn-variadic]. No parts at all is `StringBuilder()`.
  * The mutators are native: `append` → `.append(..)`, `clear` →
    `.clear()`, and `set` → a guarded `setCharAt` (which throws out of
    range, where Salvo's `set` writes nothing and answers `false`
    [col-bounds]), binding its arguments in a `kotlin.run { }` so a call argument is
    evaluated once and the guard is the expression's value.
  * `copy` of a `Mut Str` is `StringBuilder(sb)` [kt-copy]: identity would
    alias the buffer.
  * String indexes are UTF-16 code units here (`.length`, `substring`) and
    characters in Rust — the divergence `size`/`char_at` already had, now
    shared by `substr`/`index_of`/`set`. Astral-plane text is where the two
    differ; a `Char`-exact `Str` is a future decision, not a patch.
* [kt-str-slice] [str-slice] **A string slice is a `String`**: `substr` is
  the host's `substring` (2026-11-17). A `String` is immutable, so a copy
  of the run cannot be told from a view of it (equal content, nothing to
  alias); the JVM's `substring` copies the characters, and no view type
  exists in the runtime (a `CharSequence` view would break every `String`
  parameter it meets). A `Str in _` is a `String` like an owned one, and
  `copy` of it is the value itself. Rust borrows the run instead
  ([rs-str-borrow]); both print the same.
* [kt-none-unit] `None` as a return type is `Unit`; `None` as a union arm
  is nullability ([kt-union-nullable]). The two are separate cases: a `-> None`
  fn's result kept (`let v: None = f()`) is `Unit`, and so is a type variable
  bound to `None`; an `Option`'s `None` is `null` at every level, and the `None`
  value as an `Option`'s payload (`Some None` of a `None?`) is the inner `null`
  ([kt-option-box]).
* [option-arms] std's `Option<T>(s)` (a named union since N17f slice 3) keeps this form: the IR
  marks a union as the optional by its declaration (`IrUnion::option`), never by a flag on
  its arms, and an `Option<Str>(xs)` is the nullable of the element it views.
* [kt-option-box] **A nested optional** (the named-unions design record 9.1): `None` is `null`;
  `Some v` is `v` itself unless `v` is `null` or already a box, when it is
  `salvo.SomeBox(v)` (runtime `option.kt`, emitted with every program: `some`,
  `unsome`, `boxAs`, `someAt`, `someFirst`). `Unit` (a `None` bound to a type
  variable) boxes as the inner `null`, so a `None?` and an `Int??` hold `Some
  None` alike. Decided on the IR's resolved types:
  * An optional whose payload is known not to be optional (not a type
    variable, not an optional, not `None`) is Kotlin's `X?`, built and read as
    before: non-nested code is unchanged.
  * An optional whose payload may itself be `None` (`Int??`, `None?`,
    `List<Int??>`'s element) is `Any?`; one over a type variable stays `T?`
    (an unchecked cast lets a box pass as a `T` by erasure). Both are built with
    `salvo.some(v)` (cast to `T?`) where the IR places a value in `Some`
    (`Present`), and read one level down with `(salvo.unsome((x as Any?)!!) as
    P)`. `is None` is `== null` and `is Some` `!= null` at every level.
  * Kotlin infers a generic call's `T` from its arguments and casts the result
    to it: a generic call answering a boxing optional is read as `(call as
    Any?)`, and one whose argument holds a box and whose type argument may be
    `None` is cast back to the IR's result type. A boxing value placed into a
    generic struct's field or a sealed arm (typed `T?` at `T = Int?`, so `Int?`
    to Kotlin) goes through `salvo.boxAs`, which nothing casts on the way in.
    A lambda answering such an optional (spelled `-> Any?`) is cast with
    `salvo.boxAs<(P…) -> X?>(…)` to the slot's spelling, since the fn-typed
    slot it fills (`(It) -> T?` at `T = Int?`) is `(It) -> Int?` to Kotlin:
    the adapter filling a `?Next` over a `List<Int?>`'s walk is one
    [iter-option].
  * A native `?.` chain is not used where a receiver or the result boxes.
  * std's hand-written hosts that answer a generic `T?` build it with
    `salvo.some` (list, deque, map, sorted, and runtime's `Slot`, which stores
    its value as a `T?`), and the array and set-snapshot reads (`get`, `first`,
    `snapshot_at`) are `salvo.someAt` / `someFirst`. Hosts with concrete
    optionals (`bytes.kt`'s `UByte?`, `streams.kt`) need nothing. No std
    collection refuses a `null` element.
  * **Refused** (`kt-option-box:unsupported`), since a program's host code is
    hand-written and does not know the box [kt-host-abi]: its own platform fn or
    platform-handler member whose signature holds a nested optional, and a call
    of its own generic platform fn whose signature holds an optional of a type
    variable at a type argument that may be `None` or is a type variable of the
    caller's (the host's raw `T?` is right at every other `T`), and a member of
    its own generic platform effect that takes or answers such a `T?`. A `copy` of a boxing optional whose payload copies
    member by member is refused too.
* [type-str] Interpolation emits native Kotlin templates, using the short
  `$name` form when the interpolated expression is a bare identifier.
* [type-nullable] `T?` maps to Kotlin nullability: `is None` → `== null`,
  `x ?: unreachable!()` → a null test whose present side reads `x!!` and
  whose other side throws the trap.
* [type-tuple] [kt-tuple-class] Tuples of size 2/3 map to `Pair`/`Triple` —
  Kotlin's own, so a tuple keeps interoperating with the standard library — and
  every larger arity maps to a **generated data class**, `TupleN` (named
  `SalvoTupleN` until 2026-10-01, ABI D10),
  declared once per program in `tuples.kt` beside the union wrappers
  (2026-09-18; they used to be a codegen error).
  * A `data class` is what makes it a tuple rather than an object: structural
    `equals`/`hashCode` (so it is a `Set` element or a `Map` key on a `Pair`'s
    terms) and `componentN` (so `let (a, b, c, d) = t` destructures).
  * Its properties are `first`, `second`, `third` and then `v3`, `v4`, … —
    keeping `Pair`/`Triple`'s three names is what lets **one** index rule serve
    every arity [kt-tuple-component].
  * Ordering goes through `__salvoCompare_`, which reaches it by type test
    through the `SalvoTuple` marker interface (`compare.kt`) and compares
    `__parts_` lexicographically — there is no supertype Kotlin already knows,
    so naming the program's tuple *arities* would not have been enough.
    Emitting a generated tuple therefore emits `compare.kt` too.
* [kt-tuple-component] A tuple index ([expr-tuple-index]) emits the
  matching component name: `.0`/`.1`/`.2` → `.first`/`.second`/`.third`.
  A higher index is a generated tuple's `v3`, `v4`, … [kt-tuple-class]: since
  `Pair` and `Triple` have no `.3`, the index alone decides the spelling and no
  arity has to be looked up.
  * A narrowed tuple element always asserts
    ([kt-narrow-field-assert]): `Pair`/`Triple` components are `val`s, but
    kotlinc only smart-casts properties declared in the module being
    compiled, and these come from the stdlib.
* [type-array] `Array<T>` emits as Kotlin's `Array<T>` — always, including `Array<Int>` /
  `Array<Double>`. Decision (M7): no `IntArray`/`DoubleArray` specialization.
  Kotlin's specialized arrays are *unrelated types* to `Array<T>`, which
  would fracture generics, varargs/spread, and interop pass-through;
  boxing cost is accepted until profiling says otherwise (revisit with
  the Rust backend, where `Array<T>` maps to native arrays anyway).
* [kt-iter-native] A `for` over **data** — a `List<T>`, an `Array<T>` or a
  `String` — is Kotlin's own `for`, which accepts all three [iter-for-native].
  Everything else is a **pass**, driven by the `next` the checker resolved
  [kt-pass-loop]: there is no iterator type to map, since R5 deleted
  `Iter<T>`.
* [fn-overload-at] The caller-side override of overload resolution is
  **erased**: the checker records which declaration a call means, and
  mangling already keeps Kotlin from re-resolving it [kt-fn-mangling]. An
  *import alias* is kept by the emitter [kt-imports].
  * A call reaching past a **local** of the same name is the declaration's
    package-qualified name, as every declared call is
    [kt-decl-call-qualified]. (Until 2026-10-27 this said Kotlin needed
    nothing, because functions and properties are separate namespaces; a
    *fn-typed* local's `invoke` is not, and took the call.)
  * A named fn passed *by value* emits the resolved declaration's mangled
    name too, which is what makes `::name` right when the name is overloaded
    [fn-value-select].
* [kt-seq] std's sequence functions [seq-iterator]: the `List` fast paths
  are std functions (2026-10-04, [platform-value-type]) — `map`, `reduce`
  and (since 2026-11-17) `filter` Salvo loops; a kept element is the
  element object, so `filter` over a list of `Mut` elements answers places. The generic bodies are ordinary generic functions whose
  implicit `next` arrives as a trailing argument (`::next`, or an anonymous
  function for a minted origin — see [kt-pass-loop]).
* [implicit-intrinsic] An `intrinsic fn` filling an implicit parameter
  cannot be `::name`d — there is no Kotlin function — so it is passed as an
  adapter lambda whose body is the intrinsic's lowering
  (`{ __i0_ -> __i0_.getOrNull(__i1_) }` for `get(Array<T>, Int)`). A lowering that needs
  the call's *type arguments* has none as a value, so it is a codegen error
  rather than a guess [backend-never-wrong].
* [type-alias] Aliases expand structurally in the emitter too
  (`subst_ast_type`), matching the checker's expansion.

## Structs and variables

* [kt-camel] [name-camel] **Every Salvo value name is written in camel case**
  (user decision 2026-10-01, ABI D6): fns, effect and handler members,
  parameters, struct fields, locals and bindings — `read_to_str` is
  `readToStr`, `data_type` is `dataType` — so generated Kotlin reads as
  Kotlin and host code written against it does too. One function does it,
  `kt_ident` over `salvo_core::case::camel` (the mapping the checker's clash
  rule uses), which is why a name the emitter writes in several places agrees
  with itself. Not mapped: type names (already capitalized), names the
  compiler makes that start with `_` (`__p_`, `__a0_`), overload suffixes
  after `__` (`readTo__InStream_`), and the
  `TODO("implement E.member")` messages, which quote Salvo. A name the
  compiler makes from a value name is mapped like any (`std_console_`, an
  effect parameter, is `stdConsole_`). Rust keeps snake
  case. Hand-written host code follows: std's `platform/*.kt` override
  `rawReadLine`, not `raw_read_line`.
* [name-reserved] **Every name the compiler makes ends in `_`** (user
  decision 2026-11-13), so none is a name the program wrote and Kotlin never
  resolves a program's name to one: `kt_local` spells an IR local the
  compiler made with `salvo_backend::names::ir_local` (`v~2` is `v__2_`,
  `__first~1` is `__first__1_`; a fixed one, `__a0_`, as it is) and then
  `kt_ident`; the emitter's own names carry the `_` where they are made
  (`__Codec_Point_`, `__Msg_E_`, `__Mon_E_`, `__Platform_StdConsole_`,
  `__Stub_E_` and its `addr_`, `__lock_x_`, `__l_salvo_` for a local named
  like a package root, a codec of a message enum `__Codec___Msg_E__`, a
  qualifier's fn `Small_holds_` and its `Small_qualifies_`). A set's
  interface (`salvo.free.Free_Str_Int`, [kt-union-set]) is the exception,
  without the `_`, since host code may name it and it is deterministic.
* [kt-runtime-qualified] **Emitted code names the runtime by its package**:
  every type, object and fn of the `salvo` package — the codecs, the tuple classes `salvo.Tuple4`, `salvo.WireCodec` and the
  other codecs, `salvo.SalvoBytes`, `salvo.Try`, `salvo.Thrown`, `salvo.salvoIx`,
  the scheduler's `salvo.SalvoSched` — is written `salvo.X`, and no emitted
  file has `import salvo.*`. A declaration in the file's package beats a
  star import in Kotlin, so with the import a program's own `WireCodec`
  captured the runtime's and kotlinc refused the file; written
  `salvo.X`, the runtime's is a different name from any the program
  declares (its packages are `salvo.<module>`, never `salvo`). A local or a
  handler's state field named `salvo` is spelled `__l_salvo_` (before
  2026-11-14 the field kept its name while its reads were renamed, which
  kotlinc refused), so `salvo.` always names the root package. The runtime's own files are in `package salvo` and name each
  other bare.

* [struct-decl] Structs emit as `data class` with `val` fields (`var`
  under `Mut`, defaults as `= expr`, optional nullable defaults `= null`).
* [kt-struct-empty] A **fieldless** struct emits a plain `class`, not a
  `data class`: Kotlin requires a data class to have at least one
  primary-constructor parameter. Nothing is lost — with no fields there is
  no state for `equals`/`copy` to compare or clone, so nothing the modifier
  would have added is observable, and such a struct is a tag anyway (`is
  Marker` is a type test either way). Fixed 2026-09-07, when std's
  iterator protocol [iter-protocol] introduced the first one (`Finished`,
  since removed);
  before that, an empty struct emitted Kotlin that kotlinc rejected.
* [kt-float-eq] (Deleted 2026-10-06, §0j step 8.) A struct with a
  floating-point field used to **override** the data class's `equals` so that
  `NaN` and signed zeros agreed with Rust's IEEE derive. Equality on a struct
  is its Salvo `eq` and no code consults the host's, so the override is gone.
* [kt-ordered] **A struct's `cmp` is a Salvo fn** — stamped by `: Ordered<self>
  by auto/` [obligation-by] or written by hand — emitted as an ordinary Kotlin
  fn over its fields, so a data class no longer gains a generated
  `Comparable`/`compareTo` (comptime rounds, 2026-09-28; the `auto`-driven
  `compareTo` is deleted). What is left of the host's ordering is the runtime
  comparator, `salvo.__salvoCompare_` (runtime file `compare.kt`, emitted only
  when something needs it): `cmp(Str, Str)` reaches it, since `String.compareTo`
  is the wrong order (UTF-16 code units; Salvo's is code points). A `List`'s and
  a tuple's `cmp` are Salvo (2026-10-06; beside their types, `std/core/list` and
  `std/core/basic`, since 2026-10-27 [op-unique-shape]), and the generated
  `TupleN` classes carry nothing for ordering.
  * [op-order] [op-equality] A comparison operator is Kotlin's own (`a < b`,
    `a == b`) exactly when the checker resolved it to std's intrinsic
    `cmp`/`eq` at a basic type — the IR's `Op` — and the call otherwise: an
    enclosing `?eq` on a `Str` or `?cmp` on an `Int` is a call through the
    parameter (B3.3c, R10 D1), as the written `eq(a, b)` is.
  * [kt-op-arith] [op-arith] An arithmetic operator likewise (B3.3e): Kotlin's
    own `(a + b)` exactly when it resolved to std's intrinsic
    `plus`/`minus`/`times`/`divide` at a basic type, the call otherwise. The
    intrinsics, written out or passed as a value, are the same text
    (`((a) + (b))`); the JVM's integer arithmetic wraps by itself [op-wrap].
  * [kt-pow] [op-pow] `**` is always std's `pow` lowered as an intrinsic,
    keyed `base^exponent`. Kotlin has no integer power, so an immediately
    invoked lambda takes the operands as its parameters (each evaluated once,
    in order, and a nested `**` in an operand shadows nothing) and squares:
    `({ __b: Int, __e: Int -> if (__e < 0) throw ArithmeticException(…); var
    __x = __b; var __n = __e; var __r = 1; while (__n > 0) { … }; __r })(a,
    n)` — the low bits of the exact power, as Rust's `wrapping_pow`;
    `Double ** Int` is the same squaring in the Rust spelling's order (so the
    same bits), the reciprocal for a negative exponent; `Double ** Double` is
    `java.lang.Math.pow(a, b)`, the host's.
* [struct-spread] `P {...p, f: v}` emits as `p.copy(f = v)`. The shallow
  copy aliases `Mut` fields where Rust deep-clones, which is
  unobservable because the checker consumes the spread base
  [deduce-consume].
* [kt-mutability] `let` emits `val`, or `var` when the name is assigned or
  `++`-incremented anywhere in the fn (mutation pre-scan);
  `Mut List<T>` emits `MutableList<T>` and `Mut Str` a `StringBuilder`
  via `intrinsics::mut_type_name` [type-canbe-mut] [kt-mut-str]; `Mut`
  struct fields emit `var`.
  * A `Narrow` is a `val` too, and a `var` by the same scan: an `is T name`
    binding the fn steps or assigns (`var k: Int = o!!`), and a narrowing a
    step writes along with the variable [ir-narrow] (`++i is Idx(s)`: `var i_3`,
    then `i_3 = __new__4_` and `i = __new__4_`). An assignment writes only the
    variable's own `var`. A narrowed optional is no such narrowing: its step is
    a payload read, refused, and a binder's step writes the binder alone.
* [var-let-destructure] Tuple `let` uses native Kotlin destructuring; struct
  `let` lowers through a per-fn-unique `__destructuredN_` temp.
  * **A loop pattern** lowers through an `__elemN_` temporary instead — the
    header binds the element, the body opens with one `val` per name (a
    tuple's by component name [kt-tuple-component], a struct's by field), and
    a name the body assigns to is a `var`. Kotlin *could* destructure a `Pair`
    in a `for` header, but not the **pass-driven** header, whose element is a
    cast payload rather than a loop variable, and not a struct at all (a Salvo
    struct is a plain class, with no `componentN`) — so one shape serves every
    loop, and it is the Rust backend's shape too.
* [is-binding] `is T name` bindings emit `val name = subj as T` at the top
  of the matched branch (relies on subject purity); `while x is T name`
  re-declares the binding per iteration at the top of the loop body.

## Unions

* [union-struct-arm] **A struct-like arm is the arm class over its struct**: `data class Node(val value: Tree_Node)`
  with `Tree_Node` an ordinary top-level class (a flat name, since a dotted one would be the union's namespace
  `object`, which Kotlin cannot also make the sealed interface). A nested class is a later representation change.
* [kt-union-class] **A named union is its own `sealed interface`**, declared
  in its module beside the declaration, with a nested class per arm named by
  the arm's tag (`Number.Int`), never a payload's class made to implement it:
  `sealed interface Shape { val value: Any?; data class Circle(override val
  value: Circle) : Shape … }`. A generic union is generic (`Result<out T, out
  E>`, each arm `Result.Ok<out T, out E>`); a unit arm (no payload) is a
  `data object` over `Nothing` arguments whose `invoke(Unit)` answers itself,
  so every arm builds alike (`Shape.Done(Unit)`). Inside the declaration every
  type is written by its full path, since an arm class shadows the names its
  payloads use (`data class Int(override val value: kotlin.Int)`). A payload-less
  tag's own value is a class named by the union that declares it (`class
  Stops_Cancelled_`, held as `Stops.Cancelled(Stops_Cancelled_())`, its codec
  `__Codec_Stops_Cancelled_`), so a `struct Cancelled` beside it keeps its name
  [tag-unit-name].
  * Which unions: every named union the IR's tables hold ([ir-union-tables],
    read through the `Ty::Inst` of each IR type [ir-union-instance]) except
    `Option` (a nullable, [kt-none-unit]) and a declaration with literal arms (a
    literal union is its base value). `positional_only` and `borrowed` are
    the Rust backend's: a Kotlin value is a reference, and generic code is
    erased, so each declaration is one class for all its instances.
  * A union declared in a namespace (`namespace Shapes { type Shape = Shapes.Sq | Shapes.Ci }`)
    is the same interface nested in the namespace's `object`, to any depth (`Outer.Inner.Level`):
    `object Shapes { data class Sq(…); sealed interface Shape { data class Sq(override val
    value: salvo.main.Shapes.Sq) : Shape … } }`. Its arm classes are distinct from the namespace's
    structs of the same names (the payload is written by its full path inside the interface); every
    reference spells the nested path (`Shapes.Shape.Sq(…)`, `x is Shapes.Shape.Sq`), its codec class is
    named by the path joined with `_` (`salvo_main_Shapes_ShapeCodec`), and the factory object a host
    builds it with is named by the same joined path (`Shapes_Shapes`). A namespaced union is emitted by
    `emit_struct_namespace` with the namespace's structs, so a namespace holding only a union is an
    `object` too. (A union named like a namespace is refused, `name-kind:block` [name-kind].)
  * A subset is its ceiling's interface; a `when` over it ends in an `else`
    that throws. `Shape?` is `Shape?`. An arm's position in the type is
    turned into the declared arm by its tag, or by payload type in order. A
    recursive union held whole is its interface whatever its view spells a
    self-reference as (the view may expand it a level down, where the class
    names the union), and a re-lend of a sealed value into the same arms held
    through a projection (`S (Str in item) | …`, a borrowed map entry copied)
    is that object, no re-wrap (2026-12-31, N14e).
  * [kt-union-bridge] **Bridging**: where the IR passes a value of a sealed
    union to a slot of another interface with the arms (a set, or another
    declaration; the IR calls them one type) — a `let`, a `return`, a call
    argument — it is converted arm by arm (`x.let { when (it) { is
    Shape.Circle -> salvo.free.Free_Circle_Square.Circle(it.value as Circle);
    … } }`); a set's classes are its labels, so on a set's side only a tag the
    arm itself carries pairs by tag; a free union's member is read as the
    object, not its `value`. Each pairing must be proved: by tag where both sides
    know the arm's tag (a sealed side knows every declared tag; a positional
    side the tags it kept), the tag is unique on each side and both arms are
    one Kotlin type (one tag over two payloads is an error); else by a type
    (or a projection under other roots) that exactly one arm on each side has;
    else by position, only when every arm's Kotlin type is distinct on each
    side and alike in order. An arm with no such partner, two arms sent to one,
    or a side that is no union class (a bare payload, `Int?`) is a codegen
    error, never a guess: `View Str | Owned Str` renders both arms as `String`,
    so neither position nor the first arm of that payload decides. `None` into
    an optional union and a `Never` pass as they are, and a value that already
    is the sealed target is taken as it is (`is Shape -> it`).
  * **Wire** [kt-wire]: one codec class per sealed declaration,
    `salvo.unions.<pkg>_<Name>Codec` in `unions/<pkg>_<Name>Codec.kt`, the
    arm's tag as a `Str` then its payload (an unlisted tag fails the decode); generic declarations take their
    arguments' codecs.
  * **Hosts** [kt-host-abi]: host code builds and tests the generated classes
    (`Result.Ok(Unit)`, `FsError.NotFound(NotFound(path))`); `fs/host.kt` and
    `net.kt` do.
* [union-arm-reading] Kotlin: **a value of one arm is its union's object.** An `UnwrapArm` is a
  cast to the arm's class and a read of its value, `((x as Number.Int).value as Int)`, and a
  `WrapArm` the arm's construction, `Number.Int(v)`; a place narrowed to the arm it is held at
  (`Justification::Held`) is the same cast, bound. A cast that fails is the `ClassCastException`
  no program reaches: the value's type proves its arm.
* [kt-free-union] **A free union is its member's own object** (the named-unions design record 6.3, 9):
  no wrapper, typed `Any` (`Any?` with a `None` arm), an arm built as its member
  (`Outcome.Fail<Int, Any>(ParseError(at = n))`) and tested `is Member` (a generic member's
  arguments starred, a named union member its sealed interface). The arm index is the view's.
  Members are named types and disjoint, so the test proves the member.
  * Widening a row (`Outcome<Int, A | B>` into `Outcome<Int, A | B | C>`) rebuilds nothing:
    both sides are `Outcome<Int, Any>`, and a rebuild between two free unions is the value as
    it is when every source member lands in a target member of the same class. When one lands
    in a named union member instead (`A | B` into `N | B`, `type N = A | C`), the value is
    rebuilt arm by arm: `A` becomes `N.A(a)`, so `is N` holds of it.
  * **Members are disjoint classes**: a struct is a final data class with no supertype, and a
    named union is a sealed interface of its own nested arm classes (`Small`'s `Small.Circle`
    is no `Shape.Circle`), so no member's class is a subtype of another's. Two members of one
    class (`Box<Int> | Box<Str>`, which the checker refuses, `free-union:erasure`) or a member
    with no class are refused, `kt-free-union:member`: a free union never falls back to the
    positional wrapper.
  * **A member that is a union of one arm is the box of its declaration** (`type Count = Num
    Int`): such a union is its payload at run time (`Int`), so as a member of a free union it is
    wrapped in `__Member_Count_(value)`, a data class in its declaration's package
    (`unions/<package>.__Member_<Name>_.kt`, shipped when used), built where the member enters the
    union, tested `is __Member_Count_`, and read back with `.value`. Two such members over one
    payload type (`Count | Other`, both `Num Int`) are two classes. The IR keeps the member's
    declaration in the free instance's arguments (`Ty::Inst { key: "", args }`, each one-arm
    member an `Inst` of its key over its payload), which the view, its erased payload, does not.
    The wire is unchanged: `salvo.BoxCodec` (`unions/BoxCodec.kt`) writes the payload's bytes.
  * **A growing row** (below) holds its members as objects, so a call that binds a row a generic
    function grows to a member that is not one (a one-arm union bound alone, `Outcome<Int,
    Count>`, whose arm holds the bare payload) is refused, `kt-free-union:row`; bound with another
    member (`Count | Timeout`) it is a free union and its box. A function grows a row when its signature does, or when its
    body hands the row to a call that grows it (`fn f<...E>(r: Outcome<Int, ...E>) { g(r) }`,
    to a fixed point); an effect member grows what its signature or any handler's member of that
    name grows (the handler's type variables matched to the effect's by position). The check runs
    at plain calls, dot calls (`a.g()`) and effect member calls. A generic function is no value
    (the checker refuses `let k: (…) -> … = g`), so no fn value reaches one, and an actor's
    direct handler call is only its dispatch of a `send fn`, which cannot be generic.
  * **Row-generic functions.** A row's type variable `E` is a member's object: a function that
    adds to its row (`...E | Timeout`, [union-row]) is generated, its arm built through
    `salvo.member` (`unions/Member.kt`, shipped when used), since Kotlin knows `E` as a type
    that may be null. A throw row that grows stays refused, `union-row:grow-not-yet`.
  * **Wire** [kt-wire]: every union codec takes `allow: Set<String>? = null`, the arm names a subset admits, and an
    arm outside it throws `WireError`; `salvo.OneOfCodec` checks a union of literals; `salvo.RefusedCodec` encodes and never
    decodes (a subset no decoder can place a check on). A struct's codec over arguments takes each argument's allowance
    (`__Codec_Box_(salvo.unions.salvo_main_EventCodec(allow = setOf(..)))`), and `decode<T>` of a subset passes the allowance
    to the codec it builds. A host result or `Reply` answer of a subset type is checked at the boundary by writing the value with
    the type's codec and reading it back with the allowing one (`BoundaryCheck::Wire`), so the check is the wire's [union-wire].
  * **Wire** [kt-wire]: a member that mentions a type variable has no static wire name here and is refused,
    `kt-wire:generic-member-name` (Rust names it at the instantiation).
  * **Wire** [kt-wire]: `salvo.FreeCodec` (`unions/FreeCodec.kt`, shipped when used): the member's
    qualified name (`FreeArm(name, test, codec)`), then the member; an unlisted name fails the decode. A
    member that is a whole union of one arm is named by its declaration (`Count§main`; `wire_name` over
    `ir::unions::member_decl`), as Rust names it, never by the payload its box holds.
  * **Hosts** [kt-host-abi]: a free union in a program's own platform signature is refused,
    `kt-free-union:host` (the host would receive an `Any` and the member set would be
    unchecked).
* [kt-union-set] **A union no declaration names is the `sealed interface` of its set**, as
  Rust's is its free enum [rs-free-enum]: a structural `A | B` (a join, a lent or tagged set, a
  root-generic union's view) is one interface per member set, `salvo.free.Free_<labels>` in
  `free/<name>.kt` (written when the text names it), with one `data class` per arm named by its
  tag or its type's label (`Free_Str_Int.Str`, `Free_In_Out_….In`), numbered on a clash, a hash
  appended where the label is not exactly the members or passes 80 characters (one naming for
  both backends, `salvo_backend::set_names`). Before any module is emitted the IR's bare unions
  are respelled (`ir_emit/sets.rs`): a named instance with the same arms (borrows and tags
  compared as one spelling) is what the arms mean, unless its tags are not its payloads' labels
  and a free set the checker wrote has those arms; otherwise the set's instance, whose table is
  added beside the named unions', so `sealed`, `bridge`, the boundary checks, the factories and
  the codec read a set as they read a declaration. A bare union met outside the walked IR (a
  boundary plan's, a factory's type) is respelled the same way when it is read.
  * A union with a literal arm is held by its run-time arms (a base's literals one class named
    by the base, a joining open arm by its tag; `literal::runtime_groups`, as Rust's
    `runtime_arms`): its table lists those, so `Mixed = "x" | Fst Int` is a sealed interface
    `Mixed { Str, Fst }` and a union of literals collapses to its base before it is respelled.
  * A free union (`Ty::Inst` with no key) stays its members' objects [kt-free-union]: it is
    never respelled as a set. A member that is a type variable has no class, so such a union has
    no set.
  * The wire is the set's or declaration's codec [kt-wire]: the arm's class name as a `Str`,
    then the payload (the same bytes as Rust's, checked by `named_unions/wire_names.sv`).
* [kt-union-positional] **A union that reaches the emitter without an interface is an internal
  error**, `kt-union-positional:no-set`, reported once with a path that does not compile: no positional
  `UnionN` is generated, and no runtime file holds one.
* [type-union-arm-identity] An arm's index from the core is the interface's arm by position over
  the runtime union's non-`None` arms (literals collapse [type-literal]). An `is` test of one arm
  is `x is Set.Arm` (arguments starred), several arms an `||` chain; a narrowed read casts to the
  arm's class and reads `value`, `((x as Free_Str_Int.Int).value as Int)`, since `value` is
  typed `Any?` on the interface.
* [kt-union-convert] The union re-wrap (`ModuleEmitter::rewrap_by`) maps each
  source arm to a target arm as a `let { when (it) { is Set.Arm -> … }
  }` chain. For an IR `Rewrap` the map is the core's [ir-coerce]
  [union-arm-entry] (2026-12): source arm `i` enters `arms[i]`, and the
  reshape is a no-op only when the map is the identity (`Ok Int | Err Int`
  into `Err Int | Ok Int` holds one payload type in both arms and still swaps).
  A `BorrowAs` reads each arm from the position the core paired it with
  (`BorrowArm.from_arm`). Two declared unions of the same arms (`Verdict` and `Plain`, other
  payload claims) are two classes: a conversion between them is rebuilt arm by arm, never passed on
  (`other_class` in `rewrap_inner`). A re-wrap this backend builds itself (a fn value's
  adapter, a nested span) has no map and pairs by the same **arm identity**
  [type-union-arm-identity] — exact type, then `erase_eq`. Besides the plain one-to-one map it
  handles the flat↔nested spread of a union-spanning generic
  [generic-union-span] (the `...T` surface is retired, [union-generic]; this code is unreachable until N13b removes it): a source arm that is itself a bare union the target
  *spreads* (recurse into the inner value), and a target arm that is a bare
  union the source *collapses into* (re-wrap into the inner union, then the
  outer arm). An identity reshape — both sides render to the same Kotlin type
  and agree on `None` — is a no-op (flattening means a nested single-arm
  wrapper renders identically to its inner union). The mirror of Rust's
  [rs-union-convert]; both backends emit the same shape so a span generic
  runs identically.
  * [when-union-head] A wrapper union into **one** arm, with or without
    `None` (`Str | None | Int` narrowed to `Str?` by `is Str | None`), is
    that arm's payload, `null` kept: `x.let { when (it) { null -> null; is
    Set.Arm -> (it.value as T); else -> throw … } }`. It was a cast of
    the wrapper (`(x as String?)`), a `ClassCastException` at run time.
  * **A rebuild across ceilings** [union-convert] is the same re-wrap over the core's
    map, by tag; where an arm's payload is rebuilt too (`Rewrap.inner`), the payload is
    re-wrapped in turn inside the target arm's constructor (`rewrap_inner`).
* [kt-union-nullable] A `None` arm becomes outer nullability
  (`Set?`); exactly one non-`None` arm stays plain `T?` (no
  wrapper).
  * A `T?`-subject `when` lowers to a subject-less Kotlin `when` whose
    last branch becomes `else` (kotlinc demands one on expression `when`;
    sound because the checker proved exhaustiveness).
* [kt-mixed-arg] (**Unreachable since a value borrowed on one path and
  owned on another became `Str in (xs | None)`**, [proj-mixed]: a
  projection, so the value itself on the JVM; no union has arms alike but
  for a projection any more. The code is ROADMAP's leftover to delete.) [proj-mixed] [proj-mixed-eq] **A mixed value given where the
  call binds its type variable to the element is passed as its arm's
  value** (WP-KT of the roots-in-types build; `ModuleEmitter::mixed_elem_args`,
  `mixed_elem`, `mixed_value` in `ir_emit/mod.rs`, from `call`). A mixed
  union (`Str in xs | Str`, arms alike but for a projection, which
  Kotlin renders alike: `String`) keeps its two wrappers,
  so a test can tell the view from the owned value; but the wrappers are
  data classes, and comparing them would make a view of `"#3"` unequal to
  an owned `"#3"`. So an argument that is a mixed union at a top-level
  occurrence of a type variable (`(T in ?r)?`, `T`) is unwrapped,
  `(((u) as Set).value as String)` (`?.value as String?`
  where it has a `None` arm), when the call binds that variable to one
  type (`salvo.std.core.union.eq` for `eq<Str>(u, w)`, and `u == w`), or, for the
  call a fill for an implicit makes (no type arguments: `same`'s `?eq`
  filled with std's `eq`, `contains`'s inside), when the callee's result
  does not mention it. Either way not where a fn value over the variable
  is given one typed over the union (`twin(u, w, to_str = …)`, the lambda
  `(x) -> "${x}"` over the union): there, and where the call binds the variable to the
  union (`contains<Str | Str>`, `pick<Str | Str>`, `hp_or`), the wrapper is
  passed. The counterpart of Rust's [rs-mixed-arg], which lends each arm's
  value as a borrow under the same split; a struct's own `eq` (`::eq`
  over `P`) then gets the `P` it is typed over.
* [kt-narrow-field-assert] A narrowing ([ir-narrow]) is a typed `val`
  binding where the test held: `val n: Int = x!!` for a `T?`, the arm's
  payload for a wrapper union (`((x as Set.A).value as Int)`). One
  shape for locals, `val` and `var` properties and projections alike, so no
  read relies on a Kotlin smart cast (which a property refuses — "could be
  mutated concurrently"). The `!!` can never fire: the checker proved
  non-nullness, and an assignment through the name writes the storage and
  ends the narrowing ([flow-place-invalidate]).
* [kt-field-canbe-mut] A `T canbe Mut` field [struct-field-canbe-mut] is one
  property for both shapes of its struct, declared at the **plain** `T`'s
  rendering (`var items: List<Int>`): a `Mut` struct stores a
  `MutList`/`MutableList` there, which is a `List`. A read the checker typed
  `Mut` casts back (`(b.items as salvo.platform.std.core.list.MutList<Int>)`,
  under the fn's `@Suppress("UNCHECKED_CAST")` [kt-suppress-cast]); an
  assignment target is the property itself. A type whose `Mut` rendering is
  *not* a subtype of the plain one (`Mut Str`, a `StringBuilder`) is a
  codegen error: declared at `Any`, the data class's equality would compare a
  builder by identity.
* [when-union-subject] `when` over a wrapper union lowers to Kotlin
  `when (subj)` over the sealed wrappers; kotlinc re-proves the
  exhaustiveness the checker established ([when-exhaustive]). An exhaustive
  Salvo `when` with no written `else` arrives from the IR with an explicit
  `Else` arm ([ir-switch], an `Unreachable` trap), which the emitter prints
  as `else -> { throw AssertionError(...) }`; the emitter's own fallback
  `else` is now a safety net for any future else-less value-`when`, not the
  normal path.
  * An `over` call ([call-over-cells]) arrives as a condition chain of
    `Test`s, printed as any subject-less `when`; its trap `else` is an
    `Unreachable`, as above. Nothing in the emitter knows of `over`.
  * A nullable (`T?`) subject has no wrappers to match on, so it lowers to
    a *subject-less* Kotlin `when` on null tests with the last branch as
    `else` — the same construct [when-condition] uses, reached from the
    other direction.
* [when-condition] [kt-when-cond] A subject-less Salvo `when` is a
  subject-less Kotlin `when`: `cond -> { … }` arms closed by
  `else -> { … }`. The source shape survives, and since the `else` is
  mandatory the result is a Kotlin *expression* in value position with no
  `else null` filler — unlike a value-position `if` chain without an
  `else` ([expr-if-else-none]). `is`-binding declarations and arm shadowing
  locals [kt-widen-shadow] go at the top of their arm exactly as in an `if` branch.
* [kt-inc-dec] Kotlin has `++`/`--` in both fixities with the same value
  semantics as Salvo's [op-inc-dec], so they render directly (`i++`, `++i`,
  `i--`, `--i`) in both statement and value position.
* [kt-interp-to-str] A non-native interpolated value [interp-to-str] is
  wrapped in the `to_str` the checker resolved (std's `List` renderer lowers
  to `joinToString(", ", "[", "]")`). A derived struct [interp-struct]
  renders as a string template over its fields — *not* the data class's
  `toString`, which prints `Person(name=ann)` and so would disagree with
  Rust.
* [kt-suppress-cast] A union payload read through a **star-projected** arm
  (`is Set.A` leaves `value` at `Any?`) casts back to the arm's type;
  when that target is a *generic parameter* (erased at run time) or a
  *parameterized type* (whose arguments are), kotlinc reports an unchecked
  cast — in code the author cannot edit. And where the target *is* concrete,
  kotlinc's smart cast has already given the payload that type, so it reports
  the cast as **useless** — the same class of noise from the other direction.
  The emitter notes every payload cast as it renders it (generic loop element
  reads, `when`-arm and `is` bindings, re-typed place shadows, and narrowed place
  reads) and prepends `@Suppress("UNCHECKED_CAST", "USELESS_CAST")` to the
  enclosing emitted function, so generated code stays warning-free whichever
  warning applies. Soundness is not delegated to the cast: the checker proved
  the arm before the emitter spelled it.
  * Both halves were found by std's filesystem (2026-09-14): its narrowed
    reads of a nested error union drew the unchecked warning from a site that
    noted nothing, and `to_str`'s concrete arms drew the useless one — in
    std, which must compile clean.

## Control flow

* [loop-do] [kt-do-while] A `do` loop is Kotlin's own `do { … } while (c)`:
  the emitter reads the IR's flag loop back with `salvo_backend::do_while`
  (the flag's `Let` and the `Loop` marked `LoopKind::DoWhile`) and writes
  neither the flag nor its test. Kotlin's `continue` reaches the condition,
  as Salvo's does, and a narrowing the body reads is the IR's `val` at the
  read, not a smart cast (Kotlin does not carry the condition's test round
  the loop).
  * **The flag loop is kept** (`while (true)` with the `__first__N_` test at
    its top) when the test runs statements of its own (a temporary or a
    narrowing the condition needs), and when the condition's text names a
    local the body declares at its top level: Kotlin's condition is in the
    body's scope, so it would read the body's `val` where the program reads
    one declared before the loop. Since [name-reserved] (2026-11-13) that
    cannot happen: no shadowing [var-no-shadow] keeps a program's own names
    apart, and a name the body's IR declares (a narrowing `v~3`, spelled
    `v__3_`) is never one the program wrote, as `v_3` once was. The check
    stays as a guard.
* [loop-while-value] [kt-loop-value] Kotlin loops are never expressions, so a
  value-position loop lowers to a `run {}` block: a `var __loopN_` result
  local is assigned by the body's tail expression and by each
  `break value` (assign-then-`break`); with an `else`, a `__loopN_ran_`
  flag guards an `if (!__loopN_ran_)` block whose tail also assigns.
  * The local is a *nullable* temp initialized to `null`; when the
    checked join type has no `None` arm the block ends `__loopN_!!`,
    otherwise plain `__loopN_`. A `None`-typed or unchecked join uses
    `Any?` (pass-through, [type-unknown-lenient]).
  * `None`-typed tails/break values have no Kotlin payload: the
    expression stays a statement and the local is assigned `null`;
    `Never`-typed tails never fall through and stay statements.
  * Statement-position loops keep the plain Kotlin loop; an `else` needs
    only the ran-flag (no `run {}`); a `break value` whose loop value is
    discarded evaluates the operand for side effects only.
  * A block whose trailing expression is a loop routes it through the
    value lowering (`emit_value_block`), since the Kotlin block value
    would otherwise be the loop *statement* (`Unit`).
  * `break` routing uses an emitter stack of enclosing loop result
    locals, mirroring the checker's loop stack; `__loopN_` ids are
    globally unique per file. Bare `return` inside a value-position loop
    in an iterator body is not re-targeted to `return@iterator` yet
    (shared limitation with all value blocks).
* [kt-exit-finally] Code the compiler owes at a block's exits is wrapped
  rather than spliced: the rest of the block goes inside
  `try { … } finally { owed }`. The JVM runs `finally` on the normal path and
  on every `return`/`break`/`continue` leaving the block, so one construct
  covers all exits and nothing is duplicated per exit the way the Rust splice
  is [rs-exit-splice].
  * The only source today is the release a `for` owes an iterator it owns
    ([linear-group]; the `defer` statement was the other until it was removed
    from the language, 2026-09-10 — nesting one `try` per registration is what
    gave that construct its LIFO order for free).
  * `try` is an expression in Kotlin, so a value-position block keeps
    working: the block's value is the `try` block's tail
    (`emit_value_stmts`), and a loop-body value block assigns its result
    local inside the `try` (`emit_loop_body_stmts`). Lambda block bodies
    wrap the same way (`emit_lambda_stmts`).
  * **Known divergence** (accepted, user decision 2026-09-04): `finally`
    also runs while an *unexpected* exception unwinds — an index-out-of-
    range out of a std intrinsic, say — where the Rust splice does not run on
    a panic. Salvo has no `catch`, so side effects during a crash are not part
    of a program's meaning.
* [qual-retype] [ir-retype] [kt-widen-shadow] A re-typing emits nothing of
  its own: the IR's `Retype` statement is spelled by
  `salvo_backend::retype::spell_as_narrowings`, as the `Narrow` of the local
  it binds where it binds one, and as nothing otherwise; a `Mut` drop is
  then converted at each read that needs the plain type (a
  `StringBuilder`'s `.toString()`), not once at the statement (a fresh
  `val s2 = s.toString()` is an option, not built: ROADMAP). A `::=` with a
  written type or the bare form is an assignment of the converted value,
  emitted as any assignment is. Where
  it peels a wrapper arm (`when nested { is Good { nested ::= -Good … } }`), the
  arm test has already bound the subject to a **shadowing `val`** at the top
  of the branch (`val nested = nested.value as Set`), so reads
  of the subject and any nested `when` see the inner value; where it did not
  (a value the flow narrowed per read), the IR rebinds the place at the
  re-typing and the shadow is emitted there. Kotlin warns about the
  shadowing; the alternative — a fresh name — would need every read in the
  branch rewritten. The cast cannot fail: the arm test just proved the arm.
  * **Dropping `Mut`** is a conversion where Kotlin renders `Mut` as a type of
    its own (`StringBuilder`'s `.toString()` [kt-mut-str]); the reverse, a
    plain value assigned into `Mut` storage [var-drop-assign], builds it
    (`StringBuilder(s)`, `(xs).toMutableList()`).
* [fn-effects] [kt-fn-effect-params] A fn type's effects are **leading
  parameters** of the Kotlin function type: `(s: Str) [Logger] -> Str`
  renders as `(Logger, String) -> String`, a lambda as
  `{ logger: Logger, s: String -> … }`, and the call passes the handler
  first. The JVM would let a closure capture the handler instead; threading
  keeps one mechanism on both backends (user decision 2026-09-04), and the
  checker's model — "the call supplies the effect" — is then the same story
  everywhere.
  * A **named fn** passes as a `::name` reference when its effect list
    matches the expectation (its own effect parameters already come first);
    when it declares *fewer* effects, an adapter lambda takes what the
    caller passes and forwards what the fn needs.
  * Inside a lambda body an effect resolves to the lambda's own parameter
    (innermost-first lookup), not to the enclosing fn's.
  * [effect-member-overload] **An effect's member as a value** (an implicit
    it fills, or `E.m` written at a fn-typed position, R10 D3) is the one
    closure that *does* capture a handler: the value carries its handler, so
    its type has no effect parameter, and the IR hands the emitter an
    ordinary `Lambda` calling the member through the captured instance —
    `render(p, fun(__m0_: Point): String { return fmt.toStr(__m0_) })`, the
    instance being the effect parameter or a `use`'s `__handle__N_`. Nothing
    Kotlin-specific was needed.
* [throw] [kt-throw-return] A throwing fn **returns its outcome**, as Rust's does
  [rs-throw-controlflow]: `fn f(..) [Throw<M>] -> T` is `fun f(..): salvo.Try<T, M>`, a
  `None` result is `salvo.Try<Unit, M>`, and a fn type with `Throw<M>` answers the same
  (`(Int) -> salvo.Try<Int, M>`). `Throw` is never a handler parameter, and the effect
  declaration emits no interface (it has no handlers). Nothing is thrown as an exception: a
  throw that is not caught by a `try` is a return value, and traps stay `AssertionError`s.
  * **`salvo.Try<T, M>`** is a `@JvmInline value class` over one `Any?` (`runtime/try.kt`,
    emitted once per program as `try.kt`, package `salvo`, with `salvo.Thrown<M>`): the value
    itself on success, a `salvo.Thrown` marker holding the message on failure. A success
    allocates nothing and a reference value is not boxed; a primitive `T` is boxed through
    the `Any?` (a primitive-specialised answer is a later optimisation, ROADMAP). Neither is
    ever a Salvo value, so `value is Thrown<*>` tells them apart. The marker carries the
    message and the failure's trace [kt-trace].
  * **Cost** (measured on a loop of two nested throwing calls, 10^8 iterations): with the JIT inlining,
    a success costs the same as the exception shape it replaced (1.0x) and a failure 1.0x to 1.2x
    with the trace; with inlining off the worst case is 3.5x for a primitive `T` the callee unwraps
    and 1.8x where the call is forwarded. Std's bytecode grows 0.5%; a throwing call site grows by
    about 107 bytes over the exception shape (about 121 in all).
  * `throw(m)` is `return salvo.Try(salvo.Thrown(m, TRACE))`, or `return@__tryN_ <Err of m>`
    inside a `try`. A call of a throwing callee (a named fn, a fn-typed local, a lambda parameter) is
    `salvo.orReturn(call) { __m_ -> <propagate> }`, an inline fn whose lambda leaves the caller
    (a non-local `return`): the value of the call on success, and on failure the message
    placed into the landing row (`into_row`, the role of Rust's `into_union`: an arm of the
    row's union by its member declaration or its type, a sub-union rewrapped) and returned, or
    left to the innermost `try`. The expression keeps its place in the evaluation order, so no
    hoist is needed.
  * **Forwarding.** A call that is the whole of a `return` (or of a body's value), with no type
    arguments, whose callee throws the caller's message type and answers the caller's result
    type, is returned as it is, no unwrapping and no new `Try`: `return salvo.main.leaf(n)`,
    or `return salvo.passTry(salvo.main.leaf(n), ELEMENT)` where the call has a site
    [kt-trace] (a failure gets the call's element, a success is the same value). Any other
    call unwraps and wraps again.
  * `try { … }` is `kotlin.run<Outcome> __tryN_@{ … }`: the body's tail is the `Ok` arm, a throw
    in it is `return@__tryN_ Err(message)`, and a throw in a nested `try` leaves that one, the
    innermost [throw-try-innermost]. `break`, `continue` and `return` in the body leave the loop
    or the fn around the `run`, as `finally` blocks run on all of them [kt-exit-finally] (kotlinc
    allows non-local `break` and `continue` through an inline lambda; it refuses `return@label`,
    `break` and `continue` across a non-inline one).
  * **A lambda answers its own `Try`**: a throw in a non-inline lambda leaves that lambda,
    never the `try` it is written inside, as on Rust's closures. A lambda whose slot has
    `Throw<M>` is `fun(..): salvo.Try<R, M>` whether or not its body throws (the slot is a call's
    parameter type at its type arguments, a `let`'s written type, or a `return`'s type), and a fn
    value that cannot throw filling such a slot is wrapped to answer one; the `try` labels in scope
    are those of the lambda body alone. A fn-typed local is called as a throwing callee when its
    recorded type says so, and a local whose type is not recorded is refused.
  * **A generic row** is spelled with the parameter (`fun <E> f(..): salvo.Try<Int, E>`) and
    bound by the call: the callee's row is substituted at the call's type arguments and the
    message placed into the landing row, as on Rust. A message that holds the parameter
    (`Throw<List<E>>`) and a generic throwing fn taken as a fn value need nothing more. A call
    whose type arguments the IR does not hold is refused as unsupported.
  * [test-body-throw] A test body that throws more than `Failure` reaches the emitter as a `try`
    whose `Err` arm is switched over the row, each member thrown as a `Failure`: the nodes above,
    with no rule of the backend's own.
  * A release a loop owes inside a `try` body runs when a throw leaves it, because it is a
    `finally` [kt-exit-finally].
  * Host `.kt` code that builds or reads a throwing answer uses `salvo.tryOk(v)` and
    `salvo.tryThrown(m)`, which take and return no value class (an extension function on one,
    or a function taking one, has a mangled name Kotlin callers cannot write). No host file
    does so today (a `platform fn` may not declare `[Throw]`).

## Qualifiers

* [error-trace] [kt-trace] **A failure is a `salvo.Thrown<M>`**: the message (`message`) and its
  `salvo.Trace?` (`trace`), from `try.kt`, which is emitted with any program that throws or holds
  std's `Result`. It records what Rust's `trace.rs` does [rs-trace-thrown], with the same caps, the
  same element text and the same `parts` the reader builds the structs from [error-trace-read].
  * A `salvo.Trace` is one node of an immutable list, newest first, so a copy of a `Result`
    shares it and two copies that rethrow independently do not disturb each other. An element
    is the compiler's constant string `kind\u001Fmodule:line:col\u001Ffunction`
    [error-trace-element]; a site costs no table and no object. A trace holds at most 64 nodes:
    a push beyond rebuilds the outer part over the 16 innermost (O(64) per push) and counts the
    dropped elements in `omitted`. The garbage collector frees the list, so there is no
    iterative drop.
  * [error-trace-returned] [kt-trace-returned] **A returned `Result`** is `salvo.returnedAt<R>(<value>,
    ELEMENT)` (the IR's `Returned`): an `Err` is answered by a new `Err` over the same payload whose
    trace is the old one with the element pushed (`salvo.Traced.retraced`, so a copy that shares the
    first object keeps its own trace), an `Ok` is the same object.
  * `throw(m)` is `salvo.Thrown(m, salvo.traceStart(ELEMENT))`; `throw(m, cause = r)` is
    `salvo.traceCause(ELEMENT, <trace of r>)`; `r ?: throw(_)` is
    `salvo.traceContinued(<trace of r>, ELEMENT)` [error-trace-continue]. A call's failure arm is
    `salvo.thrownPassed(__m_, ELEMENT)` (the element added to the marker's trace; a message that
    is converted into the landing row builds a new `Thrown` over `salvo.tracePush(__m_.trace,
    ELEMENT)`), and a `try` adds its `caught` element as it builds the `Err`. A throw or a call
    with no site keeps the trace as it is. **The success path gains nothing**: a call's value is
    unwrapped as before, and a trace is only allocated on a failure.
  * [error-trace-read] `ErrorTrace.from(r)` is
    `salvo.std.throw_.errorTraceOfParts(salvo.traceParts(salvo.traceOf(r)))`.
* [error-trace-store] [kt-trace-hidden-field] **The `Err` of std's `Result` holds the trace in
  its body**: `data class Err<T, E>(override val value: E) : Result<T, E>, salvo.Traced { override
  var trace: salvo.Trace? = null }`, and no other union's class has one.
  * A property in the body of a data class is no part of its `equals`, `hashCode` or `toString`, so
    equality, hashing, ordering, `when` and interpolation of a `Result` ignore the trace without
    further code. The constructor takes the payload only, so every `Err` a host file builds, a
    codec decodes and a `MakeUnion` writes has no trace (`null`).
  * **Set** by `salvo.withTrace(Err(m), trace)` where a `try` builds its `Err`, once, before the
    value is visible to anything else. **Carried** where an arm is rebuilt into another `Result`
    (a widening or conversion, a copy, a borrowed-form read): `salvo.carryTrace(it, <rebuilt
    arm>)`, which shares the source's trace. A narrowed `Err` used whole as its `Result` is rebuilt
    from the payload and then given the trace the narrowing bound: `salvo.carriedTrace<R>(<rebuilt>,
    <trace local>)` (the IR's `CarryTrace`). **Dropped** where the target is no `Result`
    (the free union `Ok T | Err E`).
  * **A narrowing that binds a trace** reads `salvo.traceOf(r)` into its local before the narrowing;
    Kotlin moves nothing, so a `cause = r` read later reads the same trace.
  * [error-trace-wire] The generated codec encodes the payload only and decodes an `Err` with no
    trace, so only a remote proxy (which encodes) drops it; an in-process send passes the object.
* [qual-erasure] Qualifiers erase entirely from emitted Kotlin; wrapper
  arm choice, casts, predicate calls, and mangled names are what survive.
  * **Refinements [qual-refn] reach output only through that list.** A
    `refn` adds no call, no check and no wrapper: it decides which overload
    the checker picks, and a refined claim is *trusted*, so no `qualifies`
    call is emitted where one applies. There is nothing for this backend to
    lower — which is a consequence of refinements being restricted to
    *state* qualifiers, since `Mut` is the one qualifier that does not
    erase.
* [kt-fn-mangling] **Overload dispatch is the checker's, and Kotlin must not
  get a second opinion.** Every overload a module emits has a Kotlin name of
  its own, by the shared rule [fn-emit-name] (`label__EvenInt_`,
  `fullName__SurnamePerson`), and a file never imports two fns under one name
  [kt-imports], so Kotlin never resolves between Salvo overloads.
  * Sharing a name is unsound even when the erased parameter *strings*
    differ, because Kotlin then resolves by **Kotlin's** type lattice:
    two Salvo types with no subtype relation at all can map onto Kotlin
    types that have one (`List<T>` → `List<T>`, which *is* an `Iterable`, and
    what a former `Iter<T>` mapped to). A delegation whose argument lowered to
    the same Kotlin type therefore re-resolved to the *delegating* overload:
    infinite recursion, with no diagnostic anywhere [backend-never-wrong].
  * Unchecked (arity-fallback) calls to a suffixed overload would emit the
    base name — known leftover, shared with [rs-fn-mangling].
  * A predicate qualifier's `Q_qualifies` keeps the plain name and overloads
    on the JVM parameter type (`[is-qualifies]`); a qualifier is declared once
    per subject.
* [kt-nested-dot-name] A namespaced struct [name-dot] emits as a Kotlin
  **nested** class inside its namespace's class or object — never `inner`, which
  would capture an outer instance and could not be constructed on its
  own. The namespace is an `object` holding its members; the member
  is declared under its own segment (`data class Id(...)`) while every
  *reference* keeps the dotted spelling (`Environment.Id`), which is
  valid Kotlin nested access and needs no import beyond the module
  wildcard [kt-imports].
  * **Any depth** [mod-namespace]: `Outer.Inner.Thing` nests an `object`/class
    tree (`object Outer { object Inner { data class Thing … } }`), and the
    reference keeps the full dotted spelling. A `namespace X { … }` block is
    an `object X` (a struct and a block of one name are refused [name-kind], so no
    struct's class is reopened). The recursive emitter (`emit_struct_namespace`)
    reads the authoritative namespace set from `ir::Module.namespaces` — a
    flattened dotted name alone cannot say whether a prefix is a namespace
    alone or also a struct.
  * A **namespaced free fn** does *not* nest: unlike a type, a function has no
    dotted-path requirement, so its name is **flattened** to underscores
    (`Outer.Inner.make` → `fun Outer_Inner_make`, and every call the same) —
    mirroring the Rust backend. The namespace still keeps the name unique, and
    no `object` has to hold the fn [mod-namespace]. A `platform fn` of a namespace is called under the same
    flat name (`platform fn List.get` is `fun List_get` in the host file), so one host name serves both backends.
  * Namespaced *qualifiers* emit nothing (qualifiers erase
    [qual-erasure]); they only reach output through mangling, where the
    dot canonicalizes to the flat spelling
    (`label__EnvironmentTag_`) [fn-emit-name].
* [kt-intrinsic-key] An `intrinsic fn` is lowered by the arm of `intrinsics::fn_call` that names its **full flat
  name** and the base type of its first parameter (`("Int.plus", Some("Int"))`, `("List.Mut.new_empty", None)`), as on
  Rust [rs-intrinsic-key]; the same two tests pin it.
* [is-qualifies] Each predicate qualifier's `qualifies` fn emits as a
  top-level `fun Q_qualifies(...)`; a predicate `is` check becomes a call
  (multiple qualifiers `&&`-chain).
* [is-qualifies-effects] `qualifies` effects are threaded as leading
  handler arguments of the `Q_qualifies` call.
* [qual-field-override] Field-override accesses emit a cast + assert:
  `(person.surname as String)`.

## Effects

* [effect-decl] Effects emit as Kotlin `interface`s. The throw effect is the
  exception: it emits nothing, since it has no handlers [kt-throw-return].
* [effect-handler-generics] A generic handler is constructed **at** a type:
  `Plain<Int>(args)`, from the type arguments the checker resolved for the
  `use` site — written even where Kotlin could infer them from the
  constructor arguments, because the emitter does not reason about the
  target's inference and a handler with no arguments leaves nothing to infer
  from. Erasure removes a type argument from the JVM, not from the *source*:
  `val h: Show<Int> = Plain()` is a kotlinc error, so Kotlin needs this as
  much as Rust does (fixed 2026-09-06 — it was a shared defect, not a Rust
  one).
* [kt-handler-class] All handlers — intrinsic ones included — emit as
  Kotlin *classes* (never `object`s) and are instantiated at their `use`
  site; state fields become `private var`, constructor params
  `private val`.
* [kt-handler-template-return] An `intrinsic handler` member with a return
  type wraps its `intrinsics::handler_member` body in `return kotlin.run { … }`:
  `run` yields the block's last expression, so both single-expression
  bodies (`kotlin.random.Random.nextDouble()`) and statement-sequence
  bodies work unchanged. Members without a return type keep their plain
  statement body.
* [kt-effect-params] Effect dependencies become leading function
  parameters named after the effect type (`Random<Int>` → `random_int`);
  `use` emits `val <name>: <EffectType> = Handler(...)`; effect member
  calls dispatch through the resolved handler expression
  (`random_int.next_random()`).
  * [effect-var] **An effect variable is a type parameter** (`fun <T, E>
    drain(e: E, list: …, each: (E, T) -> Unit)`), the call passing the pack:
    `Unit` for none (an empty tuple type and value both render as `Unit`),
    the handle for one, a `Pair`/`Triple`/`TupleN` for several, which Kotlin
    infers `E` from. `eff[E]` of the fn's own variable renders as `E`, and
    `use` over it is the pack itself.
  * Generated effect-parameter and `use` variable names avoid the fn's
    parameters and locals (pre-scan of declared names; collisions get a
    numeric suffix: `console2`).
  * Handler resolution prefers the checker's effect tables
    (`handles`/`effects_passed`) rendered through
    `kotlin_ty` — which must agree with `emit_type` on the same source
    type, since the result keys the effect-environment lookup. The
    string-keyed environment with base-name matching is the fallback for
    unchecked contexts (see COMPLETED.md "Emitter effect-environment
    fallback" under architectural facts).

### Every binding is a handle [kt-handle]

**Built 2026-09-28** (user decisions of the same day, ROADMAP §2b — *one shape*
on both backends: handles everywhere, fusion removed, `local` removed). It
replaces the fused emission of 2026-09-04/14 (`fx.kt` with its `__Has_E_`
accessor interfaces and `__One_E_` adapters, the per-file `__Fx_N_` carrier
classes, the `<__Fx_>` type parameter on dependent handlers and their actors,
the `where __Fx_ : __Has_…` bounds on fused fns). COMPLETED.md's "One shape for
effects" entry keeps the history. On the JVM an object reference *is* a handle, so the shape costs
nothing but the monitor.

* **A fn declaring `[A, B]`** is `fun f(a: A, b: B, …)`: one parameter per
  effect, typed by the effect's interface, **in the order of
  `Checked::effects_taken`** — inherited effects (from fn-typed parameters,
  [fn-effects]) first, then the written list; a call passes the bindings in
  scope (`draw(random_int, random_string, console)`). The Rust backend's
  parameter list is the same list with `&mut __Handle_E_` types [rs-handle],
  so the two backends' output reads the same modulo syntax.
* **A `use` binds by statefulness** (`salvo_core::handler_is_stateful`, the
  predicate both backends and the deadlock graph read — a `state` field, a
  `replyto` mint, a fn-typed constructor parameter, a platform handler
  without `threadsafe`): a **stateless** handler binds raw (`val console:
  Console = StdConsole()` — the reference is the handle and nothing is
  locked), a **stateful** one behind the effect's lock wrapper
  (`val random: Random<Int> = __Mon_Random_(CyclicRandom(…))`, [kt-monitor]).
  The `__Mon_E_` class is emitted for **every** effect, actor effects included
  (a router with a cursor is a stateful handler of it). A `use
  addr` binds the value: a plain effect's `eff[E]` is already the handle,
  and an actor's send stub is stateless and binds raw — so a send through
  the binding blocks only on the mailbox, never on a lock. `init` runs on the
  instance (`H(…).also { it.init() }`) before any wrapping. This is the
  Rust handle's `Shared`/`Locked` split with the JVM reference as the
  shared arm [rs-handle].
* **A multi-face handler** is built once into a local and, when stateful,
  each face gets its own monitor over it — `val __h = H(…); val a: A =
  __Mon_A(__h); val b: B = __Mon_B(__h)` — so a stateful multi-face handler
  is one lock behind several interfaces (the faces' wrappers are handed one
  `ReentrantLock`), the shape [actor-monitor-handler] used to refuse; a stateless one
  binds the local raw under each face.
* **A dependent handler** ([effect-handler-deps]) takes **one trailing
  constructor parameter per dependency**, typed by the effect's interface
  and named by the emitter — `class Stamped(private val __dep_Logger: Logger,
  private val __dep_Clock: Clock) : Logger` — in declaration order, whatever
  the dependency's kind (plain, actor effect through its send stub, generic
  instance: `__dep_Store_T_: Store<T>`, so a **generic dependent handler**
  works, the cut the fused emission stated is gone). Members reach a
  dependency through its field and pass it to callees declaring the effect.
  The `use` passes the scope's bindings (`Stamped(logger, clock)`) whether
  the effect arrived by a `use` or through the enclosing signature; a `with`
  item is a private instance constructed in place (behind `__Mon_E_` when
  stateful). **Interception** ([effect-intercept]): `val logger2: Logger =
  Stamped(logger)` — the previous registration is captured before the
  interceptor is bound.
* **A spawn** passes the clause's instances and the inherited bindings as the
  same trailing arguments (`Counting(Recording(), __Stub_Tally_(tally))`), and
  the actor class is `class __Actor_H_(private val handler: H)` for every
  handler — not generic in a carrier. A monitor spawn answers `__Mon_E_(H(…))`
  for a stateful handler and `H(…)` for a stateless one; a mixed spawn
  answers the façade (`__Fac_H_`), which is stateless and needs no monitor.
* **A fn value with effects** is `(A, B, args) -> R`: a lambda takes each
  effect as a typed leading parameter, a named fn declaring exactly the type's
  effects passes as `::name`, and a pure fn gets an adapter that drops the
  threaded effects (`{ __fx0_: Logger, __a0_ -> plain(__a0_) }`). A **task body**
  takes its inherited effects as parameters and the mint captures the
  bindings in scope.
* A `threadsafe platform handler` is
  the declared statefulness of a host the compiler cannot see
  [platform-threadsafe]: `threadsafe` binds the host raw, undeclared binds it
  behind `__Mon_E_`.
* **`fx.kt` is no longer emitted**: a program's Kotlin output is its modules
  plus the runtime files it needs (`unions.kt`, `tuples.kt`, `try.kt`,
  the scheduler and wire files).

## Functions

* [fn-variadic] `...xs: Array<T>` emits `vararg xs: T`; a spread argument
  `...xs` emits `*xs`.
* [implicit-param] [implicit-resolve] An implicit parameter emits as an
  ordinary trailing parameter of function type, and the call site passes what
  resolution found: a **function reference** (`::add`, through
  [kt-fn-mangling] like any other reference) for a resolved default, the
  enclosing fn's own parameter for a forwarded one, and the written
  expression for an override [implicit-override]. Nothing about the feature
  survives into Kotlin.
  * A `fns` group emits *nothing at all* [implicit-group]: it never was a
    value, so there is no class, no interface and no dispatch — the members
    are separate parameters by the time the emitter sees them.
  * A member's **union** result renders as the wrapper encoding like any other
    union [union-repr]: `fns Next`'s `next` is
    `(It) -> T?`. The `Ty`-to-Kotlin renderer used for
    implicit positions had no union case and fell back to printing the *Salvo*
    type text into the source (invalid Kotlin, fixed 2026-09-09) — no member
    returned a union before `Next`'s [backend-never-wrong].
  * Inside the body a call to an implicit parameter's name invokes the
    parameter, so it is emitted before overload resolution is consulted: the
    parameter *is* the chosen overload.
  * An **effect member**'s implicits are part of its signature, so the
    interface method, every handler's `override`, the intrinsic-handler
    lowering and the generated host skeleton all take them — one helper
    renders a member's parameter list, so they cannot drift — and a member
    call passes them as trailing arguments after the receiver's own.
* [kt-iter-pass] Iteration is **passes all the way down** [iter-protocol]:
  no `Sequence`, no `iterator { … }` builder, no runtime support class. A pass is
  a data class, `next` is a function, and a `for` over one is
  `while (true) { val step = next(p); if (step == null) break; … }` — the
  guard-and-cast shape Kotlin needs because it has no pattern-matching loop
  condition.
  * [iter-fn] An `iter fn` is desugared before emission into that same shape, so
    the backend has no rule of its own for the form.
  * A `for` over a **container** calls its `iter` once before the loop and drives
    the result [iter-mint]; a list, an array or a `String` keeps Kotlin's own
    `for` instead [iter-for-native].
  * [iter-for] The driving `next` and the minting `iter` are the calls `for`
    names, lowered from the checker's call facts at the subject (B3.3d): to the
    declaration (package-qualified [kt-decl-call-qualified]), through the fn's
    own `?next` parameter, or to an effect's member on its handler. No type
    arguments are written on them; a generic `next`'s arm keeps the
    stars-and-cast spelling [kt-suppress-cast]. Kotlin's own `for` is used
    only where both calls went to declarations.
  * An **effectful `next`** takes its handlers as leading arguments, threaded
    into every turn of the loop [fn-effects].
  * [linear-group] A pass with a `close` is released in a `finally`, so
    exhaustion, `break` and `return` all reach it [kt-exit-finally].

* [kt-none-unit] `None` is Kotlin's `Unit`, and a fn returning it renders no
  return type — so `return None` emits a **bare** `return`. The test is the
  *fn's* rendered return type, not the value's: `return None` in a
  nullable-returning fn is `return null` and correct. The literal is dropped
  rather than evaluated, since `null` as a statement warns ("expression is
  unused") in code the user cannot edit.
  * An iterator fn's **implicit** parameters become constructor properties of
    the generated pass, like its written ones [implicit-param]: the body calls
    them on every turn, long after the call that filled them.
* [fn-uniform] A uniform call resolves to a declared fn, an effect member or
  a fn-typed local, and normalizes to `f(base, args)`. There is no
  method-call fallback: an unresolved name here is a *codegen error* naming
  an internal inconsistency, since the checker already rejects undeclared
  dot-calls ([call-resolve]). Emitted Kotlin is never a guess
  ([backend-never-wrong]).
* [fn-member-call] A member call through a fn-typed field is the computed
  callee `(x.f)(args)`: the IR binds the field read to a `__callee_` local and
  calls that. A member call on an `eff[E]` is the send.
* [platform-intrinsic-fn] Every std lowering lives in this crate's `intrinsics.rs`
  (`fn_call`), keyed by the checker-resolved declaration (name + first
  parameter's base type name, so `size(Str)` / `size(List<T>)` /
  `size(Array<T>)` are three entries). `copy` [kt-copy] is the exception: it
  dispatches on the argument's own type, so `emit_intrinsic_call` handles
  it before consulting the table. An
  intrinsic with no entry is a codegen error naming it.
  * A lowering is handed the call's resolved type arguments
    ([call-type-args]) and spells them out where kotlinc cannot infer them:
    `mutableListOf()` and `listOf()` are errors on their own (kotlinc
    infers a type argument only from context, and an empty constructor has
    none), so the list intrinsics render the element type explicitly
    (`mutableListOf<Int>(…)`, `listOf<Int>(…)`).
  * Names in a lowering are **fully qualified** (`kotlin.io.print`,
    `kotlin.random.Random.nextDouble()`) so the emitted file needs no
    imports — and so a member implementing `print` does not recurse into
    itself (it would otherwise resolve to std's own `println`).
* [kt-intrinsic-handler] An `intrinsic handler` (std's `StdConsole`, `DefaultRandom`) is the
    is a real class, with member signatures taken from the
    *effect* declaration and bodies from `intrinsics::handler_member`. A
    value-returning member keeps the `return kotlin.run { … }` shape
    [kt-handler-template-return].
* [kt-classpath] [platform-host-deps] **Declared jars go on both classpaths.**
  Every `*.jar` under the merged `HostDeps::kotlin_libs` directories is passed
  to `kotlinc` as `-cp` (joined with the platform's path separator) and
  prepended to the `kotlin -cp` of the run after the classes directory. With
  no `libs` and no `artifacts` declared both invocations are exactly what they
  were. The jars Gradle resolves [kt-gradle] come first, then the `libs` ones.
* [kt-gradle] [platform-host-deps] [backend-host-tool] **With artifacts declared,
  Gradle resolves them** (user decisions 2026-09-30: Kotlin → Gradle as Rust →
  Cargo; resolve only, `kotlinc` still compiles). `write_host_manifest`
  writes `settings.gradle.kts` (the target is its own Gradle root, so no
  enclosing build is picked up) and `build.gradle.kts` beside the sources:
  `mavenCentral()`, one configuration holding every merged coordinate, the
  build directory under `.salvo_gradle/`, and a `salvoClasspath` task writing
  the resolved jars' absolute paths to `.salvo_gradle/classpath.txt`.
  `program_command` runs `<gradle> --quiet --project-dir <target>
  salvoClasspath` first and reads that file. Gradle's rules apply, which is
  the point: its module metadata, so a multiplatform coordinate
  (`aws.sdk.kotlin:sqs:1.9.11`) resolves to its JVM variant, and the highest
  version on a conflict — for the aws SDK the same 40 jars its generator's
  build used to copy into `lib/kotlin`. Both files start with `GRADLE_HEADER`;
  with no artifacts, ones this backend wrote are removed, hand-written ones
  left alone. The script uses no API newer than Gradle 7.
* [kt-monitor-reentry] [actor-monitor-handler] Every `__Mon_E_` member checks
  `lock.isHeldByCurrentThread` before taking its `ReentrantLock` and traps
  when the thread is already inside (a `synchronized` monitor with
  `Thread.holdsLock` until 2026-10-03, when the runtime's scheduler became a
  monitor: `holdsLock` was a third of its cost): a JVM monitor is reentrant and Rust's `Mutex` is
  not, so a re-entry through the handle would deadlock on Rust and pass here
  (2026-10-02, runtime finding 4). The availability rule keeps programs
  from reaching it; the check is what makes a mistake fail the same way on
  both backends, which matters once the scheduler is a monitor (step 11).
* [kt-mod-use] [mod-use] A module-level `use` is `private val
  __moduleUseN: E by lazy { … }` (the default `lazy` is synchronized), the
  entry every fn of the module starts from.
* [kt-platform-type] [platform-type] A platform type renders as the host's
  class by its full path, `salvo.platform.<module>.Name` — nothing is
  re-exported — and a copy is the reference itself (`ty_immutable` answers
  true: the handle shares the object by definition). The skeleton is `class
  Name {}` with a comment stating the kind's contract.
  * [platform-iterable] A `for` over an `iterable platform type` is `for (x in
    salvo.platform.<m>.each(xs))`; `each` answers an `Iterable<T>`, which a
    host may satisfy with the collection itself. `Str`'s takes a
    `CharSequence`, so a `Mut Str` (a `StringBuilder`) loops too.
* [kt-platform-host] [platform-tree] [cli-platform] The host file for module
  `M` is `platform/<M>.kt`, and its Kotlin package is
  **`salvo.platform.<M>`** — not `salvo.<M>`. Kotlin names a file's facade
  class after the file, so a host sharing the module's package would put a
  second `MainKt` on the classpath for module `main`; a package of its own
  keeps them distinct and costs one `import salvo.<M>.*`.
  * The program's entry class is always the generated module's facade,
    `salvo.<M>.<Facade>Kt` (`entry_hint`): since platform effects were
    removed (2026-10-01) the host never owns `main`.
* [effect-member-overload] **An overloaded member name is suffixed** by its
  parameter types, by the rule fns follow [fn-emit-name] (`close__InStream_`,
  `close__OutStream_`), even though Kotlin has overloading: it would
  resolve by *Kotlin's* type lattice rather than Salvo's, which is exactly
  the [kt-fn-mangling] hazard one level down. The name comes from
  `salvo_core::effect_member_name`, so the interface, every handler override,
  the host skeletons and the call sites agree — and so the Rust backend, which
  has no choice in the matter, picks the same names. A call site emits the
  overload the *checker* resolved (the index in `Callee::Member` / `Callee::Send`).
* [kt-wire] [net-wire-format] The wire runtime is `runtime/wire.kt`, copied when
  a codec is generated or `encode`/`decode` lowered. Kotlin has no
  type-directed decode, so a codec is a **value** — `WireCodec<T>` with
  `enc(v, WireOut)` / `dec(WireIn): T` — composed for compound types:
  `ListCodec(IntCodec)`, `MutListCodec`, `MutStrCodec` (a `StringBuilder`'s
  bytes are a string's), `OptCodec(inner)` for a nullable — over an
  unbounded `T`, since a generic struct's codec holds a `WireCodec<T>` Kotlin
  cannot prove non-null (bounded `T : Any` until 2026-10-20, which refused
  every generic struct with a `T?` field), `PairCodec`/
  `TripleCodec`, a union's codec class `salvo.unions.<stem>Codec` [kt-union-class] [kt-union-set]. Every
  struct with a wire form gets a top-level `object __Codec_S_` (a `class`
  taking one codec per type parameter when generic; a nested namespaced
  struct's is `__Codec_Outer_Inner_`, since a named `object` cannot be local),
  every actor protocol with one gets `object __Codec___Msg_E__` plus `const val
  __PROTO_E`. `encode(v)` lowers to `salvoEncode(v, codec)` with the codec
  composed from the argument's checked type, `decode<T>(b)` to
  `salvoDecode(b, codec)` from the type argument. Decoding throws `WireError`
  inside and answers `null` outside. Tuples past `Triple` have no codec yet
  (reported, not guessed).
* [kt-wire] [net-addr-routable] The scheduler's wire section mirrors Rust's:
  `SalvoActorState(node, bits, remote, decode)`, `SalvoTargetRemote`,
  `SalvoEntry.ReplyRaw`, `SalvoRemoteRef`, per-node `wires`, a thread-local
  outbox flushed after the lock is released. Decoders are lambdas answering
  `Pair<Boolean, Any?>` — the flag because a decoded `null` (`None`) is a
  value. `AddrCodec`/`ReplyCodec` in `wire.kt` call `SalvoSched`. Generated
  code: `spawn(pool, bound, body, __DECODE_)` (a companion-object lambda),
  `sendWire(addr, msg, __PROTO_E_, __Codec___Msg_E__)`, `replyWire(tok, v,
  codec)`, `waiterDecoder(wid, dec)`, `mintTask(pool, dec) { … }` (the decoder
  precedes the trailing lambda), and `decodeReply` on the actor class.
* [kt-wire] [effect-generic-decl] [actor-group] The emitter builds against
  the erased program copy (see the Rust note): `kotlin_ty`/`emit_type_ref`
  drop the type arguments of an erased name, an erased fn is emitted without
  `<T>` and called without type arguments, and the resolver and symbol table
  are both rebuilt over the copy, since `kotlin_fn_name` matches declarations
  by address between them (an alias import of a mangled overload
  [fn-emit-name] lost its suffix when they disagreed). Runtime:
  `pending(addr)`; and, since 2026-10-02, the CONTROL frame std's group
  protocols travel as — `controls`, `watchControl(channel, sink, build)`,
  `sendControl`, `controlFrame`, `nodeLeft`, `localProtocols`,
  `setPeerProtocols`/`peerProtocol` — byte-identical to Rust's. Intrinsics
  lowered as in Rust; `eq(Eff, Eff)` is `==` on the `Int` handle;
  `protocol<E>()` is `Protocol("E", <prefix>__PROTO_E_)`, and as the fill of
  an implicit `?protocol` the lambda `{ Protocol("E", …) }` for the resolved
  position's `E` [implicit-intrinsic] (`actor_group` itself is ordinary Salvo
  since 2026-09-28 [actor-group]).
* [kt-monitor] An actor effect gets the monitor class (`__Mon_E_(inner)`,
  locking forwards) as every effect does; its forwards cover the send members
  too, since a `use`-bound handler of an actor effect (a router) runs them
  inline.
* [kt-wire] [actor-router] Runtime: `viewSet`, `viewMembers` forward to the
  routing service, which keeps the views; `keyHash` (FNV-1a 64, identical
  to Rust's). Intrinsics as in Rust; `key_hash` encodes with the
  argument's codec and hashes `toByteArray()`. An erased struct's codec is
  monomorphic (`__Codec_RouteMember_`, no argument codecs), and an erased
  handler is constructed without type arguments (`Sharded()`). The route
  the IR derives for a protocol lives in the protocol's package and is
  qualified by its module-keyed name where `use any` constructs it
  (`generated_impl_module`).
* [kt-actor] [handler-init] `init` is one more private member: a plain `fun
  init()` on the class (a soft keyword in Kotlin, legal as a method name),
  `__Priv_H_.Init`, dispatched by `__dispatch_priv_H_`. A spawn sends it right after
  `SalvoSched.spawn`; a `use` appends `.also { it.init() }` to the
  construction — dependent handlers included, since their dependencies are
  constructor arguments. `self` lowers to `__addr_!!` under each face it is
  read as (a tuple of them when several are kept).
* [kt-actor] [actor-private-send] A private send member is a plain `fun` on
  the handler class (no interface declares it). `sealed class __Priv_H_`
  holds its messages; `handle`'s `when` gains `is __Priv_H_ -> __dispatch_priv_H_(handler, msg)`,
  which calls the method; `resume` and `decodeReply` cover `ContTarget::
  Private` subclasses of `__Cont_H`. `self.k(…)` builds `__Priv_H.K(payload)`
  when `__addr_` is set, the method call otherwise.
* [kt-host-abi] [platform-abi] **What host code may rely on**, in one place
  (the rules it summarizes are the ones cited):

  | Salvo | Kotlin, as host code sees it |
  |---|---|
  | module `a.b` | package `salvo.a.b`; its companion is `platform/a/b.kt`, package `salvo.platform.a.b` [kt-platform-host] |
  | `Int` `Long` `Float` `Double` `Bool` `Char` `Byte` | `Int` `Long` `Float` `Double` `Boolean` `Char` `Byte` |
  | `Str`, `Bytes` | `String`, `salvo.SalvoBytes` |
  | a literal, a union of one base's literals | its base (`"A" \| "B" \| Other Str` is a `String`) [type-literal] |
  | `List<T>`, `Map<K, V>`, `Set<T>` | `List<T>`, `Map<K, V>`, `Set<T>` — insertion-ordered (`LinkedHashMap`/`LinkedHashSet`); a returned one that is not is copied at the top of a result and refused inside one [platform-check] |
  | `SortedSet<T>`, `SortedMap<K, V>` (canonical ordering) | `java.util.SortedSet` / `SortedMap` whose `comparator()` is `salvo.SalvoCanonicalOrder`; build one with `salvo.salvoSortedSetOf(…)` / `salvoSortedMapOf(…)` [platform-check] |
  | a union, to build | its factories: `FsErrors.notFound(…)`, `ReadToStr.ok(…)` [platform-factory] |
  | `T?` | `T?` [kt-union-nullable]; a nested optional is refused in a program's own host signature, and a generic host's `T?` at a `T` that may be `None` [kt-option-box] |
  | a named union [kt-union-class] | its `sealed interface` in its module's package, arms `Name.Tag(value)`, a unit arm `Name.Tag` |
  | a free union whose members are classes | `Any` (`Any?` with a `None` arm): the member's own object, tested `is Member` [kt-free-union] |
  | any other union of *n* ≥ 2 runtime arms | its set's interface `salvo.free.Free_<labels>`, arms `Free_….Arm(value)` [kt-union-set]; nullable when it has a `None` arm; a host file never names one for a named union (its sealed interface above) |
  | `struct S { f: T }` | `data class S(val f: T)` with the field names in camel case [kt-camel]; a namespaced name `A.B` is `A.B`, nested in an `object` [kt-nested-dot-name]; a keyword is back-quoted |
  | `Checked<T>` | `salvo.std.core.checked.Checked(value)` |
  | `Reply<T>` parameter | `salvo.SalvoReply`; `.hosted()` answers the host reply whose `send(v)` may run on any thread, exactly once [platform-reply] |
  | `InStream` / `OutStream` | `salvo.std.stream.InStream(handle: Long)`; the table is Salvo (`runtime.streams`); host code reaches it through `hoststreams.kt`'s `SalvoStreams.registerIn/registerOut` and `takeIn` (a `SalvoIn` reader whose failures are `SalvoFaultException`) [stream-table] |
  | `platform handler H(p: T) for E` | `class H(p: T) : EPlatform`, every member `override`n [kt-platform-handler] |

* [kt-abi] [platform-abi] **The Kotlin host project** is `emit_abi`: the
  ordinary emission in ABI mode — kept modules are those holding a
  declaration of the platform closure, each emitted with only those items
  (codecs, monitors and comparisons included, since they are what the build
  emits for them), at `<module path>.sv.kt` in its usual package. Runtime files
  (`unions.kt`, `wire.kt`, `scheduler.kt`, …) go to `salvo/<name>.sv.kt`, in
  package `salvo` as in the build. `build.gradle.kts` applies
  `kotlin("jvm")` at the tested Kotlin version, takes the root's `**/*.kt` as
  the one source set (implementation and generated files, as they are one
  compilation in the build), puts Gradle's build directory under the hidden
  `.gradle/build` so the Salvo build's scan never sees output, and lists the
  manifest's `artifacts` and `libs` jars as `implementation` dependencies.
  Verified by kotlinc over a root alone
  (`the_host_project_compiles_on_its_own`) and by Gradle's `compileKotlin` on
  aws's root against the SDK.
* [kt-platform-check] [platform-check] **Collections** (D10 C1, C2). The
  canonical ordering is one object, `salvo.SalvoCanonicalOrder` (runtime
  `compare.kt`), which every sorted collection under it is built with — the
  `sorted_set_of`/`sorted_map_of` lowering included — so "sorted the program's
  way" is `comparator() === SalvoCanonicalOrder`. A set or map at the top of a
  result or a reply payload is normalized, `__salvoInsertionOrdered_(…)` /
  `__salvoCanonicalSorted_(…)` copying only when needed (`@JvmName` keeps the
  `Mutable…` overloads apart); one inside another value is refused, naming the
  constructor. A reply's check answers the value to deliver.
* [kt-derived-names] [backend-derived-names] **The class names Kotlin
  derives, against the program's types** (user decision 2026-11-14): a
  struct, union, effect, handler or platform type of module `M` named like
  `EPlatform`, the host interface of an effect `E` of `M` some platform
  handler implements [kt-platform-handler], is
  `kt-derived-names:platform-interface` (kotlinc reported a redeclaration);
  one named like `M`'s file facade, `<File>Kt` (`MainKt` in `main.sv`), is
  `kt-derived-names:file-facade` (kotlinc reported a duplicate JVM class),
  whether or not the facade has members, a test annex's included (`heap.test`
  is `heap/test.kt`, facade `TestKt`). The same names in another module
  are another package's and compile. Refused before any module is emitted
  (`ir_emit/derived_names.rs`), at the type, with a note at the effect. A
  module emitted as a runtime file (`wire.kt`) is the shared
  `backend-derived-names:runtime-file` (kotlinc reported an unresolved
  reference, the module's file overwritten); any other two files at one
  path are `backend-companion:duplicate-path`, as on Rust. Skeletons
  (`salvo platform generate`) are not checked: they name no program type.
  The other derived names cannot
  meet a program's: generated names end in `_` [name-reserved], union
  factories are [kt-platform-factory]'s refusal, camel case is
  [name-camel]'s, and packages are module paths.
* [kt-platform-factory] [platform-factory] `object FsErrors { fun notFound(value:
  NotFound): Set = Set.NotFound(value) … }` beside the named union's
  module code (Kotlin emits no alias, so the object is the union's only
  name), and `object ReadToStr { … }` beside a platform fn or a
  platform-handled effect. A checked literal factory has a block body that
  throws like a boundary check.
* [kt-platform-check] [platform-check] A check renders as statements over
  locals (`val __r_ = impl.m(…)`, then each field, element and arm bound to its
  own `val`, so smart casts hold), throwing `IllegalStateException("salvo: …
  [platform-check]")`. A union arm is tested `is Union.Arm` (its set's or declaration's class) and its
  value cast to the arm's type under `@Suppress("UNCHECKED_CAST")`; a state
  qualifier calls `salvo.<module>.Q_qualifies(v)`. A reply is passed as
  `reply.checked { __any_ -> … }`; `SalvoReply.check` runs in `send` and in
  `SalvoHostReply.send`.
* [kt-platform-handler] [platform-handler] Beside an effect `E` some reachable
  platform handler implements, `E`'s module emits `interface EPlatform` (E's
  members) and `open class __Platform_E_(private val impl: EPlatform) : E`,
  forwarding each member — the adapter [platform-abi]. A `platform handler H
  for E` in module `M` emits `class __Platform_H(p: T) :
  <E's package>.__Platform_E(salvo.platform.<M>.H(p))`, and the `use` site
  constructs `salvo.<M>.__Platform_H_(args)`, fully qualified because a `use`
  may sit in any module. `M` is the module that *declared* the handler, from
  `Symbols::handler_modules`, so std's handlers work from a customer's `use`
  unchanged, wrapped in the effect's monitor like any construction
  [kt-handle]. The handler's class is emitted only when the host file exists
  (or in a host project).
  * The skeleton is `class H(private val p: T, …) : EPlatform` with every member
    `override`n and stubbed — named after the *handler*, since the `use` site
    names it, and taking the handler's declared constructor parameters.
  * A `use` whose declaring module has no host companion is a codegen error
    naming `salvo platform generate` [backend-never-wrong]; std's companion
    is shipped in `lib/platform/std/` rather than generated [platform-tree].
  * The skeleton imports the **packages its own signatures need**: the
    declaring module's and the effect's when that lives elsewhere. Its
    signatures are spelled as emitted code is, so a union is its
    interface by its full path [kt-runtime-qualified] [kt-union-set], and
    the skeleton imports no root `salvo` package.
  * **Sharing follows the declared contract** [platform-threadsafe]
    [kt-handle]: an undeclared platform handler's `use` wraps the host in
    the effect's monitor — `__Mon_E_(salvo.platform.M.H(args))` — so a host
    that did not claim safety cannot race on this backend; a `threadsafe`
    one binds the raw instance, a JVM reference being the shared handle. The
    Kotlin host stays on trust — no compiler check of the contract exists on
    this backend (Rust checks the `Sync` half, [rs-handle]).
  * **The skeleton prints the contract** in both shapes above the class: the
    threadsafe one names what synchronization the host owes; the undeclared
    one says the compiler serializes the instance.
* [kt-copy] `copy(x)` renders core's copy plan [copy-plan]:
  * *identity* (emits just the argument) when the type is transitively
    immutable — scalars, `Str`, `None`, non-`Mut` lists of immutable
    elements, tuples/unions/fn values of immutable components, and
    struct types (any `canbe Mut` declaration included) whose value is
    not `Mut`-qualified and whose fields are transitively immutable
    [struct-mut]. Duplicating a reference to immutable data *is* a
    copy on the JVM. An `Eff`/`Pool` is identity too: a scheduler index
    (an `Int`), so its copy is the reference itself (found by `net`,
    2026-09-26).
  * `Mut List<E>` with immutable `E` → `.toMutableList()`;
  * a `List` or `Deque` whose elements are mutable copies **element-wise**
    (`xs.map { __c1_ -> __c1_.copy() }`, then `.toMutableList()` or
    `ArrayDeque(…)`), as Rust's `clone` does; a platform collection counts
    as immutable only when its type arguments are, and a `Deque` never does
    [col-deque] (2026-10-05: every platform type used to count as
    immutable, so a `List<Mut Counter>` copy aliased);
  * a `Map`, `Set`, `SortedMap` or `SortedSet` (one host class for both
    shapes) → its host `.copy()`, or `.copy { __c_ -> … }` copying each
    value of a map whose values are mutable (2026-10-30, ROADMAP 0m: no
    plan existed, so every `copy` of a map was refused); a plain one of
    immutable entries is shared, as a `List` is;
  * `Mut Str` → `StringBuilder(sb)` [kt-mut-str];
  * a struct copies **deeply** (2026-10-05, ROADMAP §0j step 6e): the data
    class's `.copy(…)` with each field that is not transitively immutable
    replaced by its own copy, `s.let { __s1 -> __s1.copy(items =
    __s1.items.toMutableList()) }`, which is what Rust's derived `clone`
    does; a `canbe Mut` field is typed as the value has it (`Mut` in a `Mut`
    struct) [struct-field-canbe-mut]. With no such field it is the shallow
    `.copy()`. A struct reached again inside its own copy (a list of itself)
    is refused rather than recursed on. A field typed as a projection (a
    writable view's `Mut Deque<T> in d`) is shared, as core's plan says
    [proj-copy-view]: a copy of `w: Window<Mut Cell>(q)` is `w.copy()`, a
    second writer of the same deque (before WP-F-late's FL4e it copied the
    deque, so what the copy added never reached `q`);
  * `Array<T>` with immutable `T` → `.copyOf()` (arrays are index-assignable
    without `Mut`);
  * anything else — a map's mutable values, generic `T`, `Iter`, unknown
    interop types — is a codegen error [backend-never-wrong].
  * Generic struct fields are checked under the instantiation's
    substitution; struct cycles are assumed immutable along the
    visiting spine.
  * [copy-implicit] A handler constructor's `?copy` implicit is a property;
    `copy(v)` in a member dispatches to it, and the `use` site passes the
    type-directed copy for the concrete type (`{ __i0_ -> __i0_ }` where the
    type is immutable). This is what lets a generic handler hold a `T` it
    hands out.
  * An `iter fn` over a *generic* subject no longer needs a copy of a `T`:
    the generated pass borrows its subject [iter-fn] [proj-field], so the
    former refusal here is gone (2026-09-11).
* [proj-readonly-return] Derived returns erase: the result already is the
  alias on the JVM, and the checker's caller-side links keep it aligned
  with Rust's borrows.
* [fn-contract] Contracts erase (Kotlin lambdas alias; the checker's
  contract application keeps the semantics aligned with Rust's modes);
  a named fn passed by value emits the function-reference syntax
  (`::name`).
* [fn-once] `Once` erases: the parameter emits the ordinary Kotlin
  function type, and the at-most-once protocol is enforced by the
  checker alone.
* [linear-static] Linearity is purely static, with no runtime component on
  the JVM: a discharger's end emits nothing [linear-group].
* [fate-lambda] Kotlin lambdas capture lexically (aliases), unchanged
  by L4: the checker's capture contract (mutated captures consumed at
  creation, closures poisoned by root mutations) is what keeps the
  alias semantics aligned with the Rust backend's borrow-captures.
* [fate-move-mode] Kotlin emission is *unchanged* by binding modes:
  bindings alias on the JVM in every mode. Parity with the Rust
  backend's real moves comes from the checker — a move-mode binding
  consumes its ancestors, so no program can observe alias-vs-move —
  and the same holds for tracked moved-position projections of mutable
  data.

## Running the output [kt-run]

* [kt-std-library] **std compiles once and every program links it** (user
  decisions 2026-10-05). The library is std emitted alone, every std module a
  root (`stdlib::std_library_files`), compiled with `-module-name salvo-std`
  into a cache entry keyed by its files' paths and text and by the resolved
  `kotlinc`: `$SALVO_CACHE_DIR`, else `$XDG_CACHE_HOME/salvo`, else
  `~/.cache/salvo`; `SALVO_NO_STD_CACHE` turns it off. An entry is built under
  a private name and renamed into place, so concurrent builds never see half
  of one. `salvo run`/`test` ready it (`Backend::prepare_run`) and then
  compile only the program's files the library does not have, with it on the
  classpath — **only when every file both have is byte-identical**; otherwise
  the program compiles whole, as before. The codegen test driver links its
  batches the same way, from a library in the test target, and rewrites only
  each case's own packages into its namespace. What it took: nothing in
  generated code or the runtime is `internal` any more (Kotlin's `internal`
  stops at a compilation module), and a tuple or union is one arity to a file.
  Hello world runs in 3.3s against 5.3s; the four driver shards went from
  185–199s to 103–128s inside a fresh suite. The Rust backend mounts std as
  modules of each program's crate, so it does not share (ROADMAP 0h).

* [cli-run] [kt-run] `salvo run --backend kotlin` compiles every emitted
  `.kt` file with `kotlinc -d <target>/.salvo_classes`, then launches
  `kotlin -cp <that dir> <entry class>`. Companion files
  [backend-companion] are `.kt` too, so they are part of the emitted set
  and compile with the rest.
  * The classes directory is dot-prefixed so a target nested in the source
    tree stays invisible to source discovery [mod-ignore].
  * `-nowarn` (2026-10-03): a warning about generated code is the
    compiler's to fix, so `run` and `test` do not show kotlinc's. The ones
    still emitted are ROADMAP 0c item 15.
  * **The entry class is named after the *file*, not the function.** Kotlin
    puts a file's top-level declarations in a facade class named for the
    file: module `other` is emitted as `other.kt` in package
    `salvo.other`, so its `main` lands in `salvo.other.OtherKt`. The hint
    printed by `salvo compile` said `…MainKt` unconditionally until
    `salvo run --main` exercised a non-`main.sv` entry — correct only
    because every entry file until then was `main.sv`.
  * Nothing about the *emitted code* depends on which entry was chosen:
    Kotlin compiles a top-level `main` in every module that declares one,
    so the choice only picks the launch class (unlike Rust's crate root
    [rs-crate]).

* [kt-array] [type-array] [col-slice] **An array is a `MutableList<T>`**
  (2026-11-16, replacing `kotlin.Array<T>`): a slice must pass wherever an
  array does, and the JVM has no view of an array range, so the one type is
  the list interface, built by `mutableListOf` (`array_of`, a variadic
  tail, a spread joining others via `addAll`) or `MutableList(n) { … }`
  (`array_by`), copied by `toMutableList()`, coded by `MutListCodec`. A
  slice is `salvo.SalvoSlice` (`runtime/index.kt`): the backing list with a
  start and an end, an `AbstractMutableList` whose reads and writes go to
  the backing list and whose size is fixed; `salvoSlice` checks the bounds
  (the subscript's trap) and flattens a slice of a slice onto one backing
  list, so `salvoDisjoint` compares that list's identity and the bounds.
  `swap` is `salvoSwap`, `sort` Kotlin's stable `sortWith`. Host functions
  that took an `Array<T>` (std's variadic constructors) take a `List<T>`.
  Nothing is copied.
* [kt-variadic] [fn-variadic] A **variadic parameter is an ordinary
  `Array<T>` parameter**, not a `vararg` (2026-09-13). Kotlin's `vararg` of a
  *primitive* element type is an `IntArray`/`DoubleArray`/…, not an
  `Array<Int>`, and those are unrelated types on the JVM: nothing generic
  accepts one, so `iter(ns)` inside the body did not compile and an
  `Array<Int>` could not be spread into the position. Reference and generic
  element types were unaffected, which is why std — whose variadics are all
  generic or `Str` — never hit it.
  * The call site builds the array, and `arrayOf` takes Kotlin's own spread,
    so a plain tail, a lone `...spread` and a mixture all build the same way;
    a lone spread passes straight through, since it already *is* the array.
  * `vararg` bought nothing here: both sides of every call are generated, so
    the sugar was never called by hand, and it cost a representation split.
    The Rust backend has always passed a `Vec<T>`, so the two now agree.

## Runtime modules [kt-runtime-source]

* [kt-runtime-source] Code the backend *ships* rather than generates lives in
  `runtime/*.kt`, included verbatim (`include_str!`) and written into a
  program's output only when it touches the feature. They are real source
  files, not Rust string literals inside `emit.rs`, and
  `tests/runtime_tests.rs` compiles each one directly with `kotlinc` — so a
  syntax error in one fails in *that* module rather than in an unrelated
  end-to-end test, and a change to one reviews as code rather than as a diff
  of escaped text. The test's module list is what makes it complete rather
  than a sample, so a new runtime module belongs there the moment it exists.
  They are `try.kt` ([kt-throw-return]), `compare.kt`, `bytes.kt`
  ([kt-bytes]), `hosttime.kt`, `wire.kt`, and the
  runtime's two shims, `scheduler.kt` ([kt-actor]) and `hoststreams.kt`
  ([stream-table]).
* [kt-runtime-host] **The scheduler itself is Salvo** (2026-10-03,
  [runtime-sched]): std's `runtime` module and its services, emitted like any
  module. What Kotlin writes by hand is in std's platform root:
  `lib/platform/std/runtime.kt` (`HostRuntime`, `Parker` over its own
  `AtomicBoolean` token and `LockSupport`, daemon threads, the fault boundary,
  `Dyn`/`Body`/`Slot`, the `here` thread-local) and
  `lib/platform/std/runtime/{routing,streams}.kt` (frame codecs, `HostIn` over an
  `InputStream`). `scheduler.kt` is the entry points generated code calls
  (`SalvoSched.spawn`, `send`, `mint`, …) as calls into the core, plus the
  registry of proxies (`ConcurrentHashMap`s) the wire codecs read; about 380
  lines, from 1,994 before the port.
* [kt-keyed] [platform-slots] **The keyed collections are std's host
  classes** (2026-10-06, ROADMAP §0j step 7; `keyed.kt` and the `LinkedHashMap`
  / `TreeMap` paths are gone): `SalvoSet`/`SalvoMap` in
  `lib/platform/std/core/{set,map}.kt` (a slot list in first-insertion order with
  tombstones, each entry's digest cached, a `HashMap<Long, MutableList<Int>>`
  bucket index) and `SalvoSortedSet`/`SalvoSortedMap` in `sorted.kt` (sorted
  `ArrayList`s searched by bisection), the type aliases `Set`/`MutSet`, … naming
  them. Every operation is handed `hash: (T) -> Long` and `eq: (T, T) ->
  Boolean` (or `cmp`) as trailing parameters; nothing is stored. `equals` is
  order-blind over cached digests, `toString` is `{a, b}`; `SalvoMap` is
  `Iterable<Pair<K, V>>`, which is what a boundary check and host code walk.
  * [kt-variadic] A constructor's variadic tail over a **bare type variable**
    cannot be `arrayOf(…)` (it wants a reified `T`), so it is
    `arrayOf<Any?>(…) as Array<T>` — what an erased `Array<T>` is at run time;
    over a class of type variables (`Pair<K, V>`) the element type is spelled
    (`arrayOf<Pair<K, V>>(…)`), since that array is an `Array<Pair>`.
* [kt-mailbox] [actor-mailbox] **The mailbox bound is a generated property**,
  `internal val __mailboxCapacity_: Int`, initialised from the slot's expression
  where a constructor parameter is in scope for free. The spawn reads it off the
  instance: `kotlin.run { val __h = H(args); SalvoSched.spawn(pool,
  __h.__mailboxCapacity, __Actor_H(__h)) }` — `internal` rather than `private`
  for the reason `__addr_` is, since `__Actor_H_` is a different class.
* [kt-is-hoist] [is-bind-once] **A non-place `is` subject becomes a `var`**,
  read by both the test and the binding: declared before an `if`, and inside
  `while (true) { … if (!(cond)) break … }` for a loop, so the subject is
  evaluated once per iteration. `emit_place_storage` answers the temporary for
  that subject's span.
  * The binding's cast (`val x = __is1_ as Int`) now carries the file's
    `@Suppress("UNCHECKED_CAST", "USELESS_CAST")` [kt-suppress-cast]: kotlinc
    smart-casts a local after the null test and calls the cast useless, while
    for a *property* (a handler's state field) the same cast is required — one
    spelling for both, with the suppression the mechanism already had. Before
    2026-09-16 that warning reached every program with an optional `is`
    binding.
* [kt-linear-container] [linear-state] **Obligations in a collection need no
  special rendering**: a `Mut List<Reply<Str>>` is a `MutableList<SalvoReply>`,
  taking one out is `removeAt(0)`, and taking the *container* out of a state
  field is reading the field — objects are references, and the checker made the
  member assign a fresh list before returning, so nothing is left dangling
  (the Rust backend needs a `mem::take` for the same code; see its spec).
  * `drain` is `toList().forEach(each)`: over a **snapshot**, so the callback
    may touch the collection the list came from, and `forEach` rather than a
    `for` loop because an immediately-applied lambda literal makes kotlinc ask
    for an explicit parameter type.
  * `replace(map, k, v)` is `put`, which already answers the previous value on
    the JVM — the two Salvo functions differ only in what the language lets you
    do with the answer [linear-container].
* [kt-op-promote] [op-promote] **Equality is the one comparison Kotlin will not
  mix widths on.** Its operators cover `Long + Int` and `Long < Int` directly,
  so a recorded promotion needs no rendering for arithmetic or ordering — but
  `Long == Int` is a compile error on the JVM, so where the checker widened an
  equality operand the narrower side is emitted as `(x).toLong()` /
  `(x).toDouble()`. Added with equality promotion (user decision 2026-09-18);
  the Rust backend needs no special case, since it casts every promoted operand
  anyway [rs-borrows].
* [kt-time] [time-types] **The clock readings are a runtime module of their
  own**, `runtime/hosttime.kt` [kt-runtime-source]: `SalvoTime.monoNanos()` is
  `System.nanoTime()` — documented as "some fixed but arbitrary origin", which
  is exactly what the language claims about a `Tick` — and
  `SalvoTime.epochNanos()` reads `java.time.Instant.now()` as
  `epochSecond * 1_000_000_000 + nano`, so the wall reading keeps its
  sub-millisecond precision instead of being `currentTimeMillis()` scaled up.
  * Unlike the Rust side it needs **no process-wide base**, because the JVM's
    reading is already a number on one timeline. The *origin* therefore differs
    between the backends — as the language says it may — while every `between`
    answers the same span, which is what the shared `time-surface` case
    asserts.
  * **Named `hosttime.kt`, not `time.kt`**, so it cannot collide with the
    emitted std module `time`; the general hole (runtime file names versus
    module names sharing one output namespace) is recorded in ROADMAP.
  * **It travels with the host stream table** (`needs_time` implied by
    `hoststreams.kt`, which ships wherever the scheduler or the wire does).
    `scheduler.kt` is a shim onto the runtime module's core (2026-10-03) and
    holds `AddrCodec`/`ReplyCodec`, so `wire.kt` stands alone.
* [kt-time] [time-timer] **Deadlines are the runtime module's**, in Salvo
  (2026-10-02): `SalvoSched` has no timer thread, and `HostRuntime.monoNanos`
  reads `SalvoTime.monoNanos()`. The wheel's thread is a pool worker, a daemon
  like every other, so pending deadlines still die with the program.
* [kt-lambda-return] **A block lambda that returns early is labelled**
  (2026-10-04): Kotlin refuses a bare `return` in a lambda, so a lambda with a
  `return` anywhere but last is emitted `__lN__@{ … }` and each of its returns
  is `return@__lN__`. A final `return v` stays the lambda's value.
* [kt-mixed] **The mixed lowering** [actor-mixed-handler] (SH-1, built
  2026-09-19). The JVM half of [rs-mixed], simpler because references share:

  * **The handler class is the servant alone** — no supertype (the sync
    members live on the façade), `send fn` members as plain `fun`s, plus the
    actor fields (`__mailboxCapacity_`, `__addr_`, and `__parked_` when a send
    member could be a continuation target).
  * **`__Msg_H_` + `__Cont_H_` + `__Actor_H_`**: sealed classes with one
    subclass per `send fn` member (continuation subclasses only for members
    with parameters), and the actor body dispatching them through the
    generated `__dispatch_H_E_` — `resume` removes
    the parked continuation and calls the member with the cast answer as its
    trailing argument [linear-defer].
  * **`__Fac_H_(private val __addr_: Int, ctor params) : E`** with the sync
    member bodies; a façade send lowers to
    `salvo.SalvoSched.send(__addr_, __Msg_H_.Variant(args))`.
  * **A servant send** [actor-self-send] — a bare sibling call or `self.k(…)`
    in a send member — lowers to
    `salvo.SalvoSched.send(__addr_!!, __Msg_H_.Variant(args))`, unconditional:
    a mixed handler is spawn-only, so `__addr_` is always written. A façade
    `self.k(…)` lowers exactly as the bare façade send does.
  * **`eff[E]` for a plain `E` lowers to the interface `E` itself** —
    Kotlin needs no clone-box machinery: `__Mon_E_` and `__Fac_H_` both
    implement the interface, and JVM references make the handle freely
    shareable. (This is also why the ctor-param `Mut` refusal matters:
    without it the JVM would share what Rust clones apart.)
  * **The mixed spawn** hoists ctor args into `val __cN_`, shared by handler
    and façade, spawns the servant and answers `__Fac_H_(__a_, __c0_, …)`.
  * **Dependencies** (2026-10-20) are the servant class's trailing
    `private val __depN_` parameters, as on any dependent handler; the spawn
    hoists their values with the ctor args and passes them to the servant
    only (`Counted(__c0_, __c1_, __c2_)`, then `__Fac_Counted_(__a_, __c0_)`).

* [kt-monitor] **The monitor lowering** [actor-monitor-handler] (SH-3, built
  2026-09-19). A plain effect `E` gets a per-effect lock wrapper emitted
  beside its interface:

  ```kotlin
  class __Mon_E(
      private val inner: E,
      private val lock: ReentrantLock = ReentrantLock(),
  ) : E {
      override fun member(…): … {
          check(!lock.isHeldByCurrentThread) { … }
          lock.lock()
          try { return inner.member(…) } finally { lock.unlock() }
      }
  }
  ```

  * **`eff[E]` lowers to the effect's own interface** when `E` is plain
    (both type paths branch on the effect's declared kind); an actor
    effect's addr stays `Int`. The handle *is* the interface — a monitor's
    `__Mon_E_` and a mixed handler's `__Fac_H_` both implement it, and JVM
    references make the value freely shareable. A **generic** instance
    carries its instantiation (`eff[Random<Int>]` is `Random<Int>`,
    2026-09-20); an uninstantiated mention is refused by arity, a leniency
    path rather than a rule.
  * **A monitor spawn** is `__Mon_E_(H(args))` — no scheduler, no mailbox, no
    pool. Every `use` wraps the construction the same way at the binding
    ([kt-handle]). JVM references make the handle freely
    shareable with no clone machinery (the Rust half carries an `Arc`). The
    wrapper is **generic exactly as the effect is**
    (`class __Mon_Random_<T>(private val inner: Random<T>) : Random<T>`,
    2026-09-20), with the instantiation inferred from the construction.
  * **A dependent handler** takes its dependencies as trailing constructor
    parameters typed by the effect's interface [kt-handle]; a `with` item is
    a private instance constructed in place, and a spawn's inherited
    dependency is the scope's own instance, looked up by effect type.
  * **`use addr` binds the value itself**; a plain-effect addr in a spawn's
    dependency clause passes through as itself, where an actor addr gets the
    `__Stub_E_` send wrapper.
  * **The lock** is the wrapper's own `ReentrantLock`, or one shared by every
    face of a multi-face handler. Its *re-entrancy* (against Rust's non-reentrant `Mutex`) is unobservable
    by construction: a shareable handler's bindings are fixed at
    construction and its deps bind strictly outward/earlier, so no path
    routes back [backend-never-wrong]. Members with their own generics are
    forwarded generically, exactly as the interface declares them
    [effect-member-generics] — Kotlin has no dyn-dispatch restriction to
    mirror, so the wrapper implements the whole interface.
  * **Emitted for every effect** beside its interface, actor effects
    included, used or not: an unused wrapper is an inert class kotlinc
    accepts quietly, and per-effect emission gives the type one identity
    across files.

* [kt-actor] **Asynchronous effect handlers** lower to three generated
  pieces plus one shipped runtime module, `runtime/scheduler.kt`
  [kt-runtime-source] — emitted only into a program that spawns, in package
  `salvo`, which every generated file already imports:
  * **The protocol's message type**, `sealed class __Msg_E_` with one nested
    class per `send fn` (an IR `Decl::Enum`, rendered as a `sealed class`
    [kt-actor-ir]), in the effect's module. It is the *effect's*
    because a sender holds an `Eff` and knows only the effect it serves
    [actor-types].
  * **The actor body**, `class __Actor_H(private val handler: H) :
    SalvoActor`, beside the handler: `handle` casts the message and calls the
    generated top-level `fun __dispatch_H_E_(__handler_: H, __msg_: __Msg_E_)`,
    a `when` over the sealed type whose arms read the payload
    (`val n = (__msg_ as __Msg_E_.Bump).n`) and call the member
    (`__handler_.bump(n)`). `resume` calls the handler's member directly.
  * **The parked-continuation table, and the address, live on the handler.** A
    handler of an `actor effect` carries two generated fields, whichever way it
    is bound — a handler is compiled once:
    * `internal var __addr_: Int? = null` — written by `handle`/`resume` from
      the activation's `SalvoCtx`, and `null` when the instance was bound with
      `use`. That absence is the **self-send's discriminator**
      [actor-self-send].
    * `internal val __parked_: MutableMap<Long, __Cont_H_>` — slot →
      continuation, emitted when the protocol has any member that could be a
      target.

    Neither may be `private`: Kotlin's class-level `private` is visible only
    inside the class itself, and `__Actor_H_` — a *different* class, even in the
    same file — has to write one and read the other. (Rust needs no such care:
    its privacy is per module, and both live in one.) They sit on the handler
    rather than on `__Actor_H_` for the same reason as on the Rust side: the mint
    happens in a member body, which cannot see the actor class (user decision
    2026-09-15, D5-b).
  * **[effect-handler-multi] A handler of several effects is one class with one
    dispatch function per protocol.** The class header lists every face
    (`class ManualTime : Timer, TimerCtl`) and a member that implements a
    same-named member of two faces needs **one** override — Kotlin lets a single
    method satisfy both interfaces, which is why this side needs no forwarding
    where Rust emits the body twice. `handle` is a `when (msg)` over the message
    classes, dispatching to `__dispatch_H_<Effect>`, and `spawn` answers `Pair(__a_, __a_)` / `Triple(…)` — one
    scheduler id under each protocol's type. More than three faces is the
    generated `TupleN` [kt-tuple-class], like any other tuple that arity.
    * A multi-face `use` binds one instance under every face: **one**
      construction hoisted into a `val`, and a monitor per face over it
      [kt-handle] (pushing the constructor call per face would build one
      handler per face, each with its own state).
  * [kt-handler-faces] **A handler with a method in an effect's namespace wears each face as an object.**
    [handler-member-ns] Two effects may share a member name *and* its parameters (`A.close(Int): Int`, `B.close(Int):
    String`), which one class implementing both interfaces cannot hold. So a handler with any method written `fn A.close`
    declares no supertypes; each face is a property `__face_A_: A = object : A { override fun close… }` holding the
    methods that serve that effect's members (`handler_method_serves`, then the parameter match), their bodies
    reading and writing the class's state and constructor parameters as the enclosing class's members. A handler value
    becomes a face only in `Handle` and in a plain-effect `spawn`, which take the property (`as_face`). A generic face and
    a handler with `send fn` members is split as any other: an actor's face object holds the `send fn` methods that serve its
    effect's members, and the dispatcher, `resume` and a self-send call them through `__face_E_`
    (`face_field_of`); a private `send fn` stays a member of the class, and a self-send reaches it as `this@H` from
    inside a face object. The handler's own continuation and private classes name a member by `handler_member_key` of its
    written name, as the Rust backend does. A generic face is refused (`kt-handler-faces:generic-face`).
  * **The continuation class**, `sealed class __Cont_H_` (an IR enum), emitted beside the
    **handler** whose members it names — the handler, not the effect, because a
    mint is lexical ([effect-handler-multi]): one subclass per send member with
    at least one parameter,
    carrying that member's parameters **minus the trailing one** — the answer
    arrives with the reply rather than being stored, and the subclass is what
    tells `resume` which member to call and what to cast the answer to.
  * **`resume`** writes `__addr_`, pops the slot
    (`handler.__parked_.remove(slot) ?: return` — a reply whose continuation is
    gone runs nothing), `when`s over the subclass, casts `value` to the
    trailing parameter's type, and calls the member.
  * **A dependent handler's actor is the same class as any other's**
    [kt-handle]: the handler holds its dependencies as fields, so
    `class __Actor_Counting_(private val handler: Counting)` is not generic
    and nothing is threaded per activation. The **spawn site** passes the
    clause's instances as trailing constructor arguments in the handler's
    declaration order (`Counting(Recording(), __Stub_Tally_(tally))`; a
    construction is `D(args)`, an addr is `__Stub_D_(addr)`), the checker's
    clause-to-dependency matching resolving the order ([actor-spawn-expr]).
    A generic handler is refused as an actor.
  * **The three types erase to scheduler handles**: `eff[E]` and `Pool` are
    `Int` ids, `Reply<T>` is `salvo.SalvoReply` — and the runtime speaks the same
    word (`SalvoSched.send(addr, …)`, `SalvoCtx.addr`), as the Rust mirror does; the Salvo type arguments have
    no rendering, since the runtime is untyped (`Any?`) and the message classes
    carry the payload types.
  * **The forms**: `spawn H(args) on P` →
    `kotlin.run { val __h = H(args); SalvoSched.spawn(P, __h.__mailboxCapacity,
    __Actor_H(__h)) }`, the bound read off the instance because it is the
    *handler's* [actor-mailbox], with the child's carrier as a trailing
    constructor argument when the handler has dependencies;
    `addr.member(args)` →
    `SalvoSched.send(addr, __Msg_E_.Member(args))`; `waitfor out: Reply<T> { … }`
    → a `kotlin.run { }` expression that mints a waiter with a destructuring `val
    (out, __wid)`, runs the block, then `awaitReply(__wid) as T`; `send(r, v)`
    → `r.send(v)`; `pool(n)` → `SalvoSched.pool(n)`; `thread()` →
    `SalvoSched.thread()`; `watch` and `on_idle` are Salvo over
    `reply_token(r)` → `r.takeLocal()` [runtime-handles].
  * **[actor-main-pool] An omitted `on` clause is `SalvoSched.currentPool()`** — a
    `ThreadLocal` read, so the placement a spawn inherits costs nothing and
    needs no signature. Main's thread answers pool 0, the pool it is the single
    worker of; a worker thread answers its own; and an activation answers the
    pool its actor runs on.
  * **[waitfor-pump] `awaitReply` serves while it waits.** The wait is a loop,
    not a bare `Condition.await()`: it runs deliverable work for *this
    thread's* pool — everything except activations of the actor doing the
    waiting — and only awaits when there is none, releasing the scheduler lock
    around each pumped activation exactly as a worker does. That is what runs
    main-pool work at all, since no daemon thread serves pool 0.
    `SalvoSched.thread()` is `pool(1)`: `Dedicated` is erased like every
    qualifier [qual-erasure], and what it buys is static.
  * **[kt-task] A task mint is a scheduled lambda, and nothing else.**
    `replyto k(caps) on P` where `k` is a free `send fn` [actor-free-send-fn] →
    `kotlin.run { val __c0 = …; SalvoSched.mintTask(P) { __v -> k(__c0, …, __v as
    Payload) } }`, with `SalvoSched.currentPool()` for an omitted `on`
    [task-pool-inherit]. No continuation class, no slot, no `__parked_` entry:
    the lambda *is* the continuation. The captures are bound to `val`s
    **outside** the lambda so they are the values as they were at the mint.
    A free `send fn` itself is an ordinary top-level function returning `Unit`.
  * **[actor-pool-fault-sink] `pool_with_sink(n, sink)`** → `SalvoSched.poolWithSink(n, sink,
    { __reason -> __Msg_Faults.Faulted(Fault(__reason)) })`. The runtime
    holds a `String` and cannot construct the `Faults` *message* (a generated
    class no Salvo fn can name), so the *pool creation site* hands over the
    constructor; `Faulted` is named unqualified, safely, since a file reaching
    `pool_with_sink(n, sink)` star-imports `std/core/actor`.
  * **[actor-watch] [actor-on-idle] `Exit` and `Idle` are the scheduler's
    own**: it is Salvo and builds both, so `watch`/`on_idle` hand it only the
    core's token. What the runtime adds for
    it is an accounting of *undischarged tokens*: `SalvoActorState.owed` counts
    the tokens aimed at an actor, `SalvoPoolState.owed` those aimed at a task or
    held by a frame parked on that pool, and `SalvoReply.tracked` is what stops
    a token being counted twice — a delivery clears it, and so does handing the
    token to the scheduler (`watch`, `on_idle`), which is why a program idling
    with registrations outstanding reports zero. `fireIdle` runs where the
    scheduler runs dry: in `awaitReply` *before* the deadlock report (firing a
    hook is progress, so the report is what firing nothing leaves) and in
    `worker` before it awaits, which is what fires a hook registered by an actor
    while nobody is waiting.
  * **[waitfor-pump] The deadlock report reads a different predicate from the
    hook** (defect fixed 2026-09-18): `idle()` (`active == 0 && quiet()`) is the
    hook's; `stuck()` (`active == parkedFrames && mainWaits > 0 && quiet()`) is
    the report's. `parkedFrames` counts frames sitting in `awaitReply` —
    `SalvoHere.frame` is what tells an activation or task frame apart from
    main's own thread — `mainWaits` counts main's own waits, and `quiet()` adds
    "no waiter is parked on a slot that is already filled", which is the
    delivery-before-pickup window. `reportDeadlock` names the actors parked in a
    wait (`SalvoWaiterState.parkedActor`) beside the gated ones.
  * **`replyto k(caps)`** → `kotlin.run { val (__r, __s) = SalvoSched.mint(__addr!!);
    __parked[__s] = __Cont_H.K(caps); __r }`, with `mintGated` for `replyto!`.
    `SalvoSched.mint`/`mintGated` answer a `Pair` of the token and its slot —
    changed with this slice, mirroring the Rust runtime and `waiter()`, because
    generated code keys `__parked_` by the slot.
  * **`self.k(args)`** → `kotlin.run { val __a = __addr; if (__a != null)
    SalvoSched.send(__a, __Msg_E.K(args)) else this.k(args) }`.
  * **The forwarding stub**, `class __Stub_E_(private val addr: Int) : E`, a
    generated IR handler (`stub`, constructor parameter `addr`) rendered by the
    ordinary handler path, beside the effect: `use addr` builds one and binds it through the same path
    a handler instance takes (`bind_effect_instance`, extracted for exactly
    this) [actor-use-addr]. A spawn clause's addr becomes the same stub, a
    trailing argument of the child's constructor.
  * [kt-actor-ir] **Which actor code is IR and which is the backend's**
    [actor-msg] [actor-dispatch]. The IR builder generates the enums
    (`Decl::Enum`: `__Msg_E_`, carrying the protocol hash; `__Priv_H_`;
    `__Cont_H_`), the dispatch functions (`__dispatch_H_E_`,
    `__dispatch_priv_H_`: a `when` whose arms `Unpack` the variant and make a
    `HandlerCall` on the handler's member) and the stub `__Stub_E_`; the
    backend renders them generically, enums at the end of their module. The
    backend keeps the `SalvoActor` body `__Actor_H_` (`handle`, `resume`,
    `decodeReply`, `__parked_`), the mixed façade `__Fac_H_`, the wire codecs
    and `__PROTO_E_` (`__Codec___Msg_E__`), `__DECODE_`, and the rendering of
    spawn, send, `replyto` and `waitfor`.
  * **Still refused**, matching the Rust backend one for one: a generic
    handler and a generic effect as a protocol.
  * Pool threads are **daemon** threads, which is what makes "the program ends
    when `main` returns" true on the JVM without any shutdown handshake.

## Deliberate cuts ([backend-never-wrong])

Reported as codegen errors, never silent wrong code:

* multi-spread struct literals;
* early `return` inside expression-position lambdas;
* struct literal without an inferable type;
* `copy` of a type with nested mutability or an unknown/generic type
  [kt-copy].

* [proj-disjoint] `Disjoint`'s test for an element, `std/core/ref`'s
  intrinsic `disjoint(a, b)`, is reference identity: `(a !== b)`. Exact for a handle:
  its element is a `canbe Mut` object, never a boxed scalar, and ownership
  means two slots never hold one object.
  * **A call writing through two projections at once checks them**
    (P5c-2b, 2026-11-17), where Rust splits them and its split traps: the
    arguments are bound in order and `salvo.salvoApart(a, b, "main:38:9")`
    runs before the call (`run { val __ap0_ = c; val __ap1_ = d;
    salvo.salvoApart(__ap0_, __ap1_, "main:38:9"); salvo.main.duel(__ap0_,
    __ap1_) }`): identity for objects, `salvoDisjoint` when either is a
    `SalvoSlice`, and otherwise `salvo: two handles to one element at
    <location>`, the text Rust's `salvo_pair_mut` split and
    `salvo_split_ranges` panic with. Exactly two `LentMut` projection
    arguments, not anchored [proj-anchor], as Rust's split takes.
* [proj-handle] The Rust backend's storage paths have no Kotlin counterpart: a
  writable projection is the element reference, and the IR's container type
  on a position (`proj<C>` in a dump) is ignored. A scalar has no `Mut`, so
  no writable projection of a scalar exists and Kotlin never needs a path
  (docs/compiler/Projection-Rendering.md).

* [kt-message-union] **A `message[E]` is its struct, tested by a marker** [actor-message]:
  the interface of an actor effect also nests `interface Message` (`Message_` when an arm
  is called `Message`), and every message arm class implements it. A `message[E]` value
  is the arm's own object, typed `Any` (no box, no sealed interface: the union has no
  declaration, `is_sealed_decl` refuses a `@message` key), a test of an arm is `is
  Inventory.Restock`, and the member test of `message[A, B]` — a free union with one
  member per protocol [kt-free-union] — is `is Inventory.Message`, which the other
  protocol's structs do not satisfy. The marker is never an arm's type and the union's
  name never spells the effect's interface (`free::message_marker`).

* [kt-message-arms] **An actor effect's message arms nest in its
  interface** [actor-message]: `interface Inventory { fun reserve(…); class
  Reserve(…) }`. The arms are the members of a namespace named after the
  effect, and a namespace is otherwise an `object` of its name, which cannot
  sit beside an `interface` of the same name; Kotlin interfaces may hold
  nested classes, and `Inventory.Reserve` names the arm as Salvo spells it.
  A namespace the program writes under an effect's name nests there the
  same way. The arms' codecs follow the interface at top level.
