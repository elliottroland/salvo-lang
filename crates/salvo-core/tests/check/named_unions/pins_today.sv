// Pins of what unions do **today**, where the named-unions design changes it
// (NAMED_UNIONS_BUILD.md, package N0a). Each program records one outcome the
// build flips; the package that flips it rewrites the program and says so
// in its commit. Nothing here is a design statement.

//--- a_int_long_beside_number
// (a) `Int | Long` is a structural union beside std's `Number`: it is not
// resolved to `Number`'s subset, and reaching `Number` needs `::`.
fn show(n: Number) [] -> Int => n { return 1 }

fn needs_the_conversion(x: Int | Long) [] -> Int => x {
    //~ type[Int | Long]
    type?(x)
    //~ error[type-widen:explicit]
    return show(x)
}

fn with_the_conversion(x: Int | Long) [] -> Int => x {
    return show(x ::)
}

//--- b_written_set_beside_two_unions
// (b) A written set that two declared unions hold is not ambiguous: sets are
// structural, nothing looks a ceiling up (std's `RunActor | RunTask | None`
// at runtime.sv:787 sits beside `Work` and `WaitStep` the same way).
struct A { n: Int }
struct B { n: Int }
struct Got { n: Int }
struct Sleep { n: Int }
type Work = A | B
type WaitStep = Got | A | B | Sleep

fn written(x: A | B | None) [] -> Int => x {
    //~ type[A | B | None]
    type?(x)
    return 0
}

fn from_work(w: Work) [] -> Int => w {
    return written(w ::)
}


//--- c_a_named_union_inside_another_is_spread
// (c) `Json | Str` has the arms of `Json` plus `Str`: a `when` names each
// flattened arm, and leaving one out is not exhaustive.
type Json = Int | Bool | Double
type Key = Json | Str

fn flat(k: Key) [] -> Int => k {
    //~ type[Int | Bool | Double | Str]
    type?(k)
    when k {
        is Int { return 1 }
        is Bool { return 2 }
        is Double { return 3 }
        is Str { return 4 }
    }
}

fn one_short(k: Key) [] -> Int => k {
    //~ error[when-exhaustive:missing-arms]
    when k {
        is Int { return 1 }
        is Bool { return 2 }
        is Str { return 4 }
    }
}

//--- d_nested_optionals_flatten
// (d) `Int??` is `Int?` (one `None`), and a generic `T?` bound to an optional
// `U?` gives `U?` again: "no element" and "an absent element" are one `None`.
fn flat_written(x: Int??) [] -> Int => x {
    //~ type[Int?]
    type?(x)
    return 0
}

fn some<T>(x: T) [] -> T? => !x {
    return x
}

fn flat_by_binding(v: Int?) [] -> Int => v {
    let _r = some(v)
    //~ type[Int?]
    type?(_r)
    return 0
}

fn flat_by_a_plain_binding() [] -> Int {
    let _r = some(3)
    //~ type[Int?]
    type?(_r)
    return 0
}

//--- e_throw_a_union_try_and_thrown
// (e) `Throw<Str | Int>` is a union message type, `try` yields `Ok T | Thrown
// M` over the union of the performed messages, and a written `Thrown` arm is
// a provenance qualifier on the message.
import std.throw

fn fails(n: Int) [Throw<Str | Int>] -> Int {
    if n > 1 {
        throw(n)
    }
    throw("none")
}

fn outcome() [] -> Int {
    let _o = try { fails(2) }
    //~ type[Ok Int | Thrown (Str | Int)]
    type?(_o)
    return 0
}

type StrOrInt = Str | Int

//--- f_literal_unions_with_other
// (f) `"A" | "B" | Other Str` is one `Str` arm at run time; a literal it does
// not list is refused by name and `other(s)` is the only way to the open arm.
type Letter = "A" | "B" | Other Str

fn by_letter(l: Letter) [] -> Int => l {
    when l {
        is "A" { return 1 }
        is "B" { return 2 }
        is Other { return 3 }
    }
}

fn letters(s: Str) [] -> Int => !s {
    //~ error[type-literal:not-listed]
    let _c: Letter = "C"
    return by_letter(other(s))
}

//--- i_ok_err_as_a_written_set
// (i) `Ok Int | Err Str` is a written set of provenance-qualified arms, not
// a declared `Result`; it has no ceiling to look up.
fn parse(s: Str) [] -> Ok Int | Err Str => s {
    if s == "" {
        return err("empty")
    }
    return ok(1)
}

fn describe(s: Str) [] -> Int => s {
    let r = parse(s)
    //~ type[Ok Int | Err Str]
    type?(r)
    when r {
        is Ok { return 1 }
        is Err { return 2 }
    }
}
