// [union-refusal] [op-safe-nav] [when-lowered] A `?.` link whose function
// takes the kept arms' union whole is one call on the narrowed union, the
// result joined with `None` and the last arm passed through, the same on both
// backends. A function that only has an overload per arm is refused (see
// `check/dispatch/narrow_only.sv`).
//
// Compile-and-run data ([test-run-data]).

//--- links_over_the_kept_arms_whole_and_a_chain
type Json = Num Int | Text Str | Null

struct A { x: Int }
struct B { x: Str }

fn f(v: A | B) [] -> IntOrStr {
    return when v {
        is A v_a { v_a.x * 10 }
        is B v_b { "b:${v_b.x}" }
    }
}

fn x_of(v: A | B) [] -> IntOrStr {
    return when v {
        is A v_a2 { v_a2.x }
        is B v_b2 { v_b2.x.copy() }
    }
}

fn g(v: IntOrStr) [] -> IntOrBool {
    return when v {
        is Int v_int { v_int + 1 }
        is Str v_str { v_str.size() > 3 }
    }
}

fn take(v: A | B) [] -> Str {
    return when v {
        is A v_a3 { "took ${v_a3.x}" }
        is B v_b3 { v_b3.x.copy() }
    }
}

fn show(j: Json) [] -> Str {
    return when j {
        is Num j_num { "num ${j_num}" }
        is Text j_text { "text ${j_text}" }
        is Null { "null" }
    }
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
        return Json.Num 5
    }
    if n == 2 {
        return Json.Text "t"
    }
    return Null
}

// A link inside another's arguments.
fn h(v: A | B, w: IntOrStr?) [] -> Str {
    return when v {
        is A v_a4 { "h(A ${v_a4.x}, ${shown(w ::)})" }
        is B v_b4 { "h(B ${v_b4.x}, ${shown(w ::)})" }
    }
}

fn shown(v: AnyIntStrBool?) [] -> Str {
    return when v {
        is Int v_int2 { "int ${v_int2}" }
        is Str v_str2 { "str ${v_str2}" }
        is Bool v_bool { "bool ${v_bool}" }
        is None { "none" }
    }
}

fn main() [use] {
    use StdConsole()
    for n in range(0, 3) {
        println("${shown(pick(n)?.f())} ${shown(pick(n)?.x_of())} ${shown(pick(n)?.f()?.g())}")
        println(pick(n)?.take() ?: "nothing")
        println(pick(n)?.h(pick(2 - n)?.f()) ?: "no h")
    }
    for n in range(0, 4) {
        println(json(n)?.show() ?: "absent")
    }
}

type AOrB = A | B
type IntOrStr = Int | Str
type IntOrBool = Int | Bool

type AnyIntStrBool = Int | Str | Bool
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
