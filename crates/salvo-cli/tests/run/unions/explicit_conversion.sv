// [type-widen] [type-union] [qual-retype] A union converted where the program
// says so with `::`: widened into a call's parameter, given `None`, held by a
// local of a wider type, and collapsed into a non-union argument (plain,
// generic, through a fn value and through the enclosing fn's own implicit).
// An interpolation and `over` run per arm.

//--- widened_with_the_bare_form
struct A { n: Int }
struct B { s: Str }
struct C {}

fn wide(v: A | B | C) -> Str {
    return when v {
        is A v_a { "A${v_a.n}" }
        is B v_b { "B${v_b.s}" }
        is C { "C" }
    }
}

fn maybe(v: (A | B)?) -> Str {
    if v is None { return "none" }
    let Some v_some = v
    return wide(copy(v_some) ::)
}

fn read(b: Bool) -> A | B {
    if b { return A { n: 1 } }
    return B { s: "b" }
}

fn main() [use] -> None {
    use StdConsole
    let u = read(true)
    println("${wide(u ::)} ${maybe(read(false))} ${maybe(None)}")
    let w: A | B | C = C {}
    println(wide(w))
    w = read(false)
    println(wide(w ::))
}

type AnyABC = A | B | C
//= stdout
//= A1 Bb none
//= C
//= Bb

//--- a_union_reaches_a_non_union_one_arm_at_a_time
// A union of several arms gives no `Int` its payload: a per-arm call with `over` (an interpolated
// one too), or a narrowing.
fn read(n: Int) -> Result<Int, Int> {
    if n > 0 { return Ok(n) }
    return Err(n)
}

fn takes(n: Int) -> Int { return n * 10 }

fn main() [use] -> None {
    use StdConsole
    let u = read(5)
    println("${to_str(u) over *} ${to_str(u) over *} ${takes(read(-3)) over *}")
    let w = read(-4)
    if w is Err w_err {
        println(takes(w_err))
    }
}
//= stdout
//= 5 5 -30
//= -40
