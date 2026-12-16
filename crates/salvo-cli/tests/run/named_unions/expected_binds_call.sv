// [call-expected-binds] The expected type binds a generic call's type arguments first, wherever it
// determines them, and the arguments are checked against the result, each wrapping where needed:
// for free functions, dot calls, constructors and tag applications alike. A one-arm annotation
// (`Json.Object`) binds them as its payload.
//
// Compile-and-run data ([test-run-data]).

//--- a_constructor_takes_its_type_arguments_from_the_annotation
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn show(j: Json) [] -> Str {
    return when j {
        is Object j_object { "object of ${j_object.size()}" }
        is Array j_array { "array of ${j_array.size()}" }
        is Str { "str" }
        is Number { "number" }
        is Bool { "bool" }
        is Null { "null" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let m: Map<Str, Json> = Map("name": "roland", "age": 35)
    let o: Json.Object = Map("name": "roland")
    let l: List<Json> = List("x", true)
    let a: Json.Array = List("x", "y", "z")
    let p: List<(Str, Json)> = List(("name", "roland"))
    println("${m.size()} ${show(o)} ${l.size()} ${show(a)} ${p.size()}")
}
//= stdout
//= 2 object of 1 2 array of 3 1

//--- every_generic_call_takes_them_free_fns_dot_calls_and_tags
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn wrap<T>(x: T) [] -> List<T> => !x {
    return List(x)
}

fn pair<A, B>(a: A, b: B) [] -> (A, B) => !a, !b {
    return (a, b)
}

fn same<T>(a: T) [] -> T => !a {
    return a
}

fn main() [use] -> None {
    use StdConsole()
    let w: List<Json> = wrap("x")
    let d: List<Json> = "x".wrap()
    let (k, v): (Str, Json) = pair("a", 1)
    let r: Result<List<Json>, Str> = Ok List("x", 2)
    let s: Result<List<Json>, Str> = Ok(wrap("x"))
    let n: List<Json> = same(List("x"))
    let r_size = when r { is Ok r_ok { r_ok.size() } is Err { 0 } }
    println("${w.size()} ${d.size()} ${k} ${v is Number} ${r_size} ${s is Ok} ${n.size()}")
}
//= stdout
//= 1 1 a true 2 true 1

//--- a_tag_argument_takes_the_element_the_annotation_binds
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn show(j: Json) [] -> Str {
    return when j {
        is Number n { when n { is Int { "int" } is Double { "double" } } }
        is Text { "text" }
        is Nul { "nul" }
    }
}

fn tell(n: Json.Number) [] -> Str {
    return show(n)
}

fn main() [use] -> None {
    use StdConsole()
    let xs: List<Json.Number> = List(Number 1, Number 2.5)
    let ys = List<Json.Number>(Number 3)
    for x in xs {
        println("${show(x)} ${tell(x)}")
    }
    println("${tell(Number 4)} ${ys.size()}")
}
//= stdout
//= int int
//= double double
//= int 1

//--- arguments_that_already_fit_keep_their_types
// The expected type binds only what the arguments leave unfitting: here each call's result
// already fits, so nothing about it changes.
fn same<T>(a: T) [] -> T => !a {
    return a
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = same(3)
    let xs: List<Str> = List("a", "b")
    let o: Long = same(4L)
    println("${n ?: 0} ${xs.size()} ${o}")
}
//= stdout
//= 3 2 4
