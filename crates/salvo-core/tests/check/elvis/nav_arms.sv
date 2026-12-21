// [union-refusal] [op-safe-nav] A `?.` link is one call or field read on the
// kept arms' union: accepted when one callee takes it whole, refused (it is
// not run per arm) when only a function for each arm exists, and the
// refusal asks for narrowing.

type AB = A | B

struct A { x: Int }
struct B { x: Int }
struct C { y: Int }

fn A.f(a: A) [] -> Int {
    return a.x
}

fn B.f(b: B) [] -> Int {
    return b.x
}

fn A.add(a: A, n: Int) [] -> Int {
    return a.x + n
}

fn B.add(b: B, n: Int) [] -> Int {
    return b.x - n
}

fn tag<T>(t: T) [] -> Str {
    return "t"
}

fn whole(v: AB) [] -> Int {
    return 0
}

fn label(n: Int) [] -> Str {
    return "n${n}"
}

fn accepted(ab: A | B | None, named: AB?) [] -> None {
    // A generic takes the union whole, as a named union's fn takes it.
    let _c = ab?.tag()
    let _d = named?.whole()
}

fn refused(ab: A | B | None, named: AB?, ac: A | C | None) [] -> None {
    // Overloads per arm are not run per arm, with and without arguments.
    //~ error[call-resolve:no-overload]
    let _a = ab?.f()
    //~ error[call-resolve:no-overload]
    let _b = ab?.add(1)
    //~ error[call-resolve:no-overload]
    let _e = named?.f()
    // The field of each kept arm is no field of the union.
    //~ error[struct-field-resolve:not-a-struct]
    let _x = ab?.x
    // One kept struct lacks the function or the field.
    //~ error[call-resolve:no-overload]
    let _f = ac?.f()
    //~ error[struct-field-resolve:not-a-struct]
    let _g = ac?.x
    // Resolving on no arm keeps the union-wide refusal.
    //~ error[call-resolve:no-overload]
    let _h = ab?.label()
    // An argument no arm's overload takes: reported once.
    //~ error[call-resolve:no-overload]
    let _i = ab?.add("one")
}

type AOrC = A | C
