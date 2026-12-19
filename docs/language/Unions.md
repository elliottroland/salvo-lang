# Unions

## Overview

A union `A | B | C` holds a value of exactly one of its **arms**. It is how Salvo says "one of these":
a parse that answers a number or an error, a shape that is a circle or a rectangle, a value that may be
absent (`Int?` is `Int | None`; there is no `null`). You find out which arm a value is in with `is`
and `when`, and the compiler checks that a `when` handles every arm:

```salvo
struct Circle { radius: Double }
struct Rect { w: Double, h: Double }
type Shape = Circle | Rect

fn area(c: Circle) -> Double { return 3.14159 * c.radius * c.radius }
fn area(r: Rect) -> Double { return r.w * r.h }

fn describe(s: Shape) -> Str {
    let a = area(s) over *             // the `area` for whichever arm `s` is in
    return when s {
        is Circle { "a circle of area ${a}" }
        is Rect { "a rectangle of area ${a}" }
    }
}
```

`area(s) over *` shows the other half of unions: a call whose argument is a union runs the function for
the arm the value is in, so you write a function per arm rather than one that takes the union apart.
No function takes the union whole, so the call says how to split it: `over *` is one call per arm, and
`over` with a written list of parts (`eq(a, b) over Json | Str else { false }`) compares two `Json`s
with `Json`'s `eq`, two strings with `Str`'s, and anything else as unequal.

