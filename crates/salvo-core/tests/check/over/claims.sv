// [call-over] [call-over-cells] How an `over` clause's alternatives claim the
// cells of the grid (one arm per position): explicit alternatives first, then
// those with `*`, in written order; the `else` takes what is left. The worked
// examples of Unions.md, "Choosing the arms yourself"; how many calls each
// makes is asserted in `over_tests.rs`.

//--- worked_examples
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.f(a: Json, b: Json) [] -> Int { return 1 }
fn Str.f(a: Str, b: Str) [] -> Int { return 2 }
fn Json.g(a: Json, b: Json) [] -> Int { return 1 }
fn g<A, B>(a: A, b: B) [] -> Int { return 3 }
fn Int.pad(s: Int, n: Int) [] -> Str { return "int" }
fn Str.pad(s: Str, n: Int) [] -> Str { return "str" }

// Two parts each, the cross-part cells to `else`.
fn parts(a: Json | Str, b: Json | Str, v: Int) [] -> Int {
    let r = f(a, b) over Json | Str else { v }
    //~ type[Int]
    type?(r)
    return r
}

// `Json` with `Json`, then every pair `(*, *)` leaves.
fn rest(a: Json | Str, b: Json | Str) [] -> Int {
    return g(a, b) over (Json, Json) | (*, *)
}

// Per position, then the explicit `(Str, Str)` claims first.
fn mixed(a: Json | Str, b: Json | Str) [] -> Int {
    return g(a, b) over (Json, *) | (*, Json) | (Str, Str)
}

// Every pair of arms: sixteen calls.
fn every(a: Json | Str, b: Json | Str) [] -> Int {
    return g(a, b) over (*, *)
}

// `2` is not a union: one position.
fn padded(u: Int | Str) [] -> Str {
    return pad(u, 2) over Int | Str
}

// `Json` as one part, the diagonal of the rest; the cross cells are left over.
fn diagonal(a: Json | Str, b: Json | Str) [] -> Int {
    //~ error[call-over:unclaimed]
    return f(a, b) over Json | *
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str

//--- dead_alternative_and_else
type U = Int | Str

fn h(a: Int | Str) [] -> Int { return 1 }

fn dead(u: U) [] -> Int {
    //~ error[call-over:dead-alternative]
    return h(u) over Int | Str | *
}

fn dead_else(u: U) [] -> Int {
    //~ error[call-over:dead-else]
    return h(u) over Int | Str else { 0 }
}

fn overlap(u: U) [] -> Int {
    //~ error[call-over:overlap]
    return h(u) over (Int | Str) | Str
}
