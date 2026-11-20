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
  elements are root references. `proj(a, b)` is one link of two roots.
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

### 3.3 The roots of a type, and type variables

- **The roots of a type** are every root reference in it: its `proj`
  links, its struct `roots`, recursively. A small function on
  `Ty` (`roots_of`), used by the rules below.
- **A bare type variable binds only a type with no roots** (`roots_of`
  empty), so a projection or a view never hides inside `T`. This is the
  rule `proj-type-var:rooted` checks today, now read off the type.
- **`It(?i)`** is a type variable with a root slot: new
  `Ty::RootedVar { name, slot }`. Unifying it with a type binds `It` to
  the type and `?i` to `roots_of` that type (`None` if empty).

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
  `proj(squad, d) T`; `add(hurt, Mut Player {…})` binds `{squad}` and the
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
- **Links**: `proj(a) X <: proj(a, b) X`, and nothing else.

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
