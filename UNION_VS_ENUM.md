# UNION_VS_ENUM.md: structural unions today, against nominal unions modelled as enums

A comparison written during the `over` build (DISPATCH_OVER.md), not a decision. It records what the two models
cost and buy, the representations between them, and the research that bears on the choice. Nothing here changes
the language; the user decided on 2026-11-28 that named unions stay structural (DISPATCH_OVER.md §11.1, §12).

Sources: DISPATCH_OVER.md §7, §11, §12; `docs/language/Unions.md`; `BACKEND_SPEC.kotlin.md` (`[kt-union-wrappers]`,
`[kt-union-convert]`, `[kt-union-nullable]`); `BACKEND_SPEC.rust.md` (`[rs-union-enums]`, `[rs-union-convert]`).
Papers marked *(from memory)* were not re-checked when this was written.

## 1. What Salvo has today

Two layers, and most of the cost is where they meet.

- **Language level: structural.** `A | B` and `B | A` are one type. A named union is an alias, so two names with
  the same arms are one type. A union inside another union is flattened: `Json?` is `Json`'s arms and `None`. One
  union fits another when every arm of the first fits some arm of the second.
- **Runtime: one shared positional enum.** Rust uses a generic `Union2<A, B>` up to `UnionN`. Kotlin uses a
  generated `sealed interface UnionN` with nested `Ui` wrappers. An arm is identified by its position among the
  runtime arms (`[type-union-arm-identity]`). `None` is `Option` on Rust and nullability on Kotlin. Literals of
  one base type collapse into one arm.

There is no per-union enum. The language is structural and the runtime is a tuple-like sum indexed by position.

## 2. The nominal alternative

Each declared union becomes its own enum: `enum Shape { Circle(Circle), Rect(Rect) }` on Rust, a sealed type on
Kotlin. Converting between unions is something the user writes. This is the design of revisions 7 to 9 of the
earlier union design, rejected on 2026-11-28 with the reason that a type needing identity can be a struct
wrapping the union.

## 3. Costs and benefits

| | Structural (today) | Nominal enum per union |
|---|---|---|
| Conversion between unions | Implicit; each is a rewrap (`[kt-union-convert]`, `[rs-union-convert]`): a per-arm match and a move or copy | Written by the user; nothing implicit |
| Layout | Order-dependent at run time, so `List<Int \| Str>` is not a `List<Str \| Int>`; one canonical layout per union is the stated next piece | One layout per type by construction |
| Containers | Invariant; a union in a type argument must be spelled the same | The types are different, so no question arises |
| Home of an operator | Needs the placement rule (§7): an operator on a union is allowed only if every arm is declared in that file. Without it, `type StrOrInt = Str \| Int : Eq<self> by auto` changes `==` for every importer | The enum is the home; the rule is not needed. (Rust coherence and Haskell orphan instances are the same problem) |
| Dispatch and `over` | Per-arm dispatch is a `when`, so it works with any layout. A sub-union part (`f(Json)` from a `Json \| Str`) rewraps. The Rust copy was removed by the borrowed-union and lent-form work; refusals remain (`rs-narrow-mut:sub-union`, `rs-opt-borrow:mut-copy`) | Nesting makes `f(Json)` free, since `Json` is one arm holding a `Json`. The flat semantics ("`code is Kms` tests any arm of `Kms`", "`Json?` flattens") would then need nested tests |
| Arms with one host type | Handled: `NonEmpty Str \| Str` keeps two wrappers (`Union2<String, String>`) | Handled, because wrappers are explicit |
| Ad hoc unions | Free: `-> Json \| Str \| None` needs no declaration, and widening edits no existing type | Every combination needs a declared enum and conversions. This is the pain behind Rust's `either` crate and the recurring anonymous-enum proposals |
| Collapse and re-typing | Needs rules (§6.3 to 6.5): collapse only where the target type is written, never at a call | Not needed; a conversion is a function |
| Generic code | Needs the spread and bare-variable rules (Q14, `...T`). A generic that takes the whole union shadows per-arm dispatch. Nested optionals need a sentinel on Kotlin | A generic sees an opaque type, so none of this arises |
| Stamps (`by auto`) | Must flatten and fix an order; `cmp` orders arms by the position spelled at the stamp | The declared order is the order |
| Wire and FFI | Maps a shape onto what it is | A stable name is a better fit for formats that need one |
| Backends | Two fixed enums, instantiated generically | Closest to what both backends do natively |

**Where the cost sits.** Most of it comes from flattening combined with positional indices, not from structural
typing itself. Flattening forces a rewrap whenever the arm set or order of source and target differ. A nominal
design that nests would avoid the rewraps and lose the flat semantics `over`, `is Kms` and `Json?` rely on. A
canonical flat layout fixes order and container invariance, but does not remove the rewrap between a sub-union and
a wider union.

## 4. Representations between the two

1. **Today's positional enum with a canonical order (planned).** Keeps the language as it is. One layout per union
   type, so `List<A | B>` and `List<B | A>` become one type. Sub-union conversions still rewrap.
