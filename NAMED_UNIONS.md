# Named unions and free unions

A design document for making Salvo's unions nominal. It replaces the remaining packages of
UNION_TAGS.md (6b-4 to 11) and most of UNION_REPR.md. It is an option-space document: the user's
decisions are in §2, quoted or stated; everything else is the agent's elaboration, and each
proposal still waiting on the user is marked **(Qn)** and listed in §11. **Question numbers are
stable**: a settled question keeps its number and is marked settled, and new questions are added at
the end.

## 0. Status and how to resume

- **Started** 2026-12, after UNION_TAGS.md package 6b-3. UNION_TAGS.md packages 6b-4 to 11 are not
  dispatched; what Phase 1 built and what of it survives is in §10.
- **Revision 5** folds in the user's fourth batch (§2): most questions are settled. It rewrites
  literal unions as subsets of their base type (§4.7), states that a free union is never a stored
  value (§6.1), and gives the Kotlin `Option` proposal the user asked for (§9.1).
- **Revision 7** folds in review round 4 (`notes/NU-review-r4.md`, §13). One new question, Q25
  (`Other`), came out of it; the rest were text.
- **Q25 settled** (sixth batch, §2). The survey (`notes/NU-survey.md`, summary in §12) raised four
  new questions about std's own unions, Q26 to Q29 (§11).
- **Q26 to Q29 settled** (seventh batch, §2). Every question is settled.
- **Next action:** the build plan, `NAMED_UNIONS_BUILD.md` (AGENTS.md "Large changes").
- **Then:** a survey of every union in std, `modules/`, tests, examples and docs (§12), and a build
  plan (AGENTS.md "Large changes: plan, review, then build").

## 1. The idea in one paragraph

Every union value belongs to one **named union**, its *ceiling*, declared with `type`. Arms are
told apart by tags, written in the declaration (`Ok T | Err E`) or implied by an arm's type
(`Number`'s `Int` arm is *auto-tagged*). A written set of arms, `Int | Long`, is a **subset** of its
ceiling: statically it holds only those arms, at run time it is a `Number`. Narrowing, `when` and
joins work on subsets of one ceiling and change only what the compiler knows, never the
representation. Because every value has a ceiling, each backend gets one enum or sealed class per
named union, and a generic binds one type. The one structural exception is a **free union**, the
argument of a named union's row parameter (`type Result<T, ...E> = Ok T | ?Err ...E`), whose
members are named types and which is deliberately limited (§6). Errors can be returned as a
`Result` or thrown with the `Throw` effect, and `try` turns one into the other (§7).

```salvo
type Number = Int | Long | Double | Float

fn f(x: Int | Long) { … }              // Number's subset, when Number is the only union with both arms
fn g(x: Number.Int | Long) { … }       // the ceiling named on one arm, when another union also has both

fn h(x: Number) {
    assert!(x is Int | Long)
    // x: Int | Long, a subset of Number
    when x {
        is Int { … }
        is Long { … }
        // no else: the subset has no other arm (the backends add an unreachable branch)
    }
}

let n = if c { 1 } else { 1L }         // Int | Long of Number: one ceiling holds both
```

## 2. The user's decisions

The direction, as the user put it:

> "make unions fundamentally nominal, so that we can in most cases know the runtime
> representation, but then allow for structural specialization to make it easier to exclude
> certain arms from consideration when we can statically prove it."

> "Tags now exist within the context of union definitions: `type Result<T, E> = Ok T | Err E`.
> We still allow concrete types to be "auto-tagged" within these unions."

> "When branches can be unified into the same base nominal union, then we can do that
> automatically … Otherwise the union type must be specified."

> "Because every union has a nominal "ceiling", we can use a normal enum/sealed class in the
> backends. Also, generics can now always refer to a singular type (this ceiling). The one
> exception would be when a type is specified with a row variable."

> "I don't want to use the open unions of Koka, because I want static safety."

**First batch (2026-12):**

1. "A union is in scope when it can be referenced. So yes, an import would potentially make code
   ambiguous somewhere in the module, requiring the user to annotate them."
2. A set of arms that no named union holds is an **error**.
3. "The `T?` now moves to a built-in option union with language level syntactic sugar … in the
   union definition, you can prefix a tag/type with `?` to say that it is removed [by the `?`
   operators]. So `type Option<T> = T | ?None` is the paradigm case. We would do the same for the
   Result type as well."
4. An arm whose type is a type variable must be explicitly tagged.
5. A narrowed one-arm subset (`Ok Int` of `Result`) passes where its payload is wanted.
6. A value lifts into the one arm that fits it; when several fit, the tag is written.

On free unions, the agent's first proposals were accepted: members are named types, a member union
stays one member, identity is the set, no functions or operators are declared on one, every call
on one is `over`, `when` over one is exhaustive, and widening rebuilds the value.

> "If the user wants to include `Int` in one they can always just define a union around that in
> order to include it. For terminology, let's call these `free unions` vs `named unions`."

> "we should allow the user to match on the tags of the underlying named unions when they are
> unambiguous. So, for instance, if we have `ParseError | HttpError`, with `ParseError =
> UnexpectedEnd | InvalidValue Str`, then we should be say `x is UnexpectedEnd` for `x :
> ParseError | HttpError` if there is no such arm in `HttpError`."

**Second batch (2026-12), against revision 2's numbering:**

- **Q1 settled:** `type Option<T> = Some T | ?None`. "Tags should define "global" names, so that
  they can be referred to without the union name when they're not ambiguous. Your suggestion of
  `Result.Ok` is a good one … the prefixed name `Result.` is probably the better option, since we
  already use `in` for projections. We can do the same for cases like Number: `fn f(x:
  Number.Int | Long)`. … we only fully-qualify one of the arms, because all arms are assumed to be
  from the same union. We could equally write `fn f(x: Int | Number.Long)`." This also settles
  Q2 (tag scope) and Q13 (the `in` spelling is dropped).
- **Q4 settled:** lifting picks the most specific arm. "It helps us avoid having to deal with
  collisions of tags/arms between inner union types."
- **Q5 settled:** a named union is one arm of another, its tags reachable. "Both narrowing and
  widening within subsets of a ceiling only change what the compiler knows, not how the data is
  represented. Agreed on the point of `::`, which we should keep and also allow it to remap
  unambiguous cases between differently named unions."
- **Q6 settled:** a subset widens implicitly by value and through read-only positions, and is
  invariant under `Mut`.
- **Q10 settled:** free unions only as a row argument. "This is part of their limitations. The
  "default" way of interacting with unions will be named unions."
- **Q11 settled:** the `...T` span spread is retired, and code that used it rewraps where a value
  moves between two ceilings.
- **On errors:** "error handling is typically done via effects in Koka, which was the inspiration of
  the effect system in Salvo. I think we should make the `try` scope work well with the `Result`
  named union, so that users can use either returns or try/throw to deal with response types."
  (§7.)

**Third batch (2026-12):**

- **Q21 settled:** thrown types that form no free union are an error asking for a named union. "If
  it bites later we'll change the rule, but for now let's see how it goes with the more
  restrictive one."
- **Q3 settled:** a lone type never names a ceiling; a set of tagged arms finds its ceiling.
- **Q7 settled:** `T?` nests. "Perhaps we should have a `fn flat<T>(t: T??) -> T?` for these cases
  to make it easier to work with." (§4.6.)
- **Q12 asked back:** "We have accomodation for this today, where the claim acts as an effective
  tag. Do you think we should drop that and require tags?" (§8.)

**Fourth batch (2026-12):**

- **Q12 settled:** arms that differ only by a claim need written tags.
- **Q8 settled, option (b):** "From the compiler's perspective, the generic is the narrowed subset.
  The generic function can't change the value of the value without functions provided by the
  caller." (§5.)
- **Q9 settled:** "allowing it to be one value makes the most sense: `...E` basically means zero or
  more as it does today." (§6.1.)
- **Q22, Q14, Q17, Q18 settled** as recommended: `try` gives a `Result`; `?Err E`; `?: return _`;
  `...E | Timeout` adds to a row.
- **Q15 settled, and reframed:** "A union of `"a" | "b" | Other Str` is essentially the same as a
  narrowed union, where the ceiling is the Str type and the subsets are the literals. Other now
  makes sense as a tag within a union with literals. Literal values are "self-tagged" like concrete
  types. I'm not sure how to refer to a fully-qualified literal though, so that will need some
  ideas. The `in` spelling works here, but if there are other options I'm open." (§4.7, Q23.)
- **Q16 settled:** "We do not allow calling functions on free unions, and we don't allow storing
  them in values. If a user wants to call these functions on a free union, they must use `over`."
  (§6.1, §6.2.)
- **Q19:** "I'm happy to see a proposal here." (§9.1.)
- **Q20 settled:** "keep the uniform rule that unions have their own tag types. We can do these
  with inner sealed classes in Kotlin to avoid polluting namespaces." (§9.)

**Fifth batch (2026-12):** Q24 ("I think this is fine"), Q23 (a) and (b) ("Yes to both": a named
literal union is a name for a subset of its base type; a literal is qualified `Method."GET"`), and
Q19 ("This sounds good to me": the encoding of §9.1) are settled as recommended.

**Sixth batch (2026-12):** Q25 (a), "(a) is good": `Other` is a tag of a literal union; a written
literal must be listed, a non-literal `Str` is classified by value when it lifts, and `other(…)`
and the std `Other` qualifier retire.

**Seventh batch (2026-12), from the survey:**

- **Q26 (a):** the accumulating outcome is `Result<T, NonEmpty List<E>>`; the `Errs` tag retires.
- **Q27 (a):** `next` returns `T?`; `Emitted` and `Finished` retire; `for` and `iter fn` read an
  `Option`.
- **Q28 (a):** std declares `type Read<T, ...E> = Ok T | ?End | ?Err ...E` for stream reads.
- **Q29 (a):** arms that differ by a projection or a dependent claim need written tags, with the
  union generic over a root (`type Text(?l) = View (Str in ?l) | Owned Str`). "I'm not super sure
  about this, but I'm happy to start with (a) and see how it goes in practice."

**Eighth batch (2026-12), from the build plan's open items** (`NAMED_UNIONS_BUILD.md` §13, U1 to
U17):

