// [kt-fn-value-adapt] A fn whose parameter is a union, passed as a value
// where its slot hands one arm of that union or the same arms in another
// order, is adapted on Kotlin by a lambda that wraps or rewraps the
// argument; a callable reference `::show` had the fn's own Kotlin type,
// which kotlinc refused for the slot. Rust's fn values call through a
// closure already.
//
// Compile-and-run data ([test-run-data]).

//--- an arm into the union parameter of an implicit fill
struct Num { n: Int }
struct Txt { t: Str }
type Json = Num | Txt

fn show(j: Json) -> Str {
    return when j {
        is Num { "num" }
        is Txt { "txt" }
    }
}

fn opt<T>(x: T?, ?show: (v: T) -> Str) -> Str {
    return if x is None { "none" } else { show(x) }
}

fn plain(n: Num) -> Str {
    return opt(n)
}

fn narrowed(u: (Json | Int)?) -> Str {
    if u is Int {
        return "int"
    }
    return opt(u)
}

fn main() [use] {
    use StdConsole()
    println(plain(Num { n: 1 }))
    println(narrowed(Txt { t: "a" }))
    println(narrowed(None))
    println(narrowed(1))
}

type JsonOrInt = Json | Int
//= stdout
//= num
//= txt
//= none
//= int

//--- a union parameter ordered differently
// `to_str(Shape)` fills `println`'s `?to_str` over `B | A`, the same union
// laid out in another order. Its arms are this file's own, so the union may
// have a `to_str` [union-arm-home] (until 2026-12-02 this was `Int | Str`
// against `"a" | Int`). Kotlin only: on Rust the fill passes the `B | A`
// value unconverted (E0308), ROADMAP §0ch.
// BACKENDS: kotlin
struct A { n: Int }
struct B { s: Str }
type Shape = A | B

fn to_str(s: Shape) -> Str {
    return when s {
        is A { "a" }
        is B { "b" }
    }
}

fn main() [use] {
    use StdConsole()
    let c: B | A = B { s: "x" }
    println(c)
    let d: B | A = A { n: 3 }
    println(d)
}
//= stdout
//= b
//= a

//--- an optional arm into an optional union parameter
struct Num { n: Int }
struct Txt { t: Str }
type Json = Num | Txt

fn show(j: Json?) -> Str {
    return when j {
        is Num { "num" }
        is Txt { "txt" }
        is None { "none" }
    }
}

fn pick<T>(x: T?, ?show: (v: T?) -> Str) -> Str {
    return show(x)
}

fn arm(x: Num?) -> Str {
    return pick(x)
}

fn main() [use] {
    use StdConsole()
    println(arm(Num { n: 1 }))
    println(arm(None))
}
//= stdout
//= num
//= none
