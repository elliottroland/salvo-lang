// [call-over] The positions of an `over` call are its operands whose type is a
// union, an optional, `Any` or a type variable, receiver first; any other
// operand is not carved. `Any` and a bare type variable are opaque: one arm,
// the value as it is, never tested, where only `*` or the type itself fits.

//--- positions
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn Nul.show(n: None) [] -> Str { return "none" }
fn show<T>(x: T) [] -> Str { return "generic" }
fn Json.text(j: Json) [] -> Str { return "json" }
fn Str.text(s: Str) [] -> Str { return "str" }
fn Int.pad(s: Int, n: Int) [] -> Str { return "int" }
fn Str.pad(s: Str, n: Int) [] -> Str { return "str" }
fn both<A, B>(a: A, b: B) [] -> Int { return 1 }

// The receiver of a dot call is the first position.
fn receiver(u: Json | Str) [] -> Str {
    return u.text() over Json | Str
}

// `2` is not a union, so it is not a position: one part fits.
fn skipped(u: Int | Str) [] -> Str {
    return pad(u, 2) over Int | Str
}

// A type variable is a position, opaque: `*` or its own type.
fn generic<T>(x: T) [] -> Str {
    let a = show(x) over *
    let b = show(x) over T
    return "${a}${b}"
}

// `T?` is a union of `T` and `None`, the `T` arm taken as it is.
fn optional<T>(x: T?) [] -> Str {
    return show(x) over T | None
}

// `Any` is opaque too.
fn any(x: Any) [] -> Str {
    return show(x) over Any
}

// An opaque position beside a union one: a part per position.
fn beside<T>(x: T, u: Json | Str) [] -> Int {
    return both(x, u) over (*, Json) | (T, Str)
}

// At an opaque position only `*` or its own type fits.
fn other<T>(x: T) [] -> Str {
    //~ error[call-over:no-such-arm]
    return show(x) over Int
}

// A single position, an optional.
fn single(s: Str?) [] -> Str {
    return show(s) over Str | None
}

// No position at all.
fn none_at_all(n: Int) [] -> Str {
    //~ error[call-over:no-subjects]
    return pad(n, 2) over Int
}

// An operand the checker could not type is not a position, and a call whose
// every operand is unknown says nothing more [type-unknown-lenient].
fn unknown() [] -> Str {
    //~ error[name-ident-resolve:unknown]
    return show(missing) over Json | Str
}

// An unknown operand is not counted, so a part per position says nothing of
// the count: the one mistake is the name.
fn unknown_beside(u: Json | Str) [] -> Int {
    //~ error[name-ident-resolve:unknown]
    return both(missing, u) over (Json, Str) | (Str, Json)
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str

//--- borrowed
// [when-proj-subject] A borrowed union is a position, carved as its union;
// each leaf reads its part borrowed.
struct A { x: Int }
struct B { x: Int }

fn A.see(a: A in ?r) [] -> Int => a { return a.x }
fn B.see(b: B in ?r) [] -> Int => b { return b.x }

fn lent(v: (A | B) in ?root) [] -> Int => v {
    return see(v) over A | B
}

type AOrB = A | B

//--- kind_bounded
// [comptime-bound] A comptime fn's `T is Struct` is never a union, so it is
// not a position: what is checked is the stamped body, at `P`.
struct P { x: Int }

fn f2<T>(x: T) [] -> Str { return "t" }

comptime fn shown<T is Struct>(t: T) [] -> Str {
    return [site]/f2(t) over *
}

//~ error[call-over:no-subjects]
fn shown(t: P) [] -> Str by shown