A test narrows a value without converting it. After `s is Circle`, `s` is still a `Shape`, now known to hold its
`Circle` arm: the type a parameter written `Shape.Circle` has. It passes whole wherever a `Shape` is wanted and never
reads as the `Circle` inside it. The payload is named by a **binder**, `s is Circle c`, which is a projection of the
payload in `s` as a `for` element is of its list: reads borrow, a write lands in `s`, and `s` stays usable beside it
([Narrowing a named union to a subset](#narrowing-a-named-union-to-a-subset)).

A union is closest to a Kotlin `sealed interface` or a Rust `enum`, with arms that may be types declared
elsewhere. A name (`type Shape = Circle | Rect`) declares a type of its own that can carry functions, as a
sealed class does; a set written inline, as a TypeScript union type is, is a subset of the declared union that holds it,
and a subset fits where a wider one is expected. A call carved over a union is a test of the arm rather than a
virtual call, and the same type may appear twice under different tags (`type Text = Full NonEmpty Str | Plain Str`).

A union you use more than once has a name, and a name is more than a shorthand. `type Shape = Circle |
Rect` declares a **named union**, a type of its own whose arms are `Circle` and `Rect`. A set written out
inline, `Circle | Rect`, is then a **subset** of a declared union that holds those arms: the declaration
is its **ceiling**, and the set runs as that union at run time, so a value of the subset passes where the
whole union is wanted. When no declared union holds a written set the compiler says so and asks for a
declaration; when two do, you say which by writing the set through its union (`Shape.(Circle | Rect)`)
([Named unions and written sets](#named-unions-and-written-sets)).

An arm can carry a **tag**, a name written before its payload, so that two arms may hold one type and an arm may
hold nothing. A tag belongs to its union: it is applied like a function (`Good 3`), tested with `is Good`, and
written through its union (`Verdict.Good`) where two unions declare one name. std's `Option` and `Result` are
named unions of this kind: `Int?` is an `Option<Int>`, and `Result<T, ...E>` has the arms `Ok T` and `Err ...E`, the
second holding a *row* of zero or more error types ([Rows and free unions](#rows-and-free-unions)). A declaration
marks the arms the `?:`, `?.` and `?>` operators remove with `?|` ([The `?|` arms](#the--arms)).

```salvo
type Verdict = Good Int | Bad Str | Unsure

fn describe(v: Verdict) -> Str {
    return when v {
        is Good n { "good ${n}" }
        is Bad why { "bad: ${why}" }
        is Unsure { "unsure" }
    }
}

fn run() -> Str { return describe(Unsure) }
```

The sections below are, in order: testing arms; which unions fit where; named unions and written sets;
converting a union to another type; calling a function with a union; carving a union with `over`; comparing and
hashing unions; writing an operator for a union; unions of literals; and claims on a union and its arms.

## Testing an arm: `is` and `when`

Unions are tested with `is`, in `if` conditions and `while` loops, with syntax similar to type tests in
C#:

```salvo
type StrOrInt = Str | Int

fn func() -> StrOrInt { return 1 }

fn demo() {
    let string_or_number: StrOrInt = func()
    if string_or_number is Str s {
        // The type of `string_or_number` is `Str` in this block
    }

    while string_or_number is Int i {
        // The type of `string_or_number` is `Int`
        string_or_number = func()
    }
}
```

`is Str s` both tests and binds: `s` names the value as a `Str`. The `when` expression ([Control
flow](Control-Flow.md#when-expressions)) takes a union apart arm by arm and checks that every arm is
handled.

A union has no duplicate arms: `Str | Str` is `Str`. Two arms of one type are told apart by tags, never by a claim alone
(see [Tags and `?|` arms in a declaration](#tags-and--arms-in-a-declaration) and [Qualifiers](Qualifiers.md)).

The type of a variable can never get more general (although its qualifiers can change; see
[Qualifiers](Qualifiers.md)), and Salvo does not support variable shadowing. In the example above,
`string_or_number` can move between `Str` and `Int` only because its type *started* as a union.

### Testing a call

The subject of `is` can be a call rather than a variable, and then it is evaluated **exactly once**:
once per iteration, for a `while`. That is what makes the take-until-empty loop the natural way to
drain a collection:

```salvo
struct Ticket { id: Int }

fn redeem(t: Ticket) { }

fn drain(queue: Mut List<Ticket>) {
    while remove_first(queue) is Ticket next {
        redeem(next)                // one `remove_first` per turn
    }
}
```

Because the binding and the test are two reads of one subject, a call subject is allowed only where
that single evaluation has somewhere to live: as the whole condition of a `while`, or of an `if`'s
first branch. Inside a `&&` chain or an `elif` condition it is an error naming the remedy, which is to
bind it with `let` first, since hoisting it there would run it when short-circuiting says it should
not. A variable or a field chain is unrestricted, because reading one twice costs nothing.

### Testing several arms at once

`is` with several types tests several arms of a union in one go: on a `Number = Int | Long | Double`, `x is Int |
Long` narrows `x` to `Number.(Int | Long)`. It means the tests joined with `||`, which narrows the same way, so it
is written over a variable or a field (bind a call's result first), and it binds nothing.

A `when` arm's head takes the same form, `is Int | Str { … }`, and `None` may be one of the types it
lists: on a `Str | None | Int`, the arm `is Str | None { … }` (or `is None | Str`) takes both, and the
subject inside it is a `Str?`.

### Narrowing a named union to a subset

A test on a value of a named union narrows it to a **subset of the union** (its *ceiling*): `x is Int` on a
`Number` narrows `x` to its `Int` arm, and the `else` side holds the rest, `Number.(Long | Double)`. Nothing is
converted: the value is the same one, and the type says which arms it can still hold. Narrowed to one arm, the name
**is that arm**, the type a parameter written `Number.Int` has; its payload is reached through a binder (below).

```salvo
type Number = Int | Long | Double

fn f(n: Number) -> Int {
    if n is Int i {
        return i + 1             // a binder is the payload
    }
    if n is Long | Double {
        return 0                 // `n` is a `Number.(Long | Double)`
    }
    return 2                     // dead: the two tests took every arm
}
```

A tag works the same way: `v is Good` on a `Verdict` narrows `v` to its `Good` arm, and `is Verdict.Good` names the union
when the tag alone would be ambiguous. What follows the tag tests the payload: on a `Verdict<Verdict<Int>>`, `v is Good Bad`
is true when `v` is a `Good` whose payload is a `Bad`, and leaves `v` its `Good` arm, as `x is Some None` leaves `x` its `Some`;
a binder after the chain, `v is Good Bad b`, binds the inner payload. `v is Good Str` on a `Verdict<IntOrStr>` tests the
payload's arm in the same way. A `when` head reaches into a tag's payload just as far as it is written, to any depth, and the
`when` is exhaustive over the arms its chains name:

```salvo
type BadOrInt = Bad | Int
type R = Good BadOrInt | Fail Str

fn show(r: R) -> Str {
    return when r {
        is Good Bad { "bad" }
        is Good Int i { "int ${i}" }      // `i` is the `Int`
        is Fail f { "fail ${f}" }
    }                                     // leave `is Good Int` out and `Good Int` is the arm missing
}
```

`is Good g` beside chains is the arm whole (its binder is the payload, a `BadOrInt`), so a chain after it is dead, and a chain
before it takes what it names out of it. The same holds on an optional of an optional: `is Some None`, `is Some Some n`, `is
None` are the three arms of an `Int??`.

**A name narrowed to one arm is that arm.** After `n is Int`, `n` is a `Number.Int`: a value of `Number` known to hold its
`Int` arm, the same type a parameter written `n: Number.Int` has. It is passed whole wherever its union is wanted, ranks as its
union (with both `f(Int)` and `f(Number)` in scope, `f(n)` takes the `Number`), and is never read as the payload: `n + 1`,
`n.field`, `for x in n` and `"${n}"` through the payload's functions are `union-arm-reading:payload-read`, an error that
asks for a binder. Every form of narrowing to one arm gives the arm: an `is` test, a `when` arm, the far side of an early
exit (`if r !is Ok { return 0 }`) and the value a `?:` keeps. A narrowing to several arms stays a subset, as above, and an arm
with no payload stays the arm (`U.Empty`). Hovering the name shows its type.

**A test no remaining arm can pass is an error.** Once a name has been narrowed, an `is` test (in an `if` or `while`
condition, beside `&&` and `||`, `!is`, or a `when` head) that none of the arms left can match is
`is-union:no-arm-matches`, wherever it is written, whether it names a tag or a type:

```salvo no-check
type AV = S Str | Bool Bool | Null Bool

fn f(v: AV) -> Int {
    if v is Bool { return 1 }      // `Bool` is the type of two arms
    if v is AV.Bool { return 2 }   // error: `v` is `AV.S Str` here
    return 0
}
```

A test the name may still pass stays accepted, a loop whose back edge widens the name again tests it afresh on every turn,
and a test that reaches into the arm's payload (`is Int` on a `Good` of `Good BadOrInt`, `is Good Bad` on a `Good`) is a
test of the payload's arms. A tag of the name's own union names its arm: on an `Int??` narrowed to `Some`, a second `is
Some` is always true and `is None` is refused; the inner optional is `is Some None` / `is Some Some`.

A `when` over such a name reads the same way, one rule for `if` and `when`, for `Option` and named unions alike (rule to be
reconsidered for both at once, never for one alone): the arm's tag is the arm, a head that follows it is a test of the payload,
and the tag of another arm is a head no remaining arm can match. After `if r is Fail { return 0 }` on a `Good BadOrInt | Fail
Str`, `is Good g` is the arm whole (`g` is the `BadOrInt`), `is Good Bad` and `is Good Int i` are its payload's arms, `is Int
i` reaches through as `r is Int` does, and `is Bad` is a dead branch, as `r is Bad` is `is-union:no-arm-matches`. On an
`Int??` narrowed to `Some`, `is Some s` is the arm (`s` is the `Int?`), `is Some None` and `is Some Some n` its payload's
arms, and `is None` a dead branch; the name stays the arm in every branch.

```salvo
type Json = Object Map<Str, Json> | Str | Null : ToStr<self> {
    fn to_str(json: Json) -> Str {
        return when json {
            is Object { "object" }
            is Str s { "\"${s}\"" }      // the binder is the `Str`: `"${json}"` would be this function again
            is Null { "null" }
        }
    }
}
```

A name narrowed to one arm behaves as a parameter written as that arm:

- **It passes whole.** With `type U = Int | Count Int` and `fn label(u: U)`, under `u is Count` the call `label(u)` gets the
  `Count`, and `return u` into a `U` returns it: the value keeps the tag it was tested for. For an arm that holds its own union,
  `eval(e)` under `is Neg` of `Expr` passes the `Neg`, not its child (below).
- **It writes through the arm's own binder.** `if o is Int n { … }` binds a copy of a scalar, and `o = n + 1` assigns the
  variable; a struct payload is written through its binder (`h.x = 1` under `is Held h`; `s.x = 1` through the narrowed name is refused).
- **A `when` over it** takes that arm alone and is exhaustive with it: `fn f(v: Verdict.Good)` may `when v { is Good g { … } }`,
  and so may `v` after `v is Good`. A test of the arm on a name already known to be in it
  (`is Good g` after `v is Good`) is accepted, with no warning. A head that names a type of the arm's payload union (`is Int i` over a `Wide.Good` holding
  an `Int | Str`) reads the payload through the name, which is the same error: bind it first, `is Good g { when g { … } }`.

**A written arm type is the union's.** `Number.Int`, `Verdict.Good Int` and `Result.Ok Int` written as types (a parameter, a
return type, a `let` annotation, a list's element) are values of their union known to hold that arm. They are values of their
union at run time, as Rust would hand an `&Number` and Kotlin a `Number`, and in a call the union's functions rank ahead of the
payload's: with `fn next_str(…) -> Json.Str`, `expect_eq(next_str(p), "hello")` compares with `Json`'s `eq`, and a function
declared on an arm (`fn size_of(json: Json.Object)`) is one of `Json`'s. A tag written bare with its payload is the same type
when one union in scope declares that arm: `fn obj_to_str(json: Object Map<Str, Json>)` takes `Json.Object`, and a `json`
narrowed by `is Object` passes to it as the arm. A tag exists only as an arm of a declared union, so a bare tag is refused where
no arm is it: `Branch Str` over `type Node = Leaf Int | Branch List<Node>` is `union-set:none`, a tag two unions declare asks to be
qualified (`Left.Pair Int`), and a tag of a generic union is the arm with the arguments its payload fixes (`Full Int` is
`Box<Int>.Full`) or is refused when it leaves one open (`Good Int` over `Verdict<T, E>` asks for `Verdict<Int, E>.Good`). A claim
written beside the tag is the claim inside it: `NonEmpty Branch List<Node>` is `Branch NonEmpty List<Node>`. Every spelling of a
tag reads this way: over a bracketed or optional payload (`Bad (Str | Bool)` is `Verdict<StrOrBool>.Bad`, `Held Int?` is
`Slot.Held`), two tags in a row (`Good (Bad Int)` and `Good Bad Int` are both `Verdict.Good (Verdict.Bad Int)`), and beside `Mut`,
`once` or a projection, which describe how the payload is held (`Good Mut List<Int>` is `Good (Mut List<Int>)`). A tag
*applied* to a value with no type expected of it (`let x = Bad y`, an element of `List(Bad y)`) is typed as the tag over
its payload, not as the arm: annotate it (`let x: Bad Int = Bad y`, `let vs: List<Bad Int> = …`) where it must pass as the
arm. Such a value **passes where only the payload is
wanted**, read out of the arm on the way: as an operand, a field read, an argument no union function takes, the subject of a
`for`, a condition, a called fn value. It passes where its union or any subset holding its arm is wanted as it is, with no copy;
a payload passes where the one-arm subset is wanted, put into the arm. `Either.Left Int` names the one arm of a generic union,
and in a `let` the other arguments come from the initializer (`let x: Either.Left Int = e` for an `e` narrowed to `Left`). An
optional of one arm (`JsonOrStr.Str?`) is its union's optional, and becomes a plain `Str?` where one is wanted.

A **binder** names the payload itself: in `if v is Good n { … }` and `is Neg child { … }` in a `when` arm, `n` and `child`
are the payloads, without the tag. A binder is a **projection of the subject's payload**, as a `for` element and a `let` of a
field are ([Projections](Projections.md)): its claims come from the arm, a write through it lands in the subject, the subject
stays usable beside it, and a change to the subject (assigning it, another arm, a call that takes it `Mut`) ends it. A binder
may not take its subject's name (`is already declared`).

```salvo
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn size(s: Shapes) -> Int {
    if s is Circle c { return c.r }
    return 0
}

fn grow(s: Shapes) -> Int {
    if s is Circle c {
        c.r = c.r + 1           // writes the circle `s` holds
        let now = size(s)       // `s` is still usable
        c.r = now + 1
        return c.r
    }
    return 0
}
```

The binder of a `Mut` arm is writable (`c: Mut Circle in s`), the binder of a plain arm read-only (`Circle in s`), and a
binder is never assigned as a whole (`c = Mut Circle { r: 1 }` is refused: assign `s`). A binder of a Copy scalar (`is Int
n`) is a copy, as every scalar read is. Over a value the function owns (a local, a parameter it consumes) a binder that is moved
takes the payload out of it, and the subject cannot be used as a whole afterwards. In Rust terms a binder is the `c` of an `if
let Shapes::Circle(c) = &mut s`, except that it does not hold `s` borrowed between its uses.

A value whose type **is one arm** (a parameter written `s: Shapes.Circle`) needs no test to be taken apart: `let Circle c = s`
binds what `if s is Circle c` would, with no test. The value must be exactly that arm, or a name a test, an early exit or an
`assert!` has narrowed to exactly that arm (`if s is Circle { let Circle c = s … }`); on a `Shapes`, on another arm, or on a
name narrowed through an arm into the union that arm holds, `let Circle c = s` is refused, and the binder belongs in the
test. The pattern is a `let`'s whole pattern
only (no `let Neg (Pos c) = x`, and none in a `for` or a tuple).

```salvo
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
type Shapes = Mut Circle | Mut Square

fn widen(s: Shapes.Circle) -> None {
    let Circle c = s
    c.r = c.r * 2
}
```

#### An arm that holds its own union

The narrowed name is the arm, so it passes whole; the child is the binder. This matters most for an arm whose payload is the
union itself:

```salvo
type Expr = Lit Int | Neg Expr | Pos Expr

fn eval(e: Expr) -> Int => e {
    if e is Neg child {
        return 0 - eval(child)          // the binder is the child
    }
    return when e {
        is Lit n { n }
        is Pos child { 1000 + eval(child) }
    }
}

fn kept(e: Expr) -> Int => e {
    if e is Neg {
        return eval(e)                  // the `Neg` value itself, in the union's slot
    }
    return 0
}
```

Only a binder reaches an arm's payload. `::` never does: `x :: -Neg` is `qual-retype:tag-not-claim` (a tag is not a claim),
and a written type `x :: Expr.Neg` is the plain conversion to that arm, refused where `x` may hold others. In Rust terms,
the binder is the `child` of an `if let Expr::Neg(child) = &e`, and the narrowed `e` is the enum value; Kotlin's smart cast
reads a narrowed name as its narrower type in the same way. An `over` is no such call: each part goes to the function for its
arm.

A `when` over a subset lists **only the subset's arms**, and is exhaustive over them; the arms of the union it leaves out
are never reached, because a value of a subset holds one of its arms:

```salvo
fn read(x: Int | Long) -> Str {
    return when x {
        is Int { "int" }
        is Long { "long" }      // no arm for `Double`, and no `else`
    }
}
```

On a subject that is one tagged arm holding a union, `r is Str` on a `Bad (Str | Bool)` tests that inner union, and `r` stays
its `Bad` arm where the test holds; a binder after it (`r is Str s`) is the `Str`.

## Which arm a value goes into

**A value goes into the arm of its type, or the arm its tag names.** A `NonEmpty Str` given to a
`NonEmpty Str | Int` is in the `NonEmpty Str` arm, so it stays non-empty, and that holds for a variable
narrowed by `is NonEmpty` too. Two arms of one type are told apart by their tags, never by a claim
(`NonEmpty Str | Str` is refused), so a value fits one arm by its type, and where two arms share a type
the tag it is given says which, whatever was proved about it.

```salvo
type Text = Proved NonEmpty Str | Unproved Str

fn label(u: Text) -> Str {
    return when u {
        is Proved { "a name" }
        is Unproved { "nothing" }
    }
}

fn demo(s: Str, t: Str) => !s, !t {
    if s is NonEmpty {
        let n = label(Proved s)     // "a name"
    }
    if t is NonEmpty {
        let m = label(Unproved t)   // "nothing": the tag decides
    }
}
```

The same holds for each arm of a union handed to another union. Every arm goes into its own most
specific arm of the target, and a tag is part of what an arm is, so a `Left Int | Rest Str` given to a
`Right Int | Left Int | Rest Str` puts the `Left Int` value into the `Left Int` arm, never into `Right Int`,
although both hold an `Int`. Arm order does not matter: a `Fst Int | Snd Int` passed to a function over
`Snd Int | Fst Int` keeps every value's tag.

## Lifting, widening and joining inside one union

Every union has a **ceiling**, the declared union that holds its arms, and a written set such as
`Int | Long` is a subset of its ceiling (`Number`). Three things happen inside one ceiling without a
`::`, because the value is the same at run time:

```salvo
struct Circle { r: Int }
struct Square { s: Int }
struct Tri { b: Int }
type Shape = Circle | Square | Tri

fn area(s: Shape) -> Int {
    return when s {
        is Circle c { c.r * c.r }
        is Square q { q.s * q.s }
        is Tri t { t.b }
    }
}

fn demo(flat: Circle | Square, c: Bool) -> Int {
    let _n: Number = 3                                 // lifted into the `Int` arm of `Number`
    let w: Shape = flat                                // a subset widens into its ceiling
    let j = if c { Circle { r: 1 } } else { Tri { b: 2 } }   // joins to `Circle | Tri` of `Shape`
    return area(w) + area(j) + area(flat)
}
```

- **Lifting.** Where the position names its type (an annotated `let`, a return, a field) a value that is
  no union enters the most specific arm that takes it. An arm with a tag (`Done Int`) takes a value
  that carries the tag (`Done 3`), and a bare value that fits its payload when no other arm takes it as
  well: `return n` for `-> Result<Int, Str>` is `Ok n`, and `return "odd"` is `Err "odd"`. Where two
  arms take it alike, `let r: Outcome<Int, Int> = 3` is an error asking for the tag. Lifting goes
  through a union nested in an arm: with `type ParseError = Empty | UnexpectedEnd | Invalid Diagnostic`,
  `return UnexpectedEnd` for `-> Result<Json, ParseError>` is `Err UnexpectedEnd`, as `let n: Number? = 1`
  is `Some (Int 1)`. A value of a named union lifts the same way into the one tagged arm whose payload is that union:
  `return j` for a `j: Json` there is `Ok j`. Where two arms hold it (`Result<Json, Json>`) the tag is
  written. A tuple written at a call lifts element by element where the parameter's tuple type is
  known: `List<(Str, Json)>(("true", true), ("null", Null))` holds two `(Str, Json)`s.
- **Widening.** A subset of a union passes anywhere a wider subset, or the whole union, is expected: a
  call, an assignment, a return. A `::` there does nothing and is not an error. What does not widen by
  itself is a value somebody may write through: under `Mut`, and a union of `Mut` or borrowed arms, which
  `::` lends again (below). A container widens where it is only read ([variance](#subsets-in-containers-and-function-types)).
- **A tag as an alias.** A one-arm subset (`Text.Plain`, the declared arm of `type Text = Plain Str |
  Full NonEmpty Str`) names one arm, so a value that fits the payload lifts into it by itself, put into
  the arm: `let s: Text.Plain = "something"` works as `let s = Text.Plain "something"` does, and so do
  a return, a field, an assignment and a call, `show("x")` for `fn show(t: Text.Plain)`. The payload keeps its claims: a
  `Text.Full` takes a `NonEmpty Str` only. Inside a `List`, a tuple or a function type the subset and
  its payload stay two types.
- **Joining into a written type.** Where the join has a union written for it (a return type, a
  `let` with a type, a field), each branch is lifted into that union first, as a single value would
  be, and a tag's payload counts: with `type Text(l) = View (Str in l) | Owned Str`,
  `fn pick(xs: List<Str>, i: Int) -> Text(xs) { return get(xs, i) ?: label(i) }` puts the view into
  `View` and the label into `Owned`. A branch two arms take alike (an `Int` for `Win Int | Loss Int`)
  needs its tag.
- **Joining.** The branches of an `if`, a `when` or a `?:` whose types no union holds yet join to the
  subset of the one union in scope that holds them all (`1` and `1L` to `Int | Long` of `Number`). With
  none, or with several and no written type to choose (`let x: Number = …` chooses), it is an error
  asking for the type. A generic's type parameter bound by such values, a list's elements and a generic
  struct's fields join the same way, in the unions visible where the call or literal is written: with
  `type IntOrStr = Int | Str`, `pick(1, "s", c)` for `fn pick<T>(a: T, b: T, c: Bool) -> T` is an
  `IntOrStr`, as `if c { 1 } else { "s" }` is ([A generic binds the subset](Generics-and-Aliases.md#a-generic-binds-the-subset)).
- **Joining places.** Branches that name places (a projection such as `Str in xs`, a `ref`, a `Mut`)
  and differ in type are a join only a union declared over the root holds, and with no type written
  for the value they are `union-join:none` otherwise. With `type Got(l) = Text (Str in l) | Num Int`,
  `if c { get(xs, 0) ?: unreachable!() } else { 7 }` is a `Got(xs)`, and branches that view
  different places (`Str in xs`, `Str in ys`) are one `Got(xs | ys)`. Each branch takes the arm
  of the declaration that has its type (its tag, if it carries one). With a type written for the
  value the join is held by that type. (Two branches of one type join to it, places or not.)
- **Joining claims.** A join drops the claims not every branch has, as a variable's join does:
  with `a: NonEmpty Str` and `b: Str`, `if c { a } else { b }` is a `Str`, and `if c { Good a } else { Good b }`
  is a `Good Str` (a `Verdict` where `type Verdict = Good Str | Bad Int` is written for it). A claim every
  branch has stays.
- **Joining rows.** Two instances of one union that differ only in their row join to the instance whose
  row holds both: with `parse` answering a `Result<Int, ParseError>` and `read` a `Result<Int, IoError>`,
  `if c { parse(n) } else { read(n) }` is a `Result<Int, IoError | ParseError>`, each value widened into it
  as a free union widens.
- **Joining arms of one union.** Values that are arms of one union join to the smallest subset that
  holds them, each type argument the join of theirs, `Never` below everything: `if c { Ok 1 } else { Err
  "x" }` is a `Result<Int, Str>`, and with `g: V.Good`, `b: V.Bad` of `type V = Good Int | Bad Str | Ugly`,
  `if c { g } else { b }` is a `V.(Good | Bad)`. Inside an arm, a payload joins to the larger of two where
  one holds the other: with `type E = Empty | Bad { pos: Int }` and `res(s)` a `Result<Int, E>`, `if c {
  Err(Empty) } else { res(s) }` is a `Result<Int, E>`. Two payloads that have no common type already
  (`Ok 1` and `Ok "s"`) are refused; no union is made up for them. A generic's type parameter, a `?:` and
  a list's elements join the same way ([A generic binds the subset](Generics-and-Aliases.md#a-generic-binds-the-subset)).
  With a type written for the value, each branch is checked against that type, as a single value would be:

  ```salvo
  import std/throw

  type ParseError = Empty | Bad { pos: Int }

  fn inner(s: Str) [Throw<ParseError>] -> Int {
      return s.size()
  }

  fn parse(s: Str) -> Result<Int, ParseError> {
      let r = if s.size() == 0 { Err(Empty) } else { try { inner(s) } }   // Result<Int, ParseError>
      return r
  }
  ```
- **Arms with their own tag.** A narrowed arm whose tag the outer union also carries enters the arm its tag names:
  with `e: Result<Int, Str>.Err`, `return Ok e` for `-> Result<Result<Int, Str>, Int>` is that `Ok`, and `Err e` is
  refused. A tag belongs to its union and does not change meaning with the payload's type.
- **Optionals.** `T?` is the union `Option<T>(s) = Some (T in s) ?| None` from std (`(Str in xs)?` is
  `Option<Str>(xs)`), and every union with `None`
  among its arms is one: `A | B | None` is `(A | B)?`, whose set `A | B` names its union like any other.
  A value of the payload lifts into `Some` (`let n: Number? = 1` is `Some (Number.Int 1)`), at a call
  too, and `Some` is written only where lifting cannot decide. A join with `None` is the `Option` of the
  join of the rest, so `1`, `1L` and `None` join to `Number.(Int | Long)?`; an optional already among
  the branches gives its own `None` (`if c { a } else { None }` with `a: Int?` is `Int?`), and two
  optionals join their payloads (`Double?` and `Int?` to `Number.(Int | Double)?`). A check reaches
  through `Some`: `x is Int` on an `x: Number?` narrows `x` to `Number`'s `Int` arm, the other side a
  `Number.(Long | Double)?`, and `x !is None` leaves it the `Some` arm of a `Number`, which `is Some n` reads as a
  `Number`. An optional of a named union is
  never spread into it: `Json?`'s `None` is not `Json.Null`.
- **Optionals nest.** `Int??` is `Option<Option<Int>>`, with the values `None`, `Some None` and `Some
  (Some 3)`, and a `T?` at an optional `T` is one, so generic code over `T?` never mixes up "absent" and
  "present `None`" (`get` over a `List<Int?>` answers an `Int??`). `x is None` tests the outer `None` and
  `x is Some None` the inner one, while `x is Int` reaches through both levels. An `Int?` lifts into an
  `Int??` as its `Some`, but an `Int??` is no `Int?`: [flat](../../lib/std/core/option.sv#fn-flat) takes
  a level off, turning both `None` and `Some None` into `None`. Once a test has narrowed `x` to its
  `Some`, `x` is that arm: `x is Some` again is always true and `x is None` is refused, as on any union's
  arm, so the inner optional is tested by the chain (`x is Some None`, `x is Some Some`), read by a binder
  (`let Some inner = x`), by `x.flat()`, or by two `?:`. A `when` names the same chains
  (`when x { is Some Some n { … } is Some None { … } is None { … } }` is exhaustive), and over an `x` narrowed to
  its `Some` it names the arms of that `Some`, as an `is` test does.

  ```salvo
  fn first_set(xs: List<Int?>) -> Int? {
      let at = copy(xs.get(0))      // an Int??: `None` for an empty list
      if at is None { return None }
      return at                     // the stored Int?, `None` included
  }

  fn first_or_none(xs: List<Int?>) -> Int? {
      return flat(copy(xs.get(0)))  // `None` for an empty list and for a stored `None`
  }

  fn describe(at: Int??) -> Str {
      if at is Some {
          // `at` is the `Some` arm: `at is None` here is refused.
          let Some inner = at       // the Int? it holds
          if at is Some None { return "a stored None" }
          return "stored ${inner ?: 0}, flat ${at.flat() ?: 0}"
      }
      return "nothing"
  }

  fn first_or(xs: List<Int?>, d: Int) -> Int {
      return (copy(xs.get(0)) ?: None) ?: d  // one `?:` per level
  }
  ```

**A lift is implicit; a re-wrap is written.** A value that is no union and is passed where a union is expected
enters the arm that takes it, at a call as at a `let`, a return or a field: `f(3)` for `fn f(u: IntOrStr)`,
`g(3)` for `fn g(x: Int?)`, `show("x")` for `fn show(t: Text.Plain)`. A subset widens within its ceiling, a
free union widens (the Rust backend rebuilds it), a `Str` is classified into a union of literals, and a
payload converts inside the type arguments of one declaration (`Result<Int, E>` into `Result<Number, E>`),
all without a mark. An operator is its call, so `1 == "x"` wraps both operands where an `eq` over `IntOrStr`
is in scope. A function an implicit fills (`?eq`) takes a function over the union in the same way.

What is written is a **re-wrap**: the arms of one declared union mapped onto the arms of a different declared
union. With `type Integral = Int | Long` and `type Number = Int | Long | Double`, an `Integral` passed where a
`Number` is wanted is `wide(i ::)`, and `wide(i)` is `call-resolve:no-overload`. A `::` that converts nothing
the program would not do by itself (`take(3 ::)`) is the warning `union-lift:needless`, and the editor offers to
remove it. It is kept on a union read from a place, where it copies and the bare place would be moved. A
conversion that copies every element of a container (`List<Int>` into `List<Number>`) is not implicit.
With two overloads, `f(Number)` and `f(Integral)`, an `Int` argument is ambiguous unless ranking orders them,
and the candidate that takes the argument's own type wins over one that converts it (`f(Str)` for a `Str`,
`f(Code)` for a `Code`, with `type Code = "A" | Other Str`). An optional is no exception: with `f(Number)` and
`f(Int?)`, `f(1)` is ambiguous (each converts the `Int`), and `f(Int)` beside `f(Int?)` takes it.

### Overloads over one union

A subset is its union at run time, so a module declares **one overload per union instance**: a parameter
that is a union, or a subset of its arms, is the same parameter as any other on that union. Of these, any one
may be declared, and a second is the error `fn-overload:same-union`:

```salvo no-check
type Number = Int | Long | Double

fn f(n: Number) -> Str { return "number" }
fn f(n: Number.(Int | Long)) -> Str { return "integral" }   // refused
fn f(n: Number.Int) -> Str { return "int" }                 // refused
```

The return type does not separate such a pair: `fn f(n: Number) -> Int` beside `fn f(n: Number.Int) -> Str` is the
same error, while two functions whose parameters are identical stay an [overload set by return
type](Functions.md#overloading-by-return-type).

To treat some arms apart, take the union in one function and `when` over it, or give the other function
another name. A subset parameter still restricts what its one function accepts. Over several parameters,
a declaration is refused when every position agrees, each being the same type or the same union instance.

What stays an overload set: a payload beside its arm (`f(Int)` and `f(Number.Int)`, since a written arm
is the union's), a literal union beside its base (`f("a" | "b")` and `f(Str)`), and two instances of one
generic union (`f(Box<Int>)` and `f(Box<Str>)`, or `f(Int?)` and `f(Str?)`). An optional is a union like any
other: `f(Int?)` beside `f(Option.Some Int)` is refused.

### Subsets in containers and function types

A type argument follows the same rule as a value: a subset widens where it is **only read** and not
where it may be written, decided per type parameter and never by a container's name.

```salvo no-check
fn total(xs: List<Number>) -> Double { /* … */ }
fn grow(xs: Mut List<Number>) { add(xs, 2.5) }          // adds a Double

fn demo(xs: List<Int | Long>, ys: Mut List<Int | Long>) {
    total(xs)      // fine: total only reads
    total(ys)      // fine: read through the Mut
    grow(ys)       // refused: a Double would land in a List<Int | Long>
}
```

- **Covariant:** the element of `List`, `Array`, `Deque`, `Set` and `SortedSet`, the value of `Map` and
  `SortedMap`, a tuple's elements, and a struct's parameter that its fields only read
  (`struct Box<T> { v: T }`). A `Set<A | B>` fits a `Set<Key>` when neither states a `hash` or `eq`
  of its own, since a subset hashes and compares as its ceiling.
- **Invariant:** anything under a `Mut` (also a `Mut` anywhere inside the element), a `Map`'s key, a
  struct with a `Mut` field, and every type the compiler cannot read: `Reply`, `Eff`, `Message`, an
  address, `Dyn`, `Parker`, `HostIn` and `HostOut`.
- **Contravariant:** a function type's parameter. A `(Number) -> Int` serves where an `(Int | Long) ->
  Int` is wanted, not the other way round.
- **Only a subset changes.** A value that would be wrapped is not widened inside a container: `(Int,
  Str)` is no `(Number, Str)` and `List<Int>` is no `List<Number>`, and a one-arm subset is no
  payload there (`List<Number.Int>` is no `List<Int>`). Write the conversion element by element.

## Which unions fit where

One union fits where another is expected when **every arm of the first fits some arm of the second**.
A type that is not a union counts as a union of one arm. So:

```salvo
type Wide = Int | Str | Bool

fn demo(n: NonEmpty Str) {
    let a: Int | Str = 3                  // a subset of `Wide`; `Int` fits the `Int` arm
    let w: Wide = a                       // each of `a`'s arms has a home
    let d: Str | Int = a                  // arm order never matters
    let e: Str | Int = n                  // with `n: NonEmpty Str`: it fits the `Str` arm
    // let c: Int | Str = w               // error: `Bool` has nowhere to go
}
```

An arm fits another the way any value fits a type: by dropping qualifiers it does not need (a
`NonEmpty Str` is a `Str`), a literal fitting its base (`"a"` is a `Str`), `None` fitting an optional.

**Inside a type argument nothing widens.** A `List<Int>` is not a `List<Int | Str>`, as a Kotlin
`MutableList<Int>` is not a `MutableList<Any>`: something could add a `Str` to it. A written set
that a declared union holds is that union's subset whichever order its arms are written in, so
`List<Int | Str>` and `List<Str | Int>` are one type, and so are the two orders of a set with a `None` arm.

### A value into a named union is a conversion

For a declared union the rule is stricter about what counts as a subtype. **A set of a union's arms
is a subtype of every wider set of the same union** (`Json.Null` fits `Json.(Null | Str)`, which
fits `Json`), and that is the only way into the union by subtyping. **A plain value of an arm's
payload type is never a subtype of the union**: passing a `Map<Str, Json>` where a `Json` is wanted,
or `1` where a `Number` is, wraps it into its arm. That wrap is implicit wherever a value is stored,
passed, returned or given to a tag, so the program reads the same; but it is a conversion, so it
happens only where a value is written, never inside a type argument, a tuple type or a function
type:

```salvo
type Text = Plain Str | Full NonEmpty Str

fn show(t: Text.Plain) [] -> Int {
    let Plain s = t
    return size(s)
}

fn f(words: List<Str>) [] -> Int {
    let t: Text.Plain = "x"               // the wrap into `Plain`
    // let ts: List<Text.Plain> = words   // error: a `List<Str>` holds no `Text.Plain`
    return show("y") + show(t)            // the wrap at an argument
}
```

## Named unions and written sets

A union with a name, `type Shape = Circle | Square`, is its arms and its obligations. Its functions are
written at the top level with the union's name as their head, as a struct's are:

```salvo
struct Circle { radius: Int }
struct Square { side: Int }

type Shape = Circle | Square : ToStr<self>

fn Shape.to_str(shape: Shape) -> Str {
    return when shape {
        is Circle c { "a circle of ${c.radius}" }
        is Square q { "a square of ${q.side}" }
    }
}

fn Shape.area(shape: Shape) -> Int {
    return when shape {
        is Circle c { 3 * c.radius * c.radius }
        is Square q { q.side * q.side }
    }
}
```

Each one is an ordinary function, called bare, with dot notation (`area(s)`, `s.area()`) or by its full
name (`Shape.area(s)`), that is **declared on the union**: it travels with the type wherever it is
imported (importing `Shape` brings its namespace), and an exported union's functions are written
`export fn Shape.area`. The obligation clause, when there is one, stands after the arms, and a function
of the union's namespace is one way of meeting it, as for a struct ([Comparison and
hashing](Comparison-and-Hashing.md#declaring-them-on-your-own-type)). A function on an arm's own type
is a separate overload: above, a `Circle` passed to `to_str` would still reach `Circle`'s own `to_str`
if it had one, and a `Shape` reaches the union's.

An operator of the union (`to_str` above, `eq`, `cmp`, …) is the union's own: a named union is
declared in its file, so that file may declare its operators, whatever files its arms come from
([Writing an operator for a union](#writing-an-operator-for-a-union)).

A union's [refinements](Qualifiers.md#where-refinements-live) are top-level `refn`s in its file, since a
union's data is in its arms. Only a union has these: an alias that names one type (`type Id = Int`) is
another name for that type, with no functions of its own.

<!-- removed by naming P8a -->
A named union may also declare its functions and refinements in a body after the alias and the
obligation clause (`type Shape = Circle | Square { fn area(shape: Shape) -> Int { … } }`), hoisted to
the module level as a struct's body fns are, with the union's visibility. A body on an alias of one
type is an error, and so is anything but a `fn` or a `refn` in it.
<!-- end removed by naming P8a -->

A union may not share its name with a namespace of its module (`name-kind:block`): `namespace Json { struct
Num { … } }` beside `type Json = Json.Num | Str` is refused, and the arms are written as tags instead (`type Json = Num
Float | Text Str`).

A declared union is a type of its own, and its **whole ceiling** is what its name means: `fn f(s: Shape)`
takes a `Shape`, and a value of one arm enters it (`f(circle)`). The ceiling never narrows without a
test: a `Shape` does not fit a set of fewer of its arms until an `is` or a `when` has said which arm
it holds. `Circle | Square` written out is `Shape` itself, since `Shape` is the union that holds those
arms. **Two named unions with the same arms are two types**: with `type Key = Json | Str` and `type
Plain = Json | Str`, a `Plain` is not a `Key`, and each has its own functions. Converting one into the
other is written, `key(p ::)`, and rebuilds the value arm by tag ([Converting one named union into
another](#converting-one-named-union-into-another)).

### Written sets

A set written out arm by arm, `Int | Long`, is resolved against the unions declared in scope: the
declared union that holds all its arms is its ceiling, and the set is a **subset** of it. At run
time the subset is the ceiling: its arms sit at the ceiling's positions, so a `Number` subset
passes into a `Number` parameter and a `when` over the whole tells the arms apart.

```salvo
type Number = Int | Long | Double

fn widen(x: Int | Long) -> Number {       // `Int | Long` is a subset of `Number`
    return x ::
}
```

- **No union holds the set** (`union-set:none`): declare one (`type Name = A | B`) and write its name or its arms. Tags of
  two different unions are such a set, payload-less or not: with `type Code = Gone | Slow Int` and `type Fault = Bad2 | Worse Int`,
  `Gone | Worse Int` and `Gone | Bad2` are refused as `Slow Int | Worse Int` is.
- **Several unions hold it** (`union-set:ambiguous`): write the set through the union it comes from,
  `Number.(Int | Long)`. This is what makes an import able to break code that named one union: a second union with the
  same arms in scope needs the qualification.
- **Arms qualified with different unions** (`union-set:mixed-qualifiers`) is an error: a set is a subset of one union.
- **A set is written through its union, in one group.** `Number.(Int | Long)` is the subset of `Number` holding those
  arms, an arm with a payload written as in the declaration (`Result.(Ok Int | Err Str)`), a literal arm as itself
  (`Method.("GET" | "POST")`), and a `Mut` claim before the tag (`Shapes.(Mut Circle | Mut Square)`). A single arm needs no
  parentheses, `Result.Ok Int` is `Result.(Ok Int)`. A group may stand under a tag, as a payload is: `-> Ok
  Json.(Bool | Null) | Err E`. `x is Number.(Int | Long)` tests the same set. Qualifying only some
  arms (`Number.Int | Long`) is an error (`union-set:partly-qualified`): write the group. A generic union's arguments and
  a rooted union's roots go on the union's name, before the arms ([Writing a subset](#writing-a-subset)).
- **A lone type names no ceiling.** `Int` is an `Int`; only a set (or a tag) finds a union.
- **A set of tagged arms finds its union by the tags**, and a generic union's arguments are inferred from the
  payloads: `Left Int | Right Str` is a subset of `Either<Int, Str>`. When the payloads fix an argument two ways, or leave
  one open, the set is `union-set:cannot-infer` and asks for the type written in full (`Either<Int, B>`).
- **A partial tagged set leaves the arguments its payloads do not fix to a `let`'s initializer**, as Rust's `Result<i32, _>` does:
  in `let t: X Int | Y Str = v` over `type Tri<A, B, C> = X A | Y B | Z C`, the `C` comes from the type of `v` when `v` is a set of
  `Tri`. Where nothing can fix it in a `let` (an initializer that does not say) it is `union-set:cannot-infer`, naming the full
  type with what was found (`Tri<Int, Str, C>`). Anywhere else (a parameter, a result, a field, an alias) an open argument is
  `union-subset:open-argument` ([Writing a subset](#writing-a-subset)). A lone qualified tag, `Either.Left Int`, names its union the same
  way, and is the one-arm subset of it ([Narrowing a named union to a subset](#narrowing-a-named-union-to-a-subset)); so is
  an arm named through its union, `Number.Int`.

```salvo
type Either<A, B> = Left A | Right B
type Verdict = Good Int | Bad Str | Unsure Bool

fn two(v: Good Int | Bad Str) -> Int { return 1 }       // a subset of `Verdict`
fn named(e: Left Int | Right Str) -> Int { return 2 }    // `Either<Int, Str>`
```

A set with a `None` arm is the optional of the set without it: `Int | Long | None` is `Number.(Int | Long)?`. A set of
literals alone (`"a" | "b"`) is held by no declaration and stays a set of its base type's values; a literal beside an
arm that is not a literal is `union-set:none` (declare `type Found = Int | "missing"`).
A set whose arms carry claims (`NonEmpty Str | Int`, `Good Int | Bad Str` over `provenance qualifier Good<T> for T`,
`Okay Int | Error Str` over `qualifier Okay<T> for T`, a qualifier with no body)
is held like any other: by a union declaring those claimed arms (`type Either = NonEmpty Str | Int`), or it is `union-set:none`. A written set with a projection arm (`Str in xs | Int`)
is an error (`union-set:projection-arm`), and so is one whose arms are one type told apart only by what
their claims are about (`Idx(a) Int | Idx(b) Int`, `union-set:dependent-claims`): each asks for a declared
union with tags (see [Unions over a root](#unions-over-a-root)). A set's arms are the declared arms, claims included
(see [Claims on a union and on its arms](#claims-on-a-union-and-on-its-arms)).

A subset is checked where a value crosses a wire or the host boundary: a decoded message parameter, struct field or
`decode<T>`, and what a host hands back (a platform function's or effect member's result, the answer it sends on a
`Reply`), must be one of the subset's arms, by name, or the decode fails (the host check traps). Where nothing can check
it, the subset is refused and the whole union is written instead (`union-wire:subset-not-yet`): a `Reply` parameter of
a message, a subset as an argument of another union (`Result<Ping | Pong, Str>`), and `decode` passed as a function
value. A `?:`, `?.` or `?>` over a set removes the arms
its union marks with `?|` (see [The `?|` arms](#the--arms)); a set of a union that marks none has no pick (`arm-marked:none`).

### Writing a subset

A subset of a generic union names **every type argument and root** of the union where it is written. They are
written on the union's name, before the arms; fixed by the payloads written after the tags; or generics the
declaration declares. Three spellings of the same one-arm subset:

```salvo
type Tri<A, B, C> = X A | Y B | Z C

fn written(t: Tri<Int, Str, Bool>.X) -> Int { return 1 }          // arguments before the arm
fn fixed(t: Tri.(X Int | Y Str | Z Bool)) -> Int { return 2 }     // arguments from the payloads
fn declared<C>(t: Tri<Int, Str, C>.(X | Y)) -> Int { return 3 }   // `C` is the function's generic
```

- **The spellings.** `Result<Int, Str>.(Ok | Err)` is the subset of two arms, `Result<Int, Str>.Ok` the subset of
  one (`Result<Int, Str>.Ok Int` repeats the payload, which must be the declared one: `union-subset:payload`); the
  whole union is written as `Result<Int, Str>`. A tag the union does not declare is
  `union-subset:no-tag`, a union written with the wrong number of arguments is the ordinary arity error, and a name
  that is no named union is `union-subset:not-a-union`. A union over a root names it as the union's own type does:
  `Text(xs).Plain`.
- **A generic the declaration declares** may be a type (`fn f<C>(x: Tri<Int, Str, C>.(X | Y))`) or a row
  (`fn f<...E>(x: Result<Int, ...E>.Ok)`); each call infers it from its argument.
- **An open argument is an error** in a parameter, a result, a field or a type alias (`union-subset:open-argument`):
  `fn f(x: Result.Ok Int)` leaves `E` open, and the message names the spelling to write (`Result<Int, E>.Ok`, with
  `E` written or declared). Where the arguments are the caller's to give, declare a generic. A declared generic that
  only the union's arguments mention (`B` in `Either<Lines, B>.Left`) is bound from the argument's own type, and a call
  whose argument gives it nothing to bind is refused. It is checked as any generic is: bound to a linear type
  it needs `canbe linear` (`fn spend<E canbe linear>(l: Result<Lines, E>.Ok Lines)` for a `Result<Lines, Lines>`).
- **A `let` infers what its initializer says.** `let v: Result.Ok Int = r`, where `r` is known to be `Ok`, takes `E`
  from `r`; written with nothing to take it from (`let v: Result.Ok Int = Ok(1)`) it is `union-set:cannot-infer`. A
  pick's kept value is the arm's payload, so `let v: Result.Ok Int = r ?: return 0` has nothing to take `E` from either.

### A named union inside another

A named union used as an arm of another is **one arm**: `type Code = ParseError | Timeout` has two arms,
and a `ParseError` passed where a `Code` is wanted is wrapped in the `ParseError` arm, not spread into
`Code`. A `when` over a `Code` names that arm, and inside it the value is a `ParseError`:

```salvo
struct Timeout { after: Int }
type ParseError = UnexpectedEnd | InvalidValue Str
type Code = ParseError | Timeout

fn parse(p: ParseError) -> Str {
    return when p {
        is UnexpectedEnd { "end" }
        is InvalidValue why { "invalid ${why}" }
    }
}

fn describe(c: Code) -> Str {
    if c is UnexpectedEnd {                       // reaches into the `ParseError` arm
        return "the input ended"
    }
    return when c {
        is ParseError e { parse(e) }             // the binder is the `ParseError`
        is Timeout t { "timed out after ${t.after}" }
    }
}
```

The inner union's tags and arms are **reachable** through it where no other arm has them: `c is
UnexpectedEnd` tests the `ParseError` arm and then its payload, and narrows `c` to that tag. When two
arms hold what a check tests (`Boom` in both `A` and `B` of `A | B`), it is an error: test the arm
first. A `when` does not reach through: its arms are the outer union's.

A value of an arm of the inner union lifts through both: `let c: Code = UnexpectedEnd` is `UnexpectedEnd`
in `ParseError`, in `Code`. A function over the named union is reached from the wider one as a value
of that arm: with `show(j: Json)` and `show(s: Str)`, `show(u) over *` on a `Key = Json | Str` runs
`show(Json)` for the `Json` arm and `show(Str)` for the `Str` arm ([Calling a function with a
union](#calling-a-function-with-a-union)).

**An optional of a named union is an `Option` of it.** `Key?` is `Option<Key>`: its `None` is the `Option`'s, not
a `Null` arm of `Key`, and a `Key` read back out of it is the union as it was, with nothing to write in either direction.

### Tags and `?|` arms in a declaration

A union declaration can name its arms. A word before an arm's type is the arm's **tag**, a bare name with
no type is an arm with no payload, and a `?|` in place of the `|` before an arm marks it for the `?` operators:

```salvo
struct Circle { radius: Int }
struct Square { side: Int }

type Verdict = Good Int | Bad Int          // two arms of one payload type, told apart by tag
type Wait = Timeout | Done                 // arms with no payload
type Outcome<T, E> = Ok T ?| Err E         // `?|` marks the arm the `?` operators remove
type Expr = Num Int | Add (Expr, Expr)     // a union may name itself
type Shape = Circle | Square               // an arm with no written tag is tagged by its type's name
```

An arm without a written tag takes the name of its type's outermost named constructor: `List<Int>` is
`List`, `Int?` is `Option`, and an alias is read through (`type Names = List<Str>` makes a `Names` arm
`List`). An arm that has no such name (a tuple, a function type, a projection, an alias of one) needs a
written tag (`Pair (Int, Int)`), and so does an arm whose type is a type variable (`Left T`). A
dotted type takes its last segment (`AttributeValue.S` is the arm `S`).

A generic type's arm is named by that tag with no type arguments, in `is`, in a `when` head, in a chain and
in a `let` binder, as a non-generic tag is. `is List<Int> xs` is the same test written as the type:

```salvo
type Data = List<Int> | Map<Str, Int> | Str

fn weight(d: Data) -> Int {
    if d is List xs {                  // the arm `List`, whose payload is a `List<Int>`
        return size(xs)
    }
    when d {
        is Map m { return size(m) }
        is Str _ { return 0 }
    }
}

fn first(d: Data.List) -> Int {
    let List xs = d                    // `d` is exactly that arm
    return size(xs)
}
```

A bare generic name that is no arm of the tested union (`xs is List` on a plain `List<Int>`) is still a type
written without its arguments.

In any declaration, two arms may not share a tag (`union-decl:duplicate-tag`), may not be one type
once their claims are erased (`union-decl:claim-only-arms`), and may not need a tag they lack
(`union-decl:untagged-arm`, `union-decl:untagged-variable`). A provenance qualifier leading an arm is
always a claim, never a tag: `Good Int` is the arm `Int` with the claim `Good`, and `Good A | Good B | Bad
Str` is three claimed arms of three types. Such a union is a type of its own like any other: its
values are tested by claim (`v is Good`) or by type (`v is Int`), and `v :: -Good` drops the claim once
`v` is narrowed to that arm. Arms that differ only by a claim are
written with tags, and the tag, not what was proved about a value, says which arm it is in:

```salvo
type Text = Full NonEmpty Str | Plain Str   // not `NonEmpty Str | Str`
type Either<T> = Left T | Right Str         // not `T | Str`
```

A union written out in a signature is held to the same rules: `NonEmpty Str | Str` there is
`union-set:claim-only` and `T | Str` is `union-set:untagged-variable`, each asking for a declared union
with tags.

A name in a union declaration that is no type declares a tag, so a misspelled type is a tag. When a
tag's name is close to a type, qualifier or claim in scope, the compiler warns
(`union-decl:tag-like-type`):

```salvo no-check
type A = Strng | Int        // warning: `Strng` declares a tag; did you mean the type `Str`?
type B = Mutt List<Int> | Str   // warning: did you mean the qualifier `Mut`?
```

A tag is a name wherever its union is in scope: written bare when only one union in scope declares it,
and a bare tag two unions declare is an ambiguity (`union-tag-scope:ambiguous`). A union you declare shadows a
standard-library name in its module, so a module may declare its own `Ok`.

A tag and a type may share a name. In a declaration a bare arm name is the type when a type of that name is in scope
and declares a tag otherwise: `type Number = Int | Long` has type arms, and `type Stops = Timeout | Cancelled` has tags
when no such types exist. A bare arm written before its type existed reads as the type once the type comes into scope,
and the compiler does not warn about it; writing the tag with its union's name (`Stops.Cancelled`) in the declaration
keeps it a tag, and hovering an arm shows which reading it got.

At a use site, a bare name that is both a type in scope and a declared tag is decided by the type expected there. When
that is the tag's union, the name is the tag; when it is the type, or a union that holds the type, the name is the
type. In an `is` test or a `when` arm, the expected type is the type of the value being tested, so `is Cancelled` over
a `Stops` is the tag. Anywhere the expected type decides nothing (there is none, or it
is some other type), the name is ambiguous (`union-tag-scope:type-or-tag`), and you write `Stops.Cancelled` for the tag
or `Cancelled@errors` for the type:

```salvo no-check
struct Cancelled { n: Int }

type Stops = Timeout | Stops.Cancelled Int

fn stop() -> Stops {
    return Cancelled 3          // the tag: the expected type is `Stops`
}

fn main() -> None {
    let s: Stops = Cancelled 4  // the tag
    let c = Cancelled { n: 1 }  // the struct: a struct literal names a type
    let x = Cancelled 3         // error: nothing here says which `Cancelled` is meant
}
```

A tag may be written with its union's name before a dot, which is always the tag, whatever types of that name
are in scope; the type is then named through its module, `Cancelled@errors`:

```salvo no-check
struct Failed { n: Int }

type Stops = Timeout | Stops.Failed Int     // the tag `Failed`, beside the struct `Failed`
```

A payload-less tag written this way works beside a type of the same name too
(`type Stops = Timeout | Stops.Cancelled` next to `struct Cancelled`): the two are different types, and the
generated code gives the tag's value a name of its own.

A declaration with one arm beside `None` is its own type: `type Shape = Circle | None` is the `Option` of the one-arm
union `Shape.Circle`, not a `Circle?` (an alias, `type Shape = Circle?`, is the `Circle?`). `type Maybe = Maybe Int |
None` is not refused for naming its union: the `None` beside one arm makes an optional, not a second arm.

Only a union of one arm may use its own name as its tag (`type Code = Code Int`). In a union of several
arms the name is the union's, so an arm tagged with it is refused at the arm (`union-decl:own-name-tag`):

```salvo no-check
type Wide = Wide Int | Other Str   // error: in a union of several arms `Wide` names the union
type Wide = Whole Int | Other Str  // give the arm another tag
```

A use of the refused tag reads as `Unknown`, so the declaration is the one diagnostic.

A union whose tags are all its own can be used: it names a type, and its tags are applied (`Good 3`).

### Using tags

`Good x` applies a tag a union declares to the value after it (`Good 3` is a `Good Int`), and `Good Int` is the tag as a
type, so a tag can be an arm of a written set: `Good Int | Bad Str` is a subset of the union that declares them. The
value after a tag is one primary expression: a literal, a name, a call, a struct literal, a bracketed expression or
another tag application, so `Err Invalid Diagnostic { pos, message }` is `Err(Invalid(Diagnostic { pos, message }))`,
and `Err(Invalid Diagnostic { … })` and `Err Invalid(Diagnostic { … })` mean the same. Anything longer is bracketed:
`Ok(a + b)`. A tag written through its union applies the same way: `Json.Object Map("name": "roland")` and
`Json.Object(m)`. An arm with no tag of its own is applied through its union, `Json.Bool true`, which is `true` as the
one arm `Json.Bool`. A call after a tag takes its type arguments from the arm's payload, as from any expected type:
`Ok List("x")` into a `Result<List<Json>, Str>` is a `List<Json>`, and `Map(…) :: Json` puts the map into `Json`'s
`Object` arm, the one arm whose payload it fits, as `let j: Json = Map(…)` does.

A tag is its own type. `Good (Good Int)` is a different type from `Good Int`, `Good (Bad Int)` from `Bad (Good Int)`,
and a union holds one payload type per tag (`Good Int | Good Str` is refused; `Good (Int | Str)` is one arm). Two tags
over one payload type, `Good Int | Bad Int`, are two arms. With nothing expected, `Good 3` is a `Good Int`; a union
whose arguments the payload does not fix is typed as the one arm, with `Never` for each argument left open. For `type
Outcome<T, E> = Fine T | Broke E` the value `Fine 3` is `Outcome<Int, Never>.Fine`, and `Broke "x"` is `Outcome<Never,
Str>.Broke`. For std's `Result`, `Err "hello"` is `Result<Never, Str>.Err` and `Ok 3` is `Result<Int>.Ok` (a row of
`Never` is the empty row). `Never` is below every type, so the value widens to the union wherever one is written:

```salvo
fn parse(s: Str) -> Result<Int, Str> {
    let bad = Err "empty"               // Result<Never, Str>.Err
    if s.size() == 0 {
        return bad                      // the Err arm of a Result<Int, Str>
    }
    return Ok 1
}

fn or_else<T>(r: Result<T, Str>, fallback: T) -> T => r, !fallback {
    return when r {
        is Ok v { v }
        is Err _ { fallback }
    }
}

fn demo() -> Int {
    return or_else(Err "x", 3)         // T is Int: Never joins with Int
}
```

A name holds one arm for its life: `let e = Err "a"` then `e = Ok 3` is refused, and the message writes the annotation that holds
either arm, `let e: Result<Int, Str> = Err "a"`. A type written where the value goes (`let r: Outcome<Int, Str> = Fine 3`, a
parameter: `take(Broke "x")` for `fn take(r: Outcome<Int, Str>)`, when every overload of `take` the call could still mean takes
that one type there) still decides the arguments, and the value is then of that union.

A tag is transparent where a plain payload is wanted: a `Good (Bad 3)` passes to `f(Int)`, `Good x + 1` is `(Good x) + 1`
and an `Int`, and a field read, a dot call or a `for` over a tagged value is the payload's. That holds of a value *built
by* a tag with no type expected of it. A value whose type is the arm (a parameter written `Verdict.Good Int`, a name
narrowed to `Good`) is not transparent: it is its union holding that arm, and its payload is reached through a binder
([Narrowing a named union to a subset](#narrowing-a-named-union-to-a-subset)). A container is not transparent either: a
`List<Good Int>` is no `List<Int>`.

```salvo
type Verdict<T> = Good T | Bad T

fn describe(n: Int) -> Int { return n }

fn run() -> Int {
    let g = Good 3
    return describe(g) + g + 1
}
```

`is Good` and a `when` arm select the arms over a tag, so two tags over one payload type are told apart at run time, and
a tag with no payload is a value of its own, written without braces (`Timeout { }` is `tag-unit:not-a-struct`):

```salvo
type Verdict = Good Int | Bad Int | Timeout

fn describe(r: Verdict) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
        is Timeout { "timeout" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(Good 3))
    println(describe(Timeout))
}
```

At run time a named union is a sealed interface on Kotlin and an enum on Rust, with a variant per arm named by its tag,
so `Good Int | Bad Int` holds two `Int`s that no test can confuse. The `?` after a tag's payload belongs to the payload:
`type Slot = Held Int? | Empty` has the arm `Held (Int?)`, and `Held None` is a value of `Slot`, not its absence. The same
holds when the union has a `None` arm of its own: in `type Weird = Good2 (Int?) | None`, `Good2 None` is the arm `Good2` holding
`None`, and `x is None` is true only of the union's own `None`, on both backends. An
optional of a tag application is bracketed, `(Held Int)?`.

### An arm that declares its fields

An arm can declare its payload in place: its tag, then the braces of its fields. `InvalidValue { pos: Int,
message: Str }` is an arm tagged `InvalidValue` over a struct of those two fields, which has no other name:

```salvo
type JsonParseError = UnexpectedEnd | InvalidValue { pos: Int, message: Str } : ToStr<self> by auto, Eq<self> by auto

fn fail(at: Int) -> JsonParseError {
    return InvalidValue { pos: at, message: "bad" }   // the tag, then the fields: the arm of the expected union
}

fn at(e: JsonParseError) -> Int {
    if e is InvalidValue {
        return e.pos                                   // a name narrowed to the arm reads its fields
    }
    return -1
}

fn text(e: JsonParseError) -> Str {
    return when e {
        is InvalidValue v { "${v.pos}: ${v.message}" } // a binder is the struct of the fields
        is UnexpectedEnd { "end" }
    }
}
```

- **Where the fields are read.** On a name narrowed to the arm, on a parameter or an `Err` binder of the arm's
  type (`JsonParseError.InvalidValue`), and on a binder. Never on the whole union: `e.pos` before the test is
  `struct-field-resolve:not-a-struct`. Every other use of the narrowed name stays the arm's: passing it, `==`,
  `"${e}"` and `to_str(e)` are the union's, and the payload is reached by a binder.
- **Writing.** A field is written through a binder (`is Rect r { r.w = r.w + 1 }`), and only where the arm is
  `Mut` (`| Mut Rect { w: Int, h: Int }`). Through the narrowed name it is `union-struct-arm:write-through-name`.
- **The literal.** `InvalidValue { pos: 3, message: "bad" }` names the arm by its tag, as a tag applied to its
  payload does: the union is the expected one, or the one in scope that declares the tag (two are
  `union-tag-scope:ambiguous`). Every field is named unless it has a default (`next: Int = 0`); an arm with no
  fields is a tag with no payload, and `Done { }` stays `tag-unit:not-a-struct`.
- **Parameters, defaults and docs.** The fields take the union's type parameters (`type Page<T> = Empty | Full {
  items: List<T> }`), their defaults, and a `//` doc comment above each. The union's `: ToStr<self> by auto` and
  the other obligations of its clause cover the arm's fields too, and the text of an arm is its tag over its
  fields (`InvalidValue { pos: 3, message: bad }`).
- **Functions.** A union's functions are in its own body, after the arms (`type U = A | B { x: Int } { fn … }`),
  not among an arm's fields (`union-struct-arm:fn-in-fields`). A field and a function of the union with one
  name is `union-struct-arm:field-fn-collision`; a field written twice is `union-struct-arm:duplicate-field`.
- **Recursion.** A field may name the union (`type Tree = Leaf | Node { left: Tree, right: Tree, value: Int }`).
- **On the wire** an arm is its tag and its fields.

### Recursive unions

A union may hold itself, directly, in a tuple, under `?` or in a container:

```salvo
type Expr = Num Int | Add (Expr, Expr) | Neg Expr | Wrap Expr?

fn eval(e: Expr) -> Int => e {
    return when e {
        is Num n { n }
        is Add pair { eval(pair.0) + eval(pair.1) }
        is Neg child { 0 - eval(child) }   // the binder is the child
        is Wrap inner {
            if inner is Some wrapped {
                eval(wrapped)              // the child, past the `None`
            } else {
                0
            }
        }
    }
}
```

The binder is the arm's payload, and that holds when the payload is of the union's own type too: under `is Neg child`,
`child` is an `Expr in e` and `eval(child)` recurses on the child. The narrowed `e` is still the whole value: under
`if e is Neg`, `eval(e)` passes the `Neg` itself, and `return e`, `let z: Expr = e`, a field or a list element take
the value, never its child.

A recursive union refers to itself at its own type arguments: `type Tree<T> = Leaf T | Node (Tree<T>,
Tree<T>)` is one type at every level, and `Deeper Grow<List<T>>` inside `Grow<T>` would be a new type at
each level (`union-decl:non-regular`). Some arm must be buildable without a value of the union: a unit
tag, a payload with no reference to it, or one with the reference under `?` or in a container;
`type Loop = Here Loop | There (Int, Loop)` has no value (`union-decl:no-base`). A struct still may not
contain itself (`type-no-cycle`): a recursive union, or a `List` of the struct, is the way to write one.
On Rust an arm that holds the union holds it boxed, which costs an allocation per level; Kotlin needs
nothing. A recursive union with a row parameter cannot be declared at its own arguments (`union-decl:non-regular`, then `union-row:bare`), and one with roots cannot be used (`union-decl:not-yet`); `?|` arms are fine.

A field or a tuple element narrowed to an arm that holds its own union (`if b.e is Neg { depth(b.e) }`) is
refused: read in place it would be the whole value, and there is no name to say the arm. Bind the arm instead,
`when b.e { is Neg child { depth(child) } … }`.

### The `?|` arms

The `?` operators (`?:`, `?.`, `?>`) remove the arms their union marks with `?|`, not the last arm.
`Int?` is `Option<Int> = Some Int ?| None`, so `x ?: 0` removes `None`. A union you declare marks its own:

```salvo
type Either<T, E> = Good T ?| Bad E
type Two = A Int ?| B Str ?| C Bool

fn first(e: Either<Int, Str>) -> Int {
    return e ?: 0           // an Int: the kept `Good` arm joined with the `0`, as for `Int?`
}

fn only_a(t: Two) -> Int {
    let n = t ?: return 0   // `B` and `C` are removed; `_` on the right is the `Two.(B Str | C Bool)` subset
    return n                // `t` is a `Two.A` below, and `n` a copy of its `Int`
}
```

The kept side of a pick is a value, not a view: `t ?: return 0` is the payload of the one arm it keeps (an `Int` above,
bound as a `let` binds, a copy or a move), and the subset of the kept arms where it keeps several. `_` on the right is the
same for the removed arms: with one removed arm it is that arm's payload (`r ?: throw(_)` throws the `Err`'s
payload, and `?: return Fail _` hands it on under a tag), and with several it is their subset.

Every `?|` arm comes after all the
`|` arms (`union-decl:marked-order` otherwise), so the first arm is never marked and a union always has an arm a pick
keeps; a `?` prefix on an arm is not syntax. A `?` that touches the `|` after it is the separator, so
`Held Int? | Empty` is an optional payload then an unmarked arm, `Held Int? ?| Empty` is an optional payload then a
marked arm, and `Held Int?| Empty` is `Held Int` then a marked `Empty`. A declaration's arm list continues on
following lines that begin with `|` or `?|`, with no parentheses:

```salvo
type Reply = Data Str
    | Waiting
    ?| End
    ?| Failed Str
```

A `|` may not end a line, and outside a declaration's own arm list (a parameter, a return type, a type argument)
a union breaks only inside parentheses. `salvo fmt` writes a declaration's union of up to three arms on one line
and a longer one with an arm to a line, as above, whatever the author wrote; a union the author put inside
parentheses keeps them.

A pick over a union that marks no arm among the ones its subject holds is an error (`arm-marked:none`: `x ?: 0` where
`x` is an `Int | Str | Bool`, or where `x` was narrowed to an arm that is not marked), and so is one where every arm the
subject holds is marked (`arm-marked:all`: `r ?: 0` on a `Result<Int, Str>` narrowed to `Err`), which would leave
nothing for the other side. `?.` applies its link to the unmarked arms and
`?>` replaces them.

### Rows and free unions

A union may take one **row parameter**, written last as `...E`. Its argument is zero or more types, and the arm
whose payload is `...E` holds whichever the use binds:

```salvo
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }

type Outcome<T, ...E> = Done T ?| Fail ...E

fn nothing() -> Outcome<Int> {                           // no types: there is no `Fail` arm
    return Done 1
}

fn one() -> Outcome<Int, ParseError> {                   // one type of any kind: `Fail` holds it
    return Fail(ParseError { at: 3 })
}

fn many(n: Int) -> Outcome<Int, ParseError | HttpError | Timeout> {   // two or more: a free union
    if n == 1 {
        return Fail(Timeout { ms: 30 })
    }
    return Done n
}
```

The `|` in a row argument makes a **free union**, a set of members that is no union you declare. Its identity is
the set of its members, in whatever order you wrote them (`ParseError | HttpError` and `HttpError | ParseError` are
one type, and `A | A` is `A`). Its members are named types that a backend can tell apart at run time: a struct, a named union
(a one-arm one such as `type Count = Num Int` as well, which is how an `Int` gets in), or an instance of a
generic struct. An `Int` or a `Str`, an alias, an optional, a literal, a container, a tuple and a function type
are not members (`free-union:member`), `Box<Int> | Box<Str>` are one class at run time (`free-union:erasure`), and
a member may not be an arm of another member (`free-union:overlap`: `Circle | Shape` when `Shape` has a `Circle`
arm). Two unions that share an arm are two members, and so are two one-arm unions of one tag and payload
(`type Count = Num Int` and `type Other = Num Int`): a `Count` lifts into `Count`, `r is Other` is false for it, and a
bare `Int`, which either would take, is ambiguous (`union-arm-entry:several`). In a row argument, a set that is written with its union's name
(`Number.(Int | Long)`) is a subset of that union and one type, and a set that is not is a free union even
if a named union of those arms is in scope.

A free union is never a value you write: `let x: ParseError | HttpError` is `union-set:none`, and so is
one as a parameter, a field or a list element. It exists as a row argument, and you reach it through the value
that holds it. A value lifts into the member it is, and a bare tag lifts into the one member that declares it:

```salvo
type Code = Gone | Slow Int
type Fault = Bad | Worse Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn fetch(n: Int) -> Outcome<Int, Code | Fault | Timeout> {
    if n == 1 {
        return Fail(Slow 2)             // `Slow` is an arm of `Code` only: lifts through `Code`
    }
    if n == 2 {
        return Fail(Timeout { ms: 5 })  // a `Timeout` is the member `Timeout`
    }
    return Done n
}

fn describe(r: Outcome<Int, Code | Fault | Timeout>) -> Str => r {
    if r is Code {                      // tests the `Fail` arm, then the member
        return "code"
    }
    if r is Timeout {
        return "timeout ${r.ms}"        // `r` is the `Timeout`
    }
    return "other"
}
```

A check for a member narrows the value to that member, and the other side keeps every arm, since the `Fail` arm
still holds the other members. A check for the row arm itself (`r is Fail`) keeps the value its union's subset:
the payload is not a value of its own.

The same rule holds for any arm whose payload is a row, in any union: the free union is reached through the value
that holds it, never as a value of its own.

- **A member's tag** is reached through the member that has it: `r is Slow` above tests the `Fail` arm, then
  `Code`, then `Code`'s `Slow` arm, and narrows `r` to `Code.Slow Int`. When two members declare the tag, the bare
  check is an error (`free-union:tag-ambiguous`) and you qualify it with the member: `r is Code.Slow`.
- **A `when`** may mix member heads, member-tag heads and the arm itself. A member counts as covered when all its
  tags are, the arm when all its members are, and a `when` that leaves some out names them:

  ```salvo
  type Code = Gone | Slow Int
  type Fault = Bad | Worse Int
  struct Timeout { ms: Int }
  type Outcome<T, ...E> = Done T ?| Fail ...E

  fn kind(r: Outcome<Int, Code | Fault | Timeout>) -> Str => r {
      return when r {
          is Done { "done" }
          is Gone { "gone" }        // a tag of `Code`
          is Slow { "slow" }        // `Code` is covered now
          is Fault { "fault" }      // a member
          is Fail { "timeout" }     // what is left of the arm
      }
  }
  ```
- **`f(r) over *`** splits the row arm by member, beside the union's other arms: one call per member, each taking
  the member itself. Narrowed to the row arm, `if r is Fail { log(r) over * }` calls `log(Code)`, `log(Fault)` or
  `log(Timeout)`. A user's union with a row works the same way: on a `type Bag<...E> = Item ...E | Empty`,
  `name(b) over *` on a `Bag<Apple | Pear>` calls `name(Apple)`, `name(Pear)` and `name(Bag.Empty)`.
- **No function is derived or filled in for a union that holds a free union**, `eq`, `hash`, `cmp` and `to_str`
  included, and none takes the free union itself. `r1 == r2` on two `Result<Int, A | B>` is refused
  (`union-derive:free-union`), and so is an implicit fill such as a `Set` or `sort` over one; a call is written with
  `over` at each use (`eq(r1, r2) over * else { false }`). This holds for std's unions (`Result`, `Read`). A union of
  your own with a row may declare a function per instance in its own file ([Stamping at a union](#stamping-at-a-union)).
  A row of one type is that type, not a free union, so `Result<Int, A>` keeps std's generic functions.

A row of no types leaves the arm out: `Outcome<Int>` is `Outcome.Done Int`, a `Fail` check on it is
`is-union:no-arm-matches`, and `x ?: 0` on it removes nothing, which is a warning (`arm-marked:dead`). A value
moves from a row to a larger one (`Outcome<Int, ParseError>` to `Outcome<Int, ParseError | HttpError>`) by being
rebuilt: see [Widening a row](#widening-a-row).

A `when` over a row of no types needs only the arms left: `when r { is Done { … } }` on an `Outcome<Int>`.

A function may take a bare row type, `fn wrap<...E>(x: ...E) -> Result<Int, ...E> => !x { return Err x }`, with the limits
`throw` has: the argument is one member's value, lifted in at the call, and in the body it can only be handed on (as
a tag's payload, to `throw(x)`, or to another `...E`-typed parameter); an `is`, a call or a `let` copy of it is
`union-row:value-use`.

A function generic over a row takes `...E` as a type argument and passes the row arm on unchanged:

```salvo
type Outcome<T, ...E> = Done T ?| Fail ...E

fn map_ok<T, U, ...E>(r: Outcome<T, ...E>, f: (T) -> U) -> Outcome<U, ...E> => !r, f {
    if r is Done v {
        return Done f(v)
    }
    return r                // the `Fail` arm, whatever its members
}
```

It cannot inspect `E`: nothing is known of its members, and on Kotlin an erased body could not test for them. So a
check or a `when` head that names a member inside it is an error (`union-row:inspect`); testing the arm itself (`r is
Fail`) is not. The caller, who knows the members, tests them. `...E | Timeout` adds a member to a row (one already
in `E` is not added twice), and since a member is a named type, a call that binds `E` to a type that is not one
(`Str`) is an error naming the signature that asks for it (`free-union:member`). A function that grows a row in its
signature type-checks, and both backends generate it (Rust rebuilds the result at a call whose members are known, and refuses a call inside another generic whose row is still open, `rs-row-grow:open`). A row of no types is not inferred
at a call to a function generic over the row. A row is no type of a value: writing it without `...` (`x: E`) is
`union-row:bare`.

### Message sets

An actor effect's messages are a union the compiler writes for you: `message[Inventory]` is a named union with one arm per
send member, each arm the struct of that member's parameters, so `m is .Restock` and `m is Inventory.Restock` test an arm as for
any named union ([Concurrency](Concurrency.md)). `message[Inventory, Payments]` is the free union of the two sets, one
member per protocol. A test that names every message of one protocol is the member's own and narrows to that
`message[Inventory]`; a test of one struct narrows to the struct. A message set beside another arm is a set no
declaration holds, so `message[Inventory] | Int` is `union-set:none` unless `type InvOrInt = message[Inventory] | Int` is in scope, the
declaration that holds it with the set as one arm (the written set then reads as `InvOrInt`).

### Widening a row

`Outcome<Int, ParseError | HttpError>` and `Outcome<Int, ParseError | HttpError | Timeout>` are two types: each
free union is a type of its own (on Rust it is its own enum of its members), so a value passed from the one to the other
is **rebuilt**, one match on the arm and one on the error, as Rust's `?` does through `From`. Where it happens is
the rule for a conversion between two instances of one union: implicit at a `return`, an annotated `let`, a field
and a call argument.

```salvo
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn fetch(url: Str) -> Outcome<Str, HttpError | ParseError> => !url { return Done url }
fn report(r: Outcome<Str, HttpError | ParseError | Timeout>) => !r { }

fn load(url: Str) -> Outcome<Str, HttpError | ParseError | Timeout> => !url {
    return fetch(url)               // rebuilt at the return
}

fn show(url: Str) => !url {
    report(fetch(url))             // rebuilt at the call too
}
```

A row only grows: `Outcome<Int, ParseError | HttpError>` is not an `Outcome<Int, ParseError>`, and a member the
larger row does not have is no widening. The rebuild consumes its source, so it is refused for a value that is
borrowed, or a place such as a field (`copy(x) ::` converts a copy), and for a container of the union (a
`List<Outcome<Int, A>>` is no `List<Outcome<Int, A | B>>`) or an optional of it: narrow the optional first.

**Passing an error on** is the same rebuild for one arm. In `let n = parse(s) ?: return _` the `_` is what the pick
removed holds, the `ParseError` of an `Outcome.Fail ParseError`, returned from a function whose own type is another
`Outcome`, say `Outcome<Str, ParseError | HttpError | Timeout>`: the payload lifts into the `Fail` arm there as a bare value
does, rebuilt as that row. The `Done` types need not agree (`Int` and `Str` above), since the `Done` arm is not there.
`Fail(_)` and `Fail _` say the same with the tag written, as a value of a tag that carries a payload is made anywhere.

## Converting a union

A conversion that keeps every arm apart (each arm into an arm of its own) is allowed anywhere: `Str |
Int` into `Int | Str`, `NonEmpty Str | Long` into `Str | Long`, `Good Int | None` into `Int?`. Each
arm of the value enters its most specific arm of the target: `Yes Int | Other Str` into `Other Str | Yes Int`
puts a `Yes Int` into the `Yes Int` arm, and a `NonEmpty Str` into `NonEmpty Str | Int` enters the
`NonEmpty Str` arm.

**A union of several arms is never a value of a type that is not a union.** `Result<Int, Int>` is not
an `Int`, though each of its arms holds one, and `Text` (`Full NonEmpty Str | Plain Str`) is not a
`Str`: giving such a union where one is wanted would lose which arm the value was in, so it is an error
at a `let` with a type, a return, a field, a default, an assignment and a call alike. Test it first and bind
the arm's payload ([narrowing](#narrowing-a-named-union-to-a-subset)):

```salvo
fn read() -> Result<Int, Int> { return Ok 1 }

fn demo() {
    // let n: Int = read()        // error: the union fits `Int` only arm by arm
    let r = read()
    if r is Ok v {
        let _n: Int = v           // fine: the binder is the `Ok` payload, an `Int`
    }
}
```

Unions of literals are their base everywhere, since their arms are one arm at run time.

**`::` does not reach a payload.** A value that is one arm (`Json.Str`, `Json.Num`) is not its payload, and `j :: Str` or `j ::
Int` on it is no way to say so: it is the same payload-read error. A binder reaches the payload (`is Str s`, or `let Str s = j`
where `j` is exactly that arm). `::` converts between unions and drops claims (`x :: -NonEmpty`).

**A call over the arms is written `over`.** With only `takes(Int)`, `takes(read())` is an error, and
`takes(read()) over *` runs `takes` once per arm, which matters when there is more than one overload
(with `takes(Int)` and `takes(Result<Int, Int>.Ok)`, the `Ok` arm reaches `takes(Result<Int, Int>.Ok)`). The same holds wherever a
function is chosen for the argument: a generic one (`xs.add(read())` on a `List<Int>`), a function value
(`f(u)` with `f: (n: Int) -> Str`), the enclosing function's own implicit (`to_str(u)`, `u == w`, `-u`
and `u + 1` through a `?to_str`, `?eq`, `?neg` or `?plus` over `Int`, and a `for` over the union through
an own `?iter` or `?next`), a capture, a function passed by name, and an interpolation, which is the
call `to_str(u)`: `"${u}"` uses the union's own `to_str`, and `"${to_str(u) over *}"` runs `to_str` for
each arm.

**A union inside a type argument is not converted**: a `List<Result<Int, Int>>` is no `List<Int>`;
`map` makes one.

### Converting one named union into another

Two named unions are two types, even with the same arms, and a value of one is **rebuilt** as the
other: each arm of the value enters the arm of the target **with the same tag**, whatever its position
and its type, or, for an arm with no written tag and no arm of its tag in the target, the one arm its
value lifts into. Only the arms the value's own type holds count, so a value narrowed to some arms
needs a home for those only.

```salvo
type Fst2 = Fst Int | Snd Int
type Snd2 = Snd Int | Fst Int

fn swap(a: Fst2) -> Snd2 => !a {
    return a                      // `Fst 1` is `Snd2.Fst 1`: by tag, not by position
}

type Wide = Bad Str | Ok1 Int | Extra Long
type Small = Ok1 Int | Bad Str

fn narrow(w: Wide) -> Small => !w {
    if w is Ok1 | Bad {
        return w ::               // `Extra` is not in `w` here, so it needs no home
    }
    return Small.Bad "extra"
}
```

An arm that is itself a named union maps as **one** arm (with `type Key = Json | Str` and `type Plain
= Str | Json`, a `Plain` holding a `Json` becomes the `Json` arm of `Key`), never spread into its own
arms. Two arms of one tag over different payloads convert the payload by the same rule: with `type R1
= Ok2 Int | Err2 PE` and `type R2 = Ok2 Int | Err2 PH`, a `PE` inside `Err2` is rebuilt as a `PH`.
A payload that is no union lifts into the union payload of its tag (`Good Int` into `Good (Int | Str)`, with `Int | Str` a declared union),
as a lift does anywhere. An arm with no home, an arm that lifts into several arms with none the most specific, and an arm of
its tag whose payload does not convert (`Ok1 Int` into `Ok1 Long`) are errors naming the arm.

The rebuild is implicit where the target type is written for the value (a `let` with a type, a
return, a field, a default) and written `::` at a call argument (`key(p ::)`), since a call is not told which
declared union the value is meant for. It is **by value
only**: it consumes the value it rebuilds, so a parameter is given up (`=> !p`) or copied (`copy(p)
::`); a union whose payloads are all scalars is copied for free and stays. A field of a value the
function only borrows, rebuilt, is an error (`copy(b.v) ::` converts a copy), a union of `Mut` or
borrowed arms is never rebuilt (it is a place), and a container is converted element by element with
`map`. Within one named union nothing is rebuilt: a subset widens in place, and a `::` there does
nothing.

**Re-typing** with `::` converts explicitly: it rebuilds a value as another declared union. A type written after `::` is the target: `p :: Key` rebuilds a `Plain` as a `Key`. The type is read to
the end of its line, a union included, so a pipeline after one needs parentheses (`(p :: Key) |> f(_)`).
The bare form, `::` with nothing after it, converts to the type the position expects:

```salvo
type Integral = Int | Long
type Number = Int | Long | Double

fn report(r: Number) -> None { }

fn demo(i: Integral, j: Integral) -> Number => !i, !j {
    report(i ::)                        // re-wrapped into the parameter's union
    return j ::                         // into the declared return type
}
```

A bare `::` argument picks its overload by the value's own type, and converts to the parameter of the
one chosen: with `f(A | B)` and `f(A | B | C)`, `f(x ::)` reaches the first for an `x: A | B`. Where
nothing says which type is expected (`let v = x ::`) it is an error, and so is a target that is a bare
type variable (`T?` in a function generic over `T`), which says nothing of its arms, unless the value
already fits it (an `x: T` into `T?`). Every arm of the
value needs a home in the target, and an error names the arms that have none. Qualifiers are never
added: `xs :: NonEmpty List<Int>` on a plain `List<Int>` keeps a qualifier the value does not carry,
an error rather than a conversion (test with `is NonEmpty`). `place ::= T` is `place = place :: T`,
an assignment of the converted value; the bare `s ::=` converts `s` to its declared
type, forgetting a narrowing. A list of qualifiers re-typing the place itself writes nothing.

**Widening a union is implicit; narrowing and re-wrapping are written.** A union handed to a call's parameter, or
assigned to a local, of a union with more arms (`report(read())` above, `w = read()` for a `w: Good Int | Bad Str |
Timeout`, a `Json` given to a `Json?`) is widened by itself, as it is where its target type is written for it (a `let`
with a type, a declared return, a field, a default, an element written (`xs[i] = u`) and a branch's join); a handler's
construction, a send's payload and a call through a function value are calls here. A value that is not a union is
lifted into one anywhere (an `Int` into `Int?`, a `Circle` into `Circle | Rect`). What `::` is for is a conversion
that is not a widening: merging arms (a `Result<Int, Int>` given to an `Int | Str` merges two arms and adds one),
mapping the arms of one declared union onto another's, and lending a place again. A local narrowed by `is` and passed
back to its declared type is widened by itself (`if u is A | B { wide(u) }`). Not written: an `over` handing each part
to its function. A union declared with `Mut` arms, or of borrowed ones, is a place, and `::` on a subset of it **lends
it again** into a wider subset of the same union, with nothing copied (see below).

**A place is lent again, not converted.** A subset of a union declared with `Mut` arms (or of borrowed ones), widened at a
call, is written `::` like any other, and then `::` re-lends the place into the wider subset: every arm of the
place enters the arm of its own, of the same kind (`Mut` into `Mut`, borrowed into borrowed) and the same claims, and the
arms the target adds are lent too. A write through the wider union reaches the original.

```salvo
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type MAbc = Mut A | Mut B | Mut C

fn grow3(v: MAbc) -> None {
    when v {
        is A a { add(a.xs, 7) }
        is B { }
        is C { }
    }
}

fn pass(v: MAbc.(A | B)) -> None {
    grow3(v ::)             // lent again into the whole union; without `::` it is an error
}
```

**What cannot be converted:** a place (a `Mut` or borrowed union) into anything but that re-lend, since
a conversion would copy it (a rebuild into another named union, arms merged, `Mut` or a claim dropped, an owned arm added, a reshape); a container whose elements would convert
(`List<Good Int | Bad Str>` into `List<Good Int | Bad Str | Timeout>`), which `map` converts element by
element; and a value into a type it has no conversion to (`3 :: Str`). Each is an error saying which.

## Calling a function with a union

A call whose argument is a union runs on a union as a whole when a function takes it whole: one over
`A | B`, a generic `T`, or a named union's own function. When no function does, the call is **refused**,
and `over` says how to carve the union (`f(u) over *` is one call per arm, as `when` would write it):

```salvo
struct A { x: Int }
struct B { x: Str }
type AB = A | B
type IntOrStr = Int | Str

fn f(a: A) -> Int {
    return a.x
}

fn f(b: B) -> Str {
    return b.x.copy()
}

fn short(u: A | B) -> Int | Str {
    return f(u) over *        // `f(u)` alone is refused: no `f` takes `A | B`
}

fn long(u: A | B) -> Int | Str {
    return when u {
        is A a { f(a) }
        is B b { f(b) }
    }
}

fn dot(u: A | B) -> Int | Str {
    return u.f() over *       // a dot call is a call
}

fn field(u: A | B) -> Int | Str {
    return when u {           // `u.x` alone is refused: a union has no fields
        is A a { a.x }
        is B b { b.x }
    }
}
```

`f(u) over *` is the overload rule applied once per arm, not a new kind of function: there is no
"union method" to declare, and nothing like Kotlin's `sealed` dispatch or a Rust trait object is
involved. The call is a test of the argument's arm, the same one a `when` compiles to, and its result is
the join of the arms' results. The refusal of `f(u)` names `over`, so the way out is in the message.

- **One function for every arm is not a carve.** When each arm reaches the same function, and its
  parameter is no union, the union fits it only arm by arm: that is the error of [Converting a
  union](#converting-a-union), with `over *` to run it per arm.
- **A function that takes the union wins.** The call is resolved as written first. A function over `A |
  B`, a generic `T`, or a named union's own function takes the whole value, and no `over` is needed; a
  call with `over` never reaches such a function, since it is made at each part (see [below](#when-a-function-takes-the-whole-union)).
- **Each arm is an ordinary call** at the narrowed type, so the most specific overload wins there and
  qualifiers drop into parameters. An arm reaches a function over a sub-union that holds it: a `Json`
  arm of a `Json | Str` reaches `show(Json)`.
- **Operators and field reads are not carved.** An operator on a union with no function for the union
  whole is refused: `l + 1` on an `Int | Long` has no `plus(Int | Long, Int)`, and the refusal asks
  for narrowing. So does a field read, since a union has no fields (`u.x` on an `A | B`). Narrow with
  `is` or `when` with a binder (`is A a`), where each arm's payload is its own type and `l + 1` and `a.x` mean what they do on it. A
  function that takes the union (`fn plus(a: Int | Long, b: Int)`, a function `fn x(u: A | B)`) is
  found as for any call. `&&`, `||` and `!` work on `Bool` alone.
- **Several union arguments.** `two(u, v)` with two union arguments is refused too; `over (*, *)` runs
  one call per pair of arms, and a written list of parts picks the pairs.
- **Order is kept.** The argument has to be read before the call, to know its arm. So it must be the
  first argument (the receiver of a dot call, which may be any expression, like `make().f()`), or a
  variable (or a field of one) after arguments that are variables, fields or number, `Bool` and `Char`
  literals. `f(next(), u) over *` is refused rather than reading `u` before `next()` runs.
- **Implicits are carved with the call**: with no `show` over `A | B`, `label(u)` cannot fill
  `?show: (A | B) -> Str`, and `label(u) over *` fills it once per arm (`println(u) over *` likewise). An interpolated
  union is the call `to_str(u)` written for you, so it is carved the same way, `"${to_str(u) over *}"`,
  unless the union declares its own `to_str` ([Implicit
  parameters](Implicit-Parameters.md#how-a-call-resolves-an-implicit)). A function value written by name (`apply(u, show)`) is found by
  its type and is not carved; `apply(u, show over A | B)` is the carved form ([Passing a carved
  function](#passing-a-carved-function-f-over-p)).

`?.` and `?>` are not carved either: their link is one call or field read on the arms they keep
([reaching through](Data-and-Types.md#reaching-through-)), and it is refused, asking for narrowing, when
only a function for each arm exists. A link cannot carry `over`.

**In a generic function** the same rule holds, with a type variable as an arm: in `fn describe<T>(v: T |
Str, ?label: (x: T) -> Str)`, `label(v)` reaches the implicit `?label` for the `T` arm and a
`label(Str)` in scope for the `Str` arm.

### When a function takes the whole union

Without a function over the whole union, `show(u)` is refused and `over` carves it. Adding a function that
takes the union whole changes what the plain call means: it stops being a refusal and resolves to that
function.

```salvo
type Json = Num | Txt | Nul

fn show(j: Json) -> Str { return "json" }
fn show(s: Str) -> Str { return "str" }

fn print_it(u: Json | Str) [Console] {
    println(show(u) over *)   // "json" or "str", by the arm
}

type JsonOrStr = Json | Str
```

Add `fn show<T>(x: T) -> Str { return "generic" }` anywhere in scope, and a plain `show(u)` is no longer
refused: the generic takes `Json | Str` whole, so it prints `generic` for every value. A plain `show(j)`
on a `Json` is unaffected, since `show(Json)` is more specific there. The same happens to `==`: a
generic `eq<T>` over the union compares it without ever calling `Json`'s own `eq`. A generic over an
optional of its variable takes it whole too, the variable taking what `None` leaves
([Generic union arms](Generics-and-Aliases.md#generic-union-arms-and-subsets)): with
`fn show<T>(x: T?)` in scope, `show(u)` on a `Json?` binds `T = Json` and prints `generic`.

A call with `over` does not have the problem, since each part is a call at the narrowed type, where the
most specific function wins. [`over`](#carving-a-union-over) is the `when` you would write by hand,
written once: `show(u) over Json | Str` prints `json` and `str` whatever generics are in scope.

### Bare type variables

A bare type variable is no arm of a written union (`fn f<T, S>(x: T | S)` is
`union-set:untagged-variable`): a variable names no tag, so the arms are tagged in a declared union,
`type Either<T, S> = Left T | Right S`, and a value says which arm it is in.

## Carving a union: `over`

`over` says, at a call, how its union arguments are split, and runs the call once per part:

```salvo no-check
f(u) over Json | Str | None                        // three parts of one union argument
eq(a, b) over Json | Str else { false }            // two arguments, the same parts for each; cross-part is false
eq(a, b) over Json | * else { false }              // Json as one part, every other arm as it is
f(a, b) over (Json, Str) | (Str, Json) else { v }  // a type per argument, positionally
pad(u, 2) over Int | Str                           // `2` is not a union: one position
part_cmp(a, b) over (*, *)                         // every pair of arms, one call each
```

An `over` call means exactly the `when` you could have written by hand, with each branch's call spelled
once. For `eq(a, b) over Json | Str else { false }` on `a, b: Json | Str`, that is:

```salvo no-check
when {
    a is Json && b is Json { eq(a, b) }     // Json's `eq`, at `(Json, Json)`
    a is Str && b is Str { eq(a, b) }       // Str's
    else { false }                          // a Json against a Str, either way round
}
```

Each branch is an ordinary call at the narrowed types, so the most specific overload wins there, and a
bare generic binds its `T` to the part, never to the whole union: the problem of [a function that takes
the whole union](#when-a-function-takes-the-whole-union) cannot occur inside an `over`. Nothing else
about overloading changes, and a call without `over` is resolved as written, so a union that no
function takes whole is refused.

An arm with no payload (`Null`, `Timeout`) has no value to call anything with, so a branch of `eq`, `cmp`,
`to_str` or `hash` where every argument is in one such arm is answered by the tag, with no call: two
`Null`s are equal (`eq` is `true`, `cmp` is `0`), `to_str` is the tag's name, `"Null"`, and `hash` hashes
that name, unless a function is declared for that arm (`fn to_str(n: Json.Null)`), which is called. So a
union's own `eq` written as `return eq(a, b) over * else { false }` never reaches itself for two `Null`s. Such an arm belongs to its union: `Json.Null` is no value of another union that also has a
`Null` arm, so only `Json`'s functions take it.

### Positions

The **positions** of an `over` call are its arguments whose type is a union, receiver of a dot call
first: a union, an optional, `Any`, or a type variable whose bound does not exclude unions (`T is Struct
| Tuple` excludes them). An argument that is not a union (`2` in `pad(u, 2)`) is not a position and
needs no entry. A type variable or `Any` is an **opaque** position: it is not tested, it has one arm,
"the value as it is", and only `*` or its own type is accepted there. An `over` call with no union
argument at all is an error.

The other arguments are not carved: each is checked in every call at the type its parameter gives it
there, as in the hand-written `when`, so `takes(u, Mut List()) over Int | Str` builds the list each
call needs, and a lambda argument is typed by each call's parameter. A position is found from the
argument's type where the call is written: a variable narrowed there is carved at its narrowed type.
The same variable again inside one of the calls is narrowed as by hand, so `f(a, g(a) over A | B) over
A | B` is refused: in the first branch `a` is already an `A`, so the inner `B` selects nothing, and in
the second it is a `B`, no union to carve. Carve the inner call over another variable.

### Alternatives and parts

`|` separates **alternatives**, and each alternative is a **part list**: a type per position, written
as a tuple `(T1, T2)`, or one bare type `T` that applies to every position (`over Json | Str` is `over
(Json, Json) | (Str, Str)`). A listed type selects the arms of its position that fit it, as `is T` does,
so it may be a sub-union (`Json`, `Str?`, `Ok T`). A listed type that selects no arm is an error, since
it is a typo. A tuple's length is the number of positions; a wrong one is an error naming which
arguments counted.

Inside parentheses `|` is the union type operator, so `(Str | None)` is one part; at the top level it
separates alternatives. A parenthesized list with a top-level comma gives a type per position; without
one it groups a type. A tuple-typed arm takes an extra pair of parentheses, `((Int, Int))`.

### `*`, claims and `else`

Think of the positions as the axes of a grid whose cells are one arm per position. Each alternative
**claims cells**, and the call runs for a claimed cell.

1. **Alternatives with no `*`** claim first, in written order, each the rectangle of the arms it selects
   at each position, with **one call** for the whole rectangle at those types (`f(Json, Json)` once, with
   a `Json` at each position). A cell two of them claim is an error naming it: they may not overlap.
2. **Alternatives with a `*`** then claim what is left, in written order. A typed position selects its
   arms; a `*` position takes **each arm exactly as it is**, one call per arm, with no grouping
   (`NonEmpty Str` and `Str` are two arms; write the part `Str` to take them together). An
   unparenthesized `*` is the **diagonal**: one call per arm that every position holds, at that arm
   everywhere; an opaque position shares its arm with no other, so `*` alone over one beside another
   position is an error (alone, it is that position's one arm: `show(x) over *`). `(*, *)` is every
   pair of arms. A call whose cells are all claimed already is dropped; one partly claimed is kept, and
   its claimed cells never reach it. Its call is still made at its whole rectangle, so it must resolve
   there: with `g(Num, Num)`, `g(Num, Txt | Nul)` and `g(Txt | Nul, Json)`, `g(a, b) over (Num, Num) |
   (*, Json)` is refused, since its `(Num, Json)` call reaches no `g`, though only `(Num, Txt)` and
   `(Num, Nul)` would reach it; write those parts out. An alternative that ends up claiming nothing is
   an error.
3. **Unclaimed cells** go to `else { … }`, a brace block as every `else` in the language. With
   unclaimed cells and no `else`, the call is an error naming up to five of them; an `else` with nothing
   left to cover is an error too. With every cell claimed and no `else`, nothing else can run, and the
   calls' results are the value.

With `a`, `b: Json | Str` and `Json` three arms `Num | Txt | Nul`, each position has four arms:

| written | what runs | calls |
|---|---|---|
| `f(a, b) over Json \| Str else { v }` | `(Json, Json)` once, `(Str, Str)`; the six cross cells go to `else` | 2 and the `else` |
| `f(a, b) over (Json, Json) \| (*, *)` | `(Json, Json)` once; of the 16 arm pairs, the 9 inside it are dropped and 7 kept | 8 |
| `f(a, b) over (Json, *) \| (*, Json) \| (Str, Str)` | `(Str, Str)` first; then `(Json, Num)`, `(Json, Txt)`, `(Json, Nul)`, `(Json, Str)`; then `(Str, Json)` | 6, none unclaimed |
| `f(a, b) over (*, *)` | the 16 arm pairs | 16 |
| `f(a, b) over Json \| *`, no `else` | `(Json, Json)`, then the diagonal `(Str, Str)`; the six cross cells unclaimed | error |
| `pad(u, 2) over Int \| Str` | one position: `Int`, `Str` | 2 |

An ordering across parts can be written either way: `part_cmp(a, b) over (Json, Json) | (Str, Str) |
(Json, Str) | (Str, Json)` makes four calls, and `part_cmp(a, b) over (*, *)` sixteen, each reaching
`part_cmp(Json, …)` for a `Json` arm. `else { 0 }` is allowed for a `cmp`-like function too: an ordering
that is wrong is yours to get right, as a hand-written `cmp` is.

### What an `over` call may be

- **A call.** The callee is a name (`f`), a name with its module (`f@module(u) over …`), an effect's
  member (`m@Effect(u) over …`; effect members are treated as functions), a function in a namespace
  (`Geo.area(s) over …`; the namespace is not an argument), or a dot call, with or without explicit
  type arguments. A call that is a message send is refused: no send goes through `over`. A value
  (`x over …`) is not a call, except as the function-value form at a call argument
  ([below](#passing-a-carved-function-f-over-p)), and neither is an operator expression: write
  `eq(a, b) over …`, not `a == b over …`. A call whose receiver is a `?.` link is refused.
- **Arguments.** No named, default or implicit argument is written at an `over` call; a parameter with a
  default may be left out. A variadic call takes only the unparenthesized form (`over Json | Str`).
- **Evaluation order.** The union arguments are read once, in written order. A local (or a field of
  one) is tested where it is; any other union argument is computed and bound before the test, and must
  then be the first argument. An argument before a union argument must be a variable, a field or a
  literal. The same variable at two positions (`f(u, u)`) is refused: bind a copy first. Each refusal
  names what to bind.
- **What each call reaches.** Each call is made with one arm (`Json.Num`, its tag and payload) and
  must reach a function for that arm, for a smaller set of the union's arms, or for the arm's
  payload. Where a function for the arm (`show(Number.Int)`) and one for its payload (`show(Int)`) both fit, the arm's
  is called. A function of another union that holds the payload is reached too (with `type V = Pt | Str` and `type W = Pt | Str |
  Bool`, `wide(v) over *` for `wide(w: W)` passes the arm as its payload and wraps it), but one that takes `V?` takes the whole of `V` and is refused.
  A call that would hand the arm back to a function taking the whole union (most often the
  function the `over` is in, which would never end) is refused: declare a function for the arm, or
  write the `when` out, which only warns about such a call. With several split arguments, one taken
  as a part is enough.
- **Result.** The type is the join of the calls' results and the `else` block's. After the `over`,
  narrowing is what an `if` would leave: `f(u) over Json else { return }` leaves `u` a `Json`. Inside
  the `else` block the arguments are not narrowed, since it covers whatever no call took.
- **Limits.** At most 63 calls (`(*, *)` over two unions of eight arms is 64 and is refused; fewer
  where calls run over a union's arms inside the arguments take some of the 63), at most 32 tested
  positions, at most 65536 combinations of arms, and nesting at most three levels deep, counting an
  enclosing call run over a union's arms, and an `f over P` as a level of its own.

### Writing it

`over` follows a call on the same line, and ends a whole expression: a statement, an initializer, a
`return` value, a call argument, a branch body or a lambda body. It is never an operand of an operator
or the receiver of a dot, so `a + f(x) over A | B` and `f(x) over A | B.g()` are errors that say to
parenthesize: `(f(x) over A | B).g()`. In an argument list the clause ends at `,` or `)` (and at a
key's `:` in a call of `key: value` pairs), so `g(f(u) over A | B, x)` has `x` as the next argument. `over` is not a keyword: a field named `over` is fine.

Across lines, as for `is A | B`, a line may not start with `|`, `over` or `else` outside brackets.
Parenthesize the whole expression, and inside it break anywhere:

```salvo no-check
return (part_cmp(a, b)
    over (Json, Json)
       | (Str, Str)
       | (Json, Str)
       | (Str, Json)
    else { 0 })
```

### Named part lists

A part list can be given a name, so that functions which must agree on the parts (a `hash` and an `eq`
for one key type) cannot drift apart:

```salvo no-check
over Key = Json | *

fn key_hash(k: Json | Str) -> Long { return hash(k) over Key }
fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false } }
```

`over Key = …` is a declaration at top level, as `effects IO = [...]` is, and its alternatives are
written as a clause's. Written in a clause, the name is replaced by the list's alternatives, in place
and in written order, so they take part in the claims exactly as if written there: `over Key | (Str,
Json)` is `over Json | * | (Str, Json)`. A list may name other lists, which expand in turn:

```salvo no-check
over Cross = (Json, Str) | (Str, Json)
over All = Key | Cross

fn same(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over All }
```

A list stands for alternatives, so it is written as an alternative of its own, never inside a part:
`over (Key, Str)` is an error. A list of bare types fits any number of positions; a list of tuples fixes
the number, and a call with another number is an error naming the list. A list that names itself,
directly or through others, is an error.

- **Names.** The name is capitalized and shares the names of types and effects: a list and a type, or
  a list and an effect, of one name in a module, or one beside a standard-library type such as `Int`, or
  two that meet through imports, are an error. `export over` exports a list, and it is imported as any
  declaration is (`import keys/Key`). A list cannot be declared inside a `namespace`.
- **Its types are its own.** They are resolved where the list is declared, so a module using an imported
  list does not need to import the types it names. They are concrete types: a list has no type variables
  (`over K = T | Str` is an error), so carve a generic position at the call.
- **No `else`.** `else` is never part of a list: it is written at each call, where the result is known.
- An unused list is no error, and an error in a list is reported once, at the list, not at each call
  that names it.

### Passing a carved function: `f over P`

As a call argument, a function name followed by an `over` clause stands for a lambda that calls it:

```salvo no-check
same(t1, t2, eq = eq over Json | Str else { false })
// is
same(t1, t2, eq = (x, y) -> eq(x, y) over Json | Str else { false })

apply(u, show over Json | Str)                 // apply<T, R>(x: T, g: (v: T) -> R)
group(xs, eq = eq over Key else { false })     // an implicit, and a named part list
```

It is how a carved function reaches an implicit parameter, or any parameter of a function type, without
writing the lambda.

- **It is typed as the lambda it stands for.** Its number of parameters and their types come from the
  parameter it is passed to, exactly as an untyped lambda's do, and its positions are those parameters
  of a union type: `pad over Int | Str` passed where `(x: Int | Str, n: Int) -> Str` is wanted has one
  position. The clause is the call form's in everything else: alternatives, `*`, `else`, named lists,
  limits.
- **The parameter's function type must be known when the argument is checked.** Where it is not (no
  candidate gives one, a type variable of the callee is not bound yet, or the parameter is a bare `T` or
  `Any`), the form is refused, with the remedy to write the lambda: `apply2(show over A | B, u)` with
  `apply2<T, R>(g: (v: T) -> R, x: T)` is refused, since `T` is bound only by the later `u`, and with
  the parameters the other way round it is accepted. Inside a generic function, its own `T` is known: it
  is an opaque position, where `show over *` works.
- **Its `else` is the lambda's.** `return` in `f over P else { return … }` leaves the lambda, as it
  would in the lambda written by hand, not the function the argument is written in.
- **Only at a call argument**, positional or named, implicit or not. Elsewhere (`let h = f over Json |
  Str`, a default value) it is an error: write the lambda.
- **`f` is a function name**: a name, `f@module`, an effect's `m@Effect`, or a namespaced `Geo.area`,
  standing for whatever the call `f(…)` written at that point would reach, implicit parameters, effect
  members and function-typed locals included. A local of a function type hides every function of its
  name, as at a call; an implicit parameter is used where the arguments fit it, so different calls may
  reach the implicit and other functions. A send is refused, as in the call form. Any other expression
  before `over` that is not a call (a field of a value, `b.f`, a lambda, a parenthesized expression) is
  an error, since a lambda can write `over` itself; so are explicit type arguments (`f<Int> over …`):
  write the lambda.
- **What the parameter keeps, the calls keep.** Its parameters are the lambda's, so a call that
  consumes one is refused where the parameter's function type keeps its arguments (a `(v: T) -> R`
  rather than a `(v: T) => !v -> R`): write the lambda and pass a `copy(…)`.
- **Where candidates disagree on the parameter's type**, the form is refused as an untyped lambda is,
  with a message that says to write the lambda with typed parameters.
- **At an identity slot**, a `Set`'s or `Map`'s `hash` and `eq` or a sorted structure's `cmp`, it is
  refused as a lambda is, since a lambda has no identity: declare a function whose body is the `over`
  call (`fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false } }`)
  and pass it by name.

**It is not passing `f` by name.** By name, one function is chosen for the parameter's whole type.
With `over`, each call chooses `f` again at its narrowed types. With only `eq(a: Json, b: Json)` and
`eq(a: Str, b: Str)` in scope, at a parameter `(x: Json | Str, y: Json | Str) -> Bool`:

```salvo no-check
same(t1, t2, eq = eq)                                  // error: no one `eq` takes `Json | Str`
same(t1, t2, eq = eq over Json | Str else { false })   // Json's `eq` for two Jsons, Str's for two strings
```

And with a function that takes the whole union in scope as well, passing it by name chooses that one
for every pair, while the `over` form still calls the ones on each part, which are the more specific
there. `eq` itself cannot take `Json | Str` outside the standard library (its arm `Str` is not your
file's, [below](#writing-an-operator-for-a-union)), so take another name, `alike`:

```salvo no-check
fn alike(a: Json, b: Json) -> Bool { return true }
fn alike(a: Str, b: Str) -> Bool { return a == b }
fn alike(a: Json | Str, b: Json | Str) -> Bool { return false }

same(t1, t2, eq = alike)                                  // the whole-union `alike`, for every pair
same(t1, t2, eq = alike over Json | Str else { false })   // `alike(Json, Json)`, `alike(Str, Str)`
```

## Comparing unions

`==` is the call `eq(a, b)` ([Comparison and hashing](Comparison-and-Hashing.md)), so comparing unions
is a matter of which `eq` a comparison reaches. **Equality on a union is opt-in**, as on a struct: the
standard library compares and hashes optionals (`eq<T>(a: T?, b: T?)`, `hash<T>(value: T?)`: two `None`s
are equal, a `None` equals nothing else, and two values compare with `T`'s own) and compares a `Result<T, E>` by its
arms' own `eq`, and nothing else; an instance that holds a free union has no `eq` ([Rows and free unions](#rows-and-free-unions)).
Two values of `Json | Str` have no `==` until you give them one, and neither does a `Set<Json | Str>`.

An optional union compares through the optional's functions as soon as the union has its own: with
`eq(a: Json, b: Json)` declared, `j1 == j2` over two `Json?` binds `eq<T>(a: T?, b: T?)`'s `T` to `Json` and calls `Json`'s `eq` when both are present, and a
`Set<Json?>` hashes with `hash<T>(value: T?)` and `Json`'s `hash`. A generic `same<T>(a: T, b: T, ?eq:
(T, T) -> Bool)` over two `Json?` is filled the same way.

There are three ways to give one:

- **An operator over the union**, declared in the file that declares every arm: `json.sv`
  may declare `eq(a: Json, b: Json)` over its three structs, or `eq(a: Json?, b: Json?)`, but not an `eq` over
  `Json | Str` written out, since it does not declare `Str` ([Writing an operator for a union](#writing-an-operator-for-a-union)).
- **A function of your own, by hand, with `over`**: it says which parts compare and with whose
  `eq`, and is passed where it is wanted.
- **A function of your own, stamped** with `by auto/eq` and `by auto/hash`: each arm compares with that
  arm's own `eq` ([Stamping at a union](#stamping-at-a-union)).

A keyed collection over a union with the second way, `Json`'s `eq` deciding for the `Json` arms and
every other arm as it is:

```salvo no-check
over Key = Json | *

fn key_hash(k: Json | Str) -> Long { return hash(k) over Key }
fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key else { false } }

let seen: Mut Set<Json | Str>(key_hash, key_eq) = Mut Set(hash = key_hash, eq = key_eq)
```

Equal values must hash alike, so `key_hash` uses the same parts as `key_eq` and the same functions in
each: the named list is what keeps them together. Without `over`, the same functions are two nested
`when`s.

### Stamping at a union

`by auto` and `by auto/eq` stamp a union's `eq`, `hash`, `cmp` and `to_str` from `std.core.auto`'s
templates, which take a value apart arm by arm and call each arm's own function. A named union stamps
through its clause (`type Source = Manual | Imported : Ordered<self> by auto`), or through one function
declared under a name of your own:

```salvo
type Key = Json | Str
fn key_eq(a: Key, b: Key) -> Bool by auto/eq
fn key_hash(value: Key) -> Long by auto/hash
```

The parameters keep the template's names (`a` and `b`, `value`). What a stamp sees:

- **A union written out can be stamped at**, with no alias: `fn key_eq(a: Json | Str, b: Json | Str) ->
  Bool by auto/eq`. In the template, the [`Union`](../../lib/std/core/comptime.sv#struct-union) kind's
  `name` is a `Str?`, `None` for a union written out, and `T is Union` matches both. A union written
  out over the declaration's own type parameters is not stamped.
- **A stamp sees the union in the order it is spelled where it is stamped**, for a named union and a
  union written out alike. So `cmp`, which orders values of different arms by their position, orders
  `Manual | Imported` with `Manual` first. A stamped declaration that spells one union twice (`a`, `b`,
  a return type) must spell it the same way, arms in the same order, or the error names both spellings.
- **A named union inside the one stamped at is one arm**: `Json | Str` stamps as `Json | Str`, so the
  `Json` arm compares with `Json`'s own `eq` (which `Json` must have). An optional, `Json?`, is spelled
  out: `Num | Txt | Nul | None`. In the template, `arm.tag` is the arm's tag, the name of its type
  where none is written.
- **`eq` and `hash` identify an arm by its type, not its position**, so `Str | Int` and `Int | Str`
  compare and hash alike (hash values are unspecified, so this changes nothing a program may rely on).
  Where arms overlap (`"a" | Str`), a value is taken by the first arm spelled that holds it, so there
  the order still decides which arm, and which hash, a value gets.
- **Tags tell arms apart**: in `type Shape = Circle Int | Square Int | Gone : Eq<self> by auto`, `Circle 1`
  and `Square 1` are not equal, `Circle 1` and `Circle 1` are, by `Int`'s `eq`. In the template, a tagged arm's
  `arm.type` is its payload's type (`Int`), and a tag with no payload (`Gone`) has the type `None`, so `to_str`
  writes its name. `cmp` orders by the arm's position, then by the payload.
- **A union with a row is stamped at an instance**, since its row arm holds members only the instance knows: a
  clause on `type Outcome<T, ...E> = Done T ?| Fail ...E` is an error (`union-derive:row-clause`), and you write
  the function at the instance, `fn eq(a: Outcome<Int, A | B>, b: Outcome<Int, A | B>) -> Bool by auto/eq`.
  There the row arm is one arm per member (`Fail A`, `Fail B`, in the order of the members' names), so two
  different members are unequal and each member compares with its own `eq`. A generic union is read at the
  arguments the instance gives it.
- **The arms must be yours**: `by auto` on a union with an arm declared elsewhere (`type Key = Json |
  Str : Hashed<self> by auto`) is refused, as an operator over it would be. Stamp under a name of your
  own and pass it, as above.

### When a stamp reaches itself

A stamped union function calls each arm's own function with `eq@[site](a, b)`, and a `@[site]` call
never resolves to the function being stamped. So an arm with no function of its own takes the next
function that fits it, or none, which is an error where the function is stamped, naming the arm:

```text
error: in `eq` from `auto` for …: no matching overload for `eq(U.A, U.A)`: `eq@[site]` never calls
       the function being stamped, and no other `eq` takes these arguments; …
```

Give the arm its function, or stamp it too. An arm whose only other function is an optional's takes
that one: in `type Pair = Json | Str` stamped `fn eq(a: Pair, b: Pair) -> Bool by auto/eq`, beside
`fn eq(a: Json?, b: Json?) -> Bool`, the arm `Json` is compared by `Json?`'s `eq`.

The exclusion is the call's own: what the function it picks fills its implicits with is found as
usual. So a recursive type still compares through its containers. In

```salvo
struct Leaf : Eq<self> by auto { value: Int }
struct Branch : Eq<self> by auto { kids: List<Tree> }
type Tree = Leaf | Branch : Eq<self> by auto
```

`Branch`'s `eq@[site](a.kids, b.kids)` picks `List`'s `eq`, whose `eq` for the elements is `Tree`'s,
which calls `Branch`'s again on the children. A template of your own that means to call the stamp
writes `name@[site canbe self](…)` ([Compile-time
functions](Compile-Time-Functions.md#by-stamping)).

The compiler looks for possible infinite recursion in any function, stamped or written (see
[Functions](Functions.md#calls-that-never-end)), and warns about three things: a call to the function itself with its own parameters, each passed back in its own
position (`f(x)` inside `f(x: Int)`, but not `gcd(b, a)`), with no argument of a `Mut` or function
type and no effects, since any of those may change between the calls; a cycle of such calls between
functions; and a function every path of which calls itself before it can return. A call the compiler
already knows cannot run is not counted, and neither is an `iter fn` calling itself, which only builds
an iterator. A recursive struct stamped `by auto` (`struct Tree : Eq<self> by auto { kids:
List<Tree> }`) is not warned about: it calls itself on the elements of a field, not with its own values.

### Ordering

Ordering a union is up to its declaration: `cmp` `by auto` orders values of different arms by the
position of their arms, as spelled where it is stamped, and two values of one arm by that arm's own
`cmp`. A union with no `cmp` declared for it has none: compare its values after narrowing, or write a
function with `over` (the `part_cmp` example [above](#carving-a-union-over)).

## Writing an operator for a union

An operator is declared once per shape ([Comparison and
hashing](Comparison-and-Hashing.md#one-per-type-where-an-operator-is-declared)), in the file that
declares the type. **A named union is declared in its file**, so its operators belong there, whatever
its arms are: `type StrOrInt = Str | Int : Eq<self> by auto` gives `StrOrInt` an `eq` of its own, and
no other union of `Str` and `Int`. An instance of a generic union is the union's too: `eq` over `Result<Int, Str>` can
be declared only where `Result` is, in std. A union written out, and the optional of a union (`Key?`), is declared nowhere
as a whole, so the rule there is per arm: **an operator (`eq`, `cmp`, `plus`, `minus`, `times`, `divide`, `rem`, `pow`,
`neg`, `to_str`, `iter`, `next`) may be declared on such a union in a file only if every arm is defined in that file**;
writing the set through a named union (`StrOrInt.(Str | Int)`) makes the set that union's. An arm is defined in a file when its
base type is declared there. One arm of a named union written as a type, by its tag (`Object Map<Str, Json>`) or through
its union (`Json.Object`), is defined where the union is, so `to_str(json: Json.Object)` belongs in `json.sv` however it
is spelled.

**`None` is neutral**: it neither makes nor breaks a home, so `eq(a: Json?, b: Json?)` belongs in
`json.sv`. The one operator it rules out is one taking nothing but `None`. `std.core.union` is the one
module the rule does not apply to; it holds the optional's `eq<T>(a: T?, b: T?)` and `hash<T>(value:
T?)`. Tuples' and function types' operators stay in `std.core.basic`, arrays' in `std.core.array`.

| declaration | where | allowed |
|---|---|---|
| `to_str(j: Json)`, `Json = Num \| Txt \| Nul` | `json.sv`, which declares the three structs | yes |
| `eq<T, E>` over `Result<T, E>` | `std.core.result`, which declares `Result` | yes |
| `eq(a: Json?, b: Json?)` | `json.sv`: `None` is neutral | yes |
| `eq` on `type StrOrInt = Str \| Int` | the file declaring `StrOrInt` | yes: the union is its own |
| `eq` over `Str \| Int` written out | a file of yours: `Str` and `Int` are std's | no |
| `eq(a: None, b: None)` | a file of yours | no |
| `eq` over `Result<Int, Str>` | a file of yours: `Result` is std's | no |
| `type Key = Json \| Str : Hashed<self> by auto` | `json.sv` | yes: `Key` is declared there |

**Why a name is enough.** A named union is a type of its own, not another spelling of its arms, so an
`eq` declared on `StrOrInt` is `StrOrInt`'s alone: a second union of the same arms, or the arms
themselves, are untouched by it.

**A union's functions travel with it, an operator does not travel with its arms.** An operator on a union is declared
where its arms are, so no import changes what an operator means on a union whose arms the importing file does not
declare. A named union's own functions come with it by import, so in a file that uses a `Json` value without importing
`Json`, `"${j}"` does not reach `Json`'s own `to_str`.

**A named union declares its operators, and a free union has none.** Nothing is derived for a named union: its
`to_str`, `eq` and the rest are declared in its body, or at the top level of its module, or with `by auto` (which
counts as declaring them). A free union has no interpolation and no operator. An interpolated union is the call `to_str(u)`, never split arm by
arm; write `"${to_str(u) over *}"` where that is meant.

## Unions of literals

A literal is a type too: the type whose one value is that literal. A union of them names a set of
values, like a TypeScript string-literal union or an enum without the ceremony:

```salvo
type Direction = "north" | "south" | "east" | "west"
type Retries = 0 | 1 | 3
```

Strings, integers (negative ones too), `Long`s (`3L`) and `Bool`s can be literal types. A float cannot:
equality on floats does not name a value.

A literal takes its literal type from where it is used and nowhere else. `let d: Direction = "north"`
is a `Direction`, a `"north"` passed to a `Direction` parameter is one, and `let s = "north"` is a plain
`Str`. A literal the union does not list is an error that names the listed values, so a typo is caught
where it is written. A plain `Str` is not a `Direction` either, since it could hold anything: narrow it
first. `is` with several literals does that in one test, comparing the value:

```salvo
type Direction = "north" | "south" | "east" | "west"

fn direction(s: Str) [] -> Direction? => !s {
    if s is "north" | "south" | "east" | "west" {
        return s                         // a `Direction` here
    }
    return None
}
```

`is` tests a literal, and `when` over a union of literals is exhaustive, as over any union:

```salvo
type Direction = "north" | "south" | "east" | "west"

fn arrow(d: Direction) [] -> Str => d {
    when d {
        is "north" { return "↑" }
        is "south" { return "↓" }
        is "east" { return "→" }
        is "west" { return "←" }
    }
}
```

A union of literals widens to their base type wherever the base is expected: a `Direction` passes
where a `Str` is wanted, interpolates, and compares with `==` against a literal. Unions compose, so a
named sub-union is a group you can test in one go:

```salvo
type Kms = "KmsDisabled" | "KmsThrottled"
type Code = Kms | "QueueDoesNotExist" | Other Str

fn from_kms(code: Code) -> Bool {
    return code is Kms
}
```

### A literal union is a subset of its base

A union of literals is a subset of its base type: `Direction` is a `Str` that is known to be one of four
values, and each literal is its own one-value subset. A bare literal therefore fits every union that
lists it, with no `::`, including a union that mixes literals with other arms (`type Mixed = "x" | "y"
| Fst Int`: `name("y")` is fine). A part of such a union that holds only literals fits where
its literals do (`"x" | "y"`, `Str`), whatever its size: `Mixed.("x" | "y")`, and the one-literal `Mixed."x"` that
`m` is after `if m is "x"`. Nothing is wrapped: unlike `"y"` passed to an `Int | Str`, where the `Str` enters an
arm, a literal is its base at run time.

A test of a literal takes a binder like a test of any arm. The binder is the payload of the run-time arm the
literals are, the base type (`Str` for the literals of a string), and one binder follows several literals:

```salvo
type Speed = "fast" | "slow" | Num Int

fn describe(m: Speed) -> Str {
    if m is "fast" | "slow" s {
        return "a speed: ${s}"      // s: Str
    }
    return "a number"
}
```

A name narrowed to a single literal of a union that holds other arms (`Speed."fast"`) is that arm, not its payload:
`let s: Str = m` after `m is "fast"` is `union-arm-reading:payload-read`, and `if m is "fast" s` is how its `Str` is
reached.

When two unions list the same literal, a bare `"GET"` fits both and an overload on each is ambiguous.
Write the literal through the union that names it, `Method."GET"`, to pick one: the expression is a
`Method`, and it is a plain `"GET"` at run time.

```salvo
type Method = "GET" | "POST"
type Verb = "GET" | "PUT"

fn describe(m: Method) -> Str { return "method ${m}" }
fn describe(v: Verb) -> Str { return "verb ${v}" }

fn demo() -> Str {
    let a = describe(Method."GET")     // method GET
    let b = describe("POST")           // method POST
    return "${a}, ${b}"
}
```

`Method."GET"` is also a type, the one-literal subset. The qualifier has to be a type that lists the
literal. A body on a literal union may declare functions but not `eq`, `hash` or `cmp`: a `Direction`
compares and hashes as the `Str` it is.

### Open sets: `Other`

Many sets of values are open: a service may add a code this program has never heard of, or a cloud a
region. The tag `Other` names the open arm: `type Region = "us-east-1" | "eu-west-1" | Other Str` is
`Str` divided into the listed values and the rest.

```salvo
type Region = "us-east-1" | "eu-west-1" | Other Str

fn region(s: Str) [] -> Region => !s {
    return s                             // any string: classified by its value
}

fn city(r: Region) [] -> Str => r {
    when r {
        is "us-east-1" { return "Virginia" }
        is "eu-west-1" { return "Dublin" }
        is Other { return "somewhere else (${r})" }
    }
}
```

A written literal still has to be listed, so a typo such as `"us-esat-1"` is caught where it is
written; `Other "mars-1"` says that an unlisted value is deliberate. A value that is not a literal, a
`Str` read from a file or a response, enters the union as it is, with no `::`: it is the `"us-east-1"`
arm when it is that string and the `Other` arm otherwise, and `is Other` is decided by the value (one
comparison per listed literal). For the same reason `Other "us-east-1"` is an error: the value would be
the listed arm, never `Other`.

The open arm of a union of literals is the same in every union that has it over one base, so `Other x`
needs no union named where several are in scope, and a value of one such union enters another,
classified there. A tag is declared by a union, so a set written in place (`"a" | Other Str`) needs a
declared union with `Other` in scope. Beside no literals of its base (`Held Int | Other Int`), `Other`
is an ordinary tag.

### Literals at run time

**At run time a literal is its base.** A union of one base type's literals is that base type on both
backends (`Direction` is a `String`), and the `Other` arm, whose tag is static, collapses with them. In a
union that mixes bases, each base's literals share one arm: `"name" | 3 | "other" | Person` is a `Str |
Int | Person` at run time, its arms in the order they first appear.

Two consequences follow. Since two literals of one base are the same host type, two overloads that
differ only in literal types (`fn pick(x: "A")` and `fn pick(x: "B")`) are refused; take the union in
one function and `when` over it. And `"a" | Str` is a warning, since every `Str` is already an arm; the
warning points at `Other Str`.

### Claims on a union and on its arms

**`Mut` never applies to a union.** A named union is a type of its own and a fixed one, so `Mut Shape` and
`Mut (Shape.Circle | Square)` are errors (`union-claim:mut-on-union`). A union whose payloads are written
through says so in its declaration, on the arms: `type Shapes = Mut Circle | Mut Square`. A write through an arm,
bound by `is` or `when`, then lands in the caller's value, and a subset of it passed where the whole union is
wanted is re-lent with `::`:

```salvo
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
struct Tri canbe Mut { base: Int }
type Shapes = Mut Circle | Mut Square | Mut Tri

fn grow(s: Shapes) -> None {
    when s {
        is Circle c { c.r = c.r + 1 }
        is Square q { q.side = q.side + 1 }
        is Tri t { t.base = t.base + 1 }
    }
}

fn round(s: Shapes.(Circle | Square)) -> None {
    grow(s ::)              // lent again into the whole union
    if s is Circle c {
        c.r = 0
    }
}
```

**A subset's arms are the declared arms, claims included.** A written set cannot add or drop a claim on an arm:
with `type MAB = Mut A | Mut B`, a written `Mut A | Mut B` is `MAB`, and `A | B` is the union declaring `A | B`
(an error if only `MAB` exists). Other claims and qualifiers on a union, and a borrow or projection of a whole union
(`(A | B) in c`), are unchanged. `Mut` on one arm of a declaration is written on the arm (`Mut Circle | Mut Square`); `Circle canbe Mut` is not a spelling.

A claim written inside an arm stays in that arm's payload: `type Slot = Got Mut Entry | Busy` holds an
`Entry` that may be written through the `Got` arm, and `type Text = Full NonEmpty Str | Plain Str` gives
the `Full` arm a non-empty string. An arm whose payload is `Mut` is written through as the payload is,
even where the union value is read-only (as a `Mut` field is inside a read-only struct):

```salvo
struct Entry canbe Mut { lines: Mut List<Str> }
struct Busy {}
type Slot = Got Mut Entry | Wait Busy

fn note(s: Slot) -> None {
    if s is Got e {
        add(e.lines, "seen")    // lands in the entry the caller's `Slot` holds
    }
}
```

An arm named through its union, `U.Tag`, is the arm as `U` declares it, its payload and claims included. A tag
named through its union alone is that arm as a type: with `type Text = Full NonEmpty Str | Plain Str`, `fn f(t:
Text.Full)` takes a `Full NonEmpty Str`. A payload written after it must be the declared one (`Text.Full NonEmpty
Str`; `Text.Full Str` is `union-set:arm-claims`), or a strict part of it when the declared payload is itself a named
union (below), and for a generic union the payload fixes the type arguments
(`Result.Ok Int`) while a bare `Result.Ok` leaves them open as a partial set does. In a set named through its
union, an arm written by its type alone takes the declared claims. With `type AB = A | B` and `type MAB = Mut A |
Mut B` both in scope:

- `MAB.(A | B)` is `MAB`'s arms, `Mut A` and `Mut B`;
- `AB.(A | Mut B)` puts a claim on `B` that `AB` does not declare: `union-set:arm-claims`;
- `Mut A | Mut B` is `MAB`, and `A | B` is `AB`: neither stands for the other;
- `MAB.Mut A` is not a spelling: the qualifier names a tag, and `Mut` is none.

**A payload may be written narrower than declared.** Where an arm's payload is a named union, the payload written
after the tag may be one of its arms or a subset of them, and the arm reads that narrower payload:

```salvo
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn whole(j: Json) -> Int { return 1 }
fn integral(n: Json.Number Int) -> Int { return whole(n) }   // a `Json.Number Int` is a `Json`

fn main() -> None {
    let n: Json.Number Int = Number 21   // `Json.Number Number.Int`: the payload is `Number`'s `Int` arm
    let _ = integral(n)
}
```

A bare type stands for the payload union's arm (`Json.Number Int` is `Json.Number Number.Int`). A value of one
arm held in a container passes the same way: the elements of a `List<Json.Number>` pass to a `Json` parameter or a
`Json.Number` one as the values they borrow. The narrowed arm
passes where the arm as declared or the whole union is wanted, never the other way round, and a value of it is
the declared arm at run time. A payload written after a `Mut` must be the declared one: a writable payload cannot
be narrowed.

**A union variable may drop the claims on its arms' payloads.** An assignment to a variable of a union type is accepted
when the value is a valid value of the declared union once the claims on its arms' payloads are dropped, whichever arm
the value is in, as an assignment drops the claims of a plain variable ([Control flow](Control-Flow.md#dropping-a-qualifier-x---q-and-x---q)).
The value may not stop being a value of the union: an untagged arm is told apart by its claim, so a plain `Str` enters no
arm of `type Text = NonEmpty Str | Int`, and a variable declared as some of a union's arms (`let x: Json.(Str | Number)`)
takes only values of those arms. A tagged arm's claim drops:

```salvo
type Verdict = Good NonEmpty Str | Bad Int

fn demo(v: Verdict, s: Str) -> Int => v, !s {
    let w = copy(v)
    w = Good s                  // `w` reads as a `Good Str` from here on
    if w is Good g { return size(g) }
    return 0
}
```

**No owned value is passed twice to one call.** The parameters of a call are independent of each other, so a value
holding a `Mut` (a union with a `Mut` arm, a struct with a `Mut` field) given to two parameters that may write it is
an error (`proj-independent:shared`). Pass a `copy(...)` of one, or anchor the parameters in a third (see
[Projections](Projections.md)) when the callee means to share it.

### Unions over a root

An arm that is a projection, a view into a value the function does not own, needs a tag, and a union
that has one is **generic over the root** it views, as a struct with a projection field is. It is
declared with its roots in parentheses and named with the places it views:

```salvo
type Text(l) = View (Str in l) | Owned Str

fn label(xs: List<Str>, i: Int) -> Text(xs) {
    let v = get(xs, i) ?: return Owned "#${i}"
    return View v
}

fn show(t: Text(?l)) -> Str {      // a slot: any root
    return when t {
        is View v { "view ${v}" }
        is Owned o { copy(o) }
    }
}
```

A value of `Text(xs)` is tied to `xs` as a projection is: a change to `xs` poisons its `View` arm (a
value a test shows to hold its `Owned` arm stays readable), it cannot leave the call that owns `xs`, and
a `View` of another root does not fit. A union may view several roots,
`type Two(a, b) = A (Str in a) | B (Str in b) | Neither Int`, and take type parameters as well,
`type Either<T>(l) = In (T in l) | Out T`. In Rust terms `Text(xs)` is a `Cow<'xs, str>`.

Arms told apart by what a claim is about need tags in the same way: with `type Which = ByA Int | ByB Int`,
`ByA Idx(a) Int | ByB Idx(b) Int` is a subset of `Which` whose arms say which list each index is in range
for, and the claims drop when their list changes, as they do untagged.

A tag over a borrow, a linear value, a `once` function or an effect is read as the payload would be: a
`Good h` of a linear `h` is owed, and a `once` payload is spent by a call. A tag over a payload with `Mut` below its
top (`Good List<Mut P>`, `Good (Int, Mut List<Int>)`) is the plain payload's, and the `Mut` makes the type invariant as
it does untagged.

### Qualifiers on literals

A literal can carry a qualifier like any other type: `Short "port" | Short "verbose" | "host"`. The
qualifier erases, so at run time this is still one `Str`, and `is Short` is the test "the value is
`"port"` or `"verbose"`". Because the value alone decides, a union may not list one literal twice under
different qualifiers (`Short "port" | "port"`); that is an error naming both arms.
