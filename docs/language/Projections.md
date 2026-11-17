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
element if you wanted your own.

A projection with `Mut` may be written through, but the projection *itself*
is still a view: you cannot assign a new value to `b` as a whole, and you
cannot move it out of the list. Replacing an element is the container's
operation ([`replace`](../../lib/std/core/list.sv#fn-replace)).

### What writing through a projection means for the root

Writing `b.hp = 1` is a write to `live`, and the compiler records it as one:
anything that was proven about `live[0]` by a test is re-checked, and any
*other* projection of the same element is invalidated, since the compiler
cannot know whether the two are the same element unless you prove it (see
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
anything that *borrows* from `xs`, including a value handed back by a lambda
or by a generic function the compiler cannot see into. Such a projection can
be read but, having no known place, can never be written through, whatever
its element type.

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

A hash map over buckets composes a delegation, a search and a field step:

```salvo
struct Entry<K, V> canbe Mut { key: K, value: V }
struct HashMap<K, V>(?hash, ?eq) canbe Mut {
    buckets: Mut ArrayList<Mut ArrayList<Mut Entry<K, V>>>
}

fn get<K, V>(map: HashMap<K, V>, key: K) -> proj(map) V? {
    let bucket = get(map.buckets, bucket_of(map, key))   // a place in map
    for e in bucket {                                    // so each e is one
        if e.key == key { return e.value }               // and so is its field
    }
    return None
}
```

Nothing here is special to the compiler. `Idx` works for any container with
a `size` ([Dependent qualifiers](Dependent-Qualifiers.md)), and a locator
over a generic `T` hands out `proj(list) Mut X` or `proj(list) X` depending
on what `T` is at the call.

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
`proj(a, b) Player`, read-only, is fine and means "from either".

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

### Two projections at once

Two writable projections into one container might be the same element, and
the compiler assumes they are. Holding two and writing through one poisons
the other. To use both you prove them apart:
[`Disjoint`](../../lib/std/core/ref.sv#qualifier-disjoint) is a claim about
the two projections' identity, tested at run time.

```salvo
let a = get(squad, i) ?: unreachable!()
let d = get(squad, j) ?: unreachable!()
if d is Disjoint(a) {
    a.hp = a.hp + 1
    d.hp = d.hp - 1                 // `a` is untouched by this
    duel(a, d)                      // and one call may take both
}
```

For the one-projection shape,
[`update`](../../lib/std/core/list.sv#fn-update) wraps it:
`update(squad, i, (hero) -> { hero.hp = hero.hp - 3 })` hands the lambda a
writable projection of one element and promises not to move any boundary,
so index claims survive it.

### Parameters that share a root

A function that takes two projections into the *same* container can say so,
and then it need not prove them apart:

```salvo
fn strike(squad: List<Mut Player>, a: proj(squad) Mut Player, d: proj(squad) Mut Player) -> None {
    a.hp = a.hp - 1
    d.hp = d.hp - 2                 // fine even when a and d are one element
}

strike(squad, get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())
```

A `proj(c)` parameter where `c` is another parameter is a projection
*anchored* in `c`. The caller must pass a projection into that very
argument; the body may use any number of them, because they are all
positions in one container and the backends write them as such. A chain is
fine too: `a: proj(lib) Mut Album, t: proj(a) Mut Track`.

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

- A slice is a **view**. `middle[i]` is the place `scores[1 + i]`;
  `Idx(middle) Int` is a claim like any other, and an index proven for the
  slice is proven for the list, offset by the slice's start. `NonEmpty`,
  `Sorted` and `binary_search` work on a slice because it is an array.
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
([`sort`](../../lib/std/core/array.sv#fn-sort), `reverse`, `fill`,
`binary_search`) are written that way.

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
it before building the value:

```salvo
struct Split<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

fn split_at<T>(xs: Mut Array<T>, at: Idx(xs) Int) -> Split<T>(xs) {
    let left = xs[0..at]
    let right = xs[at..size(xs)]
    assert!(right is Disjoint(left))      // true by construction; this is how the compiler learns it
    return Split { left: left, right: right }
}
```

The type says what must hold of a `Split`; a struct literal is checked
against it, so `right` must carry the claim where the value is built, and
the `assert!` is what establishes it. Nothing is trusted. Destructuring
keeps the claim between the names it binds, so both halves are usable at
once:

```salvo
fn merge_sort(xs: proj Mut Array<Int>) -> None {
    if size(xs) < 2 { return }
    let mid = size(xs) / 2
    if mid is Idx(xs) {                                 // true here; split_at takes a proven index
        let { left, right } = split_at(xs, mid)         // right: Disjoint(left)
        merge_sort(left)
        merge_sort(right)                               // left is untouched by this
        merge(xs, mid)
    }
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
and is one.

## Projections inside types

A projection may be an element of a list or a field of a struct, and then
the *type* carries the root, so that the compiler knows what the whole
value depends on.

### In a list

[`filter`](../../lib/std/core/seq.sv#fn-filter) answers the source's own
elements, not copies:

```salvo
fn filter<T, [E]>(list: List<T>, keep: (T) [E] -> Bool) -> Mut List<proj(list) T>
```

The result is a list of views into `list`. It is poisoned when `list`
changes shape, like a single projection would be, and a caller who wants
copies writes `filter_to` or copies the elements.

```salvo
let cheap = filter(prices, (p) -> p < 10)    // Mut List<proj(prices) Int>
println(size(cheap))
add(prices, 3)                               // poisons `cheap`
```

Two lists give two roots, each on its own position:

```salvo
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(proj(xs) T, proj(ys) U)>
```

A change to `ys` poisons the `.1` of every pair and leaves `.0` readable.

A list may hold writable projections too, and then the list **is** a
writable projection of their root: a `Mut List<proj(squad) Mut Player>` is
a view of `squad`, poisoned when `squad` changes shape, and while it lives
`squad` is lent to it. Collecting the elements a predicate picks and
writing through them is then direct:

```salvo
let hurt = filter(squad, (p) -> p.hp < 5)      // Mut List<proj(squad) Mut Player>
for p in hurt { p.hp = 10 }                     // each is a place in squad
```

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

A use names the roots in the same parentheses, as `pair_up`'s result does;
in a parameter they are left off (`p: Pair<T, U>` takes a pair into whatever
the caller has), and on a local they are inferred, or written and checked.
Roots share the parentheses with a type's fn slots, which `?` marks
(`Lookup<K, V>(m, ?hash)`).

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
let p = get(back, 0)                  // proj(back) Mut Player: a place in q
p.hp = 7                              // writes q's element
add_last(q, 9)                        // poisons `back`: q changed shape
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
  program proves otherwise, and the proof is yours to define: `Disjoint` on
  a view type is the type's own test. For an element it is identity, for an
  array slice it is range non-overlap, and for a window it is whatever its
  author writes:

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
body asserts the test before building the value.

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
owned value; `copy` is the one operation that does that.

## Projections and generics

A generic function sees a projection as whatever its type parameter was
instantiated at. `fn show<T>(x: T)` called with a `proj(xs) Str` has
`T = proj(xs) Str`, reads it, and is none the wiser. A parameter written
`proj T` accepts both an owned value and a projection, and binds `T` to the
underlying type either way, so `copy<T>(value: proj T) -> T` answers an
owned `Str` for a `proj(xs) Str`.

Inside a generic body a `T` is opaque: it can be read, passed on and
returned, but never written through, since nothing says it is a place.
Writing through generically is what a locator over a generic container is
for: `get<T>(list: ArrayList<T>, …) -> proj(list) T` hands out a writable
projection exactly when `T` is a `Mut` type at the call.

On Rust, `T = proj(xs) Str` is mostly invisible: a kept parameter is `&T`
whatever is passed, so `show` is `fn show<T>(x: &T)`, called as
`show(&xs[0])` for the projection and `show(&s)` for an owned string, with
`T = String` both times. `T` becomes `&str` only where a projection is
*stored* into `T`-typed storage, a `List<T>` or an `Emitted T`, and a struct
field doing so is where a declared root becomes a Rust lifetime.

## What the backends do

Nothing on this page depends on the backend, but it helps to know what each
writes.

**Kotlin** has object references, so a projection of a struct or a
collection is the object itself, and reading or writing through it is
ordinary field access. A projection is only ever written through when it
projects a struct or a container, since a scalar has no `Mut` (a scalar is
written by writing the struct or buffer that holds it), so every projection
Kotlin needs is an object identity.

**Rust** has borrows, and read-only projections are borrows: a `proj(xs) Str`
is a `&str`, a `List<proj(xs) Str>` is a `Vec<&str>`, and a
read-only parameter is `&T`. A *writable* projection cannot be held as
`&mut` while its container is also in use, so a locator answers a **path**
instead, the dynamic positions from the root to the place (an index for a
list, a slot for a map, a tuple of them for a nested place), and each use
resolves the path against the root: `squad[h].hp += 5`. A locator in Rust
is a function answering position data (`fn leader(team: &Team) ->
Option<usize>`), a projection into a generic container is resolved through
the runtime's `Proj<C, E>` trait (`resolve`, `resolve_ref`, and
`resolve_split` for two proven-distinct projections at once), and a
projection crossing a lambda boundary is a closure answering a position.
A writable view is its positions too: a `Window<T>` is a struct of a start
and a length with no borrow in it, and a function taking a view receives
the root alongside, the way a function taking two projections into one
container does.

Both backends print the same results for every program on this page.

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
