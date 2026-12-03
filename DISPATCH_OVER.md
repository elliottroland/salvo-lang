# DISPATCH_OVER.md: explicit carving of unions with `over`, and the union rules around it

## 1. Status, scope and contents

**Status (2026-11-29; revision 10, 2026-12-02: the function-value shorthand, section 6 and package 10; review rounds
4 to 8, section 22; the user's answers Q1 to Q13 and the go-ahead, section 24). **Being built**: section 23 is
the live status and the resume point.** Design complete; implementation plan reviewed in eight rounds by independent
reviewers (section 22). The first step is package 0, a
documents-only rewrite of `docs/language/Unions.md` (section 17).

**This file is the source of truth for the work.** It replaces `UNION_DISPATCH.md`, `UNION_DISPATCH2.md` and
`SUB_UNION_DISPATCH.md`, which package 0 deletes: what they held that is still wanted is either decided and written
out below (Part A, sections 2 to 10), parked with its original text (section 11), or recorded as rejected with
its reason (section 12). The implementation plan is Part B (sections 13 to 24). When the work lands, this file
retires into COMPLETED.md ("Design record: unions and `over`"), its rules into LANGUAGE_SPEC.md, and what is
still open into ROADMAP.md (AGENTS.md: "a finished project's working document is retired"; plan package 10).

**Contents.** Part A, the design: 1 this page; 2 the problem; 3 how overloading works today; 4 every decision;
5 the `over` expression; 6 its syntax, and named part lists; 7 who may declare an operator on a union; 8
stamping (`by auto`) and arm identity; 9 defects to fix; 10 evidence from experiments; 11 parked design, not
built by this work; 12 rejected designs and why. Part B, the plan: 13 scope and preconditions; 14 traceability;
15 the design of the expansion; 16 code map; 17 work packages 0 to 11; 18 dependency graph; 19 transitional list;
20 risks; 21 standing rules; 22 review record; 23 status; 24 decisions record.

---

# Part A: the design

## 2. The problem

**The user's JSON test does not check:**

```salvo
test "next_number parses ints and double" {
    expect_eq(next_number(parsing("123")), Ok(Json.Number { value: 123 }))
}
```

`expect_eq<T>(actual: T, expected: T, ?Eq<T>, ?ToStr<T>)` binds `T` to `Ok Json.Number | Err Json.ParseError`, and
no `eq` exists for that type. What lies under it:

1. **Two union values cannot be compared.** Only `std.core.basic` may declare an `eq` on an anonymous union
   (`[op-unique-shape]`), and it declares only `eq<T>(a: T?, b: T?)`. `[call-union-arms]` dispatches a call over
   the arms of **one** union operand at a time.
2. **A struct with a union-typed field cannot have an `eq` `by auto`** when the union has no `eq`.
3. **The recursion defect.** A union's structural `eq` `by auto` whose arms have no `eq` recurses forever
   (reproduced as a stack overflow on Rust): the arm's `eq@[site](a, b)` resolves back to the union's own `eq`,
   which takes the arm by subtyping. `to_str`, `cmp` and `hash` `by auto` have the same shape. Section 9.
4. The structural union functions decide "same arm" by declared position, so `NonEmpty Str | Str` never sees
   `"a"` in one arm equal to `"a"` in the other. (Under this work, arms are compared as they are; a user who
   wants them together names a part that holds both: section 5.)
5. **Conversions between unions have no correct lowering in places** (ROADMAP §0cf): `let e: Int = rr()` with
   `fn rr() -> Ok Int | Err Int` is accepted and fails to compile on both backends; a re-wrap across tags traps
   at run time. Parked: section 11.

**What dispatch does today, and the shadowing problem.** With `show(Json)` and `show(Str)`, `show(u)` on
`u: Json | Str` resolves no candidate whole, so it dispatches arm by arm, and every `Json` arm reaches
`show(Json)` (an arm of `Json` fits `Json`; experiment E1, section 10). The earlier text that said
`show(Json)` was "never reached" was wrong. The real problem is this: add a generic `show<T>(x: T)` to scope and
`show(u)` now resolves, as written, to the generic with `T = Json | Str`, because a function that takes the union
whole **always wins** and a bare `T` fits everything. Dispatch never starts, so `show(Json)` and `show(Str)` stop
being reached for a call that reached them a moment before (E2). `show(j)` on a plain `Json` is unaffected. The
same shape is `eq`: a generic over any union compares arm by arm and never calls `Json`'s own `eq`. A
generalization of today's single-operand arm dispatch to several operands would inherit the problem.

**The answer this work chose** is not a new dispatch or ranking rule. Where the user cares how a union is carved,
the call says so: `f(a, b) over Json | Str`, which means exactly the `when` the user could have written by hand
(E3), at one call per carved part. Everything else about overloading is unchanged.

## 3. How overloading works today (the baseline)

- **Candidates.** Every visible function of the name that *fits* the arguments competes. Scope (std core,
  imports, the module itself) decides visibility only, never the winner `[fn-overload-scope]`. Before ranking, a
  candidate drops if its implicits cannot be filled `[implicit-fit]` or would fill its own implicit with itself
  `[implicit-needs-itself]`.
- **Ranking** `[fn-overload-rank]`, per argument slot, a partial order: a type variable says least (whatever its
  qualifiers), then `Any`; a wider union says less than a narrower one or one of its arms (`Int` beats `Int | Str`
  beats `Int?`); more qualifiers say more, and kinds of qualifier never rank against each other; with the slots
  equal, a fixed parameter list beats a variadic one. A candidate wins only if it is at least as specific in
  every slot and strictly more in one. No sums.
- **No single winner is an error** `[fn-overload-ambiguous]`; the user settles it with `f@module(x)`, `rename fn g
  = f(a: Int)`, `import … as`, an annotation, or narrowing.
- **Return type** separates candidates only when their parameter types are identical, and only by the expected
  type `[fn-overload-return]`.
- **Union operands** `[call-union-arms]`: the call is resolved *as written* first, and a candidate that takes the
  union whole (a function over it, a bare generic `T`, a named union's own function) always wins. Only if the call
  is refused to resolve is it re-checked as a `when` over one union operand, each arm an ordinary call at the
  narrowed type, results joined. One operand at most; evaluation order must be preserved; implicits get the same
  treatment as an auto-lambda.
- A hand-written `when` over a union narrows a variable to a *sub-union* in an arm (`is Json { f(u) }` reaches
  `f(Json)`), and `is A | B` in one arm covers several arms; the subject-less `when { cond { … } else { … } }`
  form (`[when-condition]`) is an ordered chain with a mandatory `else`.
- **`std` today**: `eq<T>(a: T?, b: T?, ?eq)` in `lib/std/core/basic.sv:316` and `hash<T>(value: T?, ?hash)` in
  `lib/std/core/compare.sv:191` are the only operators declared on anonymous unions; `std.core.auto`'s union
  templates (`eq`, `hash`, `cmp`, `to_str`) compare arms by declared position.
- `docs/language/Unions.md` is a draft that already describes, marked *(new)*, features this work does not
  build (section 17, package 0 rewrites it).

## 4. Every decision

All decisions are the user's, 2026-11-27 to 2026-11-29, unless a row says otherwise. "Built by" refers to the
packages of section 17; "parked" means decided in an earlier design, not built by this work, kept in section 11.

| Area | Decision | Status |
|---|---|---|
| **Carving** | The user says how a union is carved at the call: `over`, a postfix on a call; it is the `when` written by hand, no new dispatch or ranking rule | built: 6, 7, 8 |
| | `over` is a contextual word; `\|` separates alternatives; a parenthesized tuple with a top-level comma gives a type per position; a bare type applies to every position | built: 6, 7 |
| | `*` takes arms exactly as they are (no processing, no grouping); unparenthesized `*` is the diagonal (identical arm at every position), `(*, *)` every arm pair | built: 7 |
| | Explicit alternatives claim cells first and may not overlap; alternatives with `*` then take what is left, in written order | built: 7 |
| | `else { EXPR }` (a brace block) covers unclaimed cells; an error if nothing is unclaimed; an alternative that claims nothing is an error | built: 6, 7 |
| | Positions are the union-kind arguments after lowering, receiver first; a non-union argument is not a position; generics count unless a kind bound excludes unions | built: 7 |
| | No named, default or implicit arguments written at an `over` call; a variadic call takes only the unparenthesized form | built: 7 |
| | `over` ends a whole expression, attaches to the last call of the chain, is not allowed on operator expressions, long clauses are parenthesized | built: 6 |
| | A function-value shorthand at a call argument: `f over P` stands for `(x1, …, xn) -> f(x1, …, xn) over P`, typed by the parameter it is passed to; `f` is a function name (user, 2026-12-02) | built: 10 |
| | A named part list: `over Key = Json \| *`, usable wherever an alternative can be, expanded in place | built: 9 |
| **Operators** | An operator may be declared on a union in a file only if every arm is defined there (base type, or a type-variable-built base with the file's qualifier; `Ok List<T>` is `Ok`'s) | built: 4 |
| | `None` is neutral; the only operator not allowed is one taking nothing but `None` | built: 4 |
| | `std.core.union` is the only exempt module, holding `eq<T>(T?, T?)` and `hash<T>(T?)`; unions are opt-in (no structural `eq`/`hash` for a union in std) | built: 4 |
| | `by auto` on a union with foreign arms is refused; a custom identity is stamped under another name and passed explicitly | built: 4 |
| **Stamps** | A comptime function sees a union in the order spelled at the stamp site, for a named union and an anonymous stamp alike | built: 5 |
| | A stamped declaration spelling one union type twice must spell it the same (order and shape): `fn-by:union-order` | built: 5 |
| | Stamps flatten (a named component expands in place); the non-flattened identity is reached with `over` | built: 5 |
| | `eq`/`hash` identify an arm by its type, not its position; `Union.name: Str?`, `None` for an anonymous union; stamps at anonymous unions | built: 5 |
| | The shorthand at an identity slot is refused like a lambda (Q1); its callee is any name a call would resolve, implicit parameters, effect members, fn-typed locals and namespaced fns included (Q2, Q4, Q6); a slot not yet typed is refused (Q3) | built: 10 |
| | `@`-scoped callees (`f@module`, `m@Effect`) and namespaced fns in the call form (Q4, Q6); no message send through `over` (Q7) | built: 6, 7, 10 |
| **Defects** | `when` with `None` in a multi-arm `is`; Kotlin narrowing to `Str?`; `Json?` pair equality; tests for sub-union arm dispatch | built: 1, 2, 3 |
| | The recursion defect: no resolution rule; warnings for possible infinite recursion in every function: a call with the function's own values, cycles of them, unconditional recursion (Q11) | built: 11 |
| **Process** | Docs first: `Unions.md` is rewritten to the new direction as the first step (a documents-only commit, by the user's direction) | built: 0 |
| **Earlier design** | Union subtyping `U <: V` iff every arm of `U` fits an arm of `V`; one type for a generic's bare variable (first applicable); `A \| B` is `B \| A`; containers invariant; named unions structural; no collapse at dispatch; qualifiers select overloads, not dispatch; two bare variable arms refused; incompatible tags (`Ok !canbe Err`); promotion at calls | parked (11) |
| | Every combination of several union operands automatic dispatch (D21); dispatch stamped as functions (D20); the common-type-group `eq`/`hash` family and callable generics over a kind | rejected (12) |

## 5. The `over` expression

### 5.1 Forms

```salvo
f(u) over Json | Str | None                        // three parts of one union argument
eq(a, b) over Json | Str else { false }            // two arguments, the same parts for each; cross-part is false
eq(a, b) over Json | * else { false }              // Json as one part, every other arm as it is
f(a, b) over (Json, Str) | (Str, Json) else { v }  // a type per position, positionally
pad(u, 2) over Int | Str                           // `2` is not a union: one position
part_cmp(a, b) over (*, *)                         // every pair of arms, one call each
```

`over` is the `when` written by hand, with each branch's call spelled once. The call in each branch is an ordinary
call at the narrowed types, so the most specific overload wins there, and a bare generic binds `T` to the part,
never to the whole union (the shadowing problem of section 2 cannot occur inside an `over`). Today's automatic
`[call-union-arms]` is untouched.

### 5.2 Positions

The positions of an `over` call are its **union-kind arguments after lowering, receiver of a dot call first**: an
argument whose checked type is a union, an optional, `Any`, or a type variable whose kind bound does not exclude
unions (`T is Struct | Tuple` excludes). An argument that is not a union (`2` in `pad(u, 2)`) is not a position
and needs no entry. A type variable or `Any` is an **opaque** position: it is not tested, it has one arm "the
value as it is", and only `*` or its own type is accepted there. The arity of a parenthesized alternative is the
number of positions, so it depends on the argument types the checker sees (`call-over:arity` names which arguments
counted). An argument whose type could not be inferred suppresses the check for that call (one mistake, one
diagnostic). No position at all is `call-over:no-subjects`.

### 5.3 Alternatives and parts

An alternative is a **part list**: a type per position, written `(T1, T2)`, or one bare type `T` that applies to
every position (`over Json | Str` is `over (Json, Json) | (Str, Str)`). A listed type selects the arms of the
position that fit it (as `is T` does); it may be a sub-union (`Json`, `Str?`, `Ok T`). A listed type that selects no
arm is `call-over:no-such-arm` (a typo). Inside parentheses `|` is the union type operator (`(Str | None)` is one part);
at the top level it separates alternatives. A parenthesized list with a top-level comma is a per-position tuple;
without one it groups a type; a tuple-typed arm takes an extra pair of parentheses, `((Int, Int))`.

### 5.4 `*`, claims and `else`

Think of the positions as the axes of a grid whose cells are one arm per position. Each alternative **claims
cells**; the call runs for a claimed cell.

1. **Explicit alternatives** (no `*`) claim first, in written order. A rectangle (the selected arms at each
   position). One call is made for the whole selection, at those types (`f(Json, Json)` once, with a `Json`). A
   cell claimed twice is `call-over:overlap`, naming it.
2. **Alternatives containing `*`** then claim what is left, **in written order**. A typed position selects its
   arms; a `*` position contributes **one leaf per arm, arms exactly as they are** (no grouping; `NonEmpty Str`
   and `Str` are different arms, and a user who wants them together writes the part `Str`). Unparenthesized `*` is
   the **diagonal**: one leaf per arm that every position holds identically (`Ty` equality); an arm some position
   lacks makes no leaf, and an opaque position has no diagonal (`call-over:no-diagonal`). `(*, *)` is every arm pair.
   A leaf wholly claimed already is dropped; one partly claimed is kept at its whole rectangle (earlier leaves are
   earlier in the chain, so claimed cells never reach it). An alternative none of whose leaves survives is
   `call-over:dead-alternative`.
3. **Unclaimed cells** (the grid minus all leaves): with no `else` they are `call-over:unclaimed` (up to five cells
   named); with an `else` the block covers exactly them; an `else` with nothing unclaimed is `call-over:dead-else`.
   `else` is a brace block, `else { false }`, as every `else` in the language.

**Examples** (`a`, `b: Json | Str`; `Json` is three arms `Num Txt Nul`, so each position has four arms):

| written | leaves | calls |
|---|---|---|
| `f(a, b) over Json \| Str else { v }` | `Json,Json` (one call at `(Json, Json)`), `Str,Str`; the six cross cells go to `else` | 2 + the `else` |
| `f(a, b) over (Json, Json) \| (*, *)` | `Json,Json`; the 16 arm pairs, 9 dropped as claimed, 7 kept | 8 |
| `f(a, b) over (Json, *) \| (*, Json) \| (Str, Str)` | explicit `Str,Str`; `Json x {Num}`, `{Txt}`, `{Nul}`, `{Str}`; then `{Str} x Json` (the other three `{arm} x Json` dropped) | 6, none unclaimed |
| `f(a, b) over (*, *)` | 16 arm pairs | 16 |
| `f(a, b) over Json \| *`, no `else` | `Json,Json`, the `Str,Str` diagonal; six cross cells unclaimed | `call-over:unclaimed` |
| `pad(u, 2) over Int \| Str` | one position; `Int`, `Str` | 2 |

`part_cmp(a, b) over (Json, Json) | (Str, Str) | (Json, Str) | (Str, Json)` and `part_cmp(a, b) over (*, *)` are two
correct bodies for an ordering across parts (`part_cmp` forwards to `cmp` for the same-part pairs and orders the
parts for the others); the second makes 16 calls where the first makes 4. `else { 0 }` is allowed for a `cmp`-like
function too: a wrong ordering is the user's to get right, as a wrong hand-written `cmp` is.

### 5.5 What an `over` call may be

- **A call**: callee an identifier, a `@`-scoped name (`f@module(u) over …`, and an effect member's `m@Effect(u) over …`:
  effect members are treated like functions, Q4 of section 24), a namespaced function (`Geo.area(s) over …`, Q6;
  the namespace is not an operand), or an ungrouped field (a dot call), explicit type arguments allowed; a call that
  resolves as a message send is `call-over:send` (Q7). Not a bare
  name or value (`x over …`) except as a call argument, where a function name before `over` is the shorthand of
  section 6; not an operator expression (`a == b over …`; write `eq(a, b) over …`), not a call
  whose receiver is a `?.`.
- **No named, default or implicit arguments written** at the call (`call-over:argument`); a defaulted parameter left
  out is fine. A **variadic** call takes only the unparenthesized form.
- **Evaluation order**: subjects are read in written order, once. A subject is tested in place when it is a
  narrowable local place; any other subject is **computed** and bound by a `let` before the chain, and must be
  operand 0. Every non-subject operand preceding a subject must be inert (a place or a literal). Else
  `call-over:order`, naming what to bind first. The same place at two positions (`f(u, u)`) is `call-over:same-subject`.
- **Result type**: the join of the leaves' types and the `else`'s; the generated dead-else trap is `Never`.
- Narrowing after an `over` is what `if`/`else` joins (`f(u) over Json else { return }` leaves `u` narrowed to the
  `Json` arms); inside the `else` block the subjects are not narrowed.
- **Limits** (from the existing copy numbering, `Span::COPY_ARMS` = 63, `COPY_DEPTH` = 5): more than 63 leaves is
  `call-over:too-many-cells` (`(*, *)` over two 8-arm unions is 64 and is refused), more than 32 positions
  `call-over:too-many-subjects`, an `over` nested deeper than three levels `call-over:too-deep`.

## 6. Syntax of `over`, delimiting, and named part lists

- `over` is a **contextual** word: after an expression whose last node is a call, on the same line, an identifier
  `over` starts the clause. No `.sv` source uses `over` as an identifier today (it appears as a struct field name
  in tests; that keeps parsing).
- `over` **ends a whole expression**: valid where a full expression is (a statement, an initializer, a `return`
  value, a call argument, a branch or arm body, a lambda body, an `else` expression), not as an operand of an
  operator or the receiver of a dot. `a + f(x) over A | B` and `f(x) over A | B.g()` are errors with the hint to
  parenthesize; `(f(x) over A | B).g()` chains. In an argument list the expression ends at `,` or `)`, so
  `g(f(u) over A | B, x)` parses with `x` the next argument (a top-level comma can only end the clause, since tuple
  commas are inside parentheses).
- **`else { EXPR }`** is a brace block, as every `else` in the language. A terminal-scope `if … ...` `else` is a
  different construct.
- **Multi-line**: as for `is A | B`, outside brackets a leading `|`, `over` or `else` is refused (the existing
  `expr_wrap_tier3_leading` message shape); parenthesize the whole expression, inside which it breaks anywhere:

  ```salvo
  return (part_cmp(a, b)
      over (Json, Json)
         | (Str, Str)
         | (Json, Str)
         | (Str, Json)
      else { 0 })
  ```

- **The function-value shorthand** (user, 2026-12-02: "an `over` shorthand for lambdas, which can be used to
  more easily pass in implicits, etc."). As a **call argument** (positional or named, implicit or not), a function
  name followed by an `over` clause stands for a lambda calling it:

  ```salvo
  same(t1, t2, eq = eq over Json | Str else { false })
  // is
  same(t1, t2, eq = (x, y) -> eq(x, y) over Json | Str else { false })

  apply(u, show over Json | Str)          // apply<T, R>(x: T, g: (v: T) -> R)
  group(xs, eq = eq over Key else { false })   // an ordinary fn-typed implicit
  ```

  - **Typed as the lambda it stands for, at a slot whose fn type is known.** Its arity and parameter types come
    from the parameter it is passed to, exactly where an untyped lambda argument gets them (see package 10: the
    dominant candidate's substituted parameter type, or the type every candidate agrees on, or, for an implicit
    override, the winner's). The positions are the lambda's union-typed parameters, as for a call (`pad over Int |
    Str` at `(x: Int | Str, n: Int) -> Str` has one position). Everything else is the call form's: `else`, named
    part lists, the claim rules, the limits; the lambda's effects are its leaves' calls'. **If the slot's fn type
    is not known when the argument is checked** (no candidate gives one, a parameter type is still `Unknown` or an
    unbound type variable of the callee's not yet substituted, or the slot is a bare `T` or `Any`; the enclosing
    function's own `T` is not unbound, it is an opaque position where `show over *` works), the shorthand is refused, `call-over:fn-value-untyped`,
    with the remedy to pass the argument that binds the types first or to write the lambda (the user, Q3 of
    section 24; checking fn-valued arguments after the arguments that bind their types is a ROADMAP item). Example: `apply2(show over A | B, u)` with `apply2<T, R>(g: (v: T) -> R, x: T)`
    is refused, `apply2r(u, show over A | B)` with the parameters swapped is accepted.
  - **Only at a call argument.** Elsewhere (`let h = f over Json | Str`, a default value) it is an error
    (`call-over:fn-value-place`, reported by the checker, since the parser reads the form in any expression position
    where a name is followed by `over` on the same line); write the lambda.
  - **`f` is a function name** (user, 2026-12-02): an identifier, `f@module`, or an effect member's `m@Effect`,
    standing for whatever a call `f(…)` written at that point would resolve, **implicit parameters, effect
    members and fn-typed locals included** (the user, Q2 and Q4 of section 24). It resolves exactly as that call
    would: a fn-typed local hides every function of its name (check.rs ~42963 to 42986), while an implicit
    parameter is used only where the arguments fit it and the visible functions otherwise (`[implicit-resolve-body]`,
    check.rs ~42925 to 42958), so different leaves may reach the implicit and other functions; a namespaced fn
    (`Geo.area over …`, `Geo.area(s) over …`) is accepted, the namespace not being an operand, as
    `namespace_path_of` decides for calls (the user, Q6). **No send goes through `over`** (the user, Q7: "exclude
    all sends through over for now"): a call the checker resolves as a message send (`k@self(u)`, an actor
    address's member, a send fn), in the call form or as the shorthand, is `call-over:send`. So the shorthand is always
    exactly the lambda it stands for. Inside `fn same(a: Json | Str, b: Json | Str, ?eq: (x: Json | Str, y: Json | Str) -> Bool)`, `check(a, b,
    eq = eq over Json | Str else { false })` calls the implicit `eq` in each leaf, as `(x, y) -> eq(x, y) over …`
    would. Any other expression before `over` (a field read that is not a namespace path, a call, a lambda, a
    parenthesized expression) is `call-over:fn-value-callee`, since a lambda can write `over` itself. Explicit type arguments (`f<Int> over …`)
    have no expression form for a fn value today (only a call carries `type_args`), so they are not part of
    the shorthand; write the lambda. Because the lambda the shorthand stands for calls `f@module(…)`, the call
    form of `over` accepts a `@`-scoped callee too (section 5.5).
  - **Arity.** An untyped lambda's parameter count does not filter overloads today: a lambda argument is typed
    once, against one candidate's (or the agreed) fn type, and a call whose candidates disagree on that slot is
    refused ("cannot type this lambda … write the lambda's parameter types"). The shorthand behaves the same,
    with a message that names the shorthand and suggests writing the lambda with typed parameters.
  - **At an identity slot** (a `Set`/`Map` `hash`/`eq`, `[cmp-carry]`) a lambda is refused ("a lambda or local
    has no identity"); the shorthand is refused the same way, with a message that suggests a named fn whose body
    is the `over` call (`fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false }
    }`) (the user, Q1 of section 24).
  - **It is not passing `f` by name; the docs must say so** (user, 2026-12-02: "it makes sense to explain this in
    the docs"). By name, one function is selected for the slot's whole fn type; with `over`, each leaf resolves
    `f` again at its narrowed types. With only `eq(Json, Json)` and `eq(Str, Str)`, `eq = eq` at a `(x: Json |
    Str, y: Json | Str) -> Bool` slot is refused (no single `eq` takes the union) while `eq = eq over Json | Str
    else { false }` works. With a whole-union `eq(a: Json | Str, b: Json | Str)` (or a generic `eq<T>`) also in
    scope, `eq = eq` selects that one for every pair, while the `over` form calls `eq(Json, Json)` and `eq(Str,
    Str)`, which are more specific in their leaves (the shadowing problem of section 2, avoided).
  - **Copy depth.** A shorthand inside an outer call that `[call-union-arms]` dispatches is copied per arm with
    that call, so its leaves count against `call-over:too-deep` from the outer copy's depth.
- **Named part lists**, spelled `over Key = Json | *` (a declaration at item level, modelled on `effects IO =
  [...]`). The point: `hash` and `eq` for a keyed collection must agree on the parts, and a list named once cannot
  drift:

  ```salvo
  over Key = Json | *

  fn key_hash(k: Json | Str) -> Long { return hash(k) over Key }
  fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false } }
  ```

  Rules: the name is capitalized and shares the namespace of types and effects (one name cannot be both); `export
  over` exports it, imported like any declaration; its types resolve where it is declared; a name in a clause
  that resolves to a list is replaced by the list's alternatives in place, in written order, so it takes part in
  the claim order as if written there (`over Key | (Str, Json)`); a list may name other lists, which expand in
  turn (`call-over:cyclic-parts` on a cycle); an unparenthesized list fits any number of positions, a tuple fixes the
  arity (a mismatch is `call-over:arity` naming the declaration); concrete types only (`call-over:parts-generic`); `else`
  is never part of a list.

## 7. Who may declare an operator on a union

**The rule.** An operator (the shapes of `[op-unique-shape]`: `eq`, `cmp`, `plus`, `minus`, `times`, `divide`,
`rem`, `pow`, `neg`, `to_str`, `iter`, `next`) may be declared on a union in a file only if **every arm is
defined in that file**. An arm is defined in a file when (1) its base type is declared there, or (2) its base is
built from type variables and its qualifier is declared there (`Ok T`, `Ok List<T>`: the arm's home is `Ok`'s
file). A bare type variable arm has no home; an arm with qualifiers from several files has none. **`None` is
neutral**: it neither gives nor denies a home, and the one declaration it cannot support is an operator taking
nothing but `None`. `std.core.union` is the one exempt module (it holds `eq<T>(T?, T?)` and `hash<T>(T?)`, the
optional's own equality and hash). Tuples and fn types keep `std.core.basic`, arrays `std.core.array`.

| declaration | arms' homes | allowed |
|---|---|---|
| `to_str(Json)` in `json.sv`, `Json = Num \| Txt \| Nul`, all structs of `json.sv` | json.sv x3 | yes |
| `eq(Ok T \| Err S)` in `std.core.result` | `Ok`, `Err` are result's qualifiers over variables | yes |
| `eq(Ok Json.Number \| Err Json.ParseError)` in `json.sv` | rule 1, whatever the qualifiers | yes |
| `eq(Json?, Json?)` in `json.sv` | `Json`'s arms; `None` neutral | yes |
| `eq(Str \| Int)`, or `type StrOrInt = Str \| Int` with an `eq`, in a user file | Str: `std.core.string`, Int: `std.core.basic` | no |
| `eq(Json \| Str)` in `json.sv` | `Str` is not json.sv's | no |
| `eq(None, None)` in a user file | nothing but `None` | no (`std.core.union`) |
| `eq(Ok Int \| Err Str)` in `std.core.result` | base `Int`, `Str` are concrete and elsewhere | no (std declares no `eq` over `Ok T \| Err S` today either; corrected after package 0) |
| `type Key = Json \| Str : Hashed<self> by auto` | foreign arms | no (a stamp is a declaration too) |

A named union is no longer its own home; `Unions.md`'s draft of "a named union's operators are declared in its
body" goes. **Why** (the back door found by experiment, section 10): `type StrOrInt = Str | Int : Eq<self> by
auto`, or a hand-written `eq` in the alias's body, makes `a == b` and a generic's `?eq` work on an *anonymous* `Str
| Int` in any file that merely imports `StrOrInt`, because a named union is structural, so the function is one on
the arm set. That let anyone who can name the arms change what `==` means on a union for every file importing the
name. A user who wants a custom identity stamps it under another name and passes it explicitly.

**Programs the rule refuses** (to be rewritten in package 4; the first step lists all from the build):
`crates/salvo-cli/tests/run/types/values.sv:96` (`Box<A> | Int`), `run/collections/keys_defined_by_implicits.sv:41`
(`Circle | Int`), `crates/salvo-core/tests/check/collections/keys.sv:106` (`Int | Str`),
`check/module_imports/clause_beside_a_same_named_struct.sv:16` (`Str | Int`). Stays valid:
`run/implicits/implicit_parameters.sv:279`, `Manual | Imported | None`.

## 8. Stamping (`by auto`) and arm identity

- **The opt-in route.** A custom identity for a union key is two named functions, not `eq`/`hash`: `type Key =
  Json | Str`, `fn key_eq(a: Key, b: Key) -> Bool by eq@auto`, `fn key_hash(value: Key) -> Long by hash@auto`
  ("Stamping for one call", Compile-Time-Functions.md; the template's parameter names are kept), then
  `Mut Set(hash = key_hash, eq = key_eq)` and `Set<Key>(key_hash, key_eq)` in types. It works today (section 10,
  K3). With this work the alias is not needed: the stamp may be written at an anonymous union (`fn key_eq(a: Json |
  Str, b: Json | Str) -> Bool by eq@auto`), because the `Union` kind gains `name: Str?`, `None` for an anonymous
  union, and `T is Union` matches both (today `fn-by:first-param-not-target` refuses it).
- **Order.** A comptime function sees a union **in the order spelled at the stamp site**, whether stamped at a
  named union (`type Source = Manual | Imported : Ordered<self> by auto`) or an anonymous one (`fn cmp(a: Manual |
  Imported, b: Manual | Imported) -> Int by auto`). `cmp` orders different arms by that position (so the std doc
  example and the `Beat` and `Shape` tests keep their results; under section 9 item 4 those two gain a warning,
  since their arms have no `cmp` of their own). A stamped declaration that spells the same union
  type more than once (`a` and `b`, a return type) must spell the same arms in the same order, or
  `fn-by:union-order` names both spellings (today's check compares types, which `A | B` and `B | A` satisfy).
- **Flatten.** Stamps see the flattened arms: `type Key = Json | Str` is `Num Txt Nul Str`, a named component
  expanded in place in its own declared order. So `Key` and `type KeyB = Num | Txt | Nul | Str` stamp alike (a
  set holding `Txt "a"`, `Nul` and `"a"` has 3 elements under `Json`'s `eq` saying `Txt` equals `Nul`, because the
  stamp never calls `Json`'s cross-arm `eq`). Today a stamp at `Json | Str` splits by the declared component and
  calls `Json`'s own `eq` (2 elements): that goes. The non-flattened identity is written with `over` (K2 and
  the `Key` list of section 6).
- **`eq` and `hash` do not depend on position**: `eq` compares an arm's type (`Ty` equality), `hash` mixes a
  compile-time constant derived from the arm's type text, so hash values change and two spellings of one union
  hash alike (hash values are unspecified, so this is internal). The templates use `x.index` at `lib/std/core/
  auto.sv` lines 158, 166, 181, 202 and 204 today.
- **The recursion defect** is not fixed by a rule; package 11 warns about it (section 9 item 4).

## 9. Defects to fix

1. **`when` with `None` in a multi-arm `is`** (package 1). `when x { is Str | None { "sn" } is Int { "i" } }` on a
   `Str | None | Int` compiles, and `x = "a"` stops with "salvo: unhandled union arm"; `is None | Str` does the
   same; `is Str | Int` followed by `is Bool` works, and `if x is Str | None` works. Cause: `union_test_for` yields
   `arms = [Str]` with `match_none = true`; `merge_union_tests` ORs both; but `ir::build::arm_test`
   (`crates/salvo-core/src/ir/build/body/exprs.rs`) returns `ArmTest::None` for **any** test with `match_none`,
   dropping the arms and any literal `values`, and `narrowed_ty_of_test` returns `None`'s type. The IR dump shows
   `arm#0 (none)` with no `Str` arm. Fix: `ArmTest::OrNone(Box<ArmTest>)`.
2. **Kotlin: a narrowed `Str | None` passed to `f(s: Str?)`** (package 2). `fn parts(u: (Json | Str)?) -> Str {
   if u is Json { return f(u) } return f(u) }` resolves, then throws `ClassCastException: Union3$U3 cannot be
   cast to String` on Kotlin; Rust is correct.
3. **`Json?` pair equality** (package 3). With a user `eq(a: Json, b: Json)`, `j1 == j2` over `Json?`, `eq(j1,
   j2)` and a generic `?eq` over `Json?` are refused ("no `eq` in scope takes `(Num | Txt | Nul | None, …)`"),
   although a `Json` pair works. The claim in the earlier design that `eq<T>(T?, T?)` binds `T` to the non-`None`
   part does not hold for a multi-arm union. Investigate first; a rule change stops the package for the user.
4. **The recursion defect** (package 11): **no resolution rule: a warning for possible infinite recursion, for ordinary and stamped functions alike**
   (the user, 2026-12-02, replacing Q9 and Q10: "both this and the previous point apply equally to normal functions.
   This makes me think we shouldn't create a rule for either, but rather detect possible infinite recursions and emit
   them as warnings in the compiler, for both normal and stamped functions"). Overload resolution is unchanged, so
   std's union template's arm call (`eq@[site](a, b)`) at an arm with no `eq` of its own still resolves to the stamp;
   the compiler warns that the call reaches the function itself with the same values and never ends if reached. A
   stamp's warning is reported where it is stamped (`fn eq(a: U, b: U) -> Bool by auto`), naming the arm and the
   template line ("in `eq` from `auto` for `U`'s arm `A`: this call reaches `eq` itself with the same values; `A`
   has no `eq` of its own"). It detects three things (the user, Q11): a call with the function's own values, cycles
   of such calls, and unconditional recursion (package 11).
5. **A test gap**: nothing covers `show(Json)` reached from a `Json | Str` by arm dispatch, nor its loss when a
   bare `show<T>` joins (package 1).
6. **Known, unscheduled here**: ROADMAP §0cf (a collapse into a non-union does not compile on Rust; a re-wrap
   across tags traps; `if v is A | B` does not narrow a borrowed `for` element). `over` leaves can hit them;
   package 8 adds run cases that make them visible. (The Rust narrowing to several arms no longer copies or loses
   `Mut` writes since commit 880f5daf, and generic code lends since the lent form; section 11.8.)

## 10. Evidence

Experiments run with the prebuilt compiler on 2026-11-29 (Kotlin; Rust where noted). The programs were scratch
files (`tmp/`), so the snippets here are the record. `Json` below is `type Json = Num | Txt | Nul` over three
structs.

- **E1 (arm dispatch reaches a sub-union's function; both backends).** `fn show(j: Json)`, `fn show(s: Str)`,
  `show(u)` over `u: Json | Str`: a `Json` value prints `json`, a `Str` prints `str`; the hand-written `when u { is
  Json { show(u) } is Str { show(u) } }` agrees.
- **E2 (a generic shadows it).** Add `fn show<T>(x: T)`: `show(u)` prints `generic` for both values; the
  hand-written `when` still prints `json` and `str`.
- **E3 (the long form works for an implicit with two operands; both backends).** With a deliberately
  non-structural `eq(a: Json, b: Json)` (any two `Txt` equal) and `fn same<T>(a: T, b: T, ?eq: (T, T) -> Bool)`,
  passing `eq = (x, y) -> when x { is Json { when y { is Json { eq(x, y) } is Str { false } } } is Str { when y {
  is Json { false } is Str { eq(x, y) } } } }` gives `true` for two different `Txt`, `false` for two different
  strings, `false` across parts.
- **E4 (nothing reaches `Json`'s `eq` without the override).** `same(t1, t2)` and `t1 == t2` over `Json | Str` are
  refused ("no `eq` fits …", "2 of its operands are unions, and a call is dispatched over the arms of one of them
  at most"); `k1 == k2` over plain `Json` works; **`j1 == j2` over `Json?` is refused** (defect 3).
- **E5 (two bugs in the long form; section 9 items 1 and 2).** Both reproduced on both backends except the
  Kotlin cast, which is Kotlin only.
- **K1.** `Mut Set<Json | Str> = Mut Set()` is refused: "no `hash` fits `?hash: (Num | Txt | Nul | Str) -> Long`".
- **K2 (the long form for a keyed collection; both backends).** `fn key_hash(k: Json | Str) -> Long { return when k {
  is Json { hash(k) } is Str { hash(k) } } }` and a `key_eq` of two nested `when`s, used as `Set<Json |
  Str>(key_hash, key_eq)` with `Mut Set(hash = key_hash, eq = key_eq)`: with `Json`'s `eq` saying `Txt` equals
  `Nul`, a set of `Txt "a"`, `Nul`, `"a"` has 2 elements.
- **K3 (a stamp at a declared union).** `type Key = Json | Str`, `fn key_eq(a: Key, b: Key) -> Bool by eq@auto`,
  `fn key_hash(value: Key) -> Long by hash@auto`: 2 elements; the dump shows branches `is Json` and `is Str`, so
  the stamp splits by declared component. `type Key = Num | Txt | Nul | Str` (the same type, written flat): 3.
  `fn key_eq(a: Json | Str, b: Json | Str) -> Bool by eq@auto` is refused (`fn-by:first-param-not-target`).
- **The back door (section 7).** With `lib.sv`: `export type StrOrInt = Str | Int : Eq<self> by auto` and `main.sv`:
  `import lib.StrOrInt` (never naming it again), `fn same(a: Str | Int, b: Str | Int) -> Bool { return a == b }`
  prints `true false true`; without the import it is refused. A hand-written `fn eq` in the alias's body travels
  the same way and makes `1 == "x"` print `true`; a top-level `fn eq` in `lib` beside the type does not travel with
  `import lib.StrOrInt`. A generic call's `?eq` is filled from the imported function too. Two imports of unions
  over the same arms (`Str | Int` in one module, `Int | Str` in another), each `Eq by auto`, make `a == b`
  ambiguous with the remedy `eq@lib(...)`.
- **The `(*, *)` expansion (both backends).** `part_cmp(Json, Json)`, `(Str, Str)`, `(Json, Str)` (-1) and `(Str,
  Json)` (1), and `key_cmp` as 16 hand-written cells `when a { is Num { when b { is Num { part_cmp(a, b) } … } … }
  … }` gives `-1 1 0 -1 1 0` for `(Num, Txt)`, `(Txt, Num)`, `(Txt, Txt)`, `(Nul, Str)`, `(Str, Nul)`, `(Str,
  Str)`: each `Json` arm reaches `part_cmp(Json, …)` because it is an arm of `Json`.

## 11. Parked design (not built by this work)

Everything in this section is design from `UNION_DISPATCH.md` and `SUB_UNION_DISPATCH.md` that this work does not
build and does not contradict. It is copied here so those files can be deleted; it becomes ROADMAP.md items when
this file retires. **Reading notes.** Section numbers inside the copied text (for example "section 7", "10.1",
"D21") refer to `UNION_DISPATCH.md` as it was, and are kept so the text stays as written; they do not refer to
this file. Where the copied text speaks of dispatching over every combination of arms, of stamped dispatch
functions, or of the common-type `eq` family, those parts were **rejected** (section 12); `over` replaces them.
Where it speaks of groups by common type, this work compares arms exactly as they are.

### 11.1 The earlier design's decisions (was UNION_DISPATCH.md section 2)

*Status: the union-type, qualifier, promotion and compile-time-function decisions are parked; the ones about
dispatch (D21, D20), `std`'s `eq` family and operators on named unions were superseded by sections 4 to 8.*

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
  their own." Explicit re-typing is allowed (`s := Shape`).
- **Sub-union dispatch is deferred** (2026-11-28): reaching `f(Json)` from a `Json | Str` by dispatching
  over the largest sub-unions some candidate takes whole ("parts"), and grouping a union comparison the
  same way, are written up in [SUB_UNION_DISPATCH.md](SUB_UNION_DISPATCH.md) and are not this piece:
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
  something only available at compile time" (as Zig marks constructs, not functions). `std.core.auto`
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
  None)` always `true`; `std.core.result`'s `eq` over `Ok T | Err S` (the user's sketch). A union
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

### 11.2 Common types and groups (was UNION_DISPATCH.md section 3)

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

### 11.3 Tags (was UNION_DISPATCH.md section 4)

*Status: parked.*

`provenance qualifier Ok<T> for T !canbe Err` declares `Ok` and `Err` **incompatible**, in both
directions (writing it on one side is enough). The clause follows the subject (`for T`), so it is told
apart from a generic bound (`K !canbe Mut`) by position; it names provenance qualifiers only; a
qualifier's own file declares it. An incompatible pair:

- **never stacks** (`Ok Err Int` is refused at the type; `ok<T>` at `T = Err Str` gives the payload `Ok
  (Err Str)`, not a stack);
- **has no common type** (section 3), so std's structural functions keep `Ok 1` and `Err 1` apart.

Nothing else: tags never steer dispatch or conversions. std declares `Ok`, `Err` and `Errs` mutually
incompatible (`std.core.result`); `Emitted` needs nothing (`Finished` is a struct); `Thrown`, `Other`,
`Authenticated`, `EnvironmentId`, `Ordered`, `ShardKeyOrdered` and `Dedicated` stay compatible. This
amends `[qual-subject]`'s "Composes without `with`" bullet for declared pairs.

### 11.4 Promotion at calls (was UNION_DISPATCH.md section 5)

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

### 11.5 Union types and conversions (was UNION_DISPATCH.md section 6)

*Status: parked. Its mentions of dispatch ("the call is dispatched over the arms instead") read as today's
`[call-union-arms]` or an explicit `over`; the conversion, collapse, re-typing and type-variable binding rules
are unchanged.*

#### 6.1 Subtyping

`U <: V` iff every arm of `U` is a subtype of some arm of `V` (D1); a non-union type is a one-arm union.
Arm subtyping is the existing relation (dropping droppable qualifiers, tags included; widening roots; a
literal into its base; `None` into an optional), with one refinement: each arm of `U` has a **unique
most specific** accepting arm in `V` (6.4). (This makes subtyping non-transitive in a corner, `P Q Str
<: P Str <: P Str | Q Str` while `P Q Str` into `P Str | Q Str` is ambiguous: the cost of never
guessing an arm.)

#### 6.2 Named unions

Unchanged, and structural: `type S = A | B` names the union `A | B` (`[type-alias]`), and may declare
functions in a body (`[type-union-body]`); inside another union it contributes its arms
(`[op-elvis-last]`), so `Json?` is `Json`'s six arms and `None`. Its functions are found as today, by the
arm set; a call over a union that holds those arms and more dispatches arm by arm (reaching them from
a wider union is SUB_UNION_DISPATCH.md).
A type that needs an identity of its own is a struct wrapping the union.

#### 6.3 Where a union may collapse

A **collapse** is a conversion of a union that sends two of its arms into one arm of the target
(`NonEmpty Str | Str` into `Str`; `Ok Int | Err Int` into `Int`).

- **Allowed where the user writes the target type for the value:** a `let`/`const` annotation, an
  assignment to a local with a written type, a `return` against the declared return type (a lambda's
  return against its written or expected return type), a field of a written type (a struct literal's
  field, an assignment to a typed field), a default, and a re-typing (6.5). A branch value (`if`,
  `when`, `?:`) under such a type collapses **at the join**: the join is computed as today and then
  converted.
- **Never at a call** (an argument against a parameter, `throw`'s included): the call is dispatched
  over the arms instead (section 7). A single value still drops its qualifiers into a parameter (`Err
  Int` passes to `f(Int)`).
- **Refused where a function value is fitted** (a function passed by name, an implicit fill, a lambda's
  parameter): there is no call to dispatch.
- **Literal unions keep collapsing** everywhere, as `[type-literal]` says today (their arms share one
  runtime arm).

A conversion that is not a collapse (each arm into an arm of its own: `Str | Int` into `Int | Str`,
`NonEmpty Str | Positive Int` into `Str | Int`, `Ok Int | None` into `Int?`) is allowed everywhere.

#### 6.4 Converting a value

A converted value goes into its **most specific accepting arm**, the accepting arm every other
accepting arm is a supertype of. `NonEmpty Str` into `NonEmpty Str | Str` goes into the `NonEmpty Str`
arm (today it goes into the `Str` arm, or is the error "matches multiple arms", ROADMAP §0cf); `A B Str`
into `A Str | B Str` has no unique arm, so no conversion. `[qual-arm-infer]` is unchanged: it applies
only where no arm accepts the value by subtyping.

**The conversion is computed in core**: the checker records, for each converted value, the **arm map**
(each source arm's target arm, by 6.4's rule, tags included) as a conversion step (`ConvertStep::Rewrap`
carrying the map, and a `Collapse` step for a collapse into a non-union), under `[ir-coerce]`; each
backend spells the map (`[rs-union-convert]`, `[kt-union-convert]`). This fixes ROADMAP §0cf (a collapse
into `Int` passed the union through; a re-wrap matched arms with tags erased). A conversion copies one
value. It is done for a value passed, returned or bound, and refused (with its own id) for a place (a
`Mut` union, a borrowed union, a locator's answer), for a union inside a type argument, for a linear or
non-copyable arm at a kept parameter (Rust would clone; a copyable arm re-wraps, fixing the rustc
failure ROADMAP §0cf records), and at a kept parameter whose root reaches the result.

#### 6.5 Re-typing

`:=` re-types a local (`[qual-retype]`) and `(e: T)` re-types an expression; a union type there is
parenthesised (`(e: (Int | Str))`). Both may collapse (6.3) and reorder: `s := Shape` re-types `s: "a" |
Int` to the named union `Shape`; `takes((r: Int))` collapses `r: Ok Int | Err Int` instead of
dispatching. A later write to a collapsed local is at its new type. A re-typing that collapses or
reorders a `Mut` or borrowed union is refused (a place cannot be re-wrapped). This retires
`qual-retype:union-base`, `:arms-merge` and `:base-mismatch` for values, and amends `[qual-retype]`'s
"at run time: nothing".

#### 6.6 Binding type variables

A type variable several parameters mention **bare** (`eq<T>(a: T, b: T)`) binds, in this order:

1. **from an invariant position**, if one mentions it (`List<T>`, `Ok T` inside a union, a fn
   parameter's type): that fixes `T` exactly, and every bare argument must then convert into it
   (`add(list, narrowed)` binds `T` from `list` and converts `narrowed`);
2. otherwise to the **first argument's type, in parameter order, that every other bare argument
   converts into** at a call (no collapse; D2, D3; parameter order, so a named argument does not change
   it). "Converts" includes `[qual-arm-infer]`'s wrapping. If none does, it binds by promotion (section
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

#### 6.7 Inside type arguments

Unchanged (D6): type arguments are invariant (the variance DECISION stays open, ROADMAP §7); a read-only
container's element roots widen (`[var-local-widen]`); a union inside a type argument fits only the same
spelling until the representation item.

### 11.6 Compile-time function forms (was UNION_DISPATCH.md section 8)

*Status: parked, except that `Union.name: Str?` (8.4) is adopted (section 8). The callable generic over a kind
and spliced parameter lists were not adopted; the `std.core.auto` templates stay templates.*

#### 8.1 Three forms

| declared as | is | resolves names |
|---|---|---|
| `comptime fn cmp<T is Struct>(…)`, or with a compile-time typed parameter (`comptime fn plain(test: Test, …)`, `[test-kind]`) | a **template**: only at compile time, stamped at a `by` (or a compile-time call inside another template, or per `test` block); never a call candidate | at the stamping site (`[comptime-hygiene]`: `name@[site]`) |
| `fn eq<T is Union>(…)` | a **callable generic over a kind**, stamped per type arguments at each call and implicit fill | where it is written |
| `fn reading_columns()` with `[…]` in its body | an **ordinary function**, its brackets expanded once where it is declared | where it is written |

`comptime fn` always means "only available at compile time", as `comptime struct` and `comptime type`
(std's `Field`, `Union`, `Kind`) do. A `comptime fn` with neither a kind bound nor a compile-time typed
parameter (today's "expanded in place" form) becomes a plain `fn`; every such declaration in the
repository is rewritten (no compatibility). Bracketed constructs (`[for]`, `[if]`, `[when]`, splices)
become legal in any function body; a bracket whose root is not known where it is expanded is an error at
the bracket. This amends `[comptime-bound]`, `[comptime-generic-fn]` ("any `<…>` that is not a kind bound
is an ordinary generics list"), `[comptime-inline]` (`name@[site]` only in templates; the `site-in-place`
and `outside-compfn` diagnostics), `[comptime-call]`, `[comptime-instantiate]` and `[implicit-fn-only]`.

#### 8.2 Callable generics over a kind

- **They resolve where they are written**, as any function does, and are **stamped in their own
  module**: `eq@basic` names the stamp. What they cannot see comes in through **implicit parameters**,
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

#### 8.3 Spliced parameter lists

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

#### 8.4 What compile-time code knows about unions

The `Union` kind (`std.core.comptime`) gains `name: Str?`, `None` for an anonymous union (today `name:
Str`, documented as "a named union type"); `T is Union` matches both. `T.common_type_groups` lists the
groups (section 3), each with its `arms` and its `common_type`; arm binders gain `[if
x.has_common_type(y)]` and `[x.common_type(y)]`; a value converts to the common type implicitly at the
call of the common type's function (an explicit `as!` if a need appears). Inside `refuse!`, `${T.name}`
is read under an `[if T.name !is None]` that narrows it. `name` is the alias the union was spelled with
where the template or generic was reached (`by auto` in `Json`'s body sees `"Json"`); a union written out
has `None`. It is for messages and generated text: two spellings of one union type are one type.

### 11.7 Not in this work (was UNION_DISPATCH.md section 13)

- **The union representation**: one layout per union type, so `List<A | B>` and `List<B | A>` are one
  type (a canonical runtime arm order; a state qualifier making a runtime arm only for same-base
  duplicates, keeping `Sorted`/`Heap` claims; untagged variable arms in generic code; the wire codecs). "We can tackle it next, after this first piece is in."
- **Nested optionals in generic code**: `T?` at an optional `T` stays flat at the boundary, as today;
  inside generic code it must be two levels (a loop over `remove_last(xs) ?: break` at `T = Int?` must
  not stop at a stored `None`), which Rust does and Kotlin does not (`list.sv:326`). The boundary, the
  Kotlin encoding (depth-indexed sentinels) and the Kotlin hosts answering a `T?` are that item's design.
  "That example illustrates nicely why we need the sentinel value. We should keep it somewhere in the
  docs."
- **Imports changing what an operator means**: an attached function travels by import, so `"${mk()}"`
  uses a named union's own `to_str` only where its type is imported (verified).
- **Excluding non-transitive equality by construction** (already in ROADMAP).

### 11.8 The copying of a sub-union (was UNION_DISPATCH.md section 14, second item)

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

### 11.9 What the Rust conversion costs (was SUB_UNION_DISPATCH.md section 4)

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

## 12. Rejected designs, and why

Each was designed, reviewed or tried during this work, and decided against by the user (2026-11-27 to 2026-11-29)
or by the reviews. They are listed so they are not reopened by accident.

| Design | Why not |
|---|---|
| **Automatic dispatch over every combination of several union operands** (`UNION_DISPATCH.md` D21, 7.2) | The user wants control of the grouping; `over` carves explicitly. A generic that takes the union whole still wins in automatic dispatch, so the shadowing problem (section 2) returns |
| **Dispatch stamped as real functions** (D20, 7.3) | The expansion is an ordinary `when` chain; no new function kind, memo or implicit-resolution path |
| **Dispatch as a synthetic candidate in the overload pool** (a candidate `f(x: <the argument's union>)` ranked beside the real ones) | With a bare generic in scope every arm resolves, so the candidate always exists and always outranks the generic; a bare `T` could then never bind a union (`wrap<T>(x: T) -> List<T>` on `A \| B` would give `List<A> \| List<B>` instead of `List<A \| B>`). Options to limit it (only when an arm reaches something more specific; per-arm comparison) change every program with a catch-all generic |
| **Automatic "parts"**: dispatching first over the largest sub-unions some candidate takes whole (`SUB_UNION_DISPATCH.md` section 2), and grouping a union comparison the same way | The user chose to give the grouping, not infer it: the groups depend on which functions are visible, and overlapping parts are an error. (The Rust conversion cost first cited, 11.9, has since been removed, 11.8; the other reasons stand.) |
| **A std `eq`/`hash` for any union grouped by common type; `eq<T is Union>`; the pair `eq<T, S>(a: T, b: T \| ...S)` and `None` functions; `eq_union`/`hash_union`; the fixed two-to-five-arm `eq<T, S>(…)` family** (`UNION_DISPATCH.md` 9.1, 10, 14) | Unions are opt-in: a user who wants `Set<Json \| Str>` stamps or writes an identity under another name. `std.core.union` holds only the optional's `eq`/`hash` |
| **Named unions as the home of their own operators**, and nominal named unions (revisions 7 to 9 of the earlier design) | The named-union carve-out is a back door (section 7); named unions stay structural and a type that needs identity is a struct wrapping the union |
| **Per-arm identity by declared position** for `eq`/`hash` | `Str \| Int` and `Int \| Str` are one type; `eq` and `hash` identify an arm by its type, and `cmp` orders by the position spelled at the stamp site (section 8) |
| **Stamps that split by declared component** (today's behavior at `Json \| Str`) | The same type then stamps two ways by spelling; stamps flatten, and `over` carves explicitly |
| **Refusing `cmp` over unions, or sorting arms by type name** | The first removes a working feature (`Ordered<self> by auto` on declared unions) and the second reorders existing results; the stamp-site order keeps both |
| **`over` on operators** | Deferred; an operator's own precedence would decide what `over` binds to. (The function-value form, deferred with it at first, is now decided: section 6, package 10.) |
| **Expanding `over` into nested `when`s over subjects** (plan revision 1) | A nested `when` consumes arms in order and cannot test one subject again once narrowed, so it cannot build `(Json, Json) \| (*, *)`; the ordered chain of leaves can |
| **`over` with `,` as the divider** | `g(f(u) over A, B)` is ambiguous in an argument list; `\|` (with tuples in parentheses) is not |
| **A mask of arm indices for a hole test** | Indices address the declared representation, not the operand's current (possibly narrowed) type; the hole test carries arm types |
| **Inferring the position count from the callee's parameters** | The user's rule: only union-kind arguments after lowering are positions |

---

# Part B: the implementation plan (revision 9)

*Written 2026-11-29 to AGENTS.md's "Large changes: plan, review, then build", reviewed by an independent reviewer
in three rounds (section 22), then changed by the user's decisions of section 24, then reviewed in rounds 4 and 5
(2026-12-02, section 22). "To verify" marks a claim
the package checks before building on it. Section numbers inside this part refer to this file.*

## 13. Scope, starting state, preconditions

**What is built**: the `over` expression and what it needs, with named part lists (`over Key = Json | *`) and the
function-value shorthand; warnings for possible infinite recursion (package 11); the three defects the experiments found; the
per-arm placement rule for operators on unions; order-independent arm identity in `std.core.auto`'s union
templates, with stamping at an anonymous union. **What is not**: automatic every-combination dispatch of
several union operands, promotion at calls, dispatch stamped as functions, `T.common_type_groups`, the
callable generic `eq<T is Union>`, anything in `std.core.union` but the optional's `eq`/`hash`, the
`over` on operators or on a `?.` chain, the function-value shorthand outside a call argument, named/default/implicit arguments written
at an `over` call, part lists with type variables, widening `Span::COPY_ARMS`. The earlier working documents (UNION_DISPATCH.md, UNION_DISPATCH2.md, SUB_UNION_DISPATCH.md) are **replaced** by this file, where
they conflict (their decisions are in sections 4 to 12); they are deleted.

**Preconditions.**
- **The tree (2026-12-02).** The other agent's lent-form work has landed (up to commit 74848efa), so nothing is
  staged. What is uncommitted and touches this work is that agent's **superseded union draft**: the untracked
  `docs/language/Unions.md`, link edits in six `docs/language` pages (`Data-and-Types.md`, `Dumps.md`,
  `Functions.md`, `Generics-and-Aliases.md`, `Implicit-Parameters.md`, `The-IR.md`, all pointing at
  `Unions.md#calling-a-function-with-a-union`), and the untracked `UNION_DISPATCH.md`, `UNION_DISPATCH2.md`,
  `SUB_UNION_DISPATCH.md`. Because of the draft, the suite is red in exactly two docs tests
  (`the_wiki_is_current_when_present`, `every_language_page_is_indexed`: `Unions.md` is not in `README.md`'s
  index). **Package 0 takes the draft as its input** and stages it, and deletes the three earlier working documents (the
  user's OK, 2026-12-02, section 24 item 13; it is the one package allowed to commit files it did not write). Every package starts with `git status` and stages explicit
  paths only, never `demo/`, `.vscode/`, `DATA_STACKS.md`, `SLICES.md`, `PROJ_TODO.md` or `tmp-clean.log`. Package
  0 deletes the earlier documents and sweeps the ROADMAP references to them then (§0cf, lines ~631 to 634, and
  ~5376), not at package 10.
- `target/debug/salvo` used for the experiments may trail the tree; each package re-runs its repro on a fresh
  `cargo build`. After any std `.sv` edit: `touch crates/salvo-cli/src/analysis.rs` then `cargo build` (the
  embedded std is otherwise stale; COMPLETED.md gotchas), and for host files the `salvo platform generate`
  follow-up chain.
- The baseline suite is green **at package 0's exit** (`cargo nextest run --no-fail-fast`, warm, once): the two
  docs tests turn green with the rewritten `Unions.md` indexed and the wiki regenerated.
- `tmp/` is emptied by the other agent after its commits; package repros live in `notes/<package>.md`
  (gitignored), not in `tmp/`.

## 14. Decisions this plan builds (traceability)

| Decision (section 4 of this file) | Built by |
|---|---|
| Operators on a union only in a file where every arm is defined; rule 1 base type, rule 2 type-variable-built base with the file's qualifier; `Ok List<T>` gets its home from `Ok` | union-placement-rule |
| `None` is neutral; only an operator taking nothing but `None` has no home but `std.core.union` | union-placement-rule |
| `by auto` on a union with foreign arms is refused; a custom identity is stamped under another name | union-placement-rule |
| `std.core.union` is the only exempt module; it holds `eq<T>(T?, T?)` and `hash<T>(T?)`; unions are opt-in | union-placement-rule |
| Arm by arm: `eq`/`hash` identify an arm by its type; a comptime function sees a union in the spelled order (`cmp` uses it), named or anonymous; one stamped declaration spelling a union type twice must spell it alike (`fn-by:union-order`); stamps flatten; `Union.name: Str?`; stamps at anonymous unions | arm-identity-and-anonymous-stamps |
| The recursion defect: no resolution rule; warnings for possible infinite recursion in ordinary and stamped functions: own values, cycles, unconditional recursion (Q11) | recursion-warnings |
| `@`-scoped callees in the call form, `f@module(u) over …` and `m@Effect(u) over …` (Q4) | over-syntax, over-checker |
| A namespaced callee, `Geo.area(s) over …` and `Geo.area over …` (Q6) | over-checker, over-fn-values |
| No message send through `over`, `call-over:send` (Q7) | over-checker, over-fn-values |
| `over`; `\|` alternatives; per-position tuples; a bare type for every position | over-syntax, over-checker |
| `*` takes arms exactly as they are; unparenthesized the diagonal, `(*, *)` every pair; explicit alternatives claim first and may not overlap, `*` alternatives take what is left in written order | over-checker |
| Positions are the union-kind arguments after lowering, receiver first; generics count unless kind-bounded away from unions | over-checker |
| `else { EXPR }`; an error when nothing is unclaimed; an alternative claiming nothing is an error | over-syntax, over-checker |
| No named/default/implicit arguments written at an `over` call; variadic: unparenthesized only | over-checker |
| `over` ends a whole expression; last call of the chain; no operator expressions; multi-line in parentheses | over-syntax |
| The function-value shorthand at a call argument (`f over P`), typed by its slot; `f` a function name; the by-name difference documented | over-fn-values |
| A named part list `over Key = Json \| *` with the rules of section 6 | over-named-parts |
| Docs first: `Unions.md` and its neighbours are rewritten to the new direction as the first step | docs-first |
| `when` multi-arm `is` with `None`; Kotlin narrowing to `Str?`; `Json?` pair equality; tests for sub-union arm dispatch | when-none-arms, nullable-narrowing-kotlin, optional-pair-equality |
| Resolved before this work: the Rust narrowing clone (commit 880f5daf) and the generic union lend (the lent form); section 11.8 | none |

## 15. Design of the expansion

An `over` call is not turned into nested `when`s over subjects (a nested `when` consumes arms sequentially,
cannot test one subject again once narrowed, and cannot emit a call whose selection spans several earlier
branches). It becomes **an ordered chain of leaves**, the existing subject-less `when { cond { … } … else { … }
}` form `[when-condition]`, each head a conjunction of arm-set tests, first match wins:

```
{                                         // only if some subject is not a place
    let __o1 = <subject 1>               // each computed subject, bound once, in written order
    when {
        <s1 in {..} && s2 in {..}> { <call copy 1> }     // leaf 1: each test an `is` with a hole
        <s1 in {..} && s2 in {..}> { <call copy 2> }     // leaf 2
        else { <the user's else block, or a trap when no cell is unclaimed> }
    }
}
```

**Grid.** Positions `P1..Pk` (the union-kind operands, section 16 step 1) each have the runtime arms of their
type `A_i` (declared representation, `None` an arm). A cell is one arm per position. A position whose operand
is opaque (an unbounded type variable, `Any`) has the single arm "the value as it is" and is **not tested**.

**Leaves, in chain order.**
1. *Explicit alternatives* (no `*`) in written order: the rectangle `S_1 x … x S_k`, `S_i` the arms of `A_i`
   that fit the listed type (`arm_matches_among`, as `is` does). A cell already in an earlier explicit
   alternative is `call-over:overlap`, naming the cell. A listed type matching no arm is `call-over:no-such-arm`.
2. *Alternatives containing `*`*, in written order. A typed position selects its `S_i`; a `*` position
   contributes **one leaf per arm** (the arms exactly as they are, no grouping). The unparenthesized `*` is
   the diagonal: one leaf per arm that every position holds identically (`Ty` equality); an arm some position lacks makes no leaf
   (its cells stay unclaimed), and an opaque position has no diagonal, so an unparenthesized `*` over one is
   `call-over:no-diagonal`. `(*, *)` is every
   arm pair. A leaf whose rectangle is already wholly claimed is dropped; a leaf partly claimed is kept at its
   **whole rectangle** (earlier leaves are earlier in the chain, so the claimed cells never reach it) and its
   call is typed at that rectangle. An alternative none of whose leaves survives is `call-over:dead-alternative`.
3. *Unclaimed cells* (the grid minus the union of all leaves): none and no `else` is fine; some and no `else`
   is `call-over:unclaimed` (up to five cells named); none and an `else` is `call-over:dead-else`; some and an `else`:
   the `else` block, **once**, as the chain's `else`. With no unclaimed cell and no `else`, the chain's `else`
   is a trap (`unreachable`, the IR's dead-else, `[ir-switch]`), never emitted code that can run.

**Keys.** Every synthesized node takes **the call's own numbered span** (so it has a real node id: an
unnumbered span trips `Checker::key`'s debug assertion) with copy marks, and no two synthesized nodes share a
key. Leaf `j` (numbered from `copies_used_in(operands, copy) + 1`, so a dispatch inside an operand keeps its own
numbers; in chain order): the call copy and everything inside it at copy `j`
(`Span::in_copy(j)`); the head's nodes one level deeper, at copy `(j, p)`: the test for the `p`-th tested
position, its subject clone included (`p` from 1; the subject expression is the operand marked `(j, p)`
throughout), and the `&&` nodes joining the tests at `(j, k + p)`, `k` the number of tested positions. The
head's subject read and the call's operand read are therefore never one key, and every leaf's facts are its
own. The shell (`WhenCond`) is the `Over` node's own span at copy 0 (its type is the node's, as `call_arms`
does for its `when`). The computed-subject `let`s take the operand's span at copy 0 with a generated name that
includes the position (`__over<start>x<end>f<file>e<expn>p<pos>`, so `f(g(), h())` cannot clash). The `else`
block is the written block itself at copy 0, checked once through the expansion: the written `Over` node's
children are walked by the pre-check passes only, and by no post-check pass (the written `call` is never
checked as a call; its operands are checked once, as written). Heads sit two levels below the `over`'s own
copy depth, so an `over` whose copy depth exceeds 3 (`Span::COPY_DEPTH` is 5) is `call-over:too-deep`.

**Each leaf's call** is checked as an ordinary call at the types its head narrows to (`no_dispatch` set so
`[call-union-arms]` does not re-dispatch it); a leaf that does not resolve is one `call-over:no-call` naming the
cell. The chain's type is the join of the leaves' and the `else`'s `[when-value]`; the trap `else` is `Never`
and drops out. **Budget**: `first + leaves - 1` <= `Span::COPY_ARMS` (63; the `else` is copy 0), else `call-over:too-many-cells`
(transitional item 2): `(*, *)` over two unions of eight arms is 64 leaves and is refused. The head numbers `p` and
`k + p` must stay <= 63 too, so `2k - 1 > 63` tested positions is `call-over:too-many-subjects`. An `over` inside an
operand or an `else` numbers its own copies past this one's (`copies_used_in` reads `over_plans`).

**Narrowing.** A hole test gives **then-narrows only, never else-narrows** (its case in `analyze_bool` says so),
so a leaf's call is typed at its **whole rectangle** whatever the number of tested positions (`&&` has none
either), the written `else` block sees the subjects un-narrowed (it covers cells any leaf may have left), and
after the chain narrowing is what `check_if` joins: `f(u) over Json else { return }` leaves `u` narrowed to the
`Json` arms, as `if u is Json { … } else { return }` would. **The same place at two positions** (`f(u, u)`) is
`call-over:same-subject` in this iteration (the second test would see the first's narrowing); bind a copy first. The
trap `else` is `Expr::Unreachable` at the call's span, and a test shows it draws no dead-code warning.

**Tests.** `Expr::Is` gains `hole: Option<ArmHole>`, with a new `ArmHole::Over { leaf: u8, pos: u8 }` (never
parsed; `check` is empty then, as for the lowered `when`s' heads), so every walker that handles `Expr::Is`
handles it. The exact arms of a hole test are **types, not indices**: a `Vec<Ty>`, the arms of the operand's type
at the call, held by the checker while it builds the plan and matched by `Ty` identity as `CheckPat { exact }`
does for `ArmHole::Arm`. `is_info` is split so it takes a ready `CheckPat`, and `analyze_bool` (which matches
only `Expr::Is` and treats anything else as a plain expression) gets the hole case. Once checked, the test is
recorded like any `is` (`tests[key]` = `Test::Arms(UnionTest)`, whose indices are whatever `union_test_for`
computes against the declared representation, literal unions included), so the IR builder and the emitters read
facts and need no arm list. A test whose arms include `None` and others is what package 1's `OrNone` lowers.

**Evaluation order.** Subjects are read in written order, once. Three rules, all `call-over:order` when broken, naming
what to bind first. (1) A subject is **tested in place** exactly when `dispatch_binds` is false and `place_of` is
`Some`, narrowable and rooted at a local (the head otherwise narrows nothing and the leaf call would be typed at
the wide union); any other subject is **computed** and bound by a `let` before the chain. (2) A computed subject
must be operand 0 (as `dispatch_keeps_order` requires today: `i == 0` when it binds), so no read can precede it;
`f(u, g())` with `g()` a subject is refused, not reordered. (3) Every non-subject operand that precedes a subject
must be inert (a place or a literal). A computed operand after the last subject is evaluated in the leaf call,
after the tests, as written.

**Worked examples** (all must be acceptance cases of package 7). With `a`, `b: Json | Str`, `Json` three arms
`Num Txt Nul`, so `A = [Num, Txt, Nul, Str]` for each:
- `f(a, b) over Json | Str else { v }`: leaves `Json,Json` (one call at `(Json, Json)`) and `Str,Str`; the
  `else` covers the six cross-part cells (`Json` x `Str` and `Str` x `Json`, three arms each way); two calls and
  the `else` block.
- `f(a, b) over (Json, Json) | (*, *)`: leaf 1 `Json,Json`; then the 16 arm pairs, 9 dropped (claimed), 7 kept:
  `(Num,Str) (Txt,Str) (Nul,Str) (Str,Num) (Str,Txt) (Str,Nul) (Str,Str)`; 8 calls.
- `f(a, b) over (Json, *) | (*, Json) | (Str, Str)`: explicit first: `Str,Str`; then `(Json, *)`: leaves
  `Json x {Num}`, `{Txt}`, `{Nul}`, `{Str}` (4); then `(*, Json)`: `{Num}xJson`, `{Txt}xJson`, `{Nul}xJson`
  dropped (wholly claimed), `{Str}xJson` kept; 6 calls, none unclaimed.
- `f(a, b) over (*, *)`: 16 calls (the hand expansion of section 10).
- `pad(u, 2) over Int | Str`: one position (`2` is not a union); leaves `Int`, `Str`.
- `f(a, b) over Json | *` with no `else`: `Json,Json`, then the diagonal of the rest (`Str,Str`); cross cells
  unclaimed: `call-over:unclaimed`.

## 16. Code map (verified by grep; line numbers drift, the names are the anchors)

**Syntax**
- `crates/salvo-syntax/src/parser.rs`: `parse_expr` (6698: lambda first, `parse_binary(0)`, the line-leading
  postfix loop, then the `: retype` postfix), `parse_binary`/`parse_binary_from` (7061/7068),
  `parse_postfix_from` (7690), `parse_when` (9540), `parse_is_tests` (~7287), `parse_is_check_refs` (7351; it
  accepts a trailing binding, which `over` must not), `parse_type_ref` (5035), `continues_line` (693),
  `binary_leads_line` (~712). `|` (`TokenKind::Pipe`, lexer.rs:630) appears only in types and `is` heads.
- `ast.rs`: `Expr::Call { callee, type_args, args, named, span }` (2430), `Expr::Is` (2478), `Expr::When`
  (2610), `Expr::WhenCond { branches, else_block, span }`, `WhenBranch` (3048), `ArmHole` (3041).
- `desugar.rs`: `dispatch_operands` (2228; a call whose callee is an `Ident` or an ungrouped `Field`),
  `dispatch_keeps_order`, `dispatch_binds`, `dispatch_when` (2300); `span.rs`: `COPY_ARMS = 63`,
  `COPY_DEPTH = 5`, `in_copy`.
- Expression walkers (each needs the new variant; compile-enforced where the match is exhaustive): check.rs,
  lends.rs, print.rs, desugar.rs, ast.rs, comptime.rs, visit.rs, visit_mut.rs, reach.rs, names/values.rs,
  ir/build/body.rs, ir/build/body/exprs.rs, deduce.rs, case.rs (191), `crates/salvo-cli/src/lsp.rs` (2979),
  `lsp/actions.rs` (237), `positions.rs` (504, `Expr::Lambda`), tests `parser_tests.rs`, `print_tests.rs`;
  `fmt.rs` goes through `print.rs`; the TextMate generator (`salvo lang tm-grammar`) is a separate list.

**Checker and consumers**
- `check.rs`: `check_dispatching` (39293), `dispatch_try` (39463), `copies_used_in` (39444, reads only
  `call_arms`), `CallArms` (635; `Copy`, read with `.copied()` at exprs.rs:324 and round_trip.rs:674),
  `Checked::call_arms` (1386), `check_when` (38868, sequential consumption: `remaining`, the dead-branch error
  ~39113, `tests[key(branch.span)]` ~39127, `hole_arms` ~39131), `merge_union_tests` (447),
  `union_test_for` (38651), `NodeRun` (4263), `select_among` (45033), `analyze_bool` (37775; matches `Expr::Is`;
  `&&` yields no else-narrows, 37830), `is_info` (38211; builds its pattern from `check`), and the other
  `Expr::Is` walkers at check.rs 25457, 30950, 31273, 31380, 34034, 37532, 37781, 49696, and also 24079, 24185, 34066, 49702 (review round 4), and the IR builder's `is`
  lowering (exprs.rs ~1401).
- `partition.rs`: destructures every `Checked` field at 237, 281, 346, 358, 386 (`keyed_clone`), 392, 411,
  429, 469 (`forget_nodes_in`), 483 (`forget_copies`), 484, 493, 516, 533: a new `over_plans` table is added at
  all of them, and to the forget route.
- IR tests: `ir/nodes.rs` `ArmTest` (913); `ir/build/body/exprs.rs` `arm_test` (3883), `narrowed_ty_of_test`
  (2516), the `is` expression lowering that calls `arm_test` (1401); `ir/check.rs` `positive_arm_test`,
  `held_arms` (773 to 792); `ir/dump.rs` (641, 655); Kotlin `ir_emit/mod.rs` `test_code` (2691 to 2716) and the
  `Some(ArmTest::Arm(i))` matches (1356); Rust `ir_emit/body.rs` `test_code` (~4275; it moved with the lent-form commits) and the matches
  at ~4617 and ~4698.
- Placement: `unique_shape.rs` (`Home`, `StdHomes { basic, array }`, `Ctx::home` over the written syntactic
  `Type` per file, `alias_home`, `check`, `shape_of`; it iterates syntactic items only, so a stamp the checker
  generates later is not seen there); the `by auto` obligation validation in `check.rs` (~7114,
  `obligation_by_*` messages); qualifiers reach their file through `decls.file_of(q.name.span)`.
- Stamping: `lib/std/core/auto.sv` union templates use `x.index` (158, 166, 181, 202, 204); `T.arms` for a
  union is built in `comptime.rs` (to verify: the by-component split of a `Key = Json | Str` stamp comes from
  there, not from the template); `Union.name` is read at comptime.rs 879, 885, 1139, 1153 to 1159, 4503, 4565
  as a `Str` literal; `lib/std/core/comptime.sv:71`; message `fn-by:first-param-not-target` (messages.rs:2004).
- std to move: `eq<T>(a: T?, b: T?, ?eq)` (`lib/std/core/basic.sv:316`), `hash<T>(value: T?, ?hash)`
  (`lib/std/core/compare.sv:191`). `std.core.*` modules are implicitly visible (no registry to edit; to
  verify there is no hard-coded list).
- Item kinds and name scopes for a new declaration (`over Key = …`): `ast.rs` `Item`, `resolve.rs` module scopes
  (the way `effects IO = [...]` aliases, `crate::alias`, are declared, exported and imported; the capitalized
  namespace `[name-casing]`), `names/` (to verify each; the effect alias is the model).
- Test runners: `crates/salvo-core/tests/check_data.rs` asserts every `tests/check/<area>` has an `area!(…)`
  line; run data expected output is `//=` lines inside the `.sv` (`tests/run/README.md`), not separate files;
  parser corpus `crates/salvo-syntax/tests/corpus/*.sv` must parse clean (refusals go in `tests/`).

**Findings the packages start from**
- `when` with `None`: `union_test_for` yields `arms = [Str]`, `match_none = true`; `merge_union_tests` ORs
  both; `arm_test` returns `ArmTest::None` for any `match_none` test and `narrowed_ty_of_test` returns `None`'s
  type; the IR dump shows `arm#0 (none)` and no `Str` arm.
- Section 10 (experiments E1 to E5, K1 to K3, the back door, the `(*, *)` expansion) is the behavior baseline.

## 17. Work packages

Gates are cumulative: a package starts with the tree green at the previous package's exit. Docs and spec edits
land **with the code that changes the rule** (AGENTS.md: no commit of documents on their own).

### 0. docs-first
*Entry*: the plan approved (this section 24 decided; the user's OK for the superseded draft and the earlier
documents is item 13).
*Change*: documents only, **the one docs-only commit of the
plan**, by the user's direction that the rewrite is the first step (AGENTS.md otherwise commits docs with the code
that changes the rule; the user's header note in the earlier design also asked for the docs summary before
anything is built). `docs/language/Unions.md` is rewritten to the new direction, keeping its draft header and
the *(new)* marker on what is not built: "Calling a function with a union" gains `over` (grammar, positions, the
claim rules, `*`, `else`, named part lists, and the function-value shorthand `f over P` at a call argument with
how it differs from passing `f` by name) and loses the every-combination dispatch and "the dispatch is a
function"; "Writing an operator for a union" becomes the per-arm placement rule with `None` neutral and
`std.core.union` as the one exempt module; "Comparing unions" becomes opt-in unions, the by-hand identity with
`over`, and stamps at declared or anonymous unions seen in spelled order and flattened (`fn-by:union-order`).
The sections this plan neither builds nor contradicts (which unions fit where, converting a union, tags that
never meet, promotion at a call, two bare type variables) stay as *(new)* drafts and are listed in ROADMAP.md
with their design (assumption; correct it if they should go). Pointers in `Functions.md`; the by-hand identity
in `Comparison-and-Hashing.md`; the stamp-site rules in `Compile-Time-Functions.md`. No LANGUAGE_SPEC.md rule
changes here (rules land with the code, labels exist only where an implementation can carry them). To verify:
how the existing draft's examples avoid the doc-example check (the fence kind). It also deletes
`UNION_DISPATCH.md`, `UNION_DISPATCH2.md` and `SUB_UNION_DISPATCH.md` (section 24 item 13) and sweeps ROADMAP.md's
references to them (§0cf ~631 to 634, ~5376) to point at this file. *Acceptance*: `salvo docs
--check` and the docs tests green (`Unions.md` added to `README.md`'s index; `cd lib && ../target/debug/salvo docs`
regenerates the wiki, which is never committed); `tools/check-doc-examples.py --code-unchanged` clean; the six
pages' link edits kept where the rewritten `Unions.md` still has the anchor, else repointed. *Exit*: the whole warm
suite green: this is the baseline the later packages start from.

### 1. when-none-arms (with the sub-union arm tests)
*Entry*: package 0 merged (the baseline green). *Change*: `ArmTest::OrNone(Box<ArmTest>)` in `ir/nodes.rs` (the wrapped test is an
`Arm`, `Arms` or `Lit` test, so a head with literal `values` and `None` is covered too, which `arm_test` today
loses to its early `match_none` return); `arm_test` builds it when a test has `match_none` together with arms or
values, and keeps `ArmTest::None` for `match_none` alone (the `is Ok` on `Ok None | Err E` case is unchanged);
`narrowed_ty_of_test` returns the wrapped test's arms plus `None`; update
`ir/check.rs` (`positive_arm_test` and `held_arms` discharge the arms), `ir/dump.rs`, Kotlin and Rust
`test_code` and the `Some(ArmTest::Arm(i))` matches (check each falls through correctly); check the `is`
expression path (`is_test`, exprs.rs ~434, with `arm_test` ~2461; exprs.rs ~1401 is the union==value arm
comparison, check it too) for `x is Str | None` and `x is None | Str` before relying on it. Also adds the
**tests-only** coverage for `show(Json)`/`show(Str)` reached from a `Json | Str` by arm dispatch and its loss
when a bare `show<T>` joins (E1, E2), recording today's behavior with a comment pointing at this plan.
Rule label `[when-union-head]`.
*Acceptance tests*: run data `crates/salvo-cli/tests/run/control/when_union_heads.sv`: `//--- a head of a
type and None` (expected `sn`, `sn`, `i`), `//--- None listed first`, `//--- three arms, two in the head`,
`//--- the same as an is expression`; none of these uses the narrowed value inside the arm (package 2 owns
that). Check data: cases added to the existing `tests/check/when/union_heads.sv` (the narrowed type inside the
arm, `type?(x)` is `Str | None`); `tests/check/overloads/union_arms.sv` and run data
`tests/run/functions/union_arm_dispatch.sv` for E1/E2. An IR-dump golden for the switch.
*Exit*: the programs run on both backends; no golden other than the new ones changes (generated code of every
example and corpus program byte-identical; any existing output that does change was lowered wrongly, because
`arm_test` dropped the arms, and is listed in the notes).

### 2. nullable-narrowing-kotlin
*Entry*: package 1. *Change*: reproduce `if u is Json { return f(u) } return f(u)` with `f(s: Str?)` on Kotlin;
locate the cast in `ir_emit/mod.rs` (the conversion of a narrowed multi-arm value into a nullable parameter; to
verify, with ROADMAP §0cf's neighbouring defects); fix there. Also the use of the narrowed value inside a
package 1 arm (`when x { is Str | None { f(x) } … }`).
*Acceptance*: run data `tests/run/types/union_to_optional.sv`: `//--- the complement of a part into an optional
parameter`, `//--- a part into an optional parameter`, `//--- the narrowed value used in a when arm`, both
backends. *Exit*: green, no unrelated golden changes. If the cause is the Kotlin union wrapper against `T?` as a
representation, stop and write the notes: a language-surface question.

### 3. optional-pair-equality (rescoped by Q14: one bare variable arm takes the arms the others leave)
*Entry*: package 7 merged (it edits `check.rs` too; the first attempt, before Q14, is summarized in section 24 Q14).
*Decided* (the user, Q14 of section 24 and its refinement, 2026-12-03): **the only ambiguity is two or more bare
type variable arms.** In a union parameter with at most one bare variable arm:
- every other arm (concrete, like `Str` or `None`; or structured with variables, like `Box<C>` or `Ok T`) is matched
  first and takes **exactly one** argument arm; if it fits several argument arms, the call is **ambiguous** (an
  error naming the arms, with the remedy: explicit type arguments, or `over`): `T | Box<C>` given `Str | Box<A> |
  Box<B>` (`C = A` or `C = B`), and `Ok T | Err S` given `Ok A | Ok B | Err Str` (**tags do not spread over a union**:
  `Ok T` never binds `T = A | B` from two `Ok` arms);
- the one bare variable arm, if any, takes **every argument arm left**, one or more, as `...T` would: `T?` at `Json?`
  is `T = Num | Txt | Nul`; `T | Str` at `A | B | Str` is `T = A | B`; `T | Box<C>` at `Str | Int | Box<A>` is `C = A`,
  `T = Str | Int`; `Ok T | Err S` at `Ok A | Err Str` is as today.
- With two or more bare variable arms (`T | S`, `T | S | Str`), unchanged: each takes exactly one arm, and `...T`
  names a span.
*Change*:
- `unify_union_arms` (check.rs ~40754, the `[type-union-spread]` split): with at most one bare variable arm, the
  other arms each take one argument arm (several fitting is a new ambiguity error, `type-union-spread:ambiguous`),
  and the bare arm is treated as a spread. **The plain one-arm match is tried first** (Run 1 found that without
  this ordering mixed `Str in xs | Str | None` values change meaning: Kotlin `emit/types/mixed_unions.sv` line 4,
  Rust `emit/types/mixed_args.sv` line 83); the span is the fallback. A non-union argument still binds the variable
  to itself (`eq<T>(T?, T?)` at `Int?` and at `3` as today). Where the concrete arms take every argument arm, the
  binding is as today.
- **Rust**: lend a flat optional union into a multi-arm `T` (Run 1's `rs-opt-borrow:cannot-lend` on `Num | Txt | Nul |
  None` into `Num | Txt | Nul?`): the caller rewraps the flat argument to the nested slot as `[type-union-spread]`'s
  lowering already does for `...T`, through the lent form (`Option<Union3<&Num, &Txt, &Nul>>`), no copy.
- **Meaning change, by design** (record each instance the suite shows, in the package notes and COMPLETED.md): a
  call over a union that today fails to resolve whole and dispatches per arm may now resolve whole to such a generic.
  Probed 2026-12-03: with `f<T>(x: T | Str)`, `f(x: A)`, `f(x: B)` and `u: A | B | Str`, `f(u)` prints `A` today (the
  generic cannot take three arms, so the call dispatches and the `A` arm reaches `f(A)`), and will print `generic`
  (`T = A | B`), as `f(v)` with `v: A | Str` already does. `over` is how a caller carves instead (section 5).
- Spec and docs: `[type-union-spread]` (LANGUAGE_SPEC ~2204, "A bare generic arm captures exactly one arm" gains the
  exception), `docs/language/Generics-and-Aliases.md` (the spread rules list), `Unions.md` ("Comparing unions":
  `Json?` equality and `Set<Json?>` now work through `eq<T>(T?, T?)`/`hash<T>(T?)` when `Json` has `eq`/`hash`);
  ROADMAP §0cf's `pick<?>` entry removed.
*Acceptance*: check data `tests/check/overloads/optional_union.sv` (`j1 == j2` over `Json?` choosing `Json`'s own `eq`;
`eq(j1, j3)`; a generic `?eq` over `Json?`; no `eq` for an arm refused; `T | S` at a three-arm union still refused;
`T | Box<C>` at `Str | Int | Box<A>` binding `C = A, T = Str | Int`, and at `Str | Box<A> | Box<B>` ambiguous; `Ok T
| Err S` at `Ok A | Ok B | Err Str` ambiguous; `f(u)` above resolving to the generic; explicit type arguments
settling each ambiguity) and run data
`tests/run/operators/optional_union_eq.sv` on both backends (the same, plus `Set<Json?>` and `pick(None)` /
`pick(x)` with `show(j: Json?)`, the §0cf repro). *Exit*: green; the meaning changes listed.

### 4. union-placement-rule
*Entry*: packages 1 to 3 merged. *Change*:
- `unique_shape.rs`: a union's home is **per arm**, by this order: an arm with a qualifier whose base mentions a
  type variable has the qualifier's file (`Ok T`, `Ok List<T>`); otherwise the file of the arm's base type (std's
  for builtin and std types); a bare type variable has none; an arm with qualifiers from several files has none;
  **`None` is neutral (user, 2026-11-29): it neither gives nor denies a home, and the only declaration it
  cannot support is an operator taking nothing but `None`, which belongs to `std.core.union`**. Accepted when every arm's home
  is the declaring file. Qualifier files come from `decls.file_of(q.name.span)`; arms that are aliases or named
  unions are resolved recursively with `alias_home`'s depth cap. A union alias is no longer its own home.
  `StdHomes` gains `union` (module `std.core.union`), the single exempt file; `basic` keeps tuples and fn
  types, `array` arrays.
- The `by auto` refusal fires where obligations are validated (`check.rs`, the `obligation_by_*` family), not in
  `unique_shape.rs` (which sees only written items): the arm-home function is shared, exported from
  `unique_shape.rs`. A written `fn eq(a: Key, b: Key) -> Bool by auto` is a written fn and is checked by
  `unique_shape::check` as before.
- std: new `lib/std/core/union.sv`; move `eq<T>(T?, T?)` and `hash<T>(T?)`; fix every selector that named them
  (`rg '@basic|@compare' lib/std crates`); run the full suite once at the first step to list anything that
  prints the old module (`round_trip.rs`, `facts.rs`, snapshots).
- **Existing programs this refuses** (found by grep; each is rewritten or deleted in this package, AGENTS.md
  "rewrite every affected example"): `crates/salvo-cli/tests/run/types/values.sv:96` (`Box<A> | Int`),
  `run/collections/keys_defined_by_implicits.sv:41` (`Circle | Int`), `crates/salvo-core/tests/check/collections/keys.sv:106`
  (`Int | Str`), `check/module_imports/clause_beside_a_same_named_struct.sv:16` (`Str | Int`).
  (`run/implicits/implicit_parameters.sv:279`, `Manual | Imported | None`, stays valid: its arms are the file's
  own and `None` is neutral.) The first step produces the full list from the build's output, not from this
  paragraph.
- Spec and docs: `[op-unique-shape]` D-2/D-5/"Aliases" rewritten with a new label `[union-arm-home]`,
  LANGUAGE_SPEC.md ~2151, the docs pages that name `std.core.basic` as the anonymous unions' home,
  `docs/language/Unions.md` "Not there yet" (imports paragraph) and `Comparison-and-Hashing.md`.
*Acceptance tests*: `tests/check/unique_shape/union_homes.sv`: allowed (all arms the file's own; `Ok T | Err S`
beside the qualifiers' file; `Ok List<T>`; `Ok Json.Number | Err Json.ParseError` in `json.sv`; an optional of
the file's own type, `eq(Json?, Json?)` in `json.sv`); refused (an operator over `None` alone in a user file, `Str | Int`, `StrOrInt` with an `eq` in a user file, `Json | Str`, a bare
variable arm, mixed qualifier homes, `by auto` on `Key = Json | Str`); two-file cases for the import (the back door of section 10:
`a` and `e` programs become the negative controls); `unique_shape_tests.rs` updated and "std has no refusal"
green. *Exit*: generated code of std and every example byte-identical (the rewritten tests differ by design);
`cd lib && ../target/debug/salvo analyze` clean; `salvo docs --check` clean;
`the_checked_in_host_project_is_current` green (regenerate per COMPLETED.md if not).

### 5. arm-identity-and-anonymous-stamps
*Entry*: package 4. *Decided (user, 2026-11-29)*: a comptime function sees a union **in the order spelled at the
stamp site**, whether the stamp is attached to a named union (`type Source = Manual | Imported : Ordered<self>
by auto`) or to an anonymous one (`fn cmp(a: Manual | Imported, b: Manual | Imported) -> Int by auto`); a stamped
declaration that spells the same union type more than once must spell it in the same order with the same arms;
stamps see the **flattened** arms (a named component such as `Json` inside `Key = Json | Str` is expanded in
place, in its own declared order); the non-flattened identity is written by hand with `over`.
*Change*:
- `T.arms` for a union is the flattened arm list in spelled order (`comptime.rs`; to verify where today's
  by-component split arises). `x.index` is thereby the stamp-site position: `cmp` keeps ordering different arms
  by it (the std doc example's results stand), and an
  anonymous stamp orders by its written parameter type.
- `eq` and `hash` stop depending on position: `eq` compares arm identity by type (`Ty` equality), `hash` mixes a
  compile-time constant derived from the arm's type text, so **hash values change** (list every test that
  prints one) and two spellings of one union hash alike.
- The consistency rule, in the `fn-by` validation (`check.rs`, the `fn_by_*` messages): every parameter and
  return position of the stamped declaration that binds the template's union variable must spell the same
  flattened arm sequence as the first, else `fn-by:union-order`, naming both spellings. (Today's check compares
  types, which `A | B` and `B | A` satisfy.)
- **The recursion defect** (section 9, item 4) is package 11's, not this package's: overload resolution in stamps is
  unchanged here, and std's union templates keep resolving an arm call at an arm without its own function to the
  stamp, as today.
- `Union.name: Str?`: `comptime.sv`, every `name` reader in the code map, an optional literal in comptime, docs
  (`Compile-Time-Functions.md`). `fn-by:first-param-not-target` accepts an anonymous union; `name` is the alias
  spelled or `None`.
*Acceptance tests*: run data `tests/run/comptime/union_identity.sv` (both backends): `cmp` stamped at `Manual |
Imported` and at `Imported | Manual` orders opposite ways; the named `Source` unchanged; equal hashes for `Str |
Int` and `Int | Str` stamps; `Key = Json | Str` and the flat spelling give the same set size, 3 (section 10, K3);
an anonymous stamp `fn key_eq(a: Json | Str, b: Json | Str) -> Bool by eq@auto`; check data
`tests/check/comptime/union_name.sv` (`[if T.name !is None]`) and `union_order.sv` (`a` and `b` spelled in
different orders, with different arms, and a mismatched return type, each refused). *Exit*: green; the `salvo
dump` of every `by auto` union in std and examples reviewed (only hash constants differ).

### 11. recursion-warnings (between 5 and 6)
*Entry*: package 5 merged (numbered 11 to keep the other numbers; it
runs between 5 and 6, since it edits `check.rs`, the flow pass and the stamp rendering that 5 and 6 also touch).
The sub-agent is handed this section, section 9 item 4, and section 24 items 10, 11 and Q12's answer, with sections
15 and 16. *Change*: warnings for possible infinite recursion, in ordinary and stamped functions alike (the user,
Q11: all three detectors, "We already have flow and deadlock analysis in the compiler, so it shouldn't be too much
work"). No resolution rule: no candidate is dropped. Labels: `[fn-recursion-same]` (a), `[fn-recursion-cycle]`
(b), `[fn-recursion-always]` (c), each a LANGUAGE_SPEC.md rule with its own warning id.
- **What "the function itself" is.** A call whose resolved callee is the enclosing declaration (`Callee::Fn {
  decl }`, check.rs ~709, compared with `own_fn`, ~4621, set ~5628), or an implicit fill of a call with it
  (`implicit_args`, ~1700). Sends, effect-member calls and spawns are never "the function itself" (separate callee
  kinds). An `iter fn`'s self-call builds a lazy iterator and is excluded from all three detectors.
- **What "with its own values" means** (the user, Q12 of section 24, option (2); it governs (a) and (b), and (c)
  is unchanged): the call is provably in the same state, so every argument is the same parameter **in the same
  position** (an `Ident` resolving to it, narrowed or not; for (b), the cycle maps each position back to itself),
  **no argument's type carries `Mut`** (pass modes are recorded only after the body is checked, `param_mode::record`;
  for a parameter passed back in its own position the two readings agree), and the functions involved have an
  **empty effective effect list** (`Checked::effects_taken`, check.rs ~1543: the written list, or, with none
  written, what the function inherits from its fn-typed parameters and spreads; an effect variable `[E]` is not
  empty). A **fn-typed argument** (or an implicit fn parameter forwarded to the call) **counts like a `Mut` one** (the user,
  Q13): a lambda may carry mutable captured state, so `loop_until(f)` passing its own `f` back is silent. So `drain(xs: Mut List<Int>)`, `repl() [Console]` and `gcd(b, a)` do not warn, and
  every stamp case does (stamps are `[]` and pass their parameters in place). A function with no parameters and no
  effects calling itself warns.
- **(a) A call with the function's own values** (the checker: a fact about a call; recorded where calls are
  resolved, reported through `warn`, ~5518): `fn f(x: Int) -> Int { if x > 0 { return f(x) } return 0 }` warns; `f(x -
  1)` does not; std's union template's `eq@[site](a, b)` at an arm with no `eq` warns; `same@[site](a, b)` whose `?eq`
  is filled with the stamp warns; a recursive `Tree` by auto (reached on `a.kids`'s elements) does not. Syntactic: a
  parameter through a `let` alias, `copy(a)` or a lambda is not seen. Operator calls and interpolation are calls.
  **A call the checker already knows is unreachable is skipped** (the `diverged` flag, check.rs ~31795; such a call
  can never run, so it cannot recurse; `diverged` is a local of the block walk, reset after the dead-code warning,
  so the package keeps its own "in dead code" state at the call site): this keeps std's four trailing self-calls after a `while true { … return …
  }` loop silent (`lib/std/runtime/streams.sv`: `checkout_in` ~356, `checkout_out` ~372, `read_line` ~495,
  `read_all` ~517).
- **(b) Cycles of such calls** (whole-program, in `program_checks`, check.rs ~3391, beside `deadlock::check`, using
  `deadlock::cycles`, deadlock.rs ~627, made `pub(crate)` and generic over its edge type, since today it is private and
  typed `BTreeMap<String, BTreeMap<String, Edge>>`): an edge `f -> g` for each reachable
  call (or implicit fill) in `f` that reaches `g` with `f`'s own values in Q12's sense, recorded in a new `Checked`
  table added to every `partition.rs` destructure list (~237, ~346, ~484); stamped code is attributed through
  `origin::stamp_of` / `origin::render`, as deadlock.rs ~127 does. A cycle warns once, at its first call in source
  order, naming the cycle (`f -> g -> f`); a cycle cannot pass through std's own bodies (std calls an implicit
  through its local), which (a)'s fill rule covers. This includes two stamps passing a value between them.
- **(c) Unconditional recursion** (the flow pass, `ir/flow.rs`, which owns paths, docs/compiler/Phases.md): every
  path from the function's entry reaches a call to the function itself (an IR `Call` naming `FnRef::Decl` equal to
  `FnDecl.id`), whatever its arguments, before any return or throw, as Rust's `unconditional_recursion` lint (`fn h(x:
  Int) -> Int { return h(x - 1) }` warns; a path that returns, throws or is `Never` without recursing silences it; a
  loop counts as possibly not entering; a call inside a lambda is not on the path). It is a must-analysis (paths
  joined by "and"), so a small walk of its own beside the existing may-state walk. It runs on user modules and
  stamped bodies, and on std only under `cd lib && salvo analyze`; the flow pass's reporting (analyze.rs ~236 builds
  errors only) gains warnings. Reported at the function's name, with a note at each recursive call; no (c) warning
  is given for a function whose recursive calls all already carry an (a) warning.
- **Where a stamp's warning lands.** As a checker diagnostic in a stamp does today (`render_origin`, check.rs
  ~5507): at the field or arm the copy is for, prefixed "in `eq` from `auto` for `U`'s arm `A`: …" ("this call
  reaches `eq` itself with the same values; `A` has no `eq` of its own"). No template-line note (that note is the
  expander's, comptime.rs ~3730; adding one is out of scope).
- **One warning per written call.** Warnings raised in copies (dispatch copies, a loop walked twice, `over` leaves
  later) are keyed by the written call span and reported once, as `copy_warnings` / `[comptime-copy-warn]` do;
  packages 7 and 10 each add an acceptance case (an `over` leaf, a shorthand leaf, reaching the enclosing function:
  one warning).
- **std** is not exempt (unlike the smell warnings gated by `!self.is_std`, check.rs ~31794): with unreachable calls
  skipped, the reviewers found no std hit; `cd lib && ../target/debug/salvo analyze` must stay clean, and a hit is a
  stop for the user.
- **Fallout.** The first step runs the suite and `salvo analyze` in `lib/` with the warnings in place and lists every
  new warning. Known: `Beat` and `Mark` in `crates/salvo-core/tests/check/compare/attached.sv` ~369 to 389 (stamped by
  auto over arms without their own function) gain `//~ warning[...]` annotations; `check/guard/guard.sv` ~55
  (`give_up`) and `check/qualifiers/qualifiers.sv` ~93 (`pos()`) likewise where Q12's reading still warns. `Shape` in
  `crates/salvo-cli/tests/run/types/named_union_bodies.sv` ~8 to 11 is run data, which ignores warnings
  (run_data.rs ~256): left alone. The user's `demo/json.sv` (`eq` by auto on `Json`, whose arms have no `eq`) gets
  the warning; it is never staged (report it).
- **Docs**: `Functions.md` (the ordinary cases, with the examples), `Compile-Time-Functions.md` (the stamp case, with
  the `Tree` and `U` examples); LANGUAGE_SPEC.md rules; ROADMAP.md §0bd (~3459, "the recursion defect", tagged
  `[backend-never-wrong]`) removed, and COMPLETED.md records that its "should be the missing-member error" was
  replaced by these warnings (the user, Q9 to Q11).
*Acceptance tests*: check data `tests/check/functions/recursion.sv` (each detector warns and stays silent, with the
examples above; a trailing unreachable self-call silent; aliasing not seen; an operator and an interpolation; a cycle
through two fns and through two stamps; a stamp at an arm without `eq`, `to_str`, `cmp`, `hash`; a recursive `Tree`
by auto silent; a loop that may not run; a `throw` path; an `iter fn` silent; a send to oneself silent; Q12's
`drain`, `repl` and `gcd` silent under (a) and (b), written as conditional recursions so (c) is silent too); run data unchanged; `salvo analyze` in `lib/` clean. *Exit*: green; no existing
golden changes.

### 6. over-syntax
*Entry*: package 11 merged (it runs between 5 and 6). The `Over` variant and the `hole` field add match arms in `check.rs`, `comptime.rs`, the
IR builder and several walkers that packages 1 to 5 also edit, so the packages are serialized. *Change*: `over` is a
**contextual** word: in `parse_expr`, after the infix loop and before the `: retype` postfix, an identifier
`over` on the same line after an expression whose last node is a call (`Expr::Call`, callee an `Ident`, an
`Expr::Scoped` (`f@module`), an `Expr::EffectScoped` (`m@Effect`), or an ungrouped `Field`, `type_args` allowed)
starts the clause; a struct field named `over` (the tests that have
one) is untouched, shown by a test. New `Expr::Over { call, alts, else_block, span }`, `OverAlt { parts,
tuple, span }`, `OverPart { Star(Span), Type(Type) }`, and `Expr::Is` gains `hole: Option<ArmHole>` (new `ArmHole::Over { leaf, pos }`; never parsed; every `Expr::Is`
construction site and walker takes it). Parts are
read by a refs-only type parser (not `parse_is_check_refs`, which takes a binding); `*` has its own entry.
Grammar: alternatives separated by a top-level `|`; parentheses with a top-level comma are a per-position tuple
(arity checked in the checker), without one a grouped type; a tuple-typed arm takes an extra pair; `else` is
followed by a brace block and belongs to the `over` when it follows the list on the same line (a terminal
`if … ...` `else` is a different construct); after the clause the expression ends (a following `.`, operator
or `?:` is a parse error with the "parenthesize it" hint). Refused at parse: `over` on a non-call, on a call whose
receiver is a `?.`, at an operand position (named, default and implicit arguments written at the call parse, and are
refused by the checker as `call-over:argument`, package 7, which owns the id); a leading `|`, `over` or
`else` outside brackets (the existing `expr_wrap_tier3_leading` message shape). Walkers: each site is
classified in this package's notes as **written-tree** (resolve, names, expand, comptime, visit, print, fmt,
LSP syntactic: walk `call`, the part types, the `else` block) or **post-check** (deduce, IR build, lends, reach,
dump, round_trip: use the plan, skip the node when none exists). `print.rs` round-trips; `fmt.rs` parenthesizes
and breaks a long clause after `over` and each `|`; the TextMate generator learns `over`. *Checker*: a stub
`check_over` reports one internal error so the variant cannot pass silently (transitional item 1).
*Acceptance tests*: parser snapshots `crates/salvo-syntax/tests/corpus/over_*.sv` (call, dot call, a call with
type arguments, `f@module` and `m@Effect` callees, tuples, `*`, `else`, multi-line in parentheses, an `over` inside an `else`); refusals in
`crates/salvo-syntax/tests/over_refusals.rs`; `crates/salvo-cli/tests/fmt_tests.rs` round trips;
`print_tests.rs`. *Exit*: parser, printer and formatter tests green; no checker-visible program changes.

### 7. over-checker
*Entry*: packages 1 and 6 (and 2, for a `Str?` part to run later). *Change* (`check.rs`, `desugar.rs`,
`ast.rs`, `messages.rs`): implement section 15. Specifics the section does not repeat:
1. **Positions.** Each operand of the call is checked **once at copy 0** (an `over_operands` helper beside
   `dispatch_operands`, which also takes `Expr::Scoped` and `Expr::EffectScoped` callees, `f@module` and `m@Effect`, so
   `[call-union-arms]` is unchanged, and skips a namespace path as `namespace_path_of` does (used at check.rs ~43096, defined at ~50002); tests
   with `f@module(u) over …`, `m@Effect(u) over …` and `Geo.area(s) over …` in `subjects.sv`). A call that resolves
   as a message send (`k@self(u)`, an actor address's member, a send fn) is `call-over:send` (Q7; a test in
   `refusals.sv`); a leaf reaching the enclosing function gives one recursion warning, not one per leaf (package 11,
   a case in `subjects.sv`); the
   call itself is not checked as written (no refusal to roll back). **The copy-0 check is a probe for every operand
   that is not a subject** (review round 5): a lambda or `OverFn` operand is never a position and is not checked
   at copy 0 at all; any other operand's copy-0 diagnostics are split off and its nodes forgotten unless it turns
   out to be a subject, so an operand whose checking needs the parameter's type (`Mut List()`, `(x) -> show(x)`,
   `show over A | B`) is checked in each leaf with that type, exactly as in the hand-written `when`, and its errors,
   if it fails there too, are reported once, from the first leaf. An operand whose probe type is `Unknown` is not
   a position. Only subjects keep their copy-0 check and its diagnostics. An operand is a
   position when its type is a union, an optional, `Any` or a type variable whose kind bound does not exclude
   unions (`T is Struct | Tuple | …` excludes); a borrowed union is read as `check_dispatching` reads it; an
   operand of unknown type is not a position, and a call whose every operand is unknown suppresses the check
   (`[type-unknown-lenient]`). `Any` and a bare type variable are
   **opaque** positions: not tested, one arm "as it is"; at an opaque position only `*` or its own type is
   accepted. No position at all is `call-over:no-subjects`. The subjects are checked under `snapshot_narrows`, their errors stand as
   the written ones and the narrows are restored; the expansion re-checks the same copy-0 nodes after
   `forget_copies(.., base)`, as `dispatch_try` does, so nothing is reported or moved twice (a linear operand
   `g(x)` included). A diagnostic that counts positions names which
   arguments counted.
2. **Tuple and broadcast forms.** A tuple's arity must equal the number of positions (`call-over:arity`); an
   unparenthesized type applies to every position and must match an arm at each (`call-over:no-such-arm`, naming
   the position). Named, default and implicit arguments written at the call are `call-over:argument`; a variadic call
   takes only the unparenthesized form.
3. **Plan and expansion.** `Checked::over_plans: KeyMap<OverPlan>` (not `Copy`: readers take a reference),
   `OverPlan::when_of(&Expr)` calling a new `desugar::over_when` that builds the section 15 block from the plan
   and the written node (leaves hold the arm types of each position; the hole tests carry `ArmHole::Over {
   leaf, pos}`); `copies_used_in`, `forget_nodes_in`, `forget_copies`, `keyed_clone` and every `partition.rs`
   destructure list the table; the hole case in `analyze_bool`, the split of `is_info`, and every `Expr::Is`
   walker (code map) take the new field. Each leaf's call is checked through the same `check_call` /
   `select_among` path with `no_dispatch`; each copy's other diagnostics are reported once by the rule
   `check_dispatching` already has (`dispatch_try`'s leaked tree and `forget_copies` before a re-check are the
   precedent). `WhenCond`'s branches are `(Expr, Block)` pairs, so a head is the `&&`/hole-`Is` expression of the
   pair. A leaf call that does not resolve is reported once as `call-over:no-call`, by the `errors.split_off` /
   restore discipline of `check_dispatching`. `block_exits` and the `fn-must-return` analysis must treat the
   trap `else` (`Expr::Unreachable`) as exiting: a test of this package.
4. **Rules**: new `[call-over]` (syntax, positions, claims) and `[call-over-cells]` (leaves, expansion, order) in
   LANGUAGE_SPEC.md; `docs/language/Unions.md` gains "Choosing the arms yourself: `over`" and `Functions.md` a
   pointer next to "A call over a union's arms"; `salvo docs` regenerated.
*Acceptance tests (check data, `crates/salvo-core/tests/check/over/`; add `over` to the `area!` list in
`crates/salvo-core/tests/check_data.rs`)*: `positions.sv` (receiver first; a non-union argument skipped; generic
`T`, `T?`, `Any` counted and opaque; a kind-bounded `T` not a position; unknown suppressed; single position),
`claims.sv` (every worked example of section 15 with the number of calls it must make, via `type?` and the
dump; `Json | *` unclaimed; the dead alternative; the dead `else`; overlap), `refusals.sv` (each `call-over:` id
once: `no-such-arm`, `arity`, `overlap`, `unclaimed`, `dead-alternative`, `dead-else`, `no-subjects`, `argument`,
`order`, `no-call`, `too-many-cells` with 64 cells), `types.sv` (the join with and without `else`),
`nested.sv` (an `over` in an operand and in the `else`, copy numbering, `call-over:too-deep`),
`subjects.sv` (operands checked in the leaves with the parameter's type: `takes(u, Mut List()) over Int | Str`,
`apply(u, (x) -> show(x)) over Json | Str`; a fn-typed local as the callee; a narrowed operand; a subject that is itself a dispatchable field read (`u.x`), bound by `let` if its
copy numbers collide with a leaf-internal dispatch; the three evaluation-order rules, each with a program it
refuses (`f(u, g())` among them); a literal-arm union `"a" | "b" | Str`; the same place at two positions,
`call-over:same-subject`; a field place; a computed subject bound once; a linear subject consumed in one leaf and
kept in another; a function declared on the named `Json` reached from a leaf narrowed to its arms, which
section 10's E1 run already showed on both backends; `None` arms; the generated trap draws no
warning; `else { return }` narrows afterwards). *Exit*: check-data green;
`salvo dump --phase type-check` prints the expansion; a program using `over` stops at the IR with the one "not
lowered yet" error (transitional item 1 moves to package 8).

### 8. over-lowering
*Entry*: packages 4 and 7 (the programs declare `eq`/`hash` forms the placement rule restricts). *Change*: the IR
builder (`expr_raw` beside `call_arms`), `deduce.rs` (`expr`), the typed dump (prints the expansion), `round_trip.rs`
and the LSP references read `over_plans`; no IR node, emitter or runtime change beyond package 1 (the expansion
is a condition chain of `Test`s). Remove the stub. *Acceptance tests* (run data
`crates/salvo-cli/tests/run/functions/over.sv`, both backends, expected output as `//=` lines): `show(u) over
Json | Str` with the generic `show<T>` in scope; an implicit lambda `eq = (x, y) -> eq(x, y) over Json | Str else {
false }`; the keyed set (`key_hash`, `key_eq`) with `Json`'s own `eq` giving 2; `key_cmp` by `(*, *)` printing
`-1 1 0 -1 1 0`; `pad(u, 2) over Int | Str`; a dot call `u.f() over …`; a `Str?` part; a computed subject
(`f(next(), u)` refused, `f(u, next())` run); `takes(u, Mut List()) over Int | Str` and `apply(u, (x) -> show(x)) over
Json | Str` (operands typed in the leaves); a linear subject consumed in one leaf and kept in another; a
`Mut` union operand whose write in a leaf is visible after the call, asserted on both backends (Rust holds the
narrowed part as borrows since 880f5daf); `let v = u` after `f(u) over Json else { return }` on a `Mut` union, refused
on Rust as `rs-opt-borrow:mut-copy` (an emit-data case); the `else` block with a side effect running once. *Docs*
(in this package's commit): COMPLETED.md (decision-log entry; gotchas: the `ArmTest` finding, the chain-not-tree
design, the copy budget), ROADMAP.md (delete what landed; add `COPY_ARMS`), LANGUAGE_SPEC.md and the backend specs
where `[ir-switch]` is cited, `examples/` only if one changes; `Unions.md` loses the *(new)* marker on what this
package built. The retirement of this document is package 10's.
*Exit*: full warm `cargo nextest run --no-fail-fast` green; no existing golden changes; docs tests green.

### 9. over-named-parts
*Entry*: package 8 merged. *Change*: the declaration `over Name = alternatives` (user decision 2026-11-29),
modelled on `effects IO = [...]`.
- **Parser**: `over` joins `DECLARATION_WORDS` (parser.rs:303) and is parsed at item level, a contextual word
  before a capitalized name and `=`; `export over …` exports; the alternatives use the clause grammar, with no
  `else`; `Item::OverParts`.
- **Plumbing**, a checklist from the effect alias (`EffectAlias` touches about 18 files; each is visited in the
  package notes): node_id, scope_ids, decl_id, names, names/values, names/dump, program, resolve, reach, check,
  check_cache, ir/build/decls, doc_examples, print, desugar, ast; plus `salvo docs`, the LSP (hover, goto,
  rename, completion) and the TextMate generator.
- **Resolution and expansion**: a list is declared in a module scope like an effect alias and exported and
  imported like any declaration; its types resolve **where it is declared**. A name in a clause that resolves
  to a list is replaced by the list's alternatives **in place**, in written order, so it takes part in the
  claim order exactly as if written there (`over Key | (Str, Json)` is `Key`'s alternatives, then `(Str,
  Json)`); a list may name other lists, which expand in turn (`call-over:cyclic-parts` on a cycle). A list written
  with the unparenthesized form fits any number of positions; a tuple fixes the arity, and a mismatch is
  `call-over:arity` naming the list's declaration. Concrete types only: a type variable in a list is
  `call-over:parts-generic`. `else` is never part of a list. An unused list is not an error. The parser reads a
  capitalized name in a clause as a part; name resolution decides whether it is a type or a list.
*Acceptance tests*: check data `tests/check/over/parts.sv` (a list used alone, mixed with a written alternative,
a list in a list, a cycle, an arity mismatch, a type variable, a list imported from a second file); a list and a
type of one name is a duplicate declaration in one module and an ambiguity across an import (a test each);
parser corpus `over_parts.sv`; run data (`over.sv`): the keyed set with `hash` and `eq` both `over Key`;
`Unions.md`; `salvo docs`; LSP tests for hover and rename. `over` joining `DECLARATION_WORDS` also feeds the modifier test at parser.rs:957, so
a test shows that `Json over` at the start of an expression still fails as an `over` clause and that `over` as a
field name still parses. *Exit*: green; no existing golden changes.

### 10. over-fn-values (and the retirement of this document)
*Entry*: package 9 merged. *Change*: the function-value shorthand of section 6 (user decision 2026-12-02), then
the retirement. The sub-agent is handed this section, section 6's shorthand bullet, decision 6 and section 24's
answers Q1 to Q7, as well as sections 15 and 16.
- **Parser**: a function name (an identifier, `f@module`, `m@Effect`, or an identifier chain `Geo.area`, an
  `Expr::Field` over `Ident`s, accepted by the checker when `namespace_path_of`, check.rs ~50002, gives a namespace and
  otherwise `call-over:fn-value-callee`) followed on the same line by the contextual `over`
  parses, in any expression position, as `Expr::OverFn { callee, clause, span }`, the clause grammar being the call
  form's (`else` included); in an argument list the argument ends at `,` or `)`. `salvo fmt` prints it as written.
  The parser does not decide the place: the checker refuses it outside a call argument (`call-over:fn-value-place`).
- **How the checker types a lambda argument today** (verified, review round 4): an untyped lambda argument is
  typed **once**, against the dominant candidate's substituted parameter type (`dominant_lead`, check.rs ~12351;
  the lambda typing at ~45144 to 45297), or the type all candidates agree on, else refused; the pool is then
  filtered by unifying the checked type (~45384 to 45397). An implicit override is typed against the winner's
  `want` (~9979). A positional argument of an unknown node kind falls to `self.check_expr(a, None)` (~45380), with
  no expected type. The shorthand joins each of those paths.
- **One definition of the lambda** (`desugar::over_fn_lambda(&Expr, arity) -> Expr`): the lambda takes the written
  node's numbered span (at the enclosing copy), so every span-keyed lambda table finds it. **Keys** (the parser
  numbers only the written node, since the arity is known only at check time): every synthesized node takes the
  `OverFn`'s numbered span with a copy mark **one level deeper** than the enclosing copy, so no key can meet a
  written node's: parameter `i` (1 to n) at child copy `i`, the inner call's argument ident `i` at child copy `n +
  i`, the inner call at child copy `2n + 1`, the inner `Over` node at `2n + 2`, and that `Over`'s leaves and heads
  under the inner call's key exactly as section 15's "Keys" numbers them (one level deeper again). `2n + 2 <= 63`
  holds for every arity the copy numbering allows, and the two extra levels count against `call-over:too-deep` (to
  verify against `Span`'s copy API, span.rs ~54 to 130, in the package notes). **Parameter names** are generated
  (`__of{i}_`, with the node's id), never a written name: `[var-no-shadow]` refuses a lambda parameter repeating a
  visible local (check.rs ~16083), and a plain `x1` could hide a fn-typed local callee. The arity the checker used is recorded in a new `Checked::over_fn_arity`
  table (added to every `partition.rs` destructure list and to the forget route, as for section 15's tables), and
  **every post-check pass** (the IR builder, `deduce.rs`, `lends.rs`, `reach.rs`, `round_trip.rs`, the typed dump,
  the LSP) rebuilds the lambda through `over_fn_lambda` from that table, as `dispatch_when` and `call_arms` are
  shared for dispatch.
- **Every syntactic `Expr::Lambda` site** a lambda argument reaches in check.rs (review round 4 counted 27, among
  them the `could_hold_fn` pool filter ~45143, the lambda typing paths ~45221 and ~45250, `lambda_lent_written`
  ~45657 and ~45743, `lambda_captures` ~17767, `fn_valued` ~17785, `is_temporary` ~18979, and ~20599 to 20622) goes
  through an `as_lambda(&Expr) -> Option<Cow<Expr>>` view; the package notes classify each site. **Before the
  arity is known** (the `could_hold_fn` pool filter ~45143, the agreed-type branch ~45221, `dominant_lead`), the
  shorthand counts as an untyped lambda of unknown arity, so with `g(x: Int)` and `g(f: (v: A | B) -> Str)` both
  visible `g(show over A | B)` picks the second exactly as `g((v) -> show(v) over A | B)` does.
- **`check_expr` arm**: with an expected fn type whose parameter types are known, build the lambda and check it as
  one; with none (no expected type, a parameter `Unknown` or an unbound variable, a bare `T` or `Any` slot),
  `call-over:fn-value-untyped`; outside a call argument, `call-over:fn-value-place`; a callee that is not a function name,
  `call-over:fn-value-callee`; at an identity slot, the lambda's refusal with the shorthand's message (section 6). The
  IR builder reports an internal error, never skips, when an `OverFn` (or `Over`) node has no plan or no arity.
- **Rule**: a new LANGUAGE_SPEC.md rule `[over-fn-value]` (the form, its typing, the place rule, the by-name
  difference), tagged in the code and the tests.
- **Docs**: `Unions.md` and `Lambdas-and-Variadics.md` (the shorthand, its typing, and the by-name difference with
  the section 6 example).
- **Retirement** (in this package's commit, AGENTS.md "finished project's working document is retired"):
  COMPLETED.md "Design record: unions and `over`" (the design of Part A, the decisions, the review record, what
  each package built); LANGUAGE_SPEC.md and the backend specs carry every rule the document cites; ROADMAP.md gets
  what is still open (section 11's parked design, `COPY_ARMS`, the function-value form outside call arguments,
  `over` on operators, checking fn-valued arguments after the arguments that bind their types, Q3), and every reference
  to DISPATCH_OVER.md itself (the ROADMAP pointers package 0 planted, package 1's test comment "pointing at this
  plan", code comments) is repointed at COMPLETED.md's design record or ROADMAP.md;
  `Unions.md` loses the last *(new)* markers on what was built; then **delete DISPATCH_OVER.md**.
*Acceptance tests*: check data `tests/check/over/fn_values.sv`: a shorthand whose leaves reach the enclosing function
gives one recursion warning (package 11); an implicit; a named non-implicit argument; a
positional argument; a generic slot whose types come from an earlier argument (accepted) and from a later one
(`call-over:fn-value-untyped`); `else`; a named part list; `f@module over …` and `m@Effect over …`; an implicit parameter of the enclosing fn as
the callee, fitting every leaf and fitting only some (the rest reach the visible functions); a fn-typed local as the
callee; `Geo.area over …` (a namespaced fn) and a send fn as the shorthand's callee (`call-over:send`); an enclosing fn with locals `x`, `y` and `x1`; `g(x: Int)` beside `g(f: (v: A | B) -> Str)`; each refusal (place, callee, untyped,
identity slot); two candidates that disagree on the slot (the lambda's refusal, with the shorthand's message). Run
data (`over.sv`): the section 6 pair (`eq = eq` refused, or selecting the whole-union `eq`; `eq = eq over Json |
Str else { false }` calling the specific ones), on both backends. Parser corpus and print fixture for the
shorthand. *Exit*: green; no existing golden changes; docs tests green; DISPATCH_OVER.md gone.

## 18. Dependency graph

```
baseline ─ 0 docs-first ─ 1 when-none-arms ─┬─ 2 nullable-narrowing-kotlin ─┐
                             └─ 3 optional-pair-equality ────┴─ 4 union-placement-rule ─ 5 arm-identity-and-anonymous-stamps
                                  ─ 11 recursion-warnings ─ 6 over-syntax ─ 7 over-checker ─ 8 over-lowering ─ 9 over-named-parts
                                  ─ 10 over-fn-values
```

Lanes: 2 and 3 may run in parallel (the Kotlin emitter and the checker's unification); every other package is
serialized, because they all edit `check.rs` or the walkers that match `Expr` and LANGUAGE_SPEC.md and
`docs/language/Unions.md` (rebase, never merge). 7 needs 1 (`OrNone`, for tests that include `None`), 2 (a `Str?`
part runs on Kotlin) and 6; 8 needs 4 (the programs declare `eq`/`hash` forms the placement rule restricts) and 7;
9 follows 8 (its plumbing touches resolver files 7 does not, but it needs the clause expansion). 10 follows 9 (it
reuses the clause grammar and the named part lists) and retires this document, so the retirement lands once, last. No two packages touch `check_when` or `check_dispatching` at once. The decisions of
section 24 are made; package 0 (docs first) precedes the code.

## 19. Transitional list

1. The `check_over` stub (package 6) and the "not lowered yet" IR error (package 7): introduced by 6 and 7,
   removed by 8.
2. `call-over:too-many-cells` (more than 63 leaves; the else is copy 0), from `Span::COPY_ARMS`, and `call-over:too-deep`
   (copy depth above 3), from `Span::COPY_DEPTH`: introduced by 7, stay; widening the copy numbering is a
   ROADMAP follow-up.
3. The `OrNone` IR test form exists only for a head that includes `None`; if the IR gains a general set test
   it folds into it: stays.

## 20. Risks

- **Copy budget**: `(*, *)` over two unions of eight arms is 64 leaves and is refused, documented.
- **Position arity depends on checked types**: changing an argument's type changes a tuple's arity; the
  diagnostic names the arguments that counted.
- **Package 4's blast radius**: the four refused tests are the known ones; std or an example with operators on a
  foreign-arm union would show in the first step's list and stop the package if not trivially fixed.
- **Package 3 may be a language decision**, not a bug; **package 2 may be representation-wide**; both stop.
- **A leaf typed at its whole rectangle** when partly claimed: its call must resolve at the rectangle, which is
  wider than the cells that reach it; a program whose call only resolves at the narrower cells gets
  `call-over:no-call` and the remedy is an explicit alternative. Recorded in the spec, tested in `refusals.sv`.
- **The other agent's uncommitted edits** to `Functions.md`, `Implicit-Parameters.md`, `Data-and-Types.md` may
  conflict with the doc edits of packages 4, 7 and 8.
- **Rust**: ROADMAP §0cf lists open defects an `over` leaf can hit: a union collapsed into a non-union does not
  compile (E0308), a re-wrap across tags traps at run time, `if v is A | B` does not narrow a borrowed `for`
  element. Narrowing to several arms no longer clones or loses `Mut` writes (commit 880f5daf), and a generic slot
  bound to a union is lent (the lent form); what remains are Rust-only refusals (`rs-narrow-mut:sub-union`,
  `rs-opt-borrow:mut-copy`, the open items of ROADMAP §0cg, among them a fn-typed parameter over `T | S` in generic
  code). Package 8 adds run cases that call a leaf at a multi-arm rectangle (`f(Json)` from `Json | Str`), over a
  `Mut` union and over a re-wrap, so the behavior is visible, not hidden.
- **The function-value shorthand rides on lambda checking**, which has an open defect (ROADMAP: "A lambda checked
  before the argument that binds its slot is not checked at all"); package 10's `call-over:fn-value-untyped` keeps the
  shorthand off that path.
- **Heads and nested dispatches** share copy numbers `64j + n`; `subjects.sv` covers a dispatchable field read
  as a subject.

## 21. Standing rules for the package agents

One package per sub-agent with its section of this plan verbatim and sections 15 to 16 (package 10 also gets
section 6's shorthand bullet, decision 6 and the answers to section 24's questions; package 11 gets section 9 item 4
and section 24 items 10 and 11 with Q12's answer); read the
`docs/language/` pages for the feature, the `LANGUAGE_SPEC.md` rules named in the package and the `COMPLETED.md`
gotchas for the area; start with `git status`; stage explicit paths only (package 0's staging of the superseded draft, section 13, is the one exception; never `demo/demo.sv`, never the other
agent's files); never push; resumable notes in `notes/<package>.md`; `tools/timelog.sh start <area>` at each
activity and `tools/timelog.sh report` in the final report; commit only green states (warm `cargo nextest run
--no-fail-fast` once before a commit, `cargo build` warning-free); one commit per package with a short plain
imperative message, docs and spec in the commit that changes the rule (except package 0, the docs-first rewrite the
user asked for); empty `tmp/` after every commit; a
language question found mid-package stops it; tag implementation and tests with rule labels.

## 22. Review record

**Round 1** (independent reviewer, read-only, 2026-11-29): REJECT, 16 findings. Dispositions in revision 2:

| Finding | Disposition |
|---|---|
| 1 expansion cannot build the plan's cases (blocker) | Redesigned: ordered leaf chain, section 15; worked examples listed as acceptance cases; copy budget on leaves |
| 2 span keys for nested whens | No nested whens; every node of a leaf marked with its copy; shell and else keep copy 0 (section 15) |
| 3 copy upkeep sites, partition sites, `Copy` | Added to the code map and package 7 (`copies_used_in`, `forget_*`, `keyed_clone`, 516/533, non-`Copy` plan) |
| 4 positions unspecified, opaque positions | Package 7 step 1: operands checked once, opaque positions, `call-over:no-subjects` |
| 5 `ArmTest` consumers; entanglement with package 2 | Package 1 lists every consumer, the `is` expression path, and keeps its tests off the narrowed value; package 2 owns that |
| 6 five existing tests refused | Listed in package 4 and rewritten there |
| 7 `unique_shape` underspecified | Package 4: rule order, qualifier files, `None`, recursion, where the `by auto` refusal fires |
| 8 `Received` is not an example | Removed |
| 9 by-component split and `Union.name` consumers | Package 5: `comptime.rs` `T.arms`, every `name` reader, hash values change |
| 10 move fallout | Package 4: selector grep, full suite first, regeneration, host project test |
| 11 test-runner edits | `check_data.rs` `area!` line; existing `when/union_heads.sv`; run data `//=` lines |
| 12 visitor sites | Added to the code map; written-tree vs post-check classification in package 6 |
| 13 parser details | Package 6: refs-only parser, `*` entry, `over` as a field name, terminal `else`, type arguments, `?.` receiver |
| 14 plan vs decisions | Braces and "dead else is an error" are the user's (2026-11-29); else block now emitted once; the decision text updated |
| 15 stale precondition; package 10 and 4 as own commits | Preconditions updated; docs folded into 4, 7 and 8; tests-only package folded into 1; timelog and report added |
| 16 graph | 8 needs 4; doc edits serialized |

**Round 2** (independent reviewer, read-only, 2026-11-29): REJECT, with the worked examples confirmed correct.
Dispositions in revision 3:

| Finding | Disposition |
|---|---|
| 1 (blocker) head subject and call operand share a key | Section 15 "Keys": leaf `j`'s call at copy `j`, head nodes at `(j, p)`, the `&&` nodes at `(j, k + p)` |
| 2 (blocker) synthesized nodes have no node id | Every synthesized node takes the call's numbered span; `let`s the operand's; generated names include the position; trap is `Expr::Unreachable` at the call's span |
| 3 `ArmIs` cannot be checked as an `is` | `Expr::Is` gains `hole` (no new variant); `is_info` split; `analyze_bool` case; walker list in the code map and package 7 step 3 |
| 4 masks as indices mismatch the checker | Hole tests carry `Vec<Ty>` matched by `Ty`; indices exist only in the recorded `UnionTest`; tests for a narrowed operand and a literal-arm union |
| 5 `f(u, u)` | `call-over:same-subject` |
| 6 trap `else`, narrowing after the chain | Documented: `check_if`'s join; the trap is `Expr::Unreachable`; a test that it draws no warning |
| 7 else-narrows at one tested position | Hole tests give then-narrows only, so a leaf is typed at its whole rectangle uniformly |
| 8 part-list plumbing and `DECLARATION_WORDS` | Own package 9 with the file checklist |
| 9 budget arithmetic | leaves <= 63, the else is copy 0; `call-over:too-deep` |
| 10 `implicit_parameters.sv:279` | Refused only if `None` is unowned |
| 11 literal `values` with `None` | `ArmTest::OrNone(Box<ArmTest>)` |
| 12 generated `let` names | Include the position |
| Could not verify: a leaf narrowed to a union of arms reaches a function on the named union | Observed earlier (`is Json { f(u) }` reached `f(Json)` on both backends); an acceptance case in package 7 |

**Round 3** (independent reviewer, read-only, 2026-11-29): APPROVE WITH CHANGES; the key scheme, the hole test,
`OrNone`, `call-over:same-subject` and the worked examples were confirmed. Dispositions in revision 4:

| Finding | Disposition |
|---|---|
| 1 (blocker) a place subject before a computed one is reordered | Section 15 "Evaluation order": three rules; a computed subject must be operand 0 |
| 2 which subjects are "places" | Rule (1): tested in place exactly when `dispatch_binds` is false and `place_of` is `Some`, narrowable, rooted at a local |
| 3 leaf numbering must start past the operands' own copies | "Keys": from `copies_used_in(operands, copy) + 1`; budget on `first + leaves - 1` |
| 4 operands are checked twice | Package 7 step 1: `snapshot_narrows`, errors stand, `forget_copies` before the re-check |
| 5 package 6 cannot run beside 1 to 5 | Serialized; graph and lanes rewritten (only 2 and 3 run in parallel) |
| 6 head copies vs nested dispatches | Test in `subjects.sv`; bind by `let` if they collide; risk recorded |
| 7 diagonal and opaque positions | Diagonal covers the arms every position holds; `call-over:no-diagonal` for an opaque position |
| 8 number of positions | `call-over:too-many-subjects` for `2k - 1 > 63` |
| 9 package 1 byte-identical gate | Existing output that changes was wrong and is listed in the notes |
| 10 stale Rust risk | Rewritten from ROADMAP §0cf and commit 880f5daf; package 8 run cases named |
| 11 `call-over:no-call` collapsing | Package 7 step 3: the `split_off` / restore discipline |
| 12 test registration | `area!(over)` is required (already stated); `print_tests` / `parser_tests` for the contextual word |
| 13 `WhenCond` branches are pairs | Package 7 step 3 says so |
| 14 `Json over` vs the modifier test | Package 9 test |
| Trap `else` and `block_exits` / `fn-must-return` | Package 7 step 3: a test of this package |

**Round 4** (independent reviewer, read-only, 2026-12-02, on revision 5 with the function-value shorthand):
CHANGES NEEDED; the round-3 dispositions still hold in the tree (the lent-form commits touched no file of
salvo-core, salvo-syntax, the Kotlin backend or std), except the Rust risk. Dispositions in revision 6:

| Finding | Disposition |
|---|---|
| B1 package 0 cannot end green; stale preconditions | Section 13 rewritten for the tree of 2026-12-02; package 0 takes the superseded draft with the user's OK and its exit is the green baseline; package 1 starts from it |
| B2 package 8 retires the document before 9 and 10 | Retirement moved to package 10; package 8 keeps its docs |
| B3 `f@module` in the shorthand vs the call form's callee | The call form accepts `Expr::Scoped` (an `over_operands` helper, `[call-union-arms]` unchanged); parser and checker tests; `m@Effect` too (the user, Q4) |
| B4 package 10 lacks node keys and post-check visibility | Package 10: `desugar::over_fn_lambda`, a key scheme from section 15, `Checked::over_fn_arity`, every post-check pass rebuilds through it, an `as_lambda` view at every syntactic `Expr::Lambda` site |
| B5 an untyped slot is accepted and emitted wrongly | `call-over:fn-value-untyped` (the user, Q3); the IR builder errors, never skips, on an `Over`/`OverFn` without a plan; a reversed-argument test |
| NB1 contents and the round-4 line | Fixed |
| NB2 stale Rust claims | 9.6, 11.8 (a "resolved since" note; 11.9 kept as the record), 12, 14, 20 and package 8 rewritten; the new Rust refusals in the risks |
| NB3 arity does not filter overloads | Section 6's bullet rewritten (a lambda is typed once; disagreement is refused) |
| NB4 how lambda arguments are typed | Package 10 states it, with file:line |
| NB5 identity slots | Section 6: refused like a lambda, a message suggesting a named fn (the user, Q1); the `mk_set` example replaced |
| NB6 which phase reports the place error; type arguments | The checker; `f<Int> over …` is not part of the shorthand (no expression form) |
| NB7 package 10's hand-off | Sections 21 and package 10 |
| NB8 deleting the untracked earlier documents | Only with the user's OK (section 13); ROADMAP §0cf's references swept at the retirement |
| NB9 code-map drift | Updated |
| NB10 copy depth through an outer dispatch | Section 6 |
| NB11 a named argument before a positional one | Not a defect of this design (an existing parse rule) |
| NB12 no rule label | `[over-fn-value]` |

**Round 5** (independent reviewer, read-only, 2026-12-02, on revision 6): CHANGES NEEDED, converging. B1, B3,
B5 and most non-blocking findings of round 4 resolved; B2 and B4 partly. Dispositions in revision 7:

| Finding | Disposition |
|---|---|
| 1 (blocking) operands checked without context refuse what the hand-written `when` accepts (`takes(u, Mut List()) over …`, a lambda operand, a shorthand operand) | Package 7 step 1: the copy-0 check is a probe for every non-subject operand (diagnostics dropped, nodes forgotten); lambda and `OverFn` operands are never positions and are not probed; an `Unknown` probe is not a position; the programs added to `subjects.sv` and package 8 |
| 2 (blocking) the recursion-defect rule claimed without the user's confirmation | Asked as Q5, answered, revoked, and settled as Q9: a stamp cannot call itself with its own parameters (sections 9 and 17) |
| 3 (blocking) stale text (package 8 retiring; three rounds; revision 5) | Fixed |
| B4 rest: the key scheme not written | Package 10 states it (child copy marks one level deeper) |
| generated lambda parameter names | `__of{i}_`; a test with locals `x`, `y`, `x1` |
| `as_lambda` before the arity | Package 10: counts as an untyped lambda of unknown arity; a test |
| "unbound type variable" | The callee's, not the enclosing fn's own `T` (section 6) |
| Q2's implicit-parameter nuance | Section 6: resolves exactly as the call (a local hides functions; an implicit is used where the arguments fit it); tests |
| phase of `call-over:argument` | The checker (package 7); package 6 parses named arguments |
| namespaced and `k@self` callees | Questions Q6, Q7 (answered: namespaced accepted; no sends through `over`, `call-over:send`) |
| `PROJ_TODO.md`; ROADMAP ~5376 | Never-stage list; swept with the earlier documents |
| section 14 row for `@`-scoped call callees; section 24's date | Added |

**Round 6** (independent reviewer, read-only, 2026-12-02, on revision 7 with the answers Q5 to Q9): CHANGES NEEDED,
three small blocking findings; Q9 judged implementable (the checker knows a stamped body, `own_stamp` and
`site_hidden`, check.rs ~4697, and the filter beside `[implicit-needs-itself]`, ~45826, is the place). Probes: a
recursive `Tree` by auto reaches its stamp as a fill on a part; `a_union_reaching_itself` keeps working; the Json
demo shape works with its arms by auto. Dispositions in revision 8:

| Finding | Disposition |
|---|---|
| 1 (blocking) the rule misses a fill of an implicit with the stamp at the stamp's own parameters (`same@[site](a, b)` with `?eq` filled by the stamp) | Asked as Q10; the user replaced Q9 and Q10 by a warning in every function (section 24 item 10); its scope is Q11 |
| 2 (blocking) package 5 claims `Beat` and `Shape` keep their results, but Q9 refuses them (arms without `cmp`) | Moot after the user replaced Q9 by a warning: they keep their results and gain the warning; package 5 lists them |
| 3 (blocking) Q6's shorthand `Geo.area over …` decided but not built | Package 10's parser takes an identifier chain, the checker a namespace path; tests; Q6 and Q7 handed to package 10 |
| non-blocking: argument order, syntactic limits, operators and interpolation, `[implicit-needs-itself]` reliance | Package 5 then; package 11 now |
| non-blocking: status line, package 8's title, sections 4 and 14 rows, `call-over:send` in 5.5, `namespace_path_of` lines | Fixed |

**Round 7** (independent reviewer, read-only, 2026-12-02, on revision 8 with the recursion warnings): CHANGES
NEEDED, one blocking finding and a question; round 6's findings resolved; the three detectors judged buildable where
the package puts them and their phases right. Dispositions in revision 9:

| Finding | Disposition |
|---|---|
| B1 (blocking) std's four trailing unreachable self-calls (`streams.sv`) would warn, conflicting with "std warning-free" and "no golden changes" | Package 11: a call the checker knows is unreachable (`diverged`) is skipped; std not exempt; the four sites named |
| Q12 what "its own values" means (false positives: `drain` with a `Mut` list, `repl` with effects, `gcd` swapping) | Asked as Q12; the user chose option (2) (section 24 item 12) |
| stale text: section 8 "fixed here", Part B revision, section 13, ROADMAP §0bd | Fixed |
| anchors (`own_fn`, `Callee::Fn`, `implicit_args`, `warn`, `render_origin`); sends, members, spawns; `iter fn`; template-line claim; cross-phase dedupe and where (c) reports; (b)'s home and table; one warning per written call; labels; hand-off; `Shape` is run data; COMPLETED note | Package 11 rewritten with each; packages 7 and 10 gain a one-warning case |

**Round 8** (independent reviewer, read-only, 2026-12-02, on revision 9 with the answers to Q12 and package 0's
inputs): **AGREE**, no blocking finding; one question. Dispositions in revision 10: package 11 states the effects
condition as the effective effect list (`effects_taken`) and the `Mut` condition by the argument's type, keeps its own
dead-code state, makes `deadlock::cycles` reusable; packages 7 and 10 carry the one-warning case; section 20's count
fixed (four); package 10's sweep repoints references to this file; section 1 and 21 updated; the fn-typed argument
case is question Q13.

## 23. Status

**How the build runs (the resume point if context is cleared).** The orchestrator runs the packages in the graph's
order (0, 1, 2, 4, 5, 11, 6, 7, then 3, which waited for Q14, then 8, 9, 10), one gpu-coder sub-agent per package. Each package's brief is
`notes/DO-<n>.md` (gitignored): the package's section of this file handed verbatim by reference, the standing rules
`notes/DO-standing-rules.md`, and the agent's own resumable progress notes appended at its end. After each package
the orchestrator updates this table (state, commit) and removes `tmp/` scratch. To resume: read this table, then the
first package not `done`; if its notes file has progress notes, re-dispatch it with a resume notice (review `git
status` / `git diff --stat` first and back the diff up to `notes/DO-<n>-run<k>.diff`); else dispatch it fresh.

| package | state | commit |
|---|---|---|
| baseline suite | red only in two docs tests (the superseded draft); green at package 0's exit | |
| 0 docs-first | done (corrections folded into sections 7 and 17) | 6bd4badf |
| 1 when-none-arms (with arm tests) | done; also fixed package 2's Kotlin `rewrap` cast (a single target arm reads the arm's payload) | b5d7aee0 |
| 2 nullable-narrowing-kotlin | done; also a union into its own optional on Rust (`coerce_repr` `WrapOption`), `?.` on a narrowed wider union, Kotlin fn values over a union parameter (`[kt-fn-value-adapt]`) | 259057be |
| 3 optional-pair-equality | done; `type-union-spread:ambiguous`; calls: "exactly one" includes concrete arms (`T \| Str` at `NonEmpty Str \| Str \| Int` is ambiguous); an unclaimed `None` goes to the bare arm; open (ROADMAP §0cf): a dispatched arm call leaving a variable unbound fails rustc E0283, a kept span slot copies on Rust | d2816477 |
| 4 union-placement-rule | done; seven refused programs rewritten (not four); the `by auto` refusal sits in `unique_shape` (stamps are fns before resolve); open Rust defect: a fn value over `A \| B` into a `B \| A` slot (ROADMAP §0ch) | 9b4de42c |
| 5 arm-identity-and-anonymous-stamps | done; the order check is in `comptime.rs` `Stamper::stamp_into`; `Arm.type_hash`; `fn-by:union-order`, `fn-by:generic-union` | 2b4c0a28 |
| 6 over-syntax | done; ids are `call-over:*` (a `[call-over]` rule; this document's `over:*` ids were renamed); parts use the ordinary type parser (`OverPart::Type(Type)`); stub `check_over` in check.rs ~34306, IR builder error arm in `ir/build/body/exprs.rs` ~564 | 9630006a |
| 7 over-checker | done; a bare `*` over one opaque position is accepted (its one arm); the trap at the callee's span at copy 0; new `call-over:too-many-combinations` (grid > 65536); IR builder error arm `ir/build/body/exprs.rs` ~566; expansion `OverPlan::when_of` | ee009621 |
| 8 over-lowering | done; `call-over:unlowered` retired, `call-over:no-plan` (internal); open (ROADMAP §0ch): an `is` after `let v = m` on a several-arm narrowing tests the declared union (Kotlin, rustc E0308); `grow(v); grow(u)` after `let v = u` on a `Mut` narrowing fails rustc E0382 | e8233226 |
| 9 over-named-parts | not started | |
| 11 recursion-warnings (runs between 5 and 6) | done; `note_self_call` in check.rs, `recursion.rs`, `flow::always_recurses`; open: the stamp warning's prefix reads "for `A \| B arm `A``" (ROADMAP §0ch) | 298aff86 |
| 10 over-fn-values | not started | |

## 24. Decisions (the user, 2026-11-29 and 2026-12-02)

1. **`cmp` across arms**: the comptime function sees a union in the order spelled at the stamp site, for a named
   union (`type Source = Manual | Imported : Ordered<self> by auto`) and for an anonymous stamp (`fn cmp(a:
   Manual | Imported, b: Manual | Imported) -> Int by auto`) alike. A comptime function declared at two
   instances of one type must see the same ordering and shape in each. (Package 5; `fn-by:union-order`.)
2. **`None`** is neutral in a union. The only declaration that is not allowed is an operator that takes nothing
   but `None`. (Package 4.) `implicit_parameters.sv:279` stays valid.
3. **Stamps flatten**; the non-flattened identity is reached with `over`. (Package 5.)
4. **`Unions.md`** is rewritten to the new direction once everything is final, as the first step. (Package 0.)
5. **A named part list** is spelled `over Key = Json | *`, with the rules of section 6. (Package 9.)
6. **A function-value shorthand** at a call argument (2026-12-02): `f over P` stands for `(x1, …, xn) -> f(x1, …,
   xn) over P`, typed by the parameter it is passed to (positional or named, implicit or not); `f` is a function
   name; the docs explain how it differs from passing `f` by name. (Package 10.)

**Small points taken as assumptions; say if any is wrong:**
- The sections of `Unions.md` that this plan neither builds nor contradicts (union subtyping, conversions, tags
  that never meet, promotion at a call, two bare type variables) stay as *(new)* drafts and are recorded in
  ROADMAP.md, rather than being deleted.
- Package 0 is a documents-only commit, which AGENTS.md otherwise forbids, because the user directed docs first.
- `hash` mixes a constant derived from each arm's type text. Hash values are unspecified, so this is internal.

7. **Review round 4's questions** (the user, 2026-12-02):
   - **Q1, the shorthand at an identity slot** (`Mut Set<Json | Str>(hash = hash over Key, eq = eq over Key else {
     false })`): **refused like a lambda**, with a message suggesting a named fn whose body is the `over` call.
   - **Q2, what counts as a function name**: **any name a call `f(…)` at that point would resolve**, implicit
     parameters, effect members and fn-typed locals included, so the shorthand is exactly its lambda.
   - **Q3, a slot not yet typed** (`apply2(show over A | B, u)` with `apply2<T, R>(g: (v: T) -> R, x: T)`):
     **refused**, `call-over:fn-value-untyped`; checking fn-valued arguments after their binding arguments is a ROADMAP
     item.
   - **Q4, effect members**: "we should treat effect members like functions": `m@Effect(u) over …` and `m@Effect
     over …` are accepted.

8. **Review round 5's questions** (the user, 2026-12-02):
   - **Q5, the recursion defect**: first answered "stamps should in general not see themselves" with an explicit
     spelling to recurse (Q8), then **revoked by the user** on seeing that a recursive struct (`struct Tree { kids:
     List<Tree> } : Eq<self> by auto`) would need that spelling ("it seems more natural that you wouldn't need to
     specify recursion in that case"). The union case was reconsidered as Q9 (item 9). Q8 is withdrawn.
   - **Q6, a namespaced callee**: accepted (`Geo.area(s) over …`, `Geo.area over …`).
   - **Q7, sends**: "We should probably exclude all sends through over for now": `call-over:send`, call form and
     shorthand.

9. **Q9, the recursion defect, reconsidered** (**replaced by item 10**; the user, 2026-12-02, first chose option (a): "I like the generality"): **a stamp
   cannot call itself with its own parameters**, narrowed or not; calls on parts of them may reach it. Rejected:
   the earlier design's rule (drop any stamped union function that accepts a narrowed arm only by widening it),
   which also caught a loop through a second union but explains the defect by widening rather than by values not
   getting smaller. Recorded in `Compile-Time-Functions.md` when package 5 lands.

10. **Q9 and Q10 replaced** (the user, 2026-12-02): "I'm realizing that both this and the previous point apply equally
    to normal functions. This makes me think we shouldn't create a rule for either, but rather detect possible
    infinite recursions and emit them as warnings in the compiler, for both normal and stamped functions." No
    candidate is ever dropped for recursion; Q9's rule and Q10 are withdrawn.

11. **Q11, what the recursion warning detects** (the user, 2026-12-02: "let's do all three as part of this. We already
    have flow and deadlock analysis in the compiler, so it shouldn't be too much work"): (a) a call reaching the
    enclosing function, as callee or implicit fill, with its own parameters unchanged; (b) cycles of such calls
    across functions, stamps included; (c) unconditional recursion, every path calling the function itself, in the
    flow pass. Package 11.

12. **Q12, what "with its own values" means** (the user, 2026-12-02, option (2)): the same parameter in the same
    position at every argument, no argument whose type carries `Mut`, an empty effective effect list; `drain`,
    `repl` and `gcd(b, a)` stay silent. It governs detectors (a) and (b); (c) is unchanged.
13. **Package 0's inputs** (the user, 2026-12-02: "we can just add them to the sequence of work for this current
    project"): package 0 stages the superseded draft (`docs/language/Unions.md`, the six pages' link edits) as its
    input and deletes `UNION_DISPATCH.md`, `UNION_DISPATCH2.md` and `SUB_UNION_DISPATCH.md`, sweeping the ROADMAP
    references to them (section 13).

14. **Q13, a fn-typed argument and the recursion warning** (the user, 2026-12-02, option (i)): a fn-typed argument,
    or an implicit fn parameter forwarded to the call, counts like a `Mut` argument, so `loop_until(f)` passing its
    own `f` back stays silent (a lambda may carry mutable captured state).
15. **Go-ahead** (the user, 2026-12-02): "You may start with implementation and proceed without stopping. Just use
    the DISPATCH_OVER.md as a working document so that agents can pick up from where you left off if context is
    cleared." The docs review before code (decision 4, package 0) is folded into the run: package 0 lands first, and
    the user reviews the docs with the rest.

**Question raised by package 3** (answered 2026-12-03, item 16 below):

- **Q14. `T?` against an optional multi-arm union.** `struct Num { value: Int }`, `struct Txt { value: Str }`, `struct
  Nul {}`, `type Json = Num | Txt | Nul`, a user `fn eq(a: Json, b: Json) -> Bool`, `let j1: Json? = Txt { value: "a"
  }`, then `j1 == j2`. Refused today because `eq<T>(a: T?, b: T?)` is `T | None`, and a bare variable arm captures
  exactly one arm (`[type-union-spread]`, LANGUAGE_SPEC ~2224, user decision 2026-10-14); `T = Num`, then `Txt`
  fails. The same cause gives ROADMAP §0cf's `pick<?>` (with `show(j: Json?)`, `pick(None)` leaves `T` unbound, and
  Rust fails in code generation). (1) **`T?` takes every non-`None` arm**: a pattern that is exactly one bare
  variable plus `None` binds the variable to all the other arms when one arm will not do (unique, since `None` is
  matched alone; the plain one-arm match tried first, so mixed `Str in xs | Str | None` keeps its meaning); fixes
  `==`, `eq`, a generic `?eq`, `hash<T>(T?)` for `Set<Json?>` and `pick<?>`; `f(x)` over `(A | B)?` with `f<T>(T?)`
  then resolves as one call (`T = A | B`) instead of per arm; Rust needs a lend of a flat optional union into a
  multi-arm `T` (`rs-opt-borrow:cannot-lend` today). (2) std writes `eq<T>(a: ...T | None, b: ...T | None)` and the
  same for `hash`, the rule stays; needs `...T` to match a non-union argument and the same Rust work; `pick` with
  `T?` stays broken. (3) No rule change: `Json?` equality stays refused, a user may declare `eq(a: Json?, b: Json?)`
  in Json's file (package 4 allows it), the diagnostic names that remedy and `over`, and `pick<?>` becomes a checker
  error ("`T` is not determined"). Package 3's agent recommends (1).

16. **Q14 answered** (the user, 2026-12-03), a generalization of option (1): "when a parameter is written as a union
    between one type variable and one or more concrete types, then the type variable can take unions"; refined:
    "cases like `T | Box<C>` and `Ok T | Err S` are unambiguous as well … The main problem is when there are only
    type variables in the union", and "Let's _not_ spread tags over a union, but just complain about the ambiguity,
    like in the 'two Box arms' case." So: at most one bare variable arm, which takes the rest; every other arm takes
    exactly one argument arm, and several fitting is an ambiguity error. Package 3 builds it (section 17).
