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
// (E0282, `match None { Some(__v) => … }`). Kotlin ran it. Only the union's
// first arm is produced: the pick keeps the first arm of the flattened
// `Json?`, `Json.Num` (ROADMAP §0bn has the open question).
//--- a_safe_call_then_a_pick_over_a_generic_optional
namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

fn to_json(n: Int) [] -> Json {
    return Json.Num { value: n }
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
    println("${shown(to_json(n))}, ${shown(to_json(none))}")
}
//= stdout
//= num 3, null
