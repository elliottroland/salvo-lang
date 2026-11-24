# ROOTS_IN_TYPES.md — roots in the checker's types: design note

An option-space document for the user's decision of 2026-11-20 (ROADMAP
§0ce): **roots become part of the checker's `Ty`, and the P1 lowering
(`salvo_syntax::roots`) retires.** It is written for review before
anything is built; once decided and built, its record goes to COMPLETED.md
and this file is retired.

## 1. Why

The language says every projection type names its roots
(docs/language/Projections.md). The checker's `Ty` cannot say that today:

- `proj` is a `Qual` named `proj` with **no arguments**. `proj(squad) Str`
  and `proj(names) Str` are the same `Ty`.
- Roots live in three other places: the AST (`TypeRef.from` on a `proj`
  ref; a struct use's leading bare-name value arguments, `Window<T>(d)`),
  the **fate links** of each binding (`FateLink.root_id` plus its path,
  `crosses`, `elem_idx`, `views`, `at`, `apart`), and `positions.rs`,
  which fills in a result's roots when none are written.
- P1 bridged the gap with a syntax-level lowering: `proj(?r) T` becomes
  `T canbe proj` before the checker sees it.

What that costs (each recorded in ROADMAP §0ce):

1. A slot's identity is gone after lowering, so the `root = x` override, a
   slot bound to a *set* of roots, and one slot shared between a fn type and
   its enclosing signature have nothing to attach to.
2. Fn types cannot name their result's roots by parameter (the user's
   option (a) for R5's DECISION).
3. Rules that should be read off a signature are keyed on names instead:
   only a function called `next` hands out places in its view's roots
   (checker `answers_places_in_roots`, Rust `FnState::iter_places`).
4. Collapsing a chain (`get(hurt, 0)` is `proj(squad) …`) is done on fate
   links in `links_for_value`, with the list's link kept `apart`, because
   the type cannot say "a projection into `squad`".
5. Transitional items in WIP.md: a type variable slotted anywhere in a
   signature is opted in whole; `copy`'s `keep_top`; the printer re-slots
   lowered signatures (`SigPrint`).

## 2. Today's precedent: dependent qualifiers

`Idx(xs) Int` and `KeyOf(m) K` already put places in types:
`Ty::ValueRef { path, roots, at }` is a qualifier's value argument. In a
signature it is a **template** (`path` = a parameter's name, `roots`
empty); where a claim attaches to a value in flow, `roots` holds the fate
root ids and `at` the projection of each root (`Idx(p.a)` vs `Idx(p.b)`).
A call substitutes parameter names by its arguments' places. Mutation of
the depended-on value strips the claim.

A projection is the same kind of fact: a claim about *where a value
lives*. So the proposal reuses that shape.

## 3. Proposal

### 3.1 A root, a link, a projection

- **A root reference** is one of: a place (`ValueRef`, exactly as for
  dependent qualifiers), a **slot** `?r` (new: `Ty::RootSlot(String)`,
  signatures only), or a **fn type's own parameter** by index (new:
  `Ty::RootParam(usize)`, inside fn types only; §3.5).
- **A link** is a set of roots, "one of": new `Ty::Link(Vec<Ty>)` whose
  elements are root references. `proj(a | b)` is one link of two roots.
  `None` is not stored: a link that would contain only `None` disappears.
- **A projection type** keeps `proj` as a `Qual`, now with arguments: the
  links of its chain, **outermost first**. `proj(squad) Mut Player` is
  `Qualified { quals: [Mut, proj[Link[squad]]], base: Player }`;
  `proj(list) proj(?r) T` is one `proj` qual with two links,
  `[Link[list], Link[?r]]`. One qual per type keeps `Qualified`'s
  invariants (quals sorted by name, one per name, base never qualified).
  `Mut` stays where it is: it is about the value at the end of the chain.
