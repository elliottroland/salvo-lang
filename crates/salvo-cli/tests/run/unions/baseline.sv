// Pins of union conversion and dispatch behaviour taken before the
// declared-tags work: each outcome is what the programs do now, and a change
// that moves one rewrites it (the re-wrap and the claim arm are corrected).

//--- every_kind_of_automatic_dispatch_runs
// [union-refusal] [op-safe-nav] [expr-safe-pipe] [interp-to-str] A call
// carved with `over`, a field read and an operator narrowed with `when`, a
// `?.` and a `?>` link taking the kept arms whole, an interpolated union by
// its declared text, an implicit fill carved with `over`, and an
// interpolation and a `println` carved with `over` of a union whose arms one
// `to_str(Int)` takes, each run arm by arm.
struct A { x: Int }
struct B { x: Int }

fn A.f(a: A) -> Int { return 1 }
fn B.f(b: B) -> Int { return 2 }
fn shouted(v: A | B) -> Str {
    return when v {
        is A { "a" }
        is B { "b" }
    }
}
fn A.show(a: A) -> Str { return "A" }
fn B.show(b: B) -> Str { return "B" }
fn Int.show(n: Int) -> Str { return "int ${n}" }
fn label<T>(v: T, ?show: (T) -> Str) -> Str { return show(v) }
fn A.to_str(a: A) -> Str { return "A${a.x}" }
fn B.to_str(b: B) -> Str { return "B${b.x}" }
fn read(n: Int) -> Result<Int, Int> {
    if n > 0 { return Ok(n) }
    return Err(n)
}
fn pick(b: Bool) -> Str | Int {
    if b { return "s" }
    return 3
}

fn main() [use] -> None {
    use StdConsole
    let u: A | B = B { x: 7 }
    let m: A | B | None = A { x: 3 }
    let l: Int | Long = 4
    println("${f(u) over *}")
    let ux = when u {
        is A u_a { u_a.x }
        is B u_b { u_b.x }
    }
    println("${ux}")
    let l1 = when l {
        is Int l_int { l_int + 1 }
        is Long l_long { l_long + 1 }
    }
    println("${to_str(l1) over *}")
    println("${m?.shouted() ?: "-"}")
    println("${(m ?> shouted(_)) ?: "-"}")
    println("${u}")
    println(label(u) over *)
    let r = read(5)
    println("${to_str(r) over *}")
    let xs: List<Str | Int> = List(pick(true), pick(false))
    println("${xs}")
    println(r) over *
    let rs: List<Result<Int, Int>> = List(read(1), read(-2))
    println("${to_str(rs, to_str = (x) -> to_str(x) over *)}")
}

type AOrB = A | B : ToStr<self> by auto/
type StrOrInt = Str | Int : ToStr<self> by auto/
//= stdout
//= 2
//= 7
//= 5
//= a
//= a
//= B7
//= B
//= 5
//= [s, 3]
//= 5
//= [1, -2]

//--- a_rewrap_across_tags_keeps_the_tag
// [ir-coerce] [union-arm-entry] The re-wrap's arm map comes from the core:
// the `Good Int` arm of `Good Int | Str` enters the `Good Int` arm of `Bad Int |
// Good Int | Str` (it trapped as an unreachable arm before the map).
type Small = Good Int | Plain Str
type Wide = Bad Int | Good Int | Plain Str

fn y_of(b: Bool) -> Small {
    if b { return Small.Good 1 }
    return Small.Plain "s"
}

fn main() [use] -> None {
    use StdConsole
    let y = y_of(true)
    let x: Wide = y
    when x {
        is Bad { println("err") }
        is Good { println("ok") }
        is Plain { println("str") }
    }
}
//= stdout
//= ok

//--- a_narrowed_claim_enters_its_own_arm
// [union-arm-entry] A narrowed `NonEmpty Str` enters the arm of `Text` it is tagged with.
type Text = Proved NonEmpty Str | Unproved Str

fn main() [use] -> None {
    use StdConsole
    let s = "abc"
    if s is NonEmpty {
        let u: Text = Proved s
        when u {
            is Proved { println("proved") }
            is Unproved { println("unproved") }
        }
    }
}
//= stdout
//= proved
