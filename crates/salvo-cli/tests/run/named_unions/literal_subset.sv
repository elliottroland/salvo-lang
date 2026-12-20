// [literal-subset] [literal-qualified] A union of literals is a subset of its base type: the run-time
// value is the base value on both backends, a bare literal fits any union listing it with no `::`,
// and `Method."GET"` has the type of the union that names it.

//--- a_named_literal_union_is_its_base_value
type Direction = "north" | "south" | "east" | "west"

fn arrow(d: Direction) -> Str {
    return when d {
        is "north" { "up" }
        is "south" { "down" }
        is "east" { "right" }
        is "west" { "left" }
    }
}

fn name_of(s: Str) -> Str {
    return "<${s}>"
}

fn main() [use] -> None {
    use StdConsole()
    println(arrow("north"))
    let d: Direction = "west"
    println(arrow(d))
    println(name_of(d))
    println(arrow(Direction."south"))
    let s = "east"
    if s is "east" | "south" {
        println(arrow(s))
    }
}
//= stdout
//= up
//= left
//= <west>
//= down
//= right

//--- a_qualified_literal_picks_the_overload
type Method = "GET" | "POST"
type Verb = "GET" | "PUT"

fn Method.describe(m: Method) -> Str {
    return "method ${m}"
}

fn Verb.describe(v: Verb) -> Str {
    return "verb ${v}"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(Method."GET"))
    println(describe(Verb."GET"))
    println(describe("POST"))
    println(describe("PUT"))
    let m: Method = Method."POST"
    println(describe(m))
}
//= stdout
//= method GET
//= verb GET
//= method POST
//= verb PUT
//= method POST

//--- a_literal_argument_enters_a_mixed_unions_literal_arm
type Mixed = "x" | "y" | Fst Int | Snd Int

fn name(m: Mixed) -> Str => !m {
    return when m {
        is Fst m_fst { "fst ${m_fst}" }
        is Snd m_snd { "snd ${m_snd}" }
        is "x" { "x" }
        is "y" { "y" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(name("y"))
    println(name(Mixed."x"))
    println(name(Mixed.Fst 2))
    let k: Mixed = Mixed."y"
    println(name(k))
}
//= stdout
//= y
//= x
//= fst 2
//= y

//--- an_integer_literal_union
type Level = 1 | 2 | 3

fn show(l: Level) -> Str {
    return when l {
        is 1 { "low" }
        is 2 { "mid" }
        is 3 { "high" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(show(2))
    println(show(Level.3))
}
//= stdout
//= mid
//= high

//--- a_qualified_literal_in_return_and_field_position
type Method = "GET" | "POST"
type Mixed = "x" | Fst Int
struct Request { method: Method, mixed: Mixed }

fn default_method() -> Method {
    return Method."GET"
}

fn default_mixed() -> Mixed {
    return Mixed."x"
}

fn kind(x: Mixed) -> Str => !x {
    return when x {
        is Fst { "fst" }
        is "x" { "x" }
    }
}

fn show(r: Request) -> Str => !r {
    return "${r.method} ${kind(r.mixed)}"
}

fn main() [use] -> None {
    use StdConsole()
    println(show(Request { method: default_method(), mixed: default_mixed() }))
    println(show(Request { method: Method."POST", mixed: Mixed.Fst 1 }))
}
//= stdout
//= GET x
//= POST fst

//--- a_part_of_one_literal_fits_its_base
type Level = "low" | "high" | Num Int

fn shout(s: Str) [] -> Str {
    return "${s}!"
}

fn describe(l: Level) [] -> Str {
    if l is "low" {
        return shout(l)
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe("low"))
    println(describe("high"))
    println(describe(Num 1))
}
//= stdout
//= low!
//= other
//= other