- **Normalization**: a `proj` qual with no links is removed (so
  `proj(None) T` is `T`); a link whose roots are all `None` is dropped.
  **Collapse** is a normalization too: when a link's inner neighbour holds
  only real roots (not slots), every link outside it is dropped, so
  `proj(hurt) proj(squad) X` is `proj(squad) X` as soon as both are known.
  Inside a generic body `proj(list) proj(?r) T` stays two links.

### 3.2 Struct roots

A struct's roots (`struct ListIter<T>(l)`, `Window<T>(d)`) get **their own
field on `Ty::Named`** (user, 2026-11-20): `Named { name, roots, args }`,
`roots` a list of links in the struct's declared order, empty for a type
with none. `ListIter<proj(squad) Mut Player>(hurt)` is `Named { name:
"ListIter", roots: [Link[hurt]], args: [proj[Link[squad]] Mut Player] }`.
Chosen over leading `Link` arguments because a site that reads a struct's
type arguments by position would silently read a root instead; with a
field, every construction and exhaustive pattern (~470 sites) is visited by
the compiler.

Written, the roots are separated by commas and a link's places by `|`
(user, 2026-11-21, Q-F3): `Pair<Int, Int>(xs, ys)` is two links of one
place each, `Two(t | s)` one link of two places, as `proj(t | s) X` is.

### 3.3 The roots of a type, and type variables

- **The roots of a type** are every root reference in it: its `proj`
  links, its struct `roots`, recursively. A small function on
  `Ty` (`roots_of`), used by the rules below.
- ~~**A bare type variable binds only a type with no roots**~~ —
  **superseded by §5** (user, 2026-11-21): a type variable binds any type,
  projections and views included; `proj(r) T` and `T` are unrelated
  types (invariance), and roots are written only where §5.4 says they
  must be.
- **`It(?i)`** is a type variable with a root slot: new
  `Ty::RootedVar { name, slot }`. Unifying it with a type binds `It` to
  the type and `?i` to the type's **own** roots (a struct's declared roots,
  a projection's outermost link; `None` if it has none). *Revision 9,
  Q-G7*: point 14 bound `roots_of`, every root nested in the type.

### 3.4 Slots and binding

- In a signature, `?r` is a `Ty::RootSlot("r")` wherever written (params,
  result, fn types inside, group spread arguments); one name is one slot.
- `unify` gains a **root substitution** beside the type substitution
  (`HashMap<String, Ty::Link>`): unifying `proj[Link[?r]] T` with
  `proj[Link[squad]] Mut Player` binds `?r := {squad}` and `T := Mut
  Player`; with an owned `Player` it binds `?r := None` (the `proj` qual is
  absent, which is `proj(None)`). Collapse runs before binding, so `hurt`'s
  elements bind `?e := {squad}`.
