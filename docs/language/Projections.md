# Projections

## Overview

Most values in a program live inside something else: an element inside a
list, a field inside a struct, an entry inside a map. Working with such a
value means either copying it out, or reaching into the place where it
lives. Salvo has no pointers and no references; what it has for reaching in
is the **projection**: a value that is a view of a *place* inside another
value, written `proj(c) T` for a place of type `T` inside `c`.

```salvo
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = List(Mut Player { name: "Ada", hp: 10 }, Mut Player { name: "Bo", hp: 7 })

    let first = get(squad, 0) ?: unreachable!()   // first: proj(squad) Mut Player
    first.hp = first.hp + 5                        // writes squad's own element
    println((get(squad, 0) ?: unreachable!()).hp)  // 15
}
```

`first` is not a copy of the player and not a pointer to it. It *is* the
place `squad[0]`, under another name, for as long as `squad` keeps its
shape. Reading `first.hp` reads the list's element; writing it writes the
list's element; the compiler makes sure `squad` is not rearranged or
destroyed while `first` is in use.

Compared with other languages:

- In **Kotlin** or **Java**, `squad[0]` is an object reference, and writing
  through it changes the object in the list. That is the same effect, but a
  reference survives any change to the list, which is also how a reference
  comes to point at the wrong element after a sort or a removal. A Salvo
  projection is tied to the container's shape instead, and the compiler
  refuses a use after the shape changed.
- In **Rust**, `&squad[0]` and `&mut squad[0]` are borrows with lifetimes,
  and the borrow checker refuses any change to `squad` while they live.
  Salvo's rules have the same effect, but you never write a lifetime: a
  projection names the *value* it lives in (`proj(squad)`), not a region.
- In **Swift**, a key path such as `\Team.roster[0].hp` is a path into a
  value whose type says whether it may be written (`KeyPath` versus
  `WritableKeyPath`). A projection's type says the same thing: `proj(c) T`
  may only be read, `proj(c) Mut T` may be written through.

Projections are read-only unless their type carries `Mut`, they are never
copied unless you ask, they can be returned from your own functions and
stored in collections, and they are the one mechanism underneath element
access, borrowing parameters, iterators, and in-place mutation.

The two kinds mean different things:

- A **read-only projection** `proj(c) T` is a value of `T` that may only be
  read, and that is usable only while `c` keeps its shape. A program cannot
  tell it from a copy taken when it was made: it cannot be written, moved or
  compared by identity, and anything that could change what it shows
  poisons it first. So an owned `T` can stand wherever a `proj T` can,
  stored as well as passed.
- A **writable projection** `proj(c) Mut T` is a *place* in `c`: a write
  through it shows up in `c`. That is what an owned `Mut T` cannot be, so the
  two are never interchangeable as stored values; they meet only where a
  function borrows one for a call.

## Why not references?

Every mainstream language solves "a value stored elsewhere" with a
reference: Kotlin's and Java's object references, Rust's `Rc`/`Arc`,
Swift's counted class instances, Python's everything. A reference is a value
that points at an object, can be copied freely, and keeps the object alive
(by garbage collection or a count) for as long as any copy exists. Salvo
deliberately has none, and the reason is what the type system wants to be
able to *say*.

Salvo's ownership model lets a program state facts that are only true when
the compiler knows every alias of a value:

- **Linearity.** An open file, a promised reply, an obligation handed to a
  task: a linear value must be used exactly once, and the program does not
  compile until every path consumes it ([Linear types](Linear-Types.md)).
  "Exactly once" is checkable only if there is one owner and the compiler
  can see every other way the value is reached. With references, any number
  of copies may exist anywhere, and "used once" has no meaning.
- **Sending across threads.** An actor message moves its value to another
  thread ([Concurrency](Concurrency.md)). That is safe exactly when no one
  on the sending side can still reach the value. With references, two
  threads holding one object is the normal case, and the language must add
  locks, immutability, or a runtime check to make it safe.
- **Mutation without surprises.** Writing through one name must not change
  what another name sees, unless the program said the two are the same.
  References make that the default behaviour; a projection names its root,
  so the compiler can see when two of them might overlap and asks for a
  proof.

