# Comparison, equality and hashing

## Overview

Sorting, `<`, `==` and the keyed collections all rest on three functions:

* `cmp(a, b)` orders two values. It answers a negative number when `a` sorts
  first, zero when the two tie, and a positive number otherwise.
* `eq(a, b)` decides whether two values are equal.
* `hash(value)` digests a value into a `Long`, for a `Set` or a `Map` to
  bucket it by.

Each is an ordinary overloadable function, and that is the whole mechanism:
there is no trait, no interface value, and nothing either backend knows
about. The operators are calls to them: `a < b` is `cmp(a, b) < 0` and
`a == b` is `eq(a, b)`. A type takes part by having the function. Where Rust
has `Ord`, `Eq` and `Hash` traits to implement, and Java has `compareTo`,
`equals` and `hashCode` methods to override, Salvo has a function of the
right name and shape declared for the type.

The basic types, strings, lists and tuples come with theirs. A struct of
your own either asks for the usual field-by-field ones with `by auto`, or
declares its own:

```salvo
struct Point : Ordered<self> by auto, Hashed<self> by auto {
    x: Int,
    y: Int
}

struct Person : Ordered<self> {
    name: Str,
    age: Int
}

// People order by age.
export fn cmp(a: Person, b: Person) [] -> Int => a, b {
    return cmp(a.age, b.age)
}

fn main() [use] -> None {
    use StdConsole()
    let p = Point { x: 1, y: 2 }
    let q = Point { x: 1, y: 3 }
    println("${p < q} ${p == q}")         // true false
    let seen: Mut Set<Point> = Mut Set()
    add(seen, p)
    println("${contains(seen, q)}")       // false
    let ann = Person { name: "ann", age: 30 }
    let bob = Person { name: "bob", age: 25 }
    println("${bob < ann}")               // true
}
```

`: Ordered<self>` and `: Hashed<self>` name **groups** of functions declared
in [`std.core.compare`](../../lib/std/core/compare.sv): a promise, checked
where the type is declared, that the functions exist. `by auto` asks the
standard library to write them.

Because a capability is a function in scope rather than a property of the
type, "orderable" means *an ordering being in scope*. Generic code, which
knows nothing about its type parameter, asks for one in its signature, and
the call site supplies the one for the actual type:

```salvo
fn min_of<T>(a: T, b: T, ?Ordered<T>) -> T => !a, !b {
    if cmp(a, b) <= 0 {
        return a
    }
    return b
}

let smaller = min_of("pear", "apple")   // the call site supplies `cmp`
```

The rest of this page covers the groups, the built-in types' functions,
declaring and stamping them on your own types, what the operators call, and
the containers that hold an ordering or a hash.

## The three groups

The three capabilities are declared exactly this way, in
[`std.core.compare`](../../lib/std/core/compare.sv):

```salvo
fns Ordered<T> { fn cmp(a: T, b: T) -> Int }
fns Eq<T>      { fn eq(a: T, b: T) -> Bool }
fns Hashed<T>  { fn hash(value: T) -> Long
                    fn eq(a: T, b: T) -> Bool }
```

