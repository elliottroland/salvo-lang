# Functions

## Overview

A Salvo program is mostly functions. There are no classes and no methods:
a function is an ordinary declaration in a module, takes parameters, and
answers a value. Functions are also where most of the language's other
features attach:

* they state the contracts of qualifiers ([Qualifiers](Qualifiers.md));
* they are the centre of effects: a function lists the effects it performs
  ([Effects and handlers](Effects-and-Handlers.md));
* they define iterators: an iterator is a value some `next` function takes
  ([Iterators](Iterators.md)).

The syntax is close to Rust's:

```salvo
fn area(width: Int, height: Int) -> Int {
    return width * height
}

fn main() [use] -> None {
    use StdConsole()
    println("${area(3, 4)}")      // 12
    let xs = List(1, 2, 3)
    println("${xs.size()}")       // 3: the same call as size(xs)
}
```

Three things will look new to a Rust, Kotlin or Java programmer:

* **The arrow carries more.** The effects a function performs are written
  in brackets before the `->`, and a *deduction clause* after the return
  type says what the function does to its arguments (keeps, consumes,
  changes their qualifiers). Both are introduced below and explained in
  [Effects and handlers](Effects-and-Handlers.md) and
  [Deductions and ownership](Deductions-and-Ownership.md).
* **`xs.size()` is a function call**, not a method call: the value before
  the dot is the first argument ([Dot calls](#dot-calls)).
* **A written name may reach several functions.** Every function has one full
  name (its module, its namespace and its own name), and functions in
  different namespaces or modules share a base name freely. A call that writes
  the bare name picks the most specific of them by a rule that reports an
  error instead of guessing ([Overload resolution](#overload-resolution)).

A function can also have [default parameter values](#default-parameter-values)
and [implicit parameters](#implicit-parameters), which the compiler fills
from what is visible at the call. Functions as values, lambdas and
variadic arguments have their own page:
[Lambdas and variadic arguments](Lambdas-and-Variadics.md).

## Syntax

A function declaration largely resembles a Rust function, except for the
annotations around the arrow: the effects before it and the deduction clause
after the return type.

```text
fn function_name<generic_param1, generic_param2, ...>(arg1: type1, arg2: type2, ...) [effect1, effect2, ...] -> return_type => deduction1, deduction2, ...
```

The `generic_param`s declare generics, which can be used throughout the rest
of the signature. The effect list and the deduction clause are both
optional.

The name may carry a namespace: `fn List.get(list: List<T>, i: Int) …` is the
function `get` in the namespace `List`, and `fn IntBuffer.Idx.get(…)` the one in
`Idx` inside `IntBuffer` ([Names and modules](Names-and-Modules.md#namespaces)).
The first segment is a type, a qualifier or an effect: a function about a type
is written at the top of the module with the type's name as its head
(`fn Json.to_str(json: Json) -> Str`), never inside the type's body, which holds
a struct's fields, a named union's arms and obligations, and a qualifier's
`qualifies`. It is an ordinary function, called bare, by dot notation
(`json.to_str()`) or by its full name, and it travels with the type when the
type is imported.

The parameter list touches the function's name (or its generics' `>`), and
a call's arguments touch what is called, as in most languages: `fn
area(s: Shape)`, `area(s)`, `xs.size()`. Unlike most, a space there is an
error rather than style, because in a type the space means something:
`Ok (A, B)` is the tag `Ok` over a tuple, and `InRange(0, 100)` is a
qualifier given its arguments ([Qualifiers](Qualifiers.md#arguments-and-spacing)).
A `(` on the line after a name starts a new statement, never a call.
Keywords are not names, so `if (ready)` and `return (a + b)` keep their
space. The generics' `<` touches the name in the same way (`fn
twice<T>(…)`, `twice<Int>(2)`), and the `!` or `?` of a compiler-known
form is part of its name, so `assert !(x)` is an error as `asse rt!(x)`
would be.

```salvo
fn twice(n: Int) -> Int {
    return n * 2
}

fn four() -> Int {
    return twice(2) // `twice (2)` is an error: no space before the arguments
}
```

## Returning

There are no implicit returns from functions (unlike `if`, `while` and `for`
blocks). A function with a return type
other than `None` must `return` on every path: an `if` needs an `else` (or a
return after it), and a `when` counts when every branch returns.

If a function's return type is not written, it is `None`. When the return
type is exactly `None`, `return` may be written without a value, and
returning is not required at all.

## Calls that never end

A function may call itself, directly or through others. The compiler warns
(it never refuses) where such a call can be seen to never end, much as
Rust's `unconditional_recursion` lint does, in written and stamped functions
alike:

```salvo
fn f(x: Int) -> Int {
    if x > 0 {
        return f(x)          // warns: the same values, so nothing has changed
    }
    return 0
}

fn even(n: Int) -> Bool {
    if n > 0 {
        return odd(n)        // warns: `even` -> `odd` -> `even`, with `n` unchanged
    }
    return true
}

fn odd(n: Int) -> Bool {
    return even(n)
}

fn h(x: Int) -> Int {        // warns: every path calls `h` before it can return
    return h(x - 1)
}
```

- **A call with the function's own values.** Each argument is the function's
  parameter of the same position, as written (`f(x)` in `f(x: Int)`; a
  named argument in its own place counts too). A function with no parameters
  calling itself is one. Operators and interpolation are calls: an `eq(a: Pt,
  b: Pt)` whose body is `a == b` warns, and so does a call whose implicit is
  filled with the function itself and given its values.
- **Values that may have changed are not the same.** A `Mut` argument
  (`drain(xs: Mut List<Int>)`), a function value (a lambda may hold state of
  its own), a function that takes effects (`repl() [Console]` reads a new
  line each time) and parameters in other places (`gcd(b, a)`) keep the call
  silent. So do a value through a `let`, a `copy` or a lambda: the rule
  reads what is written.
- **A cycle of such calls** warns once, at its first call, naming the cycle,
  when the parameters come back to their own places around it (swapping two
  of them twice does).
- **A function every path of which calls itself** warns at its name,
  whatever the arguments: `h` above. A path that returns, throws or reaches
  a `Never` first silences it, and a loop may not run.
- **What is not counted**: a call the compiler already knows is unreachable
  (after a `return` or a loop that never ends), a call inside a lambda, a
  send (`tick@self(n)` is a message for later), and an `iter fn` calling
  itself, which only builds an iterator.

A template that calls itself with `name@[site canbe self]` reaches the stamp
the same way, and gets the same warning; a plain `name@[site]` call never
reaches the function being stamped
([Compile-time functions](Compile-Time-Functions.md#by-stamping)).

## Dot calls

Like Koka, Salvo supports "dot notation" for calling functions: the first
argument can be pulled forward before the function name, like a method call.

```salvo
let list: List<T> = get_list()

// The following two calls are equivalent, and the second gets reduced to the first
let size_normal: Int = size(list)
let size_dot: Int = list.size()
```

Dot notation gives method-looking calls without any support for methods.

A dot call `x.name(args)` means one of two things, and which one depends only
on `x`'s type:

* **A member call**, when `x`'s type has a member `name`: a struct's field,
  or a member of the effect behind an `eff[E]`. The call goes through the
  member: `b.f(3)` calls the function stored in `b`'s field `f`, and
  `counter.bump(1)` sends `bump(1)` to the actor. `(b.f)(3)` says the same
  thing explicitly.
* **A uniform call** otherwise: `x.name(args)` is exactly `name(x, args)`, so
  whatever the plain call would reach, the dot call reaches too, including a
  local or an implicit parameter holding a function.

```salvo
struct Adder {
    f: (n: Int) -> Int
    by: Int
}

fn twice(a: Adder, n: Int) -> Int => a, n { return n * 2 }

a.f(3)          // member call: the function in `a.f`
a.twice(3)      // uniform call: twice(a, 3)
a.by()          // ERROR: `by` is a field of `Adder` and is not a function; write `by(a)`
```

Any member takes the dot call, even one that is not a function. When a
member hides a function the uniform call would have reached, the member is
called and the compiler warns, naming both spellings: `(x.name)(…)` for the
member and `name(x, …)` for the function. `x?.name(args)` follows the same
rule on the value it narrowed to, the kept arms as one value
([`?.`](Data-and-Types.md#reaching-through-)); a dot call on a
union is carved with `over` ([a call over a union's arms](Unions.md#calling-a-function-with-a-union)).

## Generic functions

**A generic function's type arguments must be determined at every call.**
Usually the arguments settle them (`Mut List(1, 2)` is a `Mut List<Int>`),
but when they cannot, the *context* is consulted: the annotation on a `let`,
the enclosing function's return type, or the parameter type the result flows
into. If nothing determines a type argument that appears in the result type,
the call is an error and you name it yourself:

```salvo
let xs = Mut List()                  // ERROR: nothing says what T is
let xs: Mut List<Int> = Mut List()   // fine: the annotation says
let xs = Mut List<Int>()             // fine: written at the call
takes_ints(Mut List())               // fine: the parameter says
fn fresh() -> Mut List<Int> {
    return Mut List()                // fine: the return type says
}
```

Salvo does not look *forward* to a later use to decide a type argument, even
where a target language would: what the compiler knows must be visible at
the call itself. A type argument that never reaches the result type needs no
context, since nothing downstream could observe it.

## Default parameter values

An ordinary parameter can give a default, with the same `= expr` that struct
fields use:

```salvo
fn greet(name: Str, greeting: Str = "Hello", punct: Str = "!") -> Str {
    return "${greeting}, ${name}${punct}"
}

greet("Ada")                    // "Hello, Ada!"
greet("Ada", "Hi")              // "Hi, Ada!": the trailing default omitted
greet("Ada", punct = "?")       // "Hello, Ada?": the middle one reached by name
```

A call may omit a **trailing run** of defaulted parameters positionally; to
reach a defaulted parameter that is not last, name it with `name = value`,
the same form that overrides an implicit parameter. Naming a parameter that
has no default is an error: a name is for reaching past a default, not a
second way to write an ordinary call.

A default is checked once, where it is written, against the parameter's
type. Only the *earlier* parameters are in scope (so order matters, as the
parameter list reads), and no effects are available, so a default cannot
quietly make every caller that omits the argument perform one:

```salvo
fn span(lo: Int, hi: Int = lo + 10) -> Int {
    return hi - lo
}

span(5)        // 10: hi defaults to lo + 10
span(5, 20)    // 15
```

A default may read an earlier parameter of any type: a `List`, a struct,
anything. Reading it twice (its own argument, and the default) does not
evaluate your expression twice: the compiler binds the earlier parameter's
value once and reads it from both places.

```salvo
fn describe(xs: List<Int>, count: Int = size(xs)) -> Str {
    return "size is ${count}"
}

describe(List(1, 2, 3))   // "size is 3": xs is read once, shared by both uses
```

A variadic parameter (`...xs`) and an implicit parameter (`?cmp`) each
already have their own way of filling themselves when the caller says
nothing, so neither takes a default.

A handler's constructor parameters take defaults by the same rules, wherever
the handler is constructed: `use`, `spawn`, and an item of a `with` clause.

```salvo
handler Span(lo: Int, hi: Int = lo + 10, step: Int = 1) for Spanned { … }

use Span(5)                          // hi = 15, step = 1
use Span(5, step = 2)                // hi = 15: the middle one left to its default
let s = spawn Span(5, hi = 8)        // hi = 8, step = 1
use Scaled with Span(1, step = 3)    // a `with` item's constructor, too
```

Struct fields take defaults the same way; see
[Data and types](Data-and-Types.md).

## Implicit parameters

A parameter written with `?` is one the caller does not have to pass: the
compiler fills it from what is visible at the call.

```salvo
fn sort<T>(list: List<T>, ?cmp: (T, T) -> Int) -> List<T> => list { ... }

sort(names)                    // `cmp` resolved from scope
sort(names, cmp = descending)  // or supplied by name
```

Implicit parameters are how a type's capabilities travel without a trait
system, and they reach into type declarations and qualifiers too:
[Implicit parameters](Implicit-Parameters.md) is the whole story.

## Overload resolution

A function's full name is unique ([One function per full name](#one-function-per-full-name)),
but a call writes only as much of it as it likes, so a written name such as
`area` or `size` may reach several functions: `Circle.area` and `Square.area`,
std's `List.size` and a `size` of your own. Which one a call means is decided
by one rule in three steps. The rule is designed to be *predictable*: where it
cannot decide, it reports an error instead of guessing, and you always have a
way to say what you meant.

**1. The most specific *scope* wins.** Functions reach a call site from ever
more specific places:

```text
core                    // implicitly visible, least specific
explicit imports        // `import lib/describe`
this module's own declarations
the function's own scope    // fn-typed parameters, locals, implicit parameters, effect members
inner scopes                // a local in a block
```

Scope decides what is *visible*, not what a call means. Every overload that
fits the arguments competes, wherever it came from. So declaring your own
`size(List<T>)` does not quietly take over `size(xs)` in your module: both
fit, and the call has to say which.

```salvo
fn size<T>(list: List<T>) -> Int => list {
    return 99
}

size(List(1, 2, 3))          // error: ambiguous, two `size`s fit
main/size(List(1, 2, 3))     // 99: yours
core/list/size(List(1, 2))   // 2: std's
size("abcd")                 // 4: core's, the only one that fits
```

If you mean to work with your own overload throughout a module, take it out
of the shared name: declare it under a name of its own or in a namespace
(`fn Lists.size`), or `import … as` for an imported one. Both leave the
calls free of a module path, which is the point.

A local variable is different: it is not an overload but a value, so it
hides every function of that name outright, and `@` is how you reach one
anyway.

**2. The most specific *signature* wins**, compared per argument:

- a **type variable** says the least: `describe(Int)` beats `describe<T>(T)`;
- a **broader union** says less than a narrower one, which says less than a
  single arm: `Int` beats `Int | Str` beats `Int | Str | Bool`, and `Int`
  beats `Int?`. `Any` is the broadest type there is, so it is always last;
- **more qualifiers** say more: `Mut NonEmpty List<T>` beats `Mut List<T>`
  beats `List<T>`. Which *kind* of qualifier never matters: ranking `Mut`
  against `NonEmpty` would ask you to know more than what is in front of
  you;
- a plain value that two overloads each reach by a conversion is **ambiguous**,
  whichever unions are involved: `f(1)` with `f(Number)` and `f(Int?)` is an
  error (each wraps the `Int`), while `f(Int)` beside `f(Int?)` takes the `Int`;
- a **fixed** parameter list beats a variadic one, so `List()` picks a
  no-argument overload over `List(...elems)`.

Specificity can never exceed what the caller knows: a value whose type is
`Int | Str` does not fit `f(Int)` at all, and once narrowed with `is`, it
does. (With an `f(Str)` as well, `f(u)` is refused: carve the union with an
[`over` clause](Unions.md#carving-a-union-over), `f(u) over *` for a call per
arm or `f(u) over Int | Str` for parts; see [a call over a union's
arms](Unions.md#calling-a-function-with-a-union).)

A candidate wins only by being at least as specific in *every* argument and
more specific in at least one. Nothing else takes part (not effects, not
deductions, not implicit parameters), except the return type among
overloads whose parameters are identical
([Return types across namespaces](#return-types-across-namespaces)).

**3. No single winner is an error.** Two candidates that each win one
argument, such as `mix<T>(a: T, b: Int)` against `mix<T>(a: Int, b: T)`
called as `mix(1, 2)`, rank neither way, and neither do two that differ only
in *which* qualifier they demand. The call is an error naming both
candidates by full name, never a coin flip. A free type variable is no
exception: when two functions fit it equally well, the use is ambiguous and the
error says to write the full name or annotate. 

### One function per full name

Two functions with one module, one namespace and one base name are an error,
reported at the second and naming both, whatever their parameters and return
types:

```salvo
fn describe(n: Int) -> Str { … }
fn describe(s: Str) -> Str { … }     // error: two functions named `describe` in this module

fn Int.describe(n: Int) -> Str { … }
fn Str.describe(s: Str) -> Str { … } // fine: two namespaces, two full names
```

A declaration with the same parameter *types* and the same return type is the
same function written twice, and is reported as a duplicate. The functions of
an effect are in the effect's namespace, so an effect declares each member name
once as well. A function that tests a claim lives in the claim's namespace, as
the checked and the precise version of one operation do
([Names and modules](Names-and-Modules.md#claim-namespaces)): `Even.label` beside
`Small.label`, and a bare `label(n)` ranks them by the claims `n` carries.

What the rule leaves alone is every name across namespaces and modules: the call
is the ranked choice described above. Constructors and the functions a `by`
clause stamps have rules of their own and are not reported twice.

### Saying which one you meant

**Write more of the name.** A written name is a filter over the full names in
scope ([Names and modules](Names-and-Modules.md#reaching-a-function)), and each
segment written narrows it:

```salvo
size(xs)                 // every visible function ending in `size`
List.size(xs)            // only those in a namespace ending in `List`
```

Beside that there are two ways, both compile-time only and both erased from the
output.

**A module before the name says whose overload you mean.** It overrides scope
precedence and reaches past a local of the same name:

```salvo
core/list/size(xs)      // std's, though this module declares its own
list/size(xs)           // the same: a module is named by any unambiguous suffix of its path
main/size(xs)           // this module's, said explicitly (and no warning)
/size(xs)               // this module's own top-level `size`, by a leading `/`
xs.(core/list/size)()   // after a receiver, in parentheses
```

The suffix rule holds wherever a module is named (`module/name` and `by`), and
a suffix that fits two modules (`list/` with a `std/core/list` and a
`shop/list` in play) is refused, naming both; write more of the path. An
`import` writes the whole path: it says where a name comes from. See
[Writing a name](Names-and-Modules.md#writing-a-name).

**A namespace gives one function a name of its own**, which is how an
ambiguity is settled:

```salvo
qualifier Even for Int {
    fn qualifies(n: Int) -> Bool { return n % 2 == 0 }
}

qualifier Small for Int {
    fn qualifies(n: Int) -> Bool { return n < 10 }
}

fn Even.label(n: Even Int) -> Str => n { return "even" }
fn Small.label(n: Small Int) -> Str => n { return "small" }

Even.label(n)    // the `Even` function
Small.label(n)   // the other one
```

A function declared in a namespace is called by its full name, which names it
alone, whatever else is called `label`. A namespace is importable, so a consumer
takes in the functions it wants ([Names and modules](Names-and-Modules.md#namespaces)).

### Return types across namespaces

Two functions in different namespaces may take the same parameters and differ
only in what they return. The call is then chosen by where its result goes:

```salvo
fn Int.from_str(s: Str) -> Int? { … }
fn Bool.from_str(s: Str) -> Bool? { … }

let port: Int? = from_str("8080")       // the annotation chooses
let on: Bool = from_str(text) ?: false  // so does the type the `?:` must produce
```

Only functions with identical parameters are chosen this way: a call its
arguments already decide is never moved to another function by its
annotation. Where nothing says which result is wanted (`let x =
from_str(text)`), the call is an error asking for an annotation or a full name
(`Int.from_str(text)`).

### Two places the same rule applies

**Passing a function by name** selects an overload from the type the
position expects, by the call's rule: every visible overload that fits
competes, wherever it came from, and the most specific signature wins.

```salvo
fn Int.tag(v: Int) -> Str => v { return "int" }
fn Str.tag(v: Str) -> Str => v { return "str" }

fn apply(f: (Str) -> Str, s: Str) -> Str => f, s { return f(s) }

apply(tag, "x")      // `Str.tag`: it is what `(Str) -> Str` needs
let f = tag          // ERROR: nothing here says which `tag`; annotate, or write `Str.tag`
```

Functions in namespaces compete the same way, under their base name, and a full
name written as a value is one function:

```salvo
fn Int.kind(v: Int) -> Str => v { return "int" }
fn Str.kind(v: Str) -> Str => v { return "str" }

apply(kind, "x")     // `Str.kind`: it is what `(Str) -> Str` needs
let g = kind         // ERROR: `Int.kind` and `Str.kind` both fit; write one, or annotate
let h = Str.kind     // fine: one function, so no annotation
```

Where the position leaves a type variable free (`fn apply_any<T>(f: (T) -> Str)`
called as `apply_any(kind)`), the same two fit and the use is the same error.

So an imported `tag(v: Int)` beside a `tag<T>(v: T)` of your own wins by
name exactly as `tag(1)` picks it, and a `tag(v: Int)` of your own beside
the imported one is ambiguous by name as it is at a call: write
`apply(main/tag, 1)` or `apply(lib/tag, 1)`, or give one a namespace.

`f over P` at a call argument is not passing `f` by name: it stands
for a lambda whose body is the call `f(…) over P`, so each part chooses its
own `f` at its narrowed types ([Passing a carved
function](Unions.md#passing-a-carved-function-f-over-p)).

**Filling an implicit parameter** is the same query against a type rather
than an argument list, so it follows the same rule: every visible overload
that fits competes, the most specific signature wins, and no single winner
is an error.

```salvo
struct Foo { n: Int }
fn to_str(f: Foo) -> Str => f { return "?" }     // Foo's text form, in Foo's file

"${List(1, 2)}"           // [1, 2]: std's `to_str(List<T>)`, then its `to_str(Int)`
"${List(Foo { n: 1 })}"   // [?]: the list's, then Foo's own for each element
```

The chosen function's own implicits are filled after it is chosen; if they
cannot be, that is the error, and no other candidate is tried instead.

`to_str` is an operator's function (interpolation calls it), so a second one
for a type cannot be declared outside the type's file: a `to_str(List<T>)`
of your own, or a catch-all `to_str<T>(x: T)`, is an error where it is
written. A rendering of your own takes another name and is passed
explicitly, as `to_str = as_hex` where the implicit is filled. See
[Comparison, equality and hashing](Comparison-and-Hashing.md#one-per-type-where-an-operator-is-declared).

### A call over a union's arms

When no function takes a union argument as a whole, the call is refused, and
`over` runs the overload for whichever arm the argument is: `f(u) over *` on an
`A | B` with an `f(A)` and an `f(B)` is the `when` you would otherwise write
by hand. A function that takes the union whole (one over `A | B`, or a generic
`T`) is an ordinary call and needs no `over`. To say how a union is split,
`f(a, b) over Json | Str else { v }` writes that `when` for you.
[Calling a function with a union](Unions.md#calling-a-function-with-a-union)
has the rules, and [carving a union](Unions.md#carving-a-union-over) the
`over` form, including `f over P`, which passes a carved function where a
function value is wanted and differs from passing `f` by name.
