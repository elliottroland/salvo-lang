// [op-safe-nav-arms] [op-safe-nav] A `?.` link that no one callee takes the
// kept arms' union for is resolved on each kept arm: accepted when every arm
// resolves, refused once, naming the arms, when some do not.

type AB = A | B

struct A { x: Int }
struct B { x: Int }
struct C { y: Int }

fn f(a: A) [] -> Int {
    return a.x
}

fn f(b: B) [] -> Int {
    return b.x
}

fn add(a: A, n: Int) [] -> Int {
    return a.x + n
}

fn add(b: B, n: Int) [] -> Int {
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
    // Overloads per arm, with and without arguments.
    let _a = ab?.f()
    let _b = ab?.add(1)
    // A generic takes the union whole, as a named union's fn takes it.
    let _c = ab?.tag()
    let _d = named?.whole()
    let _e = named?.f()
}

fn refused(ab: A | B | None, ac: A | C | None) [] -> None {
    // One arm lacks an overload: one diagnostic, naming it.
    //~ error[op-safe-nav-arms:unresolved]
    let _a = ac?.f()
    // One kept struct lacks the field: the field's refusal, naming it.
    //~ error[struct-field-resolve:no-field]
    let _b = ac?.x
    // Resolving on no arm keeps the union-wide refusal.
    //~ error[call-resolve:no-overload]
    let _c = ab?.label()
    // An argument no arm's overload takes: reported once.
    //~ error[call-resolve:no-overload]
    let _d = ab?.add("one")
}
