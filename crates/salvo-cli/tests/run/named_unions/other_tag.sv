// [literal-other] `Other` is the tag of the open arm of a union of literals: the value is a plain
// string on both backends, a non-literal `Str` enters the union classified by its value, and
// `Other "C"` builds an unlisted value deliberately.

//--- a_plain_str_is_classified_by_value
type Region = "us-east-1" | "eu-west-1" | Other Str

fn city(r: Region) -> Str {
    return when r {
        is "us-east-1" { "Virginia" }
        is "eu-west-1" { "Dublin" }
        is Other { "somewhere else (${r})" }
    }
}

fn region(s: Str) -> Region => !s {
    return s
}

fn shout(s: Str) -> Str {
    return "${s}!"
}

fn main() [use] -> None {
    use StdConsole()
    let names = List<Str>("us-east-1", "ap-south-1")
    for n in names {
        println(city(copy(n)))
    }
    println(city(region("eu-west-1")))
    println(city(Other "mars-1"))
    let r: Region = "eu-west-1"
    println(shout(r))
    let o = Other "moon-2"
    println(city(o))
    println(r == "eu-west-1")
}
//= stdout
//= Virginia
//= somewhere else (ap-south-1)
//= Dublin
//= somewhere else (mars-1)
//= eu-west-1!
//= somewhere else (moon-2)
//= true

//--- the_open_arm_is_one_type_across_literal_unions
// Two unions of literals with an open arm over `Str`: `Other x` needs no union named, and a
// value of one enters the other classified there.
type Small = "a" | Other Str
type Wide = "a" | "b" | Other Str

fn wide(w: Wide) -> Int {
    return when w {
        is "a" { 1 }
        is "b" { 2 }
        is Other { 3 }
    }
}

fn small(b: Bool) -> Small {
    if b {
        return Other "b"
    }
    return Other "z"
}

fn main() [use] -> None {
    use StdConsole()
    let s = small(true)
    let w: Wide = s
    println(wide(w))
    let t: Wide = small(false)
    println(wide(t))
}
//= stdout
//= 2
//= 3

//--- is_other_first_does_not_take_the_listed_literals
type Code = "A" | "B" | Other Str

fn first(c: Code) -> Int {
    return when c {
        is Other { 3 }
        is "A" { 1 }
        is "B" { 2 }
    }
}

fn test_one(c: Code) -> Int {
    if c is Other {
        return 3
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    let s = "B"
    let t = "Q"
    println("${first("A")} ${first(s)} ${first(t)} ${first(Other "R")}")
    println("${test_one("A")} ${test_one(t)}")
    if t is "C" {
        println("unreachable")
    }
    let u = "C"
    if u is "C" {
        println("${first(u)}")
    }
}
//= stdout
//= 1 2 3 3
//= 0 3
//= 3

//--- an_exact_match_wins_between_a_base_and_its_open_union
// [fn-overload-exact] `f(Str)` and `f(Code)` both take a `Str` and a `Code`; each argument picks the
// function that takes its own type, and `g` alone still classifies a `Str`.
type Code = "A" | Other Str

fn Str.f(s: Str) -> Str { return "str ${s}" }
fn Code.f(c: Code) -> Str { return "code" }

fn g(c: Code) -> Str {
    return when c {
        is "A" { "A" }
        is Other { "other ${c}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let s: Str = "A"
    let c: Code = Other "B"
    println(f(s))
    println(f(c))
    println(g(s))
    println(g(c))
}
//= stdout
//= str A
//= code
//= A
//= other B

//--- an_open_arm_beside_another_arm_is_the_literals_variant
// [literal-other] `Other Str` joins the literals' run-time arm; `Code Int` is its own. A value is
// classified by what it holds, and reads back as the arm it entered.
type Reply = "ok" | "wait" | Other Str | Code Int

fn describe(r: Reply) -> Str {
    return when r {
        is "ok" { "ok" }
        is "wait" { "wait" }
        is Other r_other { "other ${r_other}" }
        is Code r_code { "code ${r_code}" }
    }
}

fn from_text(s: Str) -> Reply => !s {
    return s
}

fn main() [use] -> None {
    use StdConsole()
    println(describe("ok"))
    println(describe(Other "late"))
    println(describe(Code 7))
    println(describe(from_text("wait")))
    println(describe(from_text("never")))
    let r: Reply = "ok"
    println(describe(r))
}
//= stdout
//= ok
//= other late
//= code 7
//= wait
//= other never
//= ok

//--- an_open_arm_written_before_the_literals_is_their_variant
// The open arm is where it is written: before the literals it still joins their run-time arm.
type Reply = Other Str | "ok" | "wait" | Code Int

fn describe(r: Reply) -> Str {
    return when r {
        is "ok" { "ok" }
        is "wait" { "wait" }
        is Other r_other { "other ${r_other}" }
        is Code r_code { "code ${r_code}" }
    }
}

fn from_text(s: Str) -> Reply => !s {
    return s
}

fn main() [use] -> None {
    use StdConsole()
    println(describe("ok"))
    println(describe(Other "late"))
    println(describe(Code 7))
    println(describe(from_text("wait")))
    println(describe(from_text("never")))
}
//= stdout
//= ok
//= other late
//= code 7
//= wait
//= other never
