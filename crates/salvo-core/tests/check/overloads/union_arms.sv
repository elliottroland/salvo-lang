// [union-refusal] An operator or a field read on a union operand that no
// callee or field takes whole is refused, asking for narrowing; a `?.` or
// `?>` link is refused the same way. A call is carved with `over`
// (`f(u) over *`); the union-wide callee wins; an optional is not dispatched
// over its `None`; implicits are not dispatched.

type AB = A | B
type IntOrStr = Int | Str

struct A { x: Int }
struct B { x: Str }
struct C { y: Int }
struct D { y: Str }

fn A.f(a: A) [] -> Int {
    return a.x
}

fn B.f(b: B) [] -> Str {
    return b.x.copy()
}

fn A.same(a: A) [] -> Int {
    return 1
}

fn B.same(b: B) [] -> Int {
    return 2
}

fn A.add(n: Int, a: A) [] -> Int {
    return n + a.x
}

fn B.add(n: Int, b: B) [] -> Str {
    return "${n}${b.x}"
}

fn Int.twice(n: Int) [] -> Int {
    return n * 2
}

fn Str.twice(s: Str) [] -> Str {
    return "${s}${s}"
}

// A union-wide callee wins over the per-arm ones.
fn size(v: A | B) [] -> Bool {
    return true
}

fn A.size(a: A) [] -> Int {
    return 1
}

fn B.size(b: B) [] -> Int {
    return 2
}

fn tag<T>(t: T) [] -> Str {
    return "t"
}

fn whole(v: AB) [] -> Int {
    return 0
}

fn make(n: Int) [] -> A | B {
    if n > 0 {
        return A { x: n }
    }
    return B { x: "b" }
}

fn accepted(u: A | B, named: AB, l: Int | Long) [] -> None {
    // A call, a dot call, a call whose union operand comes after a name.
    let _a = f(u) over *
    //~ type[Int | Str]
    type?(_a)
    let _b = u.f() over *
    //~ type[Int | Str]
    type?(_b)
    let k = 1
    let _c = add(k, u) over *
    //~ type[Int | Str]
    type?(_c)
    // Equal results are one arm.
    let _d = same(u) over *
    //~ type[Int]
    type?(_d)
    // The union-wide callee, a generic and a named union's fn take it whole.
    let _e = size(u)
    //~ type[Bool]
    type?(_e)
    let _f = tag(u)
    //~ type[Str]
    type?(_f)
    let _g = named.whole()
    //~ type[Int]
    type?(_g)
    // A receiver that is not a place is bound once.
    let _h = make(1).f() over *
    //~ type[Int | Str]
    type?(_h)
    // A field every arm declares is no field of the union; narrow first.
    //~ error[struct-field-resolve:not-a-struct]
    let _i = u.x
    //~ error[struct-field-resolve:not-a-struct]
    let _j = twice(u.x) over *
    // Operators are the calls they name, and are not run per arm.
    //~ error[call-resolve:no-overload]
    let _k = l + 1
    //~ error[call-resolve:no-overload]
    let _l = -l
    // A safe pipe's right side reads the kept arms as one value.
    let o: A | B | None = A { x: 2 }
    //~ error[call-resolve:no-overload]
    let _m = o ?> f(_)
    let _n = when l {
        is Int l_int { l_int + 1 }
        is Long l_long { l_long + 1L }
    }
    //~ type[Int | Long]
    type?(_n)
    let _p = when u {
        is A u_a { u_a.x }
        is B u_b { u_b.x }
    }
    //~ type[Int | Str]
    type?(_p)
}

// The namespaces only keep the four full names apart.
fn A.two(a: A, c: C) [] -> Int {
    return 1
}

fn Int.two(a: A, d: D) [] -> Int {
    return 2
}

fn B.two(b: B, c: C) [] -> Int {
    return 3
}

fn Str.two(b: B, d: D) [] -> Int {
    return 4
}

fn only(n: Int) [] -> Int {
    return n
}

