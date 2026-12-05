// [union-refusal] [op-safe-nav] [expr-safe-pipe] An operator, a field read
// and the link of a `?.` or a `?>` are never run per arm of a union. When
// nothing takes the union whole (an operator's function, a field of the
// union, a link's function over the kept arms) the refusal keeps its own id
// and asks for narrowing. A link whose function takes the kept arms whole is
// an ordinary call.

struct A { x: Int }
struct B { x: Int }
struct C { x: Int }

fn f(a: A) [] -> Int {
    return a.x
}

fn f(b: B) [] -> Int {
    return b.x
}

fn f(a: A, w: A) [] -> Int {
    return a.x + w.x
}

fn f(b: B, w: A) [] -> Int {
    return b.x + w.x
}

fn whole(v: A | B) [] -> Int {
    return 0
}

fn wider(v: A | B | C) [] -> Int {
    return 0
}

fn operators(l: Int | Long, o: Int | Str) [] -> None {
    //~ error[call-resolve:no-overload]
    let _a = l + 1
    //~ error[call-resolve:no-overload]
    let _b = -l
    //~ error[call-resolve:no-overload]
    let _c = 1 + o
}

fn fields(u: A | B) [] -> None {
    //~ error[struct-field-resolve:not-a-struct]
    let _a = u.x
}

fn links(u: A | B | None, w: A | B) [] -> None {
    //~ error[call-resolve:no-overload]
    let _a = u?.f()
    //~ error[call-resolve:no-overload]
    let _b = u ?> f(_)
    // A second union operand is not carved either.
    //~ error[call-resolve:no-overload]
    let _c = u?.f(w)
    //~ error[struct-field-resolve:not-a-struct]
    let _d = u?.x
}

fn whole_links(u: A | B | None) [] -> None {
    let _a = u?.whole()
    //~ type[Int?]
    type?(_a)
    let _b = u ?> whole(_)
    //~ type[Int?]
    type?(_b)
}

// A function over a larger union than the kept arms is not the kept union
// whole, and a link cannot write `::`: it is refused like any other.
fn wider_link(u: A | B | None) [] -> None {
    //~ error[type-widen:explicit]
    let _a = u?.wider()
}

fn narrowed(l: Int | Long, u: A | B, o: A | B | None) [] -> None {
    let _n = when l {
        is Int { l + 1 }
        is Long { (l + 1L).to_int() }
    }
    //~ type[Int]
    type?(_n)
    let _x = when u {
        is A { u.x }
        is B { u.x }
    }
    //~ type[Int]
    type?(_x)
    if o is A {
        let _p = o.x
    }
    let _r = when o {
        is A { f(o) }
        is B { f(o) }
        is None { 0 }
    }
    //~ type[Int]
    type?(_r)
}

type AnyABC = A | B | C
type IntOrStr = Int | Str
