// [tag-ir] [tag-erasure] What a tag holds: nothing (several payload-less tags
// beside a type), or a union, which stays one arm of the union around it.

//--- payload_less_tags_beside_a_type

fn describe(p: Timeout | Cancelled | Int) -> Str {
    return when p {
        is Timeout { "timeout" }
        is Cancelled { "cancelled" }
        is Int { "number" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Timeout | Cancelled | Int = Timeout
    let b: Timeout | Cancelled | Int = Cancelled
    let c: Timeout | Cancelled | Int = 7
    println(describe(a))
    println(describe(b))
    println(describe(c))
}

type AnyTimeoutCancelledInt = Timeout | Cancelled | Int
//= stdout
//= timeout
//= cancelled
//= number

//--- a_payload_union_is_one_arm
type Verdict<T> = Bad T | Int

fn show(r: Bad (Str | Bool) | Int) -> Str {
    return when r {
        is Bad p { "bad ${p}" }
        is Int n { "int ${n}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Bad (Str | Bool) | Int = Bad "x"
    let b: Bad (Str | Bool) | Int = Bad true
    let c: Bad (Str | Bool) | Int = 3
    println(show(a))
    println(show(b))
    println(show(c))
}

type StrOrBool = Str | Bool : ToStr<self> by auto
//= stdout
//= bad x
//= bad true
//= int 3

//--- a_tag_over_a_none_payload_is_a_value
type Verdict<T> = Good T | Int

fn present(r: Good None | Int) -> Str {
    if r is Int { return "int" }
    return "good none"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Good None | Int = Good None
    let b: Good None | Int = 1
    println(present(a))
    println(present(b))
}
//= stdout
//= good none
//= int

//--- a_payload_union_beside_none_and_inside_an_optional
type Verdict<T> = Bad T

fn a(r: Bad (Str | Bool) | Int | None) -> Str {
    if r is None { return "none" }
    return when r {
        is Bad { "bad" }
        is Int { "int" }
    }
}

fn b(r: (Bad (Str | Bool))?) -> Str {
    if r is None { return "none" }
    return "some"
}

fn main() [use] -> None {
    use StdConsole()
    let x: Bad (Str | Bool) | Int | None = Bad "s"
    println(a(x))
    println(a(None))
    println(a(3))
    let y: (Bad (Str | Bool))? = Bad true
    println(b(y))
    println(b(None))
}

type StrOrBool = Str | Bool
type BadOrInt = Bad (Str | Bool) | Int
//= stdout
//= bad
//= none
//= int
//= some
//= none

//--- two_tags_over_one_payload_union_are_two_arms
type Verdict<T> = Good T | Bad T

fn c(r: Good (Int | Str) | Bad (Int | Str)) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let z: Good (Int | Str) | Bad (Int | Str) = Bad "q"
    println(c(z))
    println(c(Good 4))
}

type IntOrStr = Int | Str
//= stdout
//= bad
//= good

//--- a_tag_over_an_optional_payload_is_no_optional
// [tag-optional-payload] `Held Int?` is the tag over `Int?`: `Held None` is a value of the
// union, not its absence.
type Slot = Held Int? | Empty

fn show(s: Slot) [] -> Str => s {
    return when s {
        is Held {
            let v: Int? = s
            "held ${v ?: -1}"
        }
        is Empty { "empty" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    println(show(Held n))
    println(show(Held 3))
    println(show(Empty))
}
//= stdout
//= held -1
//= held 3
//= empty
