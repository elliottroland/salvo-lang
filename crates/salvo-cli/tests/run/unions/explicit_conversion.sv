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
        is A { "A${v.n}" }
        is B { "B${v.s}" }
        is C { "C" }
    }
}

fn maybe(v: (A | B)?) -> Str {
    if v is None { return "none" }
    return wide(v ::)
}

fn read(b: Bool) -> A | B {
    if b { return A { n: 1 } }
    return B { s: "b" }
}

fn main() [use] -> None {
    use StdConsole
    let u = read(true)
    println("${wide(u ::)} ${maybe(read(false) ::)} ${maybe(None)}")
    let w: A | B | C = C {}
    println(wide(w))
    w = read(false) ::
    println(wide(w ::))
}

type AnyABC = A | B | C
//= stdout
//= A1 Bb none
//= C
//= Bb

//--- collapsed_into_a_non_union
fn read(n: Int) -> Ok Int | Err Int {
    if n > 0 { return ok(n) }
    return err(n)
}

fn takes(n: Int) -> Int { return n * 10 }

fn through(f: (n: Int) -> Str) -> Str {
    return f(read(-4) ::)
}

fn shown(u: Ok Int | Err Int, ?to_str: (n: Int) -> Str) -> Str {
    return to_str(u ::)
}

fn main() [use] -> None {
    use StdConsole
    let xs = Mut List<Int>()
    xs.add(read(1) ::)
    xs.add(read(-2) ::)
    println("${xs.size()} ${takes(read(3) ::)} ${takes(read(-3)) over *}")
    let u = read(5)
    println("${u} ${to_str(u) over *} ${to_str(u :: Int)}")
    println(u)
    println(through((n) -> "n${n}"))
    println(shown(read(6), to_str = (n) -> "s${n}"))
}
//= stdout
//= 2 30 -30
//= 5 5 5
//= 5
//= n-4
//= s6
