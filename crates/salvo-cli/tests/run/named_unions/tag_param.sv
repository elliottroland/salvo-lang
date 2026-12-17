// [union-tag-param] A parameter written with a bare tag and its payload (`Object Map<Str, Json>`) is the one-arm subset of the
// union declaring the tag, as `Json.Object` is; a narrowed value of the union whose payload holds the union itself passes to it
// on both backends.

//--- a_bare_tag_parameter_takes_the_narrowed_arm
type Json = Object Map<Str, Json> | Array List<Json> | Str | Null {
    fn show(json: Json) -> Str {
        return when json {
            is Object { json.object_show() }
            is Array { json.array_show() }
            is Str { "\"${json :: Str}\"" }
            is Null { "null" }
        }
    }
}

fn object_show(json: Object Map<Str, Json>) -> Str {
    let Object json_object = json
    return "{${json_object.size()}}"
}

fn array_show(json: Array List<Json>) -> Str {
    let parts = Mut List<Str>()
    let Array json_array = json
    for elem in json_array {
        parts.add(elem.show())
    }
    return "[${parts.size()}:${parts.get(0) ?: "-"}]"
}

fn main() [use] -> None {
    use StdConsole()
    let items = Mut List<Json>()
    items.add(Json.Str "x")
    items.add(Null)
    println(show(Json.Array items))
    println(show(Json.Object Map<Str, Json>()))
    println(show(Json.Str "y"))
}
//= stdout
//= [2:"x"]
//= {0}
//= "y"

//--- the_union_qualified_spellings_are_the_same_type
type Json = Object Map<Str, Json> | Array List<Json> | Str | Null {
    fn show(json: Json) -> Str {
        return when json {
            is Object { json.object_show() }
            is Array { json.array_show() }
            is Str { "str" }
            is Null { "null" }
        }
    }
}

fn object_show(json: Json.Object) -> Str {
    return "{object}"
}

fn array_show(json: Json.Array List<Json>) -> Str {
    return "[array]"
}

fn main() [use] -> None {
    use StdConsole()
    println(show(Json.Array List<Json>()))
    println(show(Json.Object Map<Str, Json>()))
    println(show(Null))
}
//= stdout
//= [array]
//= {object}
//= null
