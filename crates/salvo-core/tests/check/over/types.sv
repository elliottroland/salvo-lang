// [call-over-cells] [when-value] An `over` call's value is the join of its
// leaves' and its `else`'s; the trap a chain with no `else` ends in is
// `Never` and drops out.

//--- joins
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.read(j: Json) [] -> Int { return 1 }
fn Str.read(s: Str) [] -> Str { return "s" }

fn leaves(u: Json | Str) [] -> Int | Str {
    let v = read(u) over Json | Str
    //~ type[Int | Str]
    type?(v)
    return v
}

fn with_else(u: Json | Str) [] -> Int? {
    let v = read(u) over Json else { None }
    //~ type[Int?]
    type?(v)
    return v
}

fn same_type(a: Json | Str) [] -> Str {
    let v = read(a) over Str else { "json" }
    //~ type[Str]
    type?(v)
    return v
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str