[`Hashed`](../../lib/std/core/compare.sv#fns-hashed) is a **pair**, and says
so: a hash container buckets by `hash` and confirms the bucket hit by `eq`,
so a `hash` without its `eq` is useless and a pair that disagrees is a
container that loses values (see [Hash and equality are one
decision](#hash-and-equality-are-one-decision)).
[`Ordered`](../../lib/std/core/compare.sv#fns-ordered) is deliberately not a
pair. No sorted collection consults equality, since it decides membership by
`cmp`. That is what lets one program hold a `Set<Person>` keyed by every
field beside a heap ranked by age, without either being a lie.

A group that spreads two overlapping capabilities asks for the shared member
once: `?Eq<T>, ?Hashed<T>` brings one `eq`. A spread asks for *every* member
it declares, whether the body uses it or not, so a function that only needs
an ordering writes `?cmp: (T, T) -> Int` rather than a group. How groups and
implicit parameters work in general is [Implicit
parameters](Implicit-Parameters.md).

## The built-in types

The intrinsic types come with theirs: `cmp` and `eq` for `Int`, `Long`,
`Byte`, `Char`, `Bool`, `Str`, `Double` and `Float`, and
[`hash`](../../lib/std/core/compare.sv#fn-hash) for all but the floats:

```salvo
let order = cmp("ab", "b")      // negative: strings compare by code point
let yes = eq(1.5, 1.5)          // true
```

**Floats.** `Double` and `Float` compare by IEEE: `cmp(a, b)` is `-1` when
`a < b`, `1` when `a > b`, and `0` otherwise, so a `NaN` ties with
everything. That is the order a `SortedSet<Double>` keeps, and floats have no
`hash`, so they are no `Set` elements or `Map` keys.

**Where they are declared.** The intrinsic types' `cmp` and `eq` are declared
beside the types: the scalars' in [`std.core.basic`](../../lib/std/core/basic.sv),
`Str`'s in [`std.core.string`](../../lib/std/core/string.sv), and `List`'s
and the tuples' with theirs (see [Tuples and lists](#tuples-and-lists)). The
hashes are in `std.core.compare`, with the groups.

## Declaring them on your own type

A type of your own joins in by declaring the function. A function **declared
on a type** travels with it, and there are two ways to declare one on a
struct: inside its body, or as your file's answer to an obligation it states.

```salvo
struct Person {
    name: Str,
    age: Int

    fn cmp(a: Person, b: Person) -> Int {
        return cmp(a.age, b.age)
    }
}
```

```salvo
struct Person : Ordered<self> { name: Str, age: Int }

fn cmp(a: Person, b: Person) -> Int {
    return cmp(a.age, b.age)
}
```

Both declare `cmp` *on* `Person`, and either way it is an ordinary function:
`cmp(p, q)` and `p.cmp(q)` reach it, and it takes part in overload ranking
like anything else. What attachment adds is that it **travels with the
type**. A module that imports `Person` gets its `cmp` too, so "orderable"
arrives with the type instead of depending on which of its file's names you
happened to import. And an implicit `?cmp` for `Person` finds it wherever
`Person` is used, where it wins as the most specific candidate.

The obligation form is also a check: `: Ordered<self>` says at the
declaration that a matching `cmp` exists, rather than failing at some distant
use.

**Visibility.** A function inside the body takes the struct's own visibility.
Writing `export` on it is an error, because it is contained in the struct. A
*detached* fulfilment is its own declaration, so if the type is exported it
must say `export` too; otherwise the capability would be unreachable in the
modules that can use the type.

**Naming one.** `Person.cmp` names the `cmp` declared in `Person`'s
namespace, at a call and as a value:

```salvo
let by_age = Person.cmp(ada, bob)      // the one declared on the type
let younger = min_of(ada, bob, cmp = Person.cmp)
```

<!-- removed by naming P8a: the `cmp@Person` selector spelling -->

## Stamping them: `by auto`

For the everyday case, comparing the fields in order, you do not write the
bodies at all. `by auto` **stamps** them from the standard library's
compile-time functions:

```salvo
struct Point : Ordered<self> by auto, Hashed<self> by auto { x: Int, y: Int }
```

`by X` on an obligation says where the members come from: `X` is a module
holding a `comptime fn` per member (`auto` is
[`std.core.auto`](../../lib/std/core/auto.sv), nameable without an import
because it is in `std.core`), and each is instantiated at this type. What
comes out is an ordinary function in `Point`'s namespace: `Point.cmp` is its
full name (a bare `cmp(p, q)` reaches it as it reaches any namespaced function),
and it travels with the type. A function of the same name and signature written
beside it (`fn Point.cmp`) is a duplicate. Its body is the per-field comparison you would
have written: lexicographic by field declaration order (so field order is
significant), with `cmp`, `eq` and `hash` walking the same fields, so they
agree by construction.

**Named unions.** The same clause works on a named union, written after the
alias:

```salvo
struct Manual : Ordered<self> by auto, Hashed<self> by auto { note: Str }
struct Imported : Ordered<self> by auto, Hashed<self> by auto { feed: Str, n: Int }
export type Source = Manual | Imported : Ordered<self> by auto, Hashed<self> by auto
```

Arms order by their position as the union is spelled where it is stamped (here,
as declared), and two values in one arm by that arm's own `cmp`, so each arm has
to have one (and an `eq` and a `hash` for `Hashed`). A named union inside it is
one arm, compared by its own `eq`, and `eq` and `hash` tell arms apart by their
type rather than their position. Arms declared with tags are told apart by
the tag: with `type Shape = Circle Int | Square Int : Eq<self> by auto`,
`Circle 1 == Square 1` is `false`, and two `Circle`s compare by `Int`'s `eq`.
A named union is declared in its file, so it can be stamped this way whatever
files its arms come from ([Unions](Unions.md#stamping-at-a-union)). A union
with a row (`type Outcome<T, ...E> = Done T ?| Fail ...E`) takes no clause:
what it compares depends on the members of an instance's row, so you stamp at
the instance, `fn eq(a: Outcome<Int, A | B>, b: Outcome<Int, A | B>) -> Bool
by auto/eq`, where two different members are never equal.

A named union also has a body, after the clause, in which its functions are
declared on it as a struct's are: a hand-written member there meets the
obligation, and so does a single `fn … by auto`, as below.

**One function at a time.** `by` also works on one function, keeping its
full signature, which is how a type mixes stamped and hand-written members.
Suppose `Person` should be equal by all its fields, but hash by its name
alone, which is cheaper and still agrees with that equality, since equal
people have equal names:

```salvo
struct Person : Hashed<self> {
    name: Str,
    age: Int

    fn eq(a: Person, b: Person) -> Bool by auto

    fn hash(value: Person) -> Long => value {
        return hash(value.name)
    }
}
```

`: Hashed<self> by auto` is not what you want here, because it would stamp
the `hash` this type writes by hand. A bare `: Hashed<self>` is still the
promise, checked at the declaration, that a `hash` and an `eq` exist.

**Where errors land.** What a stamped body needs of the type is checked where
the type is declared, and the error lands on the field it is about. A
`Double` field has no `hash`, so `: Hashed<self> by auto` on a struct holding
one reports ``in `hash` from `auto` for `Reading.value: Double`: no matching
overload for `hash(Double)` `` at that field, not at a distant
`Set<Reading>`. A `canbe Mut` struct is **refused** by `std.core.auto`'s
`hash`, because a value that can change while a collection holds it corrupts
the collection; the refusal lands at the clause.

Writing a member by hand *and* stamping it is a duplicate: keep one.

**Nothing is stamped unless you ask.** A struct with no `cmp` cannot be
compared, one with no `to_str` does not interpolate, and being in `std.core`
only means `auto` can be named. So a type says `: ToStr<self> by auto` to
print in its literal's shape. How a `comptime fn` is written, for a
convention of your own, is [Compile-time
functions](Compile-Time-Functions.md).

## Generic code

A *generic* function has to ask, because nothing about an opaque `T` is
knowable. `min_of` from the overview:

```salvo
fn min_of<T>(a: T, b: T, ?Ordered<T>) -> T => !a, !b {
    if cmp(a, b) <= 0 {
        return a
    }
    return b
}

let smaller = min_of("pear", "apple")   // the call site supplies `cmp`
```

The group spread is what makes `cmp(a, b)` legal inside. The call site fills
it with the canonical overload for the type it instantiates, and a function
that forwards to another needing the same capability declares it too: the
colouring implicit parameters already have.

## Operators

`a < b` is `cmp(a, b) < 0`, `a == b` is `eq(a, b)`, `"${x}"` is `to_str(x)`
and `for x in c` is `next(iter(c))`: an operator is the call it names. Two
rules make that predictable: where such a function may be declared, and how
the call is chosen.

### One per type: where an operator is declared

What makes the call *the* type's operator is where such a function may be
declared: **a function with an operator's shape on a type is declared in the
type's own file**, and nowhere else. A second one in another file is an error
at its declaration, whether anything uses it or not:

```salvo
// people.sv
export struct Person { name: Str, age: Int }
export fn cmp(a: Person, b: Person) -> Int { return cmp(a.age, b.age) }

// other.sv
import people/Person
fn cmp(a: Person, b: Person) -> Int { … }   // ERROR: `cmp` on `Person` is
                                            // declared only in people.sv
```

So nothing a module imports, and nothing it declares, can change what `<` or
`==` means on a type: for a concrete type there is exactly one candidate. A
second ordering is not a second `cmp`. It is a function named for what it
does, passed where it is wanted, which is how overriding has always been
spelled:

```salvo
fn by_name(a: Person, b: Person) -> Int { return cmp(a.name, b.name) }

let sorted = sort(people, cmp = by_name)
let byname: Mut SortedSet<Person>(by_name) = Mut SortedSet(cmp = by_name)
```

The shapes are a name, a count of explicit parameters (implicit ones do not
count) and, for three of them, a return type:

| name | explicit parameters | returns | used by |
|---|---|---|---|
| `eq` | 2 | `Bool` | `==`, `!=` |
| `cmp` | 2 | `Int` | `<`, `>`, `<=`, `>=` |
| `plus`, `minus`, `times`, `divide`, `rem`, `pow` | 2 | anything | `+`, `-`, `*`, `/`, `%`, `**` |
| `neg` | 1 | anything | unary `-` |
| `to_str` | 1 | anything | interpolation |
| `iter` | 1 | anything | `for` |
| `next` | 1 | `T?` | `for` |

So a type of your own gets `+` by declaring `plus` in its own file, and `**`
by declaring `pow` there; the arithmetic operators are calls exactly as the
comparisons are (see [Data and types](Data-and-Types.md#arithmetic)).

Anything else is an ordinary function, allowed anywhere: a stepping
`iter(list: List<Str>, step: Int)` takes two parameters, and an effect member
`next(step: Int) -> Int` does not return a step, so neither is an operator.

The type a shape is *on* is its first explicit parameter's, qualifiers
stripped: `eq(a: NonEmpty List<T>, b: List<T>)` is on `List`, and
`pow(p: Person, power: Int)` on `Person`. A few cases follow from that:

* **Several overloads in the type's own file** are fine: the file's author
  chooses the set, and the usual ranking applies among them.
* **Effect members count**, as the functions in scope they are. A `fns`
  group's members do not (they state a shape, they implement nothing), and
  neither does a `comptime fn` template: what it stamps lands on the type,
  and a stamp outside the type's file (`fn eq(a: Person, b: Person) -> Bool
  by auto` in another module) is refused like a written one.
* **The built-in and structural types** have their home in std: the scalars'
  and tuples' and fn types' operators are in `std.core.basic`, `Str`'s in
  `std.core.string`, `List`'s in [`std.core.list`](../../lib/std/core/list.sv),
  arrays' in [`std.core.array`](../../lib/std/core/array.sv), and an `eff[E]`
  handle's in [`std.core.actor`](../../lib/std/core/actor.sv). A program
  gives none of them new operators; it passes a named function instead.
* **A union's home is decided per arm**: an operator on a union is declared
  in a file that defines every arm, `None` aside, and only the optional's
  `eq` and `hash` are std's, in [`std.core.union`](../../lib/std/core/union.sv)
  ([Writing an operator for a union](Unions.md#writing-an-operator-for-a-union)).
* **A type parameter has no home**, so `fn to_str<T>(x: T)`, a catch-all that
  would be every type's text form, is refused.
* **An alias is no home of its own**: `type Shape = Circle | Square` may
  declare `to_str(s: Shape)` in a file because `Circle` and `Square` are
  declared there, and an alias of other files' types (`type StrOrInt = Str |
  Int`) gets no operators. Any other alias names the type it stands for, so
  `type Grid = List<Int>` gives `to_str(g: Grid)` `List`'s home.
* **A test annex is a file of its own**: `person.test.sv` may declare shapes
  for the types it declares, not for `Person`.

`hash`, `default` and `from_str` are not operators: they are filled by name,
like any implicit, and may be declared anywhere.

### What an operator calls

`a == b` is exactly the call `eq(a, b)`, `a != b` is `!eq(a, b)`, and
`a < b` is the call `cmp(a, b)` compared with `0`. The call is chosen the way
the written one would be, with nothing special about the operator:

* **An implicit of the function you are in comes first.** Inside
  `check(a: Str, b: Str, ?eq: (a: Str, b: Str) -> Bool)`, `a == b` goes
  through `?eq`, as `eq(a, b)` does there. That holds on a `Str` or an `Int`
  too, so a caller passing `eq = same_len` gets `same_len`'s answer from the
  operator. This is how generic code compares: `?Ordered<T>` makes `a < b`
  legal at a `T`.
* **Then the declarations in scope, and the members of your effects.** An
  available effect's member `eq` is a candidate like a function; beside a
  function of the same signature the operator is ambiguous, and
  `eq@Same(a, b)` says which.
* **The operands are the arguments as written.** Their qualifiers take part
  in the ranking (`xs == ys` on two `Packed Bag<Int>`s picks an
  `eq(a: Packed Bag<Int>, b: Packed Bag<Int>)` over the generic one), and the
  two sides need not be one type: with `eq(a: Meters, b: Feet)` declared
  (with `Meters`, in its file), `m == f` is that call. With no `eq` taking the
  pair, the operator says so: "no `eq` for `==` on `Meters` and `Feet`".
* **An optional operand is an argument like any other.** `w == maybe` with
  `maybe: Str?` is `eq(w, maybe)`, legal when an `eq` takes a `Str?` there.
  For equality std has one: its `eq` over two optionals of one type (see
  [Optionals](#optionals)), so `"false" == maybe` and `maybe == None` need
  no narrowing. A type of your own may declare others, with the type in its
  file (`eq(a: Word, b: Str?)`). With none, the refusal is the missing call's,
  and it says to narrow the operand first (`is` / `when`) or default it with
  `?:`. The same holds for `<` and for arithmetic: `+` on an `Int?` is
  `plus(Int?, Int)`, and `<` on one `cmp(Int?, Int)`, neither of which std
  declares.

**Before the call.** Two things happen first. Numbers of one class but
different widths are widened: `i < l` with an `Int` and a `Long` compares at
`Long`, as `cmp(to_long(i), l)` would, while `cmp(i, l)` written out is
refused, since a call does not widen a variable. And `x == -1L` on a `Long?`
tests that `x` holds a `Long` before comparing it, so a `None` is simply
unequal.

**Floats.** On floats `<` is std's `cmp`, the host's IEEE comparison (`NaN`
is neither less nor greater, so `NaN <= x` is `false` too), and an implicit
`?cmp` over `Double`s, where one is in reach, is called instead.

**What the backends write.** The backends write the host's own `<` or `==`
when the call is std's built-in `cmp` or `eq` for a scalar, which is what it
means, and the call otherwise.

## Hash values

**A hash value means something within one execution and nowhere else.** Each
backend hashes with its host's own algorithm, so the same value digests
differently on Kotlin and on Rust, deliberately, the way the two backends
generate different random numbers. What holds everywhere is that equal values
hash equal. So a hash is a bucket, not data: do not print it, persist it, or
compare it across runs. A hand-written `hash` combines its parts with
[`mix_hash`](../../lib/std/core/compare.sv#fn-mix_hash), as the structural
ones do.

## A structure that holds an ordering

`sort(list, cmp = …)` picks an ordering per call, which is right for an
algorithm that does its work and hands the result back. A structure that
*stays* ordered (a [heap](../../lib/std/heap.sv#qualifier-heap), a
[`SortedSet`](../../lib/std/core/sorted.sv#type-sortedset), a `Sorted` list)
cannot work that way: building it under one ordering and reading it under
another is a corrupt structure. Such a structure names the ordering it holds
as a **type argument** (`Heap<T>(?cmp) List<T>`), so two built under
different orderings are different types and refuse to mix. That machinery,
slots on a qualifier and the function identities that fill them, is
[Implicit parameters](Implicit-Parameters.md).

### Keyed containers

A keyed container is the same story, and its **constructor asks for the
identity**: [`Set`](../../lib/std/core/set.sv#fn-set) takes `?Hashed<T>`,
`SortedSet` takes `?Ordered<T>`, and the pair that resolved lands in the type
the call answers. So the ordinary case needs nothing:

```salvo
let names: Mut Set<Str> = Mut Set()          // the host's own identity
let people: Mut Set<Person> = Mut Set()      // `Person`'s declared pair
```

A container keyed by *something else* passes it, which is the one way to
choose:

```salvo
fn age_hash(p: Person) -> Long => p { return to_long(p.age) }
fn same_age(a: Person, b: Person) -> Bool => a, b { return a.age == b.age }

// two people of an age are one member here, and the type says so
let byage: Mut Set<Person>(age_hash, same_age) =
    Mut Set(hash = age_hash, eq = same_age)
```

**An annotation agrees; it does not choose.** An annotation that names a pair
has to agree with what the constructor resolved, because what fills the slot
is what the container is actually keyed by. A pair written this way also
makes a type with no `hash` of its own a key: the identity says where
hashing comes from. A slot nobody writes is looked up by name where the type
is written, so a parameter or a field written `Set<Person>` needs a `hash`
and an `eq` for `Person` in reach there, and a `let` annotation, whose slots
its initializer fills, needs nothing.

**An identity names a declaration, not a spelling.** Two modules that each
declare a `by_age` key two different kinds of set, which a function taking
both under one `?cmp` refuses. A set always meets the `by_age` it was built
with, wherever it travels, even a private one, in a file that imports
neither. Where the name alone would not say which, a type prints it with its
module: `Set<Person>(age_hash@people, same_age@people)`.

### Hash and equality are one decision

A hash and an equality are only meaningful **together**: equal values must
hash equally, and a container looks up by the hash first, so a custom
equality beside somebody else's hash would quietly do nothing rather than
fail. `Hashed` says so in its own declaration:

```salvo
fns Hashed<T> => eq with hash {
    fn hash(value: T) -> Long
    fn eq(a: T, b: T) -> Bool
}
```

`=> eq with hash` means the two are one decision, so a call supplies both or
neither. Writing one and leaving the other to be found is an error that names
the fix:

```salvo
// Refused: `eq` is written here, `hash` would be resolved.
let s: Mut Set<Person> = Mut Set(eq = same_age)

// Written out: now the pair is stated rather than assembled.
let s: Mut Set<Person> = Mut Set(hash = age_hash, eq = same_age)
```

A function that *holds* an identity says the same thing by taking the whole
group: `fn collect<T>(x: T, ?Hashed<T>)` forwards both members to whatever it
builds, where taking only `?hash` would leave the equality to be found.
Taking the two as separate implicit parameters instead (`?hash: …, ?eq: …`)
is how a signature opts out of the pairing, since the relation travels with
the group.

### Generic code over keyed containers

A **generic** function builds one the same way, by declaring the capability
and letting the constructor's own slots be filled from it:

```salvo
fn gather<T !canbe Mut>(a: T, b: T, ?Hashed<T>) -> Set<T> => !a, !b {
    let s: Mut Set<T> = Mut Set()
    add(s, a)
    add(s, b)
    return s
}
```

The container is keyed by whatever the caller's `T` brought with it: a
declared pair for a struct that has one, the host's own identity for a
primitive. A function that only *forwards* the capability to a builder needs
to say nothing extra either.

The identity lives in the container's **type**, never in the value: every
operation is handed the `hash` and `eq` (or `cmp`) its call resolved, the way
the functions over a `Heap` take its `?cmp`. So a generic function that looks
something up in a set it was given names the identity in the parameter's
type, and the call fills it from the argument:

```salvo
fn has<T !canbe Mut>(s: Set<T>(?hash, ?eq), e: T) -> Bool => s, e {
    return contains(s, e)
}
```

Written as a plain `Set<T>`, the parameter would ask for the `hash` of a bare
`T`, which nothing can answer.

### Tuples and lists

A keyed container over a **tuple or a list** works the same way. Std declares
`hash`, `eq` and `cmp` for them in Salvo, each taking its parts' own: `eq`
and `cmp` beside the types (the tuples', up to six parts, in
`std.core.basic`, `List`'s in `std.core.list`), the hashes in
`std.core.compare`. So `Mut Set<(Int, Str)>()` is keyed by `(hash, eq)` like
any other set. A **set or a map** is a key the same way: their `hash` and
`eq` ignore order, so `Set(1, 2)` and `Set(2, 1)` are one member of a
`Set<Set<Int>>`.

### A union as a key

A union has no `hash` or `eq` unless it is given one, so `Mut Set<Json |
Str>()` is refused: nothing hashes a `Json | Str`. Give the set an identity of
its own, under names of your own. Written by hand, `over` says which
parts compare and with whose functions, and a named part list keeps the
`hash` and the `eq` on the same parts:

```salvo
over Key = Json | *

fn key_hash(k: Json | Str) -> Long { return hash(k) over Key }
fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false } }

let seen: Mut Set<Json | Str>(key_hash, key_eq) = Mut Set(hash = key_hash, eq = key_eq)
```

Here `Json`'s own `eq` decides between two `Json`s, `Str`'s between two
strings, and a `Json` never equals a `Str`. Stamped instead, each arm
compares with its own function (`Json`'s arms are spelled out, so
`Json`'s `eq` is not called):

```salvo
type Key = Json | Str
fn key_eq(a: Key, b: Key) -> Bool by auto/eq
fn key_hash(value: Key) -> Long by auto/hash
```

The function is passed explicitly in both cases, and a lambda will not do,
since an identity names a declaration. [Comparing
unions](Unions.md#comparing-unions) has the rest.

### Optionals

An optional compares and hashes through its type. Std's
[`eq`](../../lib/std/core/union.sv#fn-eq) over two `T?`s says two `None`s
are equal, a `None` equals nothing else, and two present values are equal
when `T`'s own `eq` says so; its
[`hash`](../../lib/std/core/union.sv#fn-hash) over a `T?` is `0` for
`None` and `T`'s `hash` otherwise. So `==` takes a possibly-absent operand on
either side, and an `Int?` or a `Str?` is a `Set` element or a `Map` key:

```salvo
let text = "a false start"
let word = substr(text, 2, 7)   // a Str? slice of text
let found = "false" == word     // true
let seen = Mut Set<Int?>()
add(seen, None)
add(seen, 3)
let has_none = contains(seen, None)   // true
```

Where both operands are certainly present, `T`'s own `eq` is the more
specific overload and is the one `==` calls, so `1 == 2` is still the host's
integer comparison. A type with no `eq` of its own still has none at an
optional: the optional `eq` would need `T`'s, which is the function being
looked for. Testing for absence is still written `x is None`, which also
narrows `x` where it holds.
