// [over-fn-value] `f over P` as a call's argument stands for the lambda
// `(x1, …, xn) -> f(x1, …, xn) over P`, typed by the parameter it is passed
// to, exactly as that untyped lambda is. Which function each leaf reaches is
// asserted in `over_tests.rs`, and run in `salvo-cli/tests/run/functions/over.sv`.

//--- accepted
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

over Key = Json | *

fn eq(a: Json, b: Json) [] -> Bool { return a is Txt && b is Txt }
fn show(j: Json) [] -> Str { return "json" }
fn show(s: Str) [] -> Str { return "str" }
fn pad(s: Int, n: Int) [] -> Str { return "i" }
fn pad(s: Str, n: Int) [] -> Str { return "s" }

fn same<T>(a: T, b: T, ?eq: (x: T, y: T) -> Bool) [] -> Bool { return eq(a, b) }
fn apply<T, R>(x: T, g: (v: T) -> R) [] -> R { return g(x) }
fn never(x: Json | Str, y: Json | Str) [] -> Bool { return false }
fn check(a: Json | Str, b: Json | Str, cmp: (x: Json | Str, y: Json | Str) -> Bool = never) [] -> Bool { return cmp(a, b) }
fn padded(u: Int | Str, f: (x: Int | Str, n: Int) -> Str) [] -> Str { return f(u, 2) }

// An implicit, with an `else` for the cross-part pairs.
fn implicit(t1: Json | Str, t2: Json | Str) [] -> Bool {
    return same(t1, t2, eq = eq over Json | Str else { false })
}

// A named argument that is not an implicit, and a named part list.
fn named(t1: Json | Str, t2: Json | Str) [] -> Bool {
    return check(t1, t2, cmp = eq over Key else { false })
}

// A positional argument whose type an earlier argument binds.
fn positional(u: Json | Str) [] -> Str {
    return apply(u, show over Json | Str)
}

// The positions are the parameters of a union type: one here.
fn one_position(u: Int | Str) [] -> Str {
    return padded(u, pad over Int | Str)
}

// [call-over-leaf] A carved function's leaves are `over` leaves too: one that hands its
// part back to the enclosing function, which takes the whole union, is refused once.
fn recurse(j: Json | Str) [] -> Str {
    //~ error[call-over:whole-union]
    return apply(j, recurse over Json | Str)
}

// Generated parameter names hide no local and repeat none.
fn locals(x: Json | Str, y: Json | Str) [] -> Bool {
    let x1 = x
    return same(x1, y, eq = eq over Json | Str else { false })
}

// A generic slot inside a generic function: its own `T` is an opaque
// position, where `*` takes the value as it is.
fn show_any<T>(x: T) [] -> Str { return "any" }
fn generic<T>(x: T) [] -> Str {
    return apply(x, show_any over *)
}

// An operand of an `over` call, which is no position: checked in each leaf,
// at the leaf's parameter type.
fn hand(u: Json, g: (v: Json | Str) -> Str) [] -> Str { return g(u ::) }
fn hand(u: Str, g: (v: Json | Str) -> Str) [] -> Str { return g(u) }
fn operand(u: Json | Str) [] -> Str {
    return hand(u, show over Json | Str) over Json | Str
}

// A mistake in that call is its own, said once.
fn operand_arity(u: Json | Str) [] -> Str {
    //~ error[call-over:arity]
    return hand(u, show over Json | Str) over (Json, Str)
}

type IntOrStr = Int | Str

type JsonOrStr = Json | Str

//--- callees
// `module/f`, an effect member, a namespaced fn, an implicit parameter of
// the enclosing fn and a fn-typed local as the callee.
namespace Geo {
    fn area(s: Int) [] -> Int { return s }
    fn area(s: Str) [] -> Int { return 0 }
}

effect Pipe {
    fn shut(handle: Int) -> Str => handle
    fn shut(handle: Str) -> Str => handle
}

fn text(i: Int) [] -> Str { return "i" }
fn text(s: Str) [] -> Str { return "s" }
fn apply<T, R>(x: T, g: (v: T) -> R) [] -> R { return g(x) }