- **U1:** a row variable used in a set union in a signature (`...E | Timeout`) must stand for named
  types; a call with a non-member is an error naming the signature. No bound spelling.
- **U2:** `iter fn` declares the element type (`iter fn countdown(from: Int) -> Int`); the compiler
  builds `next`'s `Int?`.
- **U3:** `Read` lives in `std.stream`; `Received` is removed; `End` is a unit tag.
- **U4:** a nested `Option` goes on the wire by tag name; a non-nested `None` is `null` and `Some v`
  the bare value.
- **U5:** formatter, LSP and grammar follow today's union printing; hover shows `Number.Int | Long`.
- **U6:** a written `Ok Int | Err Str` names `Result<Int, Str>`, its arguments inferred (Q3).
- **U7:** the lowercase constructors (`ok(`, `err(`, `emitted(`, `other(`, …) are removed.
- **U8:** Phase 1's multi-arm collapse into a non-union slot is removed; only the one-arm unwrap
  remains.
- **U9:** std keeps `both` and `map2` and drops `errs`.
- **U10:** `Option` and `flat` are in the `std.core` prelude; a type name wins over a tag unless the
  expected type is the union; any remaining ambiguity is written out with `@mod` (a name) or a
  fully qualified tag.
- **U11:** host-facing names: `Result<T, E>` / `Result::Ok(v)` on Rust, nested classes such as
  `salvo.std.Result.Ok(v)` on Kotlin.
- **U12:** `?:` on a union with no `?`-marked arm is an error.
- **U13:** a redundant `::` within one ceiling is a legal no-op.
- **U14:** an actor's message union is a generated named union whose tags are the send-member
  names, encoded by name on the wire.
- **U15:** std's `Kind` keeps `Opaque` as one arm, and the comptime `Arm` struct gains a `tag` field.
- **U16 (a):** during the build an internal path may keep an old spelling compiling between
  packages, removed by a named later package and listed in the plan's transitional list.
- **U17:** a user declaration named like a prelude name (`Result`, `Option`, `Some`, `Ok`, …) shadows
  it in its module.

**Ninth batch (2026-12):** R2, "Yes": a row parameter is the last parameter of a declaration, and a
declaration has at most one. (R3, single-arm unions, and R4, `A Int | B Int`, are implied by the
design; `?` on an arm whose payload is a type variable, as in `?Err E`, is allowed.)

**Tenth batch (2026-12):** R5, "Agreed": an auto-tagged arm takes the name of its outermost named
type constructor as its tag (`List<Int>` is `List`, `Box<Int>` is `Box`); an arm with no named
constructor (a tuple, a function type, a projection) must be tagged; two arms whose constructors
collide (`List<Int> | List<Str>`) must be tagged.

**Eleventh batch (2026-12):** R6 (a): a one-arm subset of a generic ceiling is written with the
qualified tag, `Result.Ok Int`; the ceiling's other arguments (`E`) are inferred from the value it
annotates, as Rust's `Result<i32, _>`; when nothing gives them, it is an error asking for the full
type.

The readings of the second batch stand: "Q6" was subset variance and "Q11" retiring the `...T`
spread (Q7 and Q17 were since settled directly).

*How the second batch was read.* The user's numbers were matched to revision 2's questions. Two of
them could also be read against revision 1's numbering: "Q6. Happy with this." (revision 2: subset
variance; revision 1: whether `T?` nests) and "Q11. Agreed. Does this need rewrapping as well?"
(revision 2: retiring the `...T` spread; revision 1: propagation with `?: return _`). The agent read
both as revision 2; Q7 and Q17 were later settled directly.

## 3. Prior art

