// [call-over] [call-over-cells] What an `over` call's subjects and other
// operands are, and how they are read: each subject once, in written order,
// tested in place when it is a local's place and bound to a name first when
// it is computed; every other operand checked in each leaf, at the type the
// leaf's parameter gives it, exactly as in the hand-written `when`.

//--- subjects
struct Num { value: Int }
struct Txt { value: Str }
struct Nul {}
type Json = Num | Txt | Nul
struct Holder { j: Json | Str }
struct PA { x: Json | Str }
struct PB { x: Json | Str }

fn Json.show(j: Json) [] -> Str { return "json" }
fn Str.show(s: Str) [] -> Str { return "str" }
fn Nul.show(n: None) [] -> Str { return "none" }
fn show<T>(x: T) [] -> Str { return "generic" }
fn Int.takes(u: Int, xs: Mut List<Int>) [] -> Int { return 1 }
fn Str.takes(u: Str, xs: Mut List<Int>) [] -> Int { return 2 }
fn Json.apply(u: Json, g: (x: Json) -> Str) [] -> Str { return g(u) }
fn Str.apply(u: Str, g: (x: Str) -> Str) [] -> Str { return g(u) }
fn pick() [] -> Json | Str { return "x" }
fn lit(s: "a" | "b") [] -> Int { return 1 }
fn Int.lit(n: Int) [] -> Int { return 2 }
fn pair(a: Json | Str, b: Json | Str) [] -> Str { return "p" }

// The operands that are not subjects take the leaf's parameter type.
fn typed_in_leaves(u: Int | Str, j: Json | Str) [] -> Int {
    let a = takes(u, Mut List()) over Int | Str
    let b = apply(j, (x) -> show(x)) over Json | Str
    return a + b.size()
}

// A function on the named `Json` is reached from the leaf narrowed to its
// arms, though a generic `show<T>` is in scope.
fn named_union(u: Json | Str) [] -> Str {
    return show(u) over Json | Str
}

// `None` is an arm like any other.
fn none_arm(u: Json | Str | None) [] -> Str {
    return show(u) over Json | Str | None
}

// A narrowed operand is carved at its narrowed type.
fn narrowed(u: Json | Str | None) [] -> Str {
    if u is None {
        return ""
    }
    return show(u) over Json | Str
}

// A fn-typed local as the callee.
fn local(u: Json | Str, h: (x: Json | Str) -> Str) [] -> Str {
    return h(u) over Json | Str
}

// A field place is tested in place.
fn field(b: Holder) [] -> Str {
    return show(b.j) over Json | Str
}

// A field read through a union is refused: narrow it first, and the field of
// each arm is a place there.
fn dispatched_field(p: PA | PB) [] -> Str {
    //~ error[struct-field-resolve:not-a-struct]
    let _bad = show(p.x) over Json | Str
    return when p {
        //~ error[union-arm-reading:payload-read]
        is PA { show(p.x) over Json | Str }
        //~ error[union-arm-reading:payload-read]
        is PB { show(p.x) over Json | Str }
    }
}

// A computed subject is bound once before the chain.
fn computed() [] -> Str {
    return show(pick()) over Json | Str
}

// A literal-arm union.
type Lit = "a" | "b" | Int

fn literals(s: Lit) [] -> Int {
    return lit(s) over "a" | "b" | Int
}

// `else { return }` leaves the subject narrowed after the call, as `if … else
// { return }` does; the `else` sees it un-narrowed.
fn after(u: Json | Str) [] -> Str {
    show(u) over Json else {
        //~ type[Json | Str]
        type?(u)
        return "early"
    }
    //~ type[JsonOrStr.Json]
    type?(u)
    return "late"
}

// [call-over-leaf] A leaf reaching the enclosing function, which takes the whole union, is
// refused once (a written-out `when` would only warn).
fn recurse(j: Json | Str) [] -> Str {
    //~ error[call-over:whole-union]
    return recurse(j) over Json | Str
}

// The evaluation-order rules: a computed subject must come first, and
// what precedes a subject is a place or a literal.
fn order(u: Json | Str) [] -> Str {
    //~ error[call-over:order]
    let a = pair(u, pick()) over Json | Str else { "" }
    return a
}

fn count() [] -> Int { return 1 }
fn Json.tag(n: Int, j: Json) [] -> Str { return "json" }
fn Str.tag(n: Int, s: Str) [] -> Str { return "str" }
fn Num.tag(j: Json, n: Int) [] -> Str { return "json" }
fn Txt.tag(s: Str, n: Int) [] -> Str { return "str" }

// A call before the subject would run before the test reads it: refused.
// After the last subject it runs in the leaf, after the tests, as written.
fn order_call(u: Json | Str) [] -> Str {
    //~ error[call-over:order]
    let a = tag(count(), u) over Json | Str
    let b = tag(u, count()) over Json | Str
    return "${a}${b}"
}

type IntOrStr = Int | Str
type PAOrPB = PA | PB

type JsonOrStr = Json | Str

//--- callees
// [effect-at] A `@`-scoped callee and an effect member, and a namespaced
// function (the namespace is not an operand).
namespace Geo {
    fn area<T>(s: T) [] -> Int { return 0 }
}

effect Pipe {
    fn shut<T>(handle: T) -> Str => handle
}

fn Int.text(i: Int) [] -> Str { return "i" }
fn Str.text(s: Str) [] -> Str { return "s" }

// A `@` no leaf needs is said once.
fn scoped(u: Int | Str) [] -> Str {
    //~ warning[fn-overload-at:not-needed]
    return main/text(u) over Int | Str
}

// One said of the `else`, checked once, is said.
fn scoped_else(u: Int | Str | None) [] -> Str {
    return text(u) over Int | Str else {
        //~ warning[fn-overload-at:not-needed]
        main/text(1)
    }
}

