// [when-union-head] A `when` head that lists `None` with other arms, `is Str
// | None`, takes `None` and every arm it lists: the IR test is
// `ArmTest::OrNone` over the other arms' test. Before it, the head lowered to
// a `None` test alone and a `Str` stopped at "unhandled union arm"
// (COMPLETED.md "Design record: unions and `over`", section 9, item 1). None of these reads the narrowed value
// inside the arm.
//
// Compile-and-run data ([test-run-data]).

//--- a head of a type and None
fn kind(x: Str | None | Int) -> Str {
    return when x {
        is Str | None { "sn" }
        is Int { "i" }
    }
}

fn main() [use] {
    use StdConsole()
    println(kind("a"))
    println(kind(None))
    println(kind(3))
}

type StrOrInt = Str | Int
//= stdout
//= sn
//= sn
//= i

//--- None listed first
fn kind(x: Str | None | Int) -> Str {
    return when x {
        is None | Str { "sn" }
        is Int { "i" }
    }
}

fn main() [use] {
    use StdConsole()
    println(kind("a"))
    println(kind(None))
    println(kind(3))
}

type StrOrInt = Str | Int
//= stdout
//= sn
//= sn
//= i

//--- a later arm and None
fn kind(x: Str | None | Int) -> Str {
    return when x {
        is Int | None { "in" }
        is Str { "s" }
    }
}

fn main() [use] {
    use StdConsole()
    println(kind("a"))
    println(kind(None))
    println(kind(3))
}

type StrOrInt = Str | Int
//= stdout
//= s
//= in
//= in

//--- three arms, two in the head
struct A {
    n: Int
}

fn kind(x: A | Str | None | Int) -> Str {
    return when x {
        is Str | None | Int { "sni" }
        is A { "a" }
    }
}

fn main() [use] {
    use StdConsole()
    println(kind("a"))
    println(kind(None))
    println(kind(3))
    println(kind(A { n: 1 }))
}

type AnyAStrInt = A | Str | Int
//= stdout
//= sni
//= sni
//= sni
//= a

//--- a literal arm and None
type Level = "debug" | "info" | Int

fn level(x: Level?) -> Str {
    return when x {
        is "debug" | None { "quiet" }
        is "info" { "info" }
        is Int { "n" }
    }
}

fn main() [use] {
    use StdConsole()
    println(level("debug"))
    println(level(None))
    println(level("info"))
    println(level(2))
}
//= stdout
//= quiet
//= quiet
//= info
//= n

//--- the same as an is expression
fn kind(x: Str | None | Int) -> Str {
    if x is Str | None {
        return "sn"
    }
    return "i"
}

fn listed(x: Str | None | Int) -> Bool {
    return x is None | Str
}

fn main() [use] {
    use StdConsole()
    println(kind("a"))
    println(kind(None))
    println(kind(3))
    println(to_str(listed("a")))
    println(to_str(listed(None)))
    println(to_str(listed(3)))
}

type StrOrInt = Str | Int
//= stdout
//= sn
//= sn
//= i
//= true
//= true
//= false
