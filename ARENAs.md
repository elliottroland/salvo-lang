# ARENAs.md — arenas, keys and generations: design ideas

An option-space document: ideas about arenas, keys and generational
checks, collected as they come up. Nothing here is decided or scheduled.
When a piece of it is decided and built, its record goes to COMPLETED.md,
anything still open moves to ROADMAP.md, and this file is retired.

## Where things stand

- **Projections are static.** A projection names its root, and any change
  to the root's shape poisons it, checked by the compiler with no runtime
  cost (docs/language/Projections.md). A projection cannot outlive the flow
  the compiler sees: it cannot be a struct field that outlives the root,
  handler or actor state, a map key, or part of a message.
- **The planned escape hatch is a std arena.** Projections.md's "What a
  projection is not, yet" names it: a standard-library `Arena<T>` with
  `Key<T>` values that answer `None` once stale, checked at use time
  rather than compile time.
- **Earlier work** (COMPLETED.md):
  - "Design record: scopes and projections": the precedent survey's entry
    on generational indices and arenas (a key is a value: Copy, no root,
    so it goes where a projection cannot).
  - The group-borrowing record: a purpose-built container that values
    *enter* to be aliased, with generational handles, set aside, with the
    reasons (membership had to be explicit; `Rc<RefCell<T>>` storage
    rejected).
  - "Regions — the design, recorded": region-scoped data, and the Rust v2
    rendering `[rs-region-arena]` (a real arena in emitted code, one
    lifetime per region).

## Idea 1: `Arena<T>` and `Key<T>` in std

(Moved here from ROADMAP's "Recorded, not scheduled", 2026-11-18.)

Generational keys, `(slot, generation)`, where a stale key answers `None`,
for a reference that must outlive the flow the compiler sees: struct
fields, handler or actor state, map keys, messages, graphs.
`get(arena, key) -> proj(arena) Mut T?` is an ordinary locator. A
candidate std addition; relates to ROADMAP §15 item 0's slot-map
follow-up.

```salvo
let world = Mut Arena<Player>()
let ada = insert(world, Mut Player { name: "Ada", hp: 10 })   // ada: Key<Player>
let p = get(world, ada) ?: return                              // proj(world) Mut Player
p.hp = 5
remove(world, ada)
get(world, ada)                                                // None: the key is stale
```

A key is a plain value with no root, so it can be stored, sent and kept
anywhere. Every use pays a generation check, and every use names the
arena.

## Idea 2: the Rust rendering is already an arena pattern

Observed 2026-11-18, when the root bundle was adopted for the Rust
rendering of root slots (ROADMAP §0ce, the explicit-roots model, point 16).

On Rust, a writable or partly usable projection is a **position** into its
root, a generic function takes a **root bundle** (one tuple of references
to the roots its slots bind, each root once), and a zero-sized **selector**
per slot says which bundle entry a slot's positions resolve against. That
is the hand-written Rust pattern "indices instead of references, with the
arena passed explicitly" (ECS worlds, `slotmap`, rust-analyzer's arenas):

| Arena pattern | Rust rendering of projections |
|---|---|
| arena, the owner of the storage | a root (`squad`, `names`) |
| key | a position (`Pos`) |
| passing the arenas in (`&mut World`) | the root bundle |
| which arena a key belongs to | a selector, fixed per slot by the instantiation |

It differs in four ways, each deliberate:

1. **Positions do not survive a shape change.** An arena key survives
   insertions and is checked at run time, or not at all. A position is
   poisoned by any shape change of its root, checked statically: no
   generation field and no runtime check.
2. **The bundle owns nothing and lives for one call.** It is a tuple of
   borrows the caller assembles at the call; the roots stay ordinary values
   owned where they were declared.
3. **The selectors are static.** Which root a position belongs to is part
   of the type and costs nothing at run time. Only a "one of" projection
   (`proj(xs | ys) T` rendered as a position) carries a runtime tag.
4. **It is one backend's rendering, not the language.** Kotlin uses object
   references, the Salvo source never mentions arenas or keys, and Rust
   uses plain borrows where they suffice (read-only projections held in one
   root).

## Idea 3: generational positions, so projections survive `add`

The arena view suggests the one direction the static model has not taken:
positions that survive some shape changes, checked at run time.

- **What it would allow.** A function could promise that a projection
  survives the call (`preserve proj`, by analogy with `preserve Idx`). With
  generational positions, a wrong promise traps at the next use, as a wrong
  `Idx` claim ends in a bounds trap, instead of leaving a dangling view.
  The typical customer: keeping places in a list while appending to it.
- **Why it was rejected before.** `preserve proj` was rejected when the
  scopes-and-projections design was made (docs/compiler/Projection-Rendering.md,
  "Why `add` poisons, and why no `preserve proj`"): a wrong promise about
  an index is a bounds trap, but a wrong promise about storage is a
  dangling view. Generations would make the promise checked instead of
  trusted, which answers that objection.
- **What it would cost.** A generation per element (or per container),
  bumped by every shape change it is meant to detect, and a check on every
  resolve, on both backends. On Kotlin, where a projection is an object
  reference that never dangles, the check would exist only to keep the two
  backends' behaviour the same, so it is pure cost there.
- **How it relates to Idea 1.** A generational position is close to a
  `Key<T>` that is still tied to a root. The two might be one mechanism: an
  arena whose keys are rooted (typed `proj(world) …`) while the compiler
  can track them, and plain checked keys once they escape.

## Open questions

- Is there a program in the repository, or one we expect soon, that wants
  projections to outlive appends, or references that outlive the flow? The
  answer decides whether Idea 3 is worth its cost, and whether Idea 1 comes
  first.
- Should a generational check be opt-in per container (an `Arena<T>`
  type) or per projection (a `preserve proj` promise)? The first keeps
  ordinary lists free of the cost.
- How does a key cross an actor boundary: by value, with the arena owned by
  the receiving actor, or not at all?
