// an `else` inside a `when` arm, and terminal scopes
//
// Compile-and-run data ([test-run-data]), moved from the CLI's run tests.

// [ir-narrow] An `else` reads a name its branch's test narrowed as what
// remains, even inside an enclosing `when` arm: the else of `if one is A`
// in an `is Err` arm used that arm's index (a `ClassCastException` on
// Kotlin, a type error on Rust). And a kept lambda's capture of a borrowed
// parameter is an owned clone, passed on borrowed (a type error on Rust).
//--- an_else_narrows_by_its_own_test_inside_a_when_arm
struct A { x: Str }
struct B { y: Str }
struct C { z: Str }
type U = A | B | C

fn msg(u: U) [] -> Str => u {
    when u {
        is A u_a { return "a ${u_a.x}" }
        is B u_b { return "b ${u_b.y}" }
        is C u_c { return "c ${u_c.z}" }
    }
}

fn make() [] -> Result<Int, NonEmpty List<U>> {
    let b: U = B { y: "1" }
    let c: U = C { z: "2" }
    let a: U = A { x: "3" }
    let all: Mut List<U> = Mut List<U>()
    add(all, b)
    add(all, c)
    add(all, a)
    if all is NonEmpty {
        return Err(all)
    }
    return Ok(1)
}

struct Found { values: List<Str> }

fn eval<Q>(f: once () -> Q) [] -> Q => !f {
    return f()
}

fn pick(found: Found, i: Int) [] -> Str => found {
    return copy(get(found.values, i) ?: unreachable!())
}

fn both(found: Found) [] -> Str => found {
    let a: Str = eval(() -> {
        return pick(found, 0)
    })
    let b: Str = eval(() -> {
        return pick(found, 1)
    })
    return "${a}${b}"
}

fn main() [use] -> None {
    use StdConsole()
    let r = make()
    when r {
        is Ok { println("ok") }
        is Err r_err {
            for e in r_err {
                let one = copy(e)
                if one is A one_a {
                    println(one_a.x)
                } else {
                    println(msg(one ::))
                }
            }
        }
    }
    println(both(Found { values: List("x", "y") }))
}
//= stdout
//= b 1
//= c 2
//= 3
//= xy

// [expr-terminal-scope] A trailing `...` makes the rest of the enclosing
// block the construct's body — `if` (with an optional inline `else`) and
// loops.
//--- terminal_scopes
fn label(x: Str?) [Console] -> None {
    if x is Str x_str ... else {
        println("absent")
    }
    println("present ${x_str}")
}
fn count(xs: List<Int>) [Console] -> None {
    let total = 0
    for n in xs ...
    total = total + n
    println("running ${total}")
}
fn main() [use] {
    use StdConsole()
    label("here")
    label(None)
    count(List(1, 2, 3))
}
//= stdout
//= present here
//= absent
//= running 1
//= running 3
//= running 6

// [is-narrow-guard] After an `if` or a `when`, the join of what the paths
// that fall through narrow a place to holds (user decision 2026-10-30): the
// then branch alone falls through, two branches do, and a `when` arm leaves.
//--- narrowing_after_the_paths_that_fall_through
struct A { n: Int }

fn then_falls(x: A | Str) [] -> Int {
    if x is A {
        let _seen = 1
    } else {
        return 0
    }
    let A x_a2 = x
    return x_a2.n
}

fn two_fall(x: A | Str | Int) [] -> Str {
    if x is A {
        let _a = 1
    } elif x is Int {
        let _i = 2
    } else {
        return "str"
    }
    return when x {
        is A x_a { "a ${x_a.n}" }
        is Int x_int { "int ${x_int}" }
    }
}

fn when_falls(v: A | Str | Int) [] -> Int {
    when v {
        is A | Int { }
        is Str { return -1 }
    }
    return when v {
        is A v_a { v_a.n }
        is Int v_int { v_int }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println("${then_falls(A { n: 4 })} ${then_falls("s")}")
    println("${two_fall(A { n: 1 })} ${two_fall(5)} ${two_fall("q")}")
    println("${when_falls(A { n: 2 })} ${when_falls(7)} ${when_falls("q")}")
}

type AnyAStrInt = A | Str | Int
//= stdout
//= 4 0
//= a 1 int 5 str
//= 2 7 -1

// [op-bool-narrow] A `&&` or `||` that is a value, not a condition, narrows
// its own right side as a condition would: a `return`'s operand, a `let`'s
// value and an argument, through written parentheses and inside the right
// side of a `||`. The demo's `eq_not_none`, over a generic optional and an
// implicit `eq`, was refused at `a == b` (`a` and `b` were still `T?`).
// [ir-narrow] A read the right side of a `&&` narrows is bound inside the
// branch the `&&` becomes, so a read after it binds its own: an `if`'s branch
// read the right side's binding, out of scope (both backends refused it).
//--- a_value_and_or_narrows_its_right_side
struct Box { n: Int? }

fn eq_not_none<T>(a: T?, b: T?, ?eq: (T, T) -> Bool) [] -> Bool {
    return (a is None && b is None) || (a !is None && b !is None && {
        let Some a_some = a
        let Some b_some = b
        a_some == b_some
    })
}

fn positive(n: Int) [] -> Bool {
    return n > 0
}

fn shown(b: Bool) [] -> Str {
    return if b { "yes" } else { "no" }
}

fn checks(a: Int?, box: Box) [] -> Str {
    let let_value = if a is Some a_v { positive(a_v) } else { false }
    let or_value = if a is Some a_o { positive(a_o) } else { true }
    let field = if box.n is Some box_n { box_n > 1 } else { false }
    return "${let_value} ${or_value} ${field} ${shown(if a is Some a_s { a_s > 2 } else { false })}"
}

fn big(a: Int?) [] -> Bool {
    if a is Some a_some2 && positive(a_some2) {
        return a_some2 > 3
    }
    return false
}

fn main() [use] -> None {
    use StdConsole()
    let none: Int? = None
    let one: Int? = 1
    let other: Int? = 1
    let two: Str? = "two"
    println("${eq_not_none(none, none)} ${eq_not_none(one, other)} ${eq_not_none(one, none)} ${eq_not_none(two, "two")}")
    println(checks(3, Box { n: 2 }))
    println(checks(-1, Box { n: None }))
    println(checks(None, Box { n: 1 }))
    println("${big(5)} ${big(2)} ${big(None)}")
}
//= stdout
//= true true false true
//= true true true yes
//= false false false no
//= false true false no
//= true false false
