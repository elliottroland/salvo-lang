// [call-over-cells] An `over` call inside an operand is checked in each leaf
// of the outer one, and numbers its copies past the copies around it; one
// inside the `else` is checked once. Leaves sit two copy levels below their
// call, so an `over` nested more than three levels deep is refused.

//--- nested
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn Json.k(u: Json, s: Str) [] -> Str { return "k" }
fn Str.k(u: Str, s: Str) [] -> Str { return "k" }
fn Json.pick(u: Json) [] -> Json | Str { return "j" }
fn Str.pick(u: Str) [] -> Json | Str { return "s" }

// In an operand that is not a subject: checked in each leaf.
fn operand(a: Json | Str, b: Json | Str) [] -> Str {
    return k(a, show(b) over Json | Str) over Json | Str
}

// A subject that is an `over` call: computed, bound once before the chain.
fn subject(a: Json | Str) [] -> Str {
    return show(pick(a) over Json | Str) over Json | Str
}

// In the `else`.
fn in_else(a: Json | Str, b: Json | Str) [] -> Str {
    return show(a) over Json else { show(b) over Json | Str }
}

// Three levels hold.
fn three(a: Json | Str, b: Json | Str, c: Json | Str, d: Json | Str) [] -> Str {
    return k(a, k(b, k(c, show(d) over Json | Str) over Json | Str) over Json | Str) over Json | Str
}

// The same place again inside a leaf is narrowed there, as by hand: the
// inner call has no union to carve in the `Str` leaf, and in the other the
// place is the `Json` arm, which is bound before its union is carved.
fn narrowed(a: Json | Str) [] -> Str {
    //~ error[call-over:narrowed-arm]
    //~ error[call-over:no-subjects]
    return k(a, show(a) over Json | Str) over Json | Str
}

// A fourth does not.
fn four(a: Json | Str, b: Json | Str, c: Json | Str, d: Json | Str, e: Json | Str) [] -> Str {
    //~ error[call-over:too-deep]
    return k(a, k(b, k(c, k(d, show(e) over Json | Str) over Json | Str) over Json | Str) over Json | Str) over Json | Str
}

type JsonOrStr = Json | Str
