// [call-union-arms] [call-over] A call by name (`f(u)`, `u.f()`) over a union
// that no function takes whole is not run per arm: it is the ordinary
// refusal, with a hint that names `over`. `over` carves it; a function that
// takes the union whole wins; the link of a `?.` or a `?>` is still run per
// kept arm.

struct A { x: Int }
struct B { x: Str }
struct C { y: Int }
struct D { y: Str }

fn f(a: A) [] -> Int {
    return a.x
}

fn f(b: B) [] -> Str {
    return b.x.copy()
}

fn whole(v: A | B) [] -> Int {
    return 0
}

fn two(a: A, c: C) [] -> Int {
    return 1
}

fn two(b: B, c: C) [] -> Int {
    return 2
}

fn pick() [] -> A | B {
    return A { x: 1 }
}

fn next() [] -> Int {
    return 1
}

fn add(n: Int, a: A) [] -> Int {
    return n + a.x
}

fn add(n: Int, b: B) [] -> Str {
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

fn links(o: A | B | None) [] -> None {
    let _a = o?.f()
    //~ type[(Int | Str)?]
    type?(_a)
    let _b = o ?> f(_)
    //~ type[(Int | Str)?]
    type?(_b)
}

fn takes(n: Int) [] -> Int {
    return n
}

fn read() [] -> Ok Int | Err Int {
    return ok(1)
}

// Every arm reaching one function that takes no union is the arm-wise fit.
fn arm_wise() [] -> None {
    //~ error[type-union:no-whole]
    let _a = takes(read())
    let _b = takes(read() ::)
    let _c = takes(read()) over *
}

//--- effect_members_are_calls_too
// A call of an effect's member is carved with `over` like any other.
struct A { x: Int }
struct B { x: Str }

effect Show {
    fn show(a: A) -> Int => a
    fn show(b: B) -> Int => b
}

fn uses(u: A | B) [Show] -> None {
    //~ error[call-resolve:no-overload]
    let _a = show(u)
    let _b = show(u) over *
    //~ type[Int]
    type?(_b)
}
