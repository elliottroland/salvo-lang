# Compile-time functions

## Overview

A struct's structural `cmp` is the same eight lines for every struct: compare
the first field, then the next, then answer zero. Salvo lets the standard
library write those lines *once*, over the fields of any struct, as a
**compile-time function** (`comptime fn`), and lets a type ask for a copy with
one word, `by`:

```salvo
struct Point : Ordered<self> by auto, Hashed<self> by auto, ToStr<self> by auto {
    x: Int,
    y: Int
}

fn main() [use] -> None {
    use StdConsole()
    let p = Point { x: 1, y: 2 }
    let q = Point { x: 1, y: 3 }
    println("${p < q} ${p == q}")    // true false
    println("${p}")                  // Point { x: 1, y: 2 }
}
```

`: Ordered<self> by auto` says: `Point` promises a `cmp`, and its body comes
from `auto`, the module [`std/core/auto`](../../lib/std/core/auto.sv). The
compiler **stamps** that module's `cmp` at `Point`, and the result is an
ordinary function declared on `Point`, exactly as if you had written it. If
you know Rust, this is the job `#[derive(Ord, Hash, Debug)]` does, and in
Kotlin the job a `data class` does for `equals` and `toString`. The
difference is that the derive is ordinary Salvo code in a library, checked
like any other code, and you can write your own.

A `comptime fn` is code over the *shape* of a type. Inside one, `[for field
in T.fields]` unrolls its body once per field, `[if …]` keeps or drops code
per copy, and `a.[field]` reads the field the walk is at. Here is one that
lists a struct's field names, and a declaration that stamps it for `Point`:

```salvo
comptime fn field_names<T is Struct>(value: T) [] -> Str => value {
    let out: Mut Str = Mut Str("")
    [for field in T.fields] {
        [if !field.first] {
            string/append(out, ", ")
        }
        string/append(out, field.name)
    }
    return out
}

fn names(value: Point) [] -> Str by field_names    // answers "x, y"
```

`<T is Struct>` makes `field_names` a template: it is never called itself,
only stamped by `by`. A `comptime fn` *without* a type parameter is the other
kind: it is expanded once, where it is declared, and is then an ordinary
function you call. That is how ordinary code covers every field of a struct,
including fields added later:

```salvo
struct Totals { apples: Int, pears: Int, plums: Int }

comptime fn sum(t: Totals) [] -> Int => t {
    let n = 0
    [for field in Totals.fields] {
        n = n + t.[field]
    }
    return n
}
```

