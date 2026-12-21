# Data and Types

## Overview

Salvo describes data with a few building blocks that combine freely:

* **scalars**: numbers, `Bool`, `Char` and `Byte`;
* **strings** (`Str`) and byte buffers (`Bytes`);
* **tuples**, which hold several values in order: `(Str, Int)`;
* **unions**, which hold one value of several possible types: `Str | Int`;
* **structs**, records of named fields.

There are no classes and no methods. A struct is plain data, like a Kotlin
data class or a Rust struct with public fields, and behaviour lives in
functions that take it (`size(xs)` can also be written `xs.size()`; see
[Dot calls](Functions.md#dot-calls)). There is no `null` either: a value that may be
absent has a union type with `None` in it, written `T?` for short, and the
compiler makes you check it before use, much as Kotlin's nullable types and
TypeScript's `T | undefined` do. Values are immutable unless their type says
`Mut` ([Qualifiers](Qualifiers.md)).

```salvo
struct Person {
    name: Str,
    nickname: Str? = None,      // optional: absent unless given
    age: Int,
}

fn greeting(p: Person) -> Str {
    let nick = p.nickname ?: p.name           // `?:` supplies a default for `None`
    return "hello ${nick}, aged ${p.age}"
}

type IntOrStr = Int | Str

fn describe(value: IntOrStr) -> Str {
    return when value {
        is Int n { "the number ${n + 1}" }    // `n` is the `Int` payload
        is Str s { "the text \"${s}\"" }
    }
}
```

`is` tests which arm of a union a value holds, and inside the test the value is
known to be in that arm; that is called *narrowing*, and it is how every union is
taken apart. A binder (`is Int n`) names the arm's payload; the narrowed value
itself stays the union's, in that arm ([Unions](Unions.md#narrowing-a-named-union-to-a-subset)). The rest of this page goes through each kind of data in turn:
the scalars and their arithmetic, strings, tuples, unions, structs, and the
optional values built from unions.

## Basic data types

Salvo has the following basic data types, similar to the JVM's:

| Type | What it is | Kotlin | Rust |
|---|---|---|---|
| `Byte` | an 8-bit unsigned integer, 0..255 | `UByte` | `u8` |
| `Int` | a 32-bit signed integer | `Int` | `i32` |
| `Long` | a 64-bit signed integer | `Long` | `i64` |
| `Float` | a 32-bit floating-point number | `Float` | `f32` |
| `Double` | a 64-bit floating-point number | `Double` | `f64` |
| `Bool` | a boolean | `Boolean` | `bool` |
| `Char` | a character | `Char` | `char` |
| `None` | a singleton type, for an expression with no response | | |

`Byte`, `Int`, `Long`, `Float`, `Double`, `Bool` and `Char` are the **basic
types**: scalars whose operators are the host language's own. An operator is
the call it names (`eq(a, b)`, `cmp(a, b)`, `plus(a, b)`), and std's functions
for the scalars are written as the host's operators (see
[Comparison, equality and hashing](Comparison-and-Hashing.md#what-an-operator-calls)).
`Bytes`, `None` and `Str` (below) are not basic types, so every operation on
them is a function call. The scalars and their conversions are documented in
[std/core/basic](../../lib/std/core/basic.sv).

### Bytes

A `Byte` is an octet rather than a number: the arithmetic operators do not take
it. [`to_int(b)`](../../lib/std/core/basic.sv#fn-to_int) and
[`to_byte(n)`](../../lib/std/core/basic.sv#fn-to_byte) convert, and `to_byte`
keeps the low 8 bits.

[`Bytes`](../../lib/std/core/bytes.sv#type-bytes) is a **byte buffer**, and the
currency of every byte-shaped API in std. It is deliberately not a
`List<Byte>`, which would box every octet on the JVM and carry a list's surface
rather than a buffer's. Like `Str` it comes in two shapes:

* `Bytes` is read: `size`, `get`, `slice`, `index_of`, `to_str`, `to_hex`,
  `str_of_bytes`, and `for b in data`;
* `Mut Bytes` is built: `add`, `append`, `set`, `clear`. It reaches the whole
  read surface by dropping its `Mut`.

`bytes_of(...)` and `mut_bytes(...)` construct one. `to_bytes(str)` and
`str_of_bytes(data)` bridge to text, in UTF-8, and the decoding is strict. The
module page, [std/core/bytes](../../lib/std/core/bytes.sv), has examples.

## Arithmetic

All the numbers have the usual arithmetic: `+`, `-`, `*`, `/`, `%` and `**`
work on `Int`, `Long`, `Float` and `Double`, and so does unary `-` (`**` is
described below). `/` between integers is integer division on every backend.

```salvo
let count = 42          // Int, the default for a whole number
let total = 42L         // Long
let ratio = 1.5         // Double, the default for a fraction
let small = 1.5f        // Float
let ok = true           // Bool
let initial = 'S'       // Char

let widened = count + total          // computes at Long: 84
let half = 7 / 2                     // integer division: 3
```

Two things other languages allow are not allowed here. `+` does not
concatenate strings: `${}` interpolation is how text is built. And `&&`, `||`
and `!` take `Bool` operands only: Salvo has no truthiness in value position,
any more than in conditions.

### Operators are function calls

Like ordering and equality, the arithmetic operators are **the calls they
name**:

| Written | Means |
|---|---|
| `a + b` | `plus(a, b)` |
| `a - b` | `minus(a, b)` |
| `a * b` | `times(a, b)` |
| `a / b` | `divide(a, b)` |
| `a % b` | `rem(a, b)` |
| `-a` | `neg(a)` |
| `a ** b` | `pow(a, b)` |

Each is chosen exactly as the written call would be. The numbers' functions are
std's, declared beside the types, and the backends write the host's own
operator for them. A type of your own gets an operator by declaring the
function **in its own file**, with any right operand and any result:

```salvo
struct V { x: Int, y: Int }

fn plus(a: V, b: V) -> V { return V { x: a.x + b.x, y: a.y + b.y } }
fn times(a: V, k: Int) -> V { return V { x: a.x * k, y: a.y * k } }

let w = (a + b) * 3
```

An implicit parameter of the function you are in comes first, as it does for
every call: inside `fn total<T>(a: T, b: T, ?plus: (a: T, b: T) -> T)`, `a + b`
is that `?plus`. That is the only way generic code can add, and the error at a
`T` without one says to ask for it. A member `plus` of an available effect is a
candidate just as a function is. Ordering (`<`, `<=`, `>`, `>=`) and equality
(`==`, `!=`) work the same way: `a < b` means `cmp(a, b) < 0` and `a == b`
means `eq(a, b)` (see [Comparison, equality and hashing](Comparison-and-Hashing.md)).

`++` and `--` name no function: they step an `Int` place by one.

### Power

`**` is the power operator. It binds tighter than `*` and than a `-` on its
left, and it is right-associative: `-2 ** 2` is `-4`, `2 ** 3 ** 2` is
`2 ** 9`, and the exponent may be negative (`2.0 ** -1`). Nothing is widened,
since an exponent is not a base: std has `Int ** Int`, `Long ** Int`,
`Double ** Int` and `Double ** Double`. An integer power wraps like the rest of
integer arithmetic, and a negative integer exponent is an error at run time,
as a division by zero is. `Double ** Int` is computed by repeated
multiplication, identically on every backend, and `Double ** Double` is the
host's `pow`.

### Compound assignment

`x += e` and its siblings (`-=`, `*=`, `/=`, `**=`) are shorthand for
`x = x + e`, so they follow the same operand rules: `+=` on a `Str` is refused
as `+` is, and `v += w` on a type with a `plus` calls it. They are statements
rather than expressions, so they do not chain. `x++` and `x--` remain for a
step of one, where the value of the expression matters.

An assignment's left side must be a *place*: a variable, a field path, or a
subscript.

### Assigning several places at once

A tuple of places is an assignment's left side too, and takes a value of a
tuple type of the same shape:

```salvo
fn rotate(p: Mut Point, xs: Array<Int>) -> None {
    let a = 1
    let b = 2
    (a, b) = (b, a)                  // a swap: no temporary of your own
    (p.x, p.y) = (p.y, p.x)
    (p.x, xs[0]) = (xs[0], p.x)
}
```

The right side is evaluated completely first, and then every place is
written, as one step. So `(a, b) = (b, a)` swaps, whatever `a` and `b`
hold: each value is moved into its place, and none is read after a write.
The right side can be any expression of a tuple type, a call that returns
one among them, and the left side may nest tuples and skip a value with
`_`, as a destructuring `let` does: `((a, b), _) = ((1, 2), 3)`.

When the places are fields of one place, the short form names the base
once: `p.(x, y) = (1, 2)` is exactly `(p.x, p.y) = (1, 2)`. It names
fields of the base, not paths below them (write `(p.a.x, p.b) = …` for
that), its base is a place whose subscripts are names or literals, and it
can only be written to: to read the fields, write `(p.x, p.y)`.

Each place follows the rules of a single assignment to it: a parameter
cannot be assigned, a field needs a `Mut` value, a variable may take a
value with fewer qualifiers than it was declared with. What one write
would refuse because of another field's claim is checked against the
state after all the writes together, which is what lets a value and an
index of it be replaced as a pair
([A claim about a sibling field](Dependent-Qualifiers.md#a-claim-about-a-sibling-field)).
Every place's old value is gone before any new one is in, so in `(xs, i) =
(ys, 0 as! Idx(xs))` the index is about the old `xs`, and `i` is a plain
`Int` afterwards.

A place may be written once. The same place twice, or a place and a place
inside it (`(p, p.x)`), is refused, and so are two subscripts that
certainly name one element: the same name or the same literal (`(xs[i],
xs[i])`, `(xs[0], xs[0])`). Subscripts that may or may not name the same
element (`(xs[i], xs[j])`) are allowed, and are written in order, so where
`i == j` the element keeps the later value. A subscript may not read a
place the same assignment writes, or a part of one (`(xs[i], i) = …`,
`(xs[c.at], c) = …`): bind the index to a name of its own first. Reading
another field of a value it writes is fine: `(c.items[c.at], c.count) =
…`. A compound assignment writes one place, so `(a,
b) += …` is refused.

### Widening and conversions

Mixed widths widen implicitly **within** a class: `Int + Long` computes at
`Long`, and `Float < Double` compares at `Double`. The compiler records the
promotion and each backend renders it its own way. An operator widens before it
calls its function, so `i + l` is `plus` at `Long` and `i < l` compares at
`Long`.

Mixing the integer and the floating-point classes never happens implicitly:
`1 + 2.5` is a type error naming the explicit conversions.
[`to_int`](../../lib/std/core/basic.sv#fn-to_int),
[`to_long`](../../lib/std/core/basic.sv#fn-to_long),
[`to_float`](../../lib/std/core/basic.sv#fn-to_float) and
[`to_double`](../../lib/std/core/basic.sv#fn-to_double) are declared in
`std/core/basic` for every source width. They truncate toward zero and saturate
at the target's bounds, identically on both backends, except that
`to_int(Long)` keeps the low 32 bits.

### Numeric literals

Numeric literals default to `Int` and `Double`: `1` is an `Int` and `1.2` is a
`Double`. Suffixes select the other widths: `1L` is a `Long`, and `1.2f` is a
`Float`. The `f` suffix requires a decimal point, so write `1.0f`, not `1f`.
Underscores may separate digits (`1_000_000L`).

An **unsuffixed** literal also *adopts* the numeric type its position expects:
`let x: Long = 1`, `let d: Double = 3` and passing `1` to a `Long` parameter all
work, and `x + 1` needs no `1L` because operator widening covers it. Adoption is
for literals only: an `Int` *variable* never becomes a `Long` implicitly, so
write `to_long(n)`.

### Overflow and bitwise operations

Integer arithmetic **wraps** on overflow: `Int` and `Long` `+`, `-`, `*`, `**`,
unary `-` and `++`/`--` keep the low 32 or 64 bits, the same on both backends,
so `2147483647 + 1` is `-2147483648`.

Bitwise operations are functions rather than operators, since `&`, `|` and `>>`
already mean other things in the grammar:
[`bit_and`](../../lib/std/core/basic.sv#fn-bit_and), `bit_or`, `bit_xor`,
`bit_not`, `bit_shl`, `bit_shr` (keeps the sign) and `bit_ushr` (fills with
zeros), each for `Int` and `Long`. A shift count is taken modulo the width, so
`bit_shl(1, 33)` is `2`.

### The text of a float

A float's **text** is the same on every backend: the shortest digits that
round-trip, always with a decimal point, and scientific notation outside
`[10^-3, 10^7)`. So `${2.0}` is `2.0`, `${0.0001}` is `1.0E-4`, `${1234567.0}`
is `1234567.0` and `${12345678.0}` is `1.2345678E7`, with `NaN`, `Infinity`
and `-Infinity` for the special values. That holds wherever a float becomes
text: on its own, inside a list or a map value, and as a struct field.

## Strings

Salvo strings work much as Kotlin's do: a `Str` is immutable, and a literal
makes one:

```salvo
let str: Str = "hello, world!"
```

There is no equivalent of Rust's string-slice type `str`. Text is put together
by **interpolation**: `"${expr}"` inside a literal inserts the text of a value.
The string functions (`size`, `split`, `trim`, `index_of`, `replace` and the
rest) are documented in [std/core/string](../../lib/std/core/string.sv), the
module that governs how strings behave.

### Building a string: `Mut Str`

A string being immutable does not mean building one has to be quadratic. `Str`
opts into the `Mut` auto-qualifier ([Qualifiers](Qualifiers.md)), so a
`Mut Str` is *a string under construction*. It is asked for explicitly (a
literal is never a `Mut Str`), and it is the only place the string functions
come in a mutating flavour:

```salvo
let text: Mut Str = Mut Str("hello")
append(text, ", world")
append_char(text, '!')     // one character
set(text, 0, 'H')          // answers whether it wrote; ignorable
println(text)              // Hello, world!
```

Everything else in `std/core/string` takes a plain `Str`, and a `Mut Str`
reaches all of it by *dropping* its `Mut`, as any qualifier can be dropped:
`size(text)`, `trim(text)` and `text == other` all work.

One difference from every other qualifier is invisible in Salvo and matters to
the backends: `Mut` is the one qualifier a target may render as a different
type (a `StringBuilder` on the JVM), so dropping it there is a real conversion
rather than a widening. The compiler records the drop and each backend renders
what it needs, which is what keeps `text == other` a comparison of
*characters* on both targets.

### Interpolation

Each `${value}` is the call `to_str(value)`, and it resolves exactly as that
call would if you wrote it there:

* the standard library has a `to_str` for every scalar and for `Str`;
* a type may declare its own;
* an effect in scope may provide one;
* a function's own `?to_str` parameter takes it first.

```salvo
struct Point { x: Int, y: Int }

fn to_str(p: Point) -> Str => p {
    return "(${p.x}, ${p.y})"
}

println("at ${point}")     // uses the `to_str` above
```

Without a text form, the compiler says so rather than letting the backend fail.
The standard library renders a list this way (`"${List(1, 2, 3)}"` gives
`[1, 2, 3]`), and a `Mut Str` needs nothing special, since it drops its `Mut`
first.

[`println`](../../lib/std/core/console.sv#fn-println) takes such a value
directly: `println(point)` prints what `to_str(point)` answers, found the same
way, so it says what `println("${point}")` does. A type with no text form is
an error at the call.

A union is interpolated by the same call, `to_str(u)`, so it needs a `to_str`
that takes it whole. Nothing makes one up from the arms: a named union declares
its text (`fn Json.to_str`), or `: ToStr<self> by auto/` writes the one that prints
the arm the value holds, by that arm's own `to_str`:

```salvo
type IntOrStr = Int | Str : ToStr<self> by auto/

fn show(u: IntOrStr) [Console] {
    println("${u}")      // `3`, or the text itself
    println(u)           // the same
}
```

std's `Result<T, E>` has a generic `to_str`, so `"${r}"` prints the arm a result holds. A union with no
`to_str` of its own (a union instance holding a free union, or a union of yours that declares none) is
printed per arm by carving the call
([a call over a union's arms](Unions.md#calling-a-function-with-a-union)):
`"${to_str(r) over *}"`, `println(r) over *`. A union nested in a type
(`"${xs}"` with `xs: List<Int | Str>`) needs the union's own `to_str`, since a
nested union cannot be carved with `over`. A **mixed** value, `Str in (xs |
None)` (a view on one path and owned on the other, as `get(xs, i) ?:
label(i)` makes), is no union: it prints as the `Str` it is. A value that may be `None` is refused in an interpolation, and
`println` of one finds nothing for its `None` arm: narrow it first, or default
it with `?:`.

**An interpolation may hold a string literal**, and that literal may
interpolate in turn: `"${name ?: "unknown"}"` is an ordinary thing to write,
and the inner quotes belong to the inner literal. Escapes work inside it as
anywhere else.

### A type's text form

**A type's `to_str` lives in the type's own file.** `to_str` is what
interpolation calls, so a `to_str(p: Point)` may be declared only in the file
that declares `Point`. Anywhere else it is an error where it is written, used
or not, and the same goes for a catch-all `to_str<T>(x: T)`, which would be
every type's at once. Another rendering is a function with another name, passed
where it is wanted (`to_str = as_hex`). The rule is the same for every
operator; [Comparison, equality and hashing](Comparison-and-Hashing.md#one-per-type-where-an-operator-is-declared)
has it whole.

**A struct can get a generated `to_str`.** `: ToStr<self> by auto/` writes a
`to_str` that renders the struct in the shape its literal has, identical on
both backends:

```salvo
struct Person : ToStr<self> by auto/ { name: Str, age: Int }
println("${Person {name: "ann", age: 3}}")    // Person { name: ann, age: 3 }
```

Each field is interpolated in turn, so a nested struct renders with its own
`to_str`, and needs one, or the error lands on that field. A `to_str` written
by hand is the other way in. The format is the language's own on purpose:
leaving it to each target would print different text on the JVM than in Rust.
How `by auto/` works is [Compile-time functions](Compile-Time-Functions.md).

**Declaring the obligation is optional.** A type may say
[`: ToStr<self>`](../../lib/std/core/basic.sv#fns-tostr) without `by auto/`.
That does not change how interpolation works: it checks at the declaration that
a matching `to_str` exists, so a missing one surfaces where the type is
defined rather than where it is printed.

### Reading a value back out of text

[`from_str`](../../lib/std/core/string.sv#fn-from_str) is the dual of `to_str`.
It returns `None` for text that does not spell a value, and it is overloaded by
its return type ([Functions](Functions.md#return-types-across-namespaces)), so the
type the result goes to chooses the reader:

```salvo
let port: Int? = from_str("8080")       // 8080
let ratio: Double? = from_str("2.5e-1") // 0.25
let on: Bool? = from_str("yes")         // None: only `true` and `false`
```

`std/core/string` has it for `Str`, `Int`, `Long`, `Double` and `Bool`, and
under the names `parse_int`, `parse_long`, `parse_double` and `parse_bool`.
They accept the same text on every backend: an optional sign, digits, and for a
`Double` a fraction and an exponent. Whitespace, `NaN`, `inf`, hex and type
suffixes are refused everywhere, rather than accepted by whichever host happens
to. A generic function that needs a reader asks for `?FromStr<T>`.

## Tuples

Salvo has algebraic data types in the form of tuples (for AND) and unions (for
OR). The tuple of the types `A`, `B` and `C` is written `(A, B, C)`; the union
of them, described next, is `A | B | C`. A tuple can be destructured:

```salvo
// The type of `a` is Str
// The type of `b` is Int
// The type of `c` is Bool
let (a, b, c) = ("String", -1, true)
```

A pattern has to match what it destructures: the value must be a tuple, and a
tuple of exactly that many elements. `let (a, b) = 7` and
`let (a, b) = (1, 2, 3)` are both errors that say which. An element may be a
pattern of its own, a tuple or a struct, and `_` skips one:
`let ((a, _), c) = ((1, 2), 3)`; a struct pattern's field nests the same
way ([Destructuring and spreading](#destructuring-and-spreading)). A loop
binding is a pattern too, any pattern a `let` takes, checked against the
element type:

```salvo
for (name, score) in iter(rows) {
    println("${name}: ${score}")
}
```

A single element can also be read by its position, written like a field with
the index in place of the name:

```salvo
let point: (Int, Int) = (3, 4)
let x = point.0             // Int
let y = point.1             // Int

// Nesting reads left to right, so `.0.1` is "element 1 of element 0".
let nested: ((Int, Int), Str) = ((3, 4), "label")
let inner_y = nested.0.1    // Int
```

Positions are counted from zero, and an index that the tuple does not have is
a compile-time error: unlike an array subscript, the position is part of the
program text rather than a value computed at run time.

Tuple elements are read-only. Qualifiers never apply to a tuple, so no tuple
value can be `Mut`, and there is nothing to assign through. Build a new tuple
instead.

## Unions

A union `A | B | C` holds a value of exactly one of its *arms*: `Int?` is
`Int | None`, and `type Shape = Circle | Rect` names a union of two structs.
Unions are tested with `is`, which narrows, and taken apart with `when`,
which checks that every arm is handled:

```salvo
type StrOrInt = Str | Int

fn func() -> StrOrInt { return 1 }

fn demo() {
    let string_or_number: StrOrInt = func()
    if string_or_number is Str s {
        // `string_or_number` is a `StrOrInt` in its `Str` arm in this block, and `s` is the `Str`
    }
}
```

[Unions](Unions.md) is their page: testing arms (a call as the subject,
several arms at once), named unions and the functions declared on them,
calling a function with a union and carving it with `over`, comparing
and hashing unions, and unions of literals (`"north" | "south"`) with the
open arm `Other`. An arm can declare its own fields in place
(`type E = Eof | Bad { pos: Int, message: Str }`).

## Structs

Data types can be combined into structs, which are like Kotlin classes whose
fields are all public and which have no methods:

```salvo
struct Person {
    name: Str,
    age: Int, // trailing comma is allowed but not required
}
```

A struct is instantiated by naming it and giving each field:

```salvo
let person: Person = Person {name: "Roland", age: 36}
```

When the type of a struct is known, the type name can be dropped from the
literal:

```salvo
let person: Person = {name: "Roland", age: 36}
```

A field whose value is a variable of the same name can be written by the name
alone, the inverse of destructuring (below). The type name is required for
this, since a bare `{ name }` is a block whose value is `name`
([Control flow](Control-Flow.md#blocks)):

```salvo
let name = "Roland"
let age = 36
let person = Person {name, age}     // Person {name: name, age: age}
```

### Functions about a struct

A struct's body is its fields. A function about a struct is written at the top
level with the struct's name as its head, in the module that declares the struct:

```salvo
struct Person {
    name: Str,
    age: Int
}

fn Person.label(p: Person) [] -> Str {
    return "${p.name} (${p.age})"
}

fn demo(p: Person) [] -> Str {
    return p.label() + Person.label(p)   // by dot notation, or by its full name
}
```

The function is an ordinary one: it overloads, ranks and is called as any
function is, and it comes with the struct when the struct is imported
([Names and modules](Names-and-Modules.md#namespaces)).


### Default field values

By default, every field of a struct must be given. To make one optional, give
it a default value:

```salvo
struct Person {
    name: Str,
    surname: Str | None = None, // surname is optional and nullable (see below)
    age: Int
}
```

Function parameters can give a default the same way; see
[Default parameter values](Functions.md#default-parameter-values).

A default must have the field's type. The one thing it may lack is a predicate
qualifier with constant arguments, such as
[`InRange(1, 65535)`](../../lib/std/core/range.sv#qualifier-inrange)
([Qualifiers](Qualifiers.md)): `port: InRange(1, 65535) Int = 8080` is
accepted, and the claim is tested each time the default is used, so a default
that does not satisfy it stops the program at that literal with a message
naming the field. Parameter defaults and a handler's state initialisers follow
the same rule.

### Destructuring and spreading

A struct can be destructured. When the variable has the same name as the
field, the field is mentioned alone; otherwise write `field: variable_name`:

```salvo
// `name` is type `Str`
// `their_age` is type `Int`
let {name, age: their_age} = person
```

Any pattern may follow a field's `:`, so a field holding a struct or a tuple
is destructured in place, and a tuple element may be a struct pattern in
turn:

```salvo
struct Point { x: Int, y: Int }
struct Segment { from: Point, to: Point, label: Str }

fn describe(seg: Segment, tagged: (Int, Point)) -> Str {
    // `x0` and `y1` are `Int`s; `to.x` and `from.y` are not bound
    let {from: {x: x0, y: _}, to: {y: y1}, label} = seg
    let (tag, {x, y}) = tagged
    return "${label} ${x0} ${y1} ${tag} ${x} ${y}"
}
```

The parts are owned as a flat destructuring owns them: from an owned value
they are moved out, from a borrowed one they are views of it, and a linear
part bound to `_` is an error at any depth, as it is at the top.

Each field named must be one the struct declares, and a field may be skipped
by binding it to `_` or by not naming it. A generic struct's fields have its
type arguments: walking a `Map<Str, Int>`'s entries,
`for {key, value: age} in ages` binds the key, a `Str in _` (a view of the
map's key), and an `Int` age.

A destructured field is a value read out of the struct: writing to the local
afterwards changes the local, not the struct. To work on the fields
themselves without spelling the struct at every use, name them with an
`alias`: after `alias { pos } = cursor`, `++pos` steps `cursor.pos`
([Control flow](Control-Flow.md#aliases)).

A struct can be built from another with the spread operator `...`, which
re-uses the other's values and overrides the ones written after it:

```salvo
let person = Person {name: "Roland", age: 36}

// `person2` has the same name, but a different surname and age
let person2 = Person {...person, surname: "Elliott", age: 25}
```

Spreading a variable consumes it, since its fields now live in the new struct,
so `person` can no longer be used after building `person2`. Spread
`copy(person)` instead to keep both (see
[Deductions and ownership](Deductions-and-Ownership.md) for the full rules).

### Recursive structs

A struct may refer to itself when every path from it back to itself goes through
an optional (`T?`): the chain can end in `None`, so a value is finite.

```salvo
struct Link {
    value: Int,
    next: Link?      // a chain ends in None
}

let chain = Link { value: 1, next: Link { value: 2, next: None } }
```

A binary tree is two optionals, and a pair of structs may refer to each other
as long as one of the references on the way round is optional:

```salvo
struct Tree {
    key: Int,
    left: Tree?,
    right: Tree?
}

struct Dir { name: Str, parent: File? }
struct File { name: Str, dir: Dir }
```

An optional written as a union with `None` (`Link | None`), or through an alias
of one (`type Rest = Link | None`), is the same optional. The payload must be
one type: an optional of a union with several value arms
(`type Tail = Link | Int`, then `next: Tail?`) is not an indirection.

A struct may not **contain itself** any other way: directly, or through
a non-optional field or a union arm, a value of it would be infinitely large, so
the declaration is an error naming the field that closes the cycle. One
non-optional path back is enough to refuse it, whatever other fields do.

```salvo
struct Node {
    value: Int,
    next: Node       // error: `Node` contains itself through field `next`
}
```

A container indirects too. A `List` holds any number of them, including none:

```salvo
struct Tree {
    value: Int,
    kids: List<Tree>     // fine, and so is `Array<Tree>`
}
```

Only edges that lay a value out *inline* count: a field of struct type, a
tuple element, a union arm, an alias expansion, and a type argument that a
generic struct stores inline (`Wrapper<Looped>` where `Wrapper<T>` has a
`value: T`). An optional of one payload, a `List`, `Set`, `Map`, array,
function type or `proj` field already indirects, so recursion through one is
legal, including a mutually recursive pair (`Dir` holding `List<File>` and
`File` holding `List<Dir>`).

Equality, hashing and printing of a recursive struct visit one node per call,
so a chain of 10^5 or more nodes needs a stack that deep in a function that
walks it recursively. Dropping a chain on the Rust backend does not: it releases
the nodes in a loop.

## Optional values: `T?`

Salvo has no null value. A value that may be missing is an
[Option](../../lib/std/core/option.sv#type-option), the union
`Option<T>(s) = Some (T in s) ?| None` std declares, and `T?` is how it is
written: `Str?` is `Option<Str>`, a `Str` or `None`. A value of the payload lifts into `Some` by
itself, so `Some` is written only where lifting cannot decide:

```salvo
let person: Person = Person {name: "Roland", age: 36}

// Type of `surname` is `Option<Str>`, written `Str?`
let surname: Str? = person.surname
let shown: Str? = "Roland"      // `Some "Roland"`
```

Any union with `None` among its arms is an `Option` of the rest: `A | B | None`
is `(A | B)?`, and the set `A | B` names its union as any written set does.
A join with `None` is an `Option` too (`if c { 1 } else { None }` is an `Int?`),
and a join with an optional reuses it: `if c { a } else { None }` with `a: Int?`
is `Int?`, not `Int??`.

The root `s` is the payload's: an element of a list `names` that may be
missing, `(Str in names)?`, may also be written `Option<Str>(names)`, and
without a root the payload is a value of its own:

```salvo
fn first_name(names: List<Str>) -> Option<Str>(names) {
    return get(names, 0)        // the same type as `(Str in names)?`
}
```

`Some` is the name of the arm that holds the value, used to build one where
lifting cannot decide (`Some None`) and to test for it (`x is Some`). `None` is
`Option`'s other arm where an optional is expected, and the value of a function
that returns nothing elsewhere: `Ok None` into a `Result<None, Str>` holds that
value, `Some None` into an `Int??` holds the inner `None`. A plain value
passed where one overload takes an optional and another a union (`f(1)` with
`f(Int?)` and `f(Number)`) reaches each by a conversion, and the call is
ambiguous; an overload on the payload itself (`f(Int)`) still wins over
`f(Int?)`.

Optionals nest: `Int??` is an `Option<Option<Int>>`, whose values are `None`,
`Some None` and `Some (Some 3)`. Looking up an `Int?` stored in a list answers
one, so "no element" and "an element that is `None`" stay apart; `flat` turns
an `Int??` into an `Int?` when the difference does not matter
([Lifting, widening and joining](Unions.md#lifting-widening-and-joining-inside-one-union) has the details).

Such a value is called _nullable_, because the syntax resembles nullability in
Kotlin, and it is checked the same way as in Kotlin:

```salvo
// `Str?` is a union, so the normal union checks apply, and a check of the
// value reaches through `Some`: the binder `s` is the `Str`.
if (person.surname is Str s) {
    println("Surname is ${s}") // String interpolation like in Kotlin
}
```

Everything on this page about unions applies to optionals. On top of that,
Salvo has Kotlin's operators for them: `?:` for a default or an early exit,
`?.` to reach through, and `?>` to pipe through. Each of them works on any
union, not only on optionals, by treating **every arm but the `?|`-marked ones** as "the
value" and the marked arms as what is left: `None` for an optional, whose
declaration marks it (`Some T ?| None`), and the arms a union you declare marks
with `?|` (`type Either<T, E> = Good T ?| Bad E`, [The `?|` arms](Unions.md#the--arms)). A union
that marks no arm (a `Number`, a written `Good Int | Bad Str`) has nothing to pick: `x ?: 0` on one is `arm-marked:none`,
and the way out is a `when` or a `?|` in the declaration.

```salvo
fn greet(p: Person) -> Str {
    let nick: Str = p.nickname ?: "friend"
    return "hello ${nick}"
}
```

### Narrowing a place

Narrowing works for any chain of fields and tuple positions out of a variable
(`a.b.0.c`). The fact is dropped as soon as anything could have changed the
value: an assignment to that place or to one containing it, a reassignment of
the variable, or a call that takes it as `Mut`. Array elements do not narrow,
since `numbers[i]` cannot be told apart from `numbers[j]`, so for those, bind
the checked value with `is Str name` as shown for unions above.

Narrowing changes what a place is known to hold, not where it is: writing a
narrowed variable writes the variable. After `if count is Int n { count = n + 1 }`,
`count` holds the stepped value, below the branch as well as in it. A binder of a
scalar arm (`is Int n`) is a copy, so writing `n` leaves `count` as it was, and
the variable is assigned instead; a binder of a struct arm is a projection of the
payload, and writing it writes the payload in place
([Unions](Unions.md#narrowing-a-named-union-to-a-subset)).

```salvo
fn start() [] -> Int? {
    return 12
}

fn main() [use] -> None {
    use StdConsole()
    let count = start()
    if count is Int c {
        count = c + 1
    }
    println("${count ?: 0}")        // 13
    if count is Int n {
        n = n * 2
        println("${n}")             // 26
    }
    println("${count ?: 0}")        // still 13
}
```

### Guards

A narrowing also survives a **guard**: when every branch of an `if` leaves the
block (by `return`, `break`, `continue`, or a call that never comes back),
what follows is on the else-path, so it reads with the remaining arms.

```salvo
type StrOrInt = Str | Int

fn size_of(s: StrOrInt) -> Int {
    if s is Int {
        return 0                // the only way out for an `Int`
    }
    let Str text = s            // `s` is a `StrOrInt.Str` here
    return size(text)
}
```

An `elif` chain accumulates the same way, so two exiting branches leave the
third arm. More generally, what follows an `if` or a `when` is on one of the
paths that fall through, so a place every one of them narrows reads below as
the union of what they narrow it to. When only the first branch falls through,
that is its test:

```salvo
if x is Point {
    log("a point")
} else {
    return
}
let Point p = x                 // `x` is known to hold its `Point` arm here
draw(p)
```

After a `when`, the subject is one of the arms whose branches fall through. A
place some path does not narrow is not narrowed below, and when no branch
leaves, the paths cover every case and nothing changes.

The same holds of a narrowing made *inside* a branch, or inside a loop: below
the `if`, `when` or loop, a variable is what it is on every path that reaches
there, and a path that left does not count. A narrowing only one path made
does not survive, and where two paths narrowed a union to different arms, the
variable is the union of the two, in the declared union's order:

```salvo
type Wide = Int | Str | Bool

fn f(x: Wide, c: Bool) -> None {
    let v = x
    if c {
        if v !is Int {
            return
        }
        // `v` is a `Wide.Int` here
    }
    // `v` is a `Wide` here: when `c` is false, nothing tested it
    if c {
        if v !is Bool { return }
    } else {
        if v !is Int { return }
    }
    // `v` is a `Wide.(Int | Bool)` here
}
```

A loop may run no times, so what its body proves does not hold after it, and
its body is checked in what holds both on entry and when it comes round again.
A loop's `else` runs only when the loop did not, so what it proves holds after
the loop only where the loop that ran proves it too.

### The negative test: `!is`

A guard usually wants the *negative* test, and that is `!is`:

```salvo
fn describe(s: Str?) -> Str => !s {
    if s !is Str {
        return "nothing"
    }
    let Some text = s           // `s` is the arm `Some` here; `text` is its `Str`
    return text
}
```

`x !is Q` is exactly `!(x is Q)`, the same check spelled the way a guard reads,
so it works wherever an `is` does, `&&`/`||` and `when` heads included. It
binds nothing: a failed test tells you nothing about the value on the branch it
guards, so there is nothing to name.

### Defaults and early exits: `?:`

`?:` **keeps every arm but the marked ones**. When the subject holds an arm its union does
not mark `?|`, the value is that arm's payload (where it keeps one arm; the subset of the kept arms, where
it keeps several); otherwise the right side runs. Where the arm is wanted instead, the payload lifts
back into it as any value does.
On an optional, `?:` keeps every value arm, as in `greet` above. It is the safe counterpart of
Rust's `unwrap`: a path instead of a panic.

The right side is an ordinary expression, so it can also *leave*, which is the
shape that removes the most code:

```salvo
fn shout(p: Person) -> Str? {
    let nick: Str = p.nickname ?: return None
    return "${nick}!"
}
```

A right side that leaves contributes nothing to the type, so `nick` above is a
plain `Str`.

The pick elides the arms its union **marks with `?|`**: `Option` marks `None`, and a
`Result<Int, Str>` marks its `Err` arm. A union that marks none has nothing to elide, and a
pick on one is an error (`arm-marked:none`):

```salvo
fn twice(text: Str) -> Result<Int, Str> {
    let n = parse(text) ?: return _   // keep Ok's Int, elide Err Str
    return Ok(n * 2)
}
```

`_` is **what the elided arm holds**: its payload, or the subset of the elided arms when there are several. In
`?: return _` on a `Result<Int, Str>`, `_` is the `Str` the `Err` held, so the right side can hand it to
something that expects an error (a function returning a `Result<_, Str>` lifts it back into `Err`). That is the one place the placeholder is
needed, and it reads only inside a pick's right-hand side.

An optional of a named union is an `Option` of that union: with `type Json =
Num Float | Text Str | Null`, a `Json?` is `Option<Json>`, its `None` is
not `Json.Null`, and `j ?: Json.Null` is a `Json`. A check of an arm reaches
through `Some`: `x is Int` on a `Number?` leaves `x` narrowed to `Number`'s `Int` arm, and
`x !is None` leaves it the `Some` arm of a `Number`, which `is Some n` reads as a `Number`.

A pick is a `when` underneath: `s ?: rhs` means "when `s` is any arm its union does not
mark with `?|`, a copy (or a move) of what that arm holds, as a `let` takes it; otherwise `rhs`, with `_` as the
marked arms". Everything a `when` does follows:
narrowing, the checks on what each path moves, and the code a backend writes.

A pick whose right side leaves also **narrows its subject** below, because the
subject must have been one of the kept arms for the code to be running:

```salvo
let v: Str = t ?: return        // `t` is a `Str` from here on (`t` is an optional)
let n: Int = r ?: return        // `n` is the `Ok` payload; `r` is a `Result.Ok Int` from here on, the kept arm
```

A right side that yields a value narrows nothing, since that is the path where
the subject was not picked.

The rest of the rules:

* The subject is evaluated once, so it can be a call.
* A pick on a subject with only **one** arm, so that the right side is
  unreachable, is an error: the same dead-scaffolding refusal a throw-free
  `try` gets.
* **Widening is allowed**: a right side whose type is outside the subject's
  arms joins into the result, so `n ?: "none"` on an `Int?` is an `Int | Str`.
* The operator works on any union: on `Str | Int | None` it keeps
  `Str | Int`, and `_` is the `None`; on `Str | Int | Bool` it keeps
  `Str | Int`, and `_` is the `Bool` that arm held.
* It binds looser than every operator but the pipe, `||` and `&&`
  included, unlike Kotlin's `?:` (which is tighter than comparison): its
  right side is a whole expression, so `count ?: 0 > 3` reads as
  `count ?: (0 > 3)` and `ok && done ?: false` as `(ok && done) ?: false`;
  write `(count ?: 0) > 3` to compare the pick
  ([Precedence](Control-Flow.md#precedence)). It is **left-associative**, so
  `a ?: b ?: 0` is `(a ?: b) ?: 0`, each pick handling the arm the one before
  it elided.

`?:` may start a continuation line, so a long chain can wrap; the newline
brackets everything before it on the left:

```salvo
let value = read_value()
    ?: fallback()
    ?: default()
```

### Values the compiler cannot prove

To get a non-null value out when the compiler cannot prove it is there (the
equivalent of Rust's `unwrap`), give `?:` a right side that stops the program:

```salvo
let person: Person = Person {name: "Roland", surname: "Elliott", age: 36}

// Haven't done an explicit check, but we know `surname` is `Str` because we just constructed it
println("Surname is ${person.surname ?: unreachable!()}")
```

### Reaching through: `?.`

The safe-navigation operator `?.` reaches through **every arm of a union but
the marked ones**: `a?.b` performs `.b` on those arms and replaces them with the
result, passing the marked arms through. For a `T?` that is the familiar reading:
`a?.b` is `None` when `a` is, and otherwise `a.b` lifted back into an
optional. `a?.m(args)` is the dot call `a.m(args)` on the kept arms: a member
if they have one, otherwise a function taking them first (see
[dot calls](Functions.md#dot-calls)).

When it keeps several arms, the link applies to them **as one value**, their
union, exactly as a `.field` or a dot call on that union would: a call to a
function whose parameter takes the union, such as `fn size(v: A | B) -> Int`
(or a generic `T`, or a named union's own function when the kept arms are that
union), makes `(A | B | None)?.size()` an `Int?`.

The link is **never applied to each kept arm on its own**. With only `f(a: A)
-> Int` and `f(b: B) -> Str`, `ab?.f()` over an `A | B | None` is refused, as
`f(ab)` on an `A | B` is, and so is `ab?.x`, since a union has no fields; the
refusal asks for narrowing, and a link cannot carry `over`. Write the `when`,
or a function over the union:

```salvo
struct A { x: Int }
struct B { x: Str }

fn f(v: A | B) -> Int | Str {
    return when v {
        is A a { a.x }
        is B b { b.x.copy() }
    }
}

fn both(ab: A | B | None) -> Int | Str | None {
    let short = ab?.f()          // `f` takes the kept arms whole
    let long = when ab {
        is A a { a.x }
        is B b { b.x.copy() }
        is None { None }
    }
    return short ?: long
}

type AOrB = A | B
type IntOrStr = Int | Str
```

The results join with `None`, and the marked arm passes through. A chain
composes: `ab?.f()?.g()` keeps the first link's result but its marked arm
(`Int | Str` above), and `g` takes it whole too. A function over a larger union
than the kept arms (`fn wider(v: A | B | C)` for `ab?.wider()`) is not the kept
union whole: the link is refused as a widening, and a link cannot write `::`,
so narrow first. A plain `.` on a union value, and `?>`, apply to the union as
one value the same way.

`?.` guards **one** link, so a chain spells every hop:
`notice.metadata.last_updated?.nanos` is a plain read of a non-optional
`last_updated`, while `o?.inner?.nanos` guards both. It pairs with `?:` for a
default (`last_updated?.nanos ?: -1L`), the two staying separate operators.
Like a pick, it is a `when` underneath: the receiver is evaluated once, so any
expression may stand before the `?.`, a call link included
(`find(id)?.label()`).

### Piping through: `?>`

To feed the kept arms through an arbitrary expression the same way, the
null-safe pipe `?>` is the pipe analogue of `?.`: `number ?> to_str(_)` runs
`to_str` with `_` bound to the kept value and replaces those arms with the
result, passing the marked arms through. See
[Operators and the pipe](Control-Flow.md#operators-and-the-pipe).

### Comparing with `==`

An optional (or any union) may also be compared with `==` and `!=` against a
value whose type matches one of its arms: `x == -1L` on a `Long?` asks "is `x`
present and equal to -1", with `None`, or any other arm, comparing unequal. The
value's type picks the arm, so this works for any union, not just optionals.
It is `==` and `!=` only: `x < 1L` is the call `cmp(x, 1L)`, which std does
not declare for a `Long?`, so ordering needs the value narrowed first.
