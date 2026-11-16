# Mutable handles and aliasing

## Overview

Salvo has no references, but it does have **handles**: a value that names
storage someone else owns, and through which that storage can be changed.
An element of a list, a field of a struct, a value a function lends back:
each can be mutated in place without copying it out and putting it back.

```salvo
struct Counter canbe Mut {
    n: Int
}

let counters: List<Mut Counter> = List(Mut Counter {n: 1}, Mut Counter {n: 2})
let c = get(counters, 0) ?: unreachable!()     // a handle to the first counter
c.n = c.n + 1                                  // changes the counter inside the list
```

In Kotlin or Java this is ordinary: `counters[0]` is a reference to the
object in the list, and assigning its field changes the list's object. In
Rust it is `&mut counters[0]`. The question all three languages have to
answer is what happens when two handles might name the *same* storage.
Kotlin does not ask: aliasing is allowed, and whatever happens, happens. Rust
answers with a rule (a mutable borrow excludes all others) and pays for it by
refusing programs that are fine. Salvo answers it three ways instead, in
order of how much you have to say:

1. say nothing, and the compiler keeps one handle at a time;
2. **prove** two handles are different, and use both;
3. **name the container** two handles share, and let the callee cope with
   their being the same element.

This page is those three, plus how a handle is obtained and lent, and what
each costs on the two backends. It builds on projections and shared fate from
[Deductions and ownership](Deductions-and-Ownership.md).

## Mutable elements

Element mutability belongs to the **element type**, not to the container
handle. The two are different permissions:

* `Mut List<T>`: a mutable *container*. It can be reshaped (`add`,
  `remove_at`, `set`, `swap`).
* `List<Mut T>`: a container of mutable *elements*. Its shape is fixed, but
  each element can be changed in place.

