# Deductions and ownership

## Overview

Salvo has no `&`, no `&mut` and no lifetimes in its source, and yet it
compiles to Rust, where every value has one owner and every borrow is
checked. The ownership story lives in two places instead:

* **The function signature says what a call does to each argument.** It
  either *keeps* the argument (the caller still has it afterwards), *mutates*
  it in place, or *consumes* it (the caller loses it). This is the
  **deduction clause**, written after the return type with `=>`, and most of
  the time you write none and take the default.
* **The compiler tracks which variables share data.** `let ys = xs` and
  `let n = p.name` do not copy anything; they make a new name for data some
  other variable owns, and the compiler remembers the link. This is **shared
  fate**.

A small example of each kind of parameter:

```salvo
struct Order { items: List<Str> }

// Reads `items` and leaves it with the caller (the default).
fn count(items: List<Str>) -> Int {
    return size(items)
}

// Changes `items` in place; takes ownership of `item`.
fn stock(items: Mut List<Str>, item: Str) -> None => !item {
    add(items, item)
}

// Takes ownership of `items`: it ends up inside the order.
fn order(items: List<Str>) -> Order => !items {
    return Order {items: items}
}

fn main() [use] {
    use StdConsole()
    let items: Mut List<Str> = Mut List()
    stock(items, "lamp")
    println("${count(items)}")      // 1: `items` is still ours
    let o = order(items)            // `items` moves into the order
    println("${count(o.items)}")    // 1
    println("${count(items)}")      // error: `items` was moved into `order`
}
```

If you know Rust, the three cases are `&T`, `&mut T` and `T`: on the Rust
backend `count` takes `&Vec<String>`, `stock` takes `&mut Vec<String>`, and
`order` takes the vector by value. The difference is that Salvo writes the
choice once, in the signature, and never at the call: `count(items)` and
`order(items)` look the same, and the compiler knows from each callee which
one is a move. If you know Kotlin or Java, nothing here changes how the JVM
code runs, since everything there is a reference already. The rules exist so
that one Salvo program behaves the same on both backends, and they are
checked on both.

A function can also hand back a **borrow** of its argument rather than a
copy. That is a *projection*, written `proj(x)` on the return type, and it is
how std reads an element out of a list without copying it:

```salvo
let names = Mut List("ada", "grace")
let head = first(names)            // borrows the first element: nothing is copied
println(head)                      // ada
let mine = copy(first(names))      // a value of your own
add(names, "linus")                // changes the list...
println(mine)                      // fine: `mine` is independent
println(head)                      // error: `head` borrows from `names`, which changed
```

A copy never happens unless the program asks for one: `copy(x)` is the one
word that duplicates a value.

Deductions also carry the type-level claims of [Qualifiers](Qualifiers.md):
a function that mutates a list may make a claim like `NonEmpty` false, so the
clause says which claims survive the call.

The rest of the page is the detail, in this order: the deduction clause and
its entries; the defaults and how they are checked; moves; projections;
shared fate and `copy`; field-precise mutation; and what `copy` costs on each
backend. Handles you can write *through* (a mutable element of a list) have
their own page, [Mutable handles](Mutable-Handles.md).

## Deductions

A function's signature ends in a **deduction clause**: after the return type
(or after the effect list when there is no return type), `=>` introduces a
comma-separated list of facts about what the call does to its arguments and,
for the ownership analysis behind the Rust backend, what the result holds of
them. The clause may sit on the same line as the signature or start on the
next, indented with the declaration rather than the body; the body's `{`
follows its last entry.

Suppose that we have the standard library's mutable list
(`intrinsic type List<T> canbe Mut`) and a qualifier that tracks
non-emptiness:

```salvo
// Tells us that there is at least one element in the list
qualifier NonEmpty<T> for List<T>
```

If we remove an element from the list, then we don't know if it's non-empty
any more. We can capture this as follows:

```salvo
fn take_head<T>(list: Mut NonEmpty List<T>) -> T => list: Mut
```

### The entries

| entry | meaning |
|---|---|
| `=> list` | kept, and every qualifier the argument had survives |
| `=> !list` | consumed: the caller loses the value (`list: Never` says the same) |
| `=> list: Mut` | **exhaustive**: afterwards `Mut` is the *only* thing still known about the argument |
| `=> list: None` | exhaustive and empty: every qualifier stripped |
| `=> list: -NonEmpty` | **delta**: drops `NonEmpty`, leaves everything else intact |
| `=> list: +Sorted Mut` | exhaustive, and `Sorted` is **re-established by this function**, only in the file that declares it |
| `=> .items: proj(list)` | the result's field `items` projects `list` (see [Projections](#projections-borrowing-without-copying)) |
| `=> v.items: proj(other)` | the call re-points the parameter `v`'s field to project `other` |
| `=>[keep] !t` | a group: these entries are about the fn-typed parameter `keep` (its own parameter `t` named in its type, `keep: (t: T) -> Bool`) |