- **A slot used more than once binds the join of what its occurrences
  say** (user, 2026-11-20), as a type variable does: the union of their root
  sets, `None` adding nothing. Each argument is then checked against the
  substituted parameter type by ordinary subtyping (§3.9). So
  `pick(get(squad, 0), d, c)` with `fn pick<T>(a: proj(?r) T, b: proj(?r)
  T, first: Bool) -> proj(?r) T` binds `?r := {squad, d}` and answers
  `proj(squad | d) T`; `add(hurt, Mut Player {…})` binds `{squad}` and the
  owned temporary fails `proj(squad) Mut Player` (the owner rule's error);
  `add(hurt, get(other, 0))` binds `{squad, other}` and `hurt`'s `Mut
  List<proj(squad) …>` fails the writable container's exact element type.
- **The override** `root = squad` is an explicit entry in the root
  substitution, checked against what the arguments bind.
- **Substitution** of the result replaces slots by their sets, then
  normalizes (drops `None`, collapses).

### 3.5 Fn types name their result's roots by parameter

Inside a `Ty::Fn`, a root that names one of the fn type's own parameters is
`Ty::RootParam(i)`: `(xs: Mut Array<Int>, ys: Mut Array<Int>) ->
Pair<Int, Int>(xs, ys)` is `Fn { params: […], ret: Pair[Link[RootParam 0],
Link[RootParam 1], …] }`. Fn types compare by index, so parameter names
do not matter, and calling a fn value substitutes argument places for the
indices exactly as a declared fn's parameters are substituted. A
declaration's `FnDecl::ret_roots` becomes the same fact read off its type.

### 3.6 What the flow side keeps

The **type** says which roots a value may live in; the **flow pass** still
decides whether it is still valid there. Fate links stay as the per-binding
precision the type does not carry: the path inside the root, `crosses`,
`elem_idx`, `views`, `at`, `apart`. What changes is that a link's *root
identity* comes from the value's type (the `ValueRef.roots` of its links,
filled when the value is bound), not from the inference in
`links_for_value` and `positions.rs`. Poisoning, `Disjoint`, per-position
and per-arm precision, and P3's claim stripping keep working on links.

### 3.7 What retires

- `salvo_syntax::roots` (the lowering), `SigPrint`, `keep_top`, the
  `canbe proj` opt-in kept internally, and every transitional item that
  exists because of them.
- `positions.rs`'s default lends for results (a result names its roots or
  it has none) and the result-root inference in `[proj-infer]`.
- The name-keyed `next` rules: "hands out places in its view's roots" is
  read off a signature whose result is rooted in its view parameter's
  slots, whatever the function is called.
- Collapse on fate links (`links_for_value`'s `collapse`, the `apart` list
  link) becomes the normalization in §3.1.

### 3.8 Backends

- The IR's types carry links, so the Rust backend reads a function's slots
  off its signature: one hidden root parameter per slot (the user's
  2026-11-20 choice), a slot lying within another getting none. The
  Kotlin backend erases links, as it erases `proj` today.
- `salvo dump`, hover and diagnostics print types with their roots.

### 3.9 Subtyping (user, 2026-11-20)

- **A read-only target is covariant**: `X <: Y` ⟹ `proj(r) X <: proj(r)
  Y` when `Y` carries no `Mut`. This includes a writable place standing
  where a read-only projection is expected (`Mut X <: X`).
- **A writable target is invariant**: `proj(r) Mut X <: proj(r) Mut Y`
  only when `X = Y`; otherwise a write through the supertype could put a
  value the place's own type forbids (a provenance qualifier such as `Ok`
  survives a write).
- **Links**: `proj(a) X <: proj(a | b) X`, and nothing else.

### 3.10 Tests

Root grouping (joins, collapse, slot binding, chains) is visible in
`type?`/`type!` once roots are in `Ty`. Flow facts the type does not carry
get their own pair (user, 2026-11-20), built as `type?`/`type!` are:
compile-time only, flow-neutral, nothing at run time.

- **`proj?(place)`** reports, for each root of the value's type, where the
  value sits in it and whether it is live or poisoned there, and for a
  poisoned root the event and its line. A diagnostic of its own kind,
  shown as a warning, never failing a build; test data asserts it as
  `//~ proj[…]`.
  ```salvo
  let p = get(hurt, 0) ?: return
  proj?(p)          // proj of `p`: squad at [?] live
  add(squad, Mut Player { name: "Cy", hp: 1 })
  proj?(p)          // proj of `p`: squad at [?] poisoned by `add(squad, …)` at line 4
  ```
- **`proj!(place: roots)`** checks, when compiling, which roots the value
  has live at that point, writing roots as quasi-qualifiers, and is
  **exhaustive** like `type!` (user, 2026-11-20): `proj!(z: names)` says
  `z`'s live roots are exactly `names` (so a poisoned or absent `tags` needs
  no mention), and `proj!(x: None)` says it has none. Positions are not
  asserted.

## 4. Questions for the user

Decided 2026-11-20: one `proj` qual holding the chain (1); struct roots as
a field (2); slots join (3); the subtyping of §3.9 (4).

5. **Order of the build**: (1) the representation and lowering of written
   types into it, behind today's behaviour; (2) slots in `unify`, the
   override, slot joins; (3) the roots.rs lowering retired; (4) fn-type
   result roots; (5) fate links taking their roots from types, and the
   inference in `links_for_value`/`positions.rs` retired; (6) the
   backends reading links (per-slot roots on Rust); (7) the name-keyed
   rules retired. Each step green on its own.
