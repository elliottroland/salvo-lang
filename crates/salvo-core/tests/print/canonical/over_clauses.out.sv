// [call-over] [fmt-width] [fmt-author-breaks] An `over` clause: on one line
// when it fits, broken before `over`, each `|` and `else` where the author
// broke it inside parentheses, and broken the same way, in parentheses of
// the printer's, when it is too wide for one line. Parsed only, never
// checked.

fn short(a: Json | Str, b: Json | Str) -> Bool {
    return eq(a, b) over Json | Str else {
        false
    }
}

fn written(a: Json | Str, b: Json | Str) -> Int {
    return (part_cmp(a, b)
        over (Json, Json)
           | (Str, Str)
           | (Json, Str)
           | (Str, Json)
        else {
            0
        })
}

fn wide(first_argument: Json | Str, second_argument: Json | Str) -> Int {
    let order = (compare_the_parts(first_argument, second_argument)
        over (Json, Json)
           | (Str, Str)
           | (Json, Str)
           | (Str, Json))
    return order
}

fn argument(a: Json | Str) -> Str {
    return describe(show(a) over Json | Str, (x) -> f(x) over * | Str)
}

fn grouped(a: Json | Str, p: (Int, Int) | Str) -> Int {
    return f(a, p) over (Str | None, *) | (Json | Str) | ((Int, Int)) else {
        0
    }
}

type JsonOrStr = Json | Str