fn scoped(u: Int | Str) [] -> Str {
    //~ warning[fn-overload-at:not-needed]
    return apply(u, main/text over Int | Str)
}

fn piped(u: Int | Str, g: (v: Int | Str) [Pipe] -> Str) -> Str { return g(u) }
fn member(u: Int | Str) [Pipe] -> Str {
    return piped(u, Pipe.shut over Int | Str)
}

fn spaced(u: Int | Str) [] -> Int {
    return apply(u, Geo.area over Int | Str)
}

// An implicit of the enclosing fn fitting every leaf, and one fitting only
// the `Str` leaf, whose `Int` leaf reaches the visible `text`.
fn every(u: Int | Str, ?text: (x: Int | Str) -> Str) [] -> Str {
    return apply(u, text over Int | Str)
}

fn some(u: Int | Str, ?text: (x: Str) -> Str) [] -> Str {
    return apply(u, text over Int | Str)
}

fn local(u: Int | Str, h: (x: Int | Str) -> Str) [] -> Str {
    return apply(u, h over Int | Str)
}

// [fn-overload-rank] A shorthand counts as a lambda before its arity is
// known: the overload that cannot take a fn value is out.
fn g(x: Int) [] -> Str { return "int" }
fn g(f: (v: Int | Str) -> Str) [] -> Str { return f(1) }

fn picks() [] -> Str {
    return g(text over Int | Str)
}

type IntOrStr = Int | Str

//--- refusals
struct A {}
struct B {}

fn show(a: A) [] -> Str { return "a" }
fn show(b: B) [] -> Str { return "b" }
fn apply<T, R>(x: T, g: (v: T) -> R) [] -> R { return g(x) }
fn apply2<T, R>(g: (v: T) -> R, x: T) [] -> R { return g(x) }
fn hold<T>(x: T) [] -> Str { return "h" }
fn pick(f: (v: A | B) -> Str) [] -> Str { return "1" }
fn pick(f: (v: A | B, w: Int) -> Str) [] -> Str { return "2" }

// Only as a call's argument.
fn place(u: A | B) [] -> Str {
    //~ error[call-over:fn-value-place]
    let _h = show over A | B
    return "x"
}

// The name must name a function: a field read that is no namespace path.
struct Box { f: (v: A | B) -> Str }
fn callee(b: Box, u: A | B) [] -> Str {
    //~ error[call-over:fn-value-callee]
    return apply(u, b.f over A | B)
}

// The slot's function type must be known: bound only by a later argument,
// a bare `T`, or the overloads disagreeing on it.
fn untyped(u: A | B) [] -> Str {
    //~ error[call-over:fn-value-untyped]
    let a = apply2(show over A | B, u)
    //~ error[call-over:fn-value-untyped]
    let b = hold(show over A | B)
    //~ error[call-over:fn-value-untyped]
    let c = pick(show over A | B)
    return "${a}${b}${c}"
}

type AOrB = A | B

//--- identity
// [cmp-carry] At a position that carries a function's identity, refused as
// a lambda is.
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul

fn eq(a: Json, b: Json) [] -> Bool { return a is Txt && b is Txt }
fn hash(j: Json) [] -> Long { return 1L }

fn keys() [] -> Int {
    //~ error[call-over:fn-value-identity]
    //~ error[call-over:fn-value-identity]
    let s: Mut Set<Json | Str> = Mut Set(hash = hash over Json | Str, eq = eq over Json | Str else { false })
    return size(s)
}

type JsonOrStr = Json | Str

//--- sends
// [actor-self-send] No send goes through `over`, as the shorthand either;
// a send consumes its argument, which the slot keeps.
actor effect Counter {
    send fn bump(n: Int | Str) => !n
}

fn poke_with(u: Int | Str, g: (v: Int | Str) [Counter] -> None) -> None { g(u) }

fn poke(u: Int | Str) [Counter] -> None {
    //~ error[call-over:send]
    //~ error[call-over:fn-value-consumes]
    poke_with(u, bump over Int | Str)
}

type IntOrStr = Int | Str
