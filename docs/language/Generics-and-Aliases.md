# Generics and type aliases

## Overview

A **generic** declaration takes types as parameters, written in angle
brackets, so one declaration serves every element type: `List<T>` is a list of
anything, and `Pair<S, T>` below is a pair of any two types. A **type alias**
gives a long type a short name. Both will look familiar from Kotlin, Rust or
TypeScript:

```salvo
struct Pair<S, T> {
    first: S,
    second: T
}

fn swapped<S, T>(p: Pair<S, T>) -> Pair<T, S> => !p {
    return Pair { first: p.second, second: p.first }
}

let p = swapped(Pair { first: "one", second: 1 })   // a Pair<Int, Str>

type Outcome<S, T> = Done S | Fail T                 // a generic union
```

The type arguments are usually inferred from the values, as in the call to
`swapped` above, and where the call's result has an expected type, from that
type first ([The expected type binds first](#the-expected-type-binds-first)). Generic functions are covered with the rest of function
declarations in [Generic functions](Functions.md#generic-functions).
A tag applied with nothing expected is typed as its one arm over `Never` for the arguments its payload leaves open
(`Err "x"` is `Result<Never, Str>.Err`), so a parameter `Result<T, Str>` binds `T` to `Never` for it, and `Never` gives
way to any other type the call binds `T` to (`or_else(Err "x", 3)` has `T = Int`)
([Using tags](Unions.md#using-tags)).

A generic parameter is opaque: with no bounds, nothing about a `T` is known.
Where generic code needs to do something with its values (compare them, add
them, print them), it asks for that capability as an implicit parameter, such
as `?cmp` or `?plus`, which the caller's scope supplies
([Implicit parameters](Implicit-Parameters.md)).

The rest of this page covers generic types, the qualifiers that make a
`Result`-like type out of generics, generic arms in a union, and aliases.

## Generic types

Structs, qualifiers and arrays can all refer to generic types, with the
following syntax:

```salvo
// Struct with generic types S and T
struct Pair<S, T> {
    first: S,
    second: T
}

// A qualifier can be as generic as the type, or less. This governs which `Pair`s the qualifier can apply to.
qualifier Something<S, T> for Pair<S, T>
qualifier FirstStr<T> for Pair<Str, T>
qualifier Ints for Pair<Int, Int>
```

The `<` touches the name it belongs to, as an argument list's `(` does: at a
declaration (`struct Pair<S, T>`, `fn swapped<S, T>(…)`) and at a use
(`Pair<Int, Str>`, `swapped<Int, Str>(p)`). A space or a line break before it
is an error, so `List <Int>` is written `List<Int>`. In an expression a `<`
is the type arguments of what comes before it only when a type list, its `>`
and a `(` follow, as in `swapped<Int, Str>(p)`; otherwise it is less-than,
spaced or not (`a <b`, `a < b`). A type's arguments are written in full: a
`Pair<Int>` is an error, since a type position has no values to infer the
missing one from.

### What a type parameter may stand for: `canbe`

A type parameter stands for any type that is not linear: an owned value, a
projection (a view of the caller's value), or a type holding projections,
such as the list `filter` answers. A function holds a projection in a
`List<T>`, a field or its result as it holds any `T`, so
`count_all(filter(words, keep))` passes a list of views with nothing
written:

```salvo
fn count_all<T>(xs: List<T>) -> Int => xs {
    return size(xs)
}

fn take_first<T canbe linear>(xs: Mut List<T>) -> T? => xs: Mut {
    return remove_first(xs)
}
```

One opt-in widens a type parameter: `canbe linear` lets `T` be a linear
value, whose obligation the body must then honor (see [Linear
types](Linear-Types.md)). The rules a generic body follows over a
projection are in [Projections and
generics](Projections.md#projections-and-generics).

### What a type parameter may not stand for: `!canbe Mut`

`T !canbe Mut` is the converse: `T` never binds a type that carries `Mut`
anywhere in it: a writable owned value (`Mut Player`), a writable place into
the caller's value (an element of a `filter` over a `Mut List<Mut Player>`),
a type holding either inside it (`List<Mut Player>`, `(Int, Mut Player)`,
`Box<Mut Player>`: a read-only list still hands out its `Mut` elements to be
written), or a struct that declares a field `Mut` (`struct Team { captain:
Mut Player }`: such a field is writable in every `Team`, read-only ones
too). A field written `canbe Mut` follows its struct's own `Mut`, so a plain
value of the struct is read-only all the way down and is a key. The keyed
containers say it of their keys, since a container hashes or orders each
key's value and a write would change it while it is a key:

```salvo
export iterable platform type Set<T !canbe Mut>(?hash: (T) -> Long, ?eq: (T, T) -> Bool) canbe Mut

fn distinct<T !canbe Mut>(xs: List<T>, ?Hashed<T>) -> Int => xs {
    return size(to_set(xs))
}
```

A call binding such a parameter to a `Mut` type or a writable place is an
error that suggests a `copy(…)` of the value, or an index, as the key; one
holding `Mut` inside suggests the type without it (`List<Player>` for
`List<Mut Player>`). A function type is not looked into: a function value
holds no value of its parameter or result types. A read-only view is a key
when what it views declares no `Mut` field: a write to what it views ends
the container. A generic function that hands its own type parameter to a
`!canbe Mut` one, or writes it anywhere in a `Set`'s element or a `Map`'s
key (`Set<T>`, `Set<List<T>>`), says `!canbe Mut` itself,
so the promise holds through every layer; a `Map<K, V>`'s values are not
keys and take any type. `!canbe` takes only `Mut`, and it stands in place
of a `canbe`: `Map<K !canbe Mut, V canbe linear>`. It is the opposite of
Rust's or Kotlin's bounds, which say what a type *can* do; here the
parameter rules out what its values could have done to the container.

An effect's or a handler's type parameter may say it too, and its members
then key containers by it, as a generic function's would. Wherever the
effect or handler is given a type (a function's effect list, a handler's
`for`, a `use`), that type carries no `Mut`:

```salvo
effect Registry<T !canbe Mut> {
    fn all() -> Set<T>
}

handler Fixed<T !canbe Mut>(seed: Set<T>) for Registry<T> {
    fn all() -> Set<T> {
        return copy(seed)
    }
}
```

### A checked outcome from generic qualifiers

Using qualifiers and generics a program can say where a value came from. A
provenance qualifier is declared once, generic over what it qualifies:

```salvo
provenance qualifier Valid<T> for T
provenance qualifier Rejected<T> for T
type AgeCheck = Valid Int | Rejected Str   // the union that holds the claimed arms

let verdict: Valid Int | Rejected Str = check_age()

if verdict is Valid age {
    // `verdict` is in its `Valid Int` arm here, and `age` is the `Int`
    println("Age is ${age}")
} elif verdict is Rejected why { // `verdict` can only be in its `Rejected Str` arm here
    println("Something went wrong calculating age: ${why}")
}
```

A value is tagged `Valid` by `Valid(x)` and `Rejected` by `Rejected(e)` where
the qualifiers are declared, so a function that answers `Valid Int | Rejected
Str` hands back one arm or the other, and `is` tells them apart. Qualifiers
compose freely ([Qualifiers](Qualifiers.md)), so nothing in the type system
forbids a value carrying both claims; the arms stay apart because each function
mints one. A claim is never a tag: the arms are `Int` and `Str`, each with its
claim, so a set of claimed arms is held by a union declaring them (`AgeCheck`
here), and two arms of one type that differ only by a claim (`Valid Int |
Rejected Int`) need tags of their own.

The success and failure of a function that can fail is not written this way: it
is std's [`Result`](../../lib/std/core/result.sv#type-result), whose `Ok` and
`Err` are the tags of its arms ([Unions](Unions.md)), with no qualifier of the
name `Err`.

Because the qualifier's type is generic, the type it qualifies can itself be a
qualified type:

```salvo
type Inner = Valid Str | Rejected Int
type Outer = Valid (Valid Str | Rejected Int) | Rejected Bool

let verdict: Valid (Valid Str | Rejected Int) | Rejected Bool = some_function()
```

This nesting is generally discouraged (taking it apart needs the re-typing
described in [Control flow](Control-Flow.md#dropping-a-qualifier-x---q-and-x---q)).
There is nothing wrong with having several qualifiers over various types,
though:

```salvo
type Verdict = Valid Str | Rejected Int | Rejected Bool

let verdict: Valid Str | Rejected Int | Rejected Bool = some_function()
```

This lets code accumulate failure modes and handle them at a higher level.
Because the qualifiers are generic, Salvo also supports more precise checks on
such unions:

```salvo
let verdict: Valid Str | Rejected Int | Rejected Bool = some_function()

if verdict is Rejected Int {
    // `verdict` is in its `Rejected Int` arm
}

if verdict is Rejected {
    // `verdict` is in one of its `Rejected Int | Rejected Bool` arms
}
```

## Generic union arms and subsets

A union type written in a signature may have **generic arms** built with
variables, like `Box<C>` or `Ok T`; each captures **exactly one** arm of the
union it meets. An arm that is a bare type variable has no name to tell it
apart by, so it is written with a tag in a declared union, never bare
(`T | Str` is `union-set:untagged-variable`):

```salvo
type Either<T, S> = Left T | Right S

// Reorders the two arms of any `Either`.
fn swap<T, S>(v: Either<T, S>) -> Either<S, T> => !v {
    when v {
        is Left t { return Right t }
        is Right s { return Left s }
    }
}
```

An optional of a variable binds the variable to what the optional holds: `T?`
meeting a `Json?` binds `T = Json`, a whole named union, which is how std's
`eq<T>(a: T?, b: T?)` compares two optional unions with the union's own `eq`.
A `T?` meeting `Int?` binds `T = Int`.

A tag never spreads over a union: `Ok T` meets the one `Ok` arm, and `T` is its whole payload, a union
included (`T = A | B` is never made from two arms).

### The expected type binds first

Where a generic call's result goes somewhere with a type (an annotated `let`, a
parameter, a field, a return), its type arguments come from that type wherever
it determines them, and the arguments are checked against the result, each
converted where needed. The arguments decide only what the expected type leaves
open:

```salvo
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn wrap<T>(x: T) -> List<T> => !x {
    return List(x)
}

fn build() -> None {
    let m: Map<Str, Json> = Map("name": "roland", "age": 35)   // each value a Json
    let o: Json.Object = Map("name": "roland")                // the arm's payload, Map<Str, Json>
    let w: List<Json> = wrap("x")                             // T = Json
    let r: Result<List<Json>, Str> = Ok List("x", 2)          // a tag's payload too
    let _ = (m, o, w, r)
}
```

This holds for every generic call: free functions, dot calls, constructors, a
call nested in an argument, and a tag's payload. A one-arm annotation such as
`Json.Object` binds the arguments as its payload does. It never changes a call
whose arguments already give a result that fits: `let n: Int? = same(3)` still
binds `T = Int`, and an overloaded name whose arguments do not fit a candidate
as they are is not fitted to it through the expected type, so the annotation
never makes a different overload win. In Kotlin and TypeScript the expected type
takes part in inference the same way (`val m: Map<String, Any> = mapOf("a" to
1)`); Rust's inference reaches the same answer only where nothing else fixed
the type first.

### A generic binds the subset

A type parameter binds **one type**, and for a union argument that is the subset
of its declared union the argument holds. `same(n)` with `n: Int | Long` (two
arms of `Number`) binds `T = Int | Long` and answers an `Int | Long`, not a
`Number`: the body knows nothing about `T`, so it can make no value of `T`
outside the subset the caller gave it. Generic code is checked once and emitted
once per declared union; a subset and its union share one representation.

```salvo
fn same<T>(x: T) -> T => !x {
    return x
}

fn count<T>(xs: List<T>) -> Int {
    return 0
}

fn use_them(n: Int | Long, xs: List<Int | Long>) -> Int | Long => !n {
    count(xs)
    return same(n)
}
```

Where the uses of `T` disagree, `T` is the smallest subset that every value
flowing **into** it fits, and it must fit every position `T` flows **out** to.
`pick(a, b, flag)` with `a: Int | Long` and `b: Double` binds
`T = Int | Long | Double`; `apply(x, f)` with `x: Int | Long` and `f: (Number) ->
Number` binds `T = Number`, because `f` returns any `Number` into `T`, so an
`Int | Long` result is refused. Where `T` is **invariant**, under a `Mut`, the
two must be the same subset: `grow(xs, 2.5)` with `xs: Mut List<Int | Long>` is
refused, since a `Double` does not fit it. A written type argument
(`same<Int | Long>(n)`) names the subset.

Arms of one union join the same way, and so do their type arguments: for
`fn pick<T>(a: T, b: T, first: Bool) -> T`, `pick(Ok 1, Err "x", true)` binds
`T = Result<Int, Str>` (`Ok 1` is `Result<Int, Never>.Ok`, `Err "x"` is
`Result<Never, Str>.Err`, and `Never` joins with anything to it), and `pick(Good 1,
Bad "x", true)` over `type V = Good Int | Bad Str` binds `T = V`. The order of the
arguments does not matter. Arguments with no common type (`pick(Ok 1, Ok "s", true)`,
or arms of two different unions) are refused: `T` is never a union made up for them.

Arguments no union holds yet join in the declared union that holds them, exactly as the
branches of an `if` over the same values do ([Joining](Unions.md#lifting-widening-and-joining-inside-one-union)).
With `type IntOrStr = Int | Str`, `pick(1, "s", true)` binds `T = IntOrStr`, and so do
`List(1, "s")` (a `NonEmpty List<IntOrStr>`) and the literal `Pair { a: 1, b: "s" }` of
`struct Pair<T> { a: T, b: T }`. The unions looked in are the ones visible where the call is
written, not the callee's. With no union holding them, or two, the call is refused, as the
`if` is; a type written for the result chooses (`let x: IntOrStr = pick(1, "s", true)`).
`None` is the one value an `if` joins and a generic does not: `if c { 1 } else { None }` is an
`Int?`, but `pick(1, None, c)` is refused; write `pick<Int?>(1, None, c)`.

A function that needs no join wins over one in another namespace that does. Beside `which<A, B>(a: A, b: B)`,
`which<T>(a: T, b: T)` does not take `which(1, "s")`, just as an overload that takes every
argument as its own type wins over one that converts it.

A one-arm subset in a **parameter** names every argument of its union, written or
declared: `fn spend<B>(l: Either<Lines, B>.Left)` takes the `Left` arm of any
`Either<Lines, B>`, and each call infers `B` from its argument. Two functions in different namespaces,
`spend<B>(l: Either<Lines, B>.Left)` and `spend<A>(l: Either<A, Lines>.Right)`, are
distinct, and a call picks one by the tag of its argument. Leaving the argument open
(`Either.Left Lines`) is an error ([Writing a subset](Unions.md#writing-a-subset)). A function that takes the arm itself outranks one
that takes its payload: `f(x: Verdict.Good)` is chosen over `f(x: Int)` for a
`Verdict.Good`, including inside an `over` branch ([Unions](Unions.md)).

## Type aliases

Type aliases make union and tuple types more readable. An alias may be
generic:

```salvo
type Choice<S, T> = Left S | Right T
```

A `type` of one type that is no union is an alias: a name for the type it stands for, not a new
type. It expands where it is used, with its type arguments substituted, and has no body.

A `type` whose right side is a union declares a union of its own, not an alias: it is a type
distinct from any other with the same arms, may state obligations, and may have a body of functions declared on it
([A named union's functions](Unions.md#named-unions-and-written-sets)).

Type aliases need to be imported like everything else
([Modules](Modules.md)).
