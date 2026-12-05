// [op-elvis-last] [op-elvis] [op-safe-nav] [expr-safe-pipe] [when-lowered]
// `?:`, `?.` and `?>` keep every arm of their subject but the last (user
// decision 2026-11-13): `None` wherever it is written, the written last arm
// otherwise. Each operator over a `T?`, an `Ok | Err`, three arms with and
// without `None`, and a named union in an optional, with values in every
// arm, so both backends' switches are seen to agree with the checker.
//
// Compile-and-run data ([test-run-data]).

//--- the_pick_keeps_every_arm_but_the_last
fn show(v: Int | Str | Bool) [] -> Str {
    return when v {
        is Int { "int ${v}" }
        is Str { "str ${v}" }
        is Bool { "bool ${v}" }
    }
}

fn three(n: Int) [] -> Int | Str | None {
    if n == 0 {
        return None
    }
    if n == 1 {
        return "one"
    }
    return n
}

fn none_first(n: Int) [] -> None | Int | Str {
    if n == 0 {
        return None
    }
    if n == 1 {
        return "one"
    }
    return n
}

fn no_none(n: Int) [] -> Int | Str | Bool {
    if n == 0 {
        return false
    }
    if n == 1 {
        return "one"
    }
    return n
}

fn parse(n: Int) [] -> Ok Int | Err Str {
    if n < 0 {
        return err("negative")
    }
    return ok(n)
}

fn routed(n: Int) [] -> Str {
    let kept: Ok Int = parse(n) ?: return "failed: ${_}"
    return "ok ${kept}"
}

fn guarded(v: Int | Str | Bool) [] -> Str
=> !v {
    let _kept = v ?: return "elided ${_}"
    return when v {
        is Int { "kept int ${v}" }
        is Str { "kept str ${v}" }
    }
}

fn main() [use] {
    use StdConsole()
    let o: Int? = None
    println("${o ?: 7}")
    for k in range(0, 3) {
        let n = if k == 2 { 5 } else { k }
        println("three ${show(three(n) ?: false)}")
        println("none first ${show(none_first(n) ?: true)}")
        let d = no_none(n) ?: "dflt"
        println("no none ${show(d ::)}")
    }
    println(routed(3))
    println(routed(-1))
    println(guarded(2))
    println(guarded("s"))
    println(guarded(true))
}

type AnyIntStrBool = Int | Str | Bool
//= stdout
//= 7
//= three bool false
//= none first bool true
//= no none str dflt
//= three str one
//= none first str one
//= no none str one
//= three int 5
//= none first int 5
//= no none int 5
//= ok 3
//= failed: negative
//= kept int 2
//= kept str s
//= elided true

// `?.` and `?>` apply to the kept arms as one value and pass the last arm
// through: a call on several kept arms takes their union.
//--- safe_nav_and_safe_pipe_over_several_kept_arms
struct A {
    x: Int
}

struct B {
    x: Int
}

fn size(v: A | B) [] -> Int {
    return when v {
        is A { v.x }
        is B { v.x * 10 }
    }
}

fn label(n: Int) [] -> Str {
    return "n${n}"
}

fn pick(n: Int) [] -> A | B | None {
    if n == 0 {
        return None
    }
    if n == 1 {
        return A { x: 1 }
    }
    return B { x: n }
}

fn pick_str(n: Int) [] -> A | B | Str {
    if n == 0 {
        return "none"
    }
    if n == 1 {
        return A { x: 1 }
    }
    return B { x: n }
}

fn shown(v: Int | Str) [] -> Str {
    return when v {
        is Int { "int ${v}" }
        is Str { "str ${v}" }
    }
}

fn main() [use] {
    use StdConsole()
    for n in range(0, 3) {
        let a = pick(n)?.size()
        let b = pick(n) ?> size(_) + 1
        println("nav ${a ?: -1}, pipe ${b ?: -1}")
        println("str nav ${shown(pick_str(n)?.size())}, str pipe ${shown(pick_str(n) ?> size(_))}")
    }
    let o: Int? = 4
    let nav = o?.label() ?: "absent"
    let pipe = (o ?> label(_)) ?: "absent"
    println("${nav} ${pipe}")
}

type AnyABStr = A | B | Str
type IntOrStr = Int | Str
//= stdout
//= nav -1, pipe -1
//= str nav str none, str pipe str none
//= nav 1, pipe 2
//= str nav int 1, str pipe int 1
//= nav 20, pipe 21
//= str nav int 20, str pipe int 20
//= n4 n4

// [type-union] A named union in an optional keeps all of its arms: the
// demo's `to_json<T>(value: T?, ?to_json)`, with a `Str` and a struct.
//--- a_named_union_in_an_optional
namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

fn to_json(n: Int) [] -> Json {
    return Json.Num { value: n }
}

fn to_json(s: Str) [] -> Json {
    return Json.Text { value: s.copy() }
}

fn to_json<T>(value: T?, ?to_json: (T) -> Json) [] -> Json {
    return value?.to_json() ?: Json.Null {}
}

fn shown(j: Json) [] -> Str {
    return when j {
        is Json.Num { "num ${j.value}" }
        is Json.Text { "text ${j.value}" }
        is Json.Null { "null" }
    }
}

fn main() [use] {
    use StdConsole()
    let j: Json? = Json.Text { value: "kept" }
    let k: Json? = None
    println("${shown(j ?: Json.Null {})} ${shown(k ?: Json.Num { value: 0 })}")
    let s: Str? = "Roland"
    let i: Int? = None
    println("${shown(to_json(s))} ${shown(to_json(i))}")
}
//= stdout
//= text kept num 0
//= text Roland null
