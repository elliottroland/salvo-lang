// [kt-union-namespaced] A union declared in a namespace, or named like a namespace of structs,
// is refused on Kotlin: the namespace is an `object` whose members would collide with the
// arm classes, and its design is open.

//--- a_union_declared_in_a_namespace
//~ refused[kt-union-namespaced:unsupported]
namespace Ns {
    export type B = Owned Str | View Str
}

fn show(b: Ns.B) -> Str {
    return when b {
        is Owned { "owned ${b}" }
        is View { "view ${b}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let b: Ns.B = Owned "x"
    println(show(b))
}

//--- a_union_named_like_a_namespace_of_structs
//~ refused[kt-union-namespaced:unsupported]
namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
}

type Json = Json.Num | Json.Text

fn show(j: Json) -> Str {
    return when j {
        is Json.Num { "num" }
        is Json.Text { "text" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let j: Json = Json.Num { value: 1 }
    println(show(j))
}
