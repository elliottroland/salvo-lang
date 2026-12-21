// Overloads over a named union across namespaces: a payload is not its arm (`Int.f(Int)` beside
// `Number.Int.f(Number.Int)`), a literal union and its base are two types (Q86), and different
// instances of one generic union are two (Q87).

//--- a_payload_is_not_its_arm
// The kept pairs resolve as ranking says: a plain `Int` takes the payload's overload, a written arm
// or the whole union takes the union's, and a name narrowed to the arm is that arm, so it takes the union's overload too.
type Number = Int | Long | Double

fn Number.Int.f(n: Number.Int) [] -> Int { return 1 }
fn Int.f(n: Int) [] -> Str { return "payload" }
fn Number.g(n: Number) [] -> Int { return 2 }
fn Int.g(n: Int) [] -> Str { return "payload" }

fn calls(n: Number, i: Int) [] -> Int {
    let _a = f(i)
    type!(_a: Str)
    let _b = g(i)
    type!(_b: Str)
    let c = g(n)
    type!(c: Int)
    if n is Int {
        let _d = f(n)
        type!(_d: Int)
        let _e = g(n)
        type!(_e: Int)
    }
    return c
}

//--- a_literal_union_and_its_base_are_two_overloads
type Code = "A" | "B" | Other Str

fn Str.f(s: Str) [] -> Int { return 1 }
fn Code.f(c: Code) [] -> Int { return 2 }
fn g(s: "a" | "b") [] -> Int { return 3 }
fn Str.g(s: Str) [] -> Int { return 4 }

fn calls(c: Code) [] -> Int {
    return f(c) + f("x") + g("a") + g("zzz")
}

//--- different_instances_of_a_generic_union_are_two_overloads
type Box<T> = Full T | Empty

fn Int.f(b: Box<Int>) [] -> Int { return 1 }
fn Str.f(b: Box<Str>) [] -> Int { return 2 }
fn Int.g(a: Int?) [] -> Int { return 3 }
fn Str.g(a: Str?) [] -> Int { return 4 }

fn calls(a: Box<Int>, b: Box<Str>, c: Int?, d: Str?) [] -> Int {
    return f(a) + f(b) + g(c) + g(d) + g(1) + g("s")
}

//--- another_arity_is_another_overload
type Number = Int | Long | Double

fn Number.f(n: Number) [] -> Int { return 1 }
fn Number.Int.f(n: Number.Int, m: Int) [] -> Int { return 2 }
