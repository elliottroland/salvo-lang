// [over-fn-value] `f over P` prints as written, spaced as a clause is, and
// breaks as a clause does inside the call's parentheses. Parsed only, never
// checked.

fn f(t1: Json | Str, t2: Json | Str) -> Bool {
    let a = apply(u, show over Json | Str)
    return same(t1, t2, eq = equal_parts over (Json, Json) | (Str, Str) | (Json, Str) | (Str, Json) else {
        false
    })
}

type JsonOrStr = Json | Str
