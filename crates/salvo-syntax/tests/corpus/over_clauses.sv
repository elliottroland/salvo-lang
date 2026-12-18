// [call-over] The shapes of an `over` clause: a part per position, `*`, an
// `else`, a clause broken inside parentheses, one inside an `else`, and the
// places a whole expression may stand (an argument, a `return`, a lambda
// body, a condition).

fn clauses(a: Json | Str, b: Json | Str) -> Int {
    let same = eq(a, b) over Json | Str else { false }
    let pairs = part_cmp(a, b) over (Json, Json) | (*, *)
    let mixed = f(a, b) over (Json, *) | (*, Json) | (Str, Str)
    let grouped = f(a, b) over (Str | None) | ((Int, Int)) | Str? else { 0 }
    let nested = f(a) over Json else { g(b) over Str | * }
    let argument = h(f(a) over Json | Str, 2)
    let lambda = (x) -> f(x) over Json | Str
    if f(a) over Json | Str {
        g(b)
    }
    return (part_cmp(a, b)
        over (Json, Json)
           | (Str, Str)
           | (Json, Str)
           | (Str, Json)
        else { 0 })
}

type JsonOrStr = Json | Str
