// [union-arm-reading] A value written as one arm of a declared union (`Verdict<…>.Good`) is
// converted as its arm at every boundary: into another instance's arm, into an optional of
// the arm, tested by its payload's arms (borrowed too); its payload, reached by a binder level by
// level, is called or passed with its claims.

//--- an_arm_widens_into_the_same_arm_of_a_wider_instance
type AnyIntStrBool = Int | Str | Bool
type Verdict<T> = Good T | Bad T

fn widen(g: Verdict<AnyIntStrBool.(Int | Str)>.Good) -> Verdict<AnyIntStrBool>.Good => !g {
    return g
}

fn mk(n: Int) -> Verdict<AnyIntStrBool.(Int | Str)>.Good { return Good n }

fn show(v: Verdict<AnyIntStrBool>) [Console] {
    when v {
        is Good v_good {
            if v_good is Int v_int { println("good int ${v_int}") } else { println("good other") }
        }
        is Bad { println("bad") }
    }
}

fn main() [use] {
    use StdConsole()
    show(widen(mk(3)))
    let w = widen(mk(4))
    if w is Int i { println("int ${i + 1}") }
}
//= stdout
//= good int 3
//= int 5

//--- a_payload_enters_an_optional_of_one_arm_through_the_arm
type AnyIntStrBool = Int | Str | Bool
type Verdict<T> = Good T | Bad T

fn opt(n: Int) -> (Verdict<AnyIntStrBool.(Int | Str)>.Good)? {
    if n > 0 { return Good n }
    return None
}

fn plain(n: Int) -> Verdict<Int>.Good? {
    if n > 0 { return Good n }
    return None
}

fn main() [use] {
    use StdConsole()
    let o = opt(3)
    if o is None { println("none") } else { if o is Int i { println("some ${i + 1}") } }
    if opt(0) is None { println("none") }
    let p = plain(5)
    if p is Good q { println("plain ${q + 1}") } else { println("none") }
}
//= stdout
//= some 4
//= none
//= plain 6

//--- a_nested_arm_is_read_out_level_by_level
type AnyIntStrBool = Int | Str | Bool
type Verdict<T> = Good T | Bad T

fn nested(n: Int) -> Verdict<Verdict<AnyIntStrBool.(Int | Str)>.Bad>.Good { return Good(Bad n) }

fn shown(u: AnyIntStrBool) [Console] {
    if u is Int u_int { println("int ${u_int}") } else { println("other") }
}

fn main() [use] {
    use StdConsole()
    let Good outer = nested(3)
    let Bad u = outer
    shown(u)
}
//= stdout
//= int 3

//--- one_arm_over_a_union_payload_is_tested_by_the_payload_arms
type StrOrBool = Str | Bool
type Verdict<T> = Good T | Bad T

fn g(v: Verdict<StrOrBool>.Bad) [Console] -> Int {
    if v is Str s {
        println("str ${s}")
        return size(s)
    }
    println("other")
    return 0
}

fn count(vs: List<Verdict<StrOrBool>.Bad>) [Console] -> Int {
    let n = 0
    for v in vs {
        if v is Str s {
            println("elem ${s}")
            n = n + 1
        }
        if v is Bool b { println("bool ${b}") }
    }
    return n
}

fn mk(s: Str) -> Verdict<StrOrBool>.Bad => !s { return Bad s }
fn flag(b: Bool) -> Verdict<StrOrBool>.Bad { return Bad b }

fn main() [use] {
    use StdConsole()
    println(g(mk("abc")))
    println(g(flag(true)))
    println(count(List(mk("a"), flag(false), mk("b"))))
}
//= stdout
//= str abc
//= 3
//= other
//= 0
//= elem a
//= bool false
//= elem b
//= 2

//--- an_arm_keeps_its_payload_claim_at_a_call
type Verdict<T> = Good T | Bad T

fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int { return get(xs, i) }
fn pick(xs: List<Int>, i: Int) -> Int { return 0 - 1 }

fn at(xs: List<Int>, g: Verdict<Idx(xs) Int>.Good) -> Int {
    let Good i = g
    return pick(xs, i)
}
fn elsewhere(xs: List<Int>, ys: List<Int>, g: Verdict<Idx(xs) Int>.Good) -> Int {
    let Good i = g
    return pick(ys, i)
}

fn main() [use] {
    use StdConsole()
    let xs = List(10, 20, 30)
    let ys = List(1)
    let i = 2
    if i is Idx(xs) {
        let g: Verdict<Idx(xs) Int>.Good = Good i
        println(at(xs, g))
        println(elsewhere(xs, ys, g))
    }
}
//= stdout
//= 30
//= -1

//--- a_three_level_arm_is_read_out_level_by_level
type AnyIntStrBool = Int | Str | Bool
type Verdict<T> = Good T | Bad T

fn deep(n: Int) -> Verdict<Verdict<Verdict<AnyIntStrBool.(Int | Str)>.Good>.Bad>.Good {
    return Good(Bad(Good n))
}

fn shown(u: AnyIntStrBool) [Console] {
    if u is Int u_int { println("int ${u_int}") } else { println("other") }
}

fn main() [use] {
    use StdConsole()
    let Good a = deep(7)
    let Bad b = a
    let Good u = b
    shown(u)
}
//= stdout
//= int 7

//--- a_once_arm_is_called
// BACKENDS: kotlin
// Rust does not spell a fn value held in a declared union's arm yet (rustc E0308 at the
// `Arc` the arm's payload is; ROADMAP 0ed).
type Verdict<T> = Good T | Bad T

fn call_once(f: Verdict<once () -> Int>.Good) -> Int
=> !f {
    let Good h = f
    return h() + 1
}

fn main() [use] {
    use StdConsole()
    let g: Verdict<once () -> Int>.Good = Good(() -> 41)
    println(call_once(g))
}
//= stdout
//= 42

//--- a_borrowed_arm_narrowed_by_when_is_tested_by_its_payload
type StrOrBool = Str | Bool
type Verdict<T> = Good T | Bad T

fn describe(vs: List<Verdict<StrOrBool>>) [Console] {
    for v in vs {
        when v {
            is Good {
                if v is Str { println("good str ${v}") } else { println("good bool") }
            }
            is Bad { println("bad") }
        }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Verdict<StrOrBool> = Good("x" :: StrOrBool)
    let b: Verdict<StrOrBool> = Good(true :: StrOrBool)
    let c: Verdict<StrOrBool> = Bad("y" :: StrOrBool)
    describe(List(a, b, c))
}
//= stdout
//= good str x
//= good bool
//= bad
