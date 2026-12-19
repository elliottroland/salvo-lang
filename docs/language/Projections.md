# Projections

## Overview

Most values in a program live inside something else: an element inside a
list, a field inside a struct, an entry inside a map. Working with such a
value means either copying it out, or reaching into the place where it
lives. Salvo has no pointers and no references; what it has for reaching in
is the **projection**: a value that lives elsewhere, whose type names
where. `Mut Player in squad` is a player that lives in `squad` and may
be written through; `Str in names` is a string that lives in `names`
and may only be read.

```salvo
struct Player canbe Mut { name: Str, hp: Int }

fn main() [use] {
    use StdConsole()
    let squad = List(Mut Player { name: "Ada", hp: 10 }, Mut Player { name: "Bo", hp: 3 })

    let first = get(squad, 0) ?: unreachable!()     // first: Mut Player in squad
    first.hp = first.hp + 5                          // writes squad's own element

    let hurt = filter(squad, (p) -> p.hp < 5)        // hurt: Mut List<Mut Player in squad>
    for p in hurt { p.hp = 10 }                      // each p is a place in squad

    println((get(squad, 0) ?: unreachable!()).hp)    // 15
    println((get(squad, 1) ?: unreachable!()).hp)    // 10
}
```

`first` is not a copy of the player and not a pointer to it. It *is* the
place `squad[0]`, under another name, for as long as `squad` keeps its
shape. `hurt` is a list whose elements are places in `squad`, and its type
says so. Reading `first.hp` reads the list's element; writing it writes the
list's element; and because every projection's type names its **root**
(the value it lives in), the compiler can make sure `squad` is not
rearranged or destroyed while anything that lives in it is in use.

