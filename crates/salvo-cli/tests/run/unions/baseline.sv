// Pins of union conversion and dispatch behaviour taken before the
// declared-tags work: each outcome is what the programs do now, and a change
// that moves one rewrites it (the re-wrap and the claim arm are corrected).

//--- every_kind_of_automatic_dispatch_runs
// [call-union-arms] [op-safe-nav] [expr-safe-pipe] [interp-to-str] A call, a
// field read, an operator, a `?.` and a `?>` link, an interpolated union, an
// implicit fill, and an interpolation and a `println` of a union whose arms
// one `to_str(Int)` takes, each run arm by arm.
struct A { x: Int }
struct B { x: Int }

fn f(a: A) -> Int { return 1 }
fn f(b: B) -> Int { return 2 }
fn shout(a: A) -> Str { return "a" }
fn shout(b: B) -> Str { return "b" }
fn show(a: A) -> Str { return "A" }
fn show(b: B) -> Str { return "B" }
fn show(n: Int) -> Str { return "int ${n}" }
fn label<T>(v: T, ?show: (T) -> Str) -> Str { return show(v) }
fn to_str(a: A) -> Str { return "A${a.x}" }
fn to_str(b: B) -> Str { return "B${b.x}" }
fn read(n: Int) -> Ok Int | Err Int {
    if n > 0 { return ok(n) }
    return err(n)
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
    println("${u.x}")
    println("${l + 1}")
    println("${m?.shout() ?: "-"}")
    println("${(m ?> shout(_)) ?: "-"}")
    println("${u}")
    println(label(u))
    let r = read(5)
    println("${r}")
    let xs: List<Str | Int> = List(pick(true), pick(false))
    println("${xs}")
    println(r)
    let rs: List<Ok Int | Err Int> = List(read(1), read(-2))
    println("${rs}")
}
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
// the `Ok Int` arm of `Ok Int | Str` enters the `Ok Int` arm of `Err Int |
// Ok Int | Str` (it trapped as an unreachable arm before the map).
fn y_of(b: Bool) -> Ok Int | Str {
    if b { return ok(1) }
    return "s"
}

fn main() [use] -> None {
    use StdConsole
    let y = y_of(true)
    let x: Err Int | Ok Int | Str = y
    when x {
        is Err Int { println("err") }
        is Ok Int { println("ok") }
        is Str { println("str") }
    }
}
//= stdout
//= ok

//--- a_narrowed_claim_enters_its_own_arm
// [union-arm-entry] A narrowed `NonEmpty Str` enters the most specific arm
// of `NonEmpty Str | Str`, the `NonEmpty Str` one (it entered the `Str` arm
// before).
fn main() [use] -> None {
    use StdConsole
    let s = "abc"
    if s is NonEmpty {
        let u: NonEmpty Str | Str = s
        when u {
            is NonEmpty Str { println("nonempty") }
            is Str { println("str") }
        }
    }
}
//= stdout
//= nonempty
