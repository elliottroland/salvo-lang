// [rs-union-enum] On Rust a named union is an enum of its own wherever it
// goes: a kept parameter, a struct field, a value bound to a generic, a
// `Mut List`, a `Mut` struct written through. The programs here run on both
// backends with the same output, and cross to a positional union and back.

//--- an_enum_in_every_position
struct Circle { r: Int }
struct Square { side: Int }
type Shape = Circle | Square
type Verdict<T> = Good T | Bad Str

struct Drawing {
    name: Str,
    shape: Shape
}

fn area(s: Shape) -> Int => s {
    return when s {
        is Circle s_circle { 3 * s_circle.r * s_circle.r }
        is Square s_square { s_square.side * s_square.side }
    }
}

fn same<T>(x: T) -> T => !x {
    return x
}

fn check(n: Int) -> Verdict<Int> {
    if n > 0 {
        return Verdict.Good n
    }
    return Verdict.Bad "not positive"
}

fn say(v: Verdict<Int>) -> Str => v {
    return when v {
        is Good v_good { "good ${v_good}" }
        is Bad v_bad { "bad ${v_bad}" }
    }
}

fn label(v: Verdict<Str>) -> Str => v {
    return when v {
        is Good v_good2 { "label ${v_good2}" }
        is Bad v_bad2 { "unlabelled ${v_bad2}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let c: Shape = Circle { r: 2 }
    let s: Shape = Square { side: 3 }
    println("${area(c)} ${area(s)}")
    let d = Drawing { name: "box", shape: s }
    println("${d.name} ${area(d.shape)}")
    println("${area(same(c))}")
    println(say(check(4)))
    println(say(check(-1)))
    println(label(Verdict.Good "x"))
}
//= stdout
//= 12 9
//= box 9
//= 12
//= good 4
//= bad not positive
//= label x

//--- an_enum_and_a_positional_union_meet_by_arm
// `Fixed` is reached through a `Mut List`, so it stays positional on Rust;
// `Kind` is an enum. A value crosses between them by `::`, both ways, and a
// struct holds one of each.
struct Up {}
struct Down {}
type Kind = Up | Down
type Fixed = Up | Down | Int

fn keep(xs: Mut List<Fixed>, f: Fixed) -> None => xs: Mut, !f {
    add(xs, f)
}

fn widen(k: Kind) -> Fixed => !k {
    return k ::
}

fn kind(k: Kind) -> Str => k {
    return when k {
        is Up { "kind up" }
        is Down { "kind down" }
    }
}

fn narrow(f: Fixed) -> Str => !f {
    if f is Up | Down {
        let k: Kind = f ::
        return kind(k)
    }
    return "not a kind"
}

fn show(f: Fixed) -> Str => f {
    return when f {
        is Up { "up" }
        is Down { "down" }
        is Int f_int { "int ${f_int}" }
    }
}

struct Both {
    kind: Kind,
    fixed: Fixed
}

fn main() [use] -> None {
    use StdConsole()
    let k: Kind = Down {}
    println(show(widen(k)))
    let f: Fixed = Up {}
    let seven: Fixed = 7
    println("${narrow(f)} ${narrow(seven)}")
    let xs: Mut List<Fixed> = Mut List<Fixed>()
    let again: Kind = Up {}
    keep(xs, widen(again))
    println("${size(xs)}")
    let both = Both { kind: Up {}, fixed: 3 }
    println("${show(widen(both.kind))} ${show(both.fixed)} ${kind(both.kind)}")
}
//= stdout
//= down
//= kind up not a kind
//= 1
//= up int 3 kind up

//--- a_narrowed_write_on_an_owned_enum_local
// The local is an owned value, not a `Mut` place: its union stays an enum,
// and the write after the narrowing goes to the variable.
type Count = Int | Str

fn grow(c: Count) -> Count => !c {
    let n = c
    if n is Int n_int {
        n = n_int + 1
        return n
    }
    return n
}

fn show(c: Count) -> Str => c {
    return when c {
        is Int c_int { "int ${c_int}" }
        is Str c_str { "str ${c_str}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Count = 4
    let b: Count = "x"
    println("${show(grow(a))} ${show(grow(b))}")
}
//= stdout
//= int 5 str x

//--- a_generic_union_with_one_instance_under_mut_is_one_generic_enum
// `Box2<Int>` is reached through a `Mut List` and `Box2<Str>` is not: both are
// the one generic enum on Rust.
type Box2<T> = Full T | Empty Bool

fn fill(xs: Mut List<Box2<Int>>) -> None => xs: Mut {
    add(xs, Box2.Full 9)
}

fn text(b: Box2<Str>) -> Str => b {
    return when b {
        is Full b_full { "full ${b_full}" }
        is Empty { "empty" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs: Mut List<Box2<Int>> = Mut List<Box2<Int>>()
    fill(xs)
    let s: Box2<Str> = Box2.Full "s"
    println("${size(xs)} ${text(s)}")
}
//= stdout
//= 1 full s

//--- a_nested_when_over_an_enum_arm_of_an_enum
// Found as ROADMAP 0cr: the inner `when` tests the `Word` arm's own tags.
type Word = Proved Str | Unproved Str
type WordOrInt = Word | Int

fn main() [use] -> None {
    use StdConsole()
    let s: Word | Int = Proved "x"
    when s {
        is Int { println("int") }
        is Word w {
            when w {
                is Proved p { println("proved ${p}") }
                is Unproved u { println("unproved ${u}") }
            }
        }
    }
}
//= stdout
//= proved x

//--- a_row_generic_function_keeps_its_result
// Found as ROADMAP 0de: a kept `Result<Int, ...E>` over a row is read with `?:`.
struct A { n: Int }
struct B { s: Str }
type AB = A | B

fn generic<...E>(r: Result<Int, ...E>) -> Int {
    return r ?: 0
}

fn main() [use] -> None {
    use StdConsole()
    let r: Result<Int, A | B> = Ok(3)
    let e: Result<Int, A | B> = Err(B { s: "no" })
    println("${generic(r)} ${generic(e)}")
}
//= stdout
//= 3 0

//--- two_unions_of_the_same_arms
// `Held` is reached through a `Mut List` and `Free` is not; both are enums of
// the same arms, and neither is spelled as the other.
struct Up {}
struct Down {}
type Free = Up | Down
type Held = Up | Down

fn keep(xs: Mut List<Held>, h: Held) -> None => xs: Mut, !h {
    add(xs, h)
}

fn free(f: Free) -> Str => f {
    return when f {
        is Up { "free up" }
        is Down { "free down" }
    }
}

fn held(h: Held) -> Str => h {
    return when h {
        is Up { "held up" }
        is Down { "held down" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs: Mut List<Held> = Mut List<Held>()
    let h: Held = Down {}
    println(held(h))
    keep(xs, h)
    let f: Free = Up {}
    println("${free(f)} ${size(xs)}")
}
//= stdout
//= held down
//= free up 1

//--- an_enum_written_through_a_mut_struct
// A `Mut` struct's enum field is assigned through the `Mut` parameter, and
// the caller sees both writes.
type Count = Int | Str

struct Tally canbe Mut { c: Count, label: Str }

fn bump(t: Mut Tally) -> None => t: Mut {
    let n = copy(t.c)
    if n is Int n_int {
        t.c = n_int + 1
    } else {
        t.c = 0
    }
}

fn show(c: Count) -> Str => c {
    return when c {
        is Int c_int { "int ${c_int}" }
        is Str c_str { "str ${c_str}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let t = Mut Tally { c: "x", label: "t" }
    bump(t)
    println("${t.label} ${show(t.c)}")
    bump(t)
    println("${t.label} ${show(t.c)}")
}
//= stdout
//= t int 0
//= t int 1