Reference counting cannot deliver any of these statically. A count is a
run-time number: "is anyone else looking at this?" is answered when the
program runs, so mutation through a shared reference needs a run-time check
(Rust's `RefCell`), and moving a value to another thread needs either a
count that is already one or a copy. Garbage-collected references give the
compiler even less: aliasing is unbounded and invisible.

A projection is what remains of a reference once the compiler must see
every alias. It cannot be copied into a place the compiler cannot follow,
it names the value it lives in, and it lives only as long as that value
keeps its shape. In exchange the compiler can answer, at every point of the
program, "is this value shared right now?", and the answer is what makes
`send`, linear types and in-place mutation sound without a lock or a count
in sight.

What this costs is the two things references are genuinely good at: a
structure that refers to itself (a graph, a tree with parent links), and a
reference that must outlive the flow the compiler can see (stored in a
field, kept in actor state, sent in a message). Both are served by an
*arena*: a container that owns the values, and keys into it that are plain
values, checked when used ([What a projection is not, yet](#what-a-projection-is-not-yet)).
Where Rust reaches for `Rc<RefCell<T>>`, Salvo reaches for an arena or an
actor.

One more consequence: on the Kotlin backend a projection *is* an object
reference at run time, since that is what the JVM has. The rules on this
page are still Salvo's, so a program that type-checks cannot observe the
aliasing the JVM would allow, and prints the same as it does on Rust.

## Places

A projection views a **place**. A place is an expression that
*names storage* rather than computing a value. It is a **root**
followed by zero or more **steps**:

- the root is a local variable or a parameter;
- a step is a field (`.name`), a constant tuple index (`.0`), an index into
  an array or list (`[i]`), a range of an array (`[a..b]`), or a key into a
  map;
- a name bound to a place is that place: after
  `let h = get(squad, i) ?: unreachable!()`, `h` is the place `squad[i]`;
  so is the element of a `for` loop over a place;
- a pick whose kept arms are places and whose fallback never returns, such
  as `get(squad, i) ?: unreachable!()`, is a place.

Everything else computes a value: a literal, an arithmetic expression, a
struct literal, `copy(…)`, a call to a function that does not answer a
projection, a branch that yields values.

Steps are **static** when they name one location by themselves (a field, a
constant tuple index) and **dynamic** when they need a value at run time
(an index, a key). The difference matters in one way: a static step narrows
(`if p.kind is Int { … }` knows `p.kind` is an `Int` inside), a dynamic one
does not, because an unknown index may name any element.

## Reading through a projection

The common case needs no annotation at all. Binding a name to a field or an
element gives a projection, and using it reads the place:

```salvo
struct Order { id: Int, customer: Str, lines: List<Str> }

fn describe(o: Order) -> Str {
    let who = o.customer              // who: proj(o) Str
    let n = size(o.lines)
    return "${who}: ${n} lines"       // reads o.customer, copies nothing
}
```

Element access answers projections too.
[`get`](../../lib/std/core/list.sv#fn-get) on a list answers
`proj(list) T?`: a view of the element, or `None`. With an index that is
proven in range (an `Idx(list) Int`, see
[Dependent qualifiers](Dependent-Qualifiers.md)) it answers `proj(list) T`
with no `None` to handle.

```salvo
let names = List("Ada", "Bo")
let maybe = get(names, 5)            // proj(names) Str?  →  None here
for i in indices(names) {
    let s = get(names, i)            // i is Idx(names), so: proj(names) Str
    println(s)
}
```

A projection of a **Copy scalar** (`Int`, `Long`, `Double`, `Bool`, `Char`)
is just the number: `proj(o) Int` is an `Int`. There is nothing to view that
is cheaper than the value itself, so the compiler copies it, and a read-only
projection of a scalar never ties you to its root.

To get a value of your own out of a projection, copy it:
[`copy`](../../lib/std/core/copy.sv#fn-copy) takes a `proj T` and answers an
owned `T` that is linked to nothing.

```salvo
let keep = copy(get(names, 0) ?: unreachable!())    // keep: Str, independent of names
```

### A projection reads like the value

A projection can be **read** wherever a value can, with no `copy`: a
function that only reads its parameter takes a projection even where the
parameter is written as an owned type, since a borrow read in place is
indistinguishable from the value. That holds for optionals too. A
parameter `c: Counter?` that the function only reads takes `get(counters, 0)`
as it is, and its `None` stays `None`:

```salvo
struct Counter canbe Mut { n: Int }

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
passes to a parameter `x: A | B` that only reads it. Such a join is a
value, not a place, so it may only be read.

Any number of projections that are only read coexist, whatever they
project:

```salvo
let a = get(counters, 0) ?: unreachable!()
let b = get(counters, 1) ?: unreachable!()
println("${a.n} ${b.n}")          // two live projections, both read: fine
```

A projection passed to a parameter is lent, and so is an owned value: a
function that only reads `p: proj Str` takes a `Str` of yours as well, for
the length of the call.

### Owned values in a projection's place

Storing is stricter than passing. A variable, a field, a list element or a
result typed `proj(xs) Str` holds **only projections**, so that what it
holds can be trusted to be a view of `xs`. An owned value gets in only
through an **owner**, something that keeps the value where the slot can
look at it:

- a **literal**, which is a constant and never changes;
- a **named value**, a variable or a field of one, which the slot then
  projects: the name is one of the slot's roots.

```salvo
let k = get(xs, 0)                      // proj(xs) Str?
k = "none"                              // fine: a literal
let name = get(xs, 1) ?: "anonymous"    // proj(xs) Str: a view, or the literal
let d = label(3)
let views: Mut List<proj(xs, d) Str> = Mut List()
add(views, get(xs, 0) ?: unreachable!())
add(views, "extra")                     // fine: a literal
add(views, d)                           // fine: the list views `d`
println(d)                              // `d` is still here
```

Because the slot views the name, the name is not given away, and the slot
may live no longer than the name: the list must be declared where the name
is (or in a block inside it), never outside the block that declares the
name, and never be a parameter's list. Where the slot's type names its
roots, it names the name too (`proj(xs, d) Str`); a slot whose type names
other roots only is an error, as a projection of the wrong root is, and one
whose roots are left off has them inferred.

A value computed on the spot has no owner, so it is refused, and the error
names the two ways out: bind it with `let` first and give the name, or say
in the type that the value may be either.

```salvo
add(views, label(4))                    // error: no owner
fn tag(xs: List<Str>, i: Int) -> proj(xs) Str {
    return to_str(i)                    // error: no owner
}
```

The second way is a **mixed** type, `proj(xs) Str | Str`: an ordinary
union of a projection and an owned value, whose two arms are kept apart.
A pick or a branch that joins a projection with a computed value has that
type (a literal default still gives the projection), and a test tells the
arms apart: `v is Str` is the owned arm, `v is proj Str` the projection
(the root is not repeated: the type names it).

```salvo
fn tag(xs: List<Str>, i: Int) -> proj(xs) Str | Str {
    if i < size(xs) {
        return get(xs, i) ?: unreachable!()
    }
    return to_str(i)                    // fine: the owned arm
}

let v = get(xs, 5) ?: label(5)          // proj(xs) Str | Str
when v {
    is proj Str { println("a view: ${v}") }
    is Str { println("our own: ${v}") }
}
let mixed: Mut List<proj(xs) Str | Str> = Mut List()
add(mixed, label(6))                    // fine: the owned arm
```

A **linear** value never fits a projection's place, named or not: a linear
value must be used, and nothing may consume a projection, so an owned one
fits a projection only as an argument the callee keeps.

This is where Salvo differs from a language with references. In Rust a
`&str` and a `String` are different types and a `Cow<str>` holds either;
in Salvo the mixed union is that `Cow`, written out, and the plain
`proj(xs) Str` is the `&str`.

## Writing through a projection

Whether a projection may be written through is in its type. `proj(c) T` is
read-only; `proj(c) Mut T` may be assigned, stepped, and passed where a
`Mut T` is expected.

Where the `Mut` comes from is the element, not the container. A
`List<Player>` holds players that are never changed in place; its elements
project as `proj(list) Player`. A `List<Mut Player>` holds players that may
be; its elements project as `proj(list) Mut Player`. The `Mut` on the
*container* is a different permission, the right to change its shape with
`add`, `remove`, `swap` and the like.

```salvo
let fixed: List<Player> = List(Player { name: "Ada", hp: 10 })
let live: List<Mut Player> = List(Mut Player { name: "Bo", hp: 7 })

let a = get(fixed, 0) ?: unreachable!()    // proj(fixed) Player
a.hp = 1                                    // error: `a` is a read-only projection

let b = get(live, 0) ?: unreachable!()     // proj(live) Mut Player
b.hp = 1                                    // fine: writes live[0].hp
heal(b)                                     // fine: a `Mut Player` parameter takes it
```

The error on `a.hp = 1` names the two ways out: declare the element type
`Mut Player` if the list's players are meant to change, or `copy` the
element if you wanted your own. `copy` of a `proj(live) Mut Player` is a
`Mut Player` of your own.

`get` has a **total** overload: with an index proven in range (`i is
Idx(live)`, see [Dependent qualifiers](Dependent-Qualifiers.md)),
`get(live, i)` answers `proj(live) Mut Player` itself, with no `None` to
handle. A [`Deque`](../../lib/std/core/deque.sv#fn-get) has the same pair,
by index from the front. Maps work the same way:
[`get(m, key)`](../../lib/std/core/map.sv#fn-get) answers `proj(m) Mut V?`
over `Mut` values, and at a key proven present (`k is KeyOf(m)`) the total
`get(m, k)` answers `proj(m) Mut V`. A projection chains through a map
exactly as through a list:

```salvo
struct Item canbe Mut { tag: Str }

let m: Mut Map<Str, Mut List<Mut Item>> = Mut Map()
put(m, "a", Mut List(Mut Item {tag: "x"}, Mut Item {tag: "y"}))
let it = get(get(m, "a") ?: unreachable!(), 1) ?: unreachable!()   // the list at "a", then its element 1
it.tag = "z"
```

A `Mut` parameter takes an optional projection too, since it writes
through it, and `None` stays `None`:

```salvo
fn revive(p: Mut Player?) -> None => p: Mut {
    if p is Player {
        p.hp = 1
    }
}

revive(get(live, 0))               // the element, revived in place
revive(get(fixed, 0))              // error: `fixed` is a `List<Player>`, read-only
```

A projection with `Mut` may be written through, but the projection *itself*
is still a view: you cannot assign a new value to `b` as a whole, and you
cannot move it out of the list. Replacing an element is the container's
operation ([`replace`](../../lib/std/core/list.sv#fn-replace)). To write a
projection's fields many times without spelling it each time, scope it:
`scope b { ++.hp }` steps `b.hp` (see
[Control flow](Control-Flow.md#the-scope-block)).

### What writing through a projection means for the root

Writing `b.hp = 1` is a write to `live`, and the compiler records it as one:
anything that was proven about `live[0]` by a test is re-checked, and any
*other* projection into `live` that might be that element is invalidated,
since the compiler cannot know whether the two are the same element unless
you prove it (see
[Two projections at once](#two-projections-at-once)). The projection you
wrote through stays valid: its storage did not move.

## Locators: functions that answer a projection

A function whose result is a projection is a **locator**. Its body answers a
*place*, and the caller gets a view of that place inside one of the
arguments. `get` is a locator. So is any function you write that returns a
place of a parameter:

```salvo
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }

// The place `team.roster[0]`, by delegating to the list's own locator.
fn leader(team: Team) -> proj(team) Mut Player? {
    return get(team.roster, 0)
}

// A search: the loop's element is a place in `team`, so returning it is fine.
fn find(team: Team, name: Str) -> proj(team) Mut Player? {
    for p in team.roster {
        if p.name == name { return p }
    }
    return None
}

// A field path.
fn coach(team: Team) -> proj(team) Str {
    return team.coach
}
```

Three shapes of body answer a place: a **field path** off a parameter
(`team.coach`), a **loop element** over a place (`p` in `for p in team.roster`),
and **another locator's result** (`get(team.roster, 0)`),
possibly through a local and a pick. `None` is always allowed where the
result is optional. Anything else as a `proj(c) Mut …` result is an error,
because it is not a place in `c`:

```salvo
fn newest(team: Team) -> proj(team) Mut Player {
    return Mut Player { name: "x", hp: 0 }    // error: a fresh value is not a place in `team`
}

fn first_by(xs: List<Mut Player>, pick: (Player) -> Player) -> proj(xs) Mut Player {
    return pick(get(xs, 0) ?: unreachable!())  // error: a lambda's result is not a place in `xs`
}
```

A read-only result is less demanding. `-> proj(xs) Player` may be answered by
anything that *borrows* from `xs`, including a value handed back by a lambda,
by a generic function the compiler cannot see into, or by host code (see
[Platform functions](#platform-functions)), and by an owned value. Such a
projection can be read but, having no known place, can never be written
through, whatever its element type.

The converse also holds: a writable projection is never made from a
reader's result. A function declared with a concrete read-only result
(`-> proj(xs) Player`) answers a borrow that has forgotten where the
element is, so returning its result under a `-> proj(xs) Mut Player?`
signature is an error; declare the reader's result writable, or return a
place.

A locator's result may be used where it is located, bound across
statements, or **found by a loop**, where the position is never written
down:

```salvo
struct Entity canbe Mut { hp: Int }

fn wounded(es: List<Mut Entity>) -> (proj(es) Mut Entity)? {
    for e in es {
        if e.hp < 10 { return e }
    }
    return None
}

fn heal(e: Mut Entity) -> None => e: Mut {
    e.hp = e.hp + 10
}

fn main() [use] {
    use StdConsole()
    let squad: List<Mut Entity> = List(Mut Entity {hp: 50}, Mut Entity {hp: 3})
    heal(wounded(squad) ?: unreachable!())            // write through the lent element
    println("${(get(squad, 0) ?: unreachable!()).hp} ${(get(squad, 1) ?: unreachable!()).hp}")   // 50 13
}
```

That shape is worth pausing on. Rust can write the *function* (with
`iter_mut`, a search returning `Option<&mut Entity>` compiles), but it
cannot then use the result the way Salvo does: a live `&mut` into `squad`
forbids even a **read** of `squad`, so `size(squad)` or a second lookup
between two writes through the result is E0502. Salvo accepts that, and
the Rust backend renders the result as the *path* to the element rather
than a reference (see [What the backends do](#what-the-backends-do)).

### Your own containers

Because a locator is ordinary code, a container written in Salvo hands out
projections the same way the standard library's do. An array list over a
plain array:

```salvo
struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn get<T>(list: ArrayList<T>, i: Idx(list) Int) -> proj(list) T {
    return list.items[i]                       // a field step, then an index step
}

fn get<T>(list: ArrayList<T>, i: Int) -> proj(list) T? {
    if i is Idx(list) { return list.items[i] }
    return None
}
```

A hash map over buckets composes a delegation, a search and a field step.
Its hash and equality are fn slots, declared together by naming the fns
group that holds them, and a function over the map names them where it
takes one:

```salvo
struct Entry<K, V> canbe Mut { key: K, value: V }
struct HashMap<K, V>(?Hashed<K>) canbe Mut {
    buckets: Mut ArrayList<Mut ArrayList<Mut Entry<K, V>>>
}

fn get<K, V>(map: HashMap<K, V>(?hash, ?eq), key: K) -> proj(map) V? {
    let bucket = get(map.buckets, bucket_of(map, key)) ?: unreachable!()   // a place in map
    for e in bucket {                                                      // so each e is one
        if e.key == key { return e.value }                                 // and so is its field
    }
    return None
}
```

Nothing here is special to the compiler. `Idx` works for any container with
a `size` ([Dependent qualifiers](Dependent-Qualifiers.md)), a `for` over the
bucket goes through the `ArrayList`'s own `iter`, and a locator over a
generic `T` hands out `proj(list) Mut X` or `proj(list) X` depending on
what `T` is at the call.

### Generic locators: `fns Get`

A generic function can locate too, if the caller supplies the accessor.
That is what [`fns Get`](../../lib/std/core/list.sv#fns-get) is for:
the bundle pattern of [Implicit parameters](Implicit-Parameters.md), applied
to positions.

```salvo
// std.core.list
fns Get<C, L, T> {
    fn get(c: C, l: L) -> proj(c) T?
}

// Generic over what a *position* is; the caller fills `get`.
fn heal_at<L>(c: List<Mut Entity>, l: L, ?Get<List<Mut Entity>, L, Mut Entity>) -> None {
    heal(get(c, l) ?: unreachable!())
}

heal_at(squad, 1)                  // `get` resolves to the list accessor
```

The container may be generic too. A projection into a `c: C` is still a
position in `c`, whatever `C` turns out to be, so a function generic over
the container takes projections into it and passes them on, and a function
that locates through `?Get` may itself be a locator, **delegating** to
the accessor the caller supplied:

```salvo
struct Player canbe Mut { goals: Int }

fn bump<C>(c: C, a: proj(c) Mut Player) -> None {
    a.goals = a.goals + 1
}

fn borrow_via<C, L>(c: C, l: L, ?Get<C, L, Mut Player>) [] -> proj(c) Mut Player? => c, l {
    return get(c, l)
}

bump(squad, get(squad, 0) ?: unreachable!())         // C is List<Mut Player>
bump(squad, borrow_via(squad, 1) ?: unreachable!())  // the caller's `get` fills `?Get`
```

### Locators in effects

An effect member declared `-> proj(c) Mut T` is a locator each handler
implements, and a projection bound from it behaves like any other. A
`platform handler` implements one as any platform function answers a
projection (see [Platform functions](#platform-functions)), and an `actor
effect`'s members cannot return a projection at all. See
[Effects and handlers](Effects-and-Handlers.md).

## Naming the root

The `(c)` in `proj(c) T` names the **root**: the value the place is in,
which must be a parameter when written on a function's result. It serves
two purposes, and they decide when you have to write it.

The first is **fate**. While the projection lives, its root may not be
rearranged or destroyed, so the caller has to know which argument that is.
For a read-only projection the compiler has a safe default: with no root
written, the result is taken to borrow from *every* parameter the function
keeps (every one it does not consume), which is never wrong, only sometimes
broader than the truth. Naming the root narrows it.

```salvo
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> proj Str? {   // borrows from xs and ys
    return if left { get(xs, 0) } else { get(ys, 0) }
}

fn head(xs: List<Str>, log: Mut List<Str>) -> proj(xs) Str? {       // borrows from xs only
    add(log, "head")
    return get(xs, 0)
}
```

A caller of `pick` may not change `xs` *or* `ys` while the result lives; a
caller of `head` may go on changing `log`.

The second is **where the place is**, which only a writable projection
needs: to write through `proj(c) Mut T`, the compiler has to know which
container to reach into. So for a `Mut` result the root is required when
the function keeps more than one non-scalar parameter, and inferred when it
keeps exactly one:

```salvo
fn leader(team: Team) -> proj Mut Player? { … }                  // root inferred: team
fn either(a: Team, b: Team, first: Bool) -> proj Mut Player? { … }  // error: name the root
fn either(a: Team, b: Team, first: Bool) -> proj(a) Mut Player? { … }
```

A writable projection has one root. `proj(a, b) Mut Player` is refused;
`proj(a, b) Player`, read-only, is fine and means "from either": a
projection returned on several paths is of all their roots.

Whatever the root, the function **keeps** it: a return under a projection
is a borrow, not a move, so a projection result is how a function gives
its caller access to a parameter's data without taking it (see
[Why returning a parameter is a move](Deductions-and-Ownership.md#why-returning-a-parameter-is-a-move)).
Every projection such a function returns must be a projection of one of its
roots (a place in it, an element, or another projection of it), and a root
must be a parameter the function keeps. Other values are free: `None`, a
literal in a read-only result, and an owned arm of a result union (`->
proj(s) Str | Int` may return an `Int`, `-> proj(xs) Str | Str` a string
it computes; see [Owned values in a projection's
place](#owned-values-in-a-projections-place)). A pick answers for each of
its arms, so `return get(ys, 0) ?: "none"` from a `-> proj(xs, ys) Str` is
fine.

## Projections and changes to the root

A projection is a view of a place, and a place is only meaningful while the
thing it is in keeps its shape. So the rule is:

> A projection is **poisoned** by any change to the shape of its root at or
> above the place it views. Using a poisoned projection is an error, reported
> at the use.

Shape changes are the structural operations: `add`, `remove`, `insert_at`,
`swap`, `sort`, `clear`, `replace` on a list; `put` and `remove` on a map;
reassigning the root or one of the fields on the path to the place; passing
the root to a function that keeps it mutably.

```salvo
let first = get(squad, 0) ?: unreachable!()
first.hp = first.hp + 1                           // fine
add(squad, Mut Player { name: "Cy", hp: 3 })     // squad changed shape
first.hp = first.hp + 1                           // error: `first` was poisoned by the add
```

Even `add` counts, although it moves no existing element: a function cannot
promise the compiler that a projection survives it, the way
`preserve Idx` promises that an *index* does. An index is a value, and a
wrong promise about one ends in a bounds trap; a projection is storage, and
a wrong promise about one would be a dangling view. So a projection's life
runs from its binding to the next shape change of its root, whatever the
change.

Writes *through* a projection are not shape changes (the element changed,
not the list), so they poison nothing but other projections that might name
the same element.

The same rule applies to a projection of a field: reassigning `team.roster`
poisons every projection into the old roster, while writing
`team.coach = "x"` leaves them alone.

### Mixed values and changes to the root

A change poisons only what might be a projection. A mixed value
(`proj(xs) Str | Str`) that a test has shown to hold its owned arm is not
a view of anything, so a change to `xs` leaves it readable; the test itself
stays legal after the change, because which arm a value holds does not
depend on the root.

```salvo
let v = get(xs, 5) ?: label(5)          // proj(xs) Str | Str
add(xs, "c")                            // poisons v's projection arm
if v is Str {
    println(v)                          // fine: the owned arm
} else {
    println(v)                          // error: v was poisoned by the add
}
let w = v                               // error: v might still be a view
```

The value may be narrowed before the change or after it. A value whose
type has no projection arm is never poisoned. A list of mixed values is
poisoned whole by a change to its root, as any list of projections is: its
elements cannot be read one by one after the change yet.

### Two projections at once

Two writable projections into one container might be the same element, and
the compiler assumes they are. Say nothing and it keeps a single *usable*
writable projection per container once one of them writes: a write through
one poisons the other.

```salvo
let a = get(squad, i) ?: unreachable!()
let b = get(squad, j) ?: unreachable!()
a.hp = a.hp + 1
b.hp = b.hp + 1                    // error: `squad` was mutated (through `a`) after `b` was bound
```

The same rule reaches call arguments: two writable projections into one
container in one call are refused at the second argument, and the
diagnostic names the two ways forward, which are to prove them apart, or to
write through one at a time.

```salvo
duel(get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())     // error at the second argument
```

To use both you prove them apart.
[`Disjoint`](../../lib/std/core/ref.sv#qualifier-disjoint) is a claim about
the **projections**, not about how they were found: `d is Disjoint(a)` says
that `d` does not overlap `a`, which for two projections of elements means
that `d` names a different element.

```salvo
qualifier Disjoint<T>(a: T) for T {
    fn qualifies(b: T, a: T, ?disjoint: (T, T) -> Bool) -> Bool {
        return disjoint(a, b)
    }
}
```

The test is an implicit, found where the claim is tested, so it is never
written in a type: `Disjoint(a) Player` is the whole claim. The standard
library declares exactly the two tests the compiler can answer itself:

- for two writable projections of **elements**, an identity comparison,
  which Salvo has no syntax for, so each backend answers it: Kotlin by
  reference (`===`), Rust by address. Two projections of the same element
  test false;
- for two **array slices**, that their ranges share no element.

Any other type whose values can overlap, a view of your own included,
declares its own `disjoint(a, b)`, and the test finds that one (see
[Writable views](#writable-views)). Testing `Disjoint` on a type that has
no `disjoint` is an error, and so is testing it on a scalar, which has no
storage to overlap.

Test it and both projections live at once, a write through one leaves the
other standing, and one call may take both:

```salvo
struct Entity canbe Mut { hp: Int, energy: Int }

fn duel(a: Mut Entity, d: Mut Entity) -> None => a: Mut, d: Mut {
    a.energy = a.energy - 1
    d.hp = d.hp - 2
}

let a = get(squad, i) ?: unreachable!()
let d = get(squad, j) ?: unreachable!()
if d is Disjoint(a) {
    a.hp = a.hp + 1
    d.hp = d.hp - 1                 // `a` is untouched by this
    duel(a, d)                      // and one call may take both
}
```

The test runs at run time, and the claim it leaves is about the two
projections' identity:

- a write **through** either keeps it, since the element changed but is
  still the same element;
- **rebinding** either strips it, like any dependent claim;
- a projection located inside a statement
  (`duel(get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())`)
  has no name to prove anything about, so **bind them first**.

Because the claim is about the projections, it holds whatever the
container's `get` does: an index into a list, a key into a map, or a search
through your own struct.

A claim is tested, never trusted. If a `disjoint` of your own is wrong and
lets one call take the same place twice, the program stops at that call
with `salvo: two handles to one element at <module>:<line>:<col>`, the
same on both backends.

### One projection at a time, wrapped: `update`

For the one-projection shape std wraps it, so a caller writes neither the
projection nor the claim:

```salvo
update(squad, i, (hero) -> { hero.hp = hero.hp - 3 })
update(squad, j, (hero) -> { hero.hp = hero.hp + 1 })
println("${get(squad, i).hp}")     // still the *total* read: `Idx` survived
```

[`update`](../../lib/std/core/list.sv#fn-update) takes an `i: Idx(squad)`,
hands the lambda a writable projection of that element, and **preserves
`Idx`**: an in-place write moves no boundary, so the indices you proved
remain valid and a sequence of updates stays total. An ordinary mutating
call has no such promise: after one, an index claim is gone and the total
read stops resolving until you test again. That is the conservative
default, and `preserve Idx` on a signature is how a function opts out of it
(see [Dependent qualifiers](Dependent-Qualifiers.md#keeping-a-claim-across-a-mutation-preserve)).

### Parameters are independent

Inside a function, its parameters are independent of each other: nothing
in a signature like `fn f<T>(list: Mut List<T>, t: T)` says that `t` might
be in `list`, so the body may change `list` and then read `t`. The caller
is the one who could make them overlap, so the caller is checked: a call is
refused when one argument is a projection into a value that another
parameter of the same call takes mutably, or consumes.

```salvo
fn f(list: Mut List<Str>, t: Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println(t)
}

f(ws, get(ws, 0) ?: unreachable!())     // error: `t` is a projection into `ws`, which `list` takes mutably
f(ys, get(ws, 0) ?: unreachable!())     // fine: two different lists
f(ws, copy(get(ws, 0) ?: unreachable!()))   // fine: a copy is independent
```

A capturing lambda counts as what it captures, so a lambda that writes `ws`
passed beside a projection into `ws` is refused the same way. So is a view
that can write its root (see [Writable views](#writable-views)) passed
beside a projection into that root, as a parameter taking the root mutably
would be. Two
parameters that only read may share a root freely.

### Parameters that share a root

Sometimes the aliasing is the point. A function that means to accept two
projections which might be one element says so by typing them as
projections into a container it also takes, and then it need not prove them
apart:

```salvo
fn strike(squad: List<Mut Entity>, a: proj(squad) Mut Entity, d: proj(squad) Mut Entity) -> None {
    a.energy = a.energy - 1
    d.hp = d.hp - 2                 // fine even when a and d are one element
}

strike(squad, get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())   // i and j unknown: fine
strike(squad, get(squad, i) ?: unreachable!(), get(squad, i) ?: unreachable!())   // the same entity, twice: also fine
```

A `proj(c)` parameter where `c` is another parameter is a projection
*anchored* in `c`, and the body knows it: a change to `c` poisons it there,
as it would a local. An anchor may be read-only too, which is how a
signature says "`t` may be in `list`":

```salvo
fn report(list: Mut List<Str>, t: proj(list) Str) [Console] -> None => list: Mut, t {
    println(t)                      // fine: read before the change
    remove_first(list)
    println(t)                      // error: `t` was poisoned by the change to `list`
}

report(ws, get(ws, 0) ?: unreachable!())    // fine: the signature allows it
```

The rules are few:

- `proj(c)` must name **another parameter** of the same function; anything
  else is an error at the declaration.
- Any number of parameters may name one container. Each one says `proj(c)`
  once; there is no relation to write per pair.
- The caller must pass projections **located in that very argument**. A
  projection into a different list, or an owned value, is refused, and so
  is a read-only projection where the parameter is writable; the
  diagnostic names `get`.

Whether two projections may alias is **written, never inferred**: it
changes what a caller may pass, so it stays visible in the signature.

The container may be a **field path** at the call, which is how
projections travel *beside the container they came from*:

```salvo
struct Track canbe Mut { plays: Int }
struct Playlist canbe Mut { name: Str, tracks: List<Mut Track> }

fn shuffle(tracks: List<Mut Track>, track: proj(tracks) Mut Track, other: proj(tracks) Mut Track) -> None {
    track.plays = track.plays + 1
    other.plays = other.plays - 1
}

shuffle(pl.tracks, get(pl.tracks, i) ?: unreachable!(), get(pl.tracks, j) ?: unreachable!())
```

An anchored projection may sit **anywhere inside** `c`, however deep, so a
function can take a whole library and projections into its albums' tracks:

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

And the anchor may itself be an anchored parameter: `a: proj(al)` is a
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

Two **views** of one root (see [Writable views](#writable-views)) meet in
one call the same way, and only that way, when either can write the root: a
function that takes both declares them anchored in a parameter taking the
root, and its body may write through either, overlapping or not. A call
handing two such views to parameters that are not anchored together is
refused, even when `Disjoint` has proven them apart, since the callee could
not know they share a root. Pass them to separate calls instead, where
`Disjoint` lets both stand. Two views that only read may share a root
freely, and a call that stores them (`List(a, b)`) is not writing through
them.

```salvo
struct Run<T>(a) { items: proj(a) Mut Array<T> }

fn run_of<T>(xs: Mut Array<T>, from: Int, to: Int) -> Run<T>(xs) {
    return Run { items: xs[from..to] }
}

fn swap_runs(a: Run<Int>, b: Run<Int>) -> None {
    let t = a.items[0]
    a.items[0] = b.items[0]
    b.items[0] = t
}

fn swap_in(xs: Mut Array<Int>, a: Run<Int>(xs), b: Run<Int>(xs)) -> None {
    let t = a.items[0]
    a.items[0] = b.items[0]           // fine: `b` is anchored with `a`
    b.items[0] = t
}

let xs = array_of(1, 2, 3, 4)
let a = run_of(xs, 0, 2)
let b = run_of(xs, 1, 3)
swap_runs(a, b)                       // error: two views of `xs` at one call
swap_in(xs, a, b)                     // fine: the signature allows it
```

A struct that holds a view is a view of the same root, however deeply it is
held, so it counts here as the view does.

## Slices: projecting a range

Everything so far projects one place. A **slice** projects a *range* of
places: a run of consecutive elements of a sequence, seen as one value.
Salvo's slice type is the **array**. `Array<T>` has exactly the permissions
a slice needs: its length is fixed, and a `Mut Array<T>` may have its
elements replaced and rearranged (`swap`, `sort`, `fill`, `arr[i] = v`) but
never added to or removed from. So a slice of a list is a projection of an
array:

```salvo
let scores = Mut List(3, 9, 4, 7, 1)
let middle = slice(scores, 1, 4)          // proj(scores) Mut Array<Int>: [9, 4, 7]
println(size(middle))                     // 3
println(middle[0])                        // 9: the element is scores[1], no copy
sort(middle)                              // scores is now [3, 4, 7, 9, 1]
add(middle, 2)                            // error: an array has no `add`

let text = "value: false"
let word = substr(text, 7, 12)            // proj(text) Str?: "false", no copy
println(word == "false")                  // true
```

The element type comes along unchanged, and the container's permission
follows the root's: a `List<T>` slices to a `proj(xs) Array<T>`, a
`Mut List<T>` to a `proj(xs) Mut Array<T>`, a `List<Mut T>` to a
`proj(xs) Array<Mut T>`. A `Str` is its own slice type: `substr` answers a
`proj(s) Str?`, and since a string is immutable there is no writable form.

A range is a place a reference cannot name. A reference points at one
object, and a run of elements is not an object in any backend: Rust has
`&[T]` for it, Java has the ad-hoc `subList` view, and most languages copy.
A projection with a range step describes it the same way as a single
element, and the rules on this page carry over unchanged:

- A slice is a **view**. `middle[i]` is the place `scores[1 + i]`, and
  `Idx(middle) Int` is a claim like any other, about the slice: it proves
  `middle[i]` in range, not an index of the list.
- A slice is **poisoned** by a shape change to its root, exactly as an
  element projection is.
- A write *through* a `Mut` slice (`sort(middle)`, `middle[0] = 1`) is a
  write to the root's elements in that range. Other projections into the
  range are poisoned by it, as by any write they might overlap; projections
  outside the range are not.

### Algorithms over slices

Because a slice is an array, a function written over `Array<T>` serves a
whole array, a slice of one, a list (through `slice(xs)`, which costs
nothing) and a slice of a list alike. That is the shape to write a sequence
algorithm in, and the standard library's own
([`sort`](../../lib/std/core/array.sv#fn-sort),
[`reverse`](../../lib/std/core/array.sv#fn-reverse),
[`fill`](../../lib/std/core/array.sv#fn-fill),
[`swap`](../../lib/std/core/array.sv#fn-swap) and
[`split_at`](../../lib/std/core/array.sv#fn-split_at)) are written that way.

### Two slices at once

Two slices into one array might overlap, and the compiler assumes they do,
as it does for two element projections: writing through one poisons the
other until you prove them apart. The proof is the same claim, `Disjoint`,
which for array slices tests that the two **ranges share no element** (for
element projections it tests identity). Each backend answers it directly:

```salvo
let a = slice(xs, 0, 3)
let b = slice(xs, 2, 5)
if b is Disjoint(a) {          // false here: they share xs[2]
    fill(a, 0)
    fill(b, 1)
}
```

A function that builds two slices it *knows* are disjoint does not make
the caller test it. [`split_at`](../../lib/std/core/array.sv#fn-split_at)
answers a struct whose type **states** the claim, and the function proves
it before building the value. This is how `std.core.array` declares them:

```salvo
struct Split<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

fn split_at<T>(xs: Mut Array<T>, at: Int) -> Split<T>(xs) {
    let cut = if at < 0 { 0 } elif at > size(xs) { size(xs) } else { at }
    let left = xs[0..cut]
    let right = xs[cut..size(xs)]
    assert!(right is Disjoint(left))      // true by construction; this is how the compiler learns it
    return Split { left: left, right: right }
}
```

An index outside the array is clamped, so one half is empty:
`split_at(xs, 0)` and `split_at(xs, size(xs))` are both fine, as is a
negative index or one past the end.

The type says what must hold of a `Split`; a struct literal is checked
against it, so `right` must carry the claim where the value is built, and
the `assert!` is what establishes it. Nothing is trusted. Destructuring
keeps the claim between the names it binds, so both halves are usable at
once:

```salvo
fn merge_sort(xs: proj Mut Array<Int>) -> None {
    if size(xs) < 2 { return }
    let mid = size(xs) / 2
    let { left, right } = split_at(xs, mid)             // right: Disjoint(left)
    merge_sort(left)
    merge_sort(right)                                   // left is untouched by this
    merge(xs, mid)
}

merge_sort(slice(scores))                               // the whole list, as a slice
```

### Your own slices

A container you write is built on an array, and it slices **through its
field**, with an ordinary locator whose body has a range step:

```salvo
fn slice<T>(list: ArrayList<T>, from: Int, to: Int) -> proj(list) Mut Array<T> {
    return list.items[from..to]          // a field step, then a range step
}
```

Nothing about slicing lives in the compiler beyond the range step itself,
`arr[from..to]` on an array, and `substr` on a string. The standard
library's `List` slices through its own storage the same way.

### Strings

A `Str` is immutable, so its slices are read-only, and `substr` answers
one: `proj(s) Str?`, `None` when the range is out of bounds. A string slice
compares, hashes, prints and interpolates like any `Str`, and `copy` makes
an owned one.

Editing one character of a string in place is not a write to a place, on
either backend: a Rust `String` is UTF-8, so a replaced character can change
the byte length and shift what follows, and the JVM's `setCharAt` works on
UTF-16 units and can split a surrogate pair. A program that edits characters
individually uses a `Mut Array<Char>`: `chars(s)` to build one, `arr[i] = c`
to edit it, `to_str(arr)` to make the string.

### What the backends write

On Rust a read-only slice is `&[T]` or `&str`, and a `Mut` one is
`&mut [T]`; `split_at`'s halves are positions in the array, and two of
them taken by one call are split with Rust's own `split_at_mut`. On Kotlin a slice is
the array or list with a start and an end, since the JVM has no view type
for an array range. Neither backend copies.

## Projections as parameters

Every parameter a function does not consume is read as a projection of the
caller's value: a plain `p: Player` parameter accepts an owned player or a
projection of one, and the body reads through it. Writing the parameter as
`p: proj Player` says the same thing explicitly, and may be preferred where
the function's whole point is to look into something.

A projection parameter is always *kept*: there is nothing to consume, since
the value belongs to the caller. A `Mut` parameter the function keeps
(`p: Mut Player`, written through, handed back) accepts a `proj(c) Mut Player`
and is one; `p: proj Mut Player` says the same thing explicitly.

### What a projection may be passed to

`proj(p) T` may appear wherever a type does: the whole result
(`-> proj(xs) Player`), a nullable (`-> (proj(list) T)?`), a union arm
(`-> Emitted (proj(p) T) | Finished`), a tuple element, a type argument and
a struct field. A projection's type says so (`proj Str`,
`Mut List<proj Str>`, `Emitted (proj Str) | Finished`) in diagnostics, on
hover, and through generics. As types, an owned value satisfies a projected
position (it can do strictly more) and not the other way round, and the
projection is never dropped silently. Passing a projection *as an
argument* is more permissive, and follows from what the callee does with
the parameter:

- A callee that only **reads** a kept, non-`Mut` parameter accepts a
  top-level projection even where the parameter is written owned.
- A callee that **writes through** a `Mut` parameter accepts a writable
  projection (one of a `Mut` element with a known place), and refuses a
  read-only one or one with no known place.
- A callee that **consumes** the parameter, or expects the projection
  **nested** inside the type (a union arm, a type argument: `List<Str>` and
  `List<proj Str>` are different types), refuses it, with an error naming
  which stood in the way and the remedies (write the `proj`, or pass
  `copy(...)`). A projection is never given away: returning one from a
  function whose result is owned, or storing it by move into an owned slot,
  is the same error. Storing it into a projection slot is not giving it
  away.
- The one exception is Copy scalars: `proj Int` *is* `Int`, since the
  number is the value itself on both backends.

In overloading, an owned position beats a projected one, the way one arm
beats its union: `proj` accepts more, so it says less.

A projection of a union, `proj (A | B)`, is matched by a `when` arm by arm,
and each arm is still a projection (`proj A` inside `is A`), so a borrowed
union is taken apart without copying (see
[A borrowed subject](Control-Flow.md#a-borrowed-subject)).

## Projections inside types

A projection may be an element of a list or a field of a struct, and then
the *type* carries the root, so that the compiler knows what the whole
value depends on.

### In a list

[`filter`](../../lib/std/core/seq.sv#fn-filter) answers the source's own
elements, not copies:

```salvo
fn filter<T canbe proj, [E]>(list: List<T>, keep: (T) [E] -> Bool) -> Mut List<proj(list) T>
```

The result is a list of views into `list`. (`canbe proj` lets `filter` take
a list that itself holds projections; see
[Projections and generics](#projections-and-generics).) It is poisoned when `list`
changes shape, like a single projection would be, and a caller who wants
copies writes `filter_to` or copies the elements.

```salvo
let cheap = filter(prices, (p) -> p < 10)    // Mut List<proj(prices) Int>
println(size(cheap))
add(prices, 3)                               // poisons `cheap`
```

Two lists give two roots, each on its own position, as in a function of
your own that pairs two lists up:

```salvo
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(proj(xs) T, proj(ys) U)>
```

Each position answers to its own root: a change to `ys` poisons the `.1`
of every pair and leaves the `.0`s readable.

The same holds over an iterator: the iterator form of `filter` answers
`Mut List<proj(it) T>`, a list of borrows of whatever the iterator walks.
For a list of your own copies,
[`filter_to`](../../lib/std/core/seq.sv#fn-filter_to)`(dest, it, keep)`
copies each kept element into `dest`, and says so twice: in its `_to`
name, and in the `?copy` implicit it takes so that the copy is the element
type's own.

A list may hold writable projections too, and then the list **is** a
writable projection of their root: a `Mut List<proj(squad) Mut Player>` is
a view of `squad`, poisoned when `squad` changes shape, and while it lives
`squad` is lent to it. The same `filter` makes one: over a `List<Mut
Player>`, its `proj(list) T` is a `proj(squad) Mut Player`, a place. Collecting
the elements a predicate picks and writing through them is then direct:

```salvo
fn heal_all(ps: List<proj Mut Player>) -> None {    // places in whatever the caller has
    for p in ps { p.hp = 10 }
}

let hurt = filter(squad, (p) -> p.hp < 5)      // Mut List<proj(squad) Mut Player>
for p in hurt { p.hp = 10 }                     // each is a place in squad
println(size(hurt))                             // it passes on like any list
heal_all(hurt)                                  // to a function of your own as well
```

A list of writable projections holds only places: an owned `Mut Player` is
not a place in `squad`, so it cannot be added to one. A list of read-only
projections holds projections, literals and named values (see [Owned
values in a projection's place](#owned-values-in-a-projections-place)); a
list that also takes values computed on the spot says so in its element
type, `Mut List<proj(xs) Str | Str>`. Writing the root in a list's type
makes the list a view of it from its declaration: a change to `xs` poisons
`views` whatever was stored in it.

Projections held in **one value** differ from the same projections held in
separate variables in one way. Separate variables might be the same
element, so a write through one poisons the other until you prove them
apart. Projections inside one list or one struct are positions in one root,
like two parameters anchored at one container: they may alias, no proof is
needed, and a write through one leaves its siblings standing. Only a shape
change to the root poisons them, all together. Two *lists* of projections
into one root are two values, and might share an element.

### In a struct

A struct may hold projections as fields. It is then a **view**: a value that
depends on something else. A struct whose projections are all read-only
writes them as plain `proj T` fields and declares nothing else; a value of
such a type follows the default for a read-only result, borrowing from
every parameter the function that made it keeps:

```salvo
struct Enumerated<T> {
    index: Int,
    elem: proj T
}

fn next<T>(it: Mut ListEnumerateIter<T>) -> Emitted Enumerated<T> | Finished   // borrows from it
```

A struct that must say *which* value it looks into declares its **roots**
in parentheses after its type parameters, the way a type lists the values
it depends on elsewhere (`Idx(list) Int`, `proj(c) T`, `Disjoint(a)`), and
each field names the root it projects:

```salvo
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys)
```

A use names the roots in the same parentheses, as `pair_up`'s result does.
In a parameter they are usually left off (`p: Pair<T, U>` takes a pair into
whatever the caller has, independent of the other parameters); written,
naming other parameters, they anchor it, as `proj(c)` does
(`w: Window<T>(d)` takes a window into the `d` the caller passes). On a
local they are inferred, or written and checked. Each field answers to its
own root: a change to `ys` poisons a `Pair<T, U>(xs, ys)`'s `second` and
leaves its `first` readable.

Roots come first in the parentheses, followed by the type's fn slots, which
`?` marks. A slot is declared with its type (`?hash: (K) -> Long`) or as a
fns group, which declares each of its members (`?Hashed<K>` declares `hash`
and `eq`), and named at a use (`Lookup<K, V>(m, ?hash)`).

A `proj` field takes what a `proj` variable takes: a projection, a literal,
or a named value, which the struct then borrows (`Holder { elem: d }` is a
view of `d`). A field that may hold a value of its own is written mixed,
`elem: proj Str | Str`.

A view is an ordinary owned object otherwise: its `Mut` is real (an
iterator is advanced in place), its fields that are not projections are its
own, and it may be moved, stored, or passed on. What it may not do is
outlive what it projects. An iterator over a list is the everyday case:

```salvo
struct ListIter<T> : Next<self, proj T> canbe Mut {
    items: proj List<T>,   // borrows the list it walks
    at: Int                // its own position
}

fn iter<T>(list: List<T>) -> Mut ListIter<T> {
    return Mut ListIter<T> { items: list, at: 0 }
}
```

`let p = iter(xs)` links `p` to `xs`, so `xs` cannot be moved or changed in
shape while `p` is alive. Nothing had to be written on `iter` for that,
because **a result that can hold a borrow lends every kept parameter**
(Copy scalars aside, since they are copied in): `iter` has one, `list`.
Where that is too much (a function taking two lists whose result borrows
only one), the signature names the root on the position that holds the
borrow (`-> Mut List<proj(list) T>`), the roots of a struct
(`-> Pair<T, U>(xs, ys)`), or a field in the deduction clause,
`=> .items: proj(list)`. The same forms sit on a fn type's own return
(`?pick: (c: List<T>) -> Mut List<proj(c) T>`).

- A written root must name every lend the body performs; it may name more
  (a generic body lends through opacity the analysis cannot see, and the
  annotation is how it says so).
- Returning a view rooted in a *local* is an error: the local dies with the
  call.
- The body is never consulted for the lends a caller sees: they are the
  signature's, and the body is only checked against them.

A mutable view may be made to project something else: assigning a `proj`
field re-points it. A function that does so says which field and from
what, `=> v: Mut, v.items: proj(other)`, and the caller's variable at `v`
is linked to `other` from the call on.

### Iterators borrow

An iterator struct that walks data declares `: Next<self, proj T>`, and its
`next` returns `Emitted (proj(p) T) | Finished`: the element is a
projection of the iterator, which projects the source. A generator (a
countdown, a random stream) declares `: Next<self, T>` and emits owned
values. The two must agree: an obligation at `proj T` with an owning
`next`, or the reverse, is an error. Reading combinators accept both. An
`iter fn`'s generated struct borrows its parameters the same way
(`list: proj List<T>`), so nothing is copied when the iterator is made; an
`iter fn` that wants a snapshot writes `copy(...)` in a `state`
initializer. [Iterators](Iterators.md) has the whole protocol.

An iterator's element is a projection with no known place, so it may only
be read, whatever its element type. To write through what a walk finds,
loop over the container itself (`for p in team.roster`), whose element is a
place.

### A view of a temporary

A view's root must outlive it, so binding, returning or storing a view of a
temporary is an error: `let p = iter(List(1, 2))` dies at the end of its
statement (the diagnostic says to `let` the list first). *Using* one within
the statement is fine (`map(iter(List(1, 2)), f)`, `for x in iter(List(1, 2))`):
the temporary lives that long on both backends.

### A capturing lambda is a view

A lambda's body can hand out projections rooted in a *capture*:
`map(indices, (i) -> (get(all, i) ?: unreachable!()))` returns elements of
`all`, and no function type can say so (`proj(…)` names parameters, and
captures have no name). So the closure itself carries the fact: it holds a
borrow of every non-Copy variable it reads from the enclosing scope,
exactly as a struct holds its `proj` fields. Binding the lambda links it to
those variables, a call result built from the lambda is linked through it,
and moving or mutating a captured variable poisons the closure, the same
discipline every view lives under.

- A lambda that captures nothing holds nothing (`map(p, (w) -> w)` binds
  freely).
- A Copy scalar capture is the value itself.
- A capture the body *consumes* is owned by the closure rather than
  borrowed: that is the lambda that becomes `once` (see
  [`once` values](Deductions-and-Ownership.md#once-values)).

### Writable views

A struct may hold a **writable** projection, and then the struct is a
writable projection of that root: a *view* that can change what it looks
at. This is how a slice of something that is not an array is written, so it
is also how you give a container of your own a slice with its own API. A
deque stored as a ring buffer has ranges that wrap around, so an array slice
cannot describe one; a window onto it can:

```salvo
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {                 // d: the deque this window looks into
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn size<T>(w: Window<T>) -> Int { return w.len }

fn get<T>(w: Window<T>, i: Idx(w) Int) -> proj(w) T {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]        // a place in w, so in d
}

let q = Mut Deque(…)                  // a Deque<Mut Player>
let back = window(q, 5, 3)            // back: Window<Mut Player>(q)
let i = 0
if i is Idx(back) {
    let p = get(back, i)              // proj(back) Mut Player: a place in q
    p.hp = 7                          // writes q's element
}
add_last(q, Mut Player { name: "Cy", hp: 3 })   // poisons `back`: q changed shape
```

The rules a view follows are the ones a single writable projection follows,
applied to the whole value:

- **It names its root.** A struct with a writable projection field declares
  the root in its parentheses; there is no default root for a writable
  projection, as there is none for a writable result. In a *parameter* the
  root may be left off (`w: Window<T>` takes a window into whatever the
  caller has); in a *result* it is named (`-> Window<T>(d)`); on a local it
  is inferred, or written and checked.
- **It lends its root.** While a `Window<T>(q)` lives, `q` is lent to it: a
  shape change to `q` poisons the window, and writing through the window
  poisons other projections into `q` that might overlap it. A struct that
  holds a view is a view of the same root, by the same rule.
- **Its locators chain.** `get(w, i)` answers a place in `w`, which is a
  place in `d`; the caller's result is rooted at `q`.
- **Two views might overlap.** The compiler assumes they do until the
  program proves otherwise, and the proof is yours to define: a view type
  that is to be proven apart declares its own `disjoint`, which `Disjoint`
  then finds. Without one, `right is Disjoint(left)` is an error, since the
  compiler's own tests (element identity, array ranges) say nothing about
  what a window looks at. The proof lets the two be used in **separate
  calls**; one call takes both only through parameters anchored in their
  root ([Parameters that share a root](#parameters-that-share-a-root)).
  For a window the author writes:

```salvo
fn disjoint<T>(a: Window<T>, b: Window<T>) -> Bool {    // what `Disjoint` tests for windows
    return a.from + a.len <= b.from || b.from + b.len <= a.from
}

let left = window(q, 0, 4)
let right = window(q, 4, 4)
if right is Disjoint(left) {
    fill(left, 0)
    fill(right, 1)                    // both at once
}
```

A `split` that hands back two halves proves the claim itself, as `split_at`
does for arrays: its result type states `right: Disjoint(left)`, and the
body asserts the test before building the value. Destructuring the result
binds both views with the claim between them, and reading them as fields
does the same: `s.left` is a field step off the place `s`, so
`fill(s.left, 0); fill(s.right, 1)` writes both. The halves of
[`split_at`](../../lib/std/core/array.sv#fn-split_at) are array slices,
which `Disjoint` proves apart at one call too, so `both(s.left, s.right)`
takes the two halves at once, as `both(left, right)` does after
destructuring.

A view of a view lies within it, and a claim about either reaches the
positions each answers: with `Disjoint` between two windows, positions taken
through sub-windows of each are apart too.

Since a view lends its root for its whole life, a view cannot be stored
past the root's life, cannot be sent to an actor, and cannot be a key. For
a reference that must outlive the flow the compiler can see, use an arena
([What a projection is not, yet](#what-a-projection-is-not-yet)).

## Checking a local's root

A local bound to a projection has its root inferred, and the editor shows
it on hover. You may also write it, and then it is checked:

```salvo
let s: proj(xs) Str = get(xs, 0) ?: unreachable!()    // fine
let t: proj(ys) Str = get(xs, 0) ?: unreachable!()    // error: this projects xs, not ys
let u: Str = get(xs, 0) ?: unreachable!()             // error: a projection is not an owned Str; copy it
```

The last line is the common mistake. A projection never silently becomes an
owned value; `copy` is the one operation that does that. The other way
round needs nothing: `let v: proj(xs) Str = "literal"` is fine, since an
owned value can stand wherever a read-only projection can.

## Projections and generics

A type parameter does not stand for a projection unless it says so, the
way it does not stand for a linear value unless it says `canbe linear`. A
generic function opts in with **`canbe proj`**:

```salvo
fn names<T canbe proj>(xs: List<T>, ?to_str: (T) -> Str) -> Str {
    let out = Mut Str()
    for x in xs { append(out, to_str(x)) }
    return out
}

let hurt = filter(squad, (p) -> p.hp < 5)    // Mut List<proj(squad) Mut Player>
println(names(hurt))                          // T = proj(squad) Mut Player
```

`canbe proj` covers both kinds: `T` may then be a read-only projection or a
writable one. The body is checked once, as if `T` may be a projection:

- it may read a `T`, pass it on, and store it where a `T` goes (a
  `List<T>`, a `T` field, the result), and a value holding it is then a
  view of the caller's root, which the caller's rules follow;
- it may not put a `T` anywhere that is not `T`-typed, or send one to an
  actor, which a projection could not survive;
- it never writes through a `T` itself (nothing says a `T` is a place), but
  it may pass one to a callback that takes `x: Mut T`, and with `T` a
  writable projection that writes the caller's root.

With both opt-ins, `T canbe linear | proj` (in either order), `T` is a
linear owned value or a projection, never both, since a projection is never
consumed: the body is checked under both assumptions, so it may neither drop
a `T` nor send or store one past its root. std's
[reverse](../../lib/std/core/list.sv#fn-reverse),
[remove_at](../../lib/std/core/list.sv#fn-remove_at) and `add` say it: they
move elements within the list or out of it and drop none.

A callback parameter written as a bare `T`, `f: (x: T)`, only reads its
argument, even where `T` is a `Mut` type or a place: a lambda passed there
may not write through `x`, and the callback must say `f: (x: Mut T)` for one
that does. This holds where `T` is an element the function hands the
callback (it appears inside another parameter's type, such as `xs:
List<T>`, or in an implicit): an accumulator passed in bare, like
[reduce](../../lib/std/core/seq.sv#fn-reduce)'s `init: A`, is the caller's
own value, and a lambda may write it.

```salvo
fn each<T canbe proj>(xs: List<T>, f: (x: T) -> None) -> None => xs {
    for x in xs { f(x) }
}

fn each_mut<T canbe proj>(xs: Mut List<T>, f: (x: Mut T) -> None) -> None => xs: Mut {
    for x in xs { f(x) }
}

let hurt = filter(squad, (p) -> p.hp < 5)    // Mut List<proj(squad) Mut Player>
each(hurt, (p) -> { p.hp = 10 })              // error: `each` lends `p` read-only
each_mut(hurt, (p) -> { p.hp = 10 })          // fine: writes `squad`
```

The elements handed to an `(x: Mut T)` callback must themselves be
writable: `T` a `Mut` type or a place, or the container's own element type
written `Mut T`, as [update](../../lib/std/core/list.sv#fn-update)'s `List<Mut
T>` is. A `Mut List<Player>` holds players that are never changed in place
(its `Mut` is the right to change its shape), so `each_mut` over one is
refused at the call, whatever the callback does.

Without `canbe proj`, a projection cannot instantiate `T`, with one
exception: a projection passed to a bare parameter `x: T` that the function
keeps is lent for the call, and `T` is bound to the projected type. A kept
`T` and a `proj T` are two spellings of one thing, so `fn show<T>(x: T)`
takes `get(xs, 0) ?: unreachable!()` with `T = Str`. What needs the opt-in
is a projection *held* by the function: inside a `List<T>`, a field, or the
result, and a `T` that only its implicit parameters mention. A `T` that
`?Next<It, T>` answers, or an `It` that `?iter: (c: C) -> Mut It` mints, is
the body's to keep or send like any other, so `fn total<C, It canbe proj, T
canbe proj>(c: C, ?iter: (c: C) -> Mut It, ?Next<It, T>)` says so; the
iterator of even an owned list is a view of it. The `C` of a bare `c: C`
handed to such an implicit is still only lent.

A parameter written `proj T` accepts both an owned value and a projection,
and binds `T` to the underlying type either way, so
`copy<T>(value: proj T) -> T` answers an owned `Str` for a `proj(xs) Str`.

Writing through generically is what a locator over a generic container is
for: `get<T>(list: ArrayList<T>, …) -> proj(list) T` hands out a writable
projection exactly when `T` is a `Mut` type at the call, and `filter`'s
`Mut List<proj(list) T>` is a list of places exactly then.

The standard library's generic functions that should accept views say
`canbe proj`: `map`, `filter`, `reduce`, `iter`, `size`, `to_str`, `eq` and
`hash` among them.

## Platform functions

A `platform fn` is declared in Salvo and implemented by host code, one body
per backend, and a `platform handler` implements an effect's members the
same way (see [Backends](Backends.md#platform-functions)). Host code is
written against one shape for each parameter and result, and Salvo cannot
see what it does, so projections meet it under rules of their own. They are
the same for the standard library's platform functions and for yours.

**A projection written in the signature is fine**, read-only or writable,
because the declared type fixes its shape: `-> proj(list) T?` over a
`List<T>`, `xs: List<proj(c) Mut Player>` beside `c`, `-> proj(xs) Str`.
`salvo platform generate` writes the host stub to match.

**A writable projection's root must have a concrete type**, since host code
cannot build a position into a type it does not know: `-> proj(c) Mut T`, or
a parameter `unit: proj(c) Mut Unit`, with `c: C` a type parameter is an
error at the declaration.

**`canbe proj` admits places only where the host cannot reach the
elements.** Host code gets hold of a `T`'s contents through a capability
over `T`:

- a callback whose type mentions `T`, as a parameter (`weight: (x: T) ->
  Int`) or inside one (`weights: List<(x: T) -> Int>`);
- a fn slot of a parameter's type over `T`: a `Set<T>(?hash, ?eq)` hashes
  its elements, and a map its keys;
- a field of a parameter's struct type that holds either (`w: Weigher<T>`
  with `struct Weigher<T> { f: (x: T) -> Int }`);
- an implicit parameter or group over `T`, where the declaration has one
  (`?Hashed<T>`).

With none, the host can only store the `T`s it was given and hand them
back, so a place is as good as a value there, and places may instantiate
`T`. With one, the host could read through a place or keep it, so places
held there are an error at the call; read-only projections are fine. A place
passed to a bare kept `T` is only lent for the call either way.

```salvo
platform fn tally<T canbe proj>(xs: List<T>) [] -> Int => xs
platform fn tally_by<T canbe proj>(xs: List<T>, weight: (x: T) -> Int) [] -> Int => xs, weight

let hurt = filter(squad, (p) -> p.hp < 5)            // places in `squad`
tally(hurt)                                          // fine: the host only counts them
tally_by(hurt, (p) -> p.hp)                          // error: the host calls `weight` on them
tally_by(filter(words, (w) -> size(w) > 3), size)    // fine: read-only projections
```

**The rule follows a type parameter through Salvo functions.** A Salvo
function's own `canbe proj` parameter passed on to such a platform function
is accepted where it is written, since whether it may be a place is its
callers' question. Places that instantiate it are then an error at the call
that gives them, naming the chain, however many Salvo functions lie between:

```salvo
fn names<T canbe proj>(xs: List<T>, weight: (x: T) -> Int) -> Int {
    return tally_by(xs, weight)                      // fine here
}

names(hurt, (p) -> p.hp)        // error: `names` → `tally_by` (through the callback `weight`)
```

The standard library's [sort](../../lib/std/core/list.sv#fn-sort) is such a
chain: it hands its list to the host's sort with the `cmp` it found, so
sorting places is refused; sorting the list itself, or a list of read-only
projections, is not.

**An effect's member is host code at every call when any `platform handler`
implements the effect**, since the call cannot know which handler serves it;
the same test applies to the member's signature.

A list of places given to a platform function of your own runs on Kotlin; on
Rust it is refused for now, since there it is a list of positions into a
root the host code is not given.

## What the backends do

Nothing on this page depends on the backend, but it helps to know what each
writes. Every program on this page prints the same on both.

**Kotlin** has object references, so a projection of a struct or a
collection is the object itself, and reading or writing through it is
ordinary field access. A projection is only ever written through when it
projects a struct or a container, since a scalar has no `Mut` (a scalar is
written by writing the struct or buffer that holds it), so every projection
Kotlin needs is an object identity. A slice is the array or list with a
start and an end. Where one call takes two writable projections that a
`Disjoint` claim let through, Kotlin checks at the call that they are two
places, so a wrong `disjoint` stops the program as it does on Rust.

**Rust** has borrows, and read-only projections are borrows: a `proj(xs) Str`
is a `&str` (an optional or union one `Option<&T>`, `Union2<&T, Finished>`),
a `List<proj(xs) Str>` is a `Vec<&str>`, a read-only parameter
is `&T`, and a read-only view struct carries a lifetime (`ListIter<'s, T>`)
that a lent parameter ties (`iter<'a, T>(list: &'a Vec<T>) -> ListIter<'a,
T>` where elision cannot). A function whose result is a concrete read-only
projection answers a plain `&T`. A mixed value, `proj(xs) Str | Str`, is
an ordinary union enum, `Union2<&str, String>`: one arm a borrow, the other
owned. A literal held by a projection is a `&'static str`, and a named
value a slot views is borrowed where it is.

A borrow carries one lifetime for everything it holds, so a value holding
borrows of several roots (a `zip`'s pairs, a `Pair<T, U>(xs, ys)`), or a
mixed value, could not be read after a change to one of its roots, even
where that change leaves the part read alone. So a **local** that the
program reads after such a change is held as **positions** instead: each
projection in it is the index of its element in its root (or a constant),
looked up again at each read, and the root is the local's to know. A call's
pairs become indices where the call is bound, a mixed pick keeps the index
its lookup found, and reading `p.first` is `xs[i]`. Functions do not see
the difference: parameters and results keep their borrows.

```salvo
let pairs = zip(names, tags)            // on Rust: the pairs' indices
let first = get(pairs, 1) ?: unreachable!()
add(tags, "z")
println(first.0)                        // names[i]: fine on both backends
```

Not every value can be held so yet. A tuple of projection variables, a
pick straight out of a call's list, a map's values and a value of a
function that answers no list element are not, and a function that reads
one of them after such a change is refused with a message on Rust; the
Kotlin backend runs it. Read before the change, or copy what you need,
and Rust renders it.

Two views of one root at one call where either can write it are always
anchored in a parameter taking that root, so Rust passes the root once, `&mut`, and each view finds
its places there; no split is needed, and views that overlap are fine.

### A writable projection is a path

A *writable* projection cannot be held as `&mut` while its container is
also in use, so on Rust it is a **path** instead: the dynamic positions from
the root to the place (an index for a list, a slot for a map, a tuple of
them for a nested place). The path is computed once, by running the
locator, and every use resolves it against the root again.

```text
Salvo                                         Rust
let boss = get(squad, i) ?: unreachable!()    let __h1__: usize = get_platform_(&squad, i).expect(…);
boss.hp = boss.hp + 5                         squad[__h1__].hp = squad[__h1__].hp + 5;
let n = size(squad)                           let n = squad.len();          // legal: no live borrow
boss.hp = boss.hp + n                         squad[__h1__].hp = squad[__h1__].hp + n;
```

A locator renders as the function answering its path, under its own name,
and nothing else: std's `get` overloads become `get_platform_` (the
optional form, a platform primitive) and `get`, which answer a position,
and there is no `&mut`-returning version beside them. Since the path is
read off the types and the locator's body, it exists for any container's
`get`, and what you can do with a projection never depends on how `get` is
written. A container needs no `get` of its own for the structs a path
passes through:

```salvo
struct A canbe Mut { b: B }
struct B canbe Mut { c: List<Mut Str> }

fn get(a: A, index: Int) -> proj(a) Mut Str? {
    return get(a.b.c, index)          // answers `Option<usize>` on Rust
}

let s = get(a, 1) ?: unreachable!()   // used as `a.b.c[__h1__]`
```

When there is one way from container to element, the path is just its
positions: `squad[__h1__]` above, `a.b.c[__h1__]` here. When a locator can
answer from different fields, the path is a generated enum with one variant
per way, and each use resolves it with a `match`. A league whose `get`
reaches a player either through a team in a map or on the bench:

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

A container that is a type parameter (`proj(c)` with `c: C`) resolves its
path through the runtime's `Proj<C, E>` trait, which every concrete
container and element pair implements: `resolve` for a write, `resolve_ref`
for a read, and `resolve_split` for two proven-distinct projections at
once.

### What paths buy

A bound `&mut squad[i]` would forbid the `size(squad)` in the middle.
Salvo's rules allow it, because a *read* of the container cannot invalidate
a projection into it, and the path is what lets Rust agree. The same
carries every other shape a live `&mut` could not survive:

- **A search that lends what it found** returns a path, so there is no
  borrow to keep alive past the loop, and the caller may go on reading the
  container it searched.
- **A projection across a closure or trait boundary** (`fns Get`'s
  `get`, an effect member that locates) travels as data, a closure
  answering a position, so the borrow is created on the far side of the
  boundary instead of crossing it.
- **Parameters that share a root** render as the container, borrowed once,
  plus a path per projection:
  `pub fn strike(c: &mut Vec<Entity>, __c1_: usize, __c2_: usize)`, indexing
  `c[__c1_]` and `c[__c2_]`. When the two coincide they index the same
  storage, which is what Kotlin does natively. Rust cannot express this
  with references at all: `&mut` has no way to say "these may coincide"
  (E0499). At the call the paths are computed first, so the container's
  `&mut` is the only borrow: `strike(&mut squad, __c1_, __c2_)`, or
  `shuffle(&mut pl.tracks, …)` for a field path.
- **Proven-distinct projections** (`Disjoint`) split where their paths
  diverge: `salvo_pair_mut` (a `split_at_mut`) at a list position,
  `Map::pair_mut` at a map slot, and plain disjoint borrows at different
  fields. For two projections into one list that is the pattern a Rust
  programmer writes by hand, and the one rustc's own E0499 suggests:
  `if __h5__ != __h6__ { let (a, d) = salvo_pair_mut(&mut squad[..], __h5__, __h6__)…; duel(a, d) } else { panic!("salvo: two handles to one element at …") }`.
  The `Disjoint` test itself compares the two materialized references by
  address.
- **A projection across a disjoint mutation** resolves its path again,
  which agrees with Kotlin precisely because the field it names was
  untouched. Rust splits borrows by field *within* a function, never across
  a call, so the hand translation is E0502.
- **A writable view** is its positions too: a `Window<T>` is a struct of a
  start and a length with no borrow in it, and a function taking a view
  receives the root alongside, the way a function taking two projections
  into one root does. A list of writable projections is a `Vec<usize>`,
  read as `squad[hurt[k]]`, and it travels the same way: into a function,
  inside a struct or an optional, through a closure. A view over several
  roots (`Pair<T, U>(a, b)`) takes each root alongside, and a view over a
  field of its root (`Window { deque: o.inner }`) takes that field; given
  to a parameter anchored in that root (`bump_at(o, w)`), it takes the root
  and the path from it to the field, as data, as a locator answers one.
  A function whose returns pick the field at run time (`o.a` or `o.b`, an
  element of an array in `o`) answers a view carrying that path, which the
  caller resolves at its argument.
- **A `canbe proj` function** is emitted once, generic over how its
  elements are held: it takes the root alongside (nothing, for owned values
  or borrows) and reads each element through the runtime's `Proj` trait,
  which owned values, borrows and positions all implement. A function
  without `canbe proj` is emitted as it would be with no projections in
  the program.

Some of these shapes the Rust backend does not render yet, and refuses
with an error where Kotlin runs them: a view whose writable fields over
one root have different types;
a fn value answering a view over several roots; two views of one root, or two roots of one view given the same
root, written at one call; and a list of unions or optionals of
projections given an owned value.

The cost is honest: a path is resolved per use, where a `&mut` is free,
and the bounds check is paid unless a claim has removed it. A `get` read
resolves its position once, where it is used (`&squad[__h1__]`).

## What a projection is not, yet

Two shapes follow naturally from "a view of a place" and are planned, not
built:

- **Field sets**: a projection onto several fields of a struct,
  `proj(p) Mut { str, pos }`, so a function may be handed part of a value
  while the caller keeps working on the rest.
- **Arenas**: for a reference that must outlive the flow the compiler can
  see (a struct field, actor state, a message), a standard-library
  `Arena<T>` with `Key<T>` values that answer `None` once stale, checked at
  use time rather than compile time.
