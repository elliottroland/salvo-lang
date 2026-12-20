// [type-widen] [type-union] A union changes into another union only where
// the program says so: narrowed, or rebuilt into another
// ceiling's arms, at a call's argument (a handler's construction and a send's
// payload included) or an assignment to a local is `type-widen:explicit`, and
// `::` converts it. A subset widened inside its own ceiling is no change and
// needs nothing [union-widen]. A union that fits a parameter that is no union
// only arm by arm is `type-union:no-whole`, at a call by name, through a fn
// value and through the enclosing fn's own implicits. Lifting a value that is
// no union, returns, annotated `let`s, fields, element writes and joins stay
// implicit, and so does a lift into an `Option` [option-arms] (`A | B` into
// `(A | B)?` is its `Some`); an interpolation runs per arm.

//--- widening_at_a_call
// Two provenance claims of this file: std's `Ok Int | Err Str` is `Result<Int, Str>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
struct A { n: Int }
struct B { s: Str }
struct C {}

fn wide(v: A | B | C) [] -> Int { return 1 }
fn maybe(v: (A | B)?) [] -> Int { return 2 }
// Provenance claims are claims on a type, never tags: each set is held by a declaration of its arms.
type Calls = Good A | Good B | Bad Str
type Grouped = Good AnyABC | Bad Str
type GoodBad = Good Int | Bad Str
fn grouped(v: Grouped) [] -> Int { return 3 }
fn pick(v: A | B | C) [] -> Int { return 4 }
fn Str.pick(v: Str) [] -> Int { return 5 }
// Per-arm candidates do not make the widening a dispatch.
fn spread(v: A | B | C) [] -> Int { return 6 }
fn A.spread(v: A) [] -> Int { return 7 }
fn B.spread(v: B) [] -> Int { return 8 }

fn calls(u: A | B, o: Calls) [] -> Int => !o {
    // Inside the one ceiling, `A | B` is `A | B | C` already: no `::`, which is a legal no-op.
    let _w = wide(u)
    // Into its `Option` it is lifted into `Some`: no `::`.
    let _n = maybe(u)
    // Another union's arms regrouped (`Good A` into `Good AnyABC`) are a rebuild, as for tags.
    //~ error[call-resolve:no-overload]
    let _g = grouped(o)
    let _p = pick(u)
    let _s = spread(u)
    return wide(u ::) + maybe(u ::) + grouped(o ::) + pick(u ::) + spread(u ::)
}

// Claims dropped and an arm added at once, and a written type that is not the
// parameter's, are changes too; so is a call through a fn value.
fn read() [] -> GoodBad { return good(1) }
fn either(v: Int | Str | Bool) [] -> Int { return 9 }
fn takes(n: Int) [] -> Int { return n }

fn other_changes(u: A | B, f: (v: A | B | C) -> Int) [] -> Int {
    // A declared union into another is a rebuild, as at `grouped` above.
    //~ error[call-resolve:no-overload]
    let _e = either(read())
    let _a = wide(u :: A | B)
    //~ error[call-resolve:no-overload]
    let _t = takes(read() :: GoodBad)
    let _f = f(u)
    return either(read() ::) + wide(u :: A | B | C) + f(u ::)
}

// A value that is no union is lifted into one; a union passed whole, or
// into the declared type a narrowing came from with `::`, converts nothing
// it should not.
fn lifts(a: A, u: A | B | C) [] -> Int {
    let _n = maybe(a) + maybe(None) + wide(C {})
    if u is A | B {
        return wide(u ::)
    }
    return wide(u)
}

type AnyABC = A | B | C
type IntStrBool = Int | Str | Bool

//--- handler_construction_and_send_payload
struct A { n: Int }
struct B { s: Str }
struct C {}
// A message holds a whole union: a subset has no checked wire form yet.
type AB = A | B

effect Hold {
    fn held() -> Int
}

handler Holding(v: A | B | C) for Hold {
    fn held() -> Int { return 1 }
}

fn constructions(u: AB, w: AB) [use] -> Int
=> !u, !w {
    //~ error[type-widen:explicit]
    use Holding(u)
    use Holding(w ::)
    return held()
}

actor effect Sink {
    send fn take(v: A | B | C) => !v
    send fn relay(v: AB, w: AB) => !v, !w
}

handler Sinking() for Sink {
    mailbox { capacity: 4 }

    send fn take(v: A | B | C) {}

    send fn relay(v: AB, w: AB) {
        // [union-nominal] `AB` is a union of its own, which a send takes only
        // rebuilt as `AnyABC`.
        //~ error[call-resolve:no-overload]
        take@self(v)
        take@self(w ::)
    }
}

type AnyABC = A | B | C

//--- assignment_to_a_local
struct A { n: Int }
struct B { s: Str }
struct C {}

struct Box canbe Mut { v: A | B | C }

