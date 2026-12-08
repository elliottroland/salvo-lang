// [kt-union-namespaced] A union declared in a namespace is refused on Kotlin until its sealed
// interface is nested in the namespace's `object`. (A union named like a namespace is the
// checker's `union-decl:namespace-name`.)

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
