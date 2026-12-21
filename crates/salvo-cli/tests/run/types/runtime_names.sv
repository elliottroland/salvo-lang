// A program's own types named like the backends' runtime types
// [kt-runtime-qualified] [type-union-arm-identity]
//
// The union wrappers keep the names `Union2`, `Union3`, … so host code can
// write them; the emitted code names them (and every other runtime type) by
// a qualified path, so a program's type of the same name is a different one
// (`Try` and `Thrown` are what a throwing function answers).
// `salvo_ix` is spelled `salvoIx` in Kotlin, the runtime's index check, which
// a subscript calls as `salvo.salvoIx`; a handler's state named `salvo` is
// not the package the emitted code qualifies through.

//--- program_types_named_like_runtime_types
import std/codec/
import std/throw/

struct Union2 { a: Int, b: Int }
struct Union2Codec { name: Str }
struct WireCodec { name: Str }
struct SalvoBytes { size: Int }
struct Tuple4 { first: Int }
struct Try { why: Str }
struct Thrown { message: Str }

struct Circle { r: Int }
struct Square { side: Int }

fn pick(n: Int) -> Int | Str {
    if n > 0 {
        return n
    }
    return "none"
}

fn shape(n: Int) -> Circle | Square {
    if n > 0 {
        return Circle { r: n }
    }
    return Square { side: -n }
}

fn describe(x: Int | Str) -> Str {
    when x {
        is Int x_int { return "int ${x_int}" }
        is Str x_str { return "str ${x_str}" }
    }
}

fn salvo_ix(i: Int, size: Int, at: Str) -> Int {
    return -1
}

effect Tally {
    fn add(n: Int) -> Int | Str
}

handler Counting for Tally {
    state {
        salvo: Int = 0
    }

    fn add(n: Int) -> Int | Str {
        salvo = salvo + n
        if salvo > 5 {
            return "big"
        }
        return salvo
    }
}

fn halve(n: Int) [Throw<Str>] -> Int {
    if n % 2 != 0 {
        throw("odd")
    }
    return n / 2
}

fn main() [use] -> None {
    use StdConsole()
    let u = Union2 { a: 1, b: 2 }
    let w = WireCodec { name: "mine" }
    let c = Union2Codec { name: "codec" }
    let b = SalvoBytes { size: 7 }
    let t = Tuple4 { first: 4 }
    let s = Try { why: "own" }
    let th = Thrown { message: "mine" }
    println("${u.a + u.b} ${w.name} ${c.name} ${b.size} ${t.first} ${s.why} ${th.message}")
    println(describe(pick(3)))
    println(describe(pick(0)))
    let k = shape(-2)
    when k {
        is Circle k_circle { println("circle ${k_circle.r}") }
        is Square k_square { println("square ${k_square.side}") }
    }
    let q: (Int, Str, Bool, Int) = (1, "two", true, 4)
    println("${q.0} ${q.1} ${q.2} ${q.3}")
    let bytes = encode(pick(5))
    println(to_hex(bytes))
    let back = decode<Int | Str>(bytes)
    if back is None {
        println("decode failed")
        return
    }
    let Some back_some = back
    println(describe(back_some))
    let arr: Array<Int> = array_of(10, 20, 30)
    println("${arr[2]} ${salvo_ix(2, 3, "here")}")
    use Counting()
    println("tally ${describe(add(2))}")
    println("tally ${describe(add(4))}")
    let r = try { halve(3) }
    when r {
        is Ok r_ok { println("halved ${r_ok}") }
        is Err r_err { println("thrown ${r_err}") }
    }
}

type IntOrStr = Int | Str
type CircleOrSquare = Circle | Square
//= stdout
//= 3 mine codec 7 4 own mine
//= int 3
//= str none
//= square 2
//= 1 two true 4
//= 00000003496e7400000005
//= int 5
//= 30 -1
//= tally int 2
//= tally str big
//= thrown odd
