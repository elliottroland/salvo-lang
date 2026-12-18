# How projections render, and why `add` poisons them

A decision record (2026-11-15). It explains how a projection is spelled in
generated Rust, which of two renderings the backend uses where, and why the
language rule "every shape change of a root poisons the projections into it,
`add` included" follows from that choice. Read it before changing the
rendering of `proj`, before proposing that some operation *preserve*
projections, or before adding a `preserve proj` clause. If the decision is
ever reconsidered, start from the costs listed here and show how each is
met.

The user-facing design is [Projections](../language/Projections.md). The
backend rules are `[rs-path]`, `[rs-loc]` and `[rs-borrows]` in
BACKEND_SPEC.rust.md; how generic code renders projections (hidden roots
per slot group, call-site callbacks, `Placed`) is `[rs-slot-root]`,
`[rs-generic-proj]`, `[rs-place]` and `[rs-mixed-arg]` there, and the
reasoning behind it is COMPLETED.md's "Design record: Rust rendering of
roots in types".

## The two renderings

A projection `T in c` is a view of a place in `c`. Rust has two ways to
spell one:

| rendering | what it is | can be written through | survives a change to `c`'s shape |
|---|---|---|---|
| **borrow** | `&T` (or `&mut T`), a pointer into `c`'s storage | only as `&mut`, and then nothing else may touch `c` while it lives | no: a reallocation or a move dangles it, and rustc refuses the program before that |
| **position** (a *path*) | the dynamic steps from `c` to the place (`usize` for a list, a slot for a map, a tuple for a nested place), resolved against `c` at each use (`c[h].f`) | yes: `&mut c[h]` is created at the use and dropped after it | as data, yes; as a *meaning*, only if the change moved no element the path names |

Kotlin has one rendering, the object identity, and no rendering for a scalar
place; since a scalar has no `Mut`, no writable projection of a scalar
exists, and Kotlin never needs a path.

## What the backend does today

- A **parameter** is a borrow, whatever is passed: the caller materializes
  it at the call (`show(&xs[h])`, `heal(&mut squad[h])`). Nothing is held
  across statements, so this is never the question.