The root may also be `None`. A projection into nothing is the value
itself: `Player in None` is `Player`. And a type variable binds a
projection as it binds any type, so one generic function serves both: a
function over `List<T>` takes a list of owned players (`T` is then `Mut
Player`) and a list of places in `squad` (`T` is then `Mut
Player in squad`). See [Projections and generics](#projections-and-generics) and
[Roots across function boundaries](#roots-across-function-boundaries).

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
  projection names the *value* it lives in (`in squad`), not a region.
  Where Rust writes `fn f<'a>(xs: &'a [Player]) -> &'a Player`, Salvo
  writes `fn f(xs: List<Player>) -> Player in xs`.
- In **Swift**, a key path such as `\Team.roster[0].hp` is a path into a
  value whose type says whether it may be written (`KeyPath` versus
  `WritableKeyPath`). A projection's type says the same thing:
  `T in c` may only be read, `Mut T in c` may be written through.

The two kinds mean different things:

- A **read-only projection** `T in c` is a value of `T` that may only be
  read, and that is usable only while `c` keeps its shape. It reads like a
  copy taken when it was made: it cannot be written, moved or compared by
  identity, and anything that could change what it shows poisons it first.
  A value may be a projection on one path and owned on another (`T in (c |
  None)`, see [Owned values in a projection's
  place](#owned-values-in-a-projections-place)); only a union generic over
  the root (`View (T in c) | Owned T`) lets a test tell the two apart.
- A **writable projection** `Mut T in c` is a *place* in `c`: a write
  through it shows up in `c`. That is what an owned `Mut T` cannot be, so
  the two are never interchangeable as stored values; they meet where a
  function borrows one for a call.

Projections are read-only unless their element type carries `Mut`, they
are never copied unless the program writes `copy`, they can be returned
from your own functions and stored in collections, and they are the one
mechanism underneath element access, borrowing parameters, iterators, and
in-place mutation.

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
its type names the value it lives in, and it lives only as long as that
value keeps its shape. In exchange the compiler can answer, at every point
of the program, "is this value shared right now?", and the answer is what
makes `send`, linear types and in-place mutation sound without a lock or a
count in sight.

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
    let who = o.customer              // who: Str in o.customer
    let n = size(o.lines)
    return "${who}: ${n} lines"       // reads o.customer, copies nothing
}
```

A local bound so is a projection wherever the function cannot take the
place for itself: a field of a parameter it keeps (`o` above), of a
projection (`let n = h.name` over `h: Player in squad` is `Str in squad`),
or of a value a lambda captures. A field of a value the function owns, a
local of its own or a parameter it consumes, keeps the field's type
instead, since the binding may take the field when it is later moved (see
[When a binding is a projection](#when-a-binding-is-a-projection) and
[Deductions and Ownership](Deductions-and-Ownership.md)). Bound to a `Mut`
field, the local is a writable projection: `let q = t.p` over `p: Mut
Player` is `Mut Player in t.p`, and `q.hp = 1` writes `t.p`.

Element access answers projections too.
[`get`](../../lib/std/core/list.sv#fn-get) on a list of owned values
answers `(T in list)?`: a view of the element, or `None`. With an index
that is proven in range (an `Idx(list) Int`, see
[Dependent qualifiers](Dependent-Qualifiers.md)) it answers `T in list`
with no `None` to handle. (Over a list that itself holds projections, `get`
answers a projection of a projection, which the caller sees collapsed to
the inner one: [Chains](#chains-a-projection-of-a-projection).)

```salvo
let names = List("Ada", "Bo")
let maybe = get(names, 5)            // (Str in names)?  →  None here
for i in indices(names) {
    let s = get(names, i)            // i is Idx(names), so: Str in names
    println(s)
}
```

A projection of a **Copy scalar** (`Int`, `Long`, `Double`, `Bool`, `Char`)
is just the number: `Int in o` is an `Int`. There is nothing to view that
is cheaper than the value itself, so the compiler copies it, and a read-only
projection of a scalar never ties you to its root.

To get a value of your own out of a projection, copy it:
[`copy`](../../lib/std/core/basic.sv#fn-copy) answers an owned value that
is linked to nothing. It is one of three ways a value comes out of a
projection ([Getting a value out](#getting-a-value-out-of-a-projection)).

```salvo
let keep = copy(get(names, 0) ?: unreachable!())    // keep: Str, independent of names
```

### A projection reads like the value

A projection can be **lent** wherever a value can be read, with no `copy`.
A plain parameter, one whose type is not a projection type (`s: Str`,
`c: Counter?`), borrows a value for the length of the call, and a borrow
read in place is indistinguishable from the value. So such a parameter
takes an owned value and a projection alike. That holds for optionals too:
a parameter `c: Counter?` takes `get(counters, 0)` as it is, and its `None`
stays `None`:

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

A union holding such a value is declared over the root. A value that is a `get`
in one branch and an owned value of another type in the other
(`if c { get(xs, 0) ?: unreachable!() } else { b }`, a `Str in xs` beside an
`Int`) is a join only a declaration over the root holds
(`type Got(l) = Text (Str in l) | Num Int` makes it a `Got(xs)`, see
[Unions](Unions.md#lifting-widening-and-joining-inside-one-union)); with none
in scope it is `union-join:none`, asking for the declaration or a written type.
Such a join is a value, not a place, so it may only be read.

Any number of projections that are only read coexist, whatever they
project:

```salvo
let a = get(counters, 0) ?: unreachable!()
let b = get(counters, 1) ?: unreachable!()
println("${a.n} ${b.n}")          // two live projections, both read: fine
```

### Owned values in a projection's place

Storing is stricter than lending. A variable, a field, a list element or a
result typed `Str in xs` holds **only projections**, so that what it
holds can be trusted to be a view of `xs`. An owned value gets in only
through an **owner**, something that keeps the value where the slot can
look at it:

- a **literal**, which is a constant and never changes;
- a **named value**, a variable or a field of one, which the slot then
  projects: the name becomes one of the slot's roots.

```salvo
let k = get(xs, 0)                      // (Str in xs)?
k = "none"                              // fine: a literal
let name = get(xs, 1) ?: "anonymous"    // Str in xs: a view, or the literal
let d = label(3)
let views: Mut List<Str in (xs | d)> = Mut List()
add(views, get(xs, 0) ?: unreachable!())
add(views, "extra")                     // fine: a literal
add(views, d)                           // fine: the list views `d`
println(d)                              // `d` is still here
```

Because the slot views the name, the name is not given away, and the slot
may live no longer than the name: the list must be declared where the name
is (or in a block inside it), never outside the block that declares the
name, and never be a parameter's list. A slot's written type names every
root it views, the name included (`Str in (xs | d)`); a type that leaves
one out is an error, as a projection of the wrong root is.

A value computed on the spot has no owner, so it is refused, and the error
names the two ways out: bind it with `let` first and give the name, or say
in the type that the value may be either.

```salvo
add(views, label(4))                    // error: no owner
fn tag(xs: List<Str>, i: Int) -> Str in xs {
    return to_str(i)                    // error: no owner
}
```

The second way is a **mixed** value, one that is a projection on one path
and owned on another. A pick or a branch that joins a projection with a
computed value is one (a literal default still gives the projection). It is
not a union: it is one `Str` whose roots are `xs` or none, written and shown
`Str in (xs | None)`, with the `None` root projections already have for "no
place". Everything a `Str` does it does (`take(v)` for `take(s: Str)`, an
interpolation, `==`), its roots are kept (a change to `xs` while it lives is
refused, as for any projection of `xs`), and moving it into an owned `Str`
is refused as for any projection: `copy(v)` is the owned value. The type
can be written where any type can:

```salvo
fn pick(xs: List<Str>, i: Int) -> Str in (xs | None) => xs {
    return get(xs, i) ?: to_str(i)
}

let v = get(xs, 5) ?: label(5)          // Str in (xs | None), inferred
println(take(v))                        // fine: a Str
let views: Mut List<Str in xs> = Mut List()
add(views, get(xs, 5) ?: label(5))      // error: it may be owned
```

A writable projection may be owned on some path too: `Mut T in (c | None)`
is a place in `c` on the path that borrowed and a value of its own on the
path that owned, and a write through it lands where the value lives, in `c`
or in the binding. A join of a position and an owned value of its type
infers it:

```salvo
let a = get(squad, 0) ?: Mut Player { hp: 50 }   // Mut Player in (squad | None)
a.hp = 10                                        // squad[0] on one path, `a`'s own value on the other
fn pick(squad: Mut List<Mut Player>, i: Int) -> Mut Player in (squad | None) => squad: Mut {
    return get(squad, i) ?: Mut Player { hp: 100 }
}
```

A join whose path names a value has that value among its roots instead of
`None`: `get(squad, 9) ?: o` is `Mut Player in (squad | o)`, a projection
into `squad` or into `o`. A write through it lands in `squad[9]` or in `o`
itself, and `o` stays usable; the same holds for a field path (`?: t.p`), a
read-only join (`get(xs, 9) ?: e` is `Str in (xs | e)`), and at every
position: a `let`, a call's argument, a struct literal's field. `None` stays
among the roots only while some path gives a value nobody else holds, a
call's answer or a value written in place. Naming moves nothing, and `o` is a
root like any other: moving or reassigning it while the projection lives
makes the projection unusable, reading it does not, and the projection itself
is never given away (`copy(u)` is a value of your own):

```salvo
let o = Mut Player { hp: 7 }
let u = get(squad, 9) ?: o                       // Mut Player in (squad | o)
heal(u)                                          // heals squad[9], or `o`
println(o.hp)                                    // 107 when squad has no 9th
heal(get(squad, 9) ?: o)                         // the same, as an argument
eat(u)                                           // error: a projection is never given away
eat(o)                                           // fine, but `u` is unusable after
```

The type can be written as it prints: `let u: Mut Player in (squad | o) = get(squad, 9) ?: o`
is the same local, written through the same way, since `o` holds a `Mut Player` and is therefore
that value rather than a second container. A writable projection over two containers (`Mut Player
in (squad | bench)`) can be read but not written through.

A local's roots are fixed at its `let`, so a join naming a value the local
does not name is no new value for it, and a holder takes one only where its
roots name the value. A function whose result may own its value answers a
local of its own that a join named as that value, since the local ends with
the call.

A named value that may be owned is a root of its own wherever a slot names
it: given to a list whose roots name both its roots and its name, it is in
one or the other (`add(named, e)` into a `Mut List<Str in (xs | e)>`, for `e`
a `Str in (xs | None)`), and it stays where it is.

Which path the value took is not known at run time, so it cannot be tested:
`v is Str in xs` is an error, and `v is Str`, true on either path, is a
warning that says so. A program that needs to branch on it
declares a union whose arms are tagged and which is generic over the root
the projection arm views, and names it with that root, as a struct with
roots is named:

```salvo
type Text(l) = View (Str in l) | Owned Str

fn tag(xs: List<Str>, i: Int) -> Text(xs) {
    if i < size(xs) {
        return View(get(xs, i) ?: unreachable!())
    }
    return Owned to_str(i)              // fine: the owned arm
}

let t = tag(xs, 7)                      // Text(xs)
when t {
    is View v { println("a view: ${v}") }
    is Owned o { println("our own: ${o}") }
}
let mixed: Mut List<Text(xs)> = Mut List()
add(mixed, Owned label(6))              // fine: the owned arm
```

The tags are needed because two arms of one type could not otherwise be
told apart by a reader of the type: a written union with a projection arm
(`A in xs | B`) is an error that says so. A value of `Text(xs)` is tied to `xs` as a projection is:
a change to `xs` poisons its `View` arm (see [Mixed values and changes to
the root](#mixed-values-and-changes-to-the-root)), it cannot be returned
out of the call that owns `xs`, and an arm that views another root than the
type names is refused. A parameter takes any root with a slot, `t: Text(?l)`, and a union
may view several roots, `type Two(a, b) = A (Str in a) | B (Str in b)`.

A named mixed value is an owner too: after `let e = get(xs, 9) ?:
label(4)`, `add(views, e)` puts `e` in a `Mut List<Str in (xs | e)>`.

A mixed value compares as the value it holds: a view of `"#3"` equals an
owned `"#3"`, through `==`, `eq`, `contains` or a generic function's `?eq`
alike.

A result over a root slot answers a place in what the call's arguments
are in, so an owned value there is refused however it is made: a copy, a
callback's owned answer, a value given to the function. The same holds
for a function value answering such a result, once the call has bound
its root through another argument:

```salvo
fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
    if first {
        return a                        // fine: a place in `a`'s root
    }
    return copy(b)                      // error: a copy is in no root
}

fn apply<T>(x: T in ?s, f: (y: T in ?s) -> T in ?s) -> T in ?s {
    return f(x)
}

let w = apply(get(squad, 0) ?: unreachable!(), (p) -> p)        // fine
let c = apply(get(squad, 0) ?: unreachable!(), (p) -> copy(p))  // error
```

A **linear** value never fits a projection's place, named or not: a linear
value must be used, and nothing may consume a projection.

This is where Salvo differs from a language with references. In Rust a
`&str` and a `String` are different types and a `Cow<str>` holds either;
in Salvo `Str in (xs | None)` is that `Cow` (and on Rust it is one), the
plain `Str in xs` is the `&str`, and a union like `type Text(l) = View (Str
in l) | Owned Str` is the `Cow` whose case a program can test.

## Writing through a projection

Whether a projection may be written through is in its type. `T in c` is
read-only; `Mut T in c` may be assigned, stepped, and lent where a
`Mut T` is expected.

Where the `Mut` comes from is the **element type**, and only the element
type. A `List<Player>` holds players that are never changed in place; its
elements project as `Player in list`. A `List<Mut Player>` holds players
that may be; its elements project as `Mut Player in list`. The `Mut` on
the *container* is a different permission, the right to change its shape
with `add`, `remove`, `swap` and the like, and it says nothing about the
elements: a `Mut List<Player>`'s players are still not writable in place.

```salvo
let fixed: List<Player> = List(Player { name: "Ada", hp: 10 })
let live: List<Mut Player> = List(Mut Player { name: "Bo", hp: 7 })

let a = get(fixed, 0) ?: unreachable!()    // Player in fixed
a.hp = 1                                    // error: `a` is a read-only projection

let b = get(live, 0) ?: unreachable!()     // Mut Player in live
b.hp = 1                                    // fine: writes live[0].hp
heal(b)                                     // fine: a `p: Mut Player` parameter borrows it
```

The error on `a.hp = 1` names the two ways out: declare the element type
`Mut Player` if the list's players are meant to change, or `copy` the
element if you wanted your own. `copy` of a `Mut Player in live` is a
`Mut Player` of your own.

`get` has a **total** overload: with an index proven in range (`i is
Idx(live)`, see [Dependent qualifiers](Dependent-Qualifiers.md)),
`get(live, i)` answers `Mut Player in live` itself, with no `None` to
handle. A [`Deque`](../../lib/std/core/deque.sv#fn-get) has the same pair,
by index from the front. Maps work the same way:
[`get(m, key)`](../../lib/std/core/map.sv#fn-get) answers `(Mut V in m)?`
over `Mut` values, and at a key proven present (`k is KeyOf(m)`) the total
`get(m, k)` answers `Mut V in m`. A projection reaches through a map
exactly as through a list:

```salvo
struct Item canbe Mut { tag: Str }

let m: Mut Map<Str, Mut List<Mut Item>> = Mut Map()
put(m, "a", Mut List(Mut Item {tag: "x"}, Mut Item {tag: "y"}))
let it = get(get(m, "a") ?: unreachable!(), 1) ?: unreachable!()   // Mut Item in m
it.tag = "z"
```

A `Mut` parameter borrows an optional projection too, since it writes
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
projection's fields many times without spelling it each time, name them:
after `alias { hp } = b`, `++hp` steps `b.hp` (see
[Control flow](Control-Flow.md#aliases)).

### What writing through a projection means for the root

Writing `b.hp = 1` is a write into `live`'s elements, and the compiler
records it as one. Three things follow:

- Any *other* projection into `live` that might be that element is
  poisoned, since the compiler cannot know whether the two are the same
  element unless you prove it (see
  [Two projections at once](#two-projections-at-once)). The projection you
  wrote through stays valid: its storage did not move.
- Anything a test proved about `live[0]` itself is re-checked.
- It is a **mutation** of the root, and of every link of the projection's
  chain when it is a projection of a projection
  ([Chains](#chains-a-projection-of-a-projection)), under the ordinary
  rules for qualifiers on a mutated value.

The last point is about claims, and it adds no rule of its own: a write
through a projection mutates each link the way a call taking that link
`Mut` would. So for every link of the chain:

- every **state** qualifier the link carries is dropped, and its
  **provenance** qualifiers stay (see
  [State and provenance](Qualifiers.md#state-and-provenance)); so are the
  state qualifiers of the projection written through and of the root's
  writable element type (`List<Healthy Mut P>` is `List<Mut P>` after the
  write), which says one thing of every element;
- a **dependent** claim another value holds about the link, such as an
  index's `Idx(xs)`, is stripped unless a `preserve` says the operation
  keeps it, as for any mutation (see
  [Dependent qualifiers](Dependent-Qualifiers.md#keeping-a-claim-across-a-mutation-preserve)).

```salvo
struct P canbe Mut { hp: Int }

let xs = sort(List(Mut P { hp: 1 }, Mut P { hp: 2 }))   // Sorted<Mut P>(cmp) List<Mut P>
let i = 0
assert!(i is Idx(xs))
let p = get(xs, 0) ?: return
p.hp = 99                                                // a mutation of xs
// xs is now a List<Mut P>: its Sorted claim is dropped,
// as a NonEmpty claim on it would be, and `i` is a plain Int again.
```

A plain field write has no `preserve`, so it keeps nothing. A function that
writes through a projection keeps only the claims its signature says it
preserves: std's [`update`](../../lib/std/core/list.sv#fn-update) writes
an element in place and preserves `Idx`, so the indices a caller proved
stay valid across it ([One projection at a time, wrapped:
`update`](#one-projection-at-a-time-wrapped-update)).

A callee counts the same way. A call that can write through a
`Mut X in r`, because one is lent to a `p: Mut X` parameter, held by a
`Mut X in r` parameter, or reached by a callback typed `(x: Mut T)`,
counts at the call as writing into `r`'s elements, whether or not it does
so on a given run.

## Naming the root

The `c` in `T in c` names the **root**: the value the place is in.
Every projection type names its roots, read-only ones included, wherever
the type is written: a parameter, a result, a struct field, an element type
(`List<Mut Player in squad>`), a written local type. There is no
anonymous projection and no default that a missing root falls back to: a
type written without `in` is simply not a projection, and `_` stands for
"any root" only in a test ([`is Str in _`](#owned-values-in-a-projections-place)).

`in` comes after the type it qualifies, its qualifiers and `?`s included,
and binds tighter than a union's `|`:

- `Mut Player in squad` is a `Mut Player` in `squad`, and `Int? in s` a
  place in `s` holding an `Int?`;
- an unbracketed `in` takes **one** root, so several are bracketed:
  `Player in (starting | bench)`, and `View Str in strings | Owned Str` is
  the union of `View (Str in strings)` and `Owned Str`;
- an optional projection is bracketed, `(T in list)?`, and so is one that
  is a qualified value's arm, `Good (T in e) | Bad Str`; a `?` right after
  a root is an error, since it would read as applying to the root;
- a projection of a projection reads innermost first, its links joined by
  `&`: `Player in squad & list` is a player in `squad`, held in `list`
  ([Chains](#chains-a-projection-of-a-projection));
- a struct's own roots stay in its round brackets and combine with `in`:
  `List<Window<Mut Cell>(cells) in ws>`.

What a root may name depends on where the type is written:

- in a function's signature, another **parameter** of the function (an
  explicit root), or a **root slot** written `?name`, bound at each call
  from the arguments' types (see
  [Roots across function boundaries](#roots-across-function-boundaries));
- in a struct's fields, one of the struct's declared roots (see
  [In a struct](#in-a-struct));
- in a local's type, a local or parameter in scope;
- anywhere, `None`: `T in None` is `T`, a projection into nothing being
  the value itself;
- anywhere, `const`, the **constant root** a string literal's text is in
  (see [The root at a call](#the-root-at-a-call)); `const` is a keyword.

Wherever a root may be written, it may also be a **path** below the
parameter or local it names: fields and tuple positions, `t.members`,
`p.0.items`. A projection into a path is in that part of the value and
nowhere else, so a change to another part leaves it standing:

```salvo
struct Player canbe Mut { hp: Int }
struct Team canbe Mut { name: Str, members: Mut List<Mut Player> }

fn pick(t: Mut Team, i: Int) -> (Mut Player in t.members)? => t {
    return get(t.members, i)
}

fn relabel(t: Mut Team) -> None {
    let a = pick(t, 0) ?: return
    t.name = "renamed"      // fine: `name` is another field
    a.hp = 1                // writes t.members[0]
}
```

Written `-> (Mut Player in t)?`, the result would be a place anywhere in
`t`, and `t.name = "renamed"` would end it. A write to `t.members`, to
anything below it (`add(t.members, …)`), or to `t` as a whole ends it
either way. The compiler infers paths too: `get(t.members, 0)` is a `Mut
Player in t.members`, and `let who = o.customer` over a parameter `o` is a
`Str in o.customer`. A place below a root is in the root, so a `Mut Player
in t.members` fits where a `Mut Player in t` is asked, but not where a
`Mut Player in t.bench` is. Two paths below one variable are places in one
value, so `Mut Player in (t.members | t.bench)` may be written through;
such a value is treated as a place anywhere in `t`, so a write to `t.name`
ends it too. A
path names static steps only: `t.members[0]` is an error, since a
subscript is a different place at each use.

The root serves two purposes. The first is **fate**. While the projection
lives, its root may not be rearranged or destroyed, so the caller has to
know which argument that is. Naming the root says exactly which:

```salvo
fn pick(xs: List<Str>, ys: List<Str>, left: Bool) -> (Str in (xs | ys))? {   // into xs or ys
    return if left { get(xs, 0) } else { get(ys, 0) }
}

fn head(xs: List<Str>, log: Mut List<Str>) -> (Str in xs)? {              // into xs only
    add(log, "head")
    return get(xs, 0)
}
```

A caller of `pick` may not change `xs` *or* `ys` while the result lives; a
caller of `head` may go on changing `log`.

`T in (a | b)` is **one of**: a projection into `a` or into `b`, which a
join of the two makes, and which a change to either poisons. A projection
returned on several paths is of all their roots. The places are separated
by `|`, as a union's arms are; a comma between them is an error.

The roots are **part of the type**. A projection fits wherever every root
it names is named too: a `Str in xs` may be passed where a `Str in (xs | ys)` is expected, never the reverse, and never where only `ys` is.
Inside a container that is written the roots must be the same, since the
container would otherwise hold values of a root its type does not name:

```salvo
fn either(a: List<Str>, b: List<Str>, x: Str in (a | b)) -> Int => a, b, x {
    return size(x)
}

fn calls(xs: List<Str>, ys: List<Str>) -> None {
    let p = get(xs, 0) ?: return
    let y = get(ys, 0) ?: return
    let _n = either(xs, ys, p)              // fine: p is in xs
    let only: Mut List<Str in xs> = Mut List()
    add(only, p)                            // fine
    add(only, y)                            // error: only holds projections of xs
}
```

A read-only container widens like its elements: a `List<Str in xs>`
may be passed where a `List<Str in (xs | ys)>` is read, and a local whose
type is written takes it the same way, at its `let` and at an
assignment. A writable container takes elements in wider roots from a
**fresh** value, one the expression computes and nothing else holds (a
call's result, a struct literal, or an `if`, `when` or pick each of whose
tails is one), or from a **named place**, which it then takes over:
written through the wider type, the binding moves the place ([When a
binding is a projection](#when-a-binding-is-a-projection)), so no name is
left that reads an element as being in the narrower root. Any other value
(an element of a list, a value a call shares out) is refused, and so is a
named place for a container whose elements are themselves writable
(`List<Mut List<Str in a>>`), since a `get` hands those out writable even
through a read-only name.

```salvo
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn widen(ws: List<Str>, mine: List<Str>, pick: Bool) -> Int {
    let out: List<Str in (mine | ws)> = filter(mine, keep)  // fine: read-only
    if pick { out = filter(ws, keep) }                       // fine
    let more: Mut List<Str in (mine | ws)> = filter(mine, keep)  // fine: fresh
    add(more, get(ws, 0) ?: "x")                             // fine
    let narrow = filter(mine, keep)
    let wide: List<Str in (mine | ws)> = narrow              // fine: read-only
    let held = filter(ws, keep)
    more = held                         // fine: `more` takes `held` over
    add(more, get(mine, 0) ?: "x")      // so writing it moves `held`
    return size(out) + size(more) + size(wide) + size(held)  // error: `held` was moved
}
```

Overloads are not
told apart by roots: two functions that differ only in the roots a
parameter names are one signature.

A root names a **value**; a projection is a **place** at or below it.
Reaching further into a projection extends its path and keeps its root:
with `team: Mut Team in league`, `team.roster` is a projection into
`league` too, and `get(team.roster, 0)` is a `Mut Player in league`,
still one link. A second link appears only
where the value *stored* at a place is itself a projection, as in a list
of projections ([Chains](#chains-a-projection-of-a-projection)).

The second purpose is **where the place is**, which only a writable
projection needs: to write through `Mut T in c`, the compiler has to
know which container to reach into. So a writable projection has one root
at each link: `Mut Player in (a | b)` is refused, while `Player in (a | b)`, read-only, is fine.

Whatever the root, the function **keeps** it: a return under a projection
is a borrow, not a move, so a projection result is how a function gives
its caller access to a parameter's data without taking it (see
[Why returning a parameter is a move](Deductions-and-Ownership.md#why-returning-a-parameter-is-a-move)).
Every projection such a function returns must be a projection of one of the
roots its result names (a place in it, an element, or another projection
of it). Other values are free: `None`, a literal in a read-only result,
and an owned arm of a result union (`-> Text(xs)` of
`type Text(l) = View (Str in l) | Owned Str` may return an `Owned` string it computes; see
[Owned values in a projection's place](#owned-values-in-a-projections-place)). A pick answers
for each of its arms, so `return get(ys, 0) ?: "none"` from a
`-> Str in (xs | ys)` is fine.

### A local's root

A local bound to a projection has its root inferred, and the editor shows
it on hover. You may also write it, in a full type or alone (`let s: in xs
= …`, see [When a binding is a projection](#when-a-binding-is-a-projection)),
and then it is checked:

```salvo
let s: Str in xs = get(xs, 0) ?: unreachable!()    // fine
let t: Str in ys = get(xs, 0) ?: unreachable!()    // error: this projects xs, not ys
let u: Str = get(xs, 0) ?: unreachable!()             // error: a projection is not an owned Str; copy it
```

The last line is the common mistake. A projection never silently becomes
an owned value; `copy` is the one operation that does that (see [Getting a
value out](#getting-a-value-out-of-a-projection)). The other way round
needs an owner: `let v: Str in xs = "literal"` is fine, since a literal
is one.

An inferred root is fixed where the local is declared: the initializer's
type, roots included, is the local's type, and a later assignment must fit
it. A local that may come to hold a projection of another root says so in
its type:

```salvo
fn last_of(names: List<Str>, others: List<Str>) [Console] -> None {
    let best = get(names, 0) ?: return
    for n in others {
        best = n                        // error: best is Str in names
    }
    let either: Str in (names | others) = get(names, 0) ?: return
    for n in others {
        either = n                      // fine
    }
    println(either)
}
```

The error message shows the annotation to write. A local bound to a field
is held the same way: after `let name = o.customer`, `name = "anon"` is
fine (a literal is an owner, see [Owned values in a projection's
place](#owned-values-in-a-projections-place)), and `name = to_str(3)` is
an error that suggests `copy(o.customer)` for a value of its own. A
local holding a container of projections is fixed the same way, and its
annotation widens it as above: after `let out = filter(names, keep)`,
`out = filter(others, keep)` is an error that suggests the read-only `let
out: List<Str in (names | others)> = …`, and, since both values are
fresh, the writable `Mut List<Str in (names | others)>` for a local that
is only ever given fresh values and named places.

A type written in a body names its roots, as one in a signature does: a
local's annotation, a constructor's type argument and a lambda's parameter
type all say where their values are. Written without them, the type is an
error whose message shows the roots to write where the value says them:

```salvo
let us = Mut List<Str in names>()
add(us, get(names, 0) ?: return)            // fine
add(us, get(others, 0) ?: return)           // error: us holds values in names only
let both: Mut List<Str in (names | others)> = Mut List()
add(both, get(others, 0) ?: return)         // fine
let its = Mut List<Mut ListIter<Str>(names)>()
add(its, iter(names))                       // fine
let p: Mut ListIter<Str>? = iter(names)     // error: write `Mut ListIter<Str>(names)?`
let vs = Mut List<Str in _>()               // error: name the place its values are in
```

Only an unannotated local takes its roots from somewhere else, its
initializer. A container that holds no projection needs no roots
(`Mut List<Str>()`), and neither does a struct literal, whose roots are
what its fields give.

### When a binding is a projection

Whether a `let` makes a projection depends on what it is given, and, for
a field of a value the function owns, on whether its annotation writes a
root. There are three cases:

- **A fresh value** (a call's owned result, one that computes a new
  value such as `filter`'s list, a struct literal, a literal) is the
  local's own. A call that answers a projection (`get(xs, 0)`) gives a
  view of what it is in. `let out = filter(mine, keep)` owns its list, a `Mut
  List<Str in mine>`: the list is the local's, and its elements are views
  into `mine`.
- **A place the function cannot take** (a field of a parameter it keeps,
  of a projection, of a lambda's capture, or the projection itself) gives
  a view. `let who = o.customer` over a kept `o` is `Str in o.customer`.
- **A place the function owns** (a local, a parameter it consumes, or a
  field of either) is decided by what happens next. If the new name is
  written through or moved, the binding moves the value and the old name
  is gone. Otherwise the new name is a read-only alias, and both names stay
  usable. A root written in the annotation of a binding to a field
  (`let n: in t = t.name`, or `let n: Str in t = t.name`) makes it a view
  of the field instead, the same view a kept parameter's field gives: `t`
  stays whole, a `Mut` field gives a writable view, and the view cannot be
  given away.

A view of a field ends when the field is written through its owner: a
call that changes the field's contents (`add(t.cells, 3)`), an assignment
to the field, or a move of the owner. A write through the view itself, or
to another field, leaves it. Handing a field of immutable data to a call
that consumes it gives the call a copy, so a view of the field still read
afterwards is an error that asks for the copy to be written out:

```salvo
struct Grid canbe Mut { name: Str, cells: Mut List<Int> }

fn eat(s: Str) -> Int => !s { return size(s) }

fn views(t: Mut Grid) -> Int {
    let k: in t = t.cells            // Mut List<Int> in t
    add(k, 2)                        // fine: writes t.cells
    t.name = "renamed"               // fine: another field
    let n = size(k)
    add(t.cells, 3)                  // ends `k`
    let s: in t = t.name
    let x = eat(copy(t.name))        // `eat(t.name)` would end `s`
    return n + x + size(s)
}
```

An assignment `w = out` follows the same rules as `let w = out`.

A container of views is still owned by its local. Binding it moves it
like any other owned value, and the views travel with it:

```salvo
fn keep(s: Str) -> Bool { return size(s) > 1 }

fn rebind(mine: List<Str>) -> Int {
    let out = filter(mine, keep)     // Mut List<Str in mine>, owned by `out`
    let w = out
    add(w, get(mine, 0) ?: "")       // fine: `w` takes the list over
    return size(out)                 // error: `out` was moved into `w`
}

fn alias(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let w = out                      // only read: an alias
    return size(w) + size(out)       // fine
}
```

Moving `w` or `out` on into a call that consumes it is fine where the call
can keep the views nowhere but in its result: its parameter names a root
slot or a type variable (`List<Str in ?r>`) that no other parameter it may
write names. The list is moved, and a result that holds the views is in
`mine`, as they are:

```salvo
fn take(xs: List<Str in ?r>) -> Int => !xs { return size(xs) }

fn give(mine: List<Str>) -> Int {
    let out = filter(mine, keep)
    let n = take(out)                // fine: the list is moved into `take`
    return n + size(out)             // error: `out` was moved
}
```

A call may also store the list where the store's type names the views'
root: `add(h, out)` into a `Mut List<List<Str in mine>>`, or a `put` into
a map whose values are typed so. The list is moved, and the store holds
views of `mine` as its type says. A call that could keep the views
somewhere its type does not say, such as a closure or a fn-typed
parameter, is refused: the views must stay where `mine` is.

**Writing only the roots.** An annotation may name just the roots, `let
who: in o = …` or `const who: in o = …`, and leave the rest of the type
to be inferred. The type is the one the local would have without the
annotation, with its root position renamed to the written roots. That
position may be the value itself, the value inside an optional, the one
projection arm of a union, a container's elements, or a view's root:

```salvo
struct Order { customer: Str, note: Str }

fn pick(o: Order, note: Bool) -> Str in o {
    let who: in o = o.customer           // Str in o, not Str in o.customer
    if note { who = o.note }             // fine: another field of `o`
    return who
}

fn keep(s: Str) -> Bool { return size(s) > 1 }

fn lists(xs: List<Str>, ys: List<Str>, mine: List<Str>, ws: List<Str>) -> Int {
    let first: in (xs | ys) = get(xs, 0)                // (Str in (xs | ys))?
    let out: in (mine | ws) = filter(mine, keep)        // Mut List<Str in (mine | ws)>
    add(out, get(ws, 0) ?: "x")                         // fine
    let it: in (xs | ys) = iter(xs)                     // Mut ListIter<Str>(xs | ys)
    let n = if first is Str f { size(f) } else { 0 }
    for _s in it { n++ }
    return n + size(out)
}
```

The annotation names one set of roots, `in a` or `in (a | b)`, for a value
with one root position. A value with several (a struct holding a view of
`xs` and one of `ys`) or with none (an `Int`, or an owned value) is an
error, and so is a chain (`in a & b`) or a destructuring pattern (`let (a,
b): in xs`). Write the full type there. The qualifiers are always
inferred: there is no `Mut in o`. A field of an owned local becomes a
view of it as a parameter's field does (`let n: in t = t.name` is `Str in
t`, and over a `Mut` field the view is writable). Every root written
names a local or parameter in scope.

**A written root is checked like a supertype.** A wider root accepts every
value a narrower one does, never the reverse. A value in `o.customer` is
also in `o`, and in `(o | p)`, so `in o.customer`, `in o` and `in (o | p)`
all accept it. `in o.note` and `in p` name places the value is not in, and
are errors that name where it is. A narrower root than the value's (`in
o.customer` for a value in `o`) is an error too. The same holds for a full
type, `let w: Str in o = o.customer`, and for a field of an owned local
(`let m: Str in t.note = t.name` is an error that names `t.name`).

```salvo
fn check(o: Order, p: Order) -> None {
    let a: in o = o.customer             // fine: o.customer is in o
    let b: Str in (o | p) = o.customer   // fine
    let c: in o.note = o.customer        // error: the value is in o.customer
    let d: Str in p = o.customer         // error: write `in o` or `in o.customer`
}
```

### A binder of a union arm

The name an `is` test or a `when` arm binds (`is Circle c`) is a projection too:
it is the payload of the arm the subject holds, and it lives in the subject. Its
claims come from the arm. A `Mut` arm gives a writable `Mut Circle in s`, and a
plain arm a read-only `Circle in s`. A read of the binder borrows, a write through it
lands in the subject, and the subject stays usable beside it. Anything that could
end the payload ends the binder (assigning the subject, testing it into another
arm, a call that takes it `Mut`), as for any view of a place.

```salvo
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn grow(s: Shapes) -> Int {
    if s is Circle c {
        type?(c)                 // warning: type of `c`: Mut Circle in s
        c.r = c.r + 1            // writes the circle `s` holds
        let again = c.r
        type?(s)                 // warning: type of `s`: Shapes.Mut Circle
        return again
    }
    return 0
}
```

The binder is the payload and the narrowed `s` is the arm: after the test `s` is
still a `Shapes`, known to hold its `Circle` arm, and passes whole wherever a
`Shapes` is wanted. A binder is never assigned as a whole (`c = Circle { r: 1 }`
is refused; assign `s`), and a binder of a Copy scalar (`is Int n`) is a copy. A
`let` of a place can bind the same projection without a test when the value's
type is exactly one arm (`let Circle c = s` for an `s: Shapes.Circle`). An
`alias` is not a way to bind a payload: it rewrites field paths and has no name
for the data inside an arm
([Unions](Unions.md#narrowing-a-named-union-to-a-subset)).

## Locators: functions that answer a projection

A function whose result is a projection is a **locator**. Its body answers a
*place*, and the caller gets a view of that place inside one of the
arguments. `get` is a locator. So is any function you write that returns a
place of a parameter:

```salvo
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }

// The place `team.roster[0]`, by delegating to the list's own locator.
fn leader(team: Team) -> (Mut Player in team)? {
    return get(team.roster, 0)
}

// A search: the loop's element is a place in `team`, so returning it is fine.
fn find(team: Team, name: Str) -> (Mut Player in team)? {
    for p in team.roster {
        if p.name == name { return p }
    }
    return None
}

// A field path.
fn coach(team: Team) -> Str in team {
    return team.coach
}
```

`team` is a plain parameter: it borrows the caller's team for the call,
and the body may not keep it or return it as a value. Returning a
projection *named after* it is different, since the result's type tells
the caller that it lives in the argument given for `team`, and the caller's
rules follow from there.

Three shapes of body answer a place: a **field path** off a parameter
(`team.coach`), a **loop element** over a place (`p` in
`for p in team.roster`), and **another locator's result**
(`get(team.roster, 0)`), possibly through a local and a pick. `None` is
always allowed where the result is optional. Anything else as a
`Mut … in c` result is an error, because it is not a place in `c`:

```salvo
fn newest(team: Team) -> Mut Player in team {
    return Mut Player { name: "x", hp: 0 }    // error: a fresh value is not a place in `team`
}

fn first_by(xs: List<Mut Player>, pick: (x: Player) -> Player) -> Mut Player in xs {
    return pick(get(xs, 0) ?: unreachable!())  // error: a lambda's result is not a place in `xs`
}
```

A read-only result is less demanding. `-> Player in xs` may be answered
by any projection into `xs`, including one whose place the body cannot see:
the result of a fn value whose type says its result lives in the argument
given `xs` (see [Function types and
callbacks](#function-types-and-callbacks)), or of one of the standard
library's host readers (see [Platform functions](#platform-functions)). Such a projection can be read
but, having no known place, can never be written through, whatever its
element type.

The converse also holds: a writable projection is never made from a
reader's result. A function declared with a concrete read-only result
(`-> Player in xs`) answers a borrow that has forgotten where the
element is, so returning its result under a `-> (Mut Player in xs)?`
signature is an error; declare the reader's result writable, or return a
place.

A locator's result may be used where it is located, bound across
statements, or **found by a loop**, where the position is never written
down:

```salvo
fn wounded(squad: List<Mut Player>) -> (Mut Player in squad)? {
    for p in squad {
        if p.hp < 10 { return p }
    }
    return None
}

fn heal(p: Mut Player) -> None => p: Mut {
    p.hp = p.hp + 10
}

fn main() [use] {
    use StdConsole()
    let squad = List(Mut Player { name: "Ada", hp: 50 }, Mut Player { name: "Bo", hp: 3 })
    heal(wounded(squad) ?: unreachable!())            // write through the lent element
    println("${(get(squad, 0) ?: unreachable!()).hp} ${(get(squad, 1) ?: unreachable!()).hp}")   // 50 13
}
```

That shape is worth pausing on. Rust can write the *function* (with
`iter_mut`, a search returning `Option<&mut Player>` compiles), but it
cannot then use the result the way Salvo does: a live `&mut` into `squad`
forbids even a **read** of `squad`, so `size(squad)` or a second lookup
between two writes through the result is E0502. Salvo accepts that, and
the Rust backend renders the result as the *position* of the element
rather than a reference (see [What the backends do](#what-the-backends-do)).

A locator whose root argument is itself a place answers a place in that
place's root: `leader(get(teams, 0) ?: unreachable!())` is a
`(Mut Player in teams)?`, a place in `teams`.

### Your own containers

Because a locator is ordinary code, a container written in Salvo hands out
projections the same way the standard library's do. An array list over a
plain array, which may hold owned values or projections, since its `T`
binds either:

```salvo
struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn get<T>(list: ArrayList<T>, i: Idx(list) Int) -> T in list {
    return list.items[i]                       // a field step, then an index step
}

fn get<T>(list: ArrayList<T>, i: Int) -> (T in list)? {
    if i is Idx(list) { return list.items[i] }
    return None
}
```

A hash map over buckets composes a delegation, a search and a field step.
Its hash and equality are fn slots, declared together by naming the fns
group that holds them, and a function over the map names them where it
takes one. This one holds owned keys and values only:

```salvo
struct Entry<K, V> canbe Mut { key: K, value: V }
struct HashMap<K, V>(?Hashed<K>) canbe Mut {
    buckets: Mut ArrayList<Mut ArrayList<Mut Entry<K, V>>>
}

fn get<K, V>(map: HashMap<K, V>(?hash, ?eq), key: K) -> (V in map)? {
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
generic `T` hands out `Mut X in list` or `X in list` depending on
whether `T` is `Mut X` at the call.

### Generic locators: `fns Get`

A generic function can locate too, if the caller supplies the accessor.
That is what [`fns Get`](../../lib/std/core/list.sv#fns-get) is for:
the bundle pattern of [Implicit parameters](Implicit-Parameters.md), applied
to positions.

```salvo
// std.core.list
fns Get<C, L, T> {
    fn get(c: C, l: L) -> (T in c)?
}

// Generic over what a *position* is; the caller fills `get`.
fn heal_at<L>(c: List<Mut Player>, l: L, ?Get<List<Mut Player>, L, Mut Player>) -> None {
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
fn bump<C>(c: C, p: Mut Player in c) -> None {
    p.hp = p.hp + 1
}

fn borrow_via<C, L>(c: C, l: L, ?Get<C, L, Mut Player>) [] -> (Mut Player in c)? => c, l {
    return get(c, l)
}

bump(squad, get(squad, 0) ?: unreachable!())         // C is List<Mut Player>
bump(squad, borrow_via(squad, 1) ?: unreachable!())  // the caller's `get` fills `?Get`
```

### Locators in effects

An effect member declared `-> Mut T in c` is a locator each handler
implements, and a projection bound from it behaves like any other: a
member is called as a function of its signature is, so its result is
rooted in what the call gave it (`find(squad)` over `fn find(es: List<Mut
Player>) -> (Mut Player in es)?` is a `(Mut Player in squad)?`), a change to
`squad` ends it, and a member that steps a view hands out places as a
function does (see [Iterators](Iterators.md)), unless a `platform handler`
serves the effect. A
`platform handler` implements one as any platform function answers a
projection (see [Platform functions](#platform-functions)), and an `actor
effect`'s members cannot return a projection at all. See
[Effects and handlers](Effects-and-Handlers.md).

## Chains: a projection of a projection

A list may hold projections, and an element of such a list is then a
projection of a projection. Its type is a **chain**:
`Mut Player in squad & hurt` is a view of a slot of `hurt`, which
holds a place in `squad`. A chain is not a longer path. Reaching into a
projection (a field of it, an element of a list it projects) extends its
path and keeps its one root ([Naming the root](#naming-the-root)); a link
is added only where the value stored at the place is itself a projection,
as `hurt`'s elements are. std's `get` answers a place in its list:

```salvo
fn get<T>(list: List<T>, index: Idx(list) Int) -> T in list
```

Over a list of owned values, `T` is the element type, and the result is
one link, a place in the list. Over `hurt`, `T` is `Mut
Player in squad`, and the result, `Mut Player in squad & hurt`, is a chain
of two real links.

A chain follows the rules of each link:

- a change to **any** link poisons it: a shape change of `hurt` or of
  `squad`;
- a write through it lands in the **innermost** link that is not `None`:
  writing through `Mut Player in squad & hurt` writes `squad`'s
  element, and leaves `hurt` (a list of positions) as it was; but it is a
  mutation of both links, so the claims on either are dropped or stripped
  as [What writing through a projection means for the
  root](#what-writing-through-a-projection-means-for-the-root) says.

A chain whose inner root is known to be real **collapses** to the inner
projection. Reading `hurt`'s slot gives a projection into `squad`, and a
projection is free to copy, so there is no reason to keep `hurt` in the
type: a caller sees `get(hurt, 0)` as `Mut Player in squad`. The
collapsed projection no longer views `hurt` at all:

```salvo
let hurt = filter(squad, (p) -> p.hp < 5)    // Mut List<Mut Player in squad>
let p = get(hurt, 0) ?: return               // Mut Player in squad
remove_first(hurt)                           // hurt changes shape; p does not view hurt
p.hp = 1                                     // fine: p is a place in squad
add(squad, Mut Player { name: "Cy", hp: 3 }) // squad changes shape
p.hp = 2                                     // error: p was poisoned by the add
```

What a function builds out of such a list is in the same root, as its type
says: `filter(hurt, f)` is a `Mut List<Mut Player in squad>`, a new list
of places in `squad`, and so is what `remove_first(hurt)` hands back. A
change to `hurt` leaves them standing; a change to `squad` poisons them.

So chains appear only in **generic bodies**, where the compiler checks the
body once for every binding of `T`. There a `T in list` cannot
collapse: when `T` is an owned type, the list's slot holds the value
itself, and reading it out would be a copy.

```salvo
fn largest<T>(list: List<T>, ?cmp: (a: T, b: T) -> Int) -> (T in list)? => list {
    let best: T in list = get(list, 0) ?: return None
    for x in list {                              // each x: T in list
        if cmp(x, best) > 0 { best = x }
    }
    return best
}

let top = largest(squad) ?: return           // Mut Player in squad: a place in squad
let worst = largest(hurt) ?: return          // Mut Player in squad: the chain collapsed
```

(The Rust backend refuses `largest` for now, since its answer is a place
reassigned in the loop; the Kotlin backend runs it.)

## Getting a value out of a projection

There are three ways to get a value out of a projection, and only one of
them makes a copy:

1. **Lend it to a call** (implicit). A projection given to a plain
   parameter is lent for the call: the callee sees the value, may read it
   (and write through it when both the parameter and the projection are
   `Mut`), and cannot keep it. Nothing is copied.
2. **Let outer links collapse** (implicit, free). Binding or storing a
   chain at a type with fewer outer links reads them off, which is free
   when what is read is itself a projection: `let p: Mut Player in squad
   = get(hurt, 0) ?: return` is what the caller gets anyway. A chain given
   to a call parameter typed with its inner link is passed the same way,
   and when that link is `None` the value is lent for the call.
3. **`copy(x)`** (explicit). [`copy`](../../lib/std/core/basic.sv#fn-copy)
   answers an owned value, linked to nothing.

Dropping the **last** link, to make an owned value at a `let` or a store,
is the third way and must be written: `let u: Str = get(xs, 0) ?: ""` is an
error, `let u: Str = copy(get(xs, 0) ?: "")` is fine. A copy never happens
without the program asking for one. In a generic body this is why an
element `T in list` cannot be bound as a `T`: when `T` is an owned type
that binding would copy the element.

There is no dereference operator or function. In generic code it would be
a copy hidden behind a name.

## Projections and changes to the root

A projection is a view of a place, and a place is only meaningful while the
thing it is in keeps its shape. So the rule is:

> A projection is **poisoned** by any change to the shape of its root at or
> above the place it views, or of any link of its chain. Using a poisoned
> projection is an error, reported at the use.

Shape changes are the structural operations: `add`, `remove`, `insert_at`,
`swap`, `sort`, `clear`, `replace` on a list; `put` and `remove` on a map;
reassigning the root or one of the fields on the path to the place; passing
the root to a function that takes it mutably.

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

Narrowing a projection does not make it a new value: after `if first !is
None { … }` or `when first { is Player { … } }`, a shape change of `squad`
inside the block poisons `first` there as it would anywhere.

A `for` loop is a view of what it walks, whether it walks the list itself
or an iterator over it, so changing the list's shape inside the loop is
refused when the loop could take another step afterwards. Stopping right
after the change (`break`, `return`) is fine, and so are writes through the
loop's elements, which leave the list's shape alone:

```salvo
for p in squad {
    p.hp = p.hp + 1                                   // fine
    if p.hp > 9 {
        add(squad, Mut Player { name: "Dee", hp: 1 }) // fine: the loop stops
        break
    }
}
for p in squad {
    add(squad, Mut Player { name: "Eve", hp: 1 })     // error: the loop steps on over the changed `squad`
}
```

### Mixed values and changes to the root

A change poisons only what might be a projection. A mixed value
(`Str in (xs | None)`) might be one, so a change to `xs` poisons it whole.
A value of a union over the root (a `Text(xs)`) that a test has shown to
hold its owned arm is not a view of anything, so a change to `xs` leaves it
readable; the test itself stays legal after the change, because which arm a
value holds does not depend on the root.

```salvo
let v = get(xs, 5) ?: label(5)          // Str in (xs | None)
let t: Text(xs) = Owned label(6)
add(xs, "c")                            // poisons v, and t's View arm
println(v)                              // error: v was poisoned by the add
if t is Owned {
    println(t)                          // fine: the owned arm
}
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
b.hp = b.hp + 1                    // error: `squad` was written (through `a`) after `b` was bound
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
fn duel(a: Mut Player, d: Mut Player) -> None => a: Mut, d: Mut {
    a.hp = a.hp + 1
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
hands the lambda the element as a writable value for the call, and
**preserves `Idx`**: an in-place write moves no boundary, so the indices
you proved remain valid and a sequence of updates stays total. An ordinary
mutating call has no such promise: after one, an index claim is gone and
the total read stops resolving until you test again. That is the
conservative default, and `preserve Idx` on a signature is how a function
opts out of it (see
[Dependent qualifiers](Dependent-Qualifiers.md#keeping-a-claim-across-a-mutation-preserve)).

## Testing projections: `proj?` and `proj!`

Whether a projection is still usable is decided along the program's
paths, so it can change from one line to the next without the type
changing. Two compiler forms show it, as `type?` and `type!` show a type
([Control flow](Control-Flow.md#finding-out-a-type-type-and-type)).
`proj?(place)` asks: the compiler reports, for each root of the value,
where the value sits in it and whether it is live there or poisoned, and if
poisoned, by what and on which line. It is a warning that fails nothing.
`proj!(place: r1 r2)` states it: the program does not compile unless the
value's live roots are exactly the ones listed (`proj!(place: None)`: none).

```salvo
fn hurt(squad: Mut List<Mut Player>) -> None {
    let p = get(squad, 0) ?: return
    proj?(p)        // warning: proj of `p`: squad at [?] live
    proj!(p: squad)
    add(squad, Mut Player { name: "Cy", hp: 1 })
    proj?(p)        // warning: proj of `p`: squad at [?] poisoned by `add(squad, …)` at line 5
    proj!(p: None)  // holds: no root is live any more
}
```

- **The roots are the ones the value's type names**, each with where the
  value sits in it, as far as the compiler tracks it: ` at .name` for a
  field of the root, ` at [?]` for a position a call such as `get` chose,
  nothing for the root as a whole; and ` in .1` when the value holds that
  root at one position only, as a pair from two lists does. A value the
  type says nothing about (an owned field read through a projection, a
  projection whose roots are not known) is reported by what it was bound
  from. A change to one root
  poisons only its own position (`names in .0 live, tags in .1 poisoned by
  …`), and a [mixed value](#mixed-values-and-changes-to-the-root) is
  reported poisoned *on its projection arms*.
- **`proj!` is exhaustive**, like `type!`: it lists every live root, so a
  root that is poisoned, or that the value never had, needs no mention. It
  does not check positions. An owned value, with no roots, is `None`. A
  value that was moved, or had a part moved out of it, is reported as
  such, with no roots, and `proj!` on it is refused: it has no roots to
  assert.
- **Neither form does anything at run time**, and neither is a use: a
  poisoned value can be asked about without an error, and nothing is read,
  moved, borrowed, captured or narrowed. The argument is a place, as for
  `type?`: a variable, a field path or a destructured binding.
- **Inside a loop** a root is live only if it is live on every turn, and
  poisoned if some turn can reach the probe after the change, as a use
  there would be refused.

## Roots across function boundaries

A projection's type names its roots, so when one crosses into a function
the function's signature has to say where those roots are. It says it in
one of two ways: by naming a parameter that holds the root, when the body
uses the root as a value, or by a **root slot**, when the body only passes
the root on.

### Projections as parameters

A function receives a projection through one of two kinds of parameter:

- A **plain parameter**, one whose type is not a projection type
  (`p: Mut Player`, `s: Str`, `c: Counter?`), **borrows a value for the
  call**. Owned values and projections both fit: a read-only parameter
  takes either kind of projection, and a `Mut` one takes a writable
  projection with a known place (a read-only projection, or one with no
  known place, is refused there). The body may not keep what it borrowed:
  it may not store it anywhere that outlives the call, or return it as a
  value. It may return a projection *named after* the parameter, which is
  what a locator does.
- A **projection parameter**, typed `… in r` (`p: Mut
  Player in squad`, `x: T in ?root`), **holds the projection** relative to `r`.
  The body may store it wherever a projection into `r` goes, and return it
  under a result that names `r`.

A projection fits only where a type says it may. A parameter the callee
consumes refuses one, and so does a parameter whose type has no projection
where the argument has one nested inside (a union arm, a type argument:
`List<Str>` and `List<Str in xs>` are different types). The error names
what stood in the way and the remedies: write the projection type, or pass
`copy(...)`. A projection is never given away: returning one from a
function whose result is owned, or storing it by move into an owned slot,
is the same error. Storing it into a projection slot is not giving it away.
The one exception is Copy scalars: `Int in o` *is* `Int`, since the
number is the value itself on both backends.

`T in r` may appear wherever a type does: the whole result
(`-> Player in xs`), a nullable (`-> (T in list)?`), a union arm
(`-> Good (T in ?l) | Bad Str`), a tuple element, a type argument
and a struct field. Diagnostics and hover show a projection's type with
its roots (`Mut Player in squad`, `Mut List<Str in names>`).

In overloading, when a plain parameter and a projection parameter both
fit, the plain one is chosen: it promises the caller more (the value is
only borrowed for the call), so it is the more specific.

A projection of a union, `(A | B) in r`, is matched by a `when` arm by
arm, and each arm is still a projection (`A in r` inside `is A`), so a
borrowed union is taken apart without copying (see
[A borrowed subject](Control-Flow.md#a-borrowed-subject)).

### Parameters are independent

Inside a function, its parameters are independent of each other unless
their types anchor them: nothing in a signature like
`fn drop_then_show(list: Mut List<Str>, t: Str)` says that `t` might be in
`list`, so the body may change `list` and then read `t`. The caller is the
one who could make them overlap, so the caller is checked: a call is
refused when one argument is a projection into a value that another
parameter of the same call takes mutably, or consumes.

```salvo
fn drop_then_show(list: Mut List<Str>, t: Str) [Console] -> None => list: Mut, t {
    remove_first(list)
    println(t)
}

drop_then_show(ws, get(ws, 0) ?: unreachable!())         // error: `t` is a projection into `ws`, which `list` takes mutably
drop_then_show(ys, get(ws, 0) ?: unreachable!())         // fine: two different lists
drop_then_show(ws, copy(get(ws, 0) ?: unreachable!()))   // fine: a copy is independent
```

A capturing lambda counts as what it captures, so a lambda that writes `ws`
passed beside a projection into `ws` is refused the same way (see
[Function types and callbacks](#function-types-and-callbacks) for a lambda
and the roots its own call lends it). So is a view that can write its root
(see [Writable views](#writable-views)) passed beside a projection into
that root, as a parameter taking the root mutably would be. Two parameters
that only read may share a root freely.

### Parameters that share a root

When the body uses the root as a value, the function takes the root as a
parameter and names it in the projection's type. Such a projection is
**anchored** in that parameter:

```salvo
fn bump(squad: List<Mut Player>, p: Mut Player in squad) -> None {
    p.hp = p.hp + size(squad)       // the body reads `squad` itself
}

let p = get(squad, 0) ?: unreachable!()
bump(squad, p)
```

Anchoring is also how a function says that two projections may be one
element. It types them as projections into a container it also takes, and
then it need not prove them apart:

```salvo
fn strike(squad: List<Mut Player>, a: Mut Player in squad, d: Mut Player in squad) -> None {
    a.hp = a.hp + 1
    d.hp = d.hp - 2                 // fine even when a and d are one element
}

strike(squad, get(squad, i) ?: unreachable!(), get(squad, j) ?: unreachable!())   // i and j unknown: fine
strike(squad, get(squad, i) ?: unreachable!(), get(squad, i) ?: unreachable!())   // the same player, twice: also fine
```

The body knows what the anchor says: a change to the root parameter
poisons the projections anchored in it, as it would a local. An anchor may
be read-only too, which is how a signature says "`t` may be in `list`":

```salvo
fn report(list: Mut List<Str>, t: Str in list) [Console] -> None => list: Mut, t {
    println(t)                      // fine: read before the change
    remove_first(list)
    println(t)                      // error: `t` was poisoned by the change to `list`
}

report(ws, get(ws, 0) ?: unreachable!())    // fine: the signature allows it
```

The rules are few:

- An explicit root must name **another parameter** of the same function;
  anything else is an error at the declaration.
- Any number of parameters may name one root. Each one says `in c`
  once; there is no relation to write per pair.
- The caller must pass projections **located in that very argument** (see
  [The root at a call](#the-root-at-a-call)). A projection into a
  different list, or an owned value, is refused, and so is a read-only
  projection where the parameter is writable; the diagnostic names `get`.

Whether two projections may alias is **written, never inferred**: it
changes what a caller may pass, so it stays visible in the signature.

The root may be a **field path** at the call, which is how projections
travel *beside the container they came from*:

```salvo
struct Track canbe Mut { plays: Int }
struct Playlist canbe Mut { name: Str, tracks: List<Mut Track> }

fn shuffle(tracks: List<Mut Track>, track: Mut Track in tracks, other: Mut Track in tracks) -> None {
    track.plays = track.plays + 1
    other.plays = other.plays - 1
}

shuffle(pl.tracks, get(pl.tracks, i) ?: unreachable!(), get(pl.tracks, j) ?: unreachable!())
```

An anchored projection may sit **anywhere inside** its root, however deep,
so a function can take a whole library and projections into its albums'
tracks:

```salvo
struct Album canbe Mut { name: Str, tracks: List<Mut Track> }
struct Library canbe Mut { albums: List<Mut Album> }

fn swap_plays(lib: Library, a: Mut Track in lib, b: Mut Track in lib) -> None {
    let p = a.plays
    a.plays = b.plays
    b.plays = p
}

swap_plays(lib, get((get(lib.albums, 0) ?: unreachable!()).tracks, 1) ?: unreachable!(), get((get(lib.albums, 1) ?: unreachable!()).tracks, 0) ?: unreachable!())
```

And the root may itself be an anchored parameter: `a: in al` is a
position in `al`, which is a position in `lib`. All of them are positions in
the one library, so they may alias each other with nothing to prove:

```salvo
fn swap_in(lib: Library, al: Mut Album in lib, a: Mut Track in al, b: Mut Track in al) -> None {
    let p = a.plays
    a.plays = b.plays
    b.plays = p
    al.name = "${al.name}*"
}

let al = get(lib.albums, 0) ?: unreachable!()
swap_in(lib, al, get(al.tracks, 0) ?: unreachable!(), get(al.tracks, 1) ?: unreachable!())
```

### Implicit root slots

Most functions never use the root as a value, and most need not name it
at all: a type variable binds a projection as it binds any type, so
`fn total<T>(list: List<T>, f: (x: T) -> Int)` takes `hurt` as readily as
a list of owned players ([Projections and
generics](#projections-and-generics)). A function that must say that
values it is given share a root it does not take (the cases in [Type
variables and roots](#type-variables-and-roots): a fn value it keeps over
them, two arguments one of which writes, a level taken off) names that
root with a **root slot**:
`?root` in the signature, bound at each call, and `root` in the body.
Written with a slot, `total` is:

```salvo
fn total<T>(list: List<T in ?root>, f: (x: T) -> Int) -> Int {
    let sum = 0
    for x in list { sum = sum + f(x) }      // x: T in root & list
    return sum
}

let hurt = filter(squad, (p) -> p.hp < 5)   // Mut List<Mut Player in squad>
total(hurt, (q) -> q.hp)                     // root := squad, read off hurt's type
total(xs, (q) -> q.hp)                       // root := None: xs holds owned values
```

A slot is bound the way a fn slot such as `Sorted<T>(?cmp)` is: by
unification of the parameters' types with the arguments' types, never by
looking a name up. `List<T in ?root>` against `Mut
List<Mut Player in squad>` binds `root := squad` and `T := Mut Player`;
against a `List<Player>` it binds `root := None`, since a `Player` is a
`Player in None`.

- A slot is written `?root` at **every** occurrence in the signature,
  nested fn types included, and `root` (no `?`) in the body.
- **One name is one slot** across the whole signature. `total_proj` below
  hands its callback projections into the same root its list holds, and
  the callback's type says so by using the same name:

  ```salvo
  fn total_proj<T>(list: List<T in ?root>, f: (x: T in ?root) -> Int) -> Int
  ```

- **A slot is named like nothing else in its signature**: a slot spelled
  like one of the function's parameters (`fn f(x: T, y: T in ?x)`) or
  like one of its fn identity slots (`T in ?cmp` beside
  `Sorted<T>(?cmp)`) is refused at the declaration, since in the body the
  name would mean two things. Rename one of them.
- **A different name is an independent slot**: `f: (x: T in ?r)` beside
  `list: List<T in ?root>` is bound on its own. There is no syntax that
  says two slots of different names are one.
- Two parameters typed with **one slot** take the **join** of what the
  call gives them, as a type variable used twice does: the slot binds
  every root either argument is in, and the result is a projection into
  all of them. With

  ```salvo
  fn pick<T>(a: T in ?r, b: T in ?r, first: Bool) -> T in ?r {
      if first {
          return a      // answers a's place: a and b stay the caller's
      }
      return b
  }
  ```

  `pick(get(squad, 0), get(other, 0), c)` is a
  `Mut Player in (squad | other)`, and a change to `squad` *or* `other`
  ends it. An owned place given for one of them is a root of its own
  (`pick(get(squad, 0), d, c)` is `Mut Player in (squad | d)`), and owned
  temporaries for both give an owned result. With one container and a
  writable value of its own (`d: Mut Player`), the answer means what the
  same type written out means: `let x = pick(p, d, c)` with `p` an element
  of `squad`, then `x.hp = 3`, writes `squad[0]` or `d`, and `d` stays usable, as it
  does after `get(squad, 0) ?: d`. So does an element of a list of them,
  `Mut List<Mut Player in (squad | d)>`.
- **A projection into several containers is read, never written through.** The
  value may live in either container, so a write would have to hold both
  of them for as long as the value lives, and then even a read of one
  (`size(squad)`) would have to end it; a read that changes no shape never
  ends a projection. So reading is fine and writing is refused:

  ```salvo
  let p2 = pick(get(squad, 0) ?: return, get(other, 0) ?: return, c)
  println(p2.hp)          // fine
  println(size(squad))    // fine: a read of squad ends nothing
  println(p2.hp)          // still fine
  p2.hp = 1               // refused: p2 may be in squad or in other
  ```

  Write through an element of one container (`get` on it), or `copy` the
  value for one of your own.
- A call may also name a slot's root itself, as a named argument:
  `total(hurt, (q) -> q.hp, root = squad)`. The name must be a local or a
  parameter, and a written binding must agree with what the arguments'
  types say: each argument must fit its parameter with the slot read as
  the named root, as a projection fits anywhere its roots are named. So
  every root the arguments bound the slot to must be the one written, and
  `root = other` is refused where `hurt`'s elements are in `squad`; an
  owned list's elements are in no root, and a named owned value is a root
  of its own, so both disagree too. A result written with the slot then
  borrows the named root. An owned temporary fits too, as an owned value
  fits any projection, but binds nothing: where only temporaries meet the
  slot, the result is owned (`view("made", r = xs)` is a `Str`). An
  effect member's slots take an override as a function's do.

std's element access needs no slot: one `get` serves owned lists and lists
of projections alike, its `T` binding the element type of either:

```salvo
fn get<T>(list: List<T>, index: Idx(list) Int) -> T in list
```

Over a list of projections the result is a chain, which the caller sees
collapsed ([Chains](#chains-a-projection-of-a-projection)).

### The root at a call

The root a call gives must be **the very root the types name**. For an
explicit root parameter that means the argument given for the root is the
value the projection was located in; for a slot, the slot binds the roots
all its arguments are in, and each argument must then fit its parameter at
that binding. A writable container's elements are exactly its element
type, so adding to `hurt` (a list of places in `squad`) takes a place in
`squad`: an element of another list, or an owned value, named or not, is
refused.

```salvo
bump(squad, get(squad, 0) ?: unreachable!())     // fine
bump(bench, get(squad, 0) ?: unreachable!())     // error: the projection is into squad, not bench
```

A temporary is a root of its own. What a call finds in a value computed
by its own arguments is in that value: `get(make_names(), 0)` is
`Str in make_names()`, the temporary spelled as it is written (a long
one with its arguments elided, `make(…)`). No program can write such a
root, and no local is in it, so a local or a list of projections in
another root cannot take the value, nor a local bound from another
temporary. The temporary dies at the end of the statement, so a projection
of it may not be bound, returned or stored directly: `let p =
get(make_squad(), 0)` is an error, and the diagnostic says to `let` the
list first. *Using* a projection of a temporary within the statement is
fine (`println(get(make_names(), 0) ?: "")`, `when n = get(make_names(),
0) { … }`): it is lent for the call, and the temporary lives that long on
both backends. A pick bound by `let` (`let n = get(make_names(), 0) ?:
""`) keeps the temporary's root, and the temporary lives as long as `n`.

A string literal's text is the one temporary that lives for the whole
program, like a `'static` value in Rust: what a call finds in it,
`substr("hello", 1, 3)`, is in the **constant root**, written `const`
(`(Str in const)?`), a keyword no name can take. It fits wherever a
root is asked, since it outlives every place, and nothing writes it, so
nothing poisons it: `let k = substr("hello", 0, 1) ?: ""` may be given to a
`Str in xs` local, stored in a `Mut List<Str in xs>`, or joined with
a projection into `xs` (`Str in (xs | const)`). A local whose only
root is the constant one takes a place's view later (`k = substr(xs, 0,
1) ?: ""` after the line above), since nothing it was read as is lost. An
inferred container is not re-typed so: `Mut List(substr("a", 0, 1) ?: "")`
holds the constant root's views only, and one that will take a view of
`xs` later says so in its type, `Mut List<Str in xs>(substr("a", 0, 1)
?: "")`.
Binding the view itself directly (`let a = substr("hello", 1, 3)`) is
refused as for any temporary.

## Function types and callbacks

A fn type's parameters follow the same rules as a function's, and they
decide what a callback receives when the function hands it an element:

- `(x: T)` receives **`T` as it is**: where the element is a place (`T`
  is `Mut Player in squad`), the position, and where `T` is a `Mut` type,
  the element itself. Either may be written through, and the write lands
  in the caller's list. Where `T` has no `Mut` (`Player`), `x` is
  read-only, as anywhere.
- `(x: Mut T)` receives a **writable** one, lent for the call. It fits only
  where the element is writable: an element type written `Mut`. A
  `Mut List<Player>` holds players that are never changed in place (its
  `Mut` is the right to change its shape), so a function handing its
  elements to an `(x: Mut T)` callback refuses one.
- `(x: T in ?root)` receives **the projection**, which the lambda may
  keep wherever a projection into that root may go. The function's body is
  checked to give it only projections into that root.

```salvo
fn each<T>(list: List<T>, f: (x: T) -> None) -> None => list, f {
    for x in list { f(x) }
}

fn each_mut<T>(list: List<Mut T>, f: (x: Mut T) -> None) -> None => list, f {
    for x in list { f(x) }
}

let hurt = filter(squad, (p) -> p.hp < 5)    // Mut List<Mut Player in squad>
each(hurt, (p) -> { p.hp = 10 })              // fine: `p` is a position, writes squad's elements
each(squad, (p) -> { p.hp = 10 })             // fine: `p` is a `Mut Player` of squad's
each(fixed, (p) -> { p.hp = 10 })             // error: `fixed` is a `List<Player>`: no `Mut` on its elements
each_mut(hurt, (p) -> { p.hp = 10 })          // fine: writes squad's elements
each_mut(fixed, (p) -> { p.hp = 10 })         // error: `fixed` is a `List<Player>`: no `Mut` on its elements
```

A function passed there is judged the same way: `fn bump(p: Mut Player)`
fits `each(hurt, bump)` and `each(squad, bump)`. The list itself stays
read-only either way: `each` may not replace or resize it. A call whose
callback writes through what it is handed writes the list's elements, so
a read-only borrow of one of them taken before the call cannot be used
after it, as across any other write of them; `hurt`, whose positions the
write keeps, stands.

`each_mut` writes through its elements without its list being `Mut`:
writing through an element needs `Mut` on the element type only, which
`List<Mut T>` asks for, as std's
[update](../../lib/std/core/list.sv#fn-update) does. Over `squad` itself
`T` is `Player`; over `hurt`, `T` binds the places.

On Rust, a callback writing the `Mut` elements of the list itself (`each(squad,
…)`) is refused for now: the generic function walks its list read-only. Over
positions (`each(hurt, …)`) it is rendered, as `each_mut` is.

A lambda cannot capture a root its call lends: that is independence
applied to captures. A callback that receives `squad`'s elements for
writing may not also capture `squad`, and one that captures `squad` to
write it may not be handed `squad`'s elements, even to read. Two that only
read may share it.

```salvo
each_mut(hurt, (p) -> { p.hp = size(squad) })   // error: the lambda captures `squad`, which the call lends to `p`
each(hurt, (p) -> { println("${p.hp} of ${size(squad)}") })   // fine: both only read
```

A fn type's result names its roots by the fn type's own parameters, as a
function's result names them by its parameters:
`?pick: (c: List<T>) -> Mut List<T in c>`, or
`mk: (xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys)`.
A caller of such a fn value knows which argument each root is, exactly as
for a declared function: `mk(a, b)` is a `Pair<Int, Int>(a, b)` and
`mk(b, a)` a `Pair<Int, Int>(b, a)`, and the result lives in those
arguments only, so writing an argument its type does not name leaves it
usable. This holds however the fn value is reached: a local, an implicit,
a fn-typed field (`h.pick(d)` with `h.pick: (c: List<Str>) -> (Str in c)?` is a `(Str in d)?`) or the result of a call (`picker()(d)`).

```salvo
fn in_first(xs: Mut List<Int>, ys: Mut List<Int>, mk: (a: Mut List<Int>, b: Mut List<Int>) -> List<Int> in a) -> None {
    let r = mk(xs, ys)        // List<Int> in xs
    add(ys, 5)                // fine: `r` is not in `ys`
    println(size(r))
    add(xs, 3)
    println(size(r))          // error: `r` is in `xs`, which `add` changed
}
```

The roots name the parameters by position, so the names are spelling:
`(a: Mut List<Int>, b: Mut List<Int>) -> List<Int> in a` and `(p: Mut
List<Int>, q: Mut List<Int>) -> List<Int> in p` are one type, and a
function or a lambda fits either by where its result lives, not by what
its parameters are called. A lambda `(a, b) -> first_of(b, a)` does not
fit, since its result is in its second parameter. Inside a fn type, its
parameters' names are its own: they shadow the enclosing function's
parameters and slots of the same name. A slot written on a fn type's
parameter (`keep: (x: T in ?l) -> Bool`) is the enclosing signature's
slot, and a lambda bound there is handed what the call binds it to.

A function or a lambda taken as a value has a fn type of this kind too:
`first_of` as a value is `(a: Mut List<Int>, b: Mut List<Int>) -> List<Int> in a`. Where a callback's parameter is a view of named places, a
value whose result is in that parameter is in those places: `map(iter(words),
keep)`, with `keep(w: Str in ?root) -> Str in w`, is a `Mut
List<Str in words>`. In Rust terms, the type says which argument each result
lifetime comes from, as `fn(&'a [i32], &'b [i32]) -> &'a [i32]` does,
without writing the lifetime.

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
let middle = slice(scores, 1, 4)          // Mut Array<Int> in scores: [9, 4, 7]
println(size(middle))                     // 3
println(middle[0])                        // 9: the element is scores[1], no copy
sort(middle)                              // scores is now [3, 4, 7, 9, 1]
add(middle, 2)                            // error: an array has no `add`

let text = "value: false"
let word = substr(text, 7, 12)            // Str in text?: "false", no copy
println(word == "false")                  // true
```

The element type comes along unchanged, and the array's permission follows
the root's: a `List<T>` slices to a `Array<T> in xs`, a `Mut List<T>` to
a `Mut Array<T> in xs`, a `List<Mut T>` to a `Array<Mut T> in xs`. A
`Str` is its own slice type: `substr` answers a `(Str in s)?`, and since a
string is immutable there is no writable form.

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
  outside the range are not. Like any write through a projection, it is a
  mutation of the root.

### Algorithms over slices

Because a slice is an array, a function written over `Array<T>` serves a
whole array, a slice of one, a list (through `slice_all(xs)`, which costs
nothing) and a slice of a list alike. A plain `Mut Array<T>` parameter
borrows any of them for the call. That is the shape to write a sequence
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
    left: Mut Array<T> in a,
    right: Disjoint(left) Mut Array<T> in a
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
fn merge_sort(xs: Mut Array<Int>) -> None {
    if size(xs) < 2 { return }
    let mid = size(xs) / 2
    let { left, right } = split_at(xs, mid)             // right: Disjoint(left)
    merge_sort(left)
    merge_sort(right)                                   // left is untouched by this
    merge(xs, mid)
}

merge_sort(slice_all(scores))                             // the whole list, as a slice
```

### Your own slices

A container you write is built on an array, and it slices **through its
field**, with an ordinary locator whose body has a range step:

```salvo
fn slice<T>(list: Mut ArrayList<T>, from: Int, to: Int) -> Mut Array<T> in list {
    return list.items[from..to]          // a field step, then a range step
}
```

Nothing about slicing lives in the compiler beyond the range step itself,
`arr[from..to]` on an array, and `substr` on a string. The standard
library's `List` slices through its own storage the same way.

### Strings

A `Str` is immutable, so its slices are read-only, and `substr` answers
one: `(Str in s)?`, `None` when the range is out of bounds. A string slice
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

## Projections inside types

A projection may be an element of a list or a field of a struct, and then
the *type* carries the root, so that the compiler knows what the whole
value depends on. A type constructor (`List`, `Map`, a struct of your own)
may be instantiated at a projection type: `Mut List<Mut
Player in squad>` is an ordinary list type.

### In a list

[`filter`](../../lib/std/core/seq.sv#fn-filter) answers the source's own
elements, not copies:

```salvo
fn filter<T, [E]>(list: List<T>, keep: (T) [E] -> Bool) -> Mut List<T in list>
```

The result is a list of views into `list`, and into whatever `list`'s
elements view: over a list of owned values it is a
`Mut List<T in list>`, and over `hurt`, where `T` is `Mut
Player in squad`, the chain collapses to `Mut List<Mut Player in squad>`. It is poisoned when `list` changes
shape, like a single projection would be, and a caller who wants copies
writes `filter_to` or copies the elements.

```salvo
let long = filter(names, (n) -> size(n) > 3)  // Mut List<Str in names>
println(size(long))
add(names, "Cy")                              // poisons `long`
```

Two lists give two roots, each on its own position, as in a function of
your own that pairs two lists of owned values up:

```salvo
fn zip<T, U>(xs: List<T>, ys: List<U>) -> Mut List<(T in xs, U in ys)>
```

Each position answers to its own root: a change to `ys` poisons the `.1`
of every pair and leaves the `.0`s readable.

The same holds over an iterator: the iterator form of `filter` answers a
list of projections into wherever the iterator's elements live, which for
`iter(hurt)` is `squad` ([Iterating generically](#iterating-generically)). For a list of your
own copies, [`filter_to`](../../lib/std/core/seq.sv#fn-filter_to)`(dest,
it, keep)` copies each kept element into `dest`, and says so twice: in its
`_to` name, and in the `?copy` implicit it takes so that the copy is the
element type's own.

A list may hold writable projections too, and then the list **is** a
writable projection of their root: a `Mut List<Mut Player in squad>` is
a view of `squad`, poisoned when `squad` changes shape, and while it lives
`squad` is lent to it. Collecting the elements a predicate picks and
writing through them is then direct. A generic function takes such a list
as it takes any list; one over a concrete element type, which has no type
variable to bind the projection, takes it through a slot:

```salvo
fn heal_all(ps: List<Mut Player in ?root>) -> None {    // owned players, or places in a root
    for p in ps { p.hp = 10 }
}

let hurt = filter(squad, (p) -> p.hp < 5)      // Mut List<Mut Player in squad>
for p in hurt { p.hp = 10 }                     // each is a place in squad
println(size(hurt))                             // it passes on like any list
heal_all(hurt)                                  // root := squad
```

A list of writable projections holds only places: an owned `Mut Player` is
not a place in `squad`, so it cannot be added to one. A list of read-only
projections holds projections, literals and named values (see [Owned
values in a projection's place](#owned-values-in-a-projections-place)); a
list that also takes values computed on the spot says so in its element
type, a union generic over the root: `Mut List<Text(xs)>`. Writing the root in a list's type
makes the list a view of it from its declaration: a change to `xs` poisons
`views` whatever was stored in it.

Projections held in **one value** differ from the same projections held in
separate variables in one way. Separate variables might be the same
element, so a write through one poisons the other until you prove them
apart. Projections inside one list or one struct are positions in one root,
like two parameters anchored at one root: they may alias, no proof is
needed, and a write through one leaves its siblings standing. Only a shape
change to the root poisons them, all together. Two *lists* of projections
into one root are two values, and might share an element.

### In a struct

A struct may hold projections as fields. It is then a **view**: a value
that depends on something else. It declares its **roots** in parentheses
after its type parameters, the way a type lists the values it depends on
elsewhere (`Idx(list) Int`, `T in c`, `Disjoint(a)`), and each
projection field names the root it projects:

```salvo
struct Enumerated<T>(it) {
    index: Int,
    elem: T in it
}

struct Pair<T, U>(a, b) {
    first: T in a,
    second: U in b
}

fn pair_up<T, U>(xs: List<T>, ys: List<U>) -> Pair<T, U>(xs, ys)
```

A use names the roots in the same parentheses, as `pair_up`'s result does,
and a root may be `None`, which makes its fields owned: a
`Pair<Str, Str>(None, ys)` owns its `first`. In a parameter they name
another parameter (`w: Window<T>(d)` takes a window into the `d` the caller
passes, anchored as `in d` is) or a slot (`p: Pair<T, U>(?a, ?b)` takes
a pair into whatever the caller has, independent of the other parameters).
A signature always names them: `fn look(c: Cursor) -> Int` and `fn
mine(xs: List<Int>) -> Mut ListIter<Int>` are errors, whose messages show
`c: Cursor(?r)` and `-> Mut ListIter<Int>(xs)`; two parameters of one view
type take two slots (`a: Cursor(?r), b: Cursor(?r2)`), since one slot
would say they share a place. So does a fn type's parameter inside a
signature: `f: (v: Cursor) -> Int` is an error, and `f: (v: Cursor(?r))
-> Int` gives the callback a view in a slot of the enclosing signature
(the one the view it is handed is in, `c: Cursor(?r)`). A root slot
written in a fn type's result (`?iter: (c: List<T>) -> Mut
ListIter<T>(?l)`) must be one a parameter's type names outside any fn
type's result, the fn type's own parameters included; written only in
results, no call binds it, and it is an error. A type variable's slot
there (`It(?i)`) is bound by the implicit's candidate. A type written in
a body names them too (`let it: Mut ListIter<Int>(xs)? = iter(xs)`), and
is checked; a local written with no type takes them from its
initializer. A `copy` of a view is a view of the
same roots: `copy(c)` with `c: Cursor(xs)` is a `Cursor(xs)` (and a copy
of a `Cursor(xs)?` or a `List<Cursor(xs)>` is in `xs` too), the copy
holding the borrows `c` holds, so a write to `xs` ends the copy as it
ends `c`. A copy of a writable view writes the same root: with `w:
Window<Mut Cell>(q)`, `copy(w)` is a second writer of `q`, not a window
onto a duplicate of it, so what it adds lands in `q`, a shape change
through either ends the other, and the two cannot be passed to one call
that may write through both.
Each field answers to its own root: a change to `ys` poisons a `Pair<T,
U>(xs, ys)`'s `second` and leaves its `first` readable.

The commas separate distinct roots. A root that may be in one of several
places names them with `|`, as a projection does: a `Two(t | s)`, for a
`struct Two(a)`, has one root, in `t` or in `s`, which is what
`Two { ...d, first: s }` makes of a `d: Two(t)`. The places joined with `|`
are locals or parameters (never a slot or `None`), and the form stands only where a
struct's roots do. A pair may mix the two: `Pair<Str, Str>(t | s, ys)`.
A view that writes through a root has one place there, as a writable
projection does: `-> View(a | b)` is refused when `View` has a field
`Mut … in d`.

Roots come first in the parentheses, followed by the type's fn slots, which
`?` marks. A slot is declared with its type (`?hash: (K) -> Long`) or as a
fns group, which declares each of its members (`?Hashed<K>` declares `hash`
and `eq`), and named at a use (`Lookup<K, V>(m, ?hash)`).

A projection field takes what a projection variable takes: a projection, a
literal, or a named value, which the struct then views (`Holder { elem: d
}` makes the holder a view of `d`, and its type names `d` among its roots).
A field that may hold a value of its own is written mixed, with a union
generic over the root: `elem: Text(a)` of `type Text(l) = View (Str in l) |
Owned Str`.

A root that no field puts a place in holds none, and the type says `None`
there. A literal given only numbers, owned temporaries or `None` for a
root's fields is rooted in nothing at that root:

```salvo
let p = Pair { first: 3, second: 4 }        // Pair<Int, Int>(None, None)
let m = Mixed { elem: Owned label(5) }      // Mixed(None): an owned Str
let k = Cursor { str: "abc", pos: 0 }       // Cursor(None)
let e = Cursor { ...k, pos: 2 }             // Cursor(None): the spread's roots
```

A spread gives a literal the roots of the value it spreads. A field of a
`None` root holds its value owned (`T in None` is `T`), and reading it
reads a place in the struct itself: `k.str` is a `Str in k`. The same
spelling may be written, `let s: Pair<Str, Int>(xs, None) = …`.

A view is an ordinary owned object otherwise: its `Mut` is real (an
iterator is advanced in place), its fields that are not projections are its
own, and it may be moved, stored, or passed on. What it may not do is
outlive what it projects. An iterator over a list is the everyday case:

```salvo
struct ListIter<T>(l) : Next<self, T in l> canbe Mut {
    items: List<T> in l,           // the list it walks
    at: Int                           // its own position
}

fn iter<T>(list: List<T>) -> Mut ListIter<T>(list) {
    return Mut ListIter<T> { items: list, at: 0 }
}
```

A struct declares one root per **value it views**: `ListIter` views the
list it walks, so it has one root, `l`. What the list's elements view is
not the iterator's business, and it travels in the type argument instead:
a type constructor may be instantiated at a projection type, so `T` is
`Mut Player in squad` for an iterator over `hurt`, and plain `Player`
for one over a list of owned players.

`let p = iter(xs)` links `p` to `xs`, because `iter`'s result names `list`
as a root, so `xs` cannot be moved or changed in shape while `p` is alive.
Over `hurt`, `iter(hurt)` is a `Mut ListIter<Mut
Player in squad>(hurt)`: a view of `hurt` whose elements are places in `squad`.
A function's result names every root it may hold, on the position
that holds it (`-> Mut List<T in list>`), in a struct's roots
(`-> Pair<T, U>(xs, ys)`), or both. The same forms
sit on a fn type's own return (`?pick: (c: List<T>) -> Mut List<T in c>`).

- A result's roots must name every lend the body performs; they may name
  more (a generic body lends through opacity the analysis cannot see, and
  the annotation is how it says so).
- Returning a view rooted in a *local* is an error: the local dies with the
  call.
- The body is never consulted for the lends a caller sees: they are the
  signature's, and the body is only checked against them.

A struct that declares no roots may still hold a view in a field whose
type leaves the view's roots unsaid (`struct Held { cur: Cursor, n: Int }`,
where `Cursor(s)` views a string). The view is read in the place of the
struct that holds it: `held.cur` is a `Cursor(held)`, and a `str`
destructured out of it, `let { cur: { str, pos } } = held`, is a
`Str in held`. What the cursor looks into is reached through `held`, so
a change to that string ends both, as it ends `held`.

A mutable view may be made to project something else: assigning a
projection field re-points it. A function that does so says which field and
from what, `=> v: Mut, v.items: in other`, and the caller's variable at
`v` is linked to `other` from the call on.

### Iterators borrow

An iterator struct that walks data views its source and declares
`: Next<self, T in l>`, and its `next` answers a projection into the
source, not into the iterator:

```salvo
fn next<T>(p: Mut ListIter<T>(?l)) -> (T in ?l)? => p: Mut {
    let elem = get(p.items, p.at) ?: return None   // T in l
    p.at = p.at + 1
    return elem
}
```

`p.items` is a `List<T> in l`, and reaching into it extends its path,
so `get(p.items, p.at)` answers `T in l`: the list's element type under
the one root `l`. Over `hurt`, `T` is itself a projection, and the element
is the chain `Mut Player in squad & hurt`, which the caller sees
collapsed. Either way the element lives in the source, so **advancing poisons nothing** the
iterator has handed out: `p.at = p.at + 1` changes the iterator, not `l`,
and every element emitted so far stays usable for as long as the source
keeps its shape.

A generator (a countdown, a random stream) declares `: Next<self, T>` and
emits owned values. The two must agree: an obligation at a projection type
with an owning `next`, or the reverse, is an error. Reading combinators
accept both. An `iter fn`'s generated struct views its parameters the same
way (its roots are the parameters it walks), so nothing is copied when the
iterator is made; an `iter fn` that wants a snapshot writes `copy(...)` in
a `state` initializer. [Iterators](Iterators.md) has the whole protocol.

What an iterator hands out is a place whenever the source's element type
is writable, so a walk may write through what it finds, however many
adaptors stand between the source and the loop:

```salvo
for p in taking(filtering(iter(squad), (q) -> q.hp < 5), 3) {   // p: Mut Player in squad
    p.hp = 10                                                   // heals the first three weak players in squad
}
```

The functions that consume iterators are written so, generically:
[Iterating generically](#iterating-generically).

### A view of a temporary

A view's root must outlive it, so binding, returning or storing a view of a
temporary is an error: `let p = iter(List(1, 2))` dies at the end of its
statement (the diagnostic says to `let` the list first). *Using* one within
the statement is fine (`map(iter(List(1, 2)), f)`, `for x in iter(List(1, 2))`):
the temporary lives that long on both backends.

A pick, a branch or a block is a temporary only where one of the values it
can give is. So `let it = iter(b.items ?: b.all)` binds a view of `b`, since
both values are fields of `b`. `let it = iter(b.items ?: List<Int>())` is
refused, because the view may be of the empty list. A block whose value is
read off a local the block declares gives a temporary, since the local dies
when the block ends:

```salvo
struct Box { items: List<Int>?, all: List<Int> }

fn total(n: Int) -> Int {
    let sum = 0
    for m in {
        let c = Box { items: None, all: List<Int>(n, n + 1) }
        c.all
    } {
        sum = sum + m
    }
    return sum
}
```

The `for` walks the block's list as it would walk `List<Int>(n, n + 1)`.

### A capturing lambda is a view

A lambda's body can hand out projections rooted in a *capture*:
`map(indices, (i) -> (get(all, i) ?: unreachable!()))` returns elements of
`all`, and no function type can say so (a fn type's roots name its
parameters, and captures have no name). So the closure itself carries the
fact: it holds a borrow of every non-Copy variable it reads from the
enclosing scope, exactly as a struct holds its projection fields. Binding
the lambda links it to those variables, a call result built from the
lambda is linked through it, and moving or mutating a captured variable
poisons the closure, the same discipline every view lives under.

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
    deque: Mut Deque<T> in d,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn size<T>(w: Window<T>(?d)) -> Int { return w.len }

fn get<T>(w: Window<T>(?d), i: Idx(w) Int) -> T in w {
    let slot = (w.deque.head + w.from + i) % size(w.deque.items)
    return w.deque.items[slot]        // a place in w, so in d
}

let q = Mut Deque(…)                  // a Deque<Mut Player>
let back = window(q, 5, 3)            // back: Window<Mut Player>(q)
let i = 0
if i is Idx(back) {
    let p = get(back, i)              // Mut Player in q: a place in q
    p.hp = 7                          // writes q's element
}
add_last(q, Mut Player { name: "Cy", hp: 3 })   // poisons `back`: q changed shape
```

The rules a view follows are the ones a single writable projection follows,
applied to the whole value:

- **It names its root.** A struct with a writable projection field declares
  the root in its parentheses, and every use of the type names it: a
  parameter by another parameter or a slot (`w: Window<T>(?d)`), a result
  by a parameter (`-> Window<T>(d)`), a local by inference or a written,
  checked type.
- **It lends its root.** While a `Window<T>(q)` lives, `q` is lent to it: a
  shape change to `q` poisons the window, and writing through the window
  poisons other projections into `q` that might overlap it. A struct that
  holds a view is a view of the same root, by the same rule.
- **Its locators chain.** `get(w, i)` answers a place in `w`, which is a
  place in `d`; the caller sees it collapsed, rooted at `q`.
- **Two views might overlap.** The compiler assumes they do until the
  program proves otherwise, and the proof is yours to define: a view type
  that is to be proven apart declares its own `disjoint`, which `Disjoint`
  then finds. Without one, `right is Disjoint(left)` is an error, since the
  compiler's own tests (element identity, array ranges) say nothing about
  what a window looks at. The proof lets the two be used in **separate
  calls**; one call takes both only through parameters anchored in their
  root, by a root parameter or one slot
  ([Parameters that share a root](#parameters-that-share-a-root)).
  For a window the author writes:

```salvo
fn disjoint<T>(a: Window<T>(?d), b: Window<T>(?d)) -> Bool {    // what `Disjoint` tests for windows
    return a.from + a.len <= b.from || b.from + b.len <= a.from
}

let left = window(q, 0, 4)
let right = window(q, 4, 4)
if right is Disjoint(left) {
    fill(left, 0)
    fill(right, 1)                    // both, one call each
}
```

Two views of one root meet in one call only when the callee says they may:
it declares them anchored in a parameter taking the root, or typed with one
slot, and its body may then write through either, overlapping or not. A
call handing two such views to independent parameters is refused when
either can write the root, even when `Disjoint` has proven them apart,
since the callee could not know they share a root. Two views that only read
may share a root freely, and a call that stores them (`List(a, b)`) is not
writing through them.

```salvo
struct Run<T>(a) { items: Mut Array<T> in a }

fn run_of<T>(xs: Mut Array<T>, from: Int, to: Int) -> Run<T>(xs) {
    return Run { items: xs[from..to] }
}

fn swap_runs(a: Run<Int>(?x), b: Run<Int>(?y)) -> None {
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

One view may also have two root slots given **one root**: a
`Pair<Mut Array<Int>, Mut Array<Int>>(xs, xs)` whose fields are two runs of
`xs`. Its two fields are then two writable projections into one root, and
they follow the rule for two at one call: where the view is given to a call
that writes through it, the projections in its two slots must be proven
apart, by `Disjoint` (for slices, the compiler's array-range test). A claim
proven between two names carries into the fields a struct literal builds
from them:

```salvo
let first = xs[0..2]
let second = xs[2..4]
if second is Disjoint(first) {
    bump_both(Pair { first: first, second: second })    // fine: proven apart
}
bump_both(Pair { first: xs[0..3], second: xs[2..4] })   // error: two slots over `xs`, not proven apart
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

## Projections and generics

A function's type variable **binds any type**: an owned value, a
projection, a view such as an iterator over a list, a mixed value, or a
struct holding projections. A generic body never reads through a `T` (it
knows nothing about it), so it does not need to know where a `T` lives: it
stores, moves, returns and passes `T` values, and the caller, which knows
the type, knows the roots. std's generic functions are written with bare
type variables, as [`map`](../../lib/std/core/seq.sv#fn-map) and
[`filter`](../../lib/std/core/seq.sv#fn-filter) over a list are:

```salvo
fn map<T, U, [E]>(list: List<T>, f: (T) [E] -> U) -> Mut List<U>
fn filter<T, [E]>(list: List<T>, keep: (T) [E] -> Bool) -> Mut List<T in list>

let hurt = filter(squad, (p) -> p.hp < 5)    // T := Mut Player: Mut List<Mut Player in squad>
let hps = map(hurt, (p) -> p.hp)             // T := Mut Player in squad: Mut List<Int>
let weak = filter(hurt, (p) -> p.hp < 2)     // Mut List<Mut Player in squad>
let views = map(hurt, (p) -> p)              // U := Player in squad: views of squad's elements
```

`filter(hurt, …)` answers `T in hurt` with `T` a place in `squad`, a
chain that collapses to the place
([Chains](#chains-a-projection-of-a-projection)), so `weak` holds places
in `squad`, as `hurt` does. A callback's result binds its variable as any
argument does: `views` collects what the lambda answers, read-only views
of `squad`'s elements (a callback over `(T)` is lent its element
read-only, below). This is generics in the Rust sense, `fn map<T, U>(xs:
&[T], …)` instantiated at `T = &mut Player`, with no lifetime to write.

A projection and its type stay **different types**: a `Mut List<T>` bound
to `Str` refuses a `Str in xs` element (`copy` it), and one bound to
`Str in xs` refuses an owned one. What a generic answers over a
projection is a view of the projection's roots: a change to `squad` ends a
list `filter(hurt, …)` answered, as it ends `hurt`. And a function that
may answer a closure (`later<T>(x: T, ?to_str) -> () -> Str`), or store
one in a writable argument, answers a view of what it was given, since
the closure may read it:

```salvo
fn later<T>(x: T, ?to_str: (v: T) -> Str) -> () -> Str => x {
    return () -> to_str(x)
}

let show = later(get(xs, 0) ?: unreachable!())    // a view of xs
println(show())                                   // fine
remove_first(xs)
println(show())                                   // error: `show` shares xs's fate, and xs changed
```

### A projection at a plain `x: T`

A projection given to a plain parameter `x: T` binds `T` to the
projection, as any argument binds its type, unless something else binds
`T` to an owned type: an occurrence that is not a plain parameter (`list:
Mut List<T>`, `T?`, a callback's parameter), or a value of no place given
at another plain `T` (a literal, a call's result). Then the projection is
lent for the call, and `T` is the projected type: `same(get(xs, 0) ?: "",
"a")` compares two `Str`s, and `add(owned, get(xs, 0) ?: "")` into a `Mut
List<Str>` gives a projection away, which is refused (`copy` it). At a
parameter the function keeps, the projection is read: a writable place
given there binds a read-only borrow of it. A borrowed union's place (`(Str
| Int) in xs`) is lent its element, and a place
holding a copyable scalar (an `Int` variable) counts as a value of no
place, since it stands for its value.

Otherwise the plain occurrences of `T` **join**, as two arguments at one
type variable always do, and an owned variable given beside a projection
there stands for its place, as at a slot ([Implicit root
slots](#implicit-root-slots)):

```salvo
fn pick<T>(a: T, b: T, first: Bool) -> T => !a, !b {
    if first {
        return a
    }
    return b
}

let p = get(squad, 0) ?: return
let d = Mut Player { name: "Dee", hp: 4 }
let w = pick(p, d, false)          // Player in (squad | d): a borrow in squad or in d
```

`d` is lent, not moved, and the result is a view of both roots. Given two
owned values, `T` is their owned type, as in any language with generics.

A read-only container binding `T` joins the same way: its elements may be
read as a projection naming more roots than theirs (`List<Mut Player in squad>` is read as a `List<Mut Player in (squad | bench)>`), so a
plain `T` given a projection in another root joins the two, and `T` means
the same at every occurrence:

```salvo
fn either<T>(list: List<T>, d: T) -> T in d => list, d {
    return d
}

let hurt = filter(squad, (q) -> q.hp < 5)
let b = get(bench, 0) ?: return
let in_hurt = contains(hurt, b, eq = (x, y) -> x.name == y.name)   // T := Mut Player in (squad | bench)
let e = either(hurt, b)            // Mut Player in (squad | bench): read, never written through
```

A writable container's elements are exactly its element type, so there
`T` does not widen: `add(hurt, b)` is refused, `b` being no place in
`squad` ([The root at a call](#the-root-at-a-call)).

### Callbacks and implicits over projections

A callback over `T` is built where `T` is concrete, at the call, so it
reads through a projection like any code that has one:

- `(x: T)` is handed `T` **as it is**: `map(hurt, (p) -> p.hp)` reads a
  place, and a lambda there may write through it (`count(hurt, (p) -> { p.hp
  = 1; return true })` writes `squad`'s elements). A projection into
  several roots is read only.
- `(x: Mut T)` is handed a **writable** place: std's
  [each_mut](../../lib/std/core/seq.sv#fn-each_mut) writes through what a
  walk finds (`each_mut(iter(hurt), (p) -> { p.hp = 10 })` writes
  `squad`'s elements). It fits only where the elements are writable, so
  over a `List<Player>` it is refused (see [Function types and
  callbacks](#function-types-and-callbacks)).

An **implicit** over `T`, such as `?eq`, `?to_str` or the `?Ordered<T>`
bundle, resolves to the *element's* function, which is lent the values: at
`T := Mut Player in squad`, `contains(hurt, p)` finds `eq(a: Player, b:
Player)`, `to_str(hurt)` prints with `to_str(p: Player)`, and `sort(hurt)`
orders with `cmp(a: Player, b: Player)`. Nothing about `Player` needs to
know that its values are sometimes places.

A **mixed value** compares as the value it holds, whichever arm holds it:
a view of `"#3"` equals an owned `"#3"`, through `==`, `eq`, `contains` or
a generic function's `?eq` alike ([Owned values in a projection's
place](#owned-values-in-a-projections-place)).

[`copy`](../../lib/std/core/basic.sv#fn-copy) is the one std function
whose parameter is written with a slot, `copy<T>(value: T in ?root) ->
T`. A slot pattern takes **one level** off what it is given: against
`Str in xs` it binds `root := xs` and `T := Str`, so `copy` answers an
owned `Str`; against an owned value, `root := None` and `T` is the value's
type. A bare `x: T` takes nothing off.

### What still refuses a projection

Three things refuse a projection at a type variable, in a generic
function or not:

- **a reply**: nothing sends a projection to an actor, through a generic
  either (`answer<T>(out: Reply<T>, x: T)` given one is refused);
- **a writable key**: a set or a map never holds keys a write could
  change, so its key's type variable says `!canbe Mut` (`Set<T !canbe
  Mut>`) and a writable place is refused there. A read-only projection is
  a key, and a change to its root ends the set, as it ends any view;
- **a handler**: a handler's type arguments never reach the caller's
  places (`use Keep<Str in xs>()` is refused; pass `copy(…)`), since
  its state lives for the whole `use`. Inside a generic body, `use
  Keep<T>()` is fine: the `use` ends before the call returns.

The Rust backend does not render every such call yet. It refuses, for
now, a call binding a type variable with no slot over it to a projection
or a type with roots where the function may keep a fn value over it (in
its result, or in a consumed or `Mut` parameter), may keep a closure over
an argument it consumes, joins an owned place with a projection (`pick`
above), or is given a fn value that captures a container beside another
use of it, and a few shapes it does not render yet; the Kotlin backend
runs them.

### Type variables and roots

A type's **roots** are every root named anywhere in it:
`Mut List<Mut Player in squad>` has the root `squad`,
`ListIter<Mut Player in squad>(hurt)` has `hurt` and `squad`, and
`List<Player>` and a `RangeIter` have none. A type variable binds a type
with roots as it binds any type:

```salvo
fn sum<It>(it: Mut It, ?Next<It, Int>) -> Int     // It: any iterator over Ints

sum(range(1, 4))      // fine: a RangeIter views nothing
sum(iter(scores))     // fine: It := ListIter<Int>(scores)
```

So most signatures write no roots at all. A signature writes them only
where they change what a caller may do, which is in three cases.

1. **It keeps a fn value over a source past the call**, and the caller may
   write the source's root meanwhile. std's lazy adaptors
   ([filtering](../../lib/std/core/seq.sv#fn-filtering),
   [mapping](../../lib/std/core/seq.sv#fn-mapping), `taking`,
   `taking_while`, `skipping`, `skipping_while`) each keep the source's
   `next` and, most of them, a callback over its elements. Their structs
   declare the source's two roots, the iterator's own apart from its
   elements', and the functions that make them name the roots with slots
   ([Iterating generically](#iterating-generically) shows `Filtering`).
2. **Two arguments of one call reach one root and one of them writes it**:
   [each_mut](../../lib/std/core/seq.sv#fn-each_mut)'s walk and its
   callback reach the same elements, and the callback writes them, so
   `each_mut` names the walk's roots and its elements' with slots:
   ```salvo
   fn each_mut<It canbe linear, T, [E]>(
       it: Mut It(?i),
       f: (x: Mut T) [E] -> None,
       ?Next<It, Mut T in ?e, [E]>
   ) [E] -> None
   ```
   Written without them the program still checks, but the walk and the
   callback each reach the list on their own, and the Rust backend cannot
   hand both the one list (it refuses the call; the Kotlin backend runs
   it).
3. **It takes one level off** a projection: `copy` (above).

A parameter's place in a result needs no slot: it is the parameter's own
root (`get<T>(list: List<T>, index: Idx(list) Int) -> T in list`, a
place in `list`). Nor do the keyed containers write slots, though they
keep `?hash` and `?eq` for their whole life: a set of read-only views is a
view of their root like any container of projections, so a change to the
root ends it, which hashing needs anyway. And `update(list: List<Mut T>, index, f:
(elem: Mut T) -> None)` writes none: over a list of places it hands `f` a
position in the list, and positions do not borrow their root, so `f`
capturing that root shares nothing with it.

Everything else is written with bare type variables: `map`, `filter`,
`to_list`, `get`, `first`, `contains`, `sort`, `eq`, `hash`, `to_str`.
**A slot is never inferred**: the written signature is what every caller
is checked against.

A slot is written `It(?i)` on a type variable that binds a view (`?i`
binds the type's own roots, `None` when it has none) and `T in ?e` on an
element (`?e` binds the element's root), at every occurrence in the
signature. The implicit group names `It` bare: the variable is already
bound there, with its roots.

### Held and handed roots

A value's type names the roots it reaches, and each of them is **held** or
**handed**.

- A **handed** root is a slot of a signature (`?e` in `T in ?e`, `?l`
  in `ListIter<T>(?l)`) or a struct's declared root (`Filtering<It, T,
  [E]>(i, e)`). The holder takes it **per call**: a function with a slot
  is given the root at each call, and a struct's member functions take its
  declared roots at each call (`next(t: Mut Filtering<It, T, [E]>(?i,
  ?e))`), as `ListIter`'s `next` takes its list. Between calls nothing is
  held, so a write to the root between calls ends only what the position
  rules say it ends (a shape change, not a field write).
- A **held** root is every other root the value reaches. A fn value holds
  every place it captures by name ([A capturing lambda is a
  view](#a-capturing-lambda-is-a-view)) and every root its type names (its
  parameters' and its result's), and a struct holds what its fields and
  type arguments hold. A held root makes the holder a **view** of it: reads
  share, and a write to the root while the holder is live ends the holder,
  so its next use is refused. A write through a handle counts: the
  position rules' exceptions (a loop walking the place, a list of positions)
  do not spare a holder of a fn value.

This is why an adaptor declares its roots. A `Filtering` built over
`iter(squad)` keeps the source's `next` and its `keep` callback, both over
`squad`'s elements; were those roots held, the write in the loop below
would end the adaptor before its second step. Handed, the loop writes
through what it finds and the adaptor stands:

```salvo
for p in filtering(iter(squad), (q) -> q.hp < 5) {
    p.hp = 10                  // writes squad; the adaptor is handed squad at its next step
}
```

An adaptor of your own that declares no roots holds them: it reads as
`filtering` does, and the same write ends it before its next step.

[mapping](../../lib/std/core/seq.sv#fn-mapping) puts what its callback
answers in a root of its own, `u`: `Mapping<It, T, U, [E]>(i, e, u)`, its
`f` written `(x: T in e) [E] -> U in u`. A callback answering the
source's places (the identity mapping) binds `u` to the elements' root,
so the adaptor is handed it per step and the loop writes through what it
finds, as over `filtering`:

```salvo
for p in mapping(iter(squad), (q) -> q) {
    p.hp = 2                   // writes squad; the adaptor stands
}
let m = mapping(iter(squad), (q) -> q.hp)   // Mut Mapping<…, Mut Player, Int, []>(squad, squad, None)
```

A callback answering a scalar or a value of its own binds `u` to `None`, a
root that holds no place, and the loop owns each element it is handed.

A fn type puts a root on a **parameter** the same way: `keep: (x: T in ?e) [E] -> Bool` is handed the elements' root by the enclosing signature,
and a lambda passed there (`(q) -> q.hp < 5`) is typed from the expected
fn type and writes nothing. A lambda reaching a place **by name** holds
it.

A container holds what a fn value stored into it holds, from the call that
stored it, and so does a struct stored through a field (`stash(x,
holder.thunks)`): the thunks in `fs` below hold `xs`, so calling them after
`remove_first(xs)` is refused, as calling the lambda through a local would
be:

```salvo
let fs = Mut List<() -> Str>()
let xs = Mut List("a", "b")
add(fs, () -> copy(get(xs, 0) ?: "none"))
remove_first(xs)
for f in fs {
    println(f())               // refused: `fs` holds `xs`, which was written
}
```

A `use` holds what its handler holds: what its constructor arguments hold,
and what was given to a member that consumes its argument (`fn keep(t: () ->
Str) => !t`), directly or through a function the handler is passed to. `use H(() -> copy(get(xs,
0) ?: "none"))`, then `remove_first(xs)`, then a call of one of the
effect's members is refused.

Holding is also what keeps two arguments of one call apart. A function
that hands one root to two parameters, one of which writes it, needs a
slot to say so; without one, the callback holds the root by its type:

```salvo
fn my_each_mut<It, T>(it: Mut It, f: (x: Mut T) -> None, ?Next<It, Mut T>) -> None => it: Mut, f {
    for x in it { f(x) }
}

my_each_mut(iter(squad), (p) -> { p.hp = 2 })   // refused: `f` holds `squad` writably beside the walk
each_mut(iter(squad), (p) -> { p.hp = 2 })      // std's: `It(?i)` and `?Next<It, Mut T in ?e>` hand `squad` to `f`
```

The same goes for a lambda that writes a place it reaches by name beside
another argument reading that place (`walk(iter(squad), () -> { h.hp = 3
})`, with `h` an element of `squad`), and for a callback that reads a list
whose elements the call writes (`each_mut(squad, (p) -> { p.hp =
size(squad) })` over a `list: List<Mut T>`). A list of positions beside a
writing callback borrows nothing, so `each_mut(hurt, (p) -> { p.hp = 10
})` over a list of `squad`'s places is fine.

### Iterating generically

`Next` is declared over plain type variables, and says nothing about
roots:

```salvo
fns Next<It, T, [E]> {
    fn next(it: Mut It) [E] -> T?
}
```

A function that consumes an iterator binds its type variables from the
group: `It` to the iterator's type, roots included, and `T` to what its
`next` answers, a place included. std's consumers write no roots:

```salvo
fn map<It canbe linear, T, U, [E]>(it: Mut It, f: (T) [E] -> U, ?Next<It, T, [E]>) -> Mut List<U>
fn filter<It canbe linear, T, [E]>(it: Mut It, keep: (T) [E] -> Bool, ?Next<It, T, [E]>) -> Mut List<T>
fn to_list<It canbe linear, T, [E]>(it: Mut It, ?Next<It, T, [E]>) -> Mut List<T>
```

The element's type is matched after its chain collapses
([Chains](#chains-a-projection-of-a-projection)). `iter(squad)`'s `next`
answers `Mut Player in squad`; `iter(hurt)`'s answers `Mut Player in squad & hurt`, which collapses to `Mut Player in squad`. So
`filter(iter(hurt), (p) -> p.hp < 5)` answers a `Mut List<Mut
Player in squad>`, which a change to `hurt` does not poison: its elements are
places in `squad`, wherever the walk found them. An iterator may also
have roots and emit owned values: a lazy mapping iterator over `squad`
views `squad` and answers `Int`s, so `filter(mapping(iter(squad), (p) ->
p.hp), (n) -> n > 3)` is a `Mut List<Int>` that depends on nothing.

Writing through the elements is [each_mut](../../lib/std/core/seq.sv#fn-each_mut)'s
(its signature is above, the second case of [Type variables and
roots](#type-variables-and-roots)):

```salvo
each_mut(iter(squad), (p) -> { p.hp = 10 })                    // writes squad's elements
each_mut(filtering(iter(squad), (p) -> p.hp < 5), (p) -> { p.hp = 10 })   // only the weak ones
each_mut(iter(fixed), (p) -> { p.hp = 10 })                    // error: `fixed`'s elements are not `Mut`
```

A lazy **adaptor** keeps fn values over its source past the call that
makes it (the source's `next`, and a callback over its elements), so its
struct declares the source's two roots, the iterator's own apart from its
elements', and is handed them at each call of its members, as `ListIter`'s
`next` is handed its list. A field may be typed with a type variable and
one of the struct's roots, `It(i)`, and a fn field may project a declared
root:

```salvo
struct Filtering<It canbe linear, T, [E]>(i, e) : Next<self, T in e, [E]> canbe Mut {
    src: It(i)
    step: (s: Mut It(i)) [E] -> (T in e)?
    keep: (x: T in e) [E] -> Bool
}
fn filtering<It canbe linear, T, [E]>(it: It(?i), keep: (x: T in ?e) [E] -> Bool, ?Next<It, T in ?e, [E]>)
    [] -> Mut Filtering<It, T, [E]>(?i, ?e) => !it, !keep

let hurt = filter(squad, (p) -> p.hp < 5)
let f = filtering(iter(hurt), (p) -> p.hp > 1)     // Mut Filtering<…, Mut Player, []>(hurt, squad)
for p in f {
    p.hp = 10                                       // writes squad; the adaptor stands
}
```

The two roots are apart so that `filtering(iter(hurt), …)` keeps `hurt`
(the walk's) and `squad` (the elements') as two roots rather than one, and
the slot pattern `T in ?e` takes the elements' one level off, so `T` is
`Mut Player`. The adaptor is handed its elements' root rather than holding
it, so a write through an element between steps leaves it standing. It
holds its source iterator, so a change to the source's shape poisons it,
as it poisons the iterator: inside a loop over it, that is the loop's
error.

A **source**, a container that mints iterators, is matched the same way,
through the `Iter` group, and a function over any source needs no roots
either:

```salvo
fn total<C, It, T>(c: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => c, f {
    let sum = 0
    for x in c { sum = sum + f(x) }      // mints with `iter`, drives with `next`
    return sum
}

total(squad, (p) -> p.hp)       // It := ListIter<Mut Player>(squad), T := Mut Player in squad
total(hurt, (p) -> p.hp)        // T := Mut Player in squad
total(names, (n) -> size(n))    // T := Str in names
```

The body mints its walk from `c` and from nothing else: it names `c` only
as a `for`'s subject (or in `iter(c)`) and keeps it, and its signature has
no other way to a `C`. std's instances say what such a walk is: `List<T> :
Iter<self, ListIter<T>(self), T in self>`. So the call binds the walk
to the place given for `c` and the elements to places in it, with no roots
written. A source the call makes on the spot (`total(List(1, 2), …)`) is
a place of its own, for the call.

A type variable has one type in the whole signature, the join of what its
occurrences bind, so a function taking two sources walks places in both:

```salvo
fn both<C, It, T>(a: C, b: C, f: (x: T) -> Int, ?Iter<C, It, T>) -> Int => a, b, f {
    let sum = 0
    for x in a { sum = sum + f(x) }
    for y in b { sum = sum + f(y) }
    return sum
}

both(squad, bench, (p) -> p.hp)   // It := ListIter<Mut Player>(squad | bench), T := Mut Player in (squad | bench)
```

A projection into several roots can be read, not written through, as
anywhere else. A body that walks only a `copy(c)` hands out elements in a
place the call made for itself: they live for the call, and a callback may
write them, since nothing of the caller's is. A body that uses its source
otherwise (hands it on, captures it, or does not say it keeps it) may walk
the argument as given, so its elements are in the join of the argument's
roots and the call's own place, and a writing callback over them is
refused as sharing the argument.

Writing the elements is the second case of [Type variables and
roots](#type-variables-and-roots): the source and a writing callback reach
one root, so the signature writes the slots `each_mut` writes:

```salvo
fn each_in<C, It, T>(c: C(?s), f: (x: Mut T) -> None, ?Iter<C, It, Mut T in ?e>) -> None => c, f {
    for x in c { f(x) }
}

each_in(squad, (p) -> { p.hp = 10 })     // writes squad's elements
each_in(hurt, (p) -> { p.hp = 0 })       // writes the weak ones, in squad
each_in(fixed, (p) -> { p.hp = 10 })     // error: `fixed`'s elements are not `Mut`
```

Without the slots (`c: C`, `?Iter<C, It, T>`), the call is refused: the
callback would hold `squad` writably while `c` lends it for reading.

See [Iterators](Iterators.md) for the protocol itself.

### Bodies over type variables

The body of a generic function is checked once, for every binding of its
type variables, a projection included:

- it may store a `T` where a `T` goes (a `List<T>`, a `T` field, the
  result), pass one to any generic, and take places of the elements of
  its own lists: in a body over `list: List<T>`, `get(list, 0)` and a `for`
  element are `T in list`, places in `list` whatever `T` is, which the
  body may store where its types say (a `Mut List<T in list>`) and
  answer under a result that names `list` (`largest`, in
  [Chains](#chains-a-projection-of-a-projection));
- it may not bind an element as a `T` with the list's link read off (when
  `T` is an owned type that would copy the element; [Getting a value
  out](#getting-a-value-out-of-a-projection)), nor send a `T` to an actor,
  which a projection could not survive;
- it never writes through a `T` itself (nothing says what a `T` has), but
  it may hand an element to an `(x: Mut T)` callback, which writes the
  caller's root when `T` is a place.

What the caller gets is decided by `T` at the call: a `T in list` the
body answers is a writable place exactly when `T` is a `Mut` type there
(`get(squad, 0)`, or `filter(squad, …)`'s elements), and a read-only
borrow otherwise.

`canbe linear` is the one opt-in left on a type parameter. A body never
consumes an element of a list it walks (a `for` element is a place in the
list), and with `T canbe linear` the element may also be a linear owned
value, so the body is checked under that assumption too: it may neither
drop an element nor send or store one past its list. std's
[reverse](../../lib/std/core/list.sv#fn-reverse),
[remove_at](../../lib/std/core/list.sv#fn-remove_at) and `add` say
`T canbe linear`: they move elements within the list or out of it and drop
none.

## Platform functions

A `platform fn` is declared in Salvo and implemented by host code, one body
per backend, and a `platform handler` implements an effect's members the
same way (see [Backends](Backends.md#platform-functions)). Salvo cannot see
what host code does, so it reads a platform function **as it would read a
Salvo function of the same signature, and trusts the host** to do what the
signature says. The rules are the same for the standard library's
platform functions and for yours, and for the members of a platform
handler, which are host code too.

**Plain parameters are materialized.** The host receives the value, on Rust
as a `&T` or `&mut T` and on Kotlin as the object, whether the caller passed
an owned value or a projection.

**A type parameter binds places as it binds values.** A host function over
`List<T>` may store, move, clone, return and drop its elements, and a
callback over `T` sees each element as the Salvo lambda expects it. So the
elements may be owned values or places alike, as `T` binds either, and an
element the host answers is a place where the caller gave places:

```salvo
platform fn heaviest<T>(xs: List<T>, weight: (x: T) -> Int) [] -> T? => xs, weight

let hurt = filter(squad, (f) -> f.hp < 5)
let h = heaviest(hurt, (f) -> f.hp) ?: return
h.hp = 77                                       // writes the element in squad
```

The host is written once, as over owned values. On Rust the backend hands
it what it would hand a Salvo function with this signature: positions into
`squad`, with each callback built where the call is written so that it
reads the element at its position. The answered position is a place in
`squad`:

```rust
// host code: what the stub `salvo platform generate` writes looks like this
pub fn heaviest<T: Clone>(xs: &Vec<T>, weight: &mut dyn FnMut(&T) -> i32) -> Option<T>
```

So std's [sort](../../lib/std/core/list.sv#fn-sort), a Salvo function over
the host's `sort_by`, sorts places as it sorts values: `sort(hurt)` is a
list of places in `squad`, in order. A slot written in a host signature
(`xs: List<T in ?root>`) is read as in a Salvo function too: on Rust
the host is also given the group's root, last, and reads an element
through it.

**A host locator answers a place.** A platform function answering
`Mut X in c`, or `T in c` over a type parameter, is a locator, as a
Salvo function with that result is, and a write through what it answers
lands in `c`. `c` may be a list, a map or a struct of your own. The host
answers the place in the form the backend uses: on Rust an index into a
list, a map entry's slot, or a value of a generated enum naming the field
path the element is reached by (`Captain`, `Bench(i)` for a `Team` with a
`captain` and a `bench`); on Kotlin the element itself. The standard
library's own locators, a list's and a map's `get` among them, are
platform functions read by the same rule, their hosts answering the same
forms. A platform function answering a read-only projection of a concrete
type (`-> Str in b`) answers a borrow.

```salvo
struct Team canbe Mut { captain: Mut Fighter, bench: Mut List<Mut Fighter> }

platform fn best(t: Team, i: Int) [] -> Mut Fighter in t => t, i
```

A projection rooted in a value of a type parameter (`-> Mut T in c`
with `c: C`) is an error at the declaration: no backend knows where an
element sits inside a type it cannot see.

**Projections of a concrete element type** (`xs: List<Player in ?r>`)
are accepted as in a Salvo function. The Rust backend does not yet hand
them to host code, since the host would see borrows from an owned list and
positions from a list of places, and reports it at the declaration; a
generic host with a callback (`platform fn total<T>(xs: List<T>, f: (x: T)
-> Int)`) runs on both backends.

**Host authors must not use an element's own equality, hashing or
printing.** An opaque element may be a position on Rust, whose `==`, hash
and `Debug` are a number's. Compare, hash and print elements through the
callbacks and implicits the signature declares.

**An effect's member is host code at every call when any `platform handler`
implements the effect**, since the call cannot know which handler serves
it, and the rules above apply to the member's signature.

`salvo platform generate` writes the host stub to match the declared
types, in the shape the backend calls. It never overwrites a host file.

## What the backends do

Nothing on this page depends on the backend, but it helps to know what each
writes. Every program on this page prints the same on both.

**Kotlin** has object references, so a projection of a struct or a
collection is the object itself, and reading or writing through it is
ordinary field access. A projection is only ever written through when it
projects a struct or a container, since a scalar has no `Mut` (a scalar is
written by writing the struct or buffer that holds it), so every projection
Kotlin needs is an object identity. A root slot needs nothing: an owned
element and a projection are both the element reference. A slice is the
array or list with a start and an end. Where one call takes two writable
projections that a `Disjoint` claim let through, Kotlin checks at the call
that they are two places, so a wrong `disjoint` stops the program as it
does on Rust. A mixed value (`Str in (xs | None)`) is the value itself, as
any projection is.

**Rust** has borrows, and a read-only projection with one root is a
borrow: a `Str in xs` is a `&str` (an optional or union one
`Option<&T>`, a union's arm `&T`), a `List<Str in xs>` is a
`Vec<&str>`, a read-only parameter is `&T`, and a read-only view struct
outside generic code carries a lifetime (`Enumerated<'s, T>`) that a lent
parameter ties where elision cannot. An iterator is the exception, below.
A mixed value, `Str in (xs | None)`, is a `std::borrow::Cow<'_, str>`:
borrowed where the path gave a view, owned where it gave a value, lent as
the `&str` it holds. A union over the root (`Text(xs)`) is its enum, one arm
a borrow, the other owned. A literal held
by a projection is a `&'static str`, and a named value a slot views is
borrowed where it is.

Writable projections, and values that must stay partly usable after a
change to one of their roots, are **positions** instead: the index of
each element in its root (or a constant), looked up again at each read. A
projection into several roots (`T in (a | b)`) is only ever read, so it
is a borrow.

**Generic code takes the roots it needs as hidden parameters.** A function
written over a slot is emitted once, generic over how its elements are
held: an owned element, a borrow and a position are all a Rust `T`, and the
function takes one hidden root for each group of slots whose values its
body holds. Slots that lie within one another, as an iterator's `?e` lies
within its `?i`, are one group. The caller passes the root the positions
are in, or `()` when the values hold none, so the same function serves a
list of owned values and a list of places. For `fn names<T>(xs: List<T in
?root>, ?to_str: (T) -> Str) -> Str`:

```rust
// `__r0_` is the hidden root
pub fn names<T: Clone + Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(
    xs: &Vec<T>, to_str: &mut dyn FnMut(&__E0_) -> String, __r0_: &__R0_) -> String

// names(hurt, to_str = (p) -> p.name), abridged: `hurt` holds positions, its root is `squad`
names::<usize, Vec<Player>, Player>(&hurt, &mut |p| p.name.clone(), &squad)
// names(words): owned strings, the root `()`
names::<String, (), _>(&words, …, &())
```

std's sequence functions (`map`, `filter`) write no slot, so a list of
places reaches them as a type variable bound to the places, with callbacks
built at the call instead.

A function over a list rebinds each callback on entry, so the callback
sees the element and the rest of the body is ordinary generic code. An
element is read through `Proj<R, E>`, the runtime's trait for "an element
held in a way only its holder and its root know"; the `()` root is the
one every value is its own element over (`impl<E> Proj<(), E> for E`). A
function that steps an iterator instead hands its root to each callback
and `?Next` it calls, and the closures the caller writes resolve the
positions in the root they are handed:

```rust
pub fn each_mut<It, T, E, __R0_>(e_: &E, it: &mut It, f: &mut dyn FnMut(&E, &mut T, &mut __R0_),
    next: &mut dyn FnMut(&E, &mut It, &__R0_) -> Option<T>, __r0_: &mut __R0_)

// each_mut(iter(squad), (p) -> { p.hp = p.hp + 1 }), abridged: the walk is held apart from squad,
// and each step is made over the root it is handed, answering a position
each_mut(&(), &mut detached_walk, &mut |_, x, root| bump(Path::resolve(&*x, &mut *root)), …, &mut squad)
```

No callback holds the root, so a walk of written places is advanced while
the elements it handed out are in use: a walk only read holds a borrow of
its source, and a walk whose places are written steps through positions
in it, holding no borrow between steps and copying nothing. So `for p in iter(squad) { p.hp = 10 }`, a bound
walk's `next` results, `each_mut`, and the elements of adaptors over such
walks (`for p in filtering(iter(squad), (q) -> q.hp < 5) { p.hp = 10 }`,
`each_mut(taking(…), f)`) all write `squad[i].hp`: each step is handed
`squad` for the step only, so the loop body writes it in between. A call
handed two walks of writable places, and an adaptor over a walk bound
first, are refused on Rust for now; the Kotlin backend runs them.

A slot at a plain lent parameter needs no root. In `pick<T>(a: T in ?r,
b: T in ?r, first: Bool) -> T in ?r`, `T` is the borrow `&Player`
where the call only reads, and the position `usize` where it writes
through the result (`let w = pick(a, b, true); w.hp = 50`).

A type variable with no slot, bound to a projection, is what the caller
holds: `count_all(long)` (`fn count_all<T>(xs: List<T>) -> Int`) over a
list of read-only projections is `count_all::<&str>(&long)`, and
`bump(hurt, (x) -> { x.hp = 1 })` over a list of positions is
`bump::<usize>(&mut hurt, …)`. The function's body
never reads through its `T`, so nothing in it changes. The callbacks are
built at the call instead, where `T` is known, each over the position and
capturing the root (abridged, `&mut |x| { squad[*x].hp = 1 }`), after the call's
other arguments are evaluated. A captured root is a borrow, so a call
whose callee may keep such a callback past the call, or whose callback
writes a root another argument borrows, is refused on Rust; the Kotlin
backend runs it.

A function answering a place of its own `T` in its argument
(`second<T>(xs: List<T>) -> (T in xs)?`) answers it through the runtime
trait `Placed<M>`, the marker spelled at each call: over owned elements
the place is the position in `xs`, and over a list of positions it is the
stored position itself, so `second(hurt)` answers a place in `squad`.

A mixed value given to a generic function (`eq(u, w)` with `u, w: Str in
(xs | None)`) is lent as the `&str` it holds; where the function keeps `T`
in a container, `T` is the `Cow`.

A borrow carries one lifetime for everything it holds, so a value holding
borrows of several roots (a `zip`'s pairs, a `Pair<T, U>(xs, ys)`), or a
mixed value, could not be read after a change to one of its roots, even
where that change leaves the part read alone. So a **local** that the
program reads after such a change is held as positions: a call's pairs
become indices where the call is bound, a mixed pick keeps the index its
lookup found, and reading `p.first` is `xs[i]`.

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
anchored in one root, so Rust passes the root once, `&mut`, and each view
finds its places there; no split is needed, and views that overlap are
fine. Two root slots of one view given one root are proven apart, so Rust
splits the root along them.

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

fn get(a: A, index: Int) -> (Mut Str in a)? {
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
struct Team canbe Mut { coach: Str, roster: List<Mut Player> }
struct League canbe Mut {
    teams: Map<Str, Mut Team>,
    bench: List<Mut Player>
}

fn get(l: League, team: Str, n: Int) [] -> (Mut Player in l)? => l, team, n {
    if n < 0 {
        return get(l.bench, -n - 1)          // .bench[i]
    }
    let t = get(l.teams, team)               // .teams{slot}
    if t is None {
        return None
    }
    let Some team = t
    return get(team.roster, n)               // .teams{slot}.roster[i]
}

let star = get(league, "red", 1) ?: unreachable!()
let sub = get(league, "", -1) ?: unreachable!()
if sub is Disjoint(star) {
    duel(star, sub)
}
```

On Rust `get` answers `Option<__Proj_League__Player_>`, an enum of
`V0(usize, usize)` (a map slot and a roster index) and `V1(usize)` (a bench
index), and `star.hp` reads
`match __h1__ { V0(s, i) => &league.teams[s].roster[i].hp, V1(i) => &league.bench[i].hp }`.

A container that is a type parameter (`in c` with `c: C`) resolves its
path through the runtime's `Path<C, E>` trait, which every concrete
container and element pair implements: `resolve` for a write,
`resolve_ref` for a read, and `resolve_split` for two proven-distinct
projections at once.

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
- **Parameters that share a root** render as the root, borrowed once,
  plus a path per projection:
  `pub fn strike(c: &mut Vec<Player>, __c1_: usize, __c2_: usize)`,
  indexing `c[__c1_]` and `c[__c2_]`. When the two coincide they index the
  same storage, which is what Kotlin does natively. Rust cannot express
  this with references at all: `&mut` has no way to say "these may
  coincide" (E0499). At the call the paths are computed first, so the
  root's `&mut` is the only borrow: `strike(&mut squad, __c1_, __c2_)`, or
  `shuffle(&mut pl.tracks, …)` for a field path. A bound projection given
  to an anchored parameter passes its position.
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
  receives the root alongside (a generic one, as one of its hidden roots),
  the way a function taking two projections into one root does. A list of
  writable projections is a `Vec<usize>` of positions,
  read as `squad[hurt[k]]`, and it travels the same way: into a function,
  inside an optional, through a closure. A view over several
  roots (`Pair<T, U>(a, b)`) takes each root alongside, and a view over a
  field of its root (`Window { deque: o.inner }`) takes that field; given
  to a parameter anchored in that root (`bump_at(o, w)`), it takes the root
  and the path from it to the field, as data, as a locator answers one.
  A function whose returns pick the field at run time (`o.a` or `o.b`, an
  element of an array in `o`) answers a view carrying that path, which the
  caller resolves at its argument. A fn value answering a view over
  several roots maps each of the result's roots to the argument its type
  names.
- **A function with a root slot** is emitted once, generic over how its
  elements are held, taking a hidden root per group of slots, as described
  above. A function with no projection
  type in its signature is emitted as it would be with no projections in
  the program.

Some of these shapes the Rust backend does not render yet, and refuses
with an error where Kotlin runs them: a view whose writable fields over
one root have different types (`struct Both<T>(d) { deque: Mut
Deque<T> in d, items: Mut Array<T> in d }`); a view of a view over several
roots (`fn first_of(p: Pair<Int, Int>(?a, ?b)) -> Run<Int>(p)` returning
`Run { items: p.first }`); a list of unions or optionals of projections
given an owned value; and a struct field holding a list of writable
projections (`items: Mut List<Mut Player in e>`), whose root no
struct carries yet.

The cost is honest: a path is resolved per use, where a `&mut` is free,
and the bounds check is paid unless a claim has removed it. A `get` read
resolves its position once, where it is used (`&squad[__h1__]`).

## What a projection is not, yet

Two shapes follow naturally from "a view of a place" and are planned, not
built:

- **Field sets**: a projection onto several fields of a struct, spelled
  `Mut { str, pos } in p` (the fields `str` and `pos` of `p`, writable), so
  a function may be handed part of a value while the caller keeps working
  on the rest.
- **Arenas**: for a reference that must outlive the flow the compiler can
  see (a struct field, actor state, a message), a standard-library
  `Arena<T>` with `Key<T>` values that answer `None` once stale, checked at
  use time rather than compile time.