fn read(b: Bool) [] -> A | B {
    if b { return A { n: 1 } }
    return B { s: "b" }
}

fn locals(flag: Bool) [] -> A | B | C {
    let w: A | B | C = C {}
    w = read(true)
    w = read(true)
    // A local whose type was inferred from its first value is held to it.
    let _i = wide()
    _i = read(false)
    _i = read(false)
    // Implicit: an annotated `let`, a field, an element and a join.
    let _l: A | B | C = read(true)
    let x = Mut Box { v: C {} }
    x.v = read(true)
    let xs = array_of<A | B | C>(C {})
    xs[0] = read(false)
    let _j: A | B | C = if flag { read(true) } else { C {} }
    // A tuple assignment: an element written in the literal is held to its
    // local; one a call answers cannot carry `::` and converts as before.
    let (p, q): (A | B | C, Int) = (C {}, 0)
    (p, q) = (read(true), 1)
    (p, q) = (read(true), 2)
    (p, q) = pair()
    let _pq = (p, q)
    // And a return.
    if flag {
        return w
    }
    return read(false)
}

fn wide() [] -> A | B | C { return C {} }
fn pair() [] -> (A | B, Int) { return (A { n: 1 }, 3) }

type AnyABC = A | B | C

//--- a_union_into_a_non_union
// Two provenance claims of this file: std's `Ok Int | Err Str` is `Result<Int, Str>`,
// whose `Ok` and `Err` are tags, not claims.
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T
fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }
fn bad<T canbe linear>(value: T) [] -> +Bad T => !value { return value }
// Two `Int` arms: `Good Int | Bad Int` would differ only by claims, which needs tags; `Other` is one.
type GoodBadInt = Good Int | Other Int
fn read() [] -> GoodBadInt { return good(1) }
fn takes(n: Int) [] -> Int { return n }

fn argument() [] -> Int {
    let xs = Mut List<Int>()
    //~ error[type-union:no-whole]
    xs.add(read())
    //~ error[qual-retype:missing-arms]
    xs.add(read() ::)
    //~ error[type-union:no-whole]
    let _t = takes(read())
    // A per-arm call is the way; `::` gives no union's payload to an `Int`.
    //~ error[type-union:no-whole]
    let _c = takes(read() ::) + (takes(read()) over *)
    //~ error[type-union:no-whole]
    let n: Int = read()
    return n + xs.size()
}

// An interpolation and an explicit call need `over`.
fn texts(u: GoodBadInt) [] -> Str {
    //~ error[interp-to-str:no-text]
    let _a = "${u}"
    // `Number`'s `to_str` takes the union only by widening it, and its tagged `Other Int` arm
    // has no arm of `Number`'s to go into.
    //~ error[type-widen:explicit]
    //~ error[union-arm-entry:no-arm]
    let _b = to_str(u)
    // (`u :: Int` merged two arms by dropping their claims; a tagged arm has no such conversion.)
    let c = to_str(u) over *
    return "${c}"
}

//--- through_a_fn_value_and_own_implicits
fn read() [] -> Result<Int, Int> { return Ok(1) }

struct Steps canbe Mut { at: Int }

fn through_a_local(f: (n: Int) -> Str) [] -> Str {
    let u = read()
    //~ error[type-union:no-whole]
    let _s = f(u)
    //~ error[qual-retype:missing-arms]
    return f(u ::)
}

fn compared(u: Result<Int, Int>, w: Result<Int, Int>, ?eq: (a: Int, b: Int) -> Bool) [] -> Bool {
    //~ error[type-union:no-whole]
    return u == w
}

fn shown<T>(u: Result<Int, Int>, ?to_str: (n: Int) -> Str) [] -> Str {
    //~ error[type-union:no-whole]
    let _s = to_str(u)
    // `Result`'s own `to_str` takes it whole, so a bare `::` converts nothing.
    return to_str(u ::)
}

// Two own implicits of one name: a bare `::` argument picks the one its
// subject converts to.
fn picked(u: Result<Int, Int>, ?label: (n: Int) -> Str, ?label: (s: Bool) -> Str) [] -> Str {
    //~ error[type-union:no-whole]
    let _l = label(u)
    //~ error[qual-retype:missing-arms]
    return "${label(u ::)}${label(true)}"
}

fn negated(u: Result<Int, Int>, ?neg: (n: Int) -> Int) [] -> Int {
    //~ error[type-union:no-whole]
    return -u
}

fn added(u: Result<Int, Int>, ?plus: (a: Int, b: Int) -> Int) [] -> Int {
    //~ error[type-union:no-whole]
    return u + 1
}

fn walked(u: Result<Int, Int>, ?iter: (n: Int) -> Mut Steps, ?next: (s: Mut Steps) -> Int?) [] -> None {
    //~ error[type-union:no-whole]
    for _x in u {
    }
}