2. **Erase to a common supertype and test with `instanceof`.** What Scala 3 does, and what Kotlin users have
   proposed ([Kotlin forum proposal](https://discuss.kotlinlang.org/t/implementation-proposal-for-union-types/8909)).
   Conversions are free. It fails Salvo's qualifier-distinguished arms (`NonEmpty Str | Str` is two arms of one
   host type), it fails on parameterized arms (Scala's union types are affected by type erasure, see the
   [Stack Overflow discussion](https://stackoverflow.com/questions/67344874/can-scala-3-union-types-fix-the-mapstring-any-problem)),
   and it does not fit Rust's fixed enums.
3. **Per-type tags instead of positions.** OCaml polymorphic variants tag by name, so subtyping between variant
   types needs no conversion ([Garrigue, ML Workshop 1998](https://caml.inria.fr/pub/papers/garrigue-polymorphic_variants-ml98.pdf)).
   The closest precedent for cheap structural sums. Rust would need a different enum design for it.

## 5. Research

- **Semantic subtyping.** [Frisch, Castagna and Benzaken, JACM 2008](https://dl.acm.org/doi/10.1145/1391289.1391293)
  defines subtyping over union, intersection and negation types by sets of values. It is the theory behind "a
  union fits another when every arm fits some arm", and CDuce implements it. Castagna's
  [overview essay](https://arxiv.org/abs/2111.03354) is the readable entry point.
- **Compiling unions.** [Dunfield, "Elaborating Intersection and Union Types", JFP 2014](https://www.cambridge.org/core/journals/journal-of-functional-programming/article/elaborating-intersection-and-union-types/F5922703222B5F9C04C46BAE7AB8F7EB)
  elaborates unrestricted unions to plain λ-terms. The best source on what a structural union costs once it runs.
  [Dunfield and Pfenning, "Untangling Typechecking of Intersections and Unions"](https://arxiv.org/pdf/1101.4428.pdf)
  covers why union elimination is the hard part to check.
- **Flow typing.** [Pearce, "Sound and Complete Flow Typing with Unions, Intersections and Negations", VMCAI 2013](https://types.cs.washington.edu/ftfjp2013/preprints/a7-Pearce.pdf)
  formalises narrowing by tests, which is what `is` does. His language Whiley has structural unions compiled to the
  JVM.
- **Whiley on the JVM and elsewhere.** The Whiley team's [WyLL RFC](https://github.com/Whiley/RFCs/blob/master/text/0021-wyll.md)
  designs the compilation of structural, flow-typed unions: `Object` with boxed primitives on Java, a compile-time
  integer tag applied where a value enters a union, and a "retagging" coercion between unions, which is Salvo's
  rewrap. Open records, whose types are an infinite set, have no finite tag and are left unresolved there. Its
  [subtyping RFC](https://github.com/Whiley/RFCs/blob/master/text/0051-subtyping.md) records the problems of runtime
  type tests on function, reference and open-record types. The original bytecode backend was not read.
- **Rust libraries.** [frunk](https://github.com/lloydmeta/frunk) (`Coproduct`, positional with type-indexed
  injection), [terrors](https://lib.rs/crates/terrors) (`OneOf`, a set of error types narrowed by removing handled
  ones; probably type-erased, not checked), [fed-rs](https://github.com/scooter-dangle/fed-rs) (anonymous tagged
  unions, order-dependent, at most 8 types), and the proc-macros `auto_enums` and EnumX. Language proposals:
  [RFC 402](https://github.com/rust-lang/rfcs/pull/402) and [RFC 2587](https://github.com/rust-lang/rfcs/pull/2587)
  (postponed). None converts between sets for free, and none keeps qualifier-distinguished arms of one host type apart.
- **Row polymorphism and tagged unions.** Rémy and Wand introduced rows (late 1980s to early 1990s);
  [Gaster and Jones, "A Polymorphic Type System for Extensible Records and Variants" (1996)](https://web.cecs.pdx.edu/~mpj/pubs/polyrec.html)
  give the practical formulation for records and variants; Leijen (2005) and Morris and McKinna (2019) extend it
  *(the last three named only from search results, not read)*. Roc's
  [tag unions](https://roc-lang.org/docs/main/langref/tag-unions/) are the current language example: structural
  and extensible, with `..` for the rest of the row, nominal tag unions beside them, and discriminants numbered by
  alphabetical tag name. Roc's [open and closed tag unions design note](https://gist.github.com/rtfeldman/bfcab08dbe26eaefc7be9f2b1fd18ef9)
  and a [follow-up](https://gist.github.com/ayazhafiz/0aa058ba63d349f9a76479829f81caf1) record that people read
  "open" as "all values are listed", which clashes with inferred open unions.
- **Polymorphic variants.** The Garrigue paper above and his "Code reuse through polymorphic variants" (2000):
  structural, open sums with a uniform representation, and the type-inference price paid for them.
- **Open sums as a library.** [Swierstra, "Data types à la carte", JFP 2008](https://www.cambridge.org/core/journals/journal-of-functional-programming/article/data-types-a-la-carte/14416CB20C4637164EA9F77097909409)
  builds open sums from functor coproducts. *(From memory)* it has the problems Salvo met: an order-dependent
  encoding (`f :+: g` against `g :+: f`) and no unique injection when a component repeats.
- **Industry.** Kotlin's rich-errors proposal ([KEEP discussion](https://github.com/Kotlin/KEEP/discussions/447))
  restricts unions to a success type plus error types.
- *(From memory)* Pierce, *Types and Programming Languages*, ch. 19, on nominal and structural typing. Wadler's
  1998 "expression problem" note, which is the closed-enum against open-union trade-off. Tobin-Hochstadt and
  Felleisen, "Logical Types for Untyped Languages", ICFP 2010, on occurrence typing with unions in Typed Racket.

## 6. Could the structural side use a representation that is not a positional enum?

Yes. The positional enum is a choice of the backends, not something the language requires. What the language
needs from a union value is: which arm it is in, the arm's value, and a way to build the same value in a wider
union. A positional index gives the first two and makes the third a rewrap, because the index means something only
relative to one union's arm list. The way out is to give an arm an identity that does not depend on the union.

**A stable arm identifier.** Each arm type (qualifiers included, type arguments instantiated, so `NonEmpty Str`
and `Str` differ, and `Ok Int` is not `Ok Str`) gets an identifier derived from its canonical type, for example a
hash of the canonical spelling. `Arm.type_hash` in the checker already hashes arms without regard to order, so the
ingredient exists. A union value is then the pair of the arm's identifier and its value. Compared with the
positional enum:

- **Widening and reordering become free.** `A | B` into `B | A | C` keeps the same pair. `List<A | B>` and
  `List<B | A>` are one type at run time, so the invariance workaround in `Unions.md` ("Not there yet") goes away.
- **Querying is uniform.** `is T` is an identifier comparison, a sub-union test (`is Kms`) is a set test over
  identifiers, and unwrapping is reading the value. The same code serves every arity, so the per-arity
  `UnionN` files and their codecs are not needed on the Kotlin side.
- **Generic code over unions needs no flat-to-nested rewrap.** Today a `...T` span has to be rebuilt between
  layouts (`[generic-union-span]`, `[kt-union-convert]`). With one representation, a generic that takes "any
  union" is one function, not one per instantiation.
- **A stable name for the wire.** A codec can write the identifier rather than a position, so reordering the arms
  of a type does not change what is written. (As far as `BACKEND_SPEC.kotlin.md` shows, the codecs are generated per
  arity, `UnionNCodec`; whether they write a position was not checked.)

**A map from identifiers to values is the wrong shape.** A union holds exactly one arm, so a map would hold one
entry and pay for a table. The pair is the one-entry form. A map is the right shape for the dual, a record of
every field, which is what a row type is.

**Per backend.** The user-visible contract (identifier, query, rewrap is free) can be the same on both backends,
while each backend spells it, as `[backend-core-layers]` asks.

- **Kotlin: a good fit.** A `class Tagged(val arm: Int, val value: Any?)` allocates what `UnionN.Ui(value)`
  allocates today, and a primitive arm is boxed in both (`Ui` is generic in its payload). A rewrap is the same
  object. Where an arm's host type is unique among the program's unions (a struct class, say), the value could be
  its own tag and be tested with `instanceof`, as Scala 3 does; qualified arms of one host type
  (`NonEmpty Str | Str`) and parameterized arms need the explicit pair, so that would be an optimisation applied per
  arm, not the base design.
- **Rust: partial.** Three spellings, none of which is free.
  1. A compiler-generated enum per distinct set of arms, with variants in identifier order. This is the planned
     canonical layout. It removes the order problem and the invariance problem. A conversion between two different
     sets is still a per-arm match and a move.
  2. A boxed uniform value, `Box<dyn Any>` or an `Rc`. Rewrap is free. Every union value costs an allocation and an
     indirection. `Any` requires `'static`, so the borrowed arms of the lent form (`Union2<&A, &B>`,
     `[rs-lent]`) and `Mut` places would not fit. That is the heart of the Rust side's design, so this spelling
     gives up more than it gains.
  3. A hand-written tagged `union` with the identifier as its tag. Rewrap is a bit copy into a larger layout, still
     a move, and it needs `unsafe` drop glue for every payload.

  The planned canonical enum is the realistic one on Rust. The identifier-based design then lives on Rust as the
  canonical order and as the identity used to compute the conversion, and on Kotlin as the runtime value.

**What it does not fix.** The rewrap between a sub-union and a wider union on Rust remains a move. Nested
optionals on Kotlin (`T?` at `T = Int?`) are about the optional, which is flat in the language, so they still need
a sentinel. Same-host-type arms need the identifier to include the qualifier, which makes arm identity part of the
checker's contract with every backend and every library, so a change to what counts as one arm changes every
stored identifier.

### 6.1 A Rust spelling with generated traits

A variant of the Rust options above: generate a trait per arm, and have each generated union type implement the
traits of its own arms. Not prototyped, and the Rust emitter was not read for this; it is design reasoning.

**The shape.** Each arm type, qualifiers included, gets a generated zero-sized tag type, because `NonEmpty Str`
and `Str` are both `String` in Rust and two impls of one trait for it would collide. The trait is parameterised by
the tag: `trait Has<ArmTag> { type Payload; fn get(&self) -> Option<&Self::Payload>; fn get_mut(&mut self) ->
Option<&mut Self::Payload>; fn inject(p: Self::Payload) -> Self; }`. Every generated union type implements `Has<T>`
for each of its arms. The tag is the stable arm identifier above, lifted to the type level. It is also the
type-indexed injection of frunk's `Coproduct` and of Swierstra's `sub :<: sup` class (§5), which is what keeps
identical host types apart.

**The superset direction works.** A bound `U: Has<A> + Has<B>` reads "this union has at least these arms", and a
`Union3<A, B, C>` meets it as well as a `Union2<A, B>` does. Building, testing and reading an arm therefore work on
any union that holds the arm, and widening needs no rewrap. Narrowing `Union3<A, B, C>` to `A | B` can be a
zero-sized view over `&` or `&mut` of the original that implements the narrower traits. That removes the Rust deep
copy of §11.8 of DISPATCH_OVER.md, and `Mut` writes reach the original instead of a clone, the case that is
silently wrong today (`rs-narrow-mut:sub-union`, `rs-opt-borrow:mut-copy`).

**A consumer needs the opposite bound.** A function that takes `A | B` must know the union holds at most `A` and
`B`, so that its `when` is exhaustive. `Has` says "at least", which is the wrong direction. Two ways out:

- A subset trait in the visitor style, `U: Cases<A, B>`, meaning "I can dispatch to handlers for these arms only"
  (Böhm–Berarducci encoding, *from memory*). A union of arms `{A}` implements it by never calling the `B` handler.
  Its impls depend on arm order, so it needs the canonical order, and the compiler can generate only the impls the
  program uses since it sees the whole program.
- A concrete type at the parameter, which is the design today.

**Where it falls short as the only mechanism.**

- **Return types and storage need a concrete type.** A function returning `A | B` can return only an opaque `impl
  Has<A> + Has<B>`, which a caller cannot consume exhaustively. Fields, `List<A | B>` and map values need a named
  layout, so a rewrap remains at a store or a return. (Under tags with row polymorphism and no implicit widening, a
  return type can instead be a generic parameter the caller chooses; see §6.3.)
- **Function values and closures cannot be generic.** A fn value over a union (`Fn(Union2<&A, &B>)` today,
  `[rs-lent]`) needs a concrete type, so the conversion at that boundary stays.
- **Monomorphization.** Every function with a union parameter becomes generic, so binary size and compile time grow
  with the number of distinct unions it is called with. This is the usual price of bounds over subtyping, as in
  OCaml's row-polymorphic `[> ...]` and `[< ...]` variants (§5), where the runtime is uniform and so costs nothing.
- **Recursion.** A recursive function that narrows its argument to a view of a view of a view can reach rustc's
  instantiation limit. A single `Narrow<W, const MASK>` view over the base union keeps the type bounded.
- **`dyn`.** A trait object allows one non-auto trait, so a `dyn` union needs a combined supertrait per arm set. That
  is the erased design, with its `'static` problem for borrowed arms.
- **Kotlin.** The same idea works with interfaces, but Kotlin has no clean intersection of interfaces as a
  parameter type, and the tagged wrapper above is cheaper.

**Verdict.** A good spelling for call-site narrowing and sub-union calls on Rust: parameter position, `&` and
`&mut` views, no clone and no lost writes, exactly where Rust copies or refuses today. It does not replace the
canonical concrete enum for values that are stored, returned or captured, so it complements it. Worth a prototype
over `narrow_several_arms.sv` and the `over` leaves, measuring code size against the current emission.

### 6.2 Concrete types per arm set on Rust

Section 6.1 leaves one hole: a value that is stored, returned or captured needs a concrete type. Three ways to
generate one. None is prototyped, and the layout claims in the first come from memory of the Rust reference.

**One enum per mentioned arm set, in canonical order, with generated conversions.** Each distinct set of arms the
program mentions becomes its own concrete enum, with variants in canonical order and named by arm identity. The
conversion from `Small` to `Big` is generated once per source and target pair the checker uses, from the arm map it
already computes for `ConvertStep::Rewrap`.

- *Fixed:* `A | B` and `B | A` are one type, so `List<A | B>` and `List<B | A>` are the same type. Conversions are
  shared functions instead of inline matches. The enums are readable and can derive traits.
- *Not fixed:* a conversion is still a move per arm. A borrowed parameter of the sub-union type needs a `&Small`,
  which cannot be had from a `&Big` without a copy. That is the gap §11.8 of DISPATCH_OVER.md leaves: a generic `T |
  S` with `T` bound to a multi-arm union at a borrowed position. Containers stay invariant, so `Vec<Small>` to
  `Vec<Big>` is an explicit O(n) map.
- *Cost:* the number of enums is the number of arm sets reachable through the program's types and narrowings, all
  known at compile time. Code grows with the number of distinct conversions used.

**Variant: a prefix-compatible layout.** Give each arm a program-wide dense integer id and declare every generated
enum `#[repr(u8)]` or `#[repr(u16)]` with the ids as explicit discriminants. From memory of RFC 2195 and the Rust
reference, an enum with a primitive representation and fields is laid out as a union of per-variant `repr(C)`
structs that each start with the tag, so each arm's payload offset does not depend on the other variants. If that
holds, a `&Big` whose tag is in `Small`'s set can be reinterpreted as a `&Small`, and `&mut` the same way.

- *Gain:* zero-copy narrowing to a concrete `&Small`, which closes the §11.8 gap (a `T` bound to `Small` borrows as
  `&Small`). It works for fn values, closures and `Vec<&Small>`, and `Mut` writes reach the original.
- *Direction:* only narrowing works by reference. Widening `&Small` to `&Big` would hand out a reference whose
  dereferenceable range is smaller than `size_of::<Big>()`, which is undefined behaviour. Widening stays a move.
- *Cost:* generated `unsafe` resting on layout rules to be re-checked against the Rust reference and run under Miri.
  An explicit `repr(u8)` grew a three-arm enum of `i64`, `String` and `bool` from 24 to 32 bytes (§6.3 measurements): the
  tag can no longer share a niche with `String`'s capacity. `Option<E>` stayed free. It needs a whole-program arm table, which unions already have
  (`UnionN` is generated for every size the program uses).

**A struct per union with one `Option` field per arm.** Fields are keyed by arm identity, so order never matters,
and "exactly one is `Some`" is kept by the generated API.

- *Good:* narrowing is safe field borrowing. `&mut Big` splits into a view holding `&mut Option<A>` and `&mut
  Option<B>`, with no `unsafe`, and writes reach the original. Widening a value moves the fields and leaves the rest
  `None`.
- *Bad:* size is the sum of the arms, not the maximum. The one-hot rule is not in the type, so illegal states exist
  and equality and hashing must check them. There is no single discriminant, so a `when` over *n* arms is *n* field
  tests, not a jump table.
- *Limit:* a view is *n* references where the enum's lent form is one, and a `&Small` from a `&Big` is impossible,
  since the fields cannot be a prefix of every superset. It solves narrowing by view, not the borrowed-generic gap.

**One global arm enum with a phantom set type.** Every arm in the program goes into one enum, and a union value is
that enum plus a phantom type naming its set. Conversions are free in both directions. Every union value is as big
as the biggest arm in the program unless large arms are boxed, and the arm set must be closed over the whole
program, which sits badly with separately compiled std.

**With the traits of 6.1.** A concrete type per set covers fields, returns, containers, closures and fn values; the
traits cover parameter position and views. If the prefix-compatible layout is sound it may make the trait views
unnecessary for narrowing, since it gives a concrete `&Small` with no generic recursion and no fn-value problem.

**Order of work.** One enum per arm set with canonical order and shared conversions first: it fixes the order and
invariance problems and needs no `unsafe`. Then prototype the prefix-compatible cast, after checking the layout
guarantee, on `narrow_several_arms.sv`. The struct of options and the global enum wait, unless sizes turn out not to
matter. None of this applies on Kotlin, where the tagged wrapper of §6 already has these properties.

### 6.3 Under tags with row polymorphism

§6.1 and §6.2 assume implicit widening: `A | B` flowing into `A | B | C`. Every conversion cost in them comes from
that. Under tags with row polymorphism (§9) there is no subtyping, and the Rust problem changes:

- **Entering a union is injection.** `Ok(x)` is checked against the expected closed row, which is known from an
  annotated parameter, return or `let`.
- **Open rows are monomorphised.** A function over `[Ok T, ...r]` is compiled once per concrete `r`, as in Roc. The
  caller picks `r`, including for the return type.
- **Conversions between rows are rare and explicit:** consuming an arm (narrowing), and an explicit `widen`. Keeping
  implicit widening of closed rows is a language decision; if kept, it needs generated `From` impls as in §6.2.

**Options for the Rust layout.**

| Option | Layout | Row polymorphism | Verdict |
|---|---|---|---|
| Nested `Coproduct` (frunk's `Inl`/`Inr`, or `Here`/`There`) | A chain of nested enums | Type-level lists and index witnesses, or specialisation in the compiler | Viable. Measured (below): the same size as the flat enum and a jump table at 16 arms. The remaining objections are readability, hand-written host files, no control over tag values, and trait solving if the `Pluck`-style traits are used. |
| Flat enum per label set, generic over payloads | One enum, variants in sorted label order | Generated traits, monomorphised | Recommended; below. |
| Stable-tag `repr(uN)` layout with unsafe casts | The same flat enums, explicit discriminants from program-wide label ids | The same, plus zero-copy views | An optimisation to add later if measurements ask for it (§6.2). |
| One global arm enum with a const-generic mask for the set | Size is the largest arm in the program | Rows are masks; every conversion is free | Memory cost and a whole-program arm set. Only if sizes do not matter. |
| Boxed uniform value (`Box<dyn Any>` or a thin tagged pointer) | One pointer | Free retyping | An allocation per value, and borrowed arms break (`'static`). The Kotlin model, wrong for Rust. |

**The recommended shape.**

- **One enum per label set, generic over its payload types.** Variants are in sorted label order and discriminants are
  the sorted rank, as in Roc. `Ok Int | Err Str` becomes `Row_Err_Ok<String, i32>`. The number of generated enums is the
  number of distinct label sets, not of payload instantiations. It is the flat, code-generated form of the coproduct
  idea.
- **Generated traits per enum and per label.** `Has<tag::Ok>` gives inject, get and get-mut. `Split<tag::Ok>` gives
  `fn split(self) -> Result<Payload, Rest>`, with `Rest` an associated type naming the enum without that label; that is
  how an open-row consumer takes one arm and passes the rest on.
- **Return-position polymorphism.** With no subtyping a return type can be a generic parameter the caller chooses
  (`fn f<R: Has<Ok<i32>> + Has<Err<String>>>() -> R`), and rustc infers it from context. This corrects §6.1, which
  said a return needs a concrete type; only closed returns do.
- **Matching** is one `switch` on the tag. The optional stays outside as `Option<Row_...>`.

**Costs.** Compile time and code size grow with the number of distinct rows at the call sites of open-row functions,
the usual price of monomorphisation. `Split` moves the payload out, so a borrowed narrowing still needs the lent form
or the prefix layout of §6.2.

**Deferred:** prefix-compatible unsafe casts until a benchmark or the borrowed-narrowing gap asks for them; the global
enum and the boxed value; implicit widening of closed rows unless wanted.

**Measured** (rustc 1.98, `-O`, arm64; a scratch program, not kept):

| Case | Flat enum | Nested coproduct |
|---|---|---|
| `i64 \| String \| bool` | 24 bytes | 24 bytes |
| Three or six arms with no niche (`i64`, `f64`, `u64`, ...) | 16 bytes | 16 bytes |
| Eight arms of `u8`, `u16`, `u32` | 8 bytes | 8 bytes |
| Sixteen scalar arms | 32 bytes, jump table | 32 bytes, jump table |
| The same three arms with `repr(u8)` on the flat enum | 32 bytes | not applicable |
| `Option<flat>` and `Option<nested>` for the three-arm case | 24 bytes | 24 bytes |

rustc merges the nested tags, so the nested form is as small as the flat one, and its match compiled to the same kind of
dispatch in the sixteen-arm case (a handful of compares for six). One architecture and one optimisation level were tried,
and debug builds were not. The same table says a `repr(uN)` tag costs size here, which weighs against the
prefix-compatible layout of §6.2.

**Specialise in the compiler instead of with traits.** An outside suggestion (a code generation scheme built on a nested
`Coprod<H, T>` with `Here` and `There`) points at a simpler route than the traits above: monomorphise row-polymorphic
functions in the compiler, as Roc does, so each call site gets a function over concrete rows, with plain constructors and
matches and no `Has` or `Split` bounds. That skips rustc's trait solving entirely and needs no associated `Rest` type.
The traits stay as a fallback only if separate compilation of std ever returns. Specialisation belongs to the Rust backend,
not to core, because Kotlin does not specialise: it erases rows and relies on the uniform tagged value of §6. A function
generic in both a type and a row would be specialised on the row and left generic in the type.

Points from that suggestion that need adapting to Salvo:
- **Arms identify by label, not by type.** Deduplicating by payload type would merge `Ok Str | Err Str`. Each arm of a
  nested form needs a zero-sized label wrapper (`Tagged<tag::Ok, String>`), and the canonical sort key is the label.
- **Hand-written host files.** `platform/std/**/*.rs` are written by hand against the generated unions. `Union2::U1(x)`
  reads well there; `There(There(Here(x)))` does not. Generated, checked-in example code has the same readability cost.
- **No control over tag values.** A flat enum can take explicit discriminants for a stable wire or host layout, which Roc
  uses at its host boundary. A nested form cannot.
- **The prefix layout of §6.2 is not available** to a nested form, since its layout is whatever rustc picks.
- **Widening is the same work.** `A | C` into `A | B | C` is a per-arm remap in either form, so the nested form does not
  remove that cost; dropping implicit widening (above) does.

The two forms can be combined: flat, named, generated enums per label set, emitted through compiler-side specialisation
with no traits. That keeps readability, host files and tag control, and takes the main saving from the outside suggestion.

**To check before committing:**
- compile time of open-row specialisation on a std-sized example, and on x86 and in a debug build;
- that the specialisation key (function, concrete rows) keeps the number of copies small in real programs;
- how a function generic in both a type and a row specialises, with the type left to Rust generics.

### 6.4 A worked example on Rust

The recommended shape of §6.3, flat enums per label set and specialisation in the compiler, as it would look. The
generated Rust below was compiled and run (rustc 1.98). The Salvo syntax is illustrative, with `...r` as the row
variable.

```salvo
tag Ok<T>
tag Err<E>
tag Timeout

fn parse(s: Str) -> Ok Int | Err Str { ... }

// handles Ok, passes whatever else is in the row straight through
fn double_ok<...r>(x: Ok Int | ...r) -> Ok Int | ...r {
    return when x {
        is Ok { Ok(x * 2) }
        else { x }
    }
}

fn report(x: Ok Int | Err Str | Timeout) -> Str { ... }      // does not keep x
fn consume(x: Ok Int | Err Str | Timeout) -> Str { ... }     // keeps or consumes x

fn main() {
    let a = parse("4")                       // Ok Int | Err Str
    let b = double_ok(a)                     // r = Err Str
    let d = double_ok(fetch())               // fetch() is Ok Int | Err Str | Timeout, so r = Err Str | Timeout
    report(b :: _)                           // widening to the parameter's type: b is used again below
    consume(b :: _)                          // widening: last use of b
    consume(Ok(5))                           // no widening: built at the parameter's row
}
```

One enum per label set, generic over its payloads, variants in sorted label order. The lent form is the same enum at
references.

```rust
pub enum RowErrOk<E, O> { Err(E), Ok(O) }
pub enum RowErrOkTimeout<E, O> { Err(E), Ok(O), Timeout }

impl<E, O> RowErrOk<E, O> {
    pub fn lend(&self) -> RowErrOk<&E, &O> {
        match self { RowErrOk::Err(e) => RowErrOk::Err(e), RowErrOk::Ok(o) => RowErrOk::Ok(o) }
    }
}
```

One specialisation per row the function is called with. There are no traits and no bounds.

```rust
pub fn double_ok__r_Err_Str(x: RowErrOk<String, i64>) -> RowErrOk<String, i64> {
    match x {
        RowErrOk::Ok(n) => RowErrOk::Ok(n * 2),
        other => other,        // input and output rows are the same type, so the rest passes on as it is
    }
}
pub fn double_ok__r_Err_Str_Timeout(x: RowErrOkTimeout<String, i64>) -> RowErrOkTimeout<String, i64> {
    match x {
        RowErrOkTimeout::Ok(n) => RowErrOkTimeout::Ok(n * 2),
        other => other,
    }
}
```

The specialisation key is the function and its concrete rows. When the output row differs from the input row (say `Bool
| ...r`), the pass-through arm becomes a per-arm remap instead of `other => other`.

The widening conversion is generated once per (source set, target set) pair a call needed, and is generic over the
payloads:

```rust
impl<E, O> From<RowErrOk<E, O>> for RowErrOkTimeout<E, O> {
    fn from(x: RowErrOk<E, O>) -> Self {
        match x { RowErrOk::Err(e) => Self::Err(e), RowErrOk::Ok(o) => Self::Ok(o) }
    }
}
```

**Widening at a call.** The checker records an arm map on the argument, from source label to target label (the shape
`ConvertStep::Rewrap` has today). The emitter chooses the Rust spelling from how the callee takes the parameter:

| Call | Generated Rust | Cost |
|---|---|---|
| `report(b :: _)`, `b` used again, parameter not kept | `report(RowErrOkTimeout::from(b.lend()))` | two O(1) steps, no clone |
| `consume(b :: _)`, last use of `b` | `consume(RowErrOkTimeout::from(b))` | a move |
| `consume(Ok(5))` | `consume(RowErrOkTimeout::Ok(5))` | none: the value is built at the parameter's row |
| `double_ok(a)` | `double_ok__r_Err_Str(a)` | none: `r` is inferred from the argument |

The lent case is where generic-over-payloads helps: the lent form of `RowErrOk<String, i64>` is `RowErrOk<&String,
&i64>`, so the same `From` impl widens a lent union. That is the Rust copy problem of §11.8 of the earlier design
document, at the cost of two O(1) steps. This assumes today's lent convention for parameters that are not kept
(`Union2<&A, &B>`, `[rs-lent]`); the emitter was not re-read for it.

**Not settled:** the number of distinct (source, target) pairs in a real program and their compile-time cost; the
number of specialisation copies on a std-sized program; and a function generic in both a type and a row. Widening is
written by the user (§6.6).

### 6.5 Widening and containers: a list of a union type

Implicit widening of a *value* is a cheap conversion at a call. A *container* of unions is different, because widening
`List<Ok Int | Err Str>` into `List<Ok Int | Err Str | Timeout>` changes every element.

**What the two reference languages do.**
- **OCaml** has subtyping only by explicit coercion, `(x : t1 :> t2)`
  ([manual](https://ocaml.org/manual/polyvariant.html)). `list` is covariant, so `([`A] list :> [`A | `B] list)` is
  accepted *(from memory)*. Coercion is a type-level operation only, with no run-time work, because every variant
  value has the same representation. Mutable containers (`array`, `ref`) are invariant, so there is no such coercion
  for them. A list literal of variants is typed with an open row (`[> `A | `B ] list`), so its elements are born at
  whichever row the uses require.
- **Roc** has no subtyping and no coercion. A closed `List [A]` cannot be passed where `List [A, B]` is expected; the
  program maps over it. A value with an open (wildcard) row unifies with its use, so a list built from literals takes
  the row it is used at; that is the "born at the final type" case. I found no Roc documentation about lists
  specifically; this is inferred from its unification model and from its design notes on open and closed unions. After
  specialisation the two list types have different element layouts, so a conversion is real work there too.

**Why Rust differs from OCaml here.** OCaml's coercion is free because the representation is uniform. On Rust a `Vec<RowErrOk<..>>`
and a `Vec<RowErrOkTimeout<..>>` can have different element sizes, so converting is an O(n) rebuild. On Kotlin, with the
uniform tagged value of §6, it would be free. The same Salvo program would then have different costs on the two
backends.

**Choices for a list, with implicit widening of values kept.**

| Choice | Behaviour | Cost on Rust |
|---|---|---|
| Containers invariant (today's rule) | `List<Narrow>` where `List<Wide>` is wanted is an error | none |
| Implicit conversion of a read-only list | `List<Narrow>` converts to `List<Wide>` at the call | O(n); a consumed list can be mapped in place (`into_iter().map(From::from).collect()`, which can reuse the allocation, *from memory*); a borrowed list needs a clone of every element, a hidden O(n) allocation |
| `Mut List` | Must stay invariant: through the wider view someone could store a `Timeout` into a list typed `Narrow` | not applicable |

**Ways to avoid converting a container at all, available under the invariant choice:**
- **Expected-type propagation.** A list literal or constructor takes the element row of its expected type, so
  `consume_all(List(Ok(1), Err("x")))` builds the elements at the parameter's row. The same holds for `add(xs, x)`,
  where only the single element widens (O(1)).
- **Row-polymorphic element.** A callee written as `fn f<...r>(xs: List<Ok Int | ...r>)` is specialised on `r`, so it
  accepts any element row with no conversion.
- **A `map` over the list** with a widening lambda, for the remaining cases (`map(xs, (x) -> x :: _)`, where the expected
  element type must be known). Re-typing does not convert a list itself (§6.6).

**The friction point.** A local without an annotation, `let xs = List(Ok(1))`, gets the closed row `Ok Int`, and a later
call wanting `List<Ok Int | Err Str>` is an error. Roc's answer is an inferred open row; with the "what is written wins"
principle a closed row is the default. A limited remedy would give an unannotated local an inference row variable
that unifies with its uses inside the function and never escapes. That is a language decision.

Recommended: implicit widening for values, containers invariant, with the three ways above; revisit implicit conversion of
a consumed list if the friction shows up in practice.

### 6.6 Explicit widening and re-typing

Decisions taken in discussion, for the design in §6.3 to §6.5. Implicit widening of a multi-arm union is dropped, and
the user writes the conversion.

**Syntax.**
- **Tags are applied by prefix**, as `Mut` already is on an expression (`Mut Str("hello")`): `Ok 15`, `Ok x`. `Ok(x)` is
  the same thing with a parenthesised operand, so a type-named function `Ok` is not needed.
- **Re-typing moves to `::` and `::=`.** The pair sugar (`a: b` is `(a, b)`) makes `e: T` ambiguous at the top of a call's
  arguments and forces the parentheses of `(e: T)`. With `::` the re-typing is written `report(b :: _)`, and the
  statement form `x := T` becomes `x ::= Int | Str`. The list after `::` is the deduction list that `: -Q` takes today
  (`p :: -Mut`, `list ::= -Ok`).
- **`_` after `::` means the expected type.** `report(b :: _)` re-types `b` to the type the call expects. It widens
  when the expected union is larger and collapses when it is smaller, so one form covers both directions. With no expected
  type (an unannotated `let`) it is an error, and so is a target that lacks an arm of the source; the message names the
  missing arms. `b :: Ok Int | Err Str | Timeout` with the type written in full stays valid.
- **Re-typing does not convert containers.** A list of one union type becomes a list of another through `map`, so the
  O(n) work is a visible call.

**Which conversions are written and which are not.**

| Situation | Rule | Example |
|---|---|---|
| A value that is a single arm (a labelled `Ok Int`, or `circle` for `Circle \| Rect`) into a union holding it | Implicit: the arm is already identified | `let x = Ok 15` then `print(x)` |
| A bare payload into a labelled arm | The tag is written. `[qual-arm-infer]` goes, so even a lone candidate is not guessed | `print(Ok x)`; `print(15)` is an error naming `Ok` and `Err` |
| A multi-arm union into a larger one | Explicit | `report(b :: _)` |
| A branch join (`if`, `when`, `?:`) | Implicit, as today | `if c { parse(s) } else { Timeout }` |
| A `return`, an annotated `let`, a field | Explicit | `return parse(s) :: _` |
| Collapse | Explicit | `read() :: _` |
| A container of unions | `map` | `map(xs, (x) -> x :: _)` |

With `Ok Int | Err Int` both arms take an `Int`, so no inference could choose between them, which is why the tag is written.

**Ownership.** A re-typing keeps the ownership of its operand, so `report(b :: _)` can still emit `from(b.lend())`
and leave `b` usable (§6.4). A re-typing of a `Mut` or borrowed union stays refused, as today, since a place cannot
change shape.

**Changes elsewhere.** `::` is a new token; it is used nowhere in Salvo syntax today. Every `e: -Q`, `(e: T)` and `x := -Q`
in `docs/language/`, std, the tests and the examples is rewritten, and `Unions.md`'s "What cannot be converted" no longer
lists a union inside a type argument as a re-typing case.

## 7. If enums were the fundamental path, could operators recover the structural benefits?

Most of the conversions, not the inference. Take "enum" to mean what the nominal design would be in Salvo: a
declared closed set of existing types, with an identity of its own (`type Shape = Circle | Rect`, nominal). What
each structural benefit becomes:

| Structural benefit today | With enums as the base, and an operator to add |
|---|---|
| Inject an arm into the union | Implicit, as now: a `Circle` where a `Shape` is wanted wraps. Nothing to add |
| Widen a union by writing more arms | A **spread** in the declaration, `type Shape3 = ...Shape \| Triangle`, plus an implicit upcast `Shape` into `Shape3` whenever the arms of the source are among the arms of the target. This is the subtyping rule of `Unions.md`, restricted to declared enums |
| Narrow to a sub-union (`is Kms`) | `is Kms` on an enum that holds `Kms` as an arm (nesting), or a **narrowing test** into any declared enum whose arms are among the subject's. The result has the sub-enum's type |
| Remove an arm | A type-level **exclude** operator (`Shape - Circle`), as in TypeScript's `Exclude`. It produces a type, and a declared enum is needed to name it, unless comptime builds one |
| Per-arm dispatch | Unchanged. It is a `when` over a closed set, which any enum is |
| Operators and `by auto` on a union | Simpler than today: the enum is the home, so the placement rule (§7 of DISPATCH_OVER.md) and the stamp-at-foreign-arms refusal are not needed |
| Join of two branches (`if c { a } else { b }`) | **Not recoverable by an operator.** The checker joins the branch types into a union today. With enums the join of a `Circle` and a `Rect` has no type unless one is declared or written |
| Ad hoc `-> Json \| Str \| None` | Not recoverable either, for the same reason |
| Order-free equality of types | Not needed: each enum has one order |

Three observations.

- **The spread and the narrowing test are the structural rules again.** "Arms of the source are among the arms of
  the target" is today's fit rule, and the ambiguity cases come with it (a `P Q Str` into `P Str | Q Str`). What
  changes is where it is applied: at an explicit upcast or narrowing, not at every assignment, call, return and
  join. That fits the existing rule that a collapse happens only where the target type is written, and it moves
  every cost to a place the user wrote down.
- **Nesting against spreading is a choice the user must make.** `type Code = Kms \| "Queue"` either holds `Kms` as
  one arm (so `f(Kms)` can take it, and `is Kms` tests one arm) or spreads `...Kms` (so `Code` is flat and
  independent, and getting a `Kms` back is a narrowing that can fail). Today's design always spreads and always
  allows the way back, so there is no choice and no loss of the original arm.
- **Comptime could build the derived enums.** Salvo has stamped comptime functions, and `Union` is already a
  comptime kind (`name: Str?`). A comptime function that takes arms and returns a declared enum would give
  exclude, intersect and extend as library code, with generated conversions. DISPATCH_OVER.md §11.6 parks
  type-producing compile-time forms, so that is a larger piece of work than an operator.

What would be lost is inference of joins and the lightness of ad hoc unions, and those are what the checker leans
on most (`?:`, `when` and `if` joins, return types). An enum-first language would need a rule for the join of
unrelated types, and the usual answers are an error that asks for an annotation, or an anonymous union that
reintroduces the structural side (§8).

## 8. Could both exist: a limited structural union and named enum-like unions?

This is the combination several languages ship, which is some evidence it is livable: Scala 3 has union types and
`enum`; Ceylon had union types and enumerated class hierarchies; and Kotlin's rich-errors proposal restricts
unions to a success type plus error types while sealed classes stay the general closed sum
([KEEP](https://github.com/Kotlin/KEEP/discussions/447)). The question is which half carries which job.

**A split that keeps the user's cost low.**

| | Anonymous union `A \| B` (structural, limited) | Named union (nominal, enum-like) |
|---|---|---|
| For | Return types, parameters, joins, a local choice among a few things | A domain concept with behaviour, an identity or a wire form |
| Identity | Its set of arms | Its declaration |
| Has | Construction, `is`, `when`, per-arm dispatch, `over`, widening to a wider anonymous union, `?` | Everything an anonymous union has, plus a body of functions, operators, `by auto` |
| Does not have | Declared operators, a body, `by auto` on foreign arms (the §7 and §8 rules of DISPATCH_OVER.md have nothing left to refuse) | Implicit conversion to another named union. Conversion to an anonymous union that holds its arms is implicit; the reverse is a written conversion `Shape(u)` |
| Equality | Opt-in with `over`, as today | The declared one, or a stamp |

Under this split the placement rule shrinks to "operators go on named unions, which are their own home", the
back door for `StrOrInt` closes (a named union is no longer an alias), and anonymous unions keep the free ad hoc
form and the join inference. The rule of thumb for users is one sentence: write `A | B` for a choice you make in
passing and name it when it needs behaviour.

**It can be built from what exists.** The user's current answer to identity is a struct wrapping the union,
`struct Shape { value: Circle | Rect }`. A named union can be that struct made transparent: one field, the
anonymous union, with `is`, `when` and per-arm dispatch forwarded through it, and the conversions above as the
constructor and the implicit upcast. Then the runtime has one representation (§6), the named union is a wrapper
around it, and the only new machinery is the forwarding and the conversion rules. That is the smallest step, and
it is a surface decision rather than a representation one.

**Where the complexity goes.**

- *Two kinds to choose between.* The user has to pick one for each union, and moving a union from anonymous to
  named changes every place that builds or converts it.
- *The boundary.* Each crossing from a named union to an anonymous one is a rewrap, as every conversion is today,
  so the cost does not disappear. It becomes visible, because it sits at a conversion the user wrote.
- *Flattening, restated.* A named union placed inside an anonymous one must either spell its arms out (today's
  `Json?` meaning, which keeps `is Kms` and per-arm dispatch working and keeps the flat layout) or stay one arm
  (nesting). Spelling out is the one that preserves what exists, and it means a named union is nominal for
  identity and structural for membership.
- *Named unions of named unions.* The same choice again, and the same answer (spell out) keeps one rule.

**Recommendation, for the user's decision.** Do the representation work of §6 first (stable arm identifiers on
Kotlin, canonical order on Rust), since both the structural-only and the both-kinds designs need it and it removes
the order and invariance problems on its own. Then, if the placement rule and the stamp refusals prove heavy in
use, add the named kind as a transparent wrapper. That is reversible: the wrapper is a library of conversions
over the structural union, and nothing in it forbids dropping it. The alternative to avoid is an enum-first
language, whose price is the loss of join inference and ad hoc unions (§7).

## 9. Tagged unions with row polymorphism, or untagged unions with subtyping?

A different cut through the same design space. Section 3 compared structural with nominal unions. There is a second
axis, and Salvo sits across it: what *identifies an arm*.

### 9.1 The two families

| | Untagged unions with subtyping | Tagged unions with row polymorphism |
|---|---|---|
| Examples | TypeScript, Scala 3, Ceylon, Whiley, and Salvo's types today | OCaml polymorphic variants, Roc structural tag unions, PureScript `Variant` *(from memory)* |
| An arm is | a type | a label (the tag) with one payload type |
| A value enters by | its type fitting an arm | naming the label (`Ok(x)`), or a label the context expects |
| Widening | subtyping: `A \| B` fits where `A \| B \| C` is wanted | a row variable: `[A, B, ..r]` stands for "these and whatever else" |
| Two arms with one host type | impossible, unless the user adds a discriminant (TypeScript's `kind` field) | natural: `Ok Str` and `Err Str` are two labels |
| Joins (`if`, `when`) | the union of the branch types | an open row, extended by each branch |
| Exhaustiveness | over the declared arms | closed row: exactly these; open row: these and a catch-all |
| Inference | subtyping constraints, plus rules for which arm | Hindley–Milner with row unification |
| Run time | a type test, or erased and tagged by the backend | a discriminant number, set from the label |

Roc is the closest worked example for compiled targets, and its facts bear on the earlier sections. A label has one
payload type in a row. The row variable disappears at compile time, because Roc specialises code to each concrete
set. The discriminants are numbered by alphabetical tag name, so the layout does not depend on how a union was
written. The payload area is as large as the largest payload. Structural tag unions cannot be recursive. Roc also
keeps nominal tag unions beside the structural ones and lets a structural tag become the nominal type where the
context expects it (`Ok(age)` becomes a `Try`), which is the "both kinds" design of §8, already built.

### 9.2 Where Salvo sits

Salvo is the first family at the type level and the second at run time. The type system identifies an arm by its
type, qualifiers included, and relies on subtyping to widen. The backends tag every value (`UnionN.Ui`) and the
qualifiers `Ok`, `Err`, `Errs`, `Thrown`, `Emitted` and `Other` act as synthetic labels, erased at run time, that keep
two arms of one host type apart.

A large share of the union rules exist to answer "which arm is this value in, or going into?" by looking at types:

- the most specific arm, and the error when none is (`P Q Str` into `P Str | Q Str`);
- the collapse rules and where a collapse is allowed (§6.3 to 6.5 of DISPATCH_OVER.md);
- `[qual-arm-infer]`, which wraps a bare value into the one provenance-tagged arm it fits;
- incompatible tags, `Ok !canbe Err`, and the "Tags that never meet" section of `Unions.md`;
- the ambiguity rules for binding type variables to arms (Q14, two bare variable arms, `...T`);
- arm identity by type hash, for stamps and for the hash of a union.

A label answers the question by name, and then most of these have nothing to decide.

### 9.3 What labelled rows would change

| Today | With labelled arms and row variables |
|---|---|
| Most specific arm, ambiguity errors, `[qual-arm-infer]` | Gone. The value enters under the label written (or the one expected). |
| Collapse of two arms into one | Not implicit. The user writes the mapping. |
| `Ok !canbe Err` | Gone. Labels in one row are distinct, and `Ok(Err ..)` is a payload that happens to be an `Err`. |
| `U <: V` by arm fit | Row unification. `[Ok Int, ..r]` accepts any row with `Ok Int`. This is the `Has` bound of §6.1 (open row, lower bound) and the closed row is its upper bound, OCaml's `[> ...]` and `[< ...]`. |
| Spreads and Q14 | `..r` is the spread. Labels are unique in a row, so `T \| Box<C>` against `Str \| Box<A> \| Box<B>` cannot arise as an ambiguity: two labels with one payload shape are two labels. `Ok A \| Ok B` is not a row; write `Ok (A \| B)`. |
| Joins | A row inferred from the branches. Roc infers it open, and its own notes record that people expect closed. Given the user's rule that what is written wins over inference, a written row would be closed unless it ends in `..`. |
| Layout | Sort by label. This is the canonical order of §6.2, derived from names, not hashed from types. It also fixes a stable wire name for each arm (§6). |
| Same-host arms (`Ok Str \| Err Str`) | Natural. |
| `Other` and literal unions | Not a tag. `"A" \| "B" \| Other Str` is one `Str` at run time, and `is Other` means "not one of the listed literals", a test on the value. A real discriminant would end the plain-string layout. It stays a qualifier, or becomes its own open-literal-set feature. |
| State qualifiers as arms (`NonEmpty Str \| Str`) | Not labels. These split by a predicate, not by a minted tag, and would either stay a separate mechanism or become two labels (`NonEmpty(Str) \| Plain(Str)`). |

The effect variables of `Lambdas-and-Variadics.md` (`[E]`) are already rows over effects, so a row variable over arms
would not be a new kind of idea for Salvo's checker.

### 9.4 Costs and risks

- **A new core of inference.** Row unification replaces the subtyping and arm-fit rules at the centre of the union
  checker. DISPATCH_OVER.md is mid-build on those rules (arm identity by type in package 5, `over` parts and `by auto`
  stamps), so the change touches work in flight.
- **Transparency.** Salvo's tags are transparent: an `Ok Int` is an `Int`, `p + 1` works on it, and a call reaches
  `f(Int)` for an `Ok Int` arm. Roc's `Ok(n)` is a wrapper that a match must take apart. Labels would keep Salvo's
  rule only if a labelled arm is the label *on the arm* and the payload keeps its own type, qualifiers and places
  (`Ok NonEmpty Mut List<T>` stays `Ok` through an `add`). That has to be said as a rule.
- **Unlabelled arms.** Today's `Circle | Rect` and `Str | Int` have no label. The simplest bridge is that an arm with
  no written label takes its type's canonical name as the label. Then `Circle | Rect` is `[Circle Circle, Rect Rect]`
  and nothing existing changes identity. Arms of one generic shape (`List<Int>` and `List<Str>`) get a label from the
  full type, which is today's identity again, so the bridge keeps the hash-by-type for them.
- **Who owns a label.** OCaml and Roc make a label global by name. Two libraries each using `NotFound` with different
  payloads would then clash when their errors meet in one row. A label declared in a module, as qualifiers are, keeps
  identity by declaration and keeps the placement rule of §7 of DISPATCH_OVER.md (an operator belongs in the file that
  declares every arm's label).
- **Backends.** Row-polymorphic code is polymorphic in layout. Roc monomorphises the whole program. Rust can do that
  with the `Has` traits of §6.1 or with one enum per set. Kotlin needs the uniform tagged value of §6, keyed by label
  id, so one compiled function serves every row. The tagged-value design is the same one this section would need.
- **Recursion.** Roc forbids recursive structural tag unions because of their awkward properties. Salvo already has an
  open defect on recursive types (ROADMAP "Recursive types"), and rows over them would need that settled first.

### 9.5 Would tags replace provenance qualifiers?

For most of std's provenance qualifiers, yes. They split in two:

- **Role labels, used only to tell union arms apart:** `Ok`, `Err`, `Errs`, `Thrown`, `Emitted`. (`Other` is not one: see the
  literal-union row of §9.3.) They are
  minted, erased and exclusive alternatives. These are labels.
- **Claims about a handle:** `Ordered`, `ShardKeyOrdered`, `Dedicated`, and user claims such as `Authenticated` or an
  environment id. They stack freely and commute (`Authenticated FromCache Request`), are droppable, survive `Mut`,
  and appear on values that are in no union. A label does not behave this way: labels name exclusive alternatives
  and nest (`Authenticated(FromCache(Request))` is not the same type as the reverse).

So tagging could replace the role family, and the `provenance` kind would then mean claims only. What would go away:
`!canbe` and its section, `[qual-arm-infer]`, and the special cases for "an arm carrying exactly one provenance
qualifier". What stays: mint-only constructive qualifiers, and the whole state-versus-provenance split for claims. The
`Qualifiers.md` text already says what these tags are for, "which arm it is", so the change names the second use and
gives it its own mechanism instead of borrowing the first one's.

### 9.6 Staging, for the user's decision

The representation work of §6 is needed in every case, and it is the same work: a stable arm identifier is a label.
Three ways to proceed, each leaving the next open:

1. **Keep arms identified by type.** Do the canonical layout (§6, §6.2). No language change.
2. **Introduce declared labels for the role family only.** `Ok`, `Err` and the rest become labels that identify an
   arm, with today's fit rule unchanged for arms that are plain types. This drops `!canbe` and `[qual-arm-infer]`, and
   needs no row inference. Unlabelled arms keep their type as identity, so the work in flight stays valid.
3. **Row variables over arms**, replacing union subtyping with row unification, once step 2 has shown how much of the
   arm-fit machinery is left.

Step 2 is the smallest one that tests the idea: it settles transparency, label ownership and the fate of state
qualifiers as arms, which are the open questions above, without rewriting the checker's core.

**Direction chosen (user, after this section was written).** Not struct wrappers for union tags (a `struct Ok<T>`
as the arm), because they give up the transparency of `Ok Int`. Move every arm-discriminating use to union tags
(step 2: `Ok`, `Err`, `Errs`, `Thrown`, `Emitted`; `Other` stays a qualifier because its test is on the value), keep the `provenance` kind as it is for what remains
(`Ordered`, `ShardKeyOrdered`, `Dedicated`, user claims such as `Authenticated`), and re-evaluate provenance
qualifiers once the tags are in. One naming point to settle then: `provenance` describes a handle's origin and
survival under mutation, which does not fit claims on compile-time kinds. Of std's declarations only the effect
claims (`Ordered`, `ShardKeyOrdered`, declared `provenance ... for Effect`) are in that position; the `Field`
qualifiers (`ShardKey`, `Short`, `Positional`, `Subcommand`) are already declared `comptime qualifier`.

### 9.7 Do tags need a declaration?

The alternative is the Roc and OCaml style: a label exists where it is used (`Ok(x)`), and each union's row lists
the labels it holds. The choice is a declaration, `tag Ok<T>`, owned by a module.

For a declaration:

- **Operator placement needs a home.** The placement rule says an operator on a union is declared in the file that
  defines every arm. An undeclared label belongs to no file, so `eq` over `Ok Int | Err Str` would have nowhere to
  live. Roc and OCaml avoid the question by deriving structural operators and allowing custom ones only on nominal
  types. Salvo's unions are opt-in for equality, so a home is needed.
- **A typo widens an open row.** `Okk(x)` would add a label silently, the known polymorphic-variant problem. A declared
  tag makes it a "no tag named `Okk`" error, which fits the repository invariant that every call, field read and
  subscript is justified by a declaration.
- **Collisions.** Two libraries that each use `NotFound` with different payloads would clash when their errors meet in
  one row. A declaration gives the label an identity: its module and its name.
- **Names.** Documentation, go-to-definition and the wire name each need something to attach to.

What a declaration does not need to do is control who may mint the tag. `Ok` is not an authority claim, so anyone may
write `Ok(x)`, and the same-file constructor rule that qualifiers use (`qual-ctor-same-file`) would not carry over. A
tag name shares the namespace of types and effects, as qualifiers do, which also settles the collision with today's
type-named function `Ok(x)`.

What the dynamic style buys is no ceremony for a one-off label, such as `return NotFound(path)` with no declaration.
Declaring the tag next to its use is one line, so the cost is small. A third shape, labels declared inside a type alias
as variants local to it, is a nominal enum under another name and is not recommended here.

### 9.8 When may an arm be untagged?

Under tags, an arm with no written label identifies itself by its type, and only some of those arms are well behaved.
The bare `T` of `T | Str` stops being an arm and becomes the rest of the row, which is how Q14 already treats it.

| Arm | Rule |
|---|---|
| A closed type: a struct, a built-in, an instantiated generic (`Circle`, `Str`, `List<Int>`) | Allowed. Its identity is its type, and its implicit label is the canonical type. |
| A tagged arm: `Ok T`, `Emitted T`, `Boxed Box<C>` | Allowed with any payload, type variables included. Identity is the label, so nothing is ambiguous. |
| A bare type variable `T` | Allowed at most once per union, and it means the remaining arms (a row variable, spelled `...r` here). |
| `T?` | `None` plus the remainder. This is the flat optional already. |
| A structured arm with a variable, untagged (`Box<C>`) | Refused. Write a tag. |
| Two bare variables (`T \| S`) | Refused, as today. |

What this does to the problems that motivated the question:

- **Q14.** `Ok T | Err S` against `Ok A | Ok B | Err Str` is not a row, because a label has one payload type. The argument
  must be `Ok (A | B) | Err Str`, and `T = A | B` is then unambiguous.
- **`T | Str` against `NonEmpty Str | Str | Int`.** Ambiguous today, since `Str` fits two arms. If closed arms are matched
  by identity first and by fit only when no identity matches, `Str` takes `Str` and `T` takes `NonEmpty Str | Int`.
  That is a small new rule and a language decision.
- **`T | Box<C>`.** The remaining ambiguity is an untagged structured arm matched against several `Box` arms. Requiring a
  tag removes it, and existing signatures of that shape would need one.

How much would break: a limited search of `lib/std` found no untagged arm with a type variable. Every `T` in a union arm
there sits under a tag (`Ok T`, `Emitted T`, `Errs`), or is `T?`. The tests and the documentation examples were not
searched, and they do use `T | Str`.

## 10. Summary

The nominal model would remove the placement rule, the order and invariance problems, the collapse rules and the
generic-spread rules. It would cost the free ad hoc `A | B` and the flattened semantics that `over`, `is Kms` and
`Json?` use, so adopting it would mean redoing dispatch, not changing a layout. The planned canonical layout (option
1) keeps the current design; the rewrap between a sub-union and its wider union remains, a result of the flat
layout. Nesting would remove it, only by dropping the flattened semantics.

Sections 6 to 8 take the follow-up questions: a representation that is not a positional enum (feasible, cleanly on
Kotlin and only partly on Rust, with §6.1 and §6.2 on traits and concrete types for Rust), an enum-first language with
operators (recovers conversions, not join inference), and both kinds together (a limited anonymous union plus named
unions built as a transparent wrapper). Section 9 reframes the choice as tagged unions with row polymorphism against
untagged unions with subtyping. Labels as arm identity would remove most of the "which arm" rules and could replace
the role-tag provenance qualifiers, though not the claim-like ones; the smallest step that tests it is declared
labels for that role family alone. Implicit widening of multi-arm unions is dropped in favour of the explicit re-typing
`e :: _` (§6.6).

Open measurement, not done: the cost of a rewrap on Rust against Kotlin, from the existing run-data programs, once
the `over` build has landed.
