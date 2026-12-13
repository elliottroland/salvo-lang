// [union-narrow-payload] An arm whose payload is read as one arm of the payload's union
// (`Json.Number Int`) is the declared arm at run time: it passes where its arm or its union does.
//
// Compile-and-run data ([test-run-data]).

//--- a_narrowed_arm_passes_where_its_arm_and_union_do
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn show(j: Json) [] -> Str {
    return when j {
        is Number n { when n { is Int { "int" } is Double { "double" } } }
        is Text { "text" }
        is Nul { "nul" }
    }
}

fn twice(n: Json.Number Int) [] -> Json => !n {
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let a: Json.Number Int = Number 21
    let b: Json = twice(a)
    println("${show(a)} ${show(b)} ${show(Number 1.5)}")
}
//= stdout
//= int int double

//--- a_tag_into_one_arm_converts_its_payload_into_the_arms_union
// A tag's payload entering one arm whose payload is a union is wrapped into that union first.
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn show(j: Json) [] -> Str {
    return when j {
        is Number n { when n { is Int { "int" } is Double { "double" } } }
        is Text { "text" }
        is Nul { "nul" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let c: Json.Number = Number 21
    let e: Json.Number = Number 2.5
    println("${show(c)} ${show(e)}")
}
//= stdout
//= int double

//--- narrowed_arms_in_a_list_a_when_and_a_generic_union
type Number = Int | Double
type Json = Number Number | Text Str | Nul
type R<T> = Good T | Bad Str

fn show(j: Json) [] -> Str {
    return when j {
        is Number n { when n { is Int { "int" } is Double { "double" } } }
        is Text { "text" }
        is Nul { "nul" }
    }
}

fn label(r: R<Number>) [] -> Str {
    return when r {
        is Good g { when g { is Int { "good int" } is Double { "good double" } } }
        is Bad b { "bad ${b}" }
    }
}

fn tell(n: Json.Number Int) [] -> Str {
    return show(n)
}

fn pass(r: R<Number>.(Good Int | Bad)) [] -> Str {
    return label(r)
}

fn main() [use] -> None {
    use StdConsole()
    let one: Json.Number Int = Number 1
    let two: Json.Number Int = Number 2
    let xs: List<Json.Number Int> = List(one, two)
    for x in xs {
        println(tell(x))
    }
    let g: R<Number>.(Good Int | Bad) = Good 3
    let b: R<Number>.(Good Int | Bad) = Bad "no"
    println("${pass(g)} / ${pass(b)}")
}
//= stdout
//= int
//= int
//= good int / bad no
