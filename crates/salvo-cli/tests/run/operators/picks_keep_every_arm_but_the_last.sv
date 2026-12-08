// [op-elvis-last] [op-elvis] [op-safe-nav] [expr-safe-pipe] [when-lowered]
// `?:`, `?.` and `?>` keep every arm of their subject but the last (user
// decision 2026-11-13): `None` wherever it is written, the written last arm
// otherwise. Each operator over a `T?`, an `Ok | Err`, three arms with
// `None`, and a named union in an optional, with values in every arm, so
// both backends' switches are seen to agree with the checker. (A pick over a
// set without `None` is refused until `?`-marked arms: check data.)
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

fn parse(n: Int) [] -> Result<Int, Str> {
    if n < 0 {
        return Err("negative")
    }
    return Ok(n)
}

fn routed(n: Int) [] -> Str {
    let kept: Result.Ok Int = parse(n) ?: return "failed: ${_}"
    return "ok ${kept}"
}

fn main() [use] {
    use StdConsole()
    let o: Int? = None
    println("${o ?: 7}")
    for k in range(0, 3) {
        let n = if k == 2 { 5 } else { k }
        println("three ${show(three(n) ?: false)}")
        println("none first ${show(none_first(n) ?: true)}")
    }
    println(routed(3))
    println(routed(-1))
}

type AnyIntStrBool = Int | Str | Bool
//= stdout
//= 7
//= three bool false
//= none first bool true
//= three str one
//= none first str one
//= three int 5
//= none first int 5
//= ok 3
//= failed: negative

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

fn main() [use] {
    use StdConsole()
    for n in range(0, 3) {
        let a = pick(n)?.size()
        let b = pick(n) ?> size(_) + 1
        println("nav ${a ?: -1}, pipe ${b ?: -1}")
    }
    let o: Int? = 4
    let nav = o?.label() ?: "absent"
    let pipe = (o ?> label(_)) ?: "absent"
    println("${nav} ${pipe}")
}

type AB = A | B
//= stdout
//= nav -1, pipe -1
//= nav 1, pipe 2
//= nav 20, pipe 21
//= n4 n4

// [type-union] A named union in an optional keeps all of its arms: the
// demo's `to_json<T>(value: T?, ?to_json)`, with a `Str` and a struct.
// Rust only: a union declared in a namespace or named like one is refused on Kotlin
// (`kt-union-namespaced`) until its design is picked up.
//--- a_named_union_in_an_optional
// BACKENDS: rust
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
