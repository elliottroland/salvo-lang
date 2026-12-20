# Qualifiers

## Overview

A **qualifier** is a claim about a value, written as part of its type.
`NonEmpty List<Int>` is a list the compiler knows has at least one element;
`Positive Int` is an `Int` known to be greater than zero; `Mut Person` is a
`Person` you are allowed to change. The value underneath is the same list,
`Int` or `Person`. The qualifier only records something more that is known
about it, and that extra knowledge decides which functions you may call.

```salvo
qualifier Positive for Int {
    fn qualifies(n: Int) -> Bool {
        return n > 0
    }
}

// Only accepts numbers already known to be positive.
fn reciprocal(n: Positive Int) -> Double {
    return 1.0 / to_double(n)
}

fn show(n: Int) [Console] -> None {
    if n is Positive {
        println("${reciprocal(n)}")    // `n` is a `Positive Int` here
    } else {
        println("no reciprocal for ${n}")
    }
}
```

A qualifier has no behaviour of its own. What it means is entirely defined
by the functions that ask for it, the tests and functions that grant it, and
the operations that take it away. In the example, `qualifies` is the test,
`reciprocal` is a function that asks for the claim, and `n is Positive` grants
it inside the `if`.

If you know other languages, these comparisons help:

* **TypeScript narrowing.** `if (typeof x === "string")` gives `x` a narrower
  type inside the branch. Salvo's `is` does the same for unions, and also for
  claims you declare yourself: `n is Positive` narrows `n` from `Int` to
  `Positive Int`.
* **Rust newtypes.** In Rust you might write `struct NonEmptyVec<T>(Vec<T>)`
  so the type system remembers a check. A qualifier records the same fact
  without a wrapper: a `NonEmpty List<T>` *is* a `List<T>`, every list
  function still works on it, and the claim is erased from the generated
  code.
* **Refinement types.** A qualifier is a named, lightweight refinement: a
  predicate attached to a type, proved once and then carried along.

Claims arrive in two ways. A **predicate** qualifier like `Positive` has a
test, so any value can be checked with `is`. A **constructive** qualifier has
no test, and values only gain it from functions declared to produce it. Claims
also leave: a function that changes a value's contents can make a claim about
those contents false, so the compiler forgets it (see
[Deductions and ownership](Deductions-and-Ownership.md)).

The rest of this page covers declaring qualifiers and overloading on them;
`Mut`, the built-in qualifier for mutable values; the two ways a claim is
established; how qualifiers sit inside unions and tuples; the difference
between claims about a value's contents and claims about its origin; and
refinements, which let a qualifier say what other people's functions do to
its claim. Claims about a value's relation to *another* value, such as "this
index is valid for that list", have their own page,
[Dependent qualifiers](Dependent-Qualifiers.md).

## Declaring a qualifier

A qualifier is declared for the type it applies to:

```salvo
qualifier Surname for Person
```

`Surname` is the name of the qualifier, and `Person` is the type it applies
to. A `Surname Person` then behaves, for overloading, like a type of its own,
so you can write a more specific version of a function for values that carry
the claim:

```salvo
// Does not know there's a surname, so it has to check the optional field.
fn full_name(person: Person) -> Str => person {
    if person.surname is Str s {
        return "${person.name} ${s}"
    }
    // Returns are explicit, unlike in Rust.
    return person.name
}

// Elsewhere we define that `Surname Person` means that the surname is
// present, so this version can use it directly.
fn full_name(person: Surname Person) -> Str => person {
    return "${person.name} ${person.surname ?: unreachable!()}"
}
```

The `=> person` after each signature is a *deduction clause*, which says the
function keeps its argument rather than consuming it; it is explained in
[Deductions and ownership](Deductions-and-Ownership.md). A call with a
`Surname Person` picks the second overload, and a call with a plain `Person`
the first ([Functions](Functions.md) describes how overloads are ranked).

Several qualifiers can apply to one value at the same time, in any order.
Qualifiers compose freely: there is no compatibility clause to declare.

```salvo
// Old and Surname both apply, with nothing extra to declare.
let p: Old Surname Person | None = check_old_surname(person)
```

