// [union-tag-payload-primary] [union-tag-apply] A tag qualified by its union applies to a
// type-named call or to a bracketed payload as the bare tag does (`Json.Object Map(…)`,
// `Json.Object(m)`); and [qual-retype] `::` puts a value into the one tagged arm whose payload it
// fits (`Map(…) :: Json`), as an annotated `let` does.
//
// Compile-and-run data ([test-run-data]).

//--- a_qualified_tag_applies_to_a_call_and_to_a_bracketed_payload
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn main() [use] -> None {
    use StdConsole()
    let m: Map<Str, Json> = Map("a": "b")
    let a = Json.Object Map("name": "roland" :: Json, "age": 35 :: Json)
    let b = Json.Object(m)
    let c = Json.Object Map("name": "roland", "age": 35)
    let d: Json = Json.Array List("x", "y")
    println("${a is Object} ${b is Object} ${c is Object} ${d is Array}")
}
//= stdout
//= true true true true

//--- a_retype_enters_the_one_tagged_arm_the_value_fits
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn main() [use] -> None {
    use StdConsole()
    let m: Map<Str, Json> = Map("a": "b")
    let k = m :: Json
    let n = Map("name": "roland" :: Json) :: Json
    let o = List("x" :: Json) :: Json
    println("${k is Object} ${n is Object} ${o is Array}")
}
//= stdout
//= true true true
