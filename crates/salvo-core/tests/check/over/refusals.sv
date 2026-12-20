// [call-over] [call-over-cells] What an `over` call refuses, each id once.

//--- refusals
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul
struct A1 {}
struct A2 {}
struct A3 {}
struct A4 {}
struct A5 {}
struct A6 {}
struct A7 {}
struct A8 {}
type Eight = A1 | A2 | A3 | A4 | A5 | A6 | A7 | A8
struct A9 {}
type Seven = A1 | A2 | A3 | A4 | A5 | A6 | A7
type Nine = A1 | A2 | A3 | A4 | A5 | A6 | A7 | A8 | A9

fn only(j: Json) [] -> Int { return 1 }
fn two<A, B>(a: A, b: B) [] -> Int { return 1 }
fn three<A, B, C>(a: A, b: B, c: C) [] -> Int { return 1 }
fn pick() [] -> Json | Str { return "x" }
fn text(u: Json | Str) [] -> Str { return "t" }
fn named(u: Json | Str, n: Int = 1) [] -> Int { return n }
fn h(u: Int | Str) [] -> Int { return 1 }
fn many(...xs: Array<Int | Str>) [] -> Int { return 1 }
fn Int.many(...xs: Array<Int>) [] -> Int { return 2 }
fn Str.many(...xs: Array<Str>) [] -> Int { return 3 }
fn g(a: Num, b: Num) [] -> Int { return 1 }
fn Txt.g(a: Num, b: Txt | Nul) [] -> Int { return 2 }
fn Nul.g(a: Txt | Nul, b: Json) [] -> Int { return 3 }

// A listed type that is no arm of the position: a typo.
fn no_such_arm(u: Json | Str) [] -> Int {
    //~ error[call-over:no-such-arm]
    return only(u) over Int | *
}

// A tuple has a part per position.
fn arity(a: Json | Str, b: Json | Str) [] -> Int {
    //~ error[call-over:arity]
    return two(a, b) over (Json, Str, Str) | (*, *)
}

// Explicit alternatives may not claim one cell twice.
fn overlap(u: Int | Str) [] -> Int {
    //~ error[call-over:overlap]
    return h(u) over (Int | Str) | Str
}

// Cells no alternative claims, and no `else`.
fn unclaimed(a: Json | Str, b: Json | Str) [] -> Int {
    //~ error[call-over:unclaimed]
    return two(a, b) over Json | *
}

// An alternative with `*` whose leaves are all claimed already.
fn dead_alternative(u: Int | Str) [] -> Int {
    //~ error[call-over:dead-alternative]
    return h(u) over Int | Str | *
}

// An `else` with nothing left for it.
fn dead_else(u: Int | Str) [] -> Int {
    //~ error[call-over:dead-else]
    return h(u) over Int | Str else { 0 }
}

// No argument is a union.
fn no_subjects(n: Int) [] -> Int {
    //~ error[call-over:no-subjects]
    return two(n, n) over Int
}

// A name narrowed to an arm that holds a union is the arm: bind the payload first.
type Shown = Json | Label Str
fn narrowed_arm(s: Shown) [] -> Int {
    return when s {
        is Json {
            //~ error[call-over:narrowed-arm]
            only(s) over *
        }
        is Label { 0 }
    }
}

// A named argument is not carved.
fn argument(u: Json | Str) [] -> Int {
    //~ error[call-over:argument]
    return named(u, n = 2) over Json | Str
}

// The three evaluation-order rules: a computed subject is the first operand,
// and every operand before a subject is a place or a literal.
fn order(u: Json | Str) [] -> Int {
    //~ error[call-over:order]
    let a = two(u, pick()) over Json | Str
    //~ error[call-over:order]
    let b = three(1, text(u), u) over Json | Str
    // A computed operand after the last subject runs in the leaf, as written:
    // there `u` is the part, which `text` takes widened.
    let c = two(u, text(u ::)) over Json | Str
    // A computed subject that is the first operand is bound once.
    let d = two(pick(), u) over Json | Str else { 0 }
    return a + b + c + d
}

// A leaf whose call does not resolve at its rectangle: `(*, Json)`'s `Num`
// leaf is typed at `(Num, Json)` though `(Num, Num)` was claimed before it.
fn no_call(a: Json, b: Json) [] -> Int {
    //~ error[call-over:no-call]
    return g(a, b) over (Num, Num) | (*, Json)
}

