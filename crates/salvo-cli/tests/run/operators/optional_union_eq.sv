// [union-generic] [op-equality] Two optional unions compare through
// `eq<T>(a: T?, b: T?)` at `T` the union's other arms, so `Json`'s own `eq`
// decides: here any two `Txt` are equal, which no structural comparison would
// say. A generic `?eq` over `Json?`, a `Set<Json?>` (its `hash<T>(T?)`), and an
// implicit over `T?` filled with a fn of `Json?` resolve the same way, the
// call taken whole, its `None` included.
//
// Compile-and-run data ([test-run-data]).

//--- optional_json_equality
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) -> Bool {
    if a is Num a_num && b is Num b_num {
        return a_num.value == b_num.value
    }
    return a is Txt && b is Txt || a is Nul && b is Nul
}

fn hash(j: Json) -> Long {
    return when j {
        is Num { 1L }
        is Txt { 2L }
        is Nul { 3L }
    }
}

fn same<T>(a: T, b: T, ?eq: (T, T) -> Bool) -> Bool {
    return eq(a, b)
}

fn show(j: Json?) -> Str {
    return when j {
        is Num { "num" }
        is Txt { "txt" }
        is Nul { "nul" }
        is None { "none" }
    }
}

fn pick<T>(x: T?, ?show: (v: T?) -> Str) -> Str {
    return show(x)
}

fn main() [use] -> None {
    use StdConsole()
    let j1: Json? = Txt { value: "a" }
    let j2: Json? = Txt { value: "b" }
    let j3: Json? = None
    let j4: Json? = Num { value: 1 }
    println("${j1 == j2} ${j1 == j3} ${j3 == j3} ${j1 != j4}")
    println("${eq(j1, j3)} ${same(j1, j2)} ${same(j3, j4)}")
    let s: Mut Set<Json?> = Mut Set()
    s.add(copy(j1))
    s.add(copy(j2))
    s.add(copy(j3))
    s.add(copy(j4))
    println("${size(s)}")
    println("${pick(j1)} ${pick(j3)} ${pick(None)}")
}
//= stdout
//= true false true true
//= false true false
//= 3
//= txt none none