6. *Decided:* `proj?`/`proj!` as in §3.10.

## 5. Generics bind projections (user, 2026-11-21)

### 5.1 The change and why it is sound now

Point 7 of 2026-11-18 ("a type variable never binds a projection") was made
for three reasons, none of which was `X <: proj X` (retired separately the
same day so that mixed values are written):

1. **Escape**: a generic body might send a `T` to an actor or keep it, and a
   deduction (`=> !x`) cannot say which.
2. **Rust needed the root** to do anything with a position.
3. The explicit-roots redesign wanted **one uniform rule**.

The user's direction (2026-11-21): *"It doesn't matter whether each T is an
owned value or a position as long as f can turn it into a U. What's
important is that projections are invariant with bare types."* Roots are
written where two parameters share a place, or where a value keeps a place
past the call (*"specifying roots is what allows two parameters to access a
shared place … if the function does not declare explicit roots then there
can be no sharing"*); everywhere else a type variable carries a projection
like any other type. The answers to the three reasons are §5.5 (escape),
§5.3 and §5.7 (Rust: a generic body never resolves a `T`, so it needs no
root), and §5.4 (the uniform rule is now *when* roots are written).

What stays: everything in §3 except §3.3's bare-variable bullet; slots,
`It(?i)`, struct roots, the slot join, collapse, §3.9's subtyping,
`proj?`/`proj!`, `type!` exactness, the name-clash refusal, `copy` stripping
one level, per-slot hidden roots on Rust for the slots that remain.

### 5.2 Binding

- **A type variable binds any type**: a projection (`proj(squad) Mut
  Player`), a view struct (`ListIter<Mut Player>(squad)`), a mixed union
  (`proj(names) Str | Str`), or an owned type. `proj(r) T` and `T` stay
  unrelated: a `Mut List<T>` bound to `Str` refuses a `proj(xs) Str`
  element, and a `Mut List<T>` bound to `proj(xs) Str` refuses an owned one
  (the owner rule's error, as today).
- **A slot pattern destructures one level**: unifying `proj(?r) T` with a
  projection binds `?r` to its outermost link (after collapse) and `T` to
  what is under it; with an owned value, `?r := None` and `T` the value's
  type (§3.4, unchanged). So `copy<T>(value: proj(?root) T) -> T` still
  strips one level, and a bare `x: T` does not. **A bare `T` beside a slot
  over it is therefore the element type** (`Mut Player` for `hurt`'s
  elements): a result that answers the place must write the slot
  (`remove_first(list: Mut List<proj(?r) T>) -> proj(?r) T?`), and only a
  signature with no slot over `T` can leave `T` to carry the projection.
- **A bare `x: T` that another occurrence binds lends** (today's order,
  [proj-generic-lend]): where an occurrence of `T` that is *not* a bare
  value parameter (`Mut List<T>`, `T?`, a callback's parameter) binds `T`
  to an owned type, a projection at a bare `x: T` is lent:
  `add(owned, get(xs, 0) ?: …)` into a `Mut List<Str>` binds `T := Str`
  from the list and lends the projection, so the store is
  `proj-consume:moved` ("`copy` it"), as today. **Otherwise the bare
  occurrences join** (§3.4's join, §3.9's variance), and when one of them
  is a projection, **an owned place among them stands for its place**, as
  at a slot (§3.4): `pick<T>(a: T, b: T, first: Bool) -> T` given
  `get(squad, 0)` and the local `d` binds `T := proj(squad | d) Mut Player`
  with no slot written; given two owned places, `T` is their owned type, as
  today. **Given a projection and a temporary** (an owned value that is no
  place: `expect_eq(get(xs, 0) ?: "", "a")`, `eq(p, Player {…})`), `T` is
  the temporary's owned type and the projection is lent, as today, rather
  than the mixed union `proj(xs) Str | Str` (which would change what `?eq`
  is found for, and which Rust does not always render: rustc E0282 in some
  calls today). *Changes
  Q2 of 2026-11-17*, which lent a projection at every bare kept `x: T`
  (§5.8, Q-G1).
- **A type variable at a writable target** (`x: Mut T`) bound to a place
  writes the place's root: `each(hurt, (p) -> p.hp = 1)` writes `squad`.
  Whether a bare `(x: T)` callback may do so is K5 (a)'s question (§5.8,
  Q-G2); until decided it stays read-only.

### 5.3 What a generic body can do with a `T`

Nothing reads through a `T` in a generic body: `T` is opaque (no bounds).
The body stores, moves, returns and passes `T` values, and takes places of
them (`proj(xs) T` for an element of its own `xs: List<T>`), which it
resolves against its own parameters. **Reading through a `T` that is a
projection is done only by fn values** (callbacks, implicits such as `?eq`,
`?to_str`, `?Next`), and those are built **where `T` is concrete**: at the
call site, or inside a function that declares the root (§5.4). This is
what makes generics over projections need no root parameter.

### 5.4 Held and handed roots, and when roots are written

A value's type names the roots it reaches. Each root is either:

- **handed**: it is a declared slot of a signature (`?l` in `It(?l)`,
  `proj(?l) T`, a fn type's parameter `x: proj(?l) T`) or a struct's
  declared root (`Filtering<It, T>(l)`). The holder takes it **per call**:
  a fn with a slot is passed the root at each call; a struct's member
  functions take its declared roots at each call (`next(t: Mut
  Filtering<It, T>(?l))`), as `ListIter`'s `next` does today. Between calls
  nothing is held, so a write to the root between calls invalidates only
  what today's position rules say (a shape change, not a field write).
- **held**: every other concrete root the value reaches. **A fn value
  holds** every concrete root its type names (its parameters' and its
  result's) and every place it captures by name (today's
  [fate-lambda-view], extended from captures to the fn value's type). **A
  struct holds** what its fields and type arguments hold. A held root
  makes the holder a **view** of it under today's view rule: reads share; a
  write to the root while the holder is live invalidates the holder, so its
  next use is refused (user, 2026-11-21: "follow the same view rule
  consistently"). Data that is only positions (`List<proj(squad) Mut
  Player>`) follows today's position rules; holding is about fn values and
  what keeps them. Since a closure built inside a call may capture what the
  call was given, a call's result or writable argument whose type may hold
  a fn value holds the roots of the arguments the call consumed (or, from
  Q-G1, borrowed at a bare `x: T`), unless a slot already carries them or
  they already flow into the result as a moved view (`later<T>(x: T,
  ?to_str) -> () -> Str` over a projection). Likewise a container holds
  what a fn value stored into it holds, and a `use` what its handler's
  constructor arguments hold.

A lambda **reaching a place through a parameter** whose written type is a
slot (`keep: (x: proj(?l) T) -> Bool`) is handed it; the lambda writes
nothing (the slot is the enclosing signature's, so `(q) -> q.hp < 5` is
typed from the expected fn type; user, 2026-11-21: "if T is already tied to
a root elsewhere in the surrounding function, then it's implied in the
lambda as well"). A lambda reaching a place **by name** holds it.
*Parked (user likes it, later):* a by-name capture whose root is also handed
through a parameter slot could be handed too (`(q) -> q.hp < squad[0].hp`
against `x: proj(?l) T` with `?l := squad`).

**When a signature writes roots** follows (the user's independence rule):

1. **It keeps a fn value over the source past the call** and the caller
   may write the root meanwhile: the std adaptors, which all store `step:
   copy(next)` (a fn value over the source), and four of which also store a
   callback over its elements (`Mapping`, `Filtering`, `TakingWhile`,
   `SkippingWhile`; `Taking` and `Skipping` store `step` and a count).
   Written with the source's two roots kept apart, as std keeps `?i` (the
   iterator's) and `?e` (its elements') today, so `filtering(iter(hurt), …)`
   does not join `hurt` and `squad` into one root (which needs `It(?i)` to
   bind the iterator's own roots, not every nested one: Q-G7):
   ```salvo
   export struct Filtering<It canbe linear, T, [E]>(i, e) : Next<self, proj(e) T, [E]> canbe Mut {
       src: It(i)
       step: (s: Mut It(i)) [E] -> Emitted proj(e) T | Finished
       keep: (x: proj(e) T) [E] -> Bool
   }
   export fn filtering<It canbe linear, T, [E]>(
       it: It(?i), keep: (x: proj(?e) T) [E] -> Bool, ?Next<It, proj(?e) T, [E]>
   ) [] -> Mut Filtering<It, T, [E]>(?i, ?e) => !it, !keep
   ```
   `for p in filtering(iter(squad), (q) -> q.hp < 5) { p.hp = 10 }` then
   checks and runs on both backends. Without the roots it is refused at
   the second `next`: the `Filtering` holds `squad` through its kept
   `keep` and `step`, and `p.hp = 10` wrote it.
2. **Two arguments of one call reach one root and one writes**, as an
   iterator and a writing callback over it: `each_mut(it: Mut It(?i), f:
   (x: proj(?e) Mut T), ?Next<It, proj(?e) Mut T>)` (the elements' slot
   `?e`, as std writes it today). Without the slots, `f` would hold `squad`
   writably and `?Next` hold it for reading, which is
   `proj-independent:shared` at the call. ~~`update(list: List<Mut T>,
   index, f: (elem: Mut T))` is the same case over a list of places, so it
   gains a slot~~ (*withdrawn by the orchestrator, 2026-11-24, building
   WP-S2*): over a list of places `update` hands `f` a position in `hurt`
   while `f` may capture `squad`, and positions do not borrow their root
   (a fn reaching a root holds a borrow of it, J5), so nothing is shared;
   over an owned list `f` gets `&mut squad[i]` with no capture. `update`
   stays unslotted.
4. ~~**It keeps fn binders over its elements**~~ (*withdrawn by the user,
   2026-11-21*: a keyed container holds its binders' roots, and a write to
   the root invalidates it under the view rule, which hashing needs; no
   slot): the keyed containers
   (`Set<T>(?hash, ?eq)`, `Map`, `SortedSet<T>(?cmp)`, …) keep their slots,
   since a set of positions keeps `?eq`/`?hash` over them for its life
   (rule 1's case, in a type).
3. **It strips one level** (`copy`), or **names a parameter's place in its
   result** (`proj(xs) T`, a parameter root, needs no slot).

Everything else writes bare type variables: `filter`, `map`, `to_list`,
`get`, `first`, `contains`, `sort`, `eq`, `hash`, `to_str` and the other
functions that neither keep a fn value nor hand one root to two
arguments. **The written type wins** ([inference-written-wins]): a slot is
never inferred; a signature that needs one and lacks it is refused at the
call that shares (rule 2) or at the use that follows the write (rule 1).

### 5.5 Escape

A value leaves its roots' scope by a send, or by being kept in state that
outlives the call: a handler's state, or an actor's.

- **Actors are closed**: a spawned actor's and a protocol's generics are
  refused, private send members have no generics, message parameters are
  `actor-sendable` (views refused), and a `Reply<T>` is minted only from a
  sendable member type, so a generic body's `send(out: Reply<T>, x: T)`
  cannot have `T` bound to a projection (review 9.1 verified the code
  paths).
- **Handlers are not** (review 9.1, B2): a generic handler's type argument
  may bind a projection today, because the call rule does not run at a
  `use`: `use Keep<proj(xs) Str>()` with a state field `held: Mut List<T>`
  (or a constructor argument `seed: T`) is accepted, and after
  `remove_first(xs)` Kotlin prints the removed element while Rust fails in
  rustc (E0597, E0502). An existing [backend-never-wrong] defect, which
  free binding must not widen. Two ways to close it (Q-G5):
  (a) **a handler's type arguments never bind a type that is or holds a
  projection** (`roots_of` non-empty; refused at the `use` and at the
  handler's construction, the message pointing at `copy(…)`);
  (b) a `use` holds its handler's roots under the view rule for its scope.
  Recommended: (a); a handler is installed for a scope and its state is
  the handler's own, and Rust has no rendering for (b) (a handler's state
  borrowing a caller's place across its `use` block). A `use Keep<T>()`
  inside a generic body, where `T` may be a projection, is accepted: its
  scope lies inside the call, so it cannot outlive the caller's roots.
- **A handler's constructor arguments** (review 9.2, B7) are the view rule's
  already: `use H(() -> copy(get(xs, 0) ?: "none"))` builds a handler
  holding a lambda that captures `xs` ([fate-lambda-view]), so the `use`
  holds `xs` for its scope and each member call is a use of it; today the
  checker accepts `remove_first(xs)` followed by a member call, and Rust
  prints `a` where Kotlin prints `b`. An existing defect; WP-Q closes it
  with the held rule (a `use` holds what its constructor arguments hold).

### 5.6 Mixed values and callbacks' results

- **A callback answering a projection binds its result variable to it**
  once nothing else needs a slot there: `map(it, f: (x: T) -> U) -> Mut
  List<U>` collects `proj(names) Str` with `U := proj(names) Str`, and a
  mixed `(w) -> get(names, 0) ?: w` binds `U := proj(names) Str | Str` (the
  owner rule applies to the list as to any mixed value). This makes the
  user's 2026-11-21 answer 5 (`f: (x: T) -> proj(?u) U`) unnecessary at the
  end state (Q-G3); it is still built in C2, where a body's `Mut List<U>`
  would not fit the slotted result, and dropped in S.
- **A slot pattern against a mixed union binds arm by arm** (Q-G8): each
  arm of the argument is matched separately against `proj(?r) T` (a
  projection arm binds its root and its base, an owned arm `None` and
  itself), the slot joins the arms' roots, `T` joins their bases, and a
  substituted occurrence is rebuilt arm by arm. So `copy(proj(xs) Str |
  Str)` answers an owned `Str`, `map`'s `proj(?u) U` over a mixed callback
  collects the mixed union, and `add(views, label(1))` into a `Mut
  List<proj(names) Str>` still refuses the owned arm (the owner rule). The
  alternatives are the whole union binding `T` with `?r := None` (then
  `copy` of a mixed value copies nothing) or a refusal.
### 5.7 Backends

- **Kotlin** erases projections; a type variable bound to one is a
  reference, as an owned value is. Nothing changes but the callbacks a call
  site now builds (below), which Kotlin renders as it renders any lambda.
- **Rust**: a type variable bound to a projection is rendered as the
  projection's representation (a position or a borrow), and rustc
  monomorphizes. A generic body never resolves it (§5.3), so it takes **no
  root value**. Three things are new:
  - **Callbacks are resolved at the call site.** Where a call binds `T` to
    a projection, each fn value over `T` (a lambda, a named fn passed by
    name, an implicit) is wrapped at the call site into one over the
    representation that resolves against the root the call site has,
    capturing it (`|x: &Pos| keep(&squad[*x])`). Today's in-body
    rebinding (`|x| f(x.elem(&*__r0_))`, [rs-canbe-proj]) remains only for
    declared slots. The capture is exactly §5.4's "held", so rustc's
    borrow rules and Salvo's view rule refuse the same programs.
  - **Places of a `T` collapse at instantiation.** `get<T>(xs: List<T>, i)
    -> proj(xs) T?` at `T := proj(squad) Mut Player` is `proj(squad) Mut
    Player` (§3.1's collapse), so the generic body's "position into `xs`"
    must become the stored position. The body is therefore generic over how
    its `T` is held, through a **new trait, not today's `Proj`** (whose
    `elem` takes the root, and whose `impl<E> Proj<(), E> for E` treats an
    owned element and a borrow alike where collapse must tell them apart):
    a place trait with an associated `Place` type and a marker parameter
    for owned, borrowed and position elements, chosen at each call, so a
    place of `T` is built as `T::place_in(xs, i)` (the stored position when
    `T` is one, a position into `xs` when it is owned, the borrow when it
    is a borrow). Which type variables need the bound: those under a link
    in the signature (`proj(xs) T`, `List<proj(it) T>`). **This is the
    largest backend risk**; WP-J0 designs it, reviewed to agreement.
  - **Fn-typed struct fields over a declared root** (`keep: (x: proj(e) T)`
    in `Filtering(i, e)`) are closures taking that root per call, which
    the struct's member functions pass; the struct is generic over the
    roots' types.
- **Mixed unions at a type variable** fail rustc (E0282) in some calls
  that bind a bare `T` to one today (an existing defect, ROADMAP; others
  render, `run/types/union_text.sv`). J0 designs their rendering; nothing
  new refuses them meanwhile.
- Root values are passed only for declared slots, as decided (one hidden
  root per slot, bundle later).

### 5.8 Questions for the user

*Decided 2026-11-21: the user took every recommendation below (Q-G1–Q-G8);
Q-G5 is option (a).*


- **Q-G1** The binding of bare `x: T` occurrences (§5.2): lend a projection
  where a non-bare occurrence or a temporary bound `T` to an owned type;
  otherwise join the bare occurrences, an owned place among them standing
  for its place when one of them is a projection (recommended; it is what
  lets `pick` drop its slots, and `expect_eq(get(xs, 0) ?: "", "a")` stays
  `T := Str`). Variants: let a temporary join too (then that `expect_eq` is
  over the mixed union `proj(xs) Str | Str`); or keep 2026-11-17's Q2 and
  lend a projection at every bare kept `x: T` (then such functions keep
  their slots).
- **Q-G2** A bare `(x: T)` callback lends read-only even where `T` binds a
  place (K5 (a), today), or may write the place's root (the write goes to
  `squad`, not to the callee's container, and the lambda holds `squad`
  writably). Recommended: keep read-only now and revisit once WP-J renders
  call-site callbacks, since lifting it changes what Rust passes.
- **Q-G3** Confirm that answer 5 (`f: (x: T) -> proj(?u) U`) is built in
  C2 as decided and dropped in WP-S for a plain `f: (x: T) -> U` with `Mut
  List<U>`, once generics binding projections make it unnecessary.
- **Q-G4** The std adaptors declare their source's roots (§5.4 rule 1:
  `Filtering<It, T, [E]>(i, e)` and the five others) so a loop over them may
  write through its elements (recommended), or stay rootless (simpler
  signatures; such a loop is refused).
- **Q-G5** Handlers (§5.5): (a) a handler's type arguments never bind a type
  that is or holds a projection (recommended), or (b) a `use` holds its
  handler's roots under the view rule for its scope.
- **Q-G6** Confirm the held rule's reach (§5.4): a fn value holds every
  concrete root **its type** names (its parameters' and result's), not only
  the places it captures by name as [fate-lambda-view] says today, so a
  lambda over `proj(squad)` positions is a view of `squad` even when it
  captures nothing.
- **Q-G7** `It(?i)` binds the type's **own** roots (a struct's declared
  roots, a projection's outermost link) rather than every root nested in it
  (point 14's `roots_of`), so `ListIter<proj(squad) Mut Player>(hurt)`
  binds `?i := {hurt}` and its elements' `?e := {squad}` stay apart
  (recommended; needed by §5.4 rule 1's two-root adaptors and by Rust's one
  hidden root per slot), or keep `roots_of` (then a two-root adaptor over
  `iter(hurt)` joins `hurt` and `squad`, which Rust cannot pass as one
  root).
- **Q-G8** A slot pattern against a mixed union binds arm by arm (§5.6;
  recommended), or the whole union binds `T` with the slot `None`, or it is
  refused.