One projection statement is *not* a clause entry: a result that is owned but
**holds** borrows names their root on the position that holds them,
`-> Mut List<proj(list) T>` (see [Projections](#projections-borrowing-without-copying)).

### Mutation and qualifiers

Why does an exhaustive entry drop "qualifiers this function never mentions"?
Because a function that *mutates* a value can invalidate any claim about its
contents, whether or not that claim appears in its signature. A `clear` that
empties a list cannot honestly promise a caller's `NonEmpty` back, even
though `clear` has never heard of `NonEmpty`. So a parameter the body mutates
must state exactly what survives: the bare and `-` forms are rejected there,
and the compiler names the exhaustive form you want. Mutation is the only
operation that invalidates a kept value: reading it cannot change its
contents, and moving it ends the caller's access. (Claims about a value's
origin rather than its contents, *provenance* claims, survive mutation; see
[Qualifiers](Qualifiers.md#state-and-provenance).)

The flip side is deliberate over-strictness: `add` cannot promise to preserve
`NonEmpty` either, even though appending to a list can never empty it. The
function is the wrong party to ask, since it has never heard of `NonEmpty`, so
the claim's *owner* states it instead, in a **refinement**
([Qualifiers](Qualifiers.md#refinements)). Without one, re-test with
`is NonEmpty` after a mutating call.

### Re-establishing a claim: `+Q`

Sometimes the mutating function *is* the right party: it knows the claim
survives because it is the code that re-establishes it. A heap's `push` breaks
the heap order by appending and then restores it by sifting, and nothing
outside it can say so. That is written with a `+`:

```salvo
// In the file that declares `Heap`:
fn heap_push<T>(heap: Heap<T>(?cmp) Mut List<T>, elem: T) -> None
=> heap: +Heap<T>(?cmp) Mut, !elem {
    add(heap, elem)         // strips the claim, as any mutating call must
    …                       // sift it back into order
}
```

`+Q` is a claim about what *this* function does, so it is **trusted** rather
than checked, and for that reason it is allowed only in the file that
declares `Q`, exactly like a constructor (`-> +Q T`) and a refinement. There
are two spellings because they are two different statements: a plain `Heap`
says the body preserved the claim and is checked against the body, while
`+Heap` says the body put it there.

### Reporting a claim the body establishes

A plain entry may also name a qualifier the parameter does **not** carry, and
then it *reports* what the body left behind. This is std's
[`push`](../../lib/std/heap.sv#fn-push):

```salvo
export fn push<T>(heap: Heap<T>(?cmp) Mut List<T>, elem: T) -> None
=> heap: +Heap NonEmpty Mut, !elem { ... }
```

`push`'s parameter says nothing about `NonEmpty`, but its body calls `add`,
which the qualifier's owner has refined to establish the claim, and then only
swaps, which keeps it. So the heap really does come back non-empty, and the
caller is told: after `push(h, 3)`, `pop(h)` answers an element rather than an
optional. The promise is *checked* against the body, which is why it needs no
permission from `NonEmpty`'s file, unlike `+NonEmpty`.

Two rules go with it:

* Only a written clause reports a gain. A defaulted one keeps quiet: handing
  a caller a claim is something a signature should say out loud.
* A bodiless declaration cannot report one at all, since there is nothing to
  check it against.

It does not matter whether the parameter already had the claim. Putting back
what a mutation stripped and *minting* one on a value that arrived without it
are the same sentence ("after this call, this is a `Heap`"), so the same form
says both. std's [`heapify`](../../lib/std/heap.sv#fn-heapify):

```salvo
// An ordinary list on the way in, a heap on the way out.
fn heapify<T>(list: Mut List<T>, ?Ordered<T>) -> None
=> list: +Heap<T>(?cmp) Mut {
    …
}
```

A minted claim answers to the rules a constructor's `+Q` answers to, because
that is what it is: the qualifier has to apply to the parameter's type, and
one that holds a function has to be given one (`+Heap` alone would be a heap
whose ordering nothing named). The identity is the *call's*: `heapify(xs)` and
`heapify(xs, cmp = by_name)` hand back two different types (see
[Implicit parameters](Implicit-Parameters.md)).

### At the call site

The entries are enforced at each call site. Passing a variable to `take_head`
above removes `NonEmpty` from what the compiler knows about it, so a second
`take_head(list)` without an intervening `is NonEmpty` check fails overload
resolution:

```salvo
let list: Mut List<Int> = Mut List(1, 2, 3)

// A "predicate qualifier": see the Qualifiers page
if list is NonEmpty {
    // Type of `list` is `Mut NonEmpty List<T>`
    let first = take_head(list) // can call this because we have `list: NonEmpty Mut`

    // At _this_ point, `list` is no longer NonEmpty, but only Mut
    let second = take_head(list) // Invalid: there is no function for this
    let size = list.size() // Still valid, because `list` is a List<T>
}
```

In Rust, the `NonEmpty` state is not captured: it is a Salvo compile-time
inference. But the fact that the function "gave back" the `list` value is
captured too: a kept parameter is passed as a reference rather than moved.

## Defaults, and what is checked

**Defaults you can override; everything is checked against the body.** A
parameter the clause does not mention takes its **default**:

* a plain `fn` *keeps* every parameter;
* a `Mut` parameter keeps only `Mut` (the exhaustive form, since a mutable
  parameter the body may change cannot promise other qualifiers back);
* a `send fn` *consumes* every parameter (the message owns its payload; see
  [Concurrency](Concurrency.md)).

A written entry overrides its own parameter, so a clause may be *partial*:
`=> list: Mut` on a three-parameter function says nothing about the other
two, which keep their defaults.

The whole contract, defaults and written entries alike, is then **checked
against the body**:

* a kept parameter the body moves (returns, stores, or passes to a consuming
  call) is an error naming the `=> !p` remedy;
* a kept qualifier the body may remove is an error too.

```salvo
// `give_back` returns its parameter, which **moves** it, so the move must
// be declared. Without `=> !list` this is an error; with it, callers hand
// over ownership.
fn give_back(list: List<Str>) -> List<Str> => !list {
    return list
}

// A `Mut` parameter keeps only `Mut` by default: a mutating body cannot
// promise other qualifiers back, so the hover shows `=> list: Mut` with no
// clause written.
fn maybe_take_head<T>(list: Mut NonEmpty List<T>) [Random<Int>] -> T? {
    if next_random() > 0 {
        return take_head(list)
    }
    return None
}
```

**Copy scalars are exempt.** For `Int`, `Bool` and the other Copy scalars
there is no fate to deduce: **moving one is a copy**, so no call, store or
`return` ever consumes it, whatever the parameter says. `add(rows, i)` leaves
`i` usable even though `add` moves its element, and writing `=> !n` on an
`Int` parameter only earns a warning that it changes nothing.

**Two places have no body to check against** and must say everything: an
`effect` member and an `intrinsic fn` must mention every parameter (except
Copy scalars). A function *type* keeps the default of keeping everything;
`=>[f] …` on the enclosing declaration is how to say otherwise (see
[Function types carry contracts](#function-types-carry-contracts)).

The contract is a function of the signature alone. There is no
whole-program inference, and no body edit silently changes what callers
depend on: a body that starts moving a kept parameter is a *compile error* at
that function, not a quiet contract change.

## Moves

A consumed parameter transfers ownership:

```salvo
fn consume<T>(list: List<T>) -> None => !list
```

Calling `consume(list)` *moves* the variable to the function: `list` no
longer holds a value, and any later reference to it in the calling function
is a compile-time error, naming the line of the move, until the variable is
reassigned. A function that returns its parameter, or passes it to a
consuming call, moves it, and must declare the move with `=> !p` (a kept
default checked against such a body is an error).

Copy scalars are the exception: moving an `Int` or a `Bool` is a copy, judged
by the value's own type (a union narrowed to `Int` included), so it leaves
the variable usable.

**The analysis follows every path.**

* Consuming a value in a branch that leaves (via `return` or `break`) does
  not affect the code after the branch.
* A value consumed on only some fall-through paths is conservatively unusable
  afterwards.
* A reassignment revives the variable only on the path it runs on: an arm
  that reassigns and then consumes leaves it consumed.
* Loops account for the back edge, and so does `continue`. A value read early
  in a loop body and consumed later in the same body, or before a `continue`,
  is an error, since the read happens after the consumption from the second
  iteration onwards. Reassigning before the body ends, or before the
  `continue`, keeps it valid.
* A body that always leaves has no second iteration:
  `while c { consume(s); break }` is fine.

**Consuming calls are not the only way a value moves.** Every other escape
route consumes a bare variable the same way, and the error at a later use
names where it moved:

* storing it in a struct, array, or tuple literal (the literal owns it now;
  this happens after reading the literal's other components, so
  `(w, size(w))` is fine);
* spreading it (`...n` reads all of its fields into a new value and consumes
  the source);
* returning it;
* `break`-ing with it. A `break` with a value reaches the code after the loop
  on every exit path, so a variable consumed by `break` is unusable after the
  loop even when the `break` sits inside a branch;
* passing it to a `use` handler constructor (the handler stores it for the
  rest of the scope).

Reads, by contrast, never consume anything. In particular, string
interpolation is a read: `"${n}"` formats the value and retains nothing, so
`n` stays usable. As always, `copy(...)` at the move site keeps the original
usable, and reassignment revives it.

## Why returning a parameter is a move

A parameter that is kept compiles to a *borrow* in Rust: the caller retains
its value. A function's return value, by contrast, is *owned* by the caller
unless the signature says otherwise. If a function returns one of its
parameters as an owned value, these two facts collide, and Salvo resolves it
without a hidden clone: returning a parameter transfers ownership out through
the return channel, and the parameter is deduced as *moved*, so the caller
that passed it in loses it. The same applies to the other escape routes:
storing a parameter in a struct, array, or tuple literal, or passing it to a
consuming call. Consequently, a written clause cannot promise a parameter
back when the body returns it owned: `=> x` with `return x` is a compile-time
error.

The way to give a caller access to a parameter's data *without* moving it is
to return a **projection** of it, `-> proj(x) T`, which is a borrow,
described next. This is purely a constraint of the Rust backend (the Kotlin
backend ignores deductions, since everything is a garbage-collected reference
on the JVM), but one Salvo codebase must compile to both, so the checker
enforces the stricter contract everywhere.

Binding a parameter with `let` is *not* on the move list: it creates a
*shared fate* link instead (see [Shared fate and `copy`](#shared-fate-and-copy)).

## A parameter cannot be assigned

```salvo
fn refused(n: Int) -> Int {
    n = n + 1              // error: a parameter is a constant binding
    return n
}

fn stepped(n: Int) -> Int {
    let next = n + 1       // bind a local instead
    return next
}
```

A parameter is a **constant binding**: `n = n + 1` inside a function is an
error, whatever `n`'s type. Bind a local (`let next = n + 1`) instead. To
change what the caller holds, assign a *field* of the parameter
(`h.tags = …`), which is what
[Which field a call mutates](#which-field-a-call-mutates) describes.

## Projections: borrowing without copying

Salvo has no references in the source, but it has one qualifier that means
"this value is borrowed from somewhere": **`proj`**. It is how the standard
library reads an element out of a list, walks a list, or filters one without
copying anything, and how you write such a thing yourself. The principle
behind it is that **a copy never happens without the program opting in**:
`copy(x)` where you want one, a `_to` function that fills a destination you
provide, and nothing else.

### A projected value

`proj(p) T` on a result says the value *is* a borrow of the parameter `p`: an
element of it, a field, the whole of it. In Rust terms it is a returned
`&'p T`. It may appear wherever a type does: the whole result
(`-> proj(xs) Person`), a nullable (`-> (proj(list) T)?`), a union arm
(`-> Emitted (proj(p) T) | Finished`), a tuple element. Several sources are
written together, and a projection joined across branches is of all of them:

```salvo
fn either(a: List<Int>, b: List<Int>, flag: Bool) -> proj(a, b) List<Int> {
    if flag { return a }
    return b
}
```

These rules follow from "it is a borrow":

- **It is read-only unless its element is `Mut` and it has a place.**
  `proj(c) X` may only be read. `proj(c) Mut X` may be written through and
  passed where a `Mut X` is expected when it is a *position*: it came from a
  place, or from a locator such as `get` over a `List<Mut X>`
  ([Projections](Projections.md), [Mutable handles](Mutable-Handles.md)). One
  that has no known place (an iterator's element, a host reader's result) is
  read-only whatever its `Mut` says. `copy(x)` is the way to a value of your
  own, and yields a `Mut X`. A parameter written `p: proj Mut X` means what a
  kept `p: Mut X` means: a writable projection or an owned value, written
  through by the body.
- **It shares fate with its source.** The caller's result is linked to the
  argument: mutating or moving the source poisons the projection, and moving
  the projection itself needs `copy`. A Copy scalar is excepted: an `Int` read
  out of a list is the number itself on both backends, so it moves for free.
- **A variable holding one stays a borrow.** `let k = get(xs, 0)` is a
  `proj Str?`, so assigning it an owned value later (`k = up(k)`) is an error.
  Decide where the variable is declared, and write `let k = copy(get(xs, 0))`
  for one you will reassign. Handing an owned value *to* a `proj` parameter
  needs nothing; only a variable has to be one or the other.
- **The body must deliver it.** Every value the function returns must derive
  from a named source (a projection, element or alias of it) or be `None`; a
  source must be a kept parameter.

### `proj` is part of the type

A projected value's type says so (`proj Str`, `Mut List<proj Str>`,
`Emitted (proj Str) | Finished`) in diagnostics, on hover, and through
generics: matching `Emitted T` against an `Emitted (proj Str)` binds
`T = proj Str`. An owned value satisfies a projected position (it can do
strictly more), never the reverse, and the projection is never dropped
silently.

What a projection may be *passed to* follows from what the callee does with
the parameter:

* A callee that only reads a kept, non-`Mut` parameter accepts a top-level
  projection even where the parameter is written owned: a borrow read in
  place is indistinguishable from the value.
* A callee that **consumes** the parameter, **mutates** it, or expects the
  projection **nested** inside the type (a union arm, a type argument, where
  the two are genuinely different types in Rust) refuses it, with an error
  naming which of the three stood in the way and the remedies (write the
  `proj`, or pass `copy(...)`).
* The one exception is Copy scalars: `proj Int` *is* `Int`, since the number is
  the value itself on both backends.

In overloading, an owned position beats a projected one, the way one arm
beats its union: `proj` accepts more, so it says less.

A projection of a union, `proj (A | B)`, is matched by a `when` arm by arm,
and each arm is still a projection (`proj A` inside `is A`), so a borrowed
union is taken apart without copying (see
[A borrowed subject](Control-Flow.md#a-borrowed-subject)).

### A view: an owned value that holds borrows

A struct may declare fields as `proj`, written without a source. The struct
says *that* it projects, and each literal says *what*:

```salvo
struct ListIter<T> : Next<self, proj T> canbe Mut {
    items: proj List<T>,   // borrows the list it walks
    at: Int                // its own position
}

fn iter<T>(list: List<T>) -> Mut ListIter<T> {
    return Mut ListIter<T> { items: list, at: 0 }
}
```

Such a struct is an ordinary owned object: its `Mut` is real (a pass is
advanced in place), its non-`proj` fields are its own, and it may be moved,
stored, or passed on. What it may not do is outlive what it borrows. The
compiler tracks this as shared fate too: `let p = iter(xs)` links `p` to `xs`,
so `xs` cannot be moved or mutated while `p` is alive.

Nothing had to be written on `iter` for that, because **a result that can
hold a borrow lends every kept parameter** (Copy scalars aside, since they are
copied in): `iter` has one, `list`. Where that is too much (a function taking
two lists whose result borrows only one), the signature names the root on the
position that holds the borrow: `-> Mut List<proj(list) T>` reads "a list of
borrows of `list`", and `-> Mut List<(proj(xs) T, proj(ys) U)>` names one root
per position. The same form sits on a fn type's own return
(`?pick: (c: List<T>) -> Mut List<proj(c) T>`), and the per-field alternative
stays in the clause, `=> .items: proj(list)`. A borrow that sits in a struct's
`proj` field (an iterator, `Enumerated<T>`) has no position to name a root
on, so such a result always takes the default.

* A written entry must name every lend the body performs; it may name more (a
  generic body lends through opacity the analysis cannot see).
* Returning a view rooted in a *local* is an error: the local dies with the
  call.
* The body is never consulted for the lends a caller sees: they are the
  signature's, and the body is only checked against them.

### Containers of borrows

A container can hold borrows too: `List<proj T>` is a list of projected
elements, and it is what
[`filter`](../../lib/std/core/seq.sv#fn-filter) returns:

```salvo
fn filter<It, T>(it: Mut It, keep: (T) -> Bool, ?Next<It, T>) -> Mut List<proj(it) T> => it: Mut, keep
```

The result holds borrows of whatever the iterator walks (nothing is copied),
and it lives no longer than the source. For a list of your own,
`filter_to(dest, it, keep)` copies each kept element into `dest`, and it says
so twice: in its `_to` name, and in the `?copy` implicit it takes so that the
copy is the element type's own.

### A view of a temporary

A view's source must outlive it, so binding, returning or storing a view of a
temporary is an error: `let p = iter(List(1, 2))` dies at the end of its
statement (the diagnostic says to `let` the list first). *Using* one within
the statement is fine (`map(iter(List(1, 2)), f)`, `for x in iter(List(1, 2))`):
the temporary lives that long on both backends.

### A capturing lambda is a view

A lambda's body can hand out projections rooted in a *capture*:
`indices.map((i) -> (all.get(i) ?: unreachable!()))` returns elements of
`all`, and no function type can say so (`proj(…)` names parameters, and
captures have no name). So the closure itself carries the fact: it holds a
borrow of every non-Copy variable it reads from the enclosing scope, exactly
as a struct holds its `proj` fields. Binding the lambda links it to those
variables, a call result built from the lambda is linked through it, and
moving or mutating a captured variable poisons the closure, the same
discipline every view lives under.

* A lambda that captures nothing holds nothing (`map(p, (w) -> w)` binds
  freely).
* A Copy scalar capture is the value itself.
* A capture the body *consumes* is owned by the closure rather than borrowed:
  that is the lambda that becomes `once` (see
  [`once` values](#once-values)).

### Iterators borrow

An iterator struct that walks data declares `: Next<self, proj T>`, and its
`next` returns `Emitted (proj(p) T) | Finished`: the element is a borrow of
the iterator, which borrows the source. A generator (a countdown, a random
stream) declares `: Next<self, T>` and emits owned values. The two must agree:
an obligation at `proj T` with an owning `next`, or the reverse, is an error.
Reading combinators accept both. An `iter fn`'s generated struct borrows its
parameters the same way (`list: proj List<T>`), so nothing is copied at the
mint; an `iter fn` that wants a snapshot writes `copy(...)` in a `state`
initializer. [Iterators](Iterators.md) has the whole protocol.

### Re-pointing

A mutable view may be made to project something else. A function that does
so says which field and from what, `=> v: Mut, v.items: proj(other)`, and the
caller's variable at `v` becomes linked to `other` from the call on.

### What Rust makes of it

A projected value is `&T` (or `Option<&T>`, `Union2<&T, Finished>`); a view
struct carries a lifetime (`ListIter<'s, T>`), and a lent parameter ties it
(`iter<'a, T>(list: &'a Vec<T>) -> ListIter<'a, T>` when elision cannot);
`List<proj T>` is `Vec<&T>`. Kotlin, where everything is a reference already,
changes nothing: the rules are what keep the two backends printing the same
thing.

## Shared fate and `copy`

Salvo has no references, but variables can still overlap: `let m = n` and
`let name = person.name` both make a new name for data that another variable
already owns. Salvo tracks this as **shared fate**. When one variable is bound
to the value or a projection of another (by `let`, assignment, destructuring,
a `for`-loop binding, or an `is`/`when` binding), the new variable becomes
*derived from* its source, transitively down to the ultimate root.

Reading either variable is always fine; reads never consume anything.
Operations that need *ownership* of the data are governed by the binding's
**mode**, which the compiler infers from how the derived variable is used
later:

- **Borrow-mode** (a derived variable that is only ever read): reads flow
  freely and every ancestor stays usable. Mutating, moving, or reassigning a
  **root** poisons every variable derived from it: the derived values may no
  longer exist, so using one afterwards is an error naming both the link and
  the event. Reassigning a poisoned variable revives it.
- **Move-mode** (a derived variable that is later moved or mutated): the
  binding *takes ownership*. Every ancestor is consumed at the binding itself,
  and using an ancestor afterwards is an error naming the binding. From the
  binding on, the variable is the value's independent owner. This is what
  makes zero-copy consuming pipelines legal: the whole chain of bindings hands
  the value along, and the Rust backend emits real moves with no clones.
- Move-mode needs every ancestor to be *owned* by the function. Locals always
  are. A parameter is owned when the function's deductions move it, declared
  with `=> !p` (a move is declared, never inferred from a binding). A
  parameter kept by default or by a written entry pins it as borrowed: moving
  or mutating anything derived from it is a compile-time error (you cannot
  move out of a borrow), and the remedy is `copy` or declaring `=> !p`.
- The same ownership rule applies to a **projection in a moved position**:
  passing `h.tags` to a call that consumes it, or storing it in a literal. If
  the projected data is mutable, the move consumes the owner (`h` is unusable
  afterwards) or, for a kept parameter, is an error with the `copy` remedy.
  Projections of immutable data are free: whether a backend copies or shares
  immutable data is unobservable.

Both modes in action on locals:

```salvo
// Borrow-mode: `ys` is only read, so `xs` stays usable, but mutating
// the root poisons the derived variable.
let xs = Mut List(1, 2, 3)
let ys = xs          // ys derived from xs (borrow-mode: ys is never moved/mutated)
add(xs, 4)           // mutates the root...
size(ys)             // ERROR: ys shared xs's fate and xs was mutated

// Move-mode: `ys` is mutated later, so the binding takes ownership.
let xs = Mut List(1, 2, 3)
let ys = xs          // ys takes ownership: xs is consumed here
add(ys, 5)           // fine: ys owns the value
add(xs, 4)           // ERROR: ys was bound from xs and later moves the value

let zs = copy(ys)    // an independent duplicate
add(zs, 6)           // fine, and ys is untouched
```

### `copy`

The escape hatch is one word: the standard library's
[`copy`](../../lib/std/core/basic.sv#fn-copy) duplicates a value, leaving the
source untouched and producing a fresh value with no links. Its parameter
says `proj T` because a projection is exactly what `copy` is *for*, and an
owned value satisfies a projected position too, so `copy` of anything works.
The result is un-projected one level with the rest kept: `copy` of a
`proj Mut Str` is a `Mut Str` of your own.

```salvo
fn copy<T>(value: proj T) -> T => value   // intrinsic: each backend implements it
```

Here is the discipline at work, together with the deduction contract. With a
*written* entry that keeps `persons`, moving a derived value out is an error:

```salvo
fn longest_name(persons: Array<Person>) -> Str => persons {
    let longest = ""
    for person in persons {                       // `person` derived from `persons`
        if longest.size() < person.name.size() {
            longest = person.name                 // `longest` derived from `person` (and `persons`)
        }
    }
    return longest        // ERROR: `longest` shares its fate with `persons`,
                          // which this function promised to keep (`=> persons`)
}
```

One fix is a single copy at the escape point, one copy for the whole function
instead of one per iteration:

```salvo
    return copy(longest)
```

The other fix is to *declare* the move: write `=> !persons` instead of
`=> persons`. The bindings become move-mode, the function demands ownership
from its callers, and the whole thing compiles with **zero copies** (in Rust:
the argument moves in, the loop iterates by value, the field moves out, the
result moves up):

```salvo
fn longest_name(persons: Array<Person>) -> Str => !persons {   // persons is moved
    let longest = ""
    for person in persons {
        if longest.size() < person.name.size() {
            longest = person.name
        }
    }
    return longest        // fine: the chain owns the value all the way
}
```

### Lambdas follow the same discipline

A lambda's relationship to the variables it captures is read off its body,
and binds when the closure is created (a closure may run any number of times,
so its contract cannot wait for the call):

* captured immutable values are free;
* a captured mutable value that the body only *reads* links the closure to
  it: the variable stays usable, but mutating it poisons the closure;
* a captured mutable value that the body *mutates* is consumed at creation:
  the closure owns it now (`copy` first to keep the original);
* a lambda can never *consume* a capture as an ordinary function, since every
  run after the first would use a moved value (`copy` inside the lambda
  instead), unless it becomes a `once` function, below.

```salvo
let xs = Mut List(1, 2)
let f = (n: Int) -> Int { return n + size(xs) }   // reads xs: closure linked to it
apply(f, 1)          // fine
add(xs, 9)           // mutates the root: f is poisoned
apply(f, 1)          // ERROR: f shared xs's fate and xs was mutated

let g = () -> { add(xs, 1) }   // mutates xs: g takes ownership at creation
size(xs)             // ERROR: xs was consumed by the lambda; copy first
```

### Function types carry contracts

A higher-order function can state what the function it receives does to its
arguments, using the same deduction entries as ordinary signatures, scoped to
the parameter as a group on the enclosing declaration: name the fn type's
parameters in the type, then write `=>[f] …`.

```salvo
fn apply(f: (v: List<Int>) -> Int, data: List<Int>) -> Int =>[f] !v
```

This demands a function that *consumes* its argument (so `f(data)` consumes
`data`, and calling it twice with the same value is an error), while no group,
or `=>[f] v`, demands one that *keeps* it (call it as often as you like; the
caller keeps the argument).

* An unannotated function type keeps everything, and a group may not be
  written inline inside the parameter list.
* A lambda checked against a keeping contract cannot consume its parameters
  (`copy` if needed).
* A named function passed by value is checked with its real deductions: a
  consuming function never sneaks into a keeping position. The reverse is
  fine, since keeping more than required never hurts.

On the Rust backend this decides the physical calling convention: borrowed
argument types for keeping contracts, owned for consuming, `&mut impl FnMut`
for the function value itself. Kotlin's aliases need no change.
[Lambdas and variadics](Lambdas-and-Variadics.md) covers function types in
general.

### `once` values

A lambda that goes further and *consumes* a capture is allowed, but its type
changes: it becomes a **`once` function**, callable at most once. `once` says
a value may be *used* at most once, and it may be written on **any** type: the
bound is a restriction the holder imposes on itself, demanding nothing of the
type's author. What using means depends on the type:

* A function (`fn run(f: once () -> None)`) is used by calling it. The
  compiler rejects a second call, a call inside a loop, or a call after the
  value has been passed along, and a `once` function never fits a plain fn
  position (which could call it repeatedly).
* A data value (`once Ticket`) is used by consuming it. Since a plain-typed
  holder can consume at most once anyway, `once Ticket` may be handed to an
  ordinary consuming `redeem(t: Ticket)`: that is its one use.

Any ordinary value can be used where a `once` one is expected (you may always
promise to use something less often). On the Rust backend a `once` parameter
compiles to `FnOnce`; on the JVM the restriction is enforced by the compiler
alone.

### Argument order

**Arguments are evaluated left to right**, and within a single call a later
argument cannot mention a value an earlier argument consumed: `f(a, a)` where
both parameters move, or `f(a, size(a))`, are errors at the second argument
(`copy` at the consuming argument is the remedy).

### Consequences worth knowing

- **Values from calls are independent, unless they project.** `copy(x)` and
  most function results carry no links. A function that returns a
  *projection* of a kept parameter (`fn first<T>(list: List<T>) -> proj(list) T?`),
  or a value that *holds* one (an iterator over a list), hands the caller
  something that shares fate with the argument: mutating the collection
  poisons it, and moving it out needs `copy`. See
  [Projections](#projections-borrowing-without-copying); on the Rust backend
  these are real borrows, which is what makes the standard library's `first`,
  `get`, `iter` and `filter` zero-copy.
- **The analysis is flow-aware**, like consumption: links merge across
  branches (linked on any path means linked), survive loop back edges, and
  reassignment severs a variable's own links while poisoning its previous
  derivatives. A `for`-loop binding is fresh each iteration: consuming it
  inside the body is fine.
- **It is uniform across all types** (an `Int` derived from an `Int` follows
  the same rules) and **purely static**: on the JVM nothing physically
  prevents the rejected programs. The discipline is what lets each backend
  choose the cheapest correct representation with no observable difference.
  Kotlin shares references throughout; Rust emits real moves for move-mode
  bindings, binds a reference for a borrow-mode binding of a variable or a
  field chain, and clones where neither applies.

### Fields are tracked apart

A link records *which projection* of the value it came from, and an event
only reaches what it could actually have changed: reading `p.name` while
`p.tags` is mutated is fine, and so is the reverse. What overlaps still
poisons:

* the same field;
* a *prefix* of it (mutating `o.inner.tags` invalidates a value derived from
  `o.inner`);
* the whole variable (a `Mut` argument or a reassignment reaches every
  field);
* an array element reached by a computed index, since `xs[i]` and `xs[j]`
  cannot be told apart.

A derivation the compiler cannot spell as a projection chain is treated as
the whole value.

```salvo
let p = Person {name: "ann", tags: Mut List("x")}
let n = p.name           // derived from p.name
add(p.tags, "y")         // mutates p.tags, a different field
println(n)               // fine: the mutation could not have touched p.name

let t = p.tags
add(p.tags, "z")         // mutates the very field `t` came from
size(t)                  // ERROR: t shared p.tags's fate and p.tags was mutated
```

Moving a field out is tracked the same way: the field leaves, and the rest of
the value stays. What left is remembered, so reading *that* field back is an
error, and the value can no longer be handed on whole; but its other fields
are still readable, and putting the field back with an assignment makes the
value complete again. The new value is read before the field goes back, so it
cannot be built from the field that left (`p.tags = relist(p.tags)` after
`eat(p.tags)` is an error at the read). A field's siblings stay readable at
any depth: after `eat(n.a.tags)`, `n.a.name` is fine and `n.a` is not.

```salvo
let p = Mut Person {name: "ann", tags: Mut List("x")}
eat(p.tags)              // consumes the field
println(p.name)          // fine: a different field
size(p.tags)             // ERROR: `p.tags` was moved out of `p`
take(p)                  // ERROR: `p` cannot be used as a whole: part of it is gone

p.tags = Mut List()      // puts it back
take(p)                  // fine again
```

A parameter the function promised to keep is the exception, and it is the
same rule as everywhere: you cannot take something out of a value you do not
own. `copy` is the remedy.

## Which field a call mutates

The rules above say what happens when *you* mutate a field. A deduction
clause can say the same about a call: *which field* the callee mutates, and
whether it **changes** that field or **replaces** it.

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
println("${size(rings)}")          // fine: the call touched `.hp`, not `.rings`
```

| Entry | Means | A value derived from that field |
|---|---|---|
| `=> e: Mut` | mutated somewhere in `e` | falls, as does everything derived from `e` |
| `=> e.hp: Mut` | the mutation lands on that field alone | a value derived from a *different* field survives |
| `=> e.rings: Mut` | the field's *contents* change | a handle to that list **survives**; an element read out of it falls |
| `=> !e.rings` | the field itself is **replaced** | falls |

The difference between the last two is storage identity, and it decides what
survives. After a call that only changes the *contents* of `e.rings`, a handle
to that list is still a handle to that list (`let rings = e.rings` keeps
working, and sees the change), while a value read *out* of it, an element,
does not, because an element may be gone.

A written field entry is checked against the body, since every caller's
precision rests on it: a function claiming `=> e.hp: Mut` that also assigns
`e.rings` is an error naming the wider entry to write. Where a function writes
no field entry, a `Mut` parameter is mutated *anywhere*, as with `=> h: Mut`:
the precision is the callee's to state, and a caller never reads it off the
callee's body.

This is also what lets a **qualifier hold about a field**:
`if h.tags is NonEmpty { … }` narrows that field, the claim is used inside the
branch, it survives a call that only touches `h.n`, and it falls the moment
`h.tags` itself is mutated.

For the handles this precision exists to protect (mutable elements, the
`update` family, proven-disjoint pairs and handles that share a container),
see [Mutable handles and aliasing](Mutable-Handles.md).

## Copy semantics per backend

`copy` is an `intrinsic fn` (see [Backends](Backends.md)): its declaration
gives the checker everything it needs (the argument is kept with all its
qualifiers, the result is independent), and each backend lowers calls to it
against the argument's *actual type*.

* Where no Salvo operation could mutate the value anyway, a copy is free:
  Kotlin emits the argument unchanged (duplicating a reference to immutable
  data is a copy), and Rust clones.
* Where mutation is possible, the copy is real on every backend:
  `Mut List<Int>` becomes `xs.toMutableList()` in Kotlin and `xs.clone()` in
  Rust; a `Mut` struct with immutable fields becomes `p.copy()` / `p.clone()`.
* Where a backend cannot yet produce a correct copy (for example, nested
  mutability like `Mut List<Mut Person>` on the JVM, where a shallow copy
  would share the inner values), the compiler reports an error rather than
  emit code that behaves differently across backends.
