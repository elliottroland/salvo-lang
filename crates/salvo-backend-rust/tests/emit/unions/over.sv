// [call-over-cells] [rs-opt-borrow] [rs-narrow-mut] An `over` call is the
// condition chain of `is` tests it expands to, so a leaf narrowed to a
// `Mut` arm reborrows it, and one narrowed to several holds them as borrows:
// nothing is cloned. What the programs do is run data
// (`salvo-cli/tests/run/functions/over.sv`).

//--- a_leaf_writes_through_a_reborrow
//~ !emits: .clone()
struct P canbe Mut { n: Int }
struct Q canbe Mut { s: Str }

fn P.bump(p: Mut P) [] -> None { p.n = p.n + 1 }
fn Q.bump(q: Mut Q) [] -> None { q.s = "${q.s}!" }
fn Int.bump(n: Int) [] -> None {}

fn grow(u: Mut P | Mut Q | Int) [] -> None {
    //~ emits: crate::P_bump(&mut (*match &mut u { crate::AnyPQInt__Lent::P(__v_) => &mut **__v_, _ => unreachable!() }));
    bump(u) over Mut P | Mut Q | Int
}

fn main() [use] {
    let m: Mut P | Mut Q | Int = Mut P { n: 1 }
    grow(m)
}

type AnyPQInt = Mut P | Mut Q | Int

//--- an_owned_copy_of_the_narrowed_subject_is_refused
// `else { return }` leaves `u` narrowed to `Mut P | Mut Q`, borrows of the
// caller's arms; a write through `v`, bound from it, would be a copy that takes
// the write away from the caller's value, which Rust refuses (the checker no
// longer does: ROADMAP 0cr, owner N13a2).
struct P canbe Mut { n: Int }
struct Q canbe Mut { s: Str }

fn P.bump(p: Mut P) [] -> None { p.n = p.n + 1 }
fn Q.bump(q: Mut Q) [] -> None { q.s = "${q.s}!" }
fn grow(v: Mut P | Mut Q) [] -> None {
    bump(v) over Mut P | Mut Q
}

fn after(u: Mut P | Mut Q | Int) [] -> None {
    bump(u) over Mut P | Mut Q else { return }
    let v = u
    //~ refused[rs-opt-borrow:mut-copy]
    grow(v)
    v = Mut Q { s: "x" }
}

fn main() [use] {
    let m: Mut P | Mut Q | Int = Mut P { n: 1 }
    after(m)
}

type AnyPQInt = Mut P | Mut Q | Int

//--- rectangles_pairs_and_consuming_leaves_copy_nothing
// A leaf typed at several arms (`Json`), one at an arm pair from `(*, *)`
// over kept parameters, and a leaf taking its subject by move: each reads
// the value where it stands.
//~ !emits: .clone()
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn shown(u: Json | Str) [] -> Str { return show(u) over Json | Str }

fn Num.rank(x: Num) [] -> Int { return 0 }
fn Txt.rank(x: Txt) [] -> Int { return 1 }
fn Nul.rank(x: Nul) [] -> Int { return 2 }
fn Str.rank(x: Str) [] -> Int { return 3 }
fn Json.rank(x: Json) [] -> Int { return rank(x) over * }
fn Num.kc(a: Num, b: Num) [] -> Int { return cmp(a.value, b.value) }
fn Str.kc(a: Str, b: Str) [] -> Int { return cmp(a, b) }
fn kc<A, B>(a: A, b: B, ?rank: (x: A) -> Int, ?rank: (x: B) -> Int) [] -> Int { return cmp(rank(a), rank(b)) }
fn key_cmp(a: Json | Str, b: Json | Str) [] -> Int { return kc(a, b) over (*, *) }

fn Json.eat(j: Json) [] -> Int => !j { return 1 }
fn Str.eat(s: Str) [] -> Int => !s { return 2 }
fn fed(u: Json | Str) [] -> Int => !u { return eat(u) over Json | Str }

struct Box { v: Json | Str }
fn Json.stash(j: Json) [] -> Box => !j { return Box { v: j } }
fn Str.stash(s: Str) [] -> Box => !s { return Box { v: s } }

fn main() [use] {
    use StdConsole()
    let u: Json | Str = Txt { value: "t" }
    let w: Json | Str = "w"
    println("${shown(u)} ${key_cmp(u, w)} ${eat(w) over Json | Str} ${fed(Num { value: 2 })}")
    let z: Json | Str = Nul {}
    let b = stash(z) over Json | Str
    println(show(b.v) over Json | Str)
}

type JsonOrStr = Json | Str
