# Names and modules

## Overview

Every function in a Salvo program has a **full name** made of three parts: the
module it is declared in, an optional namespace, and its own name. A module is
written with `/` between its segments, and everything inside a module with `.`:

```salvo
shop/Person.cmp          // module shop, namespace Person, function cmp
std/core/seq/map         // module std/core/seq, no namespace, function map
```

What makes full names affordable to write is that **a use may write any
trailing part of one**, down to the bare name, and the arguments then choose
among the functions that share what was written. Functions in different
namespaces and different modules may share a name freely.

```salvo
// shop/shapes.sv
export struct Circle { r: Double }
export struct Square { side: Double }

export fn Circle.area(c: Circle) -> Double => c { return 3.14159 * c.r * c.r }

export fn Square.area(s: Square) -> Double => s { return s.side * s.side }
```

```salvo
// main.sv
import shop/shapes/

fn main() [use] -> None {
    use StdConsole()
    let c = Circle { r: 1.0 }
    println("${area(c)}")           // the bare name: the argument picks Circle.area
    println("${c.area()}")          // a dot call, the same
    println("${Circle.area(c)}")    // the namespace and name: no choice left
    let f = Square.area             // a function value: one function, so no annotation
}
```

A namespace named after a type is the usual way to give a function a home:
`Circle.area` is the function on `Circle`. It is not a method. The first
argument is an ordinary argument, `c.area()` is the same call as `area(c)`, and
a namespace can hold functions of any type.

If you know Rust, `Circle.area` is closest to the associated function
`Circle::area`, with two differences: calling it by the bare name `area(c)`
works wherever the argument types decide, and nothing is imported from a type,
only from a module. Koka also lets a call write any suffix of a name; Salvo
adds the namespace between the module and the name. Lean writes `List.map` for
a function in the namespace of a type, and so does Roc.

The rest of this page covers how a name is written and what the spacing around
`/` means, how a function is put in a namespace, why a full name is unique,
how a type is called as a constructor, how a written name finds its functions and how the answer is
ranked, claim namespaces, which hold the checked and the precise version of one
operation under one name, how a refinement names the functions it refines, and
effect members.

## Writing a name

**`/` goes between modules, `.` inside one.** A module path is a run of
lowercase segments joined by `/`. After the last segment a `.` continues inside
the module: a namespace, then a function, a type or a tag.

```salvo
std/json                     // a module
shop/Person                  // the namespace Person of module shop
shop/Person.cmp              // its function cmp
errors/Cancelled             // the type Cancelled of module errors
seq/map                      // `seq` is a suffix of std/core/seq: the function map
```