fn member(u: Int | Str) [Pipe] -> Str {
    return Pipe.shut(u) over Int | Str
}

fn spaced(u: Int | Str) [] -> Int {
    return Geo.area(u) over Int | Str
}

type IntOrStr = Int | Str

//--- linear
// [linear-union-arm] A linear subject consumed in one leaf and kept in
// another settles as the hand-written `when` does; consumed in every leaf,
// the trap `else` (which cannot run) owes nothing.
linear struct Lines { name: Str }

fn Lines.close_or<E>(l: Result<Lines, E>.Ok Lines) -> None => !l {}
fn Str.close_or<T canbe linear>(e: Result<T, Str>.Err Str) -> None {}
fn Lines.spend<E canbe linear>(l: Result<Lines, E>.Ok Lines) -> None => !l {}
fn Result.spend<T canbe linear>(l: Result<T, Lines>.Err Lines) -> None => !l {}

fn settle(r: Result<Lines, Str>) -> None => !r {
    close_or(r) over Result<Lines, Str>.Ok Lines | Result<Lines, Str>.Err Str
}

fn spent(r: Result<Lines, Lines>) -> None => !r {
    spend(r) over Result<Lines, Lines>.Ok Lines | Result<Lines, Lines>.Err Lines
}

// [fn-must-return] A chain whose every leaf diverges, its trap included,
// diverges.
fn Int.stop(j: Int) [] -> Never { unreachable!() }
fn Str.stop(s: Str) [] -> Never { unreachable!() }

fn stops(u: Int | Str) [] -> Int {
    stop(u) over Int | Str
}

// [expr-dead-code] What follows a chain that always diverges never runs.
fn stops_early(u: Int | Str) [] -> Int {
    stop(u) over Int | Str
    //~ warning[expr-dead-code:unreachable]
    return 1
}

fn Int.stop_or(j: Int) [] -> Never { unreachable!() }
fn Str.stop_or(s: Str) [] -> None {}

// A chain with a leaf that returns is no exit: the code after it runs.
fn stops_partly(u: Int | Str) [] -> Int {
    stop_or(u) over Int | Str
    return 1
}

// A branch ending in a chain that always diverges leaves the condition's
// narrowing after the `if`; one ending in a chain that may return does not.
fn exits_narrow(p: Int | Str, u: Int | Str) [] -> Int {
    if p is Int {
        stop(u) over Int | Str
    }
    //~ type[IntOrStr.Str]
    type?(p)
    return 0
}

fn exits_not(p: Int | Str, u: Int | Str) [] -> Int {
    if p is Int {
        stop_or(u) over Int | Str
    }
    //~ type[Int | Str]
    type?(p)
    return 0
}

type IntOrStr = Int | Str

//--- a_result_position_beside_a_legacy_position
// [union-claim-arm] In a tuple `over`, a part over a `Result` position reads `Ok` as its tag, and
// a provenance qualifier is always the claim.
struct Eof {}

provenance qualifier Valid<T> for T
type ValidOrEof = Valid Int | Eof

fn Valid.pairing<E>(a: Result<Int, E>.Ok, b: Valid Int) [] -> Int { return 1 }
fn Eof.pairing<E>(a: Result<Int, E>.Ok, b: Eof) [] -> Int { return 2 }
fn Str.pairing<T>(a: Result<T, Str>.Err, b: Valid Int | Eof) [] -> Int { return 3 }

fn pairs(r: Result<Int, Str>, l: Valid Int | Eof) [] -> Int {
    return pairing(r, l) over (Result<Int, Str>.Ok Int, Valid Int) | (Result<Int, Str>.Ok Int, Eof) | (Result<Int, Str>.Err Str, *)
}

//--- a_leaf_takes_a_strict_part_of_the_union
// [call-over-leaf] A leaf may take a proper subset of the union's arms, the arm, or its payload;
// with two split operands, one taken so is enough.
type Num3 = Int | Long | Str

fn kind(n: Num3.(Int | Long)) [] -> Str { return "number" }
fn Str.kind(s: Str) [] -> Str { return "text" }
fn all(n: Num3) [] -> Str { return kind(n) over * }

fn pair(a: Num3.(Int | Long), b: Num3) [] -> Int { return 1 }
fn Str.pair(a: Str, b: Num3) [] -> Int { return 2 }
fn both(a: Num3, b: Num3) [] -> Int { return pair(a, b) over (*, *) }

//--- a_leaf_resolves_as_its_when_would_and_is_refused_when_that_takes_the_whole_union
// [call-over-leaf] The concrete `describe(V)` outranks the generic, as in the written `when`, so
// the leaves would take all of `V`: refused, not resolved to the generic instead.
struct Pt { x: Int }
type V = Pt | Str
type W = Pt | Str | Bool

fn V.describe(v: V) [] -> Str { return "v" }
fn describe<T>(x: T) [] -> Str { return "t" }
fn g(v: V) [] -> Str {
    //~ error[call-over:whole-union]
    return describe(v) over *
}

// A function of another union that takes the arm by converting it hands nothing back.
fn wide(w: W) [] -> Str { return "w" }
fn h(v: V) [] -> Str { return wide(v) over * }

// A leaf into `V?` takes the whole of `V` and is refused like a leaf into `V`.
fn maybe(o: V?) [] -> Str { return "m" }
fn k(v: V) [] -> Str {
    //~ error[call-over:whole-union]
    return maybe(v) over *
}

// A written-out `when` keeps only the recursion warning.
fn r(v: V) [] -> Str => v {
    return when v {
        is Pt {
            //~ warning[fn-recursion-same:same-values]
            r(v)
        }
        is Str { "s" }
    }
}
