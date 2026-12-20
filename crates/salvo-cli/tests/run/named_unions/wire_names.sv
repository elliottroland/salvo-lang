// [union-wire] A union arm crosses the wire by name: a named union's tag, a free union's member
// (its qualified name), a message's send member. Both backends print the same bytes, and a name
// the union does not list fails the decode. An optional is a presence byte, so `Some None` and
// `None` stay apart however deep it nests.

//--- a_named_union_is_its_tag
import std/codec/

type Pet = Cat | Dog | Fish
struct Cat { lives: Int }
struct Dog { name: Str }
struct Fish { fins: Int }
struct Named { p: Pet }
struct Loose { who: Str, n: Int }

fn main() [use] {
    use StdConsole()
    let bytes = encode(Named { p: Dog { name: "d" } })
    println(to_hex(bytes))
    let back = decode<Named>(bytes)
    if back is None {
        println("lost")
    } elif back is Some back_some {
        let p = back_some.p
        println(when p {
            is Cat { "cat" }
            is Dog p_dog { "dog ${p_dog.name}" }
            is Fish { "fish" }
        })
    }
    let bird = decode<Named>(encode(Loose { who: "Bird", n: 1 }))
    println("bird is none: ${bird is None}")
}
//= stdout
//= 00000003446f670000000164
//= dog d
//= bird is none: true

//--- a_free_union_is_its_member_name
import std/codec/

struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Row { r: Outcome<Int, HttpError | ParseError> }
struct Fake { name: Str, at: Int }

fn show(r: Row) -> Str => r {
    let x = r.r
    if x is ParseError {
        return "parse ${x.at}"
    }
    if x is HttpError {
        return "http ${x.code}"
    }
    return "done"
}

fn main() [use] {
    use StdConsole()
    let bytes = encode(Row { r: Fail(ParseError { at: 1 }) })
    println(to_hex(bytes))
    let back = decode<Row>(bytes)
    println(if back is Some back_some { show(back_some) } else { "lost" })
    let ok = decode<Row>(encode(Row { r: Done 4 }))
    println(if ok is Some ok_some { show(ok_some) } else { "lost" })
    let fake = decode<Row>(encode(Fake { name: "Fail", at: 1 }))
    println("fake is none: ${fake is None}")
}
//= stdout
//= 000000044661696c0000001050617273654572726f72c2a76d61696e00000001
//= parse 1
//= done
//= fake is none: true

//--- an_optional_nests_by_presence
import std/codec/

struct Deep { a: Int??, b: Int??, c: Int?? }

fn level(x: Int??) -> Str => x {
    if x is Some None {
        return "some none"
    }
    if x is None {
        return "none"
    }
    return "some some"
}

fn main() [use] {
    use StdConsole()
    let none: Int?? = None
    let inner: Int? = None
    let some_none: Int?? = inner
    let three: Int?? = 3
    let d = Deep { a: none, b: some_none, c: three }
    let bytes = encode(d)
    println(to_hex(bytes))
    let back = decode<Deep>(bytes)
    if back is None {
        println("lost")
    } elif back is Some back_some {
        println("${level(back_some.a)} / ${level(back_some.b)} / ${level(back_some.c)}")
    }
}
//= stdout
//= 000100010100000003
//= none / some none / some some

//--- a_recursive_union_round_trips
// A union that holds itself has one codec, which asks for itself when it meets the arm.
import std/codec/

type Expr = Num Int | Neg Expr | Pos Expr
struct Box1 { e: Expr }

fn eval(e: Expr) -> Int => e {
    return when e {
        is Num e_num { e_num }
        is Neg e_neg { 0 - eval(e_neg) }
        is Pos e_pos { eval(e_pos) }
    }
}

fn main() [use] {
    use StdConsole()
    let b = Box1 { e: Neg Pos Neg Num 5 }
    let bytes = encode(b)
    println(to_hex(bytes))
    let back = decode<Box1>(bytes)
    if back is None {
        println("lost")
    } elif back is Some back_some {
        println(eval(back_some.e))
    }
}
//= stdout
//= 000000034e656700000003506f73000000034e6567000000034e756d00000005
//= 5

// [union-wire] [lit-subset] A literal-armed union crosses the wire by its run-time arm: a base's literals
// are one arm named by the base (`Str`), a joining open arm by its tag (`Other`); an optional is a
// presence byte. Both backends write the same bytes.
//--- a_literal_armed_union_is_its_runtime_arm
import std/codec/

type Mixed = "on" | "off" | Fst Int
type Reply = "ok" | Other Str | Code Long
struct Row { m: Mixed, r: Reply?, s: Mixed? }

fn show(m: Mixed) -> Str {
    return when m {
        is "on" { "on" }
        is "off" { "off" }
        is Fst m_fst { "fst ${m_fst}" }
    }
}

fn main() [use] {
    use StdConsole()
    let a = encode(Row { m: "off", r: Other "x", s: None })
    println(to_hex(a))
    let b = encode(Row { m: Mixed.Fst 2, r: None, s: "on" })
    println(to_hex(b))
    println(show(Row { m: Mixed.Fst 2, r: None, s: "on" }.m))
}
//= stdout
//= 00000003537472000000036f666601000000054f74686572000000017800
//= 0000000346737400000002000100000003537472000000026f6e
//= fst 2
//--- two_literal_armed_declarations_with_the_same_runtime_arms_stay_apart
import std/codec/

type Mixed = "on" | "off" | Fst Int
type Reply = "ok" | Other Str | Code Int
struct Row { m: Mixed, r: Reply? }

fn main() [use] {
    use StdConsole()
    let a = encode(Row { m: "off", r: Other "x" })
    println(to_hex(a))
    let b = encode(Row { m: Mixed.Fst 2, r: "ok" })
    println(to_hex(b))
}
//= stdout
//= 00000003537472000000036f666601000000054f746865720000000178
//= 000000034673740000000201000000054f74686572000000026f6b
