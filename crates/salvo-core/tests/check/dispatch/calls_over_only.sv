// [union-refusal] [call-over] A call by name (`f(u)`, `u.f()`) over a union
// that no function takes whole is not run per arm: it is the ordinary
// refusal, with a hint that names `over`. `over` carves it; a function that
// takes the union whole wins. A `?.` or `?>` link is refused the same way,
// asking for narrowing (`narrow_only.sv`).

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

fn whole(v: A | B) [] -> Int {
    return 0
}

fn A.two(a: A, c: C) [] -> Int {
    return 1
}

fn B.two(b: B, c: C) [] -> Int {
    return 2
}

fn pick() [] -> A | B {
    return A { x: 1 }
}

fn next() [] -> Int {
    return 1
}

fn A.add(n: Int, a: A) [] -> Int {
    return n + a.x
}

fn B.add(n: Int, b: B) [] -> Str {
    return "${n}${b.x}"
}

fn refused(u: A | B, w: A | B | C) [] -> None {
    //~ error[call-resolve:no-overload]
    let _a = f(u)
    //~ error[call-resolve:no-overload]
    let _b = u.f()
    //~ error[call-resolve:no-overload]
    let _c = f(pick())
    // An arm with no function is no better: the refusal stands.
    //~ error[call-resolve:no-overload]
    let _d = f(w)
    // A union operand after one that computes is not carved either: bind first.
    //~ error[call-resolve:no-overload]
    let _e = add(next(), u)
}

fn carved(u: A | B) [] -> None {
    let _a = f(u) over *
    //~ type[Int | Str]
    type?(_a)
    let _b = u.f() over A | B
    //~ type[Int | Str]
    type?(_b)
    let _c = f(u) over A | B
    //~ type[Int | Str]
    type?(_c)
}

fn whole_wins(u: A | B) [] -> None {
    let _a = whole(u)
    //~ type[Int]
    type?(_a)
    let _b = u.whole()
    //~ type[Int]
    type?(_b)
}

fn two_unions(u: A | B, v: C | D) [] -> None {
    //~ error[call-resolve:no-overload]
    let _a = two(u, v)
    let _b = two(u, C { y: 1 }) over *
    //~ type[Int]
    type?(_b)
}

fn takes(n: Int) [] -> Int {
    return n
}

fn read() [] -> Result<Int, Int> {
    return Ok(1)
}

// Every arm reaching one function that takes no union is the arm-wise fit.
fn arm_wise() [] -> None {
    //~ error[type-union:no-whole]
    let _a = takes(read())
    //~ error[type-union:no-whole]
    let _b = takes(read() ::)
    let _c = takes(read()) over *
}

type AnyABC = A | B | C
type IntOrStr = Int | Str
type COrD = C | D

//--- effect_members_are_calls_too
// A call of an effect's member is carved with `over` like any other.
struct A { x: Int }
struct B { x: Str }

effect ShowA {
    fn show(a: A) -> Int => a
}

effect ShowB {
    fn show(b: B) -> Int => b
}

fn uses(u: A | B) [ShowA, ShowB] -> None {
    //~ error[call-resolve:no-overload]
    let _a = show(u)
    let _b = show(u) over *
    //~ type[Int]
    type?(_b)
}

type AOrB = A | B
