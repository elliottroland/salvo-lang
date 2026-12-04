// Pins of today's union conversion and dispatch behaviour, before the
// declared-tags work changes it: each outcome is what the programs do now,
// not what they should do.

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
    println("${f(u)}")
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

//--- a_rewrap_across_tags_traps
// [ir-coerce] ROADMAP 0cf: the re-wrap pairs arms by type with the tags
// erased, so `Ok Int | Str` into `Err Int | Ok Int | Str` finds no arm.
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
//= trap unreachable union arm

//--- a_narrowed_claim_enters_the_plain_arm
// [ir-coerce] ROADMAP 0cf: a narrowed `NonEmpty Str` enters the `Str` arm
// of `NonEmpty Str | Str`, not the more specific one.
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
//= str