fn side() [] -> Int {
    return 1
}

fn A.show(a: A) [] -> Str {
    return "a"
}

fn B.show(b: B) [] -> Str {
    return "b"
}

fn display<T>(t: T, ?show: (T) -> Str) [] -> Str {
    return show(t)
}

fn refused(u: A | B, v: C | D, w: A | C, o: Int?) [] -> None {
    // One arm has no overload: one diagnostic, naming it.
    //~ error[call-resolve:no-overload]
    let _a = w.f()
    //~ error[call-resolve:no-overload]
    let _b = f(w)
    // One arm is no struct with the field: the field's refusal.
    //~ error[struct-field-resolve:not-a-struct]
    let _c = w.x
    // Two union operands are one refusal, whatever the arms.
    //~ error[call-resolve:no-overload]
    let _d = two(u, v)
    // A union operand after one that computes is refused: `over` would
    // read it first.
    //~ error[call-resolve:no-overload]
    let _e = add(side(), u)
    // An optional is refused, not applied to its `None`.
    //~ error[call-resolve:no-overload]
    let _f = only(o)
    //~ error[call-resolve:no-overload]
    let _g = o + 1
    // No arm resolves: the refusal stands, once.
    //~ error[call-resolve:no-overload]
    let _h = u.twice()
    //~ error[call-resolve:no-overload]
    let _i = f(u, 1)
    // An implicit no candidate takes whole is filled per arm of a call carved with `over`.
    let _j = display(u) over *
}

struct M1 canbe Mut { x: Int }
struct M2 canbe Mut { x: Int }
type M12 = Mut M1 | Mut M2

// An assignment writes a place, so it is not dispatched: a field of a union
// is no place.
fn not_a_place(u: M12) [] -> None {
    //~ error[struct-field-resolve:not-a-struct]
    u.x = 1
    //~ error[struct-field-resolve:not-a-struct]
    u.x++
    //~ error[struct-field-resolve:not-a-struct]
    u.x += 2
}

struct O1 canbe Mut { items: List<Int> }
struct O2 canbe Mut { items: List<Int> }
type O12 = Mut O1 | Mut O2

fn grow(xs: Mut List<Int>) [] -> None {
    xs.add(1)
}

// An owned field read off each arm is no `Mut` handle, as it is not off one
// struct: nothing is mutated through it.
fn owned_fields(u: O12, one: Mut O1) [] -> None {
    //~ error[struct-field-resolve:not-a-struct]
    grow(u.items)
    //~ error[call-resolve:no-overload]
    grow(one.items)
}

// An arm that is itself a declared union reaches that union's function: on
// `Json | Str`, `seen(Json)` takes every `Json` arm and `seen(Str)` the rest
// (COMPLETED.md "Design record: unions and `over`", section 10, E1). A bare generic `seen_any<T>` beside the
// same two takes the union whole, so the arms' functions are not reached
// (E2); a hand-written `when` still reaches them. Today's behavior, recorded.
struct Num { n: Int }
struct Txt { t: Str }
type Json = Num | Txt

fn Json.seen(j: Json) [] -> Int {
    return 1
}

fn Str.seen(s: Str) [] -> Str {
    return s.copy()
}

fn Json.seen_any(j: Json) [] -> Int {
    return 1
}

fn Str.seen_any(s: Str) [] -> Str {
    return s.copy()
}

fn seen_any<T>(x: T) [] -> Bool {
    return true
}

fn sub_union_arms(u: Json | Str) [] -> None {
    let _r = seen(u) over *
    //~ type[Int | Str]
    type?(_r)
    let _g = seen_any(u)
    //~ type[Bool]
    type?(_g)
    let _h = when u {
        is Json u_json { seen_any(u_json) }
        is Str u_str { seen_any(u_str) }
    }
    //~ type[Int | Str]
    type?(_h)
}

type COrD = C | D
type AOrC = A | C

type JsonOrStr = Json | Str

type M1OrM2 = M1 | M2
type O1OrO2 = O1 | O2
