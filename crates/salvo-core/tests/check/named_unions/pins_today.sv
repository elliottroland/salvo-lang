// Pins of what unions do **today**, where the named-unions design changes it
// (NAMED_UNIONS_BUILD.md, package N0a). Each program records one outcome the
// build flips; the package that flips it rewrites the program and says so
// in its commit. Nothing here is a design statement.

//--- a_int_long_beside_number
// (a) `Int | Long` is a subset of std's `Number` [union-ceiling]: it widens to
// `Number` by itself [union-widen], and a `::` there is a legal no-op.
fn show(n: Number) [] -> Int => n { return 1 }

fn widens_by_itself(x: Int | Long) [] -> Int => x {
    //~ type[Int | Long]
    type?(x)
    return show(x)
}

fn with_the_conversion(x: Int | Long) [] -> Int => x {
    return show(x ::)
}

//--- b_written_set_beside_two_unions
// (b) rewritten by N7a: a written set with `None` is the `Option` of the set
// without it, which two declared unions hold, so it is ambiguous and one arm
// names the union (std's `RunActor | RunTask | None` at runtime.sv:787 is
// written `Work.RunActor | RunTask | None` for the same reason).
struct A { n: Int }
struct B { n: Int }
struct Got { n: Int }
struct Sleep { n: Int }
type Work = A | B
type WaitStep = Got | A | B | Sleep

//~ error[union-set:ambiguous]
fn ambiguous(x: A | B | None) [] -> Int => x {
    return 0
}

fn written(x: Work.A | B | None) [] -> Int => x {
    //~ type[Work?]
    type?(x)
    return 0
}

fn from_work(w: Work) [] -> Int => w {
    return written(w ::)
}


// (c) moved: a named union inside another is one arm from N5a (named_unions/nested.sv).

//--- d_nested_optionals_nest
// (d) rewritten by N7a: `Int??` is `Option<Option<Int>>` in the checker, and a
// generic `T?` bound to an optional `U?` gives `U??`. Code generation refuses
// both until the backends spell them (`option:nested-not-yet`).
fn nested_written(x: Int??) [] -> Int => x {
    //~ type[Int??]
    type?(x)
    return 0
}

fn some<T>(x: T) [] -> T? => !x {
    return x
}

fn nested_by_binding(v: Int?) [] -> Int => v {
    let _r = some(v)
    //~ type[Int??]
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
fn parse(s: Str) [] -> Result<Int, Str> => s {
    if s == "" {
        return Err("empty")
    }
    return Ok(1)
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
