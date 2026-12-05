// [call-union-arms] [op-safe-nav] [when-lowered] A `?.` link no one function
// takes the kept arms' union for runs on each kept arm with that arm's own
// overload (or field), the results joined and the last arm passed through:
// a switch with one arm per kept arm, the same on both backends.
//
// Compile-and-run data ([test-run-data]).

//--- per_arm_overloads_fields_and_a_chain
namespace Json {
    struct Num { value: Int }
    struct Text { value: Str }
    struct Null {}
}

type Json = Json.Num | Json.Text | Json.Null

struct A { x: Int }
struct B { x: Str }

fn f(a: A) [] -> Int {
    return a.x * 10
}

fn f(b: B) [] -> Str {
    return "b:${b.x}"
}

fn g(n: Int) [] -> Int {
    return n + 1
}

fn g(s: Str) [] -> Bool {
    return s.size() > 3
}

// The arms treat the receiver differently: `A`'s overload consumes it.
fn take(a: A) [] -> Str
=> !a {
    return "took ${a.x}"
}

fn take(b: B) [] -> Str {
    return b.x.copy()
}

fn show(n: Json.Num) [] -> Str {
    return "num ${n.value}"
}

fn show(t: Json.Text) [] -> Str {
    return "text ${t.value}"
}

fn show(z: Json.Null) [] -> Str {
    return "null"
}

fn pick(n: Int) [] -> A | B | None {
    if n == 0 {
        return None
    }
    if n == 1 {
        return A { x: n }
    }
    return B { x: "s${n}" }
}

fn json(n: Int) [] -> Json? {
    if n == 0 {
        return None
    }
    if n == 1 {
        return Json.Num { value: 5 }
    }
    if n == 2 {
        return Json.Text { value: "t" }
    }
    return Json.Null {}
}

// A dispatched link inside another's arguments.
fn h(a: A, v: Int | Str | None) [] -> Str {
    return "h(A ${a.x}, ${shown(v ::)})"
}

fn h(b: B, v: Int | Str | None) [] -> Str {
    return "h(B ${b.x}, ${shown(v ::)})"
}

fn shown(v: Int | Str | Bool | None) [] -> Str {
    return when v {
        is Int { "int ${v}" }
        is Str { "str ${v}" }
        is Bool { "bool ${v}" }
        is None { "none" }
    }
}

fn main() [use] {
    use StdConsole()
    for n in range(0, 3) {
        println("${shown(pick(n)?.f() ::)} ${shown(pick(n)?.x ::)} ${shown(pick(n)?.f()?.g() ::)}")
        println(pick(n)?.take() ?: "nothing")
        println(pick(n)?.h(pick(2 - n)?.f()) ?: "no h")
    }
    for n in range(0, 4) {
        println(json(n)?.show() ?: "absent")
    }
}
//= stdout
//= none none none
//= nothing
//= no h
//= int 10 int 1 int 11
//= took 1
//= h(A 1, int 10)
//= str b:s2 str s2 bool true
//= s2
//= h(B s2, none)
//= absent
//= num 5
//= text t
//= null
