// [call-over] [call-over-cells] An `over` call runs as the condition chain it
// expands to: each subject tested once, in written order, and each leaf an
// ordinary call at the arms its head selects. What the checker accepts and
// refuses is check data (`salvo-core/tests/check/over/`).

//--- the_carved_parts_reach_their_own_functions
// A generic `show<T>` takes the whole union as written; `over` reaches the
// functions on each part. A part with no call of its own goes to `else`.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn show<T>(x: T) [] -> Str { return "generic" }

fn Int.pad(s: Int, n: Int) [] -> Str { return "int ${s + n}" }
fn Str.pad(s: Str, n: Int) [] -> Str { return "str ${s}${n}" }

fn Json.label(j: Json) [] -> Str { return "json" }
fn Str.label(s: Str) [] -> Str { return "str" }

fn Json.desc(x: Json) [] -> Str { return "json" }
fn desc(x: Str?) [] -> Str { return "str?" }

fn main() [use] {
    use StdConsole()
    let u: Json | Str = Num { value: 1 }
    let s: Json | Str = "x"
    println("${show(u) over Json | Str} ${show(s) over Json | Str} ${show(u)}")
    println(show(u) over Json else { "else" })
    println(show(s) over Json else { "else" })
    // `2` is not a union: one position.
    let i: Int | Str = 3
    println(pad(i, 2) over Int | Str)
    // A dot call: the receiver is the first position.
    println("${u.label() over Json | Str} ${s.label() over Json | Str}")
    // A `Str?` part takes `None` with `Str`.
    let o: Json | Str | None = None
    let p: Json | Str | None = Nul {}
    println("${desc(o) over Json | Str?} ${desc(p) over Json | Str?}")
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str
//= stdout
//= json str generic
//= json
//= else
//= int 5
//= json str
//= str? json

//--- an_implicit_lambda_carves_its_arguments
// The `eq` a generic is given compares the `Json` parts with `Json`'s own
// `eq`, and different parts as unequal.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) [] -> Bool { return true }

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool { return eq(a, b) }

fn main() [use] {
    use StdConsole()
    let u: Json | Str = Num { value: 1 }
    let n: Json | Str = Nul {}
    let s: Json | Str = "x"
    let t: Json | Str = "x"
    let by = (x: Json | Str, y: Json | Str) -> eq(x, y) over Json | Str else { false }
    println("${same(u, n, eq = by)} ${same(u, s, eq = by)} ${same(s, t, eq = by)}")
    println("${same(u, n, eq = (x, y) -> eq(x, y) over Json | Str else { false })}")
}

type JsonOrStr = Json | Str
//= stdout
//= true false true
//= true

//--- a_keyed_set_and_an_ordering_by_parts
// The keys' `hash` and `eq` carve `Json` as one part, so its two keys are
// one; the ordering takes every pair of arms, `(*, *)`.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) [] -> Bool { return true }
fn hash(j: Json) [] -> Long { return 7 }

fn key_hash(k: Json | Str) [] -> Long { return hash(k) over Json | Str }
fn key_eq(a: Json | Str, b: Json | Str) [] -> Bool { return eq(a, b) over Json | Str else { false } }

fn Num.rank(x: Num) [] -> Int { return 0 }
fn Txt.rank(x: Txt) [] -> Int { return 1 }
fn Nul.rank(x: Nul) [] -> Int { return 2 }
fn Str.rank(x: Str) [] -> Int { return 3 }
fn Json.rank(x: Json) [] -> Int { return rank(x) over * }
fn Num.kc(a: Num, b: Num) [] -> Int { return cmp(a.value, b.value) }
fn Str.kc(a: Str, b: Str) [] -> Int { return cmp(a, b) }
fn kc<A, B>(a: A, b: B, ?rank: (x: A) -> Int, ?rank: (x: B) -> Int) [] -> Int { return cmp(rank(a), rank(b)) }
fn key_cmp(a: Json | Str, b: Json | Str) [] -> Int { return kc(a, b) over (*, *) }

fn main() [use] {
    use StdConsole()
    let keys = Mut Set<Json | Str>(hash = key_hash, eq = key_eq)
    add(keys, Num { value: 1 })
    add(keys, Txt { value: "t" })
    add(keys, "a")
    add(keys, "a")
    println("${size(keys)}")
    let a: Json | Str = Num { value: 1 }
    let b: Json | Str = Txt { value: "t" }
    let c: Json | Str = Num { value: 2 }
    let d: Json | Str = "a"
    let e: Json | Str = "b"
    let f: Json | Str = Nul {}
    println("${key_cmp(a, b)} ${key_cmp(b, a)} ${key_cmp(c, c)} ${key_cmp(d, e)} ${key_cmp(e, f)} ${key_cmp(f, f)}")
}

type JsonOrStr = Json | Str
//= stdout
//= 2
//= -1 1 0 -1 1 0

//--- a_keyed_set_by_a_named_part_list
// `hash` and `eq` carve the keys by one named list, declared and exported
// beside `Json`: `Json` as one part, so its two keys are one, and every
// other arm as it is.
// FILE: keys.sv
export struct Num { value: Int }
export struct Txt { value: Str }
export type Json = Num | Txt

export fn eq(a: Json, b: Json) [] -> Bool { return true }
export fn hash(j: Json) [] -> Long { return 7 }

export over Key = Json | *

// FILE: main.sv
import keys/Json
import keys/Num
import keys/Txt
import keys/eq
import keys/hash
import keys/Key

fn key_hash(k: Json | Str | Int) [] -> Long { return hash(k) over Key }
fn key_eq(a: Json | Str | Int, b: Json | Str | Int) [] -> Bool { return eq(a, b) over Key else { false } }

fn main() [use] {
    use StdConsole()
    let keys = Mut Set<Json | Str | Int>(hash = key_hash, eq = key_eq)
    add(keys, Num { value: 1 })
    add(keys, Txt { value: "t" })
    add(keys, "a")
    add(keys, "a")
    add(keys, 3)
    add(keys, 3)
    add(keys, 4)
    println("${size(keys)}")
}

type AnyJsonStrInt = Json | Str | Int
//= stdout
//= 4

//--- operands_are_read_once_and_typed_in_the_leaves
// A computed operand after the last subject runs once, in the leaf; an
// operand checked at the leaf's parameter type (`Mut List()`, a lambda) is
// built there.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.label(j: Json) [] -> Str { return "json" }
fn Str.label(s: Str) [] -> Str { return "str" }

fn Int.both(a: Int, n: Int) [] -> Str { return "int ${a} ${n}" }
fn Str.both(a: Str, n: Int) [] -> Str { return "str ${a} ${n}" }
fn next() [Console] -> Int {
    println("next")
    return 5
}

fn Int.takes(u: Int, xs: Mut List<Int>) [] -> Int {
    add(xs, u)
    return size(xs)
}
fn Str.takes(u: Str, xs: Mut List<Int>) [] -> Int { return 10 + size(xs) }
fn Json.apply(u: Json, g: (x: Json) -> Str) [] -> Str { return g(u) }
fn Str.apply(u: Str, g: (x: Str) -> Str) [] -> Str { return g(u) }

fn main() [use] {
    use StdConsole()
    let i: Int | Str = 4
    println(both(i, next()) over Int | Str)
    let a: Json | Str = Num { value: 1 }
    let s: Json | Str = "s"
    println("${takes(i, Mut List()) over Int | Str} ${apply(a, (x) -> label(x)) over Json | Str} ${apply(s, (x) -> label(x)) over Json | Str}")
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str
//= stdout
//= next
//= int 4 5
//= 1 json str

//--- a_computed_subject_is_bound_once
// A subject that is no variable is bound before the tests, so the call
// making it runs once; an inner `over` is such a subject of the outer one.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn pick(n: Int) [Console] -> Json | Str {
    println("pick ${n}")
    if n > 0 {
        return Num { value: n }
    }
    return "s"
}
fn Json.wrap(j: Json) [] -> Json | Str => !j { return j }
fn Str.wrap(s: Str) [] -> Json | Str { return "${s}!" }

fn main() [use] {
    use StdConsole()
    println(show(pick(1)) over Json | Str)
    println(show(pick(0)) over Json | Str)
    let a: Json | Str = "x"
    let n: Json | Str = Nul {}
    println("${show(wrap(a) over Json | Str) over Json | Str} ${show(wrap(n) over Json | Str) over Json | Str}")
}

type JsonOrStr = Json | Str
//= stdout
//= pick 1
//= json
//= pick 0
//= str
//= str json

//--- a_mut_operand_is_written_in_its_leaf
// A leaf's write through a `Mut` arm reaches the caller's value; `else {
// return }` leaves the subject narrowed after the call.
struct P canbe Mut { n: Int }
struct Q canbe Mut { s: Str }

fn P.bump(p: Mut P) [] -> None { p.n = p.n + 1 }
fn Q.bump(q: Mut Q) [] -> None { q.s = "${q.s}!" }
fn Int.bump(n: Int) [] -> None {}

fn grow(u: Mut P | Mut Q | Int) [] -> None {
    bump(u) over Mut P | Mut Q else { return }
    bump(u) over Mut P | Mut Q
}

fn P.show(p: P) [] -> Str { return "P ${p.n}" }
fn Q.show(q: Q) [] -> Str { return "Q ${q.s}" }
fn Int.show(n: Int) [] -> Str { return "Int ${n}" }

fn main() [use] {
    use StdConsole()
    let m: Mut P | Mut Q | Int = Mut P { n: 1 }
    bump(m) over Mut P | Mut Q | Int
    grow(m)
    println(show(m) over P | Q | Int)
    let k: Mut P | Mut Q | Int = Mut Q { s: "q" }
    bump(k) over Mut P | Mut Q | Int
    println(show(k) over P | Q | Int)
    let z: Mut P | Mut Q | Int = 3
    grow(z)
    println(show(z) over P | Q | Int)
}

type AnyPQInt = Mut P | Mut Q | Int
//= stdout
//= P 4
//= Q q!
//= Int 3

//--- a_linear_subject_and_an_else_with_an_effect
// A linear subject consumed in one leaf and kept in another; the `else`
// block runs once, for the cells no alternative claims.
linear struct Lines { name: Str }

fn Lines.close_or<E>(l: Result<Lines, E>.Ok Lines) [use] -> None => !l {
    use StdConsole()
    let Ok l_ok = l
    println("closed ${l_ok.name}")
}
fn Str.close_or<T canbe linear>(e: Result<T, Str>.Err Str) [use] -> None {
    use StdConsole()
    let Err m = e
    println("kept ${m}")
}

fn settle(r: Result<Lines, Str>) [] -> None => !r {
    close_or(r) over Result<Lines, Str>.Ok Lines | Result<Lines, Str>.Err Str
}

struct P { n: Int }
struct Q { s: Str }

fn P.show(p: P) [] -> Str { return "P ${p.n}" }
fn Q.show(q: Q) [] -> Str { return "Q ${q.s}" }

fn side(u: P | Q | Int) [use] -> Str {
    use StdConsole()
    return show(u) over P | Q else {
        println("else ran")
        "none"
    }
}

fn main() [use] {
    use StdConsole()
    settle(Ok(Lines { name: "a" }))
    settle(Err("b"))
    println(side(3))
    println(side(P { n: 2 }))
}

type AnyPQInt = P | Q | Int
//= stdout
//= closed a
//= kept b
//= else ran
//= none
//= P 2

//--- a_carved_function_value_reaches_each_parts_function
// [over-fn-value] `f over P` as an argument is the lambda calling `f` per
// part. It is not `f` passed by name: by name the whole-union `alike` is
// selected for every pair; carved, each pair reaches its part's own.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) [] -> Bool { return a is Txt && b is Txt }
fn Json.alike(a: Json, b: Json) [] -> Bool { return true }
fn Str.alike(a: Str, b: Str) [] -> Bool { return a == b }
fn alike(a: Json | Str, b: Json | Str) [] -> Bool { return false }
fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn Int.text(i: Int) [] -> Str { return "int" }
fn Str.text(s: Str) [] -> Str { return "str" }

namespace Geo {
    fn area<T>(s: T) [] -> Int { return 9 }
}

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool { return eq(a, b) }
fn apply<T, R>(x: T, g: (v: T) -> R) [] -> R { return g(x) }

// An implicit of the enclosing fn takes the leaves its arguments fit; the
// others reach the visible functions.
fn some(u: Int | Str, ?text: (x: Str) -> Str) [] -> Str { return apply(u, text over Int | Str) }
fn loud(s: Str) [] -> Str { return "loud" }

// The `else` is the lambda's: its `return` answers the lambda.
fn early(u: Json | Str) [] -> Str { return "${apply(u, show over Json else { return "early" })}!" }

fn main() [use] {
    use StdConsole()
    let t1: Json | Str = Txt { value: "a" }
    let t2: Json | Str = Txt { value: "b" }
    let s1: Json | Str = "x"
    println("${same(t1, t2, eq = eq over Json | Str else { false })} ${same(s1, s1, eq = eq over Json | Str else { false })} ${same(t1, s1, eq = eq over Json | Str else { false })}")
    println("${same(t1, t2, eq = alike)} ${same(t1, t2, eq = alike over Json | Str else { false })}")
    println("${apply(t1, show over Json | Str)} ${apply(s1, show over Json | Str)}")
    let n: Int | Str = 3
    println("${apply(n, Geo.area over Int | Str)} ${some(n, text = loud)} ${some("s", text = loud)}")
    let h: (x: Int | Str) -> Str = (x) -> "local"
    println(apply(n, h over Int | Str))
    println("${early(t1)} ${early(s1)}")
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str
//= stdout
//= true true false
//= false true
//= json str
//= 9 int loud
//= local
//= json! early!

//--- an_over_leaf_does_not_call_the_function_it_is_in
// [call-over] A leaf is an ordinary call at the arm it carves, so `area(s) over *` inside
// `fn area(s: Shape)` reaches `area(Circle)` and `area(Square)`, never `area(Shape)` again.
struct Circle { r: Int }
struct Square { side: Int }
type Shape = Circle | Square

fn Circle.area(c: Circle) [] -> Int { return c.r * 3 }
fn Square.area(q: Square) [] -> Int { return q.side * q.side }
fn Shape.area(s: Shape) [] -> Int { return area(s) over * }

fn main() [use] {
    use StdConsole()
    let a: Shape = Circle { r: 2 }
    let b: Shape = Square { side: 5 }
    println("${area(a)} ${area(b)}")
}
//= stdout
//= 6 25