One accessor reaches an element, [`get`](../../lib/std/core/list.sv#fn-get),
and what you may do with the result is in its type: a projection of a `Mut`
element may be written through, a projection of any other may only be read
(see [Projections](Projections.md)).

```salvo
struct Counter canbe Mut {
    n: Int
}

fn bump(c: Mut Counter) -> None => c: Mut {
    c.n = c.n + 1
}

fn main() [use] {
    use StdConsole()
    let counters: List<Mut Counter> = List(Mut Counter {n: 1}, Mut Counter {n: 2})

    bump(get(counters, 0) ?: unreachable!())             // a handle, used where it is located

    let second = get(counters, 1) ?: unreachable!()      // …or bound and used across statements
    second.n = second.n + 10
    bump(second)

    println("${(get(counters, 0) ?: unreachable!()).n} ${(get(counters, 1) ?: unreachable!()).n}")   // 2 13
}
```

`get(counters, i)` answers `proj(counters) Mut Counter?`. `proj(counters)`
names the container the value is a place in, and the `Mut` is the element's:
together they make the value a **handle**, a projection that may be written
through. Over a `List<Counter>`, the same `get` answers `proj(counters)
Counter?`, which may only be read: passing it to `bump` or assigning through
it is an error naming the two ways out (a `Mut` element type, or `copy`).
`copy` is still how you get a value of your own.

### Total handles

`get` has a **total** overload: with an index proven in range (`i is
Idx(counters)`, see [Dependent qualifiers](Dependent-Qualifiers.md)),
`get(counters, i)` answers `proj(counters) Mut Counter` itself, with no
`None` arm to handle.

```salvo
if i is Idx(counters) {
    bump(get(counters, i))
}
```

A [`Deque`](../../lib/std/core/deque.sv#fn-get) has the same pair, by index
from the front. Maps work the same way: [`get(m, key)`](../../lib/std/core/map.sv#fn-get)
answers `proj(m) Mut V?` over `Mut` values, and at a key proven present
(`k is KeyOf(m)`) the total `get(m, k)` answers `proj(m) Mut V`. A handle chains through a map
exactly as through a list:

```salvo
let m: Mut Map<Str, Mut List<Mut Item>> = Mut Map()
put(m, "a", Mut List(Mut Item {tag: "x"}, Mut Item {tag: "y"}))
let it = get(get(m, "a") ?: unreachable!(), 1) ?: unreachable!()           // the list at "a", then its element 1
it.tag = "z"
```

### Reading through a handle

A handle, or any projection, can be **read** wherever a value can, with no
`copy`: the position only reads it. That holds for optionals too. A
parameter `c: Counter?` that the function only reads takes `get(counters, 0)`
as it is, and its `None` stays `None`:

```salvo
fn maybe_print(c: Counter?) [Console] {
    if c is Counter {
        println("${c.n}")
    }
}

maybe_print(get(counters, 0))      // read through the projection
maybe_print(get(counters, 5))      // `None`; prints nothing
let mine = copy(get(counters, 1))  // `Counter?`, a value of your own
```

The same goes for any union, arm by arm: a value that is a `get` in one
branch and an owned value in another
(`if c { get(xs, 0) ?: unreachable!() } else { b }`, typed `proj A | B`)
passes to a parameter `x: A | B` that only reads it.

A `Mut` parameter takes an optional *handle*, since it writes through it:

```salvo
fn heal(e: Mut Counter?) -> None => e: Mut {
    if e is Counter {
        e.n = e.n + 1
    }
}

heal(get(counters, 0))             // the element, healed in place
heal(get(fixed, 0))                // error: `fixed` is a `List<Counter>`, read-only
```

### Reads coexist; a write invalidates the rest

Handles that are only **read** impose nothing, so any number coexist:

```salvo
let a = get(counters, 0) ?: unreachable!()
let b = get(counters, 1) ?: unreachable!()
println("${a.n} ${b.n}")          // two live handles, both read: fine
```

A **write** through one is a mutation of the container, so anything else
derived from it is invalidated. The acting handle itself survives, since its
storage did not move.

## Lending a handle from your own function

A function can hand a handle back. It says so on its return type, naming
the container the result is a handle into:

```salvo
struct Entity canbe Mut {
    hp: Int
}

// Searches, and lends back what it found.
fn wounded(es: List<Mut Entity>) -> (proj(es) Mut Entity)? {
    for e in es {
        if e.hp < 10 {
            return e
        }
    }
    return None
}

fn heal(e: Mut Entity) -> None => e: Mut {
    e.hp = e.hp + 10
}

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Entity> = List(Mut Entity {hp: 50}, Mut Entity {hp: 3})
    heal(wounded(squad) ?: unreachable!())                  // mutate through the lent handle
    println("${(get(squad, 0) ?: unreachable!()).hp} ${(get(squad, 1) ?: unreachable!()).hp}")   // 50 13
}
```

The body returns `e`, the element the loop produced from `es`: a *position*
in `es`. A function declared `-> proj(c) Mut T` that returns a position in `c`
is a **locator**: it answers a handle (see
[Projections](Projections.md#locators-functions-that-answer-a-projection)).

* A position comes from a place (a field path, a search loop's element, a
  handle you were given) or from another locator: std's `get` for a list, a
  deque and a map are the primitives. To write a handle's fields many times
  without spelling it, scope it: `scope e { .hp += 1 }` writes `e.hp` (see
  [Control flow](Control-Flow.md#the-scope-block)).
* A handle is never made from a reader's result. A function declared with a
  concrete read-only result (`-> proj(xs) Player`) answers a borrow that has
  forgotten where the element is, so returning its result under a `->
  proj(xs) Mut Player?` signature is an error; declare the reader's result
  writable, or return a place.

The handle may be used where it is located, bound across statements, or, as
here, **found by a loop**, where the position is never written down.

That shape is worth pausing on. Rust can write the *function* (with
`iter_mut` and NLL, a search returning `Option<&mut Entity>` compiles), but
it cannot then use the result the way the program above does: a live `&mut`
into `squad` forbids even a **read** of `squad`, so `size(squad)` or a second
lookup between two writes through the handle is E0502. Salvo accepts that,
and the Rust backend renders the handle by handing back the *path* to the
element rather than a reference (see [What the backends do](#what-the-backends-do)).

### Generic lending: `fns Locator`

A generic function can lend too, if the caller supplies the accessor. That
is what [`fns Locator`](../../lib/std/core/list.sv#fns-locator) is for: the bundle
pattern of [Implicit parameters](Implicit-Parameters.md), applied to
positions.

```salvo
// std.core.list
fns Locator<C, L, T> {
    fn get(c: C, l: L) -> proj(c) T?
}

// Generic over what a *position* is; the caller fills `get`.
fn heal_at<L>(c: List<Mut Entity>, l: L, ?Locator<List<Mut Entity>, L, Mut Entity>) -> None {
    heal(get(c, l) ?: unreachable!())
}

heal_at(squad, 1)                  // `get` resolves to the list accessor
```

The container may be generic too. A handle into a `c: C` is still a
position in `c`, whatever `C` turns out to be, so a function generic over
the container takes handles into it and passes them on, and a function
that locates through `?Locator` may itself be a locator, **delegating** to the
accessor the caller supplied:

```salvo
struct Player canbe Mut { goals: Int }

fn bump<C>(c: C, a: proj(c) Mut Player) -> None {
    a.goals = a.goals + 1
}

fn borrow_via<C, L>(c: C, l: L, ?Locator<C, L, Mut Player>) [] -> proj(c) Mut Player? => c, l {
    return get(c, l)
}

bump(squad, get(squad, 0) ?: unreachable!())         // C is List<Mut Player>
bump(squad, borrow_via(squad, 1) ?: unreachable!())  // the caller's `get` fills `?Locator`
```

### Lending from an effect

Effect members can lend the same way: a member declared `-> proj(c) Mut T` is
a locator each handler implements, and a handle bound from it behaves like any
other. A `platform handler` cannot implement such a member (host code has no
way to answer a path into the caller's container), and an `actor effect`'s
members cannot return one. See [Effects and handlers](Effects-and-Handlers.md).

## One handle at a time, by default

Say nothing and the compiler keeps a single *usable* handle per container
once one of them writes. Two handles from computed indices may name the
same element, so a write through one invalidates the other:

```salvo
let a = get(squad, i) ?: unreachable!()
let b = get(squad, j) ?: unreachable!()
a.hp = a.hp + 1
b.hp = b.hp + 1                    // error: `squad` was mutated (through `a`) after `b` was bound
```

The same rule reaches call arguments: two handles into one container in one
call is refused at the second argument, and the diagnostic names the two
ways forward, which are to prove them apart, or to mutate through one at a
time.

```salvo
duel(get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())     // error at the second argument
```

## Proving two handles apart: `Disjoint`

[`std.core.ref`](../../lib/std/core/ref.sv) declares a qualifier for exactly
this. It is a claim about the **handles**, not about how they were found:
`d is Disjoint(a)` says that `d` does not overlap `a`: for two handles to
elements, that `d` names a different element.

```salvo
export qualifier Disjoint<T>(a: T) for T {
    fn qualifies(b: T, a: T, ?disjoint: (T, T) -> Bool) -> Bool {
        return disjoint(a, b)
    }
}

export fn disjoint<T>(a: T, b: T) [] -> Bool => a, b {
    return !same(a, b)
}
```

The test is an implicit, found where the claim is tested, so it is never
written in the type: `Disjoint(a) Entity` is the whole claim. For a handle
to an element it is std's
[`disjoint`](../../lib/std/core/ref.sv#fn-disjoint), over `same`, an
identity comparison, which Salvo has no syntax for, so each backend answers
it: Kotlin by reference (`===`), Rust by address. It is exact for a handle,
since `Mut` never applies to a scalar. Two handles of the same element test
false. A type whose values can overlap in another way declares its own
`disjoint(a, b)`, and the test finds that one instead.

Test it and both handles live at once, a write through one leaves the
other standing, and one call may take both:

```salvo
struct Entity canbe Mut {
    hp: Int,
    energy: Int
}

fn duel(a: Mut Entity, d: Mut Entity) -> None => a: Mut, d: Mut {
    a.energy = a.energy - 1
    d.hp = d.hp - 2
}

let a = get(squad, i) ?: unreachable!()
let d = get(squad, j) ?: unreachable!()
if d is Disjoint(a) {
    a.hp = a.hp + 1
    d.hp = d.hp - 1                // `a` is untouched by this
    duel(a, d)                     // …and one call may take both
}
```

The test runs at run time, and the claim it leaves is about the two
handles' identity:

* a write **through** either handle keeps it, since the element changed but
  is still the same element;
* **rebinding** either handle strips it, like any dependent claim;
* a handle located inside a statement
  (`duel(get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())`)
  has no name to prove anything about, so **bind the handles first**.

Because the claim is about handles, it holds whatever the container's `get`
does: an index into a list, a key into a map, or a search through your own
struct.

### One handle at a time, wrapped: `update`

For the one-handle shape std wraps the handle up, so a caller writes
neither the handle nor the claim:

```salvo
update(squad, i, (hero) -> { hero.hp = hero.hp - 3 })
```

[`update`](../../lib/std/core/list.sv#fn-update) takes an `i: Idx(squad)`
and **preserves `Idx`**, so a sequence of them stays total. An in-place write
moves no boundary, so the indices you proved remain valid:

```salvo
update(squad, i, (hero) -> { hero.hp = hero.hp - 3 })
update(squad, j, (hero) -> { hero.hp = hero.hp + 1 })
println("${get(squad, i).hp}")     // still the *total* read: `Idx` survived
```

An ordinary mutating call has no such promise: after one, an index claim is
gone and the total read stops resolving until you test again. That is the
conservative default, and `preserve Idx` on a signature is how a function
opts out of it (see
[Dependent qualifiers](Dependent-Qualifiers.md#keeping-a-claim-across-a-mutation-preserve)).

## Handles that share a container: anchored `proj(c)` parameters

Sometimes the aliasing is the point. A function that means to accept two
handles which might be one element says so by typing them as handles into
a container it also takes:

```salvo
fn strike(c: List<Mut Entity>, a: proj(c) Mut Entity, d: proj(c) Mut Entity) -> None {
    a.energy = a.energy - 1
    d.hp = d.hp - 2
}
```

`a` and `d` are both positions in `c`, so they may be the same position,
and the caller needs no proof at all, self-strike included:

```salvo
strike(squad, get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())     // i and j unknown: fine
strike(squad, get(squad, i) ?: unreachable!(), get(squad, i) ?: unreachable!())     // the same entity, twice: also fine
```

The rules are few:

* `proj(c)` must name **another parameter** of the same function; anything
  else is an error at the declaration.
* Any number of parameters may name one container. Each one says `proj(c)`
  once; there is no relation to write per pair.
* The caller must pass handles **located in that very container**. A
  handle into a different list, an owned value, or a read-only projection
  is refused, and the diagnostic names `get`.

Whether two handles may alias is **written, never inferred**: it changes
what a caller may pass, so it stays visible in the signature.

### Field paths and nested containers

The container may be a **field path** at the call, which is how handles
travel *beside the container they came from*:

```salvo
struct Library canbe Mut {
    name: Str,
    tracks: List<Mut Track>
}

fn shuffle(tracks: List<Mut Track>, track: proj(tracks) Mut Track, other: proj(tracks) Mut Track) -> None {
    track.plays = track.plays + 1
    other.plays = other.plays - 1
}

shuffle(lib.tracks, get(lib.tracks, i) ?: unreachable!(), get(lib.tracks, j) ?: unreachable!())
```

A `proj(c)` handle may sit **anywhere inside** `c`, however deep, so a
function can take the whole library and handles into its albums' tracks:

```salvo
struct Album canbe Mut { name: Str, tracks: List<Mut Track> }
struct Library canbe Mut { albums: List<Mut Album> }

fn swap_plays(lib: Library, a: proj(lib) Mut Track, b: proj(lib) Mut Track) -> None {
    let p = a.plays
    a.plays = b.plays
    b.plays = p
}

swap_plays(lib, get((get(lib.albums, 0) ?: unreachable!()).tracks, 1) ?: unreachable!(), get((get(lib.albums, 1) ?: unreachable!()).tracks, 0) ?: unreachable!())
```

And the container may itself be a handle parameter: `a: proj(al)` is a
position in `al`, which is a position in `lib`. All of them are positions in
the one library, so they may alias each other with nothing to prove:

```salvo
fn swap_in(lib: Library, al: proj(lib) Mut Album, a: proj(al) Mut Track, b: proj(al) Mut Track) -> None {
    let p = a.plays
    a.plays = b.plays
    b.plays = p
    al.name = "${al.name}*"
}

let al = get(lib.albums, 0) ?: unreachable!()
swap_in(lib, al, get(al.tracks, 0) ?: unreachable!(), get(al.tracks, 1) ?: unreachable!())
```

## Which field a call touches

A handle into a struct raises the same question one level up: if a function
mutates a struct, what happens to a value read out of one of its fields?
Say nothing and the answer is conservative: everything derived from the
struct falls. A clause entry can be finer:

```salvo
struct Entity canbe Mut {
    hp: Int,
    rings: Mut List<Ring>
}

fn damage(e: Mut Entity, n: Int) -> None => e.hp: Mut, n {
    e.hp = e.hp - n
}

let rings = e.rings
damage(e, 5)
println("${size(rings)}")          // fine: `damage` touched `.hp`, not `.rings`
```

Three readings, and the difference is *storage identity*:

| Entry | Means | A handle to that field |
|---|---|---|
| `=> e: Mut` | mutated somewhere in `e` | falls |
| `=> e.rings: Mut` | the field's *contents* change | **survives** |
| `=> !e.rings` | the field is **replaced** | falls |

So a call that only adds to `e.rings` leaves a handle to that list usable,
since it is still the same list, while one that swaps the list for another
does not. A value read *out* of the contents (an element) falls either way,
because an element may be gone.

Written entries are checked against the body: a function claiming
`=> e.hp: Mut` that also assigns `e.rings` is an error naming the widening
remedy. Where a function writes no field entry, the parameter is mutated
*anywhere*: the precision is the callee's to state, never read off its body.
[Deductions and ownership](Deductions-and-Ownership.md#which-field-a-call-mutates)
has the full rules.

This is also what makes a **qualifier about a field** useful:

```salvo
if h.tags is NonEmpty {
    bump(h)                        // touches h.n only
    println("${first(h.tags)}")    // the claim still holds here
}
```

## What the backends do

Kotlin needs none of this: objects are references, aliasing is native, and
a handle is the element itself. Everything above is about keeping Rust
honest while still accepting the programs, and the two backends print the
same thing, which is the property all of it exists to protect.

### A handle is a path

On the Rust side a mutable handle is not a `&mut`. It is a **storage path**
from its container: the field steps, list indices and map slots that lead
from the container to the element. The path is computed once, at the locator, by
running the locator's body, and every use resolves it again.

```text
Salvo                                         Rust
let boss = get(squad, i) ?: unreachable!()    let __h1__: usize = get_platform_(&squad, i).expect(…);
boss.hp = boss.hp + 5                         squad[__h1__].hp = squad[__h1__].hp + 5;
let n = size(squad)                           let n = squad.len();          // legal: no live borrow
boss.hp = boss.hp + n                         squad[__h1__].hp = squad[__h1__].hp + n;
```

A locator renders as the function answering its path, under its own name,
and nothing else:
std's `get` overloads become `get_platform_` (the optional form, a platform
primitive) and `get`, which answer a position, and there is no
`&mut`-returning version beside them. Since the path is read off the types
and the locator's body, it exists for any container's `get`, and what you can do
with a handle never depends on how `get` is written. A container needs no `get`
of its own for the structs a path passes through:

```salvo
struct A canbe Mut { b: B }
struct B canbe Mut { c: List<Mut Str> }

fn get(a: A, index: Int) -> proj(a) Mut Str? {
    return get(a.b.c, index)          // answers `Option<usize>` on Rust
}

let s = get(a, 1) ?: unreachable!()                    // used as `a.b.c[__h1]`
```

When there is one way from container to element, the path is just its
positions: `squad[__h1__]` above, `a.b.c[__h1__]` here. When an accessor can
answer from different fields, the path is a generated enum with one variant
per way, and each use resolves it with a `match`. A league whose `get` reaches
a player either through a team in a map or on the bench:

```salvo
struct Player canbe Mut { name: Str, goals: Int }
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }
struct League canbe Mut {
    teams: Map<Str, Mut Team>,
    bench: List<Mut Player>
}

fn get(l: League, team: Str, n: Int) [] -> proj(l) Mut Player? => l, team, n {
    if n < 0 {
        return get(l.bench, -n - 1)          // .bench[i]
    }
    let t = get(l.teams, team)               // .teams{slot}
    if t is None {
        return None
    }
    return get(t.roster, n)                  // .teams{slot}.roster[i]
}

let star = get(league, "red", 1) ?: unreachable!()
let sub = get(league, "", -1) ?: unreachable!()
if sub is Disjoint(star) {
    score(star, sub)
}
```

On Rust `get` answers `Option<__Proj_League__Player_>`, an enum of
`V0(usize, usize)` (a map slot and a roster index) and `V1(usize)` (a bench
index), and `star.goals` reads
`match __h1__ { V0(s, i) => &league.teams[s].roster[i].goals, V1(i) => &league.bench[i].goals }`.
The program prints the same on both backends.

### What paths buy

That is what buys the flexibility. A bound `&mut squad[i]` would forbid the
`size(squad)` in the middle. Salvo's rules allow it, because a *read* of the
container cannot invalidate a handle into it, and the path-based rendering is
what lets Rust agree. The same trick carries every other shape a live `&mut`
could not survive:

* **A search that lends what it found** returns a path, so there is no
  borrow to keep alive past the loop, and the caller may go on reading the
  container it searched.
* **A handle across a closure or trait boundary** (`fns Locator`'s `get`, an
  effect member that lends) travels as data, so the borrow is created on
  the far side of the boundary instead of crossing it.
* **Handles that share a container** (anchored `proj(c)` parameters) render as the
  container, borrowed once, plus a path per handle:
  `pub fn strike(c: &mut Vec<Entity>, __c1_: usize, __c2_: usize)`, indexing
  `c[__c1_]` and `c[__c2_]`. When the two coincide they index the same
  storage, which is what Kotlin does natively. Rust cannot express this
  with references at all: `&mut` has no way to say "these may coincide"
  (E0499). At the call the paths are computed first, so the container's
  `&mut` is the only borrow: `strike(&mut squad, __c1_, __c2_)`, or
  `shuffle(&mut lib.tracks, …)` for a field path.
* **Proven-distinct handles** (`Disjoint`) split where their paths diverge:
  `salvo_pair_mut` (a `split_at_mut`) at a list position, `Map::pair_mut`
  at a map slot, and plain disjoint borrows at different fields. For two
  handles into one list that is the pattern a Rust programmer writes by
  hand, and the one rustc's own E0499 suggests:
  `if __h5__ != __h6__ { let (a, d) = salvo_pair_mut(&mut squad[..], __h5__, __h6__)…; duel(a, d) } else { panic!(…) }`.
  The `Disjoint` test itself compares the two materialized references by
  address.
* **A handle across a disjoint mutation** resolves its path again, which
  agrees with Kotlin precisely because the field it names was untouched.
  Rust splits borrows by field *within* a function, never across a call,
  so the hand translation is E0502.

A container that is a type parameter (`proj(c)` with `c: C`) resolves its
path through the runtime's `Proj<C, E>` trait, which every concrete
container and element pair implements.

### The cost

The cost is honest: a path is resolved per use, where a `&mut` is free, and
the bounds check is paid unless a claim has removed it. A `get` read
resolves its position once, where it is used (`&squad[__h1__]`); a function
whose result is a concrete read-only projection answers a plain `&T`.
