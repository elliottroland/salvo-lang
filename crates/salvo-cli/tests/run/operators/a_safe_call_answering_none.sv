// [op-safe-nav] [type-none-unit] A `?.` call whose result is `None` joins the
// call's unit with the absent arm, which is the unit too: the program runs
// on both backends (ROADMAP 0ar, from B3.4: rustc refused the `if` whose
// branches were `()` and `None`). A branch value `None` beside a `None` call
// is the same join.
//
// Compile-and-run data ([test-run-data]).

//--- the_absent_arm_is_the_unit
fn shout(n: Int) [Console] -> None {
    println("shout ${n}")
}

fn pick(loud: Bool) [Console] -> None {
    return if loud { shout(9) } else { None }
}

fn main() [use] {
    use StdConsole()
    let m: Int? = 3
    m?.shout()
    let k: Int? = None
    k?.shout()
    pick(true)
    pick(false)
    println("done")
}
//= stdout
//= shout 3
//= shout 9
//= done

// [rs-union-convert] A `?.` call then a `?:` in a generic fn over `T?`,
// through an implicit fn parameter, whose result is a named union (the
// demo's `to_json<T>(value: T?, ?to_json: (T) -> Json)`): the `?.`'s absent
// arm re-wraps a `None` into the call's optional, which rustc could not type
// (E0282, `match None { Some(__v) => … }`). Kotlin ran it. [op-elvis-last]
// The pick keeps every arm of the flattened `Json?` but `None`, so a present
// `Str` encodes as the `Json.Text` its `to_json` answers (until 2026-11-13
// the pick kept `Json.Num` alone and the `Str` came out `null`).
// Rust only: a union declared in a namespace or named like one is refused on Kotlin
// (`kt-union-namespaced`) until its design is picked up.
//--- a_safe_call_then_a_pick_over_a_generic_optional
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
    let n: Int? = 3
    let none: Int? = None
    let name: Str? = "Roland"
    let nobody: Str? = None
    println("${shown(to_json(n))}, ${shown(to_json(none))}")
    println("${shown(to_json(name))}, ${shown(to_json(nobody))}")
}
//= stdout
//= num 3, null
//= text Roland, null