The same qualifier cannot be applied twice to one type: `Old Old Person` is
an error. Nested qualifiers *are* possible, as a qualifier on a parenthesized
union group (see [Qualifiers in unions and tuples](#qualifiers-in-unions-and-tuples)).

Whether a value can genuinely carry two particular claims at once is not
stated by any pairwise relation. It is implicit in which functions mint each
qualifier and in each qualifier's own `qualifies` test.

A qualifier is its declaration, not its name, as a type is. Two modules may
each declare a `Pos`, and they are two different claims: a value that one
module's `Pos` was proved of is no proof of the other's, though both are
written `Pos`, and each `is Pos` test runs its own module's `qualifies`. In
the same way, a program that declares its own `NonEmpty` over `List` has a
claim of its own beside std's: std's functions establish std's `NonEmpty`,
and a function asking for the program's is not satisfied by them.

The word `with` appears elsewhere in Salvo, where it cannot be confused with
a qualifier: after a `use` or `spawn`, `with` names the dependency instances
to supply (see
[Effects and handlers](Effects-and-Handlers.md#inheriting-the-scope-and-overriding-it-with-with)).
Declaring that a type *may carry* a qualifier is `canbe`, described next.

## Auto-qualifiers and `Mut`

Some qualifiers are built into the language rather than declared. These
**auto-qualifiers** are opted into where a type is declared, with `canbe`:
`canbe Q` reads as "values of this type may be `Q`". The declaration opts in,
and individual values gain the qualifier where the language says so. The
auto-qualifier you will use most is `Mut`, which introduces a mutable version
of the type. (A type *parameter* can opt in to linear values the same way,
`T canbe linear`; see [Linear types](Linear-Types.md).)

Values are immutable by default. A `Mut` struct value is one whose fields can
be assigned:

```salvo
struct Person canbe Mut {
    name: Str,
    surname: Str? = None,
    age: Int
}

// By default, the struct is immutable
let person = Person {name: "Roland", age: 36}
person.name = "Someone else" // Compile-time error

// The `Mut` qualifier shows up in the type annotation when building the struct
let mutable_person = Mut Person {...person}
mutable_person.name = "Someone else" // No problem
```

This is close to Kotlin's `List` and `MutableList`, or Rust's `let` and
`let mut`, except that the permission travels with the value's type: a
function parameter typed `Mut Person` may change the caller's person, and one
typed `Person` may not. Passing a `Mut Person` where a `Person` is expected is
always allowed, since forgetting a permission is safe.

`Mut` is a general language feature, not something a library defines. It
composes with every other qualifier, and the backends give it meaning
(mutable fields in Kotlin, `mut` bindings and `&mut` references in Rust).
Besides structs, other type declarations opt into it with the same
`canbe Mut` syntax; the standard library's list and string types are
declared as:

```salvo
intrinsic type List<T> canbe Mut
intrinsic type Str canbe Mut
```

Applying `Mut` to a type whose declaration does not say `canbe Mut` is a
compile-time error. How a backend maps a `Mut` type is described in
[Backends](Backends.md).

### Fields that follow the struct's `Mut`

A field holding something that can itself be `Mut`, such as a list, can
follow the struct's own `Mut` by writing `canbe Mut` on its type. The field is
then `Mut` exactly when the struct value is:

```salvo
struct Inventory canbe Mut {
    owner: Str,
    items: List<Str> canbe Mut
}

let shop = Mut Inventory {owner: "Ada", items: Mut List<Str>()}
add(shop.items, "lamp")             // `shop.items` is a `Mut List<Str>`

let frozen: Inventory = shop
add(frozen.items, "rope")           // Compile-time error: here it is a `List<Str>`
```

So a plain `Inventory` is immutable all the way down, which a field written
`items: Mut List<Str>` would not be: that list stays mutable inside any
`Inventory`.

The rules for such a field:

* A `Mut` literal gives the field a `Mut` value.
* A `Mut` literal cannot take the field from a plain value by `...spread`, or
  from a default. Both would make something mutable that a plain value still
  shares.
* The struct must itself say `canbe Mut`, and the field's type must be one
  that can be `Mut`.
* `copy` of the struct copies the field with it, so the copy's list is its
  own.

### A `Mut` field inside a read-only value

A field declared `Mut` stays writable wherever its struct is read-only, the
same way a `Mut` element stays writable inside a read-only `List<Mut T>`. The
write changes the caller's value in place:

```salvo
struct Player canbe Mut { hp: Int }
struct Team { p: Mut Player, name: Str }

fn poke(t: Team) -> None {
    t.p.hp = 7                      // writes the caller's `Team`
}

fn heal_all(ts: List<Team>) -> None {
    for t in ts {
        t.p.hp = 10                 // each element's player, in place
    }
}
```

It holds through any read-only value that holds the field: a parameter, a
path of fields (`league.team.p.hp`), an element of a read-only list, a local
bound from one (`let u = t` then `u.p.hp = 1`) and a lambda that captures
one. Only the field's own parts are writable: `t.name = "x"` is still an
error, and a field written `canbe Mut` is `Mut` only as its struct value is.
Rust passes such a parameter as `&mut` when the function writes into it;
Kotlin shares the object.

### Dropping `Mut`

Dropping a qualifier is ordinarily free: it only forgets a claim, and a
`Mut List<T>` used as a `List<T>` really is the same value. `Mut` is the one
qualifier whose removal can cost something. A backend may render `Mut T` as a
*different type* from `T` (Kotlin's `Mut Str` is a `StringBuilder`, which is
not a `String`), and there the drop is a conversion.

Salvo hides that. The compiler records every place a `Mut` is dropped, and
the backend supplies whatever conversion it needs at each one: arguments,
returns, annotations, struct fields, union arms, interpolation and operators.
Nothing in the source changes, and a `Mut Str` behaves like the `Str` it is
being used as.

### Constant bindings: `const`

`Mut` is about the *value*: whether its contents may change. Whether a
*name* may be pointed at another value is a separate question, and a local
declared with `let` may be: `x = 2`, `x++` and `x += 1` all reassign it. A
local declared with `const` may not. It is a `let` in every other way (an
annotation, a tuple or struct pattern, the same scoping and the same rule
against shadowing), but assigning any name it binds is an error: `x = …`,
`x++` or `++x`, `x += …`, and a tuple assignment such as `(x, y) = …` that
names it.

```salvo
fn render(xs: List<Int>) -> Str {
    const str = Mut Str("[")
    for x in xs {
        str.append("${x}")     // fine: the value is `Mut`
    }
    str.append("]")
    return str
}

fn refused() -> Int {
    const n = 1
    n += 1                     // error: a `const` binding cannot be reassigned
    const (a, b) = (1, 2)
    (a, b) = (b, a)            // error, for `a` and for `b`
    return n + a + b
}
```

So a `const` holding a `Mut` value is still changed in place, through its
fields (`p.hp = 1`) or a call that takes it `Mut` (`str.append(…)`); what
cannot change is which value the name holds. A function's parameters are
constant bindings in the same sense
([A parameter cannot be assigned](Deductions-and-Ownership.md#a-parameter-cannot-be-assigned)),
and `const` lets a local say the same thing.

This is Kotlin's `val` (against `var`), JavaScript's and TypeScript's `const`
(against `let`), and Rust's plain `let` (against `let mut`), with one
difference from Rust: there a non-`mut` binding also forbids changing the
value, where in Salvo that is the value's type's business, so `const s = Mut
Str("")` is a fixed name for a changeable string.

The word is also the constant root in a type, `Str in const`
([Projections](Projections.md#the-root-at-a-call)); a `const` that starts a
statement declares a binding, and one after `in` names the root.

## How a qualifier is established

A qualifier arrives on a value in one of two ways:

* **by predication**: a test proves the claim holds (`n is Positive`);
* **by construction**: a function says it establishes the claim, and its
  callers receive the qualified type.

Both declare their machinery inside the qualifier, or beside it in the same
file, so a claim and the way to obtain it live together. The next two
sections take them in turn.

## Predicate qualifiers

A predicate qualifier is one whose claim can be *tested*. It defines a
function `qualifies` inside the qualifier, which takes a value of the given
type and returns a `Bool`:

```salvo
qualifier Positive for Int {
    fn qualifies(int: Int) -> Bool {
        return int > 0
    }
}

qualifier NonNegative for Int {
    fn qualifies(int: Int) -> Bool {
        return int >= 0
    }
}

qualifier Negative for Int {
    fn qualifies(int: Int) -> Bool {
        return int < 0
    }
}
```

`qualifies` takes no deduction clause: a test can only ever add to what is
known about a value, and it can never move the value. It can require effects,
and then those effects must have handlers in the context of each test, like
any other function call.

A claim is tested with the same `is` syntax that narrows a union
([Control flow](Control-Flow.md)). It is known statically whether an `is`
names a qualifier or a type. Applied to a value of the qualifier's type that
is not a union (here, an `Int`), `is` calls `qualifies` and, when it answers
`true`, gives the value the qualified type:

```salvo
let number: Int = random_int()
if number is Positive {
    // `number` is of type `Positive Int` in this block
}
```

### Giving a value a qualifier as you write it

`is` tests a value you already have. To attach a qualifier to a value where
it is written, `as!` and `as?` test it for you:

```salvo
let age = 36 as! NonNegative        // a `NonNegative Int`, or a trap
let maybe = input as? NonNegative   // a `NonNegative Int`, or `None`
```

`x as! Q` is `{ let v = x; assert!(v is Q); v }`: it traps, with the same
message `assert!` gives, when `x` does not qualify. `x as? Q` is
`{ let v = x; if v is Q { v } else { None } }`, so it answers a
`NonNegative Int | None` that a `when` or `?:` takes apart. The subject is
evaluated once. Salvo does not check that a literal qualifies while compiling:
what a qualifier's `qualifies` can decide at compile time is not something a
reader could keep track of, so the test runs when the program does.

### Field overrides

A predicate qualifier on a struct can give some of the struct's fields more
specific types, which apply wherever the qualifier does:

```salvo
qualifier Surname for Person {
    surname: Str // More specific type for the `surname` field when `Surname` applies

    fn qualifies(person: Person) -> Bool {
        return person.surname is Str
    }
}

if person is Surname {
    // `person.surname` has type `Str` here because `person` has type `Surname Person`
}
```

These more specific types are not checked by the compiler. They are cast and
asserted where a field is read, so if `qualifies` does not actually guarantee
them, a read can fail at run time. Keep the override and the test in step.

### Explaining a failure: `@whynot`

A predicate qualifier can also say **why** a value fails, in a `@whynot` tag
in the doc comment of its `qualifies`
([documentation comments](Modules.md#documentation-comments)). The message is
plain language around `[name]`s, which name `qualifies`' parameters: the
value tested, and any slot of a scalar type (`Int`, `Long`, `Double`, `Bool`,
`Char`, `Str`). Nothing else can be named, so the message can only say what
the test had in hand.

```salvo
qualifier InRange(lo: Int, hi: Int) for Int {
    // @whynot [n] is not in [lo]..[hi]
    fn qualifies(n: Int, lo: Int, hi: Int) -> Bool { return n >= lo && n <= hi }
}
```

(`lo` and `hi` are *slots*, values the claim depends on; they are described
in [Dependent qualifiers](Dependent-Qualifiers.md). std's own version is
[`InRange`](../../lib/std/core/range.sv#qualifier-inrange).)

`whynot?(port is InRange(1, 65535))` asks for the message. It answers a `Str?`
that is `None` when `port` qualifies and "70000 is not in 1..65535" when it
does not.

* With several qualifiers in one test it answers for the first one that
  fails, in the order they are written.
* For a qualifier with no `@whynot` it says, for example,
  "70000 is not Small(10)".
* It is a compiler form, like `assert!`, written in place at each use. The `?`
  says it answers an optional, where `!` would mean it can stop the program.

`assert!(port is InRange(1, 65535))` with no message of its own fails with the
same text. `InRange.qualifies(port, 1, 65535)` is the test as a plain call.
To see which qualifiers a place carries at a given line, rather than whether
a value passes, `type?(port)` reports its type when compiling, and
`type!(port: InRange(1, 65535) Int)` checks it
([Control flow](Control-Flow.md#finding-out-a-type-type-and-type)).

## Constructive qualifiers

Predicate qualifiers apply to an existing value, and need not be present in
the generated Rust and Kotlin code. By contrast, a **constructive** qualifier
can correspond to a new type in the underlying Rust or Kotlin code (as
`MutableList<T>` is different from `List<T>` in Kotlin), or to a different way
of using one (as a mutable `Vec<T>` needs mutable references and variables in
Rust). To support such cases, the only way to obtain a constructive qualifier
is by calling a function that produces it. The qualifier itself has no body.

A **constructor function** is marked by writing `+Qualifier` in front of its
return type, the same establishment marker deductions use. Every return point
returns a plain value of the return type, which gains the qualifier *by
construction*, and callers see the qualified type:

```salvo
// No body: a constructive qualifier
qualifier RandomPositive for Int

// `-> +RandomPositive Int` marks this as a constructor for the qualifier.
// Callers see the return type `RandomPositive Int`.
fn random_positive_int() [Random<Int>] -> +RandomPositive Int {
    let num = next_random()
    while num <= 0 {
        num = next_random()
    }

    // Returns a plain Int; it qualifies as RandomPositive by construction.
    return num
}
```

Two rules keep constructors honest:

* Constructor functions must be defined in the same file as the qualifier
  declaration, so the claim's author is the only one who can vouch for it.
* A constructor must return a simple type, not a union or a tuple. Other
  functions can add more structure on top of the constructors.

The claim is trusted: nothing checks that `random_positive_int` really
returns a positive number.

### A qualifier as the base of a construction

A qualifier may be called like a type: `Good(t)` is a call of a constructor in
the qualifier's own namespace, `Good.new`. A constructor of a qualifier returns a
type that carries it, so the claim is established by the call:

```salvo
provenance qualifier Good<T> for T

constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

let g = Good(3)             // a Good Int
```

The constructor is declared in the file of the qualifier, as every constructor
for a qualifier is ([Names and modules](Names-and-Modules.md#constructors)).
A path the author does not write has no namespace: with no `Good.Mut`,
`Mut Good(3)` is an error.

### Constructors for predicate qualifiers

Constructor functions are not limited to constructive qualifiers: a predicate
qualifier may declare constructors too. The constructor asserts that its
predicate holds *by construction*, so callers get the qualified type without
a runtime `qualifies` check. The same rules apply: constructors live in the
same file as the qualifier and return a simple type.

```salvo
qualifier NonEmpty<T> for List<T> {
    fn qualifies(list: List<T>) -> Bool {
        return list.size() > 0
    }
}

// Requiring a first element guarantees the predicate by construction.
fn one_of<T>(first: T, ...rest: Array<T>) -> +NonEmpty List<T> => !first, !rest {
    return List(first, ...rest)
}
```

std's own [`NonEmpty`](../../lib/std/core/nonempty.sv#qualifier-nonempty) is
the generic one in `std/core/nonempty`, over anything with a `size`, and its
list constructors are shaped this way: `List()` for an empty list,
`List(first, ...rest)` for one that is known non-empty
([`List`](../../lib/std/core/list.sv#fn-list)).
[`Sorted`](../../lib/std/core/list.sv#qualifier-sorted) is std's too, and
[`Distinct`](../../lib/std/core/set.sv#qualifier-distinct) in `std/core/set`;
see [Collections](Collections.md).

A claim like std's `NonEmpty`, generic over its subject (`for T`), belongs to
no one type. So the file that declares a type may also establish it about
that type: `std/core/deque` writes `-> +NonEmpty Deque<T>` over a host
function.

### Tagging union arms

A qualifier never tags a union arm: a provenance qualifier leading an arm is a
claim on that arm's type. `Good Int` in a union is the arm `Int`, carrying the
claim `Good`. Arms are told apart by their types, claims included, so `Good Int
| Bad Str` has two arms, and two arms of one type that differ only by a claim
(`Good Int | Bad Int`) need tags of their own. Tags are declared with the
union, as described in [Unions](Unions.md):

```salvo
type Age = Valid Int | Invalid Str

fn parse_age(input: Int) -> Age {
    if input >= 0 {
        return Valid(input)
    }
    return Invalid("negative age")
}
```

A set of claimed arms, like any written set, must be held by a union in scope:

```salvo
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T

fn good<T>(value: T) -> +Good T => !value {
    return value
}

type Checked = Good Int | Bad Str

fn check(input: Int) -> Good Int | Bad Str {
    return good(input)
}
```

Without the declaration of `Checked`, `Good Int | Bad Str` is refused, even though the arms are
claims. (`provenance` is explained in [State and provenance](#state-and-provenance). The standard
library's `Result`, with its `Ok` and `Err` arms, is a [named union](Unions.md)
whose `Ok` and `Err` are tags, not qualifiers.)

A claim written outside a tag moves inside it: `NonEmpty Branch List<Node>` is `Branch NonEmpty List<Node>`, so no
type has a claim on an arm, and the qualifier's functions see the payload, not the arm. Claimed arms and tags may
share a union. When a bare value fits both a claimed arm and the arm of a tag, it is ambiguous
(`type-union:ambiguous-arm`) and says which:

```salvo
provenance qualifier Good<T> for T

fn good<T>(value: T) -> +Good T => !value {
    return value
}

type Picked = Lost Int | Str
type Verdict = Good Int | Picked

fn first(n: Int) -> Verdict {
    return good(n)              // the claimed arm; `return n` would be ambiguous
}

fn second(n: Int) -> Verdict {
    return Lost n               // the tag's arm
}
```

Constructive qualifiers can also be handled entirely by a backend's
implementation; see [Backends](Backends.md).

## Qualifiers in unions and tuples

A qualifier cannot apply to a tuple, only to the types that make it up. In an
un-parenthesized union type, a qualifier binds to the single arm it is
written on, never to the union as a whole, so it claims something of that
one arm (it is no tag: see [Tagging union arms](#tagging-union-arms)):

```salvo
// Because the qualifier cannot apply to the union as a whole, there is no
// ambiguity in the type annotation here
let p: Surname Person | None = check_surname(person)

// It is known statically whether `is` is being applied to a qualifier or not
if p is Surname s {
    // `s` is a `Surname Person`
}
```

Two arms of one type cannot differ by a claim alone: `Surname Person | Person` is refused (`union-set:claim-only`), and a
union declares them with tags, `type Named = Known Surname Person | Anyone Person`. A test then narrows by the tag, and an
earlier test removes what it handled:

```salvo
qualifier Surname for Person

struct Person { name: Str }

type Named = Known Surname Person | Anyone Person | Nobody

fn label(p: Named) -> Str {
    if p is Known {
        return "known"      // `p` is its `Known` arm
    } elif p is Anyone {
        return "anyone"     // the `Known` arm was already handled
    }
    return "nobody"
}
```

Qualifiers can apply to the types of the parts of a tuple:

```salvo
// Type of `p` is `(Person, Surname Person | None)`
let p = (person, check_surname(person))
```

A qualifier *can* apply to an explicitly parenthesized union group, which is
how a qualifier nests over others: `Good (Good Str | Bad Int)` is a `Good` whose
payload is itself a `Good Str` or a `Bad Int`. Such types are legal but rarely
what you want.

## Arguments and spacing

Some qualifiers take arguments: constants (`InRange(0, 100) Int`), the
value a claim is about (`KeyOf(m) Str`, `T in xs`), or the function a
claim was made with (`Heap<T>(?cmp) Mut List<T>`). The arguments are in
parentheses that touch the qualifier's name, with nothing between, as a
call's do; the type the qualifier applies to comes after a space. The
space is what tells the two apart:

```salvo
// `Good` over the tuple type `(1, 2)`: a space, then the qualified type.
fn pair(p: Good (1, 2)) -> None {
}

// `InRange` given `0` and `100`, qualifying `Int`.
fn ranged(n: InRange(0, 100) Int) -> None {
}
```

So a qualifier written against a type is an error naming the space:
`Mut(Str)` reads as `Mut` given an argument, and `InRange(0, 9)Int` lacks
the space before `Int`. A space before a qualifier's arguments is an error too
where the parentheses can only be arguments, as in `Heap<T> (?cmp)` or
`InRange (0, 100) Int`. The same rule holds for every name with an argument
list, a function call or declaration among them, so a Rust or Kotlin reader
writes these the way they already would. A qualifier's type arguments
follow it too: `Heap<T>(?cmp)`, never `Heap <T>`.

The arguments are counted wherever the type is written, as an `is` test
counts them: a qualifier with value slots gets one argument per slot
(`InRange(1) Int` and a bare `InRange Int` are errors naming the filled
form, `InRange(lo, hi)`), a qualifier with none takes no parentheses
(`Mut(1) Str` is an error), and type arguments are written all or none.
A function slot may be left out, since it is found by its name where it
is needed, but not given twice or past the slots there are.

## State and provenance

The sections above answer *how* a value gained a claim: by predication or by
construction. A second, independent question is what the claim is *about*,
and that one changes the semantics:

* A **state** qualifier is a claim about the value's **contents**:
  `NonEmpty`, `Sorted`, `Positive`. This is the default, and it is what
  `qualifier Q for T` declares.
* A **provenance** qualifier is a claim about where the **handle** came from:
  `Authenticated`, `Validated`, an id minted for one particular struct.
  Declare it by prefixing `provenance`.

```salvo
qualifier NonEmpty<T> for List<T>              // about the contents
provenance qualifier Authenticated for Request // about the origin
```

The difference matters because a function that mutates a value invalidates
claims about its contents. A call that takes `Mut` and does not promise to
keep `NonEmpty` strips it, since adding or removing elements could make it
false. Mutating a request's body does not change the fact that the request
was authenticated, so provenance qualifiers survive every call:

```salvo
fn touch(r: Mut Request) [] -> None => r: Mut {
    r.body = ""
}

fn f(r: Mut Authenticated NonEmpty Request) -> None {
    touch(r)
    // `NonEmpty` is gone here -- `touch` may have invalidated it
    // `Authenticated` is still known -- mutation cannot un-authenticate
}
```

A write is a change too. Writing a field of a value, directly
(`r.body = ""`, `p.hp++`) or through a projection into it, drops the value's
state qualifiers and keeps its provenance ones, exactly as a call taking it
`Mut` would. The compiler does not look at which field a qualifier's
predicate reads: every state qualifier goes, whatever field was written. A
write into an element of a list, through a handle `get` answered or a `for`
over the list, drops the state qualifiers of the handle and of the list's
element type, since the type says one thing of every element. To use the
qualifier again, test for it:

```salvo
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

fn need(p: Healthy P) -> Int => p {
    return p.hp
}

fn hit(s: Healthy Mut P, squad: List<Healthy Mut P>) -> None => s: Mut {
    s.hp = s.hp - 5                       // s is a Mut P now
    if s is Healthy {
        let _hp = need(s)                 // tested again: Healthy
    }
    let p = get(squad, 0) ?: return
    p.hp = 0                              // p is a Mut P in squad,
                                          // squad a List<Mut P>
}
```

A call that may write a list's elements, because its parameter's element
type is `Mut` or it takes a callback with a `Mut` parameter, drops the
element type's state qualifiers at the call in the same way, whether or not
it writes them on a given run.

A field whose declared type has a state qualifier is different: the
declaration of the struct says the qualifier of every value of it, so
nothing may take it away. A write to a part of the field
(`s.inner.hp = -1` with `inner: Healthy Mut P`), a write deeper inside it,
a write into an element of a field whose element type has the qualifier, a
call whose deductions would drop it (`bump(s.inner)` with
`bump(p: Mut P) => p: Mut`), and
the same writes through a view, a `for` element or a handle into the field,
are all refused. To change such a field, assign it whole a value that has
the qualifier, or declare the field without it and test it where it
matters. A call that keeps the qualifier is no such write: `add` makes a
list non-empty, so `add(t.members, p)` with `members: NonEmpty Mut List<P>`
is accepted, as is a call that keeps its parameter (`=> p`). A view's
writable projection field (`p: Healthy Mut P in r`) follows the same
rule, since the view's declaration fixes it:

```salvo
struct P canbe Mut { hp: Int }

qualifier Healthy for P {
    fn qualifies(p: P) -> Bool {
        return p.hp > 0
    }
}

struct S canbe Mut { inner: Healthy Mut P, n: Int }

struct T canbe Mut { inner: Mut P }

fn fresh(hp: Int) -> Healthy Mut P {
    let p = Mut P { hp: hp }
    if p is Healthy {
        return p
    }
    unreachable!()
}

fn heal(s: Mut S, t: Mut T) -> None => s: Mut, t: Mut {
    // s.inner.hp = 1                     // refused: `inner` is declared Healthy
    s.inner = fresh(9)                    // assigned whole a Healthy value
    t.inner.hp = t.inner.hp - 5           // `T.inner` fixes no qualifier
    if t.inner is Healthy {
        let _ok = t.inner.hp
    }
}
```

The rule is about what a type declaration fixes. A variable's or a
parameter's own declared type is the one above: `p.hp = -1` with
`p: Healthy Mut P` drops `Healthy` from `p`. So does a qualifier a type
argument gives a field: with `struct Box<T> canbe Mut { v: T }` and a
variable `b: Mut Box<Healthy Mut P>`, the `Healthy` is in `b`'s type, and
`b.v.hp = -1` leaves `b` a `Mut Box<Mut P>`. Inside a struct, a field
`b: Mut Box<Healthy Mut P>` fixes it again, and `s.b.v.hp = -1` is refused.

Further rules follow from provenance being about the handle rather than the
data:

* **It is mint-only.** No inspection of the bits can tell you where a value
  came from, so a provenance qualifier has no body: no `qualifies` predicate,
  and no field overrides. Values gain it from constructor functions, exactly
  like a constructive qualifier, and `x is Authenticated` on a value that is
  not a union is a compile error.
* **It composes freely**, like every qualifier. An origin is orthogonal to the
  contents and to other origins, so several provenance tags can stack on one
  value: `Authenticated FromCache Request`.
* **It is droppable, and it survives storage.** Forgetting where a value came
  from is always safe, so an `Authenticated Request` can be passed wherever a
  plain `Request` is wanted; and a struct field typed `Authenticated Request`
  keeps the tag for whoever reads it back.

Provenance covers more than authority. Its meaning, "established by what the
value passed through, not by what is in it", fits two families, and std uses
both:

* **Authority**: `Authenticated Request`, an environment id. The value came
  through a checkpoint, and holding the tag *is* the proof.
* **Protocol role**: a program's own `Good` and `Bad` above are provenance
  qualifiers. `good(x)` is where a `Good` comes
  from, and nothing in an `Int`'s bits could ever say which arm it is. (std's
  [`Result`](../../lib/std/core/result.sv#type-result) tells its arms apart
  by tags instead, `Ok` and `Err`, which no qualifier answers to.) That
  classification is what you would want anyway: a `Good Mut List<T>` stays
  `Good` through an `add` (mutating the payload cannot change which arm it
  came in), and a tag stacks with any content claim: `Good NonEmpty List<T>`.

What separates a provenance claim from a mint-only state claim is
content-dependence, not the lack of a `qualifies`. `Sorted` is also mint-only,
but it is a claim about *contents*, so mutation strips it; a tag is a claim
about *origin*, so it survives.

Both kinds are erased in the generated code: the kind only decides what the
compiler knows. If you want a distinct type at run time (its own identity, its
own equality, usable as a distinct map key), use a one-field struct instead.
A `Str` wrapped in a provenance qualifier stays a string, which is usually
what you want for ids.

`Mut`, `Linear`, `once` and `proj` are also claims about a handle
rather than its contents, but they are compiler intrinsics rather than
qualifiers you can declare: each one changes how code is generated, or how
the ownership analysis treats a value. The rule of thumb is that a
*permission* can be forgotten (`Mut Person` is usable as `Person`) while an
*obligation* cannot (`Linear` and `once` never drop). See
[Linear types](Linear-Types.md), [Deductions and ownership](Deductions-and-Ownership.md)
and [Projections](Projections.md).

## One qualifier implying another

A qualifier's `for` type may carry qualifiers of its own, and then the
qualifier **implies** them: a `Positive` is a `NonZero Int` that is also
greater than zero.

```salvo
qualifier NonZero for Int {
    fn qualifies(x: Int) -> Bool { return x != 0 }
}

qualifier Positive for NonZero Int {
    fn qualifies(x: NonZero Int) -> Bool { return x > 0 }
}

fn inverse(x: NonZero Int) -> Int => x { return 100 / x }
fn half(x: Positive Int) -> Int => x { return inverse(x) }   // a Positive is NonZero
```

A function about a qualifier takes the qualifier's name as its head, at the top
level, in the qualifier's namespace: `fn Positive.half(x: Positive Int) -> Int`
is called `Positive.half(n)`, `n.half()` or `half(n)`. The qualifier's body holds
`qualifies` only.

- **Writing the short form is enough.** `Positive Int` means `Positive
  NonZero Int`, transitively; hover shows the whole set.
- **The test proves the implied qualifiers.** `x is Positive` tests
  `NonZero` first, then calls `Positive`'s `qualifies` with a value that is
  already `NonZero`, so a `true` means both hold. Whatever establishes the
  claim another way (a constructor `as Positive`, a `+Positive` clause, a
  refinement) establishes what it implies, trusted as it always is.
- **Dropping an implied qualifier drops what implies it.** A call that
  takes `NonZero` away (`=> x: -NonZero`) leaves no `Positive` behind.
- **A slot may appear in the `for` type**: `qualifier Small(n: Int) for
  AtMost(n) Int` makes a `Small(10)` an `AtMost(10)`.
- Implication runs one way: a cycle is an error. It also stays within a
  family: a state qualifier cannot imply a provenance one, nor the reverse.
  A provenance qualifier implies another as its author says, with nothing
  to test: `Ordered` implies `ShardKeyOrdered`
  ([Effects and handlers](Effects-and-Handlers.md#claims-ordered-e-and-for-ordered-e)).

## Dependent qualifiers

A claim can be about a value's relationship **to another value**: that this
`Int` indexes *that* list, that this key is present in *that* map. That is
what lets an operation lose its "maybe":

```salvo
if k is KeyOf(m) {
    let v = get(m, k)       // the total read: an Int, not an Int?
}
```

They have a page of their own:
[Dependent qualifiers](Dependent-Qualifiers.md).

**A claim-refined function lives in its claim's namespace.** std writes the
checked read and the total read as a pair that share the base name `get`:

```no-check
fn List.get<T>(list: List<T>, index: Int) [] -> (T in list)?                // the checked one
fn Idx.get<T>(list: List<T>, index: Idx(list) Int) [] -> T in list          // the claim's own
```

A bare or dot call ranks across both (`xs.get(i)` is the total read when `i` is
an `Idx(xs) Int`), and the full name forces one (`List.get(xs, i)`,
`Idx.get(xs, i)`). `List.first` has `NonEmpty.first` beside it in the same way.
Where one module has several receivers that need the same refined name, the
claim namespace nests under the type's: `IntBuffer.Idx.get` and
`LongBuffer.Idx.get`. A qualifier's namespace and a type's are both just
namespaces, so either may come first; std puts the claim first where a module
has one receiver, and under the type where it has several.

## Refinements

A function's deduction clause says what a call does to its arguments, and it
is written by the function's author, so it can only state what that author
knows. `add` mutates its list, so it may not promise a caller's `NonEmpty`
back (see [Deductions and ownership](Deductions-and-Ownership.md)), even
though appending to a list can never empty it. The function is not the party
that can fix this: it has never heard of `NonEmpty`.

The party that can is the qualifier. A **refinement** is a statement about a
function you do not own, written beside the qualifier whose claim it is about:

```salvo
qualifier NonEmpty<T> for List<T> {
    fn qualifies(list: List<T>) -> Bool {
        return list.size() > 0
    }
}

// Adding an element makes the list non-empty.
refn add<T>(list: Mut List<T>, elem: T) => list: +NonEmpty
```

At a call site the refinement has the last word. `add`'s own `=> list: Mut`
drops everything it does not name, and then `+NonEmpty` puts the claim back:

```salvo
let xs: Mut List<Int> = Mut List()
add(xs, 1)
// `xs` is `Mut NonEmpty List<Int>` here, so this resolves:
let n = count(xs)
```

A refinement is **trusted**, exactly as `-> +Q T` is: nothing proves that
`add` establishes `NonEmpty`, and no runtime check is emitted. The qualifier's
author owns the claim's meaning, which is why they are the right party to
ask.

### What a refinement can say

`refn` is deliberately narrower than `fn`:

* It has no body, it cannot declare effects, and it cannot declare a return
  type. A refinement never changes what a function *does*, only what is
  *known* about the arguments afterwards.
* Its deduction entries can only add (`+Q`) and remove (`-Q`) state
  qualifiers. A plain name, which would mean "only this survives", is the
  function's own deduction to make.
* A qualifier may only speak about its *own* claim: `NonEmpty` cannot state
  what a call does to `Sorted`.
* Establishing and invalidating the same qualifier (`+Q -Q`) for one
  parameter is an error at the declaration.

### Which calls a refinement applies to

The parameter list is a **gate**. A refinement refines every in-scope
overload of the name it names whose parameters line up positionally: each
base type (qualifiers, including `Mut`, ignored) must be a super- or subtype
of the other, and a trailing `*` matches the rest. The gate is loose on
purpose. The strict check is at the call site, where a refinement fires only
when every argument is a subtype of the corresponding refinement parameter.

**All matching refinements apply.** At a call, every refinement whose
parameters the arguments fit applies, and their effects compose:

```salvo
qualifier Q1<T> for List<T> { ... }
refn something<T>(list: List<T>, *) => list: +Q1

qualifier Q2<T> for List<T> { ... }
refn something<T>(list: List<T>, *) => list: +Q2
```

Both `Q1` and `Q2` are established, since qualifiers compose freely.

<!-- removed by naming P8a -->
A `@module` selector on the refinement itself (`refn add@core.list(...)`)
scopes *which* functions it matches, when a same-named function in another
module should be left alone.
<!-- end removed by naming P8a -->

**A refinement names its functions as a call does.** Its target is any trailing
part of a full name, and a module or namespace written in it only narrows what
the refinement considers. A bare `refn replace(...)` matches every visible
function ending in `replace`, namespaced ones included; `refn Deque.replace(...)`
only those in a namespace ending in `Deque`; `refn IntBuffer.Idx.replace(...)`
one; and `refn core/list/add(...)` scopes it to a module, when a same-named
function in another module should be left alone. A refinement is never referred
to (it is not a value and not called), so it has no full name and no
uniqueness rule: declaring exactly the same refinement twice in one owner, with
the same target, parameters and entries, is the one error.

### Conditional refinements: keeping versus establishing

**A refinement may ask for more than the function does**, and then what it
says is *conditional*:

```salvo
// Swapping two elements of an *already* non-empty list leaves it non-empty.
refn swap(list: NonEmpty Mut List<T>, i: Int, j: Int) => list: +NonEmpty
```

The extra qualifier on the parameter is a precondition: the statement applies
only where the argument already carries it. That is the difference between a
claim a call **establishes** and one it only **keeps**, and the distinction
matters in both directions. Written without the `NonEmpty`, the refinement
above would say that swapping *makes* a list non-empty, which is false for an
empty one. And because a kept claim was there before the call either way, it
survives a call that only *might* happen:

```salvo
if smallest != i {
    list.swap(smallest, i)      // `list` is still NonEmpty after the `if`
}
```

An established claim does not: a call that may not have run cannot have made
a list non-empty.

### Where refinements live

**Refinements travel with their qualifier.** A refinement written for
`NonEmpty` applies wherever `NonEmpty` is in scope, and nowhere else: you opt
into the refinements by opting into the qualifier. Importing the function it
refines does not bring it.

**A refinement is a top-level `refn` in the file that declares what it states:
the qualifier whose claim it names, or the type it refines.** A qualifier is
entitled to say what happens to its claim; and for a claim generic over its
subject, like std's `NonEmpty`, the type's own author is the one who knows what
its functions do. No owner is written: the file's declarations say whose it is.
A qualifier's body holds its `qualifies` and nothing else, a struct's body its
fields, a named union its arms and obligations, and an opaque type has no body:

```salvo
struct Bag<T> canbe Mut {
    items: Mut List<T>
}

// Adding an element makes the bag non-empty.
refn add<T>(bag: Mut Bag<T>, elem: T) => bag: +NonEmpty
```

Such a refinement speaks only about its own type's values, and only about a
claim its author is trusted with: a generic one, or one declared in the same
file. A file that declares neither the type of the parameter a `refn` states
something about nor the qualifier whose claim it names cannot hold it, and the
error says where it goes. It applies wherever that claim is in scope. This is
where std's real `NonEmpty` refinements are: beside the declarations of
[`List`](../../lib/std/core/list.sv#type-list), `Set`, `Map`, `Deque` and
`Str`.

<!-- removed by naming P8a -->
A refinement may also be written inside a qualifier's body, a struct's, a named
union's, or an opaque type's `{ … }` body, where its owner is the declaration
around it; the trust is the same. A *constructive* qualifier can hold
refinements without a `qualifies`.
<!-- end removed by naming P8a -->

A *constructive* qualifier can have refinements without a `qualifies`:
`Sorted` cannot be tested at run time and still has something to say about an
insert that keeps it.

### Refinements and your own deductions

A refinement also counts when the compiler checks a function's own deduction
clause against its body, so the fact does not die at one frame:

```salvo
// `add` strips `NonEmpty` and the refinement puts it back, so `refill`
// may promise it to its own callers.
fn refill<T>(list: Mut NonEmpty List<T>, value: T) -> None => list: NonEmpty Mut, !value {
    add(list, value)
}
```

The promise has to be written. Without a clause, a `Mut` parameter's default
is `=> list: Mut`, which keeps nothing else (see
[Deductions and ownership](Deductions-and-Ownership.md)), so `refill`'s
callers would lose the claim. A written entry may even report a claim the
parameter never declared, when the body's refined calls establish it; the
Deductions page shows this on std's heap.

One limit is worth knowing: a refined call counts toward what a function
promises only when it is unconditional in the body. A call inside an `if` or
a loop may not run at all, so it cannot establish a claim the signature then
promises. (At the call site itself, the refinement still applies inside the
branch.)

Finally, a refinement's documentation is merged into the refined function's,
so the language server shows what `add` establishes *here* even though the
statement lives elsewhere.
