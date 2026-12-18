# Names and modules

## Overview

Every function in a Salvo program has a **full name** made of three parts: the
module it is declared in, an optional namespace, and its own name. Inside a
module the parts are joined with `.`:

```salvo
shop.Person.cmp          // module shop, namespace Person, function cmp
std.core.seq.map         // module std.core.seq, no namespace, function map
```

What makes full names affordable to write is that **a use may write any
trailing part of one**, down to the bare name, and the arguments then choose
among the functions that share what was written. Functions in different
namespaces and different modules may share a name freely.

```salvo
// shop/shapes.sv
export struct Circle { r: Double }
export struct Square { side: Double }

export namespace Circle {
    fn area(c: Circle) -> Double => c { return 3.14159 * c.r * c.r }
}

export namespace Square {
    fn area(s: Square) -> Double => s { return s.side * s.side }
}
```

```salvo
// main.sv
import shop.shapes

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

The rest of this page covers how a written name finds its functions and how the
answer is ranked, claim namespaces, which hold the checked and the precise
version of one operation under one name, and effect members.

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
| `size@core.list(xs)` | only those of a module ending in `core.list` ([Functions](Functions.md#saying-which-one-you-meant)) |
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
namespace Person { fn cmp(a: Person, b: Person) -> Int { ... } }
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
function of the module, and a namespace import (`import shop.Person`) brings the
namespace's functions both under `Person.` and as bare candidates. An import of
a base name brings every function of the module with that name, flat or
namespaced:

```salvo
import shop.peek     // every function of shop named peek: peek, Heap.peek, Deque.peek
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

**A selector's module is a trailing part of the module's path.** `size@m(xs)`
looks for `size` in the modules whose path ends in `m`, then in any namespace of
them, then by base name: it finds the `size` inside `namespace Box` of module
`m`. A module `mm` is not `m`, and a capitalized selector names a type, not a
module. A suffix that fits two modules that both hold a fitting function is an
error naming both.

## Claim namespaces

A claim-refined overload lives in the namespace of its claim. The checked
version and the precise version of an operation share one name, and a bare call
ranks across both, so one call site serves either:

```salvo
namespace List {
    fn get<T>(list: List<T>, index: Int) [] -> (T in list)? { ... }            // may be out of range
}

namespace Idx {
    fn get<T>(list: List<T>, index: Idx(list) Int) [] -> T in list { ... }     // in range, proven
}

xs.get(i)            // List.get, or Idx.get when `i is Idx(xs)` has been shown
Idx.get(xs, i)       // the precise one only: it is an error unless the claim holds
```

The full name forces one when you want to say it: `List.get(xs, 9)` cannot pick
the claim-refined overload, and `Idx.get(xs, i)` demands the proof.

Where one module holds several receivers that need the same refined name, the
claim's namespace is written under the type's, so that the two do not collide and
one file stays one file: `IntBuffer.Idx.get` beside `LongBuffer.Idx.get`.

**Where a claim namespace sits is not fixed by the language.** A type namespace
and a claim namespace may each be top level, and either may nest in the other
(`IntBuffer.Idx.get` or `Idx.IntBuffer.get`); the full name is what a use must
match, by its trailing segments. A namespace may be named like a qualifier that
is in scope: the namespace `Idx` and the qualifier `Idx` are read by position
(`Idx(xs) Int` is the qualifier, `Idx.get` the namespace).

**A qualifier and a namespace of one name are one namespace.** A
`qualifier Idx { ... }` body and a `namespace Idx { ... }` in one module share the
name `Idx`, and a function of one name in both is an error rather than a silent
shadow.

## Effect members

An effect is the namespace of its members. `Fs.close(h)` calls the member
`close` of `Fs`, and the argument types choose among the overloads inside it, as
`close@Fs(h)` does:

```salvo
effect Fs {
    fn close(f: InFile) -> Str => !f
    fn close(f: OutFile) -> Int => !f
}

effect Net {
    fn close(socket: Int) -> Str
}

fn shut(a: InFile, b: OutFile) [Fs, Net] -> Str => !a, !b {
    let text = Fs.close(a)
    let code = Fs.close(b)
    return "${text}${code}${Net.close(7)}"
}
```

A member written in full is also a function value where a function type is
expected (`apply(Net.close)`), a closure over the effect's instance in scope.
