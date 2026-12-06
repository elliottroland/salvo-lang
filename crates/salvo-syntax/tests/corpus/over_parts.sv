// [call-over] Named part lists: a declaration at item level, exported or
// not, whose alternatives are a clause's (no `else`), and clauses naming
// one alone, beside a written alternative, and in another list.

over Key = Json | *
export over Cross = (Json, Str) | (Str, Json)
// A list naming others.
over All = Key | Cross | ((Int, Int)) | (Str | None)

fn key_hash(k: Json | Str) -> Long { return hash(k) over Key }
fn key_eq(a: Json | Str, b: Json | Str) -> Bool { return eq(a, b) over Key | (Str, Json) else { false } }

type JsonOrStr = Json | Str