// Two unions of eight arms are sixty-four pairs; sixty-three fit, the
// trap after them included.
fn too_many_cells(a: Eight, b: Eight, c: Seven, d: Nine) [] -> Int {
    let fits = two(c, d) over (*, *)
    //~ error[call-over:too-many-cells]
    let refused = two(a, b) over (*, *)
    return fits + refused
}

// More than 32 tested positions, and more than 65536 combinations of arms.
fn too_many_subjects(u0: Int | Str, u1: Int | Str, u2: Int | Str, u3: Int | Str, u4: Int | Str, u5: Int | Str, u6: Int | Str, u7: Int | Str, u8: Int | Str, u9: Int | Str, u10: Int | Str, u11: Int | Str, u12: Int | Str, u13: Int | Str, u14: Int | Str, u15: Int | Str, u16: Int | Str, u17: Int | Str, u18: Int | Str, u19: Int | Str, u20: Int | Str, u21: Int | Str, u22: Int | Str, u23: Int | Str, u24: Int | Str, u25: Int | Str, u26: Int | Str, u27: Int | Str, u28: Int | Str, u29: Int | Str, u30: Int | Str, u31: Int | Str, u32: Int | Str) [] -> Int {
    //~ error[call-over:too-many-subjects]
    let a = many(u0, u1, u2, u3, u4, u5, u6, u7, u8, u9, u10, u11, u12, u13, u14, u15, u16, u17, u18, u19, u20, u21, u22, u23, u24, u25, u26, u27, u28, u29, u30, u31, u32) over Int | Str
    //~ error[call-over:too-many-combinations]
    let b = many(u0, u1, u2, u3, u4, u5, u6, u7, u8, u9, u10, u11, u12, u13, u14, u15, u16) over Int | Str
    return a + b
}

// Sixty-four calls or more are refused as such, not as unclaimed cells:
// an `else` would not help.
fn too_many_unclaimed(a: Nine, b: Nine) [] -> Int {
    //~ error[call-over:too-many-cells]
    return two(a, b) over (*, *)
}

// [var-unused] A refused call's `else` is still checked once as written:
// what it reads is used, and its own mistakes are said.
fn refused_else(u: Json | Str) [] -> Int {
    let v = 1
    //~ error[call-over:dead-else]
    let a = only(u) over Json | Str else { v }
    //~ error[name-resolve:unknown-type]
    let b = only(u) over Jsn | Str else {
        //~ error[name-ident-resolve:unknown]
        missing
    }
    return a + b
}

// A default argument written by position is one written.
fn default_argument(u: Json | Str) [] -> Int {
    //~ error[call-over:argument]
    return named(u, 2) over Json | Str
}

// A `*` alone over an opaque position and another.
fn no_diagonal<T>(x: T, u: Json | Str) [] -> Int {
    //~ error[call-over:no-diagonal]
    return two(x, u) over *
}

// The same place at two positions.
fn same_subject(u: Json | Str) [] -> Int {
    //~ error[call-over:same-subject]
    return two(u, u) over Json | Str
}

// A variadic call takes the parts written once for every position.
fn variadic(a: Int | Str, b: Int | Str) [] -> Int {
    let n = many(a, b) over Int | Str else { 0 }
    //~ error[call-over:variadic]
    let m = many(a, b) over (Int, Str) | (Str, Int) else { 0 }
    return n + m
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str

//--- sends
// [actor-self-send] No send goes through `over`: a send member of an actor
// effect, or one of the handler's own.
actor effect Counter {
    send fn bump(n: Int | Str) => !n
}

fn poke(u: Int | Str) [Counter] -> None {
    //~ error[call-over:send]
    bump(u) over Int | Str
}

// A member of an actor's address.
fn poke_at(c: eff[Counter], u: Int | Str) -> None => c {
    //~ error[call-over:send]
    c.bump(u) over Int | Str
}

handler Counting() for Counter {
    mailbox { capacity: 16 }
    send fn bump(n: Int | Str) {
        //~ error[call-over:send]
        bump@self(n) over Int | Str
    }
}

type IntOrStr = Int | Str