A module may be written by **any unambiguous trailing part** of its path:
`list/size` is `std/core/list/size` when no other visible module ends in
`list`. A suffix that fits two modules is an error naming both ("`list` is
ambiguous: it is a suffix of `std/core/list` and `shop/list`"), and the
remedy is more of the path. The full path always works. An `import` is the
exception: it says where a name comes from, so it writes the whole path.

A name written with a module path stands wherever the bare name does: as a
callee, as a value, as a type (`errors/Cancelled`, in a type position, a struct
literal or an `is` test), as the target of a `refn`, of a `by` clause and of a
mint (`replyto net/finish("row")`), as a comptime call (`[json/to_json(x)]`) and
as the function a slot carries (`SortedSet<Str>(core/str/by_len)`).

A lowercase head followed by `.` is **always a value**: `shop.name` is the
field `name` of the variable `shop`, whatever modules exist. A module is only
ever reached through `/`.

**Spacing decides what `/` means.** An identifier, `/` and an identifier with no
space anywhere in the run is one qualified name. Division is written with
spaces:

```salvo
let share = total / count        // division
let f = seq/map                  // a name
```

`total/count` is never quietly division. It is read as a name, and the checker
reports that no module `total` is in scope. A digit or a bracket is not an
identifier, so `x/2`, `x/(n)` and `(a)/b` are divisions, and `salvo fmt` prints
every binary arithmetic operator with a space on each side, so a formatted
program never has the question. A `/` with a space before it and none after,
`a /b`, is an error, and so is a qualified name after a receiver's `.`
(`p.x/n`): both ask for the spaces of a division.

**A module named on its own ends with `/`.** Wherever a module stands alone, in
an import, a `by` clause or a doc link (`[std/json/]`), it is written with a
trailing slash; an unmarked last segment is always a member. So
`import shop/list` is the function (or type, or namespace) `list` of `shop`,
`import shop/list/` is the module `shop/list`, and a module `shop` may hold both
a function `list` and a sub-module `list` ([Modules](Modules.md#imports)).
A module followed by a member needs no extra mark: in `seq/map(xs, f)` the
slash before `map` says `seq` is a module. In a `by` clause the slash tells the
module from a comptime function of the same name:

```salvo
fn key_eq(a: Key, b: Key) -> Bool by auto/eq    // the function eq of module auto
fn key_hash(a: Key) -> Long by auto/hash
```

In `by auto` the name is the comptime function `auto`; `by auto/` is the module
`std/core/auto` ([Compile-Time Functions](Compile-Time-Functions.md)). The `/`
counts as trailing when no identifier touches it on the right and what follows
it is white space, `)`, `,`, `]` or `}`.

**A leading `/` names the current module's own top level.** `/cmp` is the
top-level function `cmp` of the module the line is in, and `/Person.cmp` its
`Person.cmp`. It is the short way to write the module's own path, `shop/cmp`,
and it is relative to the file's own module, not to the source root. It is a
callee, a value and an implicit's override like any full name, and names exactly
that function: another module's `cmp` is not a candidate, and neither is a
`Person.cmp` that merely ends in `cmp`:

```salvo
sort(xs, cmp = /cmp)             // this module's own top-level cmp, not Person.cmp
let f = /Person.cmp
let n = /cmp(a, b)
let heap: Mut Heap<Person>(/cmp) = Heap<Person>(cmp = /cmp)
```

Spacing tells it from division: a `/` where an operand starts is this prefix,
after an operand `/` is division and wants a space on each side (`a / b`). A `/`
standing alone means nothing, and `/core/list/size` is two things, not one name.

**After a receiver dot, a qualified function is parenthesized.** The dot call
`xs.size()` is the call `size(xs)`. To name a particular function in that form,
put its qualified name in parentheses:

```salvo
xs.(List.get)(i)                 // List.get(xs, i)
h.(Net.close)()                  // Net.close(h)
xs.(core/list/size)()            // core/list/size(xs)
```

The parentheses are the only form: `xs.core/list/size()` and `h.Net.close()`
are not calls. The same parentheses carry the field-tuple form `p.(a, b)`, which
reads two fields as the tuple `(p.a, p.b)`. Casing and `/` tell them apart: a
field is lowercase and has no `/`, so an uppercase head, or a module path, inside
`.( … )` and followed by an argument list is the qualified call. `p.(a, b)` is a
tuple of fields; `h.(Net.close)()` is a call. A single lowercase name in the
parentheses before an argument list, `p.(f)(3)`, is an error: write `f(p, 3)` or
`p.f(3)`. This is the one place where something after a value's `.` is not one
of its members.

**A slot's function is written by its full name.** A type that carries a function
(`Heap<Person>(Person.cmp)`, `SortedSet<Str>(/by_len)`) names it as a call would:
`Person.cmp` is the namespaced function, `/by_len` this module's own, and
`shop/by_len` the one of another module.

Salvo has no `@`. Inside a handler, `self.k(args)` is a message to the
handler's own mailbox and `self` its own address; in a comptime template,
`[site]/name` is the function the stamping site sees.

## Namespaces

A **namespace** is a capitalized name a function lives under. A function is put
in one with a dotted head:

```salvo
export fn Circle.area(c: Circle) -> Double => c { ... }
export fn IntBuffer.Idx.get(buf: IntBuffer, index: Idx(buf) Int) [] -> Int => buf, index { ... }
```

The head `fn Circle.area` is the function `area` in the namespace `Circle`. The
declaration needs no block around it. A `namespace X { ... }` block is the way
to put types, qualifiers, effects and further namespaces together under a name
([Modules](Modules.md#namespaces)); a function written inside one has the same
full name as one with the dotted head, and a dotted head inside a block is
relative to it (`fn Inner.make` in `namespace Outer` is `Outer.Inner.make`).
The head is for a function at the top of a module or in a `namespace` block; a
struct, union, opaque type, qualifier, effect or `fns` body takes plain names
and holds no head. A handler's method may carry one too: `fn A.close` in a
handler of `A` is the method for `A`'s member `close`
([Effect members](#effect-members)).

**The first segment of a head names a type, a qualifier or an effect.** At the
top of a module it is resolved in the module's scope, so a type from another
module counts (`fn List.get_or(…)` for std's `List`), and it is never a
namespace block and never nothing:

```salvo
struct Person { age: Int }
fn Person.cmp(a: Person, b: Person) [] -> Int { … }        // a type
fn Idx.get(list: List<Int>, i: Idx(list) Int) [] -> Int { … }   // a qualifier
fn Fs.close(h: Handle) [Fs] -> None { … }                  // an effect

namespace Shapes { fn area(n: Int) -> Int { return n } }
fn Shapes.perimeter(n: Int) -> Int { … }                   // error: a block defines its members inside it
fn Nothing.f(n: Int) -> Int { … }                          // error: no type, qualifier or effect `Nothing`
```

A block's members are written in the block, and a head in a block names a type,
qualifier or effect declared in that block:

```salvo
namespace Shapes {
    struct Pool { n: Int }
    fn Pool.area(p: Shapes.Pool) -> Int { return p.n }     // Shapes.Pool.area
}
let a = Shapes.Pool.area(p)                                // dotted in from outside
```

A head in a block does not reach a declaration outside it. With `struct Person`
at the top of the module, `namespace Shapes { fn Person.height(p: Person) -> Int
{ … } }` is an error: `Person` is declared outside `Shapes`, so the function is
written `fn Person.height` at the top level.

**A struct, a union, an opaque type, an effect, a qualifier and a type alias of
one name cannot share a module or a block**: each is a namespace, and two of
them would be one namespace with colliding members (`struct Pool` beside `effect
Pool { fn go() }` and `fn Pool.go()`). A `namespace` block cannot share their
name either (`name-kind:block`): `struct Pool` beside `namespace Pool { … }` is
refused, since the type already defines the namespace `Pool`, and the functions
about it are written `fn Pool.f` at the top level.

**A type, a qualifier and an effect are namespaces.** The functions of `Circle`
are the functions whose full name has a `Circle` segment. A function about one
type goes in the namespace of that type, named after the type of its first
parameter, and a type's body holds its fields only:

| Function | Written | Full name |
|---|---|---|
| `tag` on `Int` | `fn Int.tag(v: Int)` | `Int.tag` |
| `tag` on `Str` | `fn Str.tag(v: Str)` | `Str.tag` |
| a list's first element | `fn List.first(list: List<T>)` | `List.first` |
| an effect's member | `close` in `effect Fs` | `Fs.close` |

A function on a bare type variable or one with no parameter has no type to name:
it takes a `namespace` block of its author's choosing, or stays at the top level.

**An import names a namespace member by its full name.** `import shop/Person.cmp`
brings the function `cmp` of the namespace `Person` of the module `shop`;
`import shop/Person` brings the namespace, and `import shop/Outer.Inner.make` a
member of a nested one. Importing a type brings everything in its namespaces,
the nested ones included: `import buf/IntBuffer` brings `IntBuffer.size` and
`IntBuffer.Idx.get`, and `import lib/List` brings `List.Mut.new`. The claim's
side of the pair, `Idx.IntBuffer.get`, is in `Idx`'s namespace and comes with
`Idx`. See [Modules](Modules.md#namespaces).

## Constructors

A **constructor** is a function in the namespace of the type it builds, written
`constructor fn`. A type is called as one, with its qualifiers in front:

```salvo
struct Pool canbe Mut {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

constructor fn Pool.new_empty() [] -> Pool {
    return Pool { size: 0 }
}

constructor fn Pool.Mut.new(n: Int) [] -> Mut Pool {
    return Mut Pool { size: n }
}

constructor fn Pool.Mut.new_empty() [] -> Mut Pool {
    return Mut Pool { size: 0 }
}

let a = Pool(3)            // Pool.new
let b = Pool()             // Pool.new_empty
let c = Mut Pool(4)        // Pool.Mut.new
let d = Mut Pool()         // Pool.Mut.new_empty
let e = Pool.new(5)        // the same function by its full name
```

`Q1 … Qn T(args)`, where a function goes and `T` is a type or a qualifier, calls
a constructor in the namespace `T.Q1…Qn`. The qualifiers are the path: `Mut
Pool(4)` looks among the constructors of `Pool.Mut`, and `Pool(3)` among those of
`Pool`. The arguments choose the one that is called, as they choose between
overloads ([Reaching a function](#reaching-a-function)): `Pool(3)` and `Pool()`
are told apart by their arity. A type argument is passed on to the constructor
(`List<Int>()`), and the constructor's own result type is the call's. The call
is read as written, qualifiers then the type: `Foo_Bar(1)` calls the type `Foo_Bar`, `Foo Bar(1)` the type `Bar` with the
path `{Foo}`, and the two never mean each other. No
constructor needs importing by name: a type that is visible has all of its
constructors, because they live in the module that declares it.

A constructor is an ordinary function in every other way. It has a full name,
it can be written as a value (`let make = Pool.new`), it is a candidate for its
bare name like any function of a namespace, and an `import` of the type brings
it ([Modules](Modules.md#namespaces)). With a function `new_empty() -> Bool` in
scope, a bare `new_empty()` ranks that function against `Pool.new_empty` and every other
`new_empty` in scope, and an ambiguity is an error that names them; the full name,
`Pool.new_empty()`, or the type-call, `Pool()`, says which one is meant.

**Where a constructor is written.** In the module that declares the type or the
qualifier: constructors of a type from another module are refused, so the set of
a type's constructors is complete wherever the type is visible. At the top of a
module or in a `namespace` block, with a dotted head (`constructor fn Pool.new`);
a head without a type (`constructor fn new`), and a
constructor inside a struct, qualifier or effect body, are errors.

**A type in a namespace block has its constructors in the block.** The head is
relative to the block, so the owner is the block's type:

```salvo
namespace Shapes {
    struct Pool canbe Mut { n: Int }

    constructor fn Pool.new(n: Int) [] -> Shapes.Pool { return Shapes.Pool { n: n } }
    constructor fn Pool.Mut.new(n: Int) [] -> Mut Shapes.Pool { return Mut Shapes.Pool { n: n } }
}

let a = Shapes.Pool(1)         // Shapes.Pool.new
let b = Mut Shapes.Pool(2)     // Shapes.Pool.Mut.new
```

Written outside the block, `constructor fn Shapes.Pool.new` is an error that
names the block form, since a dotted head never names a block. The call dots in
from outside, and `import geo/Shapes.Pool` brings the type with its constructors.

**The path is a set.** The qualifiers after the type are read as a set, in
either order: `Mut Sealed Pool(…)` and `Sealed Mut Pool(…)` are one call, and
two constructors whose paths are the same qualifiers in different orders
(`Pool.Mut.Sealed.new` and `Pool.Sealed.Mut.new`) are refused. A path that
no constructor declares is an error listing the paths the type has: with no
`Pool.Sealed`, `Sealed Pool(3)` fails that way, and so does `Mut Good(3)`
for the qualifier `Good` below, which has no `Good.Mut`.

**What a constructor returns.** The type itself with every qualifier of its
path, and it may add more: `Pool.Mut.new` returns `Mut Pool`, and a
`Bag.Mut.new` over elements may return `NonEmpty Mut Bag<T>`. A different type,
or a result without a qualifier of the path, is an error at the declaration.

**One name once per path, and no ambiguity.** `new` beside `new_empty` are the
forms of a path; two `new` in one path are an error. Within a path the forms are
told apart by their arguments, and a pair that some call could fit with neither
more specific is refused where the second is declared, with a call that fits
both:

```salvo
constructor fn Pool.left<T>(a: T, b: Int) [] -> Pool { … }
constructor fn Pool.right<T>(a: Int, b: T) [] -> Pool { … }   // error: Pool(1, 2) fits both
```

A more specific form wins, as it does between overloads: with
`new<T>(first: T, ...rest: Array<T>)` beside `from_array<T>(xs: Array<T>)`, the
call `Pool(arr)` with an array calls `from_array`. The check is cautious: it
reads parameter types and arities only, so it may refuse a pair no program
calls.

**A qualifier is the base of a construction.** For a qualifier `T`, a
constructor returns a type that carries it, so `Good(t)` reads as
`Pool(3)` does. The qualifier's own namespace holds them:

```salvo
provenance qualifier Good<T> for T

constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

let g = Good(3)                    // Good.new: a Good Int
```

A qualifier's constructor may return a type of another base that carries the
claim (a constructor of a heap-ordering qualifier returns a `Mut List` that
carries it), and every constructor of a qualifier is declared in the module that
declares the qualifier. A constructor of a qualifier that another module
declares is refused: the claim's author is the only one who vouches for it
([Qualifiers](Qualifiers.md#constructors-for-predicate-qualifiers)).

**The call and the type stay apart.** `Heap<Person>(Person.cmp)` in a type
position is a type with its slot filled
([Implicit parameters](Implicit-Parameters.md)); the same text where an
expression goes is a call of `Heap`'s constructors. A tag applied to a payload
(`Ok(x)`) is read after the constructors: a capitalized callee names the
functions of that name first, and a tag when there are none.

## Unique full names

A full name is one function. Two functions with the same module, the same
namespace and the same base name are an error, whatever their parameters and
return types: the second is reported, naming both.

```salvo
fn describe(n: Int) -> Str { … }
fn describe(s: Str) -> Str { … }        // error: two functions named `describe` in this module
```

The remedy is the namespace the function is about, which is what the full name
is for:

```salvo
fn Int.describe(n: Int) -> Str { … }
fn Str.describe(s: Str) -> Str { … }
```

A call still writes `describe(x)`: the bare name reaches both and the argument
picks ([Reaching a function](#reaching-a-function)). Where the pair differs by
a claim, the claim's namespace holds the refined one
([Claim namespaces](#claim-namespaces)). Where two functions differ only in
arity, they are two operations and take two names (`eq` and `eq_by`), or one
function with a default or an implicit parameter. A function with no type to
name (a bare type variable, no parameter) stays at the top level of its module
or takes a `namespace` block of its author's choosing, and a flat `f` beside
`Int.f` is two full names.

The same holds in an effect: its members are the functions of its namespace, so
each member name is declared once per effect, and a name that two effects
share (`Fs.close`, `Net.close`) is told apart by the effect.
A type's constructors are in the type's namespace under the same rule
([Constructors](#constructors)), and the functions a `by` clause stamps go in
the type's namespace and have their own error for a written function of the
same name. A refinement is never referred to and has no full name, so the rule
does not cover it: declaring one twice in an owner is its own error.

## Reaching a function

A written name is a **filter**: it denotes the visible functions whose full name
ends in the segments written. One function means it exactly. Several are decided
by the arguments (or by the expected type, for a value) by the ordinary overload
ranking ([Functions](Functions.md#overload-resolution)), across namespaces and
modules. When no single function wins, the error lists the candidates by full
name and suggests writing more:

```text
error: `weigh` is ambiguous for `weighed` at `?weigh: (Pair) -> Int`: `Other.weigh(Pair)`
       from `main`, `Pair.weigh(Pair)` from `main` all fit and none is more
       specific. Write the full name of the one you mean — `Other.weigh` or
       `Pair.weigh` — or annotate the position with the fn type you mean
```

The same filter serves every way of naming a function:

| You write | It denotes |
|---|---|
| `cmp(a, b)` | every visible function ending in `cmp`; the arguments choose |
| `a.cmp(b)` | the same, with `a` as the first argument |
| `Person.cmp(a, b)` | only those in a namespace ending in `Person` |
| `core/list/size(xs)` | only those of a module ending in `core/list` ([Functions](Functions.md#saying-which-one-you-meant)) |
| `/cmp(a, b)` | only the top-level `cmp` of this module |
| `sort(xs, cmp = Person.cmp)` | an implicit's override, by full name |
| `let f = Idx.get` | a function value: the one function `Idx.get` |

**A bare name reaches every function in scope under its full name.** A function
is in scope when it is declared in this module, or imported with its module, its
namespace, or its name. So `xs.get(i)` ranks `List.get` and `Idx.get` with no
import beyond the module that declares them, and `tag(7)` over `Int.tag` and
`Str.tag` is the same overload call it would be with both at the top level. This
holds for a call, a dot call, an implicit and a function passed by name alike.

A type, a tag or a qualifier is different: it needs `Person.Thing`, or an
import, because a bare `Thing` would be a different kind of name.

**By-name values.** A function passed by name is selected by the expected
function type, by the call's rule. With no expected type a single candidate is
taken, and several are an error naming them all:

```salvo
fn Person.cmp(a: Person, b: Person) -> Int { ... }
fn cmp(a: Int, b: Int) -> Int { ... }

let f = Person.cmp         // fine: one function, no annotation
let g = cmp                // error: `cmp` is overloaded: `cmp` and `Person.cmp` both fit
sort(people, cmp = Person.cmp)
```

A free type variable at the position is no exception. Given `fn
apply_any<T>(f: (T) -> Str)` and a `tag` for `Int` and one for `Str`,
`apply_any(tag)` is an error naming `Int.tag` and `Str.tag`: the position does
not say which, so the use must (`apply_any(Int.tag)`), or an argument must fix
`T`.

**Imports.** An import brings what it names. A whole-module import brings every
function of the module, and a namespace import (`import shop/Person`) brings the
namespace's functions both under `Person.` and as bare candidates. An import of
a base name brings every function of the module with that name, flat or
namespaced:

```salvo
import shop/peek     // every function of shop named peek: peek, Heap.peek, Deque.peek
```

So an import reads the same whichever way the module arranges its functions. It
is an error only when no function has that name or none of them is exported. A
name an import brings competes with the file's own functions on the arguments, as
any overload does.

**Which one wins across namespaces.** Ranking is the rule of
[Functions](Functions.md#overload-resolution) applied to everything the name
filter left: the most specific signature wins, no single winner is an error, and
a candidate wins only by being at least as specific in every argument and more
specific in one.

**A module in a name is a trailing part of the module's path.** `m/size(xs)`
looks for `size` in the modules whose path ends in `m`, then in any namespace of
them, then by base name: it finds the `size` inside `namespace Box` of module
`m`. A module `mm` is not `m`, and a capitalized name before the `/` is not a
module. A suffix that fits two modules that both hold a fitting function is an
error naming both.

## Claim namespaces

A claim-refined overload lives in the namespace of its claim. The checked
version and the precise version of an operation share one name, and a bare call
ranks across both, so one call site serves either:

```salvo
fn List.get<T>(list: List<T>, index: Int) [] -> (T in list)? { ... }            // may be out of range
fn Idx.get<T>(list: List<T>, index: Idx(list) Int) [] -> T in list { ... }      // in range, proven

xs.get(i)            // List.get, or Idx.get when `i is Idx(xs)` has been shown
Idx.get(xs, i)       // the precise one only: it is an error unless the claim holds
```

The full name forces one when you want to say it: `List.get(xs, 9)` cannot pick
the claim-refined overload, and `Idx.get(xs, i)` demands the proof.

Where one module holds several receivers that need the same refined name, the
claim's namespace is written under the type's, so that the two do not collide and
one file stays one file:

```salvo
fn IntBuffer.get(buf: IntBuffer, index: Int) [] -> Int? { ... }
fn IntBuffer.Idx.get(buf: IntBuffer, index: Idx(buf) Int) [] -> Int { ... }
fn LongBuffer.get(buf: LongBuffer, index: Int) [] -> Long? { ... }
fn LongBuffer.Idx.get(buf: LongBuffer, index: Idx(buf) Int) [] -> Long { ... }
```

**Where a claim namespace sits is not fixed by the language.** A type namespace
and a claim namespace may each be top level, and either may nest in the other
(`IntBuffer.Idx.get` or `Idx.IntBuffer.get`); the full name is what a use must
match, by its trailing segments. A qualifier is the namespace of its name, and
the two are read by position (`Idx(xs) Int` is the qualifier, `Idx.get` the
namespace); a `namespace Idx { … }` block beside a qualifier `Idx` of the same
module is refused (`name-kind:block`).

**A qualifier and a dotted head of its name are one namespace.** A
`qualifier Idx { ... }` body and `fn Idx.get` in one module share the name `Idx`,
and a function of one name in both is an error rather than a silent shadow.

## Refinements

A refinement is a matcher over functions, so it is one-to-many: its target
is written as a call writes a name, any suffix of a full name, and it applies
to every visible function that matches the target and passes its gate. A
namespace in the target only narrows what it considers:

```salvo
qualifier Idx {
    refn replace<T>(list: Mut List<T>, i: Idx(list) Int, v: T) ...    // every function ending in replace
    refn Deque.replace<T>(d: Mut Deque<T>, i: Idx(d) Int, v: T) ...    // only those in a namespace ending in Deque
    refn IntBuffer.Idx.replace(buf: Mut IntBuffer, i: Idx(buf) Int, v: Int) ...   // one
}
```

A bare target matches namespaced functions too, as every other name lookup
does. `refn core/list/add(...)` scopes a refinement to a module. A refinement has
no full name of its own and no uniqueness rule: it is never referred to, never
called and not a value, and every refinement that matches applies, in no order.
Declaring the same refinement twice in one owner (same target, parameters and
entries) is an error.

## Effect members

An effect is the namespace of its members. `Fs.close(h)` calls the member
`close` of `Fs`; each member name is declared once per effect, and two effects
may share one:

```salvo
effect Fs {
    fn close(f: OutFile) -> Int => !f
}

effect Net {
    fn close(socket: Int) -> Str
}

fn shut(b: OutFile) [Fs, Net] -> Str => !b {
    let code = Fs.close(b)
    return "${code}${Net.close(7)}"
}
```

The bare `close(b)` reaches both members and the argument types choose, as for
functions in different namespaces. A member written in full is also a function
value where a function type is expected (`apply(Net.close)`), a closure over
the effect's instance in scope.

The same namespace is how a handler of several effects answers two members
that share a name: it writes the method in the effect's namespace,
`fn Fs.close(f: InFile)` and `fn Net.close(socket: Int)`
([Effects and handlers](Effects-and-Handlers.md#one-handler-several-effects)).