**Roc** is the closest design. Its `Try` is a *nominal* tag union, `Try(ok, err) := [Ok(ok),
Err(err)]`, and its error types are *structural* tag unions that accumulate through `?`: a
function calling two fallible functions gets the error type `[BadNumStr, Overflow]` with no
declared wrapper ([Roc: error handling](https://www.roc-lang.org/docs/main/langref/errors/)).
Roc's structural unions are extensible through a row variable, `[Red, Green, Blue, ..others]`;
unqualified tags become a nominal union's tags where one is expected, and a tag can be qualified
with its nominal type (`Color.Red`), which is the spelling Salvo adopts (Q1). Nominal unions may be
recursive and structural ones may not. Structural unions sent across the host boundary must be
closed, and their tags are numbered alphabetically there; nominal ones can always cross
([Roc: tag unions](https://roc-lang.org/docs/main/langref/tag-unions/)). To rewrite an error on the
way out, `? InvalidSecond` wraps it (`Err(InvalidSecond(BadNumStr))`) and `? |_| InvalidFirst`
replaces it (`Err(InvalidFirst)`) (errors page).

What Salvo takes: a nominal result type with structural errors (§6), canonical order for the
structural part (§6.3), qualified tags, closed unions at every signature. What it does not: Roc's
structural unions are open by inference (an `if` returning `One` or `Two` is inferred open), which
is what the user rules out.

**Koka** has nominal algebraic types and, separately, **open types** that other modules extend:
`std/core/exn` declares `pub open type exception-info` with constructors such as `ExnError` and
`ExnPattern(location, definition)`
([koka/lib/std/core/exn.kk](https://github.com/koka-lang/koka/blob/master/lib/std/core/exn.kk)).
Since any module may add a constructor, a match over one cannot list them all (the agent's reading;
not on that page). That is the "open unions of Koka" the user does not want. The same file is the
model for §7: Koka's errors are the `exn` effect, `error/try` turns an action that may throw into a
`result<a, exception>` value (`error<a>`), and `untry` turns that value back into a throw.

**Polaris** takes the opposite layering
([Nominal for storing, structural for manipulating](https://welltypedwitch.bearblog.dev/nominal-for-storing-structural-for-manipulating/),
a 2024 blog post by its author, not language documentation): every variant is a structural,
row-polymorphic variant, and a nominal type (`data Tree(a) = < Empty, Branch({…}) >`) is a newtype
wrapper around one. Outside, a `Tree` behaves nominally (its constructor can be hidden, errors name
`Tree`, an identical type declared elsewhere is a different type). Unwrapped (`tree!`), it is the
structural variant, and a `match` refines the scrutinee's type branch by branch: after an `Empty`
arm, the rest has type `< Branch(…) >`, an ordinary type that can cross a function boundary.

- *Narrowed types as real types.* Polaris's `rest` and Salvo's subset share the goal: the narrowing
  is part of the type and survives a call. They differ in what the narrowed value *is*: in Polaris
  a different structural type, in Salvo a static fact over an unchanged ceiling value. That is why
  Salvo needs a variance rule (§4.4) that Polaris, whose narrowed values are immutable, does not.
- *Conversion between same-shape types.* Polaris converts `TheirTree` to `Tree` by swapping the
  wrapper, without a conversion function (the post does not say what it costs at run time). In
  Salvo two named unions with the same arms are different representations, so a conversion between
  them rebuilds the value (`::`, §4.4): the representation belongs to the name.

The same post describes **Gleam**'s "variant inference": after a `case` arm, the compiler knows
which variant a value is, for record updates and field access, but as the post describes it that
knowledge is not part of the value's type and does not cross a call.

**Rust** is nominal throughout: an `enum` per union, `Result<T, E>` with one `E`, and error
accumulation by declaring a wrapper enum and converting with `From` at `?`. That conversion is the
rebuild Salvo's free unions need at a widening (§6.4); Rust makes the user write the wrapper, Salvo
generates it per member set.

**Kotlin** is nominal too: a `sealed interface` with a class per arm. A class may implement several
sealed interfaces, so a struct can be an arm of two sealed hierarchies without wrapping (§9).

**TypeScript** has structural unions and erases all types; **Scala 3** has structural union types
erased to their least upper bound class. They are closest to what Salvo has today.

## 4. Named unions

### 4.1 Declaring one

```salvo
type Result<T, ...E> = Ok T | ?Err ...E      // §6: E is one type or a free union
type Option<T> = Some T | ?None              // built in; `T?` is Option<T>
type Number = Int | Long | Double | Float    // auto-tagged arms
type Direction = "north" | "south" | "east" | "west"
type Shape = Circle | Square { fn area(s: Shape) -> Int { … } }
type Expr = Num Int | Add (Expr, Expr)       // recursive (§4.8)
```

- A **tag** is declared only inside a union declaration. `Ok T` declares the tag `Ok` with payload
  `T`; a tag with no payload (`Timeout`) is a unit arm.
- An **auto-tagged arm** is a type with no written tag: its tag is its type's name (`Number`'s
  `Int` arm, written `Number.Int`). An arm whose type is a type variable must be tagged (decision
  4); `Option`'s `Some` is that rule applied, not an exception.
- **Arms are disjoint**: no two arms share a tag, and no two auto-tagged arms have the same type
  after erasing claims. So `NonEmpty Str | Str` needs tags, since both are a `Str` at run time
  (Q12).
- A literal arm (`"north"`) is auto-tagged by its value; §4.7 covers literal unions and `Other`.
- Any number of arms may be marked `?`, including none (§4.6).

### 4.2 Tags are names; qualifying one arm names the ceiling

A tag is a name in scope wherever its union is (Q1, settled): written bare when only one union in
scope has it, qualified with the union's name otherwise.

- **Values and patterns:** `Ok 3`, `Result.Ok 3`; `is Ok`, `is Result.Ok`.
- **Written sets:** `Int | Long` is the subset of the unique named union in scope with both arms
  (decision 1); none is an error (decision 2), several is an ambiguity error asking to qualify an
  arm. Qualifying **one** arm names the ceiling of the whole set: `Number.Int | Long` and
  `Int | Number.Long` are the same type. Qualifying two arms with different unions is an error.
- The ceiling's own name is all its arms: `Number`.
- A set resolves in the scope of **the module that wrote it**. A std template stamped at a user's
  site keeps std's scope, so a user's import never makes std ambiguous (std is a fixed point).
- `is` takes a set (`x is Int | Long`), a new form; it narrows to that subset.
- A bare `Ok 3` with nothing expected has no `E`: `let r = Ok 3` is an error asking for a type, and
  `let r: Result<Int, Str> = Ok 3` is fine.
- **Namespaces.** `Result.Ok` reads like a namespaced name, and a `namespace` may share its name
  with a type ([name-dot]); `modules/aws` does exactly that, `namespace AttributeValue { struct S
  … }` beside `type AttributeValue = AttributeValue.S | …`. An auto-tagged arm whose type has a
  dotted name takes the **last segment** as its tag, so the arm `AttributeValue.S` has the tag
  `S`, and `AttributeValue.S` spelled as a qualified tag and as the namespaced struct denote the
  same arm. A qualified spelling that denotes two different things (`namespace Number { struct
  Int }` beside `type Number = Int | Long`) is an error at the declaration.
- **The leading dot.** Today `.S` resolves a type-like name against the expected type; `.Ok 3`
  extends it to tags, a new form.
- **Lookup (Q3, settled):** a lone type never names a ceiling (`Int` is an `Int`; `Number.Int` is a
  one-arm subset, written or reached by narrowing), and a set of tagged arms (`Ok Int | Err Str`)
  finds its ceiling the same way a set of types does.

### 4.3 Narrowing, `when` and exhaustiveness

- `x is Int` on a `Number` narrows `x` to `Number.Int`; the else branch has the rest. No conversion
  happens.
- A `when` over a subset lists only the subset's arms; the backends add an unreachable branch for
  the excluded ones. A static fact the backends rely on must hold at run time, so every place a
  value enters from outside the checker (a decoded message, a host function's result) checks the
  subset and fails as a decode or host error otherwise (§9).
- `x is Ok` narrows to `Result.Ok T`, which passes where a `T` is wanted (decision 5): an unwrap.
  By value it is a field read. Through `Mut` it writes the payload in place, which both backends can
  do (a `&mut` into the variant on Rust, the wrapper's field on Kotlin):
  ```salvo
  fn fill(r: Mut Result<List<Int>, Str>) {
      if r is Ok { add(r, 3) }      // writes into the Ok payload
  }
  ```
  Inside a container (`List<Result.Ok Int>` where a `List<Int>` is wanted) it would convert every
  element, and is refused, as Phase 1 refuses container conversions.
- **A named union as an arm of another** (Q5, settled): `ParseError` is one arm of `Code`, and its
  tags are reachable through it when no other arm has them. This reverses the 2026-10-12 decision
  "a union never nests observably": a `ParseError` passed into a `Code` is wrapped, not spread.
  ```salvo
  type ParseError = UnexpectedEnd | InvalidValue Str
  type Code = ParseError | Timeout

  fn f(c: Code) {
      if c is ParseError { … }                  // the ParseError arm
      if c is UnexpectedEnd { … }               // reaches into the ParseError arm
  }
  ```
- **`Option` reaches through `Some`.** `Option` is the one union whose tag is mostly not written,
  so reach-through is stated for it directly: on `x: Number?`, `x is Int` tests `Some` and then
  `Int`, narrowing `x` to `Option.Some (Number.Int)`, which passes where an `Int` is wanted
  (decision 5, twice). `x is None` tests the outer arm. With `x: Int??`, `x is Int` reaches through
  both levels and `x is None` is the outer `None`; the inner one is `x is Some None`.

### 4.4 Lifting, widening and conversion

**Lifting** a non-union value into a union is implicit, into the most specific arm that accepts it
(Q4, settled); several equally specific arms are an error asking for the tag. `let n: Number = 3`
is `Number.Int`, and `Result<Int, Int>` needs `Ok` or `Err`. Lifting composes through nested
unions: `let n: Number? = 1` is `Some (Int 1)`, each step the most specific arm.

**Widening within a ceiling** (a subset to a wider subset or to the ceiling) changes no run-time
value. It is implicit by value and through read-only positions, and the subset is **invariant**
wherever the value may be written through (Q6, settled):

```salvo
fn grow(xs: Mut List<Number>) { add(xs, 2.5) }           // adds a Double
fn f(xs: Mut List<Int | Long>) { grow(xs) }              // refused: invariant under Mut
fn g(xs: List<Int | Long>) { sum(xs) }                   // sum(xs: List<Number>): fine
```

Variance is decided per type parameter, from how the type uses it, and never by a container's
name: a subset is covariant where it is only read, invariant wherever a `Mut` claim lies on the
path from the value to it (`List<Mut Holder<Int | Long>>`, a `Mut` field of a generic struct, an
`Addr` that can be sent to), and contravariant in a function type's parameters (a `(Number) -> Str`
passes where an `(Int | Long) -> Str` is wanted, not the other way).

**Across ceilings**, a conversion rebuilds the value, written `::` (Q5, settled: `::` "remaps
unambiguous cases between differently named unions"). Each arm of the source maps to the arm of the
target with the same tag, or, for an auto-tagged arm, the target arm its value lifts into; a source
arm with no target, or with two, is an error naming it. Only the arms the source's type allows
count, so a subset source maps only its own arms. An arm whose payload is itself a named union maps
as one arm (its payload is not spread), and two arms with the same tag but different payload types
convert their payloads with the same rule, recursively, or are an error. `::` is implicit where Phase 1 made it so
(returns, annotated `let`, fields) and at a propagated throw (§7), and written at a call argument. A rebuild is by value only: it consumes an owned source, is
refused from a borrowed source whose payloads are not copied for free (a copy happens only when
asked), and is refused behind `Mut`, a borrow or a container, on both backends alike.

### 4.5 Joins

A join (`if`, `when`, `?:` and loop exits) of values with one ceiling is that ceiling's subset (`1`
and `1L` join to `Int | Long` of `Number`). `None` joins as an arm of `Option`: with the rest of type
`X`, the join is `X?`, and if `X` is already an `Option` the `None` is its own `None` (`if c { a }
else { None }` with `a: Int?` is `Int?`, not `Int??`); `1`, `1L` and `None` join to `(Int | Long)?`.
Values with no common ceiling are an error asking for a type; several candidates are the same
ambiguity error as a written set. A join of optionals joins their payloads: `Double?` and `Int?` join
to `(Double | Int)?` of `Number`, as `Double`, `Int` and `None` would.

### 4.6 `Option` and the `?` arms

`T?` is the built-in `Option<T> = Some T | ?None` (Q1, settled). `Some` is written only where
lifting cannot decide: `let x: Int? = 3` is `Some 3`; with `Int??`, `None` is the outer arm and
`Some None` the inner one. The `?` prefix marks the arms the `?` operators (`?:`, `?.`, `?>`)
remove, replacing today's rule that they remove the *last* arm. A union may mark several; `_` on the
right of `?:` is then the subset of the marked arms.

- **`T?` nests (Q7, settled):** `Int??` is `Option<Option<Int>>`, with the values `None`, `Some
  None` and `Some (Some 3)`. Generic code over `T?` is correct for every `T`, which removes today's
  nested-optional defect (ROADMAP). std gains `fn flat<T>(t: T??) -> T?` (the user's suggestion;
  Rust's `Option::flatten`), which maps both `None` and `Some None` to `None`.
- `Number?` is `Option<Number>`: under decision 2 there is no implicit `Number | None` ceiling.
  Today's `Ok Int | Err Str | None` becomes `Result<Int, Str>?`.
- **The `?` on a tagged arm** is written before the tag, `?Err E`, as `?None` is (Q14, settled).

### 4.7 Literal unions and `Other`

Today a union of literals is one `Str` (or `Int`, …) at run time, and `Other Str` is erased; the
wire carries the plain string. The user's reading (Q15, settled): **a union of literals is a
subset of its base type**, whose ceiling is the base (`Str`), and each literal is *self-tagged* by
its value, as a concrete type is auto-tagged by its name. So:

- The run-time value is the base value, on both backends and on the wire: `Direction` is a
  `String`. A test compares the value. There is no enum and no wrapper.
- A written literal set needs no lookup: its ceiling is always its base type, so `"GET" | "POST"`
  and `"GET" | "PUT"` never make each other ambiguous. Widening `"north" | "south"` to `Str` is free,
  and `s is "north" | "south"` on a `Str` narrows to that subset, as today.
- **A named literal union is a name for a subset (Q23, settled):** `type Direction = "north" |
  "south" | "east" | "west"` names a subset of `Str`. A `"north"` passed where a `Direction` is
  wanted fits by value, and a `Str` narrowed to the four literals is a `Direction`. A literal is
  qualified as `Method."GET"`, the same rule as `Result.Ok` and `Number.Int`; `Code.Other`
  qualifies `Other`.
- **`Other` (Q25, settled: (a)).** `type Code = "A" | "B" | Other Str` is `Str` divided into `"A"`, `"B"` and the
  rest. Today `Other` is a provenance claim: `c("C")` and `c(s)` with `s: Str` are both refused for
  a `Code` parameter, a value gets into `Code` only through `other(…)` (or a decoder, as
  `modules/aws` does), and `is Other` is decided by the value. If `Other` is a tag in a subset of
  `Str`, a plain `Str` is a `Code`, and the question is what happens to the typo protection:
  - (a) **classify at the lift.** A written *literal* must be listed (`c("C")` stays an error, so a
    typo is still caught where it is written; `Other "C"` says it is deliberate). A *non-literal*
    `Str` lifts into `Code` with no ceremony, classified by value (one comparison per listed
    literal): `c(s)` is accepted. `is Other` is decided by value, as today. `other(…)` and the std
    qualifier retire; `Other "C"` is the tag application. **Recommended**: it is what "the ceiling
    is `Str`" means, keeps typo protection where typos happen (in written literals), and removes the
    `other(s)` boilerplate from code like `fn region(s: Str) -> Region`.
  - (b) **keep `Other` a claim.** A `Str` needs `other(s)` (or a decoder) to become a `Code`, as
    today. Then `Code` is not a plain subset of `Str`, and `Other` is the one claim that acts as an
    arm, the exception Q12 removed elsewhere.
- **Overloads and the qualified literal.** `"GET"` has the type of the one-literal subset, which
  fits both `describe(m: Method)` and `describe(v: Verb)` when both list `"GET"`: the call is
  ambiguous, as today. `Method."GET"` has the type `Method` (the literal, widened statically to the
  named subset), so it fits `Method` and not `Verb`, and picks `describe(Method)`. "Qualified
  literal" in Unions.md today means a claim on a literal (`Short "port"`); that section is renamed.
- **Functions in a literal union's body** are ordinary functions whose parameter type is the subset
  (`fn arrow(d: Direction)`), found by overload resolution like any other. A body may not declare
  `eq`, `hash` or `cmp`: a `Direction` widens to `Str` freely (into a `Set<Str>`, say), so it
  compares and hashes as a `Str`.
- **Inside another union.** A literal union is a subset, not a named union, so inside another union
  its literals flatten (`type Code = Kms | "X" | Other Str` with `Kms = "KmsDisabled" | "KmsThrottled"`
  is the four-way subset; `code is Kms` is a set test). Q5's "one arm" applies to named unions only.
- **Mixed bases.** A named union may hold literals of several base types with other arms
  (`type Key = "name" | "id" | 3 | Person`): its arms are one per base type, each a subset (`Str`
  holding `"name" | "id"`, `Int` holding `3`) beside `Person`. So `Key` is a named union with three
  arms, and its literal arms are represented as their base.
- A literal union cannot be a free-union member: Kotlin cannot tell it from a `Str`.

### 4.8 Recursion

A named union may refer to itself, directly or through a type argument (`type Expr = Num Int | Add
(Expr, Expr) | Wrap Expr?`). The checker finds the recursive positions; the Rust backend boxes them
(`Box<Expr>`, and `Option<Box<Expr>>` for `Expr?`), which today is an undiagnosed E0072 (ROADMAP
"Recursive types"); Kotlin needs nothing. A free union cannot be recursive, as in Roc.

### 4.9 Functions, operators, eq and hash

- A named union's body declares its functions, and an operator on a union is declared on the whole
  named union, as today. Two named unions with the same arms are different types, so "two named
  unions of the same arms are one type" and the advice to wrap a union in a struct for an identity
  are removed.
- A function may take a subset (`fn area(s: Shape.Circle)`): it is an ordinary parameter type.
- `eq`, `hash`, `cmp` and `to_str` from the `std.core.auto` templates are stamped once per named
  union; a subset uses its ceiling's, so a subset value and the same value as its ceiling compare
  and hash alike.

## 5. Generics

A generic `T` binds one type. For a union argument that is its ceiling (with its arguments).

- **A generic binds the subset (Q8, settled):** `identity(n)` with `n: Int | Long` of `Number`
  binds `T = Int | Long` and returns `Int | Long`. The generic body cannot make a value of `T` that
  is outside the subset, since `T` is opaque and the only values of `T` it has came from the caller
  (as arguments, or from functions the caller passed). So the subset is sound through any generic,
  and generic code is checked once and emitted once per ceiling: a subset and its ceiling are one
  representation. Variance still applies at the call: `add(xs, 2.5)` with `xs: Mut List<Int | Long>`
  binds `T = Int | Long` from the invariant `xs`, and the `Double` does not fit it.
- **When the uses of `T` disagree**, `T` is the smallest subset of the ceiling that every value
  flowing *into* `T` fits (arguments, results of functions the caller passed), and it must fit every
  position `T` flows *out* to; where `T` is invariant, the two must be the same subset, else the
  call is an error. So `fn apply<T>(x: T, f: (T) -> T) -> T` called with `x: Int | Long` and `f:
  (Number) -> Number` binds `T = Number`: `f`'s result flows into `T`, and `f`'s parameter accepts
  any `Number`.
- Inside a generic, `T` is opaque: `when` cannot test `T`'s arms, since a type-variable arm is
  always tagged (decision 4) and nothing about `T` is known. `lib/std` has no `is T` today, and the
  one feature that needed specialised generics, the `...T` span (`[generic-union-span]`), is
  retired (Q11). So type-variable generics need no specialisation, and Kotlin keeps erasing them.
  Row variables are different: §6.6.
- Overload ranking: a subset is more specific than its ceiling, and `Int` than `Int | Long`.

## 6. Free unions

### 6.1 Declaring and writing one

A named union may take one row parameter, written `...E`:

```salvo
type Result<T, ...E> = Ok T | ?Err ...E

fn parse_int(s: Str) -> Result<Int, Str> { … }                    // E is one type
fn parse(s: Str) -> Result<Int, ParseError> { … }
fn fetch(u: Url) -> Result<Str, HttpError | Timeout> { … }        // E is a free union
fn something() -> Result<Int, ParseError | HttpError | Timeout> {
    return Err ParseError.UnexpectedEnd
}
```

- **A row argument is zero or more types (Q9, settled):**
  - **zero**: `Result<Int>` has no `Err` arm at all, so a `when` over it needs only `Ok` (Roc's
    `Try(U64, [])` is the same idea);
  - **one type of any kind** (`Str`, `Int`, a named union): today's `Ok Int | Err Str` is
    `Result<Int, Str>`;
  - **two or more members**, a free union.
  Widening `Result<Int, Str>` into `Result<Int, Str | Timeout>` is refused, since `Str` is not a
  member type; widening from zero types needs no `Err` rebuild (on Rust the `Ok` payload is still moved into the
  other enum). `?:` on a `Result<Int>` removes nothing and is warned as dead; `...E | Timeout` with
  an empty `E` is `Timeout`; `Throw<>` is an error (a function that throws nothing declares no
  `Throw`).
- **In a row argument, an unqualified set of two or more named types is a free union**, even if a
  named union in scope has those arms; a qualified set (`Code.ParseError | Timeout`) is a subset of
  that named union, one type.
- **Members** are named types the backends can tell apart at run time: a non-generic struct, a
  named union, or an instance of a generic struct or union that no other member instantiates
  (`Box<Int> | Box<Str>` is refused: Kotlin's erasure cannot tell them apart). `Option<X>` cannot
  be a member, since on Kotlin it has no class of its own (§9). An alias (`type Id = Int`) is not a
  new type, so it cannot be a member; to put an `Int` in a free union, wrap it in a struct or a
  one-arm named union (`type Code = Code Int`).
- **Members are disjoint as types**: no member is itself an arm of another member (`Circle |
  Shape` is refused when `Shape` has a `Circle` arm). Members may share a *tag*: `ParseError` and
  `HttpError` may both have a `Timeout` tag (§6.5).
- A member union stays one member; free unions are closed at every signature and are not recursive.
- **A one-member free union is the member itself**: `Result<Int, ParseError>` is not a different
  type from a free union holding only `ParseError`.
- **Lifting into a free union** picks the member the value *is* (its own type); a value of a
  member's arm type lifts through that member when exactly one member has the arm, and is an
  ambiguity error asking for the member otherwise (`Circle` into `Shape | Drawable` when both have
  a `Circle` arm).
- **A free union is never a value a program can name** (Q16, settled). `r is Err` on a `Result<Int, ParseError
  | HttpError>` narrows `r` to `Result.Err` and keeps it a `Result`: decision 5's unwrap does not
  apply to a free-union payload. Its members are reached through `r` itself (`r is ParseError`,
  `r is UnexpectedEnd`, §6.5), which narrow it further to a one-member payload that unwraps as
  usual. A function is called on it only with `over`, after narrowing to `Err`: in `if r is Err {
  log(r) over * }`, `over *` on a one-arm subset whose payload is a free union splits through the arm
  to the members, calling `log(ParseError)` or `log(HttpError)` with the unwrapped member. The user's `x : ParseError | HttpError` (§2) is
  such an `r`.
- A free-union *payload* may still be **passed straight on** where the receiving type has a row for
  it, without being named: `return _`, `throw(_)` and `Err _` in a `?:` (the `_` is the `Result`'s
  removed arm), and an argument to a row-typed parameter (`fn throw(message: ...M)`). These are
  widening sites (§6.4), not values. They are widening sites (Q24, settled).
- **The `...T` span spread** ([type-union-spread]) is retired (Q11, settled).

### 6.2 What a free union allows

- No functions or operators declared on it.
- Every call on it is `over` (`log(e) over *`), and a `when` over it is exhaustive over its
  members. `over *` splits by member; a member that is a named union reaches its own functions
  through that union (`log(e: HttpError)`), not per inner arm.
- `is` tests a member (`e is HttpError`) or a member's tag (`e is UnexpectedEnd`, §6.5).
- **No functions on a free union (Q16, settled)**, `eq`, `hash` and `to_str` included: a call is
  written with `over`. `Result<Int, A | B>` still has an `eq`: the `std.core.auto` template stamped
  for that instance of `Result` compares the `Err` payloads with `eq(a, b) over *` and `else { false }` (two
  arguments split on the diagonal, so two different members are unequal), so it exists when every
  member has an `eq` and is refused otherwise. Interpolation keeps its per-arm path,
  which is `over *` written by the compiler.

### 6.3 Identity and representation

- A free union's identity is its **set of members**; written order does not matter, and the
  canonical order sorts by qualified name (as Roc numbers tags at its host boundary).
- Rust: one enum per distinct member set, named from the canonical set and generated in one shared
  module, so a set used by two modules (or by std and a user) is one type.
- Kotlin: no wrapper; the value is the member's own object, tested with `is`.

### 6.4 Widening rebuilds the value

`Result<Int, ParseError | HttpError>` and `Result<Int, ParseError | HttpError | Timeout>` are
different types: on Rust the `Err` payloads are different enums. Passing one where the other is
wanted rebuilds it, one match on the outer value and one on the payload, as Rust's `?` does through
`From`. The rule is the same on both backends, though on Kotlin the rebuild is a no-op: it is
implicit at a `return`, written `::` at a call argument, consumes an owned source, and is refused
behind `Mut`, a borrow or a container (`List<Result<Int, A>>` into `List<Result<Int, A | B>>`).
Core records the conversion, and each backend spells it.

**Widening an arm between instances.** `_` in `?: return _` is the `Err` arm of a `Result<T,
E1>`, returned from a function whose return type is `Result<U, E2>`. The rule: a one-arm subset
whose arm is not parameterised by the changed argument (`Err` does not mention `T`) converts to the
same arm of another instance by rebuilding its payload, `E1` into `E2` as above; `T` and `U` need
not agree, since the `Ok` arm is absent. `Ok` of a `Result<T, E1>` into `Result<T, E2>` likewise
needs only `T` to agree.

- **Propagation (Q17, settled):** the existing `?:` with `return _`, `let n = parse(s) ?: return _`,
  with the rule above; rewriting the error on the way out is `parse(s) ?: return Err Wrapped(_)`,
  Roc's `? Handler` with nothing new.

### 6.5 Reaching a member's tags

`x is UnexpectedEnd` on `x: ParseError | HttpError` narrows `x` to `ParseError.UnexpectedEnd` when
no other member has that tag (§2). When two members share it, the bare test is an ambiguity error
asking to qualify (`x is ParseError.Timeout`). A `when` may mix member tests and member-tag tests; a
member counts as covered when all its tags are.

### 6.6 Generic over a row

```salvo
fn map_ok<T, U, ...E>(r: Result<T, ...E>, f: (T) -> U) -> Result<U, ...E> { … }
```

A function generic over a row passes the `Err` arm on unchanged. It cannot inspect `E`: as with a
type variable, nothing about `...E` is known, and on Kotlin an erased body could not test for
members it does not know. So `over`, `when` and member tests on a row variable are refused inside
generic code: a row-generic function passes the errors on, and the caller, who knows the member set,
handles them. Rust monomorphises per member set; Kotlin erases. (A handler parameter taking the
error, considered in revision 3, would be a free-union value, which Q16 rules out.)

- **Adding to a row (Q18, settled).** `fn with_timeout<T, ...E>(…) -> Result<T, ...E | Timeout>`
  needs set union at the type level: `...E | Timeout` is the set union, and a `Timeout`
  already in `E` is not duplicated. Since `Str | Timeout` is refused (`Str` is not a member), the
  declaration carries the requirement: `...E: members` (a bound written on the row parameter) makes
  a non-member `E` an error at the call, not inside `with_timeout`. The bound's spelling is for the
  build plan.

## 7. Errors: `Result` and `try`/`throw`

Today a failure is reported either as a returned `Ok T | Err E` or with the `Throw<M>` effect, and
`try { … }` turns a throw into a value of type `Ok T | Thrown M`, where `M` is the union of the
message types thrown (Throwing.md). `Thrown` exists because "a throw is not an error value". The
user's direction is that `try` works well with `Result`, so that a caller chooses returns or
throws, as Koka's `try` and `untry` bridge its `exn` effect and its `error<a>` result (§3).

```salvo
fn parse(line: Str) [Throw<ParseError>] -> Int { … throw(UnexpectedEnd) … }

fn parse_all(lines: List<Str>) -> Result<List<Int>, ParseError> {
    return try {                               // the throw becomes Err
        let ns: Mut List<Int> = List()
        for line in lines { add(ns, parse(line)) }
        ns
    }
}

fn total(lines: List<Str>) [Throw<ParseError>] -> Int {
    let ns = parse_all(lines) ?: throw(_)      // the Err becomes a throw
    return sum(ns)
}
```

- **`try` gives a `Result` (Q22, settled).** `try { body }` has type `Result<T, M>`: `Thrown` is
  retired and `try` reuses `Err`, reversing the earlier call that a throw is not an error value. A function then ends with `return try { … }`,
  and a caller handles the value with `when`, `?:` or `over` like any `Result`.
- **`Throw` takes a row: `effect Throw<...M>`.** `M` is one type or a free union of members, as
  `Result`'s row argument (Q9): `[Throw<ParseError | HttpError>]`.
  - **Covering.** A call to a function declaring `[Throw<A>]` is covered by a caller declaring
    `[Throw<B>]` when `A`'s members are a subset of `B`'s (one type counts as a one-member set when
    it is a member type; otherwise `A` and `B` must be the same type). Today the rule is subtyping
    (`Str` is covered by `Str | Int`), which a free union replaces.
  - **One `Throw` per effect list.** `[Throw<A>, Throw<B>]` is written `[Throw<A | B>]`; today the
    first entry wins and a `B` throw is refused, so two entries become an error naming the merged
    form.
  - **A propagated throw is a rebuild site**, like a `return`: a `ParseError` thrown through a frame
    declaring `[Throw<ParseError | HttpError>]` is widened by value (§6.4).
  - **`try` collects.** A `try` whose body throws `ParseError` and `HttpError` has type
    `Result<T, ParseError | HttpError>`: the thrown types join as a free union, the one join that
    is not over a named ceiling (§4.5). A `try` catches every throw in its body; it cannot catch
    some message types and pass the rest, as today.
  - Existing `Throw<Str | Int>` uses (a union of non-member types) become errors under Q21 and are
    rewritten with a named union; the survey counts them.
- **From a `Result` to a throw** needs nothing new: `?: throw(_)`, with `_` the `Err` arm passed as
  its payload (decision 5). A std function such as Koka's `untry` can wrap it if it turns out to be
  common; that is for the build plan.
- **Thrown types that cannot form a free union (Q21, settled)**: a body that throws a `Str` in one
  place and an `Int` in another is an error asking for a named union (`type Failure = Str | Int`).
  Today this gives `Thrown (Str | Int)`.
- `Thrown M` and its constructor `thrown` retire with Q22; their other uses (test kinds, the
  property-test harness, `std.test`) move to `Result` with the rest of std (§10).
- Linear values: the rule "nothing linear may be live across a call that may throw" applies
  unchanged, including to `?: throw(_)`.
- `fn throw<...M>(message: ...M)` takes one member's value, or a free-union payload passed straight
  on (`?: throw(_)`), and lifts it into the row: a widening site under Q24.

## 8. Claims on unions and arms

- A claim on a union value (`Mut`, a borrow, `proj`) applies to the whole value, subset or ceiling:
  `Mut (Shape.Circle | Square)` is a mutable `Shape` known to hold a `Circle` or a `Square`,
  invariant under Q6. On Rust a borrowed union is `&Shape`, not today's union of references.
- A claim inside an arm stays inside the arm's payload ([tag-claims]): `Ok NonEmpty List<Int>`.
- **Arms that differ only by a claim need written tags (Q12, settled):** `type Text = Full NonEmpty
  Str | Any Str`, not `NonEmpty Str | Str`. Today the claim acts as a tag, because each arm has its
  own wrapper at run time. Kept, it would put one value in either arm depending on what was proved
  (so `eq` would call two equal strings different), make `x is NonEmpty` both an arm test and a claim
  test, and make dropping a claim rebuild the value. No std union uses it; seven check-data files do.
- Unions of `Mut` arms (`Mut P | Mut Q`) become a `Mut` on a union of `P | Q`, and stay.

## 9. Representation on the backends

| | Named union | Subset | Free union |
|---|---|---|---|
| Rust | `enum` per named union and instantiation; an auto-tagged arm is a variant holding the value; recursive positions boxed | the ceiling's enum; a `match` gets an `unreachable!()` arm | `enum` per member set, in one shared module |
| Kotlin | `sealed interface` with a nested class per arm (`Number.Int`), so arm classes do not pollute the package | the ceiling's type; `when` gets an `else` that throws | the member's own object |

- **Literal unions** stay their base value on both backends and on the wire (§4.7).
- **`Option<T>` on Kotlin**: §9.1 (Q19).
- **Every arm is its own class** (Q20, settled): a struct auto-tagged into a union is wrapped by the
  union's nested arm class (`Shape.Circle(val value: Circle)`), never made to implement the union's
  interface itself; one uniform rule.
- **Wire.** A named union is encoded by tag name, not position; a free union by member qualified
  name. A decoded value whose type is a subset is checked against the subset (§4.3), and so is a
  host function's result. UNION_REPR.md's canonical-order and wire questions are replaced by this.

### 9.1 `Option` on Kotlin (the proposal for Q19)

**The problem.** Rust has `Option<Option<T>>` natively. Kotlin has one nullable level, `T?`, and
erases generics: inside `fn first<T>(xs: List<T>) -> T?`, Kotlin cannot know whether `T` is itself
optional, so `null` cannot mean both "no first element" and "the first element is `None`". A
wrapper for every `Option` (a `Some` class) would cost an allocation per optional value everywhere,
and every host function returning a `String?` would need converting.

**The encoding.** One rule, used everywhere, so no conversion is ever needed between generic and
concrete code:

- `None` is `null`.
- `Some v` is `v` itself, *unless* `v` is `null` or is already a box, in which case it is
  `SomeBox(v)`, a one-field class in the Kotlin runtime.
- Reading `Some`'s payload is "if it is a `SomeBox`, its field; otherwise the value".

```kotlin
// runtime/option.kt
data class SomeBox(@JvmField val value: Any?)   // equals, hashCode, toString by value
fun some(v: Any?): Any? = if (v == null || v is SomeBox) SomeBox(v) else v
fun unsome(x: Any): Any? = if (x is SomeBox) x.value else x
```

| Salvo value | `Int?` | `Int??` | `Int???` |
|---|---|---|---|
| `None` | `null` | `null` | `null` |
| `Some 3` | `3` | — | — |
| `Some None` | — | `SomeBox(null)` | `SomeBox(null)` |
| `Some (Some 3)` | — | `3` | — |
| `Some (Some None)` | — | — | `SomeBox(SomeBox(null))` |

The static type says how many levels to unwrap, and each level is one test.

**What the emitter writes.**

- Where the static type is `X?` with `X` known not to be an `Option` (not a type variable, not an
  `Option`), no box can occur: the Kotlin type is `X?`, `Some v` is `v`, and `x ?: …` and `x == null`
  are emitted as today. This is nearly all code, and it costs nothing.
- Where `X` is a type variable or an `Option` (generic code, nested optionals), the Kotlin type is
  `Any?`, and the emitter calls `some(v)` to build and `unsome(x)` to read (inlined where it can).
  The cost is one type test per build or read in that code only.
- A value crosses between the two without conversion: a concrete `Int?` passed to a generic `T?`
  with `T = Int` is already in the encoding (it never holds a box), and a generic `T?` returned to a
  caller with `T = Int` holds no box either, since no `Int` is `null` or a box.

- "Known not to be an `Option`" is decided on the resolved type after substitution; `None` as a
  return type that is `Unit` on Kotlin is a separate case from `None` as an arm, which is `null`.
- Kotlin collections that refuse `null` (none of std's do today) would refuse `None` elements;
  the runtime audit checks this.

**std's hand-written Kotlin.** Host files that return a generic `T?` raw (`list.kt`, `deque.kt`,
`map.kt`, `sorted.kt`, `runtime.kt`'s `slotTake`) cannot tell "absent" from "present `None`" when
`T` is itself optional. They are rewritten to build with `some(…)`.

**Boundaries.** Host functions keep `String?` for a non-optional `T?`, unchanged. A nested optional
or a type-variable optional in a host signature is refused, since a hand-written host does not know
the encoding. The wire keeps `null` for `None`; a nested optional on the wire needs a form for
`Some None` (for example a one-key object), which is for the wire design in the build plan.

**Rejected:** a `Some` class for every `Option` (an allocation per optional value, and every host
`T?` converted); a sentinel object per nesting depth (ROADMAP's earlier idea, which needs the depth
known at every generic call site); specialising generic code per `T` on Kotlin (code size, and it
gives up the erasure §5 keeps).

Settled (Q19).

## 10. What changes in Salvo as built

**Kept from Phase 1 (UNION_TAGS.md packages 0 to 6b-3):**

- No automatic per-arm dispatch; `over` to ask for it; interpolation keeps its per-arm behaviour.
- `::` and `::=` as the re-typing form, for conversions across ceilings (§4.4).
- The most-specific accepting arm, now the lifting rule (Q4).
- Claims live inside a tag's payload ([tag-claims]); 6b's readers that see through `Ty::Tagged`
  carry over to an arm of a named union.
- The fail-closed audit of borrow and `Mut` checks (6b-3).

**Changed:**

- Standalone `tag Ok<T>` declarations (packages 5, 6a): tags move into union declarations and become
  names qualified by their union (`Result.Ok`). `Ok x` stays as the way to build a tagged arm.
- `Ty::Tagged` as a transparent wrapper type becomes an arm of a named union; a one-arm subset
  passes as its payload by value and through `Mut` (§4.3), not inside containers.
- Phase 1's explicit widening at calls and typed locals (packages 4a, 4a-ii) applies across
  ceilings only; within a ceiling, widening is implicit by value and refused under `Mut`.
- Positional `UnionN` arm identity becomes the arm's tag within its ceiling.
- `?:`, `?.` and `?>` remove the `?`-marked arms, not the last arm.
- `is` takes a set of arms.
- "Two named unions of the same arms are one type", "a union never nests observably" (2026-10-12)
  and the [type-union] flattening of a named union inside another are removed.
- The `...T` span spread and `[generic-union-span]` are retired.
- `try` gives a `Result`, and `Thrown` is retired (Q22); `Throw<M>` takes a row argument.
- A dotted arm type's tag is its last segment, and a qualified spelling that names two things is an
  error (§4.2).
- `Ok`/`Err` (std/core/result.sv) become `Result`'s tags; `Errs` retires into `Result<T, NonEmpty
  List<E>>` (Q26). Iterators' `next` returns `T?`, and `Emitted`/`Finished` retire (Q27); `for` and
  `iter fn` read an `Option`. Stream reads use a std `Read<T, ...E> = Ok T | ?End | ?Err ...E`
  (Q28). Arms told apart by a projection or a dependent claim get tags, with unions generic over a
  root (Q29).
- Every anonymous union in std, tests, examples and docs that no named union holds gets one
  (decision 2); the survey (§12) counts them.
- The Kotlin `Option` encoding (§9.1) and the rewrite of std's host files that return a raw `T?`.
- Recursive named unions boxed on Rust (§4.8).
- `std.core.other` (`Other`, `other`) is replaced by the `Other` tag of literal unions, per Q25.
- Tags shared by several unions in scope (`Other`, `Timeout`) resolve by the expected type, like a
  bare `Ok`.
- docs/language/Unions.md is rewritten around named unions; LANGUAGE_SPEC.md's union rules, the
  formatter, the LSP (hover, completion of tags) and the TextMate grammar follow.

**Unchanged:** provenance qualifiers that are claims; the eq/hash/cmp templates in `std.core.auto`, now stamped per named union.

**Retired:** UNION_REPR.md's flat-enum-per-arm-set and specialisation design, except the per-set
enum for free unions; the 6a-ii refusals for a tag over an optional payload (Q7).

## 11. Questions for the user

None open.

**Settled** (§2): Q1, Q2, Q3, Q4, Q5, Q6, Q7 (with `flat`), Q8 (a generic binds the subset), Q9
(a row is zero or more types), Q10, Q11, Q12 (claim-only arms need tags), Q13, Q14, Q15 (literal
unions are subsets of their base), Q16 (no functions on free unions, never stored as values), Q17,
Q18, Q19 (the Kotlin `Option` encoding), Q20 (every arm its own class), Q21, Q22, Q23 (a
literal union names a subset; `Method."GET"`), Q24 (free-union payloads passed straight on), Q25 (`Other` is a tag; a `Str` is classified at the
lift), Q26 (`Result<T, NonEmpty List<E>>`), Q27 (`next` returns `T?`), Q28 (`Read<T, ...E>`), Q29
(projection arms need tags; revisit in practice).

## 12. Next steps

1. **Done** (`notes/NU-survey.md`): a survey of every union in std, `modules/`, tests, examples and docs: how many have a
   named ceiling already, how many need one, which written sets would be ambiguous, and which
   overlap in std itself. About 3,790 written union sites; about 1,550 optional (unchanged in text);
   376 results and 296 iterator types (mechanical); about 1,370 sites over 154 distinct arm sets
   need about 565 new declarations, nearly all in test data (`Int | Str` alone is 243 sites); 6
   ambiguous (std: `Work` and `WaitStep` in `runtime.sv` share `RunActor | RunTask`); 2 `Throw<A |
   B>` (one becomes an error); 52 claim-distinguished arms, none in std; 193 named unions written
   as an untagged arm of another; on the emitters, 165 union functions in the Rust backend and 36 in
   Kotlin, and 5 host files that hard-code `UnionN`. In `demo/`: 15 sites in 4 files.
2. A build plan per AGENTS.md, with UNION_TAGS.md's working-document section as the model;
   UNION_TAGS.md and UNION_REPR.md retire into it.

## 13. Review record

**Round 1 (NOT YET, `notes/NU-review-r1.md`).** Blockers, each folded into revision 2: implicit
widening of a subset is unsound under `Mut` and in type arguments (Q6, §4.4); free-union widening
behind `Mut`, a borrow or a container cannot be a rebuild (refused, §6.4); free-union members could
be aliases, erased generic instances or overlapping (member rules, §6.1); `Result` was declared two
ways (one declaration with a row parameter whose argument may be one type, Q9; the `...T` span
spread, Q11). Majors folded: `Option`'s untagged `T` (Q1); decision 6 against the most-specific rule
(Q4); lifting and joins through `Option` (§4.4, §4.5); the one-arm subset's unwrap under `Mut` and
containers (§4.3); literal unions and `Other` (§4.7, Q15); recursion (§4.8); Kotlin `Option` under
erasure and the host ABI (§9, Q19); generic instances per ceiling (Q8); decoding a subset from the
wire (§4.3, §9) and one home for per-set enums (§6.3); claims on arms (§8, Q12); eq/hash/to_str on
subsets and free unions (§4.9, §6.2, Q16); the `in` spelling against projections (Q13); lookup
scope in stamped std code (§4.2). Prior-art corrections: Roc's `? handler` example, the Koka
exhaustiveness claim marked as the agent's reading, the Scala 3 and TypeScript wording, the Polaris
paragraph's two overstatements.

**Round 2 (NOT YET, `notes/NU-review-r2.md`).** Round 1's blockers resolved; no new blocker. Folded
into revision 3: variance per type parameter, invariant under any `Mut` on the path and
contravariant in function parameters (N1, §4.4); reach-through for `Option` stated directly (N2,
§4.3); `over` on a row variable refused in generic code, with a handler parameter instead (N3,
§6.6); a join with `None` reuses an existing `Option` (N4, §4.5); members may share a tag, and a
bare test of a shared tag is an ambiguity error (N5, §6.1, §6.5); Q8(a) binds `T` exactly where it
is invariant (N6, §5); widening an arm between instances (N7, §6.4); the `in` precedence gap, moot
once Q1 dropped `in` (N8); the rebuild's ownership rule (N9, §4.4, §6.4); `Option` not a free-union
member (N10); the `Mut Int` examples rewritten (N11); recursion through type arguments (N12, §4.8);
a written set in a row argument is a free union unless qualified (N13, §6.1); a bound on `...E` for
Q18 (N14); §11 reordered (N15); the `?`-arm sentence (N16); the user's `x : ParseError | HttpError`
read as a narrowed payload, consistent with Q10 (N17, §6.1). Prior-art nits: Roc's host-boundary
rule is about structural unions, and nominal ones always cross.

**Round 3 (NOT YET, `notes/NU-review-r3.md`).** Round 2 resolved except N5's lifting case. Folded
into revision 4: the namespace ban would have broken `[name-dot]` and `modules/aws`'s
`AttributeValue`, replaced by "a dotted arm's tag is its last segment" (F1, §4.2), and `.Ok` is a
new form of the leading dot (F1b); `Throw` as a row parameter with a covering rule, one `Throw` per
list, propagated throws as rebuild sites (F2, §7); row variables as types inside their generic
(F3, to confirm); the §7 example rewritten without `map`, which cannot carry `Throw` (F4); a
one-member free union is its member, and lifting into a free union (F5, F6, §6.1); `::` details
(F7, §4.4); Q7 wording (F8, settled since); derived functions in row-generic code (F9, §6.2); the
Q8(a) conflict rule (F10, §5); `try` notes (F11, §7). The reviewer's verdict after these: only the
user's questions remain.

**Round 4 (NOT YET, `notes/NU-review-r4.md`).** No blocker. Folded into revision 7: `Other` cannot be
both a tag and construction-only (M1, now Q25); a qualified literal has the named subset's type,
which picks an overload, and literal-union bodies declare ordinary functions but no `eq`/`hash`/`cmp`
(M2, §4.7); literal unions flatten inside other unions, mixed bases make one arm per base, and no
literal union is a free-union member (M3, §4.7); `SomeBox` compares by value, and std's host files
returning raw `T?` are rewritten (M4, §9.1); the resolved-type test and `null`-hostile collections
(M5); the rule for `T` when its uses disagree, the F10 rule round 3 said was folded but was not (M6,
§5); `over` through `Err`, the `eq` template's `else`, `throw`'s parameter, "never nameable" (M7,
§6.1); zero-member rows (M8, §6.1); stale option lists and §10's missing items (M9).
