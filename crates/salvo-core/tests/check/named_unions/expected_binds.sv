// [call-expected-binds] The expected type binds a generic call's type arguments first, wherever
// it determines them, and the arguments are checked against the result; the arguments decide only
// what it leaves open. A one-arm annotation binds them as its payload. Where the arguments already
// give a result that fits, nothing changes.

//--- the_annotation_binds_what_the_arguments_would_bind_narrower
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn wrap<T>(x: T) [] -> List<T> => !x {
    return List(x)
}

fn same<T>(a: T) [] -> T => !a {
    return a
}

fn f() [] -> None {
    let m: Map<Str, Json> = Map("name": "roland", "age": 35)
    //~ type[Map<Str, Json>(hash, eq)]
    type?(m)
    let o: Json.Object = Map("name": "roland")
    let w: List<Json> = wrap("x")
    //~ type[List<Json>]
    type?(w)
    let n: List<Json> = same(List("x"))
    let r: Result<List<Json>, Str> = Ok List("x")
    let _ = (m, o, w, n, r)
}

//--- arguments_that_fit_keep_their_types
fn same<T>(a: T) [] -> T => !a {
    return a
}

fn f() [] -> None {
    let n: Int? = same(3)
    let k = same(3)
    //~ type[Int]
    type?(k)
    let _ = (n, k)
}

//--- an_overload_set_is_not_reranked_by_the_annotation
// With two candidates of the call's shape, arguments that do not fit one as they are do not fit
// it through the expected type: no overload can win that did not before.
type Json = Str | Number

fn take<T>(a: T, b: T) [] -> List<T> => !a, !b {
    return List(a, b)
}

fn Bool.take(a: Bool, b: Bool) [] -> List<Bool> {
    return List(a, b)
}

fn f() [] -> None {
    //~ error[call-resolve:no-overload]
    let _xs: List<Json> = take("a", 1)
}

//--- a_qualified_tag_applies_to_a_call
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn f(m: Map<Str, Json>) [] -> None => !m {
    let a = Json.Object Map("name": "roland", "age": 35)
    //~ type[Json.Object Map<Str, Json>(hash, eq)]
    type?(a)
    let b = Json.Object(m)
    let c = List("x" :: Json) :: Json
    let _ = (a, b, c)
}

//--- a_borrowed_arm_value_passes_as_its_union
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn show(j: Json) [] -> Str {
    return "j"
}

fn tell(n: Json.Number) [] -> Str {
    return show(n)
}

fn f(xs: List<Json.Number>) [] -> None {
    for x in xs {
        let _ = (show(x), tell(x))
    }
}

//--- a_borrowed_arm_value_is_not_moved_into_a_consuming_parameter
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn eat(j: Json) [] -> Json => !j {
    return j
}

fn eat_arm(n: Json.Number) [] -> Json.Number => !n {
    return n
}

fn f(xs: List<Json.Number>) [] -> None {
    for x in xs {
        //~ error[proj-consume:moved]
        let _a = eat(x)
        //~ error[proj-consume:moved]
        let _b = eat_arm(x)
    }
}