The rest of this page is the detail: what `by` does and whose names a stamped
body sees ([`by`: stamping](#by-stamping)), what a `comptime fn` body may say
([`comptime fn`: what gets stamped](#comptime-fn-what-gets-stamped)), and the
expanded-in-place kind ([A comptime fn expanded in
place](#a-comptime-fn-expanded-in-place)). What the standard groups mean is
[Comparison, equality and hashing](Comparison-and-Hashing.md).

## `by`: stamping

`by X` on an obligation clause says where the group's members come from. `X`
is a module, and for each member the module's `comptime fn` of that name is
**instantiated at this type** (stamped). The result is an ordinary function
declared on the type, exactly as if you had written `fn Point.cmp` yourself: it
is named in the type's namespace (`Point.cmp`, and `cmp(p, q)` reaches it bare),
it travels with the type, an implicit `?cmp` resolves to it, and it carries the
struct's own `export`. Writing `fn Point.cmp` with the same signature beside the
clause is a duplicate.

**A stamped function has the signature it is declared with.** For a clause
that is the group's: `Ordered<self>` on `Point` declares `fn cmp(a: Point, b:
Point) -> Int`, the group member with `self` replaced by the type, with its
parameter names, its defaults, its effect list (none) and its deductions (the
defaults: both parameters kept). The `comptime fn` supplies only the
**body**, and the body is checked against that signature like any other: the
comptime fn's own parameter names, effect list and deduction clause do not
count. A body that prints where the group's member is pure, or moves a
parameter the member keeps, is an error at the clause, in the terms of the
stamp ("in `take` from `derive` for `P`: `v` is kept by default, but the
body moves it …").

**What `X` may be.** `auto` is `std/core/auto`, which holds `cmp`, `eq`,
`hash` and `to_str` for structs and for unions, named by its suffix, as any
module may be (`list/size` is `core/list/size`). Being in `std/core` means it
can be named without an import, and nothing more: **nothing is stamped unless
you ask**. A struct with no clause has no `cmp` and cannot be compared, and
one with no `to_str` does not interpolate. `X` may also be a comptime fn named
directly (`fn cmp(a: P, b: P) -> Int by by_age`). A name that is both a
module and a comptime fn is refused as ambiguous, and `by tag/` (the module: a
trailing `/` names a module on its own) or `by mymod/tag` (the function declared
in `mymod`) says which. Hovering the `by` shows what
it stamps, from where.

**`X` names only what the file can see**: its own module, the modules it
imports (whole, or an item of them), and what is implicitly visible
(`std/core`, and in a test file the module it tests). A derive module of your
own is imported like any other, `import derive` beside `by derive`, and a
module you do not import is no reading of a `by` at all. So a project module
that happens to be called `auto` does not touch the standard library's
`by auto`, nor a file of yours that does not import it. A file that does
import it has two `auto`s in sight and is told so; `by std/core/auto/` settles
it.

**Named unions.** The clause works on a named union too, written after the
alias:

```salvo
struct Manual : ToStr<self> by auto { note: Str }
struct Imported : ToStr<self> by auto { feed: Str, n: Int }
type Source = Manual | Imported : ToStr<self> by auto
```

Each arm needs the function itself, here also from `by auto`, since a value
in an arm is handled by that arm's own one (see [Unions](#unions)). A free union, `Str | Int` or any
`T?`, has no declaration to carry a clause, so it has no functions of its
own; a comptime fn over a struct that holds one reaches its arms through the
field (below).

What a stamp at a union sees ([Unions](Unions.md#stamping-at-a-union)):

- **The order spelled at the stamp site.** A comptime fn sees the union's
  arms in the order they are spelled where it is stamped, for a named union
  (`type Source = Manual | Imported : Ordered<self> by auto`) and for one
  written out (`fn cmp(a: Manual | Imported, b: Manual | Imported) -> Int by
  auto`) alike. A stamped declaration that spells one union more than once
  must spell it the same way each time, arms in the same order; otherwise
  the error names both spellings.
- **Flattened arms.** A named union inside the union stamped at is spelled
  out in place, in its own order: `Json | Str` is stamped as `Num | Txt |
  Nul | Str`.
- **A union written out** can be stamped at, with no alias (`fn key_eq(a:
  Json | Str, b: Json | Str) -> Bool by auto/eq`, or `Point?`): `Union.name`
  is a `Str?`, `None` for it. One that mentions the declaration's own type
  parameters (`fn f<V>(a: V | Int) … by …`) is refused: its arms are read
  where the function is declared, and a type parameter has none.
- **Only your arms.** `by auto` on a union with an arm declared in another
  file is refused, as an operator over it would be.
- **An arm with no function of its own is an error**: the template's call at
  each arm is `eq@[site](a, b)`, and a `@[site]` call never resolves to the
  function being stamped, so an arm with no `eq` takes the next `eq` that
  fits it or none (``in `eq` from `auto` for …: no matching overload for
  `eq(U.A, U.A)`: `eq@[site]` never calls the function being stamped, …``).
  Give the arm its function, or stamp it too:

  ```salvo
  struct A { v: Int }
  struct B : Eq<self> by auto { w: Int }
  type U = A | B : Eq<self> by auto     // an error at `A`, which has no `eq`
  ```

  A recursive struct (`struct Tree : Eq<self> by auto { kids: List<Tree> }`)
  still compares its children: `eq@[site](a.kids, b.kids)` picks `List`'s
  `eq`, and that one's `eq` for the elements, found as any implicit is, is
  the stamp.

**One function at a time.** `by` also works on one function, keeping its full
signature, which is how a type mixes stamped and hand-written members. Here
`Person` is equal by all its fields, and hashes by its name alone, which still
agrees with that equality:

```salvo
struct Person : Hashed<self> {
    name: Str,
    age: Int

    fn eq(a: Person, b: Person) -> Bool by auto
    fn hash(value: Person) -> Long => value { return hash(value.name) }
}
```

The type stamped at is the one the comptime fn's type parameter stands for
in its signature, read off the declaration's: `fn hash(value: Person) -> Long
by auto` against `hash<T is Struct>(value: T)` stamps at `Person`, and `fn
describe() -> Shown<Point> by describe` against `describe<T is Struct>() ->
Shown<T>` at `Point`, though it has no parameter. The written signature is
the function's: its effect list and deduction clause, as written or
defaulted. It has to have the parameter types and return type the comptime fn
has at that type (a mismatch names which), and a body beside `by` is an
error, since the body is what `by` supplies. So a declaration may say more
than the comptime fn does: `fn eq(a: Person, b: Person) -> Bool => !a by
auto` consumes its first argument, and `fn loud(v: Person) [Console] -> Int by
derive` grants a body that prints. A clause is exactly this, once per member,
with the group's signature as the declaration.

**Parameter names.** The parameter names are the comptime fn's: the body is
its body as written, so the declaration spells its parameters the same way.
`std/core/auto`'s `hash` names its parameter `value`, so `fn hash(h: Person)
-> Long by auto` is an error at `h`:

```text
error: `fn hash`'s parameter `h` must be named `value`, as `auto`'s `hash`
       names it
```

Through a clause the declaration is the group's member, which you do not
write, so a comptime fn meant for a group names its parameters as the group's
member does; one that does not is refused once, at the clause.
`std/core/auto`'s templates use the names of `Ordered`, `Eq`, `Hashed` and
`ToStr`.

**A member need not take the type.** A clause names its type itself, so its
members need not take one. A decoder returns the type and takes something
else:

```salvo
import decode

fns FromStrs<T> {
    fn from_strs(args: List<Str>) -> T
}

struct Serve : FromStrs<self> by decode { port: Int, host: Str }
struct Stop : FromStrs<self> by decode { force: Bool }

let s: Serve = from_strs(List("80", "web"))
```

Each struct gets its own `from_strs`, and since they differ only in what they
return, the type the result goes to chooses ([Functions](Functions.md#overloading-by-return-type)).
The standard library's command-line parser works this way:
[`FromArgs<self> by args`](../../lib/std/args.sv#fns-fromargs) in
[`std/args`](../../lib/std/args.sv).

### Stamping for one call

There is no `by` at a call site: an override such as `hash = …` names a
function, and stamping happens where a function is declared. Declare the one
you want under a name of your own, in your module, and pass that:

```salvo
fn point_hash(value: Point) -> Long by auto/hash
fn point_eq(a: Point, b: Point) -> Bool by auto/eq

let seen: Mut Set<Point> = Mut Set(hash = point_hash, eq = point_eq)
```

`by auto/hash` names the comptime fn, because a `by` path names one after the
function it stamps, and `point_hash` is not its name; `fn hash(value: Point)
-> Long by auto` needs no more. The parameters still carry the template's
names (`value`, and `a` and `b`).

### Whose names a stamped body sees

A template's names mean what they mean **where it is written**, private
declarations included, so a derive keeps its helpers to itself and you
import nothing its body uses. A type, an effect or a qualifier the template
names is the template's: one of yours with the same name does not change it.

Functions are different, because some of a template's calls are meant to
reach yours: the `cmp` of a field's type is declared beside that type, in
your module, where the template's file cannot see it. So a function name in a
template says which place it means:

- **`module/name`**: the one the template's file sees in that module, as
  anywhere else ([Functions](Functions.md#saying-which-one-you-meant)):
  `compare/mix_hash(h, x)`, `string/append(out, " ")`.
- **`name@[site]`**: the one the code it is stamped into sees, as a bare
  `name` written there would reach it, the stamped fn's own implicits
  included and its declared parameters not: `cmp@[site](a.[field],
  b.[field])`. It **never resolves to the function being stamped**; a
  template that means to call itself writes **`name@[site canbe self]`**
  (`self` names the stamp), and a call that then hands the stamp its own
  values gets the warning any such call gets
  ([Functions](Functions.md#calls-that-never-end)). Only the call's own
  candidates leave the stamp out: what the function it picks fills its
  implicits with is found as usual, so a recursive type still recurses
  through its containers.
- **A bare `name` the template's file cannot see** is the site's: there is
  nothing else it could mean.

A bare `name` the template's file *can* see is an error at the template,
whether or not the site sees one too, because the template has not said
which it means:

```text
error: `mix_hash` is visible where `hash` is written, so a template has to say
       which `mix_hash` it means: `compare/mix_hash` for the one it sees, or
       `mix_hash@[site]` for the one the stamping site sees
```

Positions where the template writes no name (an interpolation's `to_str`,
an operator's `cmp` or `eq`, a `for`'s `next`) are the site's, as they would
be in code written there. A type's name called as a constructor
(`Mut Str("…")`) is the type's, so it needs no selector. A comptime fn
expanded in place (below) is stamped nowhere: its names are ordinary, and
`@[site]` is an error in it.

### Where the errors land

A stamped body resolves a `hash` per field, so a field with no `hash` (a
`Double`, a function value, a struct that never opted in) fails in the copy
for that field, and the error is reported **at that field**, prefixed with
what was being stamped:

```text
error: in `hash` from `auto` for `Reading.value: Double`: no matching overload
       for `hash(Double)`
  23 |     value: Double
           ^^^^^^^^^^^^^
```

A stamping can also be refused outright: `std/core/auto`'s `hash` refuses a
`canbe Mut` struct, because a key that can change while a collection holds it
corrupts the collection, and that refusal lands at the clause.

## `comptime fn`: what gets stamped

A `comptime fn` with a bound type parameter is a function over a **kind** of
type rather than a type. Its one type parameter is bound with `is` to an arm
of `Kind`, `<T is Struct>`, `<T is Union>` or `<T is Tuple>` (the same test a `when` arm
makes), and inside its body the compile-time syntax is legal. A bounded
comptime fn is **stamped**, and is not callable: it exists to be instantiated
by `by`, and by the time the program is checked every use of one has been
stamped and the comptime fn itself is gone. (A comptime fn *without* a bound
is expanded in place and is callable; see [A comptime fn expanded in
place](#a-comptime-fn-expanded-in-place).)

Here is `std/core/auto`'s [`cmp`](../../lib/std/core/auto.sv#fn-cmp) for
structs, in full:

```salvo
export comptime fn cmp<T is Struct>(a: T, b: T) [] -> Int => a, b {
    [for field in T.fields] {
        let c = cmp@[site](a.[field], b.[field])
        if c != 0 {
            return c
        }
    }
    return 0
}
```

Its signature is checked against the declaration it is stamped into, by
position: at `Point`, `(a: T, b: T) -> Int` has to be the declaration's
`(Point, Point) -> Int`. Its names, its `[]` and its `=> a, b` describe this
body only; the stamped function's are the declaration's.

A `comptime fn` may be declared in a namespace with a dotted head, as any
function may ([Names and modules](Names-and-Modules.md#namespaces)):
`comptime fn Struct.cmp<T is Struct>` and `comptime fn Union.cmp<T is Union>` put
the template for each kind under the namespace of that kind. A `by` clause and a
comptime call name a template by its last segment, `by auto` and `[cmp(…)]`, so
a template in a namespace is found the way one at the top of a module is. A
comptime function is not a constructor: `constructor comptime fn` is an error.

### Walking the fields: `[for …]`

Three things in that body are compile-time:

- **`T.fields`** is the struct's fields, in declaration order, and `[for …]`
  unrolls the loop: one copy of the body per field, each checked with that
  field's type concrete. So `cmp@[site](a.[field], b.[field])` in the copy
  for `x` is an ordinary call `cmp(a.x, b.x)` at your site, resolved like any
  other, and a field with no `cmp` fails there. (`@[site]` says the `cmp`
  meant is the one your code sees, not one `std/core/auto` sees; see
  [Whose names a stamped body sees](#whose-names-a-stamped-body-sees).)
- **`a.[field]`** reads the field the enclosing `[for …]` is at. Inside a
  struct literal, `[field]: value` is the same entry.
- **`[...for p in seq] { entry }`** fills a list: in a struct literal's
  entries or a call's arguments it contributes one entry or one argument per
  element, the way `...xs` contributes a list's elements, and its body is an
  entry, not statements. A plain `[for …] { … }` repeats statements.
- The binder exposes **`field.name`** (a string literal), **`field.type`**
  (the type itself, whose **`field.type.kind`** is what kind of type it is),
  **`field.index`**, **`field.first`**, **`field.last`**,
  **`field.default`** and **`field.docs`** (below); the bound parameter
  exposes **`T.name`**, **`T.docs`** and **`T.mutable`**. `to_str` uses
  them:

```salvo
export comptime fn to_str<T is Struct>(value: T) [] -> Str => value {
    let out: Mut Str = Mut Str("${T.name} {")
    [for field in T.fields] {
        [if field.first] {
            string/append(out, " ")
        } else {
            string/append(out, ", ")
        }
        string/append(out, "${field.name}: ${value.[field]}")
    }
    string/append(out, " }")
    return out
}
```

### Conditions: `[if …]`

`[if …]` keeps or drops a branch per instantiation, and the dropped branch is
never checked. Its conditions are compile-time facts: `field.first`,
`field.last`, `field.name == "value"` or `field.name is "a" | "b"`,
`x.index == y.index` (and the other orderings), `T.mutable`, `field.type is
Str` (a type, up to aliases), and `field.type.kind is Struct` (a kind: an arm of
`Kind`, below). Each `is` has a `!is`, and conditions combine with `&&`, `||`,
`!` and parentheses, as ordinary conditions do:

```salvo
[if field.type.kind is Struct && !field.last] { … }
[if field.name !is "id" | "created_at"] { … }
[if a.name == b.name] { … }               // binders of two walks
```

`[for …]` and `[if …]` also take a terminal `...` body, as `for` and `if` do:
the rest of the enclosing block becomes the body, so a filter inside a walk is
one line:

```salvo
[for field in T.fields] {
    [if field.name !is "id" | "created_at"] ...
    let c = cmp@[site](a.[field], b.[field])
    if c != 0 { return c }
}
```

`[if cond] ... else { … }` keeps the braced `else` when the condition fails, as
`if cond ... else { … }` does. A `[when …]` takes no `...`: it has several
arms, and the rest of the block is one body.

**Scopes.** Each of these bodies is a scope, as the ordinary body it becomes
is: what a `[for …]` copy, an `[if …]` branch or a `[when …]` arm declares is
gone after it, and it may not reuse a name that is visible there.

### A head as a value

An `[if …]` or a `[when …]` can stand where a value goes. Each copy keeps one
of its bodies, and the expression's value is that body's, read as a
[block](Control-Flow.md#blocks): its statements run, and its last line is the
value. So a value that depends on the field's kind needs no variable assigned
in every arm:

```salvo
comptime fn to_json<T is Struct>(t: T) -> Json {
    let value = Mut Map<Str, Json>()
    [for field in T.fields] {
        let json_value = [when field.type.kind] {
            is Struct { to_json@[site](t.[field]) }
            is Union { to_json@[site](t.[field]) }
            is Tuple { [to_json(t.[field])] }
            is Opaque { to_json@[site](t.[field]) }
            is FnType { refuse!("Cannot encode a function as JSON") }
        }
        value.(map/put)(field.name, json_value)
    }
    return Json.Object { value }
}
```

and `[if field.last] { "" } else { ", " }` is a separator. In each copy the
value has the type of the one body kept, so `json_value` is a `Json` in every
copy; where the template is declared its body is not type-checked (see
[Errors in a template](#errors-in-a-template-and-errors-at-a-stamp)), so the
arms need not agree there, though a `[when]` must still cover every kind. An
arm that refuses is the refusal: the stamp reports it, and nothing else. An
`[if]` with no `else` whose condition does not hold keeps nothing to be the
value, which is an error at the stamp that asks for the `else`. A `[for …]`
or a `[let …]` keeps no single body, so neither is a value.

### Splices: brackets

**Brackets mark a splice.** A bracket is where expansion puts a comptime
value into the code's structure, as something that is not a value:
`a.[field]` and `[field]: …` turn a `Field` into a field name, and
`[field.type]` turns it into a type, wherever a type is written:

```salvo
[for field in T.fields] {
    let value: [field.type] = decode<[field.type]>(text)
    let seen: List<[field.type]>? = None
}
```

and as a struct literal's head, `[arm.type] { … }`. After `is`, it tests what
the type says, its qualifiers and then its base, so a value parsed as an
`Int` can be checked against the field's own `InRange(1, 65535) Int` and is
narrowed to it:

```salvo
[if field.type is Int] {
    let v = string/parse_int(text) ?: unreachable!()
    if v is [field.type] {
        return v                    // an `InRange(1, 65535) Int`
    }
}
```

A bare `field.type` in a type position is an error naming the bracketed
form. Declared names need no bracket, because they already are types: `T`,
and a pattern binder such as `<E>` below, read the same in the body as in any
generic fn. Values need none either: `field.name` and `"${T.name}"` are
constants an expression already accepts. The heads `[for …]`, `[if …]` and
`[when …]` are bracketed for a related reason, that the same text without
them is a runtime loop or test; inside a head, `field.type is Str` and
`[when field.type]` stay bare.

### Defaults and doc comments

**`field.default` is the field's declared default**, `= 8080` in `port: Int =
8080`, and `None` for a field that declares none. It is evaluated where the
struct is declared, so a default that calls a private function of its module
works from a comptime fn anywhere. `[if field.default is None]` tells the two
cases apart:

```salvo
[for field in T.fields] {
    [if field.default is None] {
        string/append(out, "${field.name} (required)\n")
    } else {
        let d: [field.type]? = field.default
        …
    }
}
```

A field declared `= None` has a default, which is `None`.

**`field.docs` is the field's doc comment**, the `//` lines above it joined as
hover shows them (the prose, without its tags), and `None` where there is
none; `arm.docs` is the comment of the declaration an arm names, and `T.docs`
the type's own. Both `.default` and `.docs` are one thing or the other in
each copy, so test them in a head (`[if field.docs !is None]`) rather than
with `?:`:

```salvo
[for field in T.fields] {
    [if field.docs !is None] {
        string/append(out, "  --${field.name}  ${field.docs}\n")
    }
}
```

### A type and its kind

A kind is a type's: what kind of type a field has is a member of its type,
`field.type.kind`, as it is `arm.type.kind` for an arm and `index.type.kind`
for a tuple element. A binder has no `.kind` of its own. The type and its
kind are still apart on purpose: `field.type is Union` compares the field's
type with a type called `Union`; `field.type.kind is Union` asks whether the
field's type is a union. A program is free to declare a type called `Union`.

### Field names

`field.name` is not just any string: it is one of the struct's field names, a
literal of the union `"x" | "y"` for a `Point`. Testing it against a name the
struct does not have is an error, and `[when field.name]` dispatches on it the
way an ordinary `when` dispatches on a literal union, **exhaustively**:

```salvo
[when field.name] {
    is "sub_commands" | "groups" { }
    is "bools" | "strs" | "ints" {
        for arg in args.[field] { … }
    }
}
```

Like any `when` with a subject it takes no `else`: every field has to be
named by some arm. Add a field to the struct and this stops compiling until
you decide what the code does with it, which is the point: the function stays
exhaustive over the struct's fields. (A stamped comptime fn cannot do this
over `T`'s fields; see [Type patterns](#type-patterns).)

### Refusing an instantiation

A comptime fn can **refuse** an instantiation, with a message in the caller's
terms. `std/core/auto`'s [`hash`](../../lib/std/core/auto.sv#fn-hash):

```salvo
export comptime fn hash<T is Struct>(value: T) [] -> Long => value {
    [if T.mutable] {
        refuse!("a `Mut`-capable struct can change while a collection holds it, so it cannot be a key: drop `canbe Mut`, or hash by hand")
    }
    let h = 17L
    [for field in T.fields] {
        h = compare/mix_hash(h, hash@[site](value.[field]))
    }
    return h
}
```

### Unions

A comptime fn over a union walks its arms. `[when value] { [arm] { … } }`
dispatches on a union value: the one written arm is stamped once per declared
arm, with `value` standing for that arm's payload inside (a binder the stamp
makes, as a `let` binds), producing an ordinary exhaustive `when`. `None` is an arm like
any other, with `arm.type` `None`:

```salvo
export comptime fn to_str<T is Union>(value: T) [] -> Str => value {
    [when value] {
        [arm] {
            [if arm.type is None] {
                return "None"
            } else {
                return to_str@[site](value)
            }
        }
    }
}
```

`T.arms` walks them as a sequence, and `arm.index` is the arm's position as
the union is spelled where it is stamped, its named unions flattened, which is
how the union `cmp` orders across arms. `eq` and `hash` tell arms apart by
type instead, so they do not depend on it: each arm is walked once, so the same
position is the same type, and `arm.type_hash` is a `Long` constant of the
arm's type, the same wherever that type is an arm, which the union `hash`
mixes in.
A union field of a struct is reached the same way, through `value.[field]`.

**Building an arm.** In the copy for each arm, a struct arm is a struct
literal headed by the arm's type, a qualified arm is a call to its claim's
constructor, and `None` is `None`:

```salvo
comptime fn first() [] -> Pick {                 // type Pick = A | Ok Str | None
    [for arm in Pick.arms] {
        [if arm.type.kind is Struct] {
            return [arm.type] { [...for f in arm.type.fields] { [f]: make() } }
        }
        [if arm.type is Ok *] {
            return [arm.type]("text")            // `Ok<Str>("text")`
        }
    }
    return None
}
```

**Literal unions.** A literal union's members are one arm at run time, but
comptime can walk them: `[for lit in field.type.literals]` makes one copy per
member, in declaration order, with `lit.value` the member itself:

```salvo
// output: "json" | "text"
[for lit in field.type.literals] {
    if s == lit.value {
        return lit.value                     // a `"json" | "text"`
    }
}
```

`lit.name` is its text, and `lit.index`, `lit.first` and `lit.last` are as
for fields. A named alias walks the same way: `[for lit in Level.literals]`.

### Tuples

A comptime fn over a tuple is bound `<T is Tuple>`, and walks the elements by
position: `[for index in T.indices]` makes one copy per element, and
`t.[index]` reads the element, `t.0` in the first copy and `t.1` in the
second, as if you had written it:

```salvo
comptime fn to_json<T is Tuple>(t: T) -> Str {
    let json = Mut Str("[")
    [for index in T.indices] {
        json.(string/append)(to_json@[site](t.[index]))
        [if !index.last] {
            json.(string/append)(", ")
        }
    }
    json.(string/append)("]")
    return json
}

fn to_json(t: (Str, Int)) -> Str by to_json      // ("a", 1) is ["a", 1]
```

A tuple has no declaration to carry a clause, so it is stamped at by a
declaration whose parameter is the tuple type, as above, or at a `type`
naming one (`type Pair = (Int, Int)`). Of the comptime fns named `to_json`,
the tuple picks the `<T is Tuple>` one, as a struct picks the `<T is Struct>`
one, so one module can hold both: a struct's `to_json` reaches a tuple field
through `to_json@[site](t.[field])`, which finds the declaration above, or,
with no declaration per tuple type, through a
[comptime call](#expanding-another-template-a-comptime-call)
`[to_json(t.[field])]`.

The binder is an [`Index`](../../lib/std/core/comptime.sv#struct-index):
`index.index` is the position from zero, `index.first` and `index.last` are
as for fields, `index.type` is the element's type (`[index.type]` as a
type, `[if index.type is Int]` as a test) and `index.type.kind` its kind. An
element has no name, so there is no `index.name`, and `T` has no `.name`
either. An ordinary call with a tuple argument does not stamp anything by
itself: as for structs, only a `by` declaration does, or a comptime call in a
template (next section).

A declaration can also stamp at a tuple of its own type parameters, for every
pair at once. The copy for an element of type `A` has nothing to call but
what the caller hands in, so the declaration writes those implicits itself,
one per element, as a hand-written generic function would:

```salvo
fn to_json<A, B>(t: (A, B), ?to_json: (A) -> Str, ?to_json: (B) -> Str) -> Str by to_json

fn to_json<A, B, C>(t: (A, B, C), ?to_json: (A) -> Str, ?to_json: (B) -> Str, ?to_json: (C) -> Str) -> Str by to_json
```

The template's `to_json@[site](t.[index])` for the element of type `A` then
calls the `?to_json: (A) -> Str` the declaration takes, and a call such as
`to_json(("a", (1, "b")))` fills both implicits where it is made, the inner
`(Int, Str)` through the same declaration (see
[Implicit Parameters](Implicit-Parameters.md#one-name-may-stand-for-two-implicits-at-different-types)
for two implicits of one name). Each arity needs its own one-line
declaration. In these copies an element's kind is `Generic`, which an `is
Opaque` arm covers, and `index.type` is the type parameter itself. A concrete
declaration beside them, such as `fn to_json(t: (Str, Int)) -> Str by
to_json`, is the more specific overload and is chosen for its type.

The implicits are part of the declaration's signature and are not matched
against the template's parameters. Nothing checks them separately: leave one
out and the copy that needed it reports the ordinary error at its element,
`no matching overload for to_json(A)`, as any stamped body's errors are
reported.

### Expanding another template: a comptime call

Inside a comptime fn, a call written whole in brackets, `[to_json(t.[field])]`,
is a **comptime call**: the template named `to_json` is stamped at the type of
the first argument, and the expression is an ordinary call of what it stamped.
The brackets enclose what is expanded, the whole call, as they enclose a
binder elsewhere. A struct template can then print a tuple
field with the tuple template, and a nested tuple with that template again,
without a `fn … by` for each tuple type:

```salvo
comptime fn to_json<T is Struct>(t: T) -> Str {
    let json = Mut Str("{")
    [for field in T.fields] {
        json.(string/append)("\"${field.name}\": ")
        [when field.type.kind] {
            is Struct { json.(string/append)([to_json(t.[field])]) }
            is Tuple { json.(string/append)([to_json(t.[field])]) }
            is Opaque { json.(string/append)(to_json@[site](t.[field])) }
            is Union { json.(string/append)("null") }
            is FnType { json.(string/append)("null") }
        }
        [if !field.last] {
            json.(string/append)(", ")
        }
    }
    json.(string/append)("}")
    return json
}

comptime fn to_json<T is Tuple>(t: T) -> Str {
    let json = Mut Str("[")
    [for index in T.indices] {
        let x: [index.type] = t.[index]
        [when index.type.kind] {
            is Tuple { json.(string/append)([to_json(x)]) }
            is Struct { json.(string/append)([to_json(x)]) }
            is Opaque { json.(string/append)(to_json@[site](x)) }
            is Union { json.(string/append)("null") }
            is FnType { json.(string/append)("null") }
        }
        [if !index.last] {
            json.(string/append)(", ")
        }
    }
    json.(string/append)("]")
    return json
}

struct Person {
    name: Str,
    pair: (Str, (Int, Int))
}

fn to_json(t: Person) -> Str by to_json      // {"name": "Ann", "pair": ["a", [1, 2]]}
```

Of the comptime fns of that name, the call picks the one whose bound kind is
the argument's, as `by` does: a struct type stamps the `<T is Struct>` one, a
named union the `<T is Union>` one, a tuple the `<T is Tuple>` one. An `@`
narrows the choice to a module's, as `by module/name` does
(`[json/to_json(t.[field])]`); without one, two visible templates of the kind
are an error that asks for it. The templates are the ones the file that
writes the call can see.

What the expansion stamps is a **hidden function**: the template's signature
with its type parameter replaced by the argument's type, and the template's
body for it, declared in the module of the `by` that started the stamping,
once per template and type however many calls reach it. It has no name you
can write, so it is in no overload set: `to_json(("a", 1))` in ordinary code
does not find it, and it never collides with a `to_json` you wrote. Because
it is a function, a type that reaches itself (a union whose struct arm holds a
list of the union, say) expands once and the copies call it.

The expansion has no type checker to ask, so the argument has to be one whose
type it knows: a binder's read (`t.[field]`, `t.[index]`), a parameter of the
comptime fn, or a local that declares its type (`let x: [index.type] =
t.[index]`). In the arm of a `[when value]`, `value` is the arm's payload type,
as the generated binder of the `when` it unrolls into makes it; a parameter read
anywhere else is its declared type. A type no template stamps (a basic, opaque or function type,
an unnamed union such as `Str?`) is an error that says to write an ordinary
call `to_json@[site](…)` for it, and so is a type that mentions a type
parameter: in a stamp at a generic tuple, an element of type `A` is the
implicit's to print.

The stamped template sees what a template stamped by that `by` would see:
`to_json@[site]` in it is the site of the `by`, however deep the nesting, and
not the module the nested template is written in. Its errors are reported at
that `by`, with the note naming the nested template's line. A plain
`to_json(…)` or `to_json@[site](…)` is unchanged, an ordinary call resolved
where it is stamped.

### The model: `std/core/comptime`

Everything a comptime fn may know about a type is declared, as compile-time
structs in [`std/core/comptime`](../../lib/std/core/comptime.sv) (abridged
here; the module page documents each member):

```salvo
comptime struct Struct  { name: Str, fields: List<Field>, mutable: Bool, docs: Str? }
comptime struct Union   { name: Str, arms: List<Arm>, docs: Str? }
comptime struct Tuple   { elems: List<Type>, indices: List<Index> }
comptime struct FnType  {}
comptime struct Basic   { name: Str }      // declared `intrinsic type`
comptime struct Generic { name: Str }      // a type parameter of the struct being stamped
comptime type Opaque = Basic | Generic
comptime type Kind   = Struct | Union | Tuple | FnType | Opaque
comptime struct Type  { kind: Kind }  // a type itself, and what kind of type it is
comptime struct Value {}      // a declared value, such as a field's default

comptime struct Field   { name: Str, type: Type, index: Int, first: Bool, last: Bool,
                          default: Value?, docs: Str? }
comptime struct Arm     { name: Str, type: Type, index: Int, first: Bool, last: Bool,
                          docs: Str? }
comptime struct Literal { value: Value, name: Str, index: Int, first: Bool, last: Bool }
comptime struct Index   { index: Int, first: Bool, last: Bool, type: Type }
```

The bound `T` is a [`Struct`](../../lib/std/core/comptime.sv#struct-struct),
a [`Union`](../../lib/std/core/comptime.sv#struct-union) or a
[`Tuple`](../../lib/std/core/comptime.sv#struct-tuple); a `[for …]`
binder is a [`Field`](../../lib/std/core/comptime.sv#struct-field), an
[`Arm`](../../lib/std/core/comptime.sv#struct-arm), a
[`Literal`](../../lib/std/core/comptime.sv#struct-literal) or an
[`Index`](../../lib/std/core/comptime.sv#struct-index); `field.type` is the
type itself, a [`Type`](../../lib/std/core/comptime.sv#struct-type), and
`field.type.kind` is a [`Kind`](../../lib/std/core/comptime.sv#type-kind). These exist at compile time only: the compiler fills them, nothing
constructs one, and naming one in an ordinary type position is an error. But
they are ordinary declarations to read, and the language server shows them:
hovering `T`, `field` or `field.index` inside a comptime fn body answers
`T is Struct`, `field: Field`, `field.index: Int`.

Because `Kind` is a union, a comptime fn that treats kinds of field
differently dispatches on it with an ordinary `when`, exhaustive over the
arms and, like any `when` with a subject, with no `else`:

```salvo
[when field.type.kind] {
    is Struct { … }
    is Union  { … }
    is Tuple  { … }
    is FnType { … }
    is Opaque { … }
}
```

`Opaque` is a type the comptime fn cannot look inside (an `Int`, a type
parameter, or an `opaque struct` from another module), and `is Opaque`
matches either of its arms, `Basic` and `Generic`, when the body does not
care which. The exhaustiveness is deliberate: when the language gains a kind,
every comptime fn that did not consider it stops compiling rather than
silently skipping it.

### Type patterns

The type after `field.type is` is a **pattern**. `*` stands for any type, at
any depth, so one test can pick out every field of a shape:

```salvo
[if field.type is List<*>] { … }          // any list
[if field.type is List<Arg<*>>] { … }     // a list of any `Arg`
[if field.type is *?] { … }               // any optional
```

`X?` matches any union with a `None` arm, `X` standing for the others, so
`*?` is every optional, `("low" | "high")?` included.

**Binders.** When the body needs the part a `*` stood for, name it: declare a
**binder** before the pattern, the way a function declares its type
parameters, and use it as a type in the branch:

```salvo
[if field.type is <E> List<E>] {
    let first: E? = None
    [if E is Int] { … }
}
```

A binder is the part as written, qualifiers and all; it is a type, so it has
a `.kind` as a field's type does (`[if E.kind is Union]`), and it is in scope only in the branch the
test guards. Under `||` or `!` the test proves nothing about the branch, so a
binder there is an error. Writing the same binder twice constrains:
`<K> Pair<K, K>` matches only a pair of one type. On the right of `&&` a
binder from its left is in scope: `[if field.type is <S> S? && S.kind is
Struct]`. Matching ignores the type's qualifiers (a `List<Int> canbe Mut`
field is a `List<*>`) unless the pattern writes some, and a union matches arm
by arm, in order.

**Qualifiers in a pattern.** A pattern that writes a qualifier requires it,
and a lowercase binder reads its constant:

```salvo
[if field.type is <lo, hi> InRange(lo, hi) *] {
    string/append(out, " (${lo}..${hi})")   // " (1..65535)" for `InRange(1, 65535) Int`
}
```

**Dispatching by pattern.** `[when field.type]` tries the arms in order:

```salvo
[when field.type] {
    is <E> List<E> { … }
    is <K, V> Map<K, V> { … }
    is Str { … }
    is * { … }
}
```

Like any `when` with a subject, it must cover what its subject can be, and it
takes no `else`: `is *` is the arm for every type the ones above it did not
match. No list of patterns covers *every* type, but a walk over a struct's
fields (or a union's arms) meets only the types that struct has, so each one
either finds its arm or is reported by name:

```salvo
// error: no arm of this `[when f.type]` matches `Int?`, which `f.type` is here
[when f.type] {
    is List<*> { … }
    is Str { … }
}
```

`[when field.type.kind]` is the dispatch that is exhaustive over every type at
once.

That check needs the fields in view, so a **stamped** comptime fn (`<T is
Struct>`, whose `T` is only known where it is stamped) cannot dispatch on
`[when f.type]` or `[when f.name]` over `T`'s fields at all: it dispatches on
`[when f.type.kind]`, or tests one type at a time with `[if f.type is …]`.

### Describing a declaration: comptime qualifiers

A comptime fn sometimes needs a fact about a field that its type does not
carry: the short flag a parser accepts for it, or that it is positional. A
**comptime qualifier** says it, written before the field's name:

```salvo
export comptime qualifier Short(c: Char) for Field
export comptime qualifier Positional for Field
export comptime qualifier Named(name: Str) for Struct

Named("srv")
struct Serve {
    Short('p') port: InRange(1, 65535) Int = 8080
    Positional files: List<Str>
}
```

Its subject is `std/core/comptime`'s `Field` (written before a field's name)
or `Struct` (written before a struct, ahead of `export`, on its line or the
line above). It has no body and claims nothing about a value: `port` is an
ordinary `InRange(1, 65535) Int`, and `Short` exists only where it is written
and for the comptime code that reads it. Its slots hold constants: an `Int`,
a `Char` or a `Str`. [`std/args`](../../lib/std/args.sv) declares these
three, and `Subcommand`, for its command-line parser; see
[`Short`](../../lib/std/args.sv#qualifier-short) and the others there.

Comptime code tests for one with `is`, and reads its constants through a
lowercase binder declared before it:

```salvo
[for field in T.fields] {
    [if field is <c> Short(c)] {
        string/append(out, "-${c} ")    // "-p "
    }
    [if field !is Positional] {
        string/append(out, "--${field.name}")
    }
}
[if T is <n> Named(n)] { … }            // a struct's own
```

### Computing in a head: `[let]` and the compile-time functions

A head is a small expression language over the model, so a comptime fn can
state a rule about a declaration as a whole: that a struct marks exactly one
field as its key, say. `[let name = …]` holds a compile-time value for the
rest of the block, and a head may call the functions
[`std/core/comptime`](../../lib/std/core/comptime.sv) declares for it:
[`size`](../../lib/std/core/comptime.sv#fn-size),
[`get`](../../lib/std/core/comptime.sv#fn-get),
[`filter`](../../lib/std/core/comptime.sv#fn-filter),
[`count`](../../lib/std/core/comptime.sv#fn-count),
[`any`](../../lib/std/core/comptime.sv#fn-any) and
[`all`](../../lib/std/core/comptime.sv#fn-all), with lambdas over the
elements:

```salvo
export comptime qualifier Key for Field

comptime fn key_name<T is Struct>(value: T) [] -> Str => value {
    [let keys = filter(T.fields, (f) -> f is Key)]
    [if size(keys) != 1] {
        refuse!("`${T.name}` marks ${size(keys)} fields as `Key`; mark exactly one")
    }
    [for f in keys] ...
    return f.name
}
```

`[for x in …]` walks any list of fields, arms or literals, so the walk over
`keys` is a walk over the marked fields only. An element keeps its declared
`.index`, `.first` and `.last`: they describe where it is declared, not
where it is in the list. A head has the ordinary operators (`&&`, `||`, `!`,
comparisons, and arithmetic on `Int`s and `Long`s), and a `refuse!` message
may interpolate what a head computes.

The values exist only while the compiler stamps. A `[let]` holding a field
is a binder from then on (`m.[f]`, `f.name`), and one holding a number, a
`Bool` or a `Str` reads as that literal in code; a list or a type is for
heads only. A head sees only these functions: an ordinary `size` in scope is
an error there, so the two are never confused. Mistakes in a head (comparing
a list with a number, say) are reported where the comptime fn is stamped, as
every mistake in a template is. Evaluation always ends: a head has no loops,
and these functions walk lists the compiler built.

### A comptime fn expanded in place

A `comptime fn` with no type parameter is **expanded in place**: it is its own
single instantiation, expanded once where it is declared, and from then on an
ordinary function. One use is handling one field by hand while the rest stay
structural, such as a `Double` that needs a total order:

```salvo
struct Reading : Ordered<self> {
    sensor: Str,
    unit: Str,
    value: Double

    comptime fn cmp(a: Reading, b: Reading) -> Int => a, b {
        [for field in Reading.fields] {
            [if field.name == "value"] {
                let c = total_cmp(a.value, b.value)    // a total order of your own
                if c != 0 { return c }
            } else {
                let c = cmp(a.[field], b.[field])
                if c != 0 { return c }
            }
        }
        return 0
    }
}
```

A field name no field has is an error at the declaration.

**Covering every field.** The other use is ordinary code that has to cover
**every field of a struct**. Because an expanded-in-place comptime fn is an
ordinary function once expanded, ordinary code calls it, and because its body
is unrolled over the fields the struct has *now*, a field added later is
covered without anyone remembering to add it. When a function must stay
exhaustive over a struct's fields, writing it as a comptime fn is how to
guarantee that:

```salvo
struct Totals { apples: Int, pears: Int, plums: Int }

comptime fn sum(t: Totals) [] -> Int => t {
    let n = 0
    [for field in Totals.fields] {
        n = n + t.[field]
    }
    return n
}

fn report(t: Totals) [Console] => t {
    println("${sum(t)} pieces of fruit")
}
```

The type a comptime construct names (`Totals` in `Totals.fields`) is a type
name like any other: it must be declared in the module or imported where it
is written. A mistake in a comptime construct is reported where it is
written, once; an error in one unrolled copy is reported there too, on the
code as written, saying which copy failed: ``when `field` is `groups`
(`Map<Str, ArgGroup>`): no matching overload for `print_help(Map<Str,
ArgGroup>)` ``.

**Generic comptime fns.** An expanded-in-place comptime fn may be
**generic**, and stays generic. A generic struct's fields are walked at an
*instance* (`Arg<T>.fields` with the function's own `T`, or
`Arg<Int>.fields`), so each field's type comes out with the arguments in
place (`default: T?`). The body is then checked like any generic function's:
`T` is opaque, and interpolating a `T` needs a `?to_str`. Put together with
an exhaustive `[when field.name]`, this is a function every field of a
generic struct has to be considered by:

```salvo
struct Arg<T> {
    short_name: Str? = None
    description: Str? = None
    required: Bool = false
    default: T? = None
}

comptime fn describe<T>(arg: Arg<T>, ?to_str: (x: T) -> Str) -> Str => arg {
    let detail = Mut Str("\t")
    [for field in Arg<T>.fields] {
        [when field.name] {
            is "short_name" | "description" {
                if arg.[field] is Some value {
                    detail.append("${value} ")
                }
            }
            is "required" {
                detail.append(if arg.required { "(Required)" } else { "(Optional)" })
            }
            is "default" {
                if arg.default is Some value {
                    detail.append(" (default: ${value})")
                }
            }
        }
    }
    return detail.to_str()
}
```

Add a field to `Arg` and `describe` stops compiling until it says what to do
with it.

### Your own module

`std/core/auto` is not special. A module of your own holding
`comptime fn cmp<T is Struct>(…)`, `eq` and `hash`, comparing an `id` field
only, say, is reached by `import ids` and `by ids`, for every entity in a
program. A comptime fn is like an `intrinsic fn` in what it writes down (its
effect list, deductions and return type), and one that a `fns` member is
fulfilled by must be effect-free, since an implicit parameter may resolve to
it.

## Errors in a template, and errors at a stamp

A template is checked where it is written, whether or not anything stamps it.
A head that reads a name nothing declared, such as `[for field in t.fields]`
(fields are read from the type, `T.fields`, not from a value of it), and a
template with a result type that can fall off its end, are errors at the
template, reported once rather than at every `by` site.

What needs the type to know is the stamp's: a `[when field.type.kind]` met a kind it
has no arm for, a `refuse!`, a call with no overload at a field's type. Those
land at the `by` site, where the author can act, and say which line of the
template raised them:

```text
error: `Person` refused: Cannot encode a function (from comptime fn `describe`, main.sv:15:25)
```

## Generic structs

A `by auto` on a **generic struct** works: `struct Wrapper<T> : Ordered<self>
by auto { value: T, n: Int }` stamps `fn cmp<T>(a: Wrapper<T>, b: Wrapper<T>,
?Ordered<T>)`, since the copy for a field of type `T` has nothing to compare
it by but what the caller hands in. Each type parameter a field mentions gets
the group (`?Eq<T>` for `eq`, `?Hashed<T>` for `hash`, `?ToStr<T>` for
`to_str`), and the `n: Int` beside it still reaches the ordinary `cmp`.
Calls, operators and interpolation fill those implicits as they would any
function's, and so does passing such a function as a *value*: `takes(eq)`
with `eq` stamped for `Wrapper<T>` is a function of two `Wrapper<Str>`s, its
`?Eq<Str>` filled where it is passed, as a `Set<Wrapper<Str>>` needs for its
`hash`.

A clause can only add the groups `std/core/auto` knows. A written `fn … by`
declaration at a generic struct works for any template, because it names the
implicits itself, as a declaration at a generic tuple does:

```salvo
struct Wrapper<T> {
    value: T,
    n: Int
}

fn to_json<T>(t: Wrapper<T>, ?to_json: (T) -> Str) -> Str by to_json
```

The struct is written at the declaration's own parameters, and the copy for
`value` calls the `?to_json: (T) -> Str` the declaration takes. Written at
concrete arguments, as in `fn to_json(t: Wrapper<Int>) -> Str by to_json`, it
is an ordinary stamp at that instance. A written declaration at a generic
`type`, a union or an alias of a tuple, is not supported yet: its arms are
not read at the declaration's arguments, so its fulfilment is written by
hand.

## Not there yet: stamping at a call

An ordinary call is never stamped: the comptime call above exists only inside
a template, where the expansion knows the argument's type. Recorded rather
than shipped: `eq by auto` at an ordinary **call**, supplying an implicit by
stamping, which is how a tuple would get an identity. It is in ROADMAP.md.
