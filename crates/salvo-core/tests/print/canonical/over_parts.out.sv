// [call-over] Named part lists: one line each, spaced as a clause is, a
// grouped type or a tuple type in the parentheses the parser needs, and
// declarations of one line kept together. Parsed only, never checked.

over Key = Json | *
// The cross-part pairs.
export over Cross = (Json, Str) | (Str, Json)
over Grouped = (Str | None) | ((Int, Int)) | Str?

fn key_eq(a: Json | Str, b: Json | Str) -> Bool {
    return eq(a, b) over Key | Cross else {
        false
    }
}

type JsonOrStr = Json | Str