- A **held** projection, bound to a local, stored in a list, held in a
  struct's field, or carried by an iterator, is rendered by the declared
  result type of the locator that produced it ("one face per fn, chosen by
  the type, never per call site"):
  - a result `Mut X in c`, or `T in c` over a type parameter `T`
    (which may be instantiated at a `Mut` type), makes the fn a **path fn**:
    it answers position data, and every use re-resolves;
  - a concrete read-only result `X in c` makes the fn a **reader**: it
    answers a borrow, as readers always have.
- A writable view (a struct with a `Mut … in d` field) is its positions,
  with no borrow inside, and a fn taking one receives the root alongside as
  a hidden parameter, the rendering anchored `in c` parameters have
  always had.
- A **read-only local that stays partly usable** after a change to one of
  its roots (user decisions K1 (a) and K4 (C), 2026-11-18; built R3) is
  positions too (`[rs-proj-partial]`): a value over several roots (a tuple
  of picks, `zip`'s pairs, a `Pair<T, U>(xs, ys)`) or a mixed one
  (`Str in xs | Str`), wherever the flow pass lets a read of it stand
  after such a change. A borrow has one lifetime for everything it holds,
  so after a change to one root rustc refuses every later read of the
  value; a position (`crate::seq::At`: an index into a list root, or a
  constant) holds no borrow, and the local's binding knows each position's
  root. A call's borrows are turned into positions where the local is
  bound (each element's index, from its address), so functions keep one
  Rust type per Salvo type: parameters and results stay borrows.
- An **iterator** holds a borrow of what it walks, except a walk whose
  places are written (`[rs-iter-place]`, P4 of the explicit-roots run;
  without copying since WP-M): it is held apart from the list it walks,
  each step made over the list for that step only and answering the
  position, by value, of what it found (over a list of positions, the
  position it holds, copied out), and each element is a handle into the
  source. Which calls make such a walk is read off the maker's signature
  (one list parameter, a struct rooted in it answered), not its name. Handed to a generic fn whose
  callback writes the elements (`each_mut`), or to an adaptor (`filtering`,
  `taking`), the walk is positions too, and the root travels as a hidden
  parameter. No callback holds the root, so an adaptor's `keep` reads it at
  each step while the loop body writes it between steps; a call handed two
  walks of writable places is refused.
- **A generic fn takes one hidden root per slot group** (`[rs-slot-root]`,
  WP-J3). Slots that lie within one another (a chain `T in ?root & ?l`, a struct's root over its type arguments, a step `It(?i)` answering
  `T in ?e`) are one group, and a group takes a root (`__r{k}_:
  &__R{k}_`, `&mut` where a callback writes through it) only where values
  under it reach the body held: a list's elements, whose callbacks the body
  rebinds over the root on entry (`[rs-canbe-proj]`), or an iterator's
  emissions, whose root the body hands to every fn type it calls. The
  caller passes the root its positions are in, or `()` when they hold
  none. A group root is the bundle of P4b with a name per group. A struct
  handing its declared roots to its fn fields (std's adaptors,
  `Filtering<It, T>(i, e)`) takes one too, `Filtering<It, T, E, __R0_>`, and
  the fns over it hand it to the field calls (`[rs-slot-root]`). A slot at a **top-level lent
  parameter** (`pick<T>(a: T in ?r, b: T in ?r, …) -> T in ?r`)
  takes no root: `T` is the borrow `&X` where every occurrence is read
  only, and the position where one is written (`pick::<usize>(&h1, &h2,
  …)`).
- **A struct handing its fns places of several roots** (`[rs-root-bundle]`,
  U7; the model's point 16): `mapping(iter(squad), (q) -> b0)` with `b0` in
  `bench` hands its `f` places of `bench` and its step places of `squad`.
  The bundle a call passes is then the tuple of the roots, chosen per call
  (sorted by name, so every call over the struct's type makes the same
  one): `&(&bench, &squad)`, of type `(&Vec<Player>, &Vec<Player>)`. The
  generic fns and the struct's own members hand it on unread, as any
  bundle; the closures the caller writes unpack it (`let bench =
  __b_.0;`), and a read-only place they capture is held as its position in
  its root, so no kept closure holds a borrow. The roots are shared
  borrows only: the checker refuses a writable place of another root
  there (a producer's callback capturing `Mut` data).
- **A type variable no slot touches, bound to a projection**
  (`[rs-generic-proj]`, WP-J5), is what the caller holds: the borrow for a
  read-only projection (`count_owned::<&str>(&long)`), the position where
  an argument holds positions or the signature writes the variable
  (`bump::<usize>(&mut hurt, …)`). The generic body never reads through
  `T`, so it is emitted once for owned values, borrows and positions
  alike. Each fn value over a position is built **at the call** over the
  position, resolving it in the root it captures (`&mut |q| { let mut q:
  usize = *q; squad[q].hp < 2i32 }`; a named fn inside a wrapper), and
  the call's other arguments are evaluated first, so the closures over the
  root are built last. What a closure captures is a borrow, so a callee
  that may **keep** a fn value over the variable (in its result, or a
  consumed or writable parameter) is refused (`rs-generic-proj:shape`: a
  kept closure is `'static`), and so is a capture beside another argument
  that borrows the same root, except a lent Copy scalar read through it,
  copied out before the closures are built.
- **A place of a `T` collapses where the call binds `T`**
  (`[rs-place]`, WP-J4): a locator answering a place of its own `T` in a
  list or deque parameter (`second<T>(xs: List<T>) -> (T in xs)?`) holds
  it as `T::Place<P>` of the runtime trait `Placed<M>`, the marker spelled
  at each call: `Owned` when the element is owned (the place is the path),
  `Stored` when the element is itself a place or a copy (the place is the
  element: `second(hurt)` over a list of positions answers the stored
  position, a place in `squad`). A place borrows nothing, so a body may
  write its container while it holds one.
- **A mixed union** (`Str in xs | Str`, `Union2<&str, String>`) bound to
  a slot whose variable occurs only at top-level lent parameters is passed
  as a borrow of each arm's value, `T` the borrowed element (`eq(u, w)`
  is `std_core_union::eq::<&str>(…)`); where the callee holds the variable in a
  container, writes or consumes it, or answers it, the variable is the
  union for the whole callee (`[rs-mixed-arg]`, WP-J6).

So writable projections and partly-usable read-only locals are positions,
and every other read-only held projection is a borrow. The alternative
considered was **paths everywhere**: every held projection a position,
read-only ones included.

## Why not paths everywhere

The partly-usable locals above are positions without paying these costs:
their roots are the locals the binding names (cost 1), nothing passes them
to a function as positions (costs 2 and 4), and a value no position can be
taken of (cost 3) leaves its function refused on Rust rather than held.

Parameters are unaffected either way. The costs fall on held read-only
projections, and most of them are visible in the language, not just in the
generated code.

1. **The read-only root default stops working.** A read-only result with no
   root written borrowed from every kept parameter (a default since retired:
   a result names its roots). That is sound for a
   borrow, which need not know which container it points into. A position
   must know its one root to be resolved, and `[rs-path]` has no enum of
   roots *across parameters* (its "several ways" enum is within one
   container). So every held read-only projection would have to name a
   single root, and the default that keeps most signatures annotation-free
   is gone.
2. **Views stop being self-contained, and hidden root parameters spread.**
   `ListIter<'a, T> { items: &'a Vec<T>, i }` carries its own access; the
   lifetime is the bookkeeping. As positions, `items` is an empty path and
   the root must arrive at every use, so `next(&mut it, &xs)`, and every
   function taking an iterator, a view or a list of projections grows a
   hidden root parameter generic over the root's type (`map(root, it, f)`),
   two for two roots. This is the writable-view rendering applied to every
   read-only view in std and user code.
3. **Non-places still need borrows.** A projection handed back by a lambda
   over an opaque `T`, or by a host reader, is not a place and has no
   position. Either two renderings remain, chosen by provenance the type
   does not show, or holding such a projection is refused (Hylo's rule: use
   it within its statement). The first undoes the uniformity; the second is
   a language restriction.
4. **Generics over iterators grow a path parameter.** A generic body
   holding a `T in _` element from `?Next<It, T>` has an opaque position
   type, so the fn takes `__P: Proj<It, T>`, as the generic-container
   locators do today, for every read-only generic over iterators.
5. **Reads pay a bounds check instead of a dereference**, on every read of
   every held projection, including `let who = o.customer`.
6. **It is not built.** `proj` as `&T` is implemented and tested across
   std; paths exist for `Mut` handles.

What paths everywhere would buy: `preserve proj` in `Idx`'s trust class
(so `add` could preserve projections), no lifetimes anywhere in generated
Rust, one rendering modulo cost 3, and Kotlin parity with nothing to argue.

Costs 1 and 2 decided it: they are language-visible changes made for a
backend reason, which `[backend-core-layers]` says to avoid.

## Why `add` poisons, and why no `preserve proj`

`preserve Idx` is an author's declaration, trusted, that a call keeps every
`Idx` claim true. It is acceptable because `Idx` is a claim about a *value*
(an integer is in range) and a wrong declaration ends in a bounds trap at
the total `get`.

A `preserve proj` (it would be spelled `=> list: preserve proj`) would be
trusted too. The compiler cannot verify it even for a Salvo-written
container: `ArrayList.add` reassigns `list.items` to a longer array when it
grows, the compiler sees a field on the path to every element replaced, and
nothing tells it that index `k` into the new array denotes what index `k`
into the old one did. That is the author's invariant about a copy loop, not
a type. `swap` shows the two invariants differ: it preserves `Idx` (every
index still in range) and must poison projections (the element at each index
changed).

Trusting it is acceptable only under paths everywhere, where a wrong
declaration is a stale index that traps or names the wrong element, with
memory intact. Under the borrow rendering a wrong declaration is a `&String`
into a reallocated vector: rustc refuses the generated program, which is a
program Salvo accepted and Rust did not, exactly what
`[backend-never-wrong]` forbids. The rule cannot depend on which rendering a
particular projection happened to get, so the language rule is the
conservative one: **every shape change poisons, `add` included.**

This is reversible in one direction only, and the right one. The rendering
is the backend's business; the language commits only to the poison rule.
Relaxing it later, if paths everywhere is built and `preserve proj` becomes
sound, accepts more programs and breaks none. Starting with preservation and
retracting it would break programs.

## Why a user-written `disjoint` is safe

`Disjoint(a)` is a claim whose test a type supplies: identity for elements,
range non-overlap for array slices (both backend intrinsics), and an
author-written `disjoint(a, b)` for a view type. The author controls the
predicate's *meaning* only; the predicate is **run** at the `is` test, as
every qualifier's `qualifies` is, never trusted.

A wrong `disjoint` cannot reach memory, for two reasons that hold under the
rendering above:

- a use re-resolves its projection, so `fill(left, 0); fill(right, 1)` never
  holds two `&mut` at once; if the windows in fact overlap, the second fill
  overwrites part of the first: wrong data, the author's bug, memory intact;
- the one moment two `&mut` into one root are created together is a call
  taking both, which goes through `resolve_split`; that resolution checks
  the two *positions* it is about to hand out, independently of any claim,
  and traps on overlap, on both backends.

So a wrong `disjoint` is a logic error inside the author's type, in the
same class as a wrong `eq`/`hash` pair or a wrong `qualifies`, and never a
soundness hole in the compiler's invariants.

## If this is reconsidered

A proposal to render read-only held projections as positions, or to let any
operation preserve projections, should say how it handles each of the six
costs above, in particular: what names the root of a read-only projection
that today has none, and what signature a function taking an iterator gets.
A proposal to trust a `preserve proj` declaration should show that every
rendering a preserved projection can have makes a wrong declaration a trap
rather than a dangling view.
