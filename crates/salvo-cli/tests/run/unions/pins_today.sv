// Pins of what unions do **today**, where the named-unions design changes it
// (NAMED_UNIONS_BUILD.md, package N0a): compile-and-run data, one program per
// outcome the build flips. The package that flips an outcome rewrites its
// program in its own commit. The check-data twin is
// `salvo-core/tests/check/named_unions/pins_today.sv`; the protocol-hash pin
// is `wire_tests.rs`.

//--- c_a_named_union_inside_another_is_spread
// (c) flipped by N5a: `Key = Json | Str` holds `Json` as one arm at run time. A
// `when` names it, and `is Int` reaches into it.
type Json = Int | Bool | Double
type Key = Json | Str

fn name(k: Key) -> Str => k {
    if k is Int {
        return "int"
    }
    if k is Bool {
        return "bool"
    }
    return when k {
        is Json { "double" }
        is Str { "str" }
    }
}

fn main() [use] {
    use StdConsole()
    let a: Key = 1
    let b: Key = true
    let c: Key = "s"
    let j: Json = 2.5
    let d: Key = j
    println(name(a))
    println(name(b))
    println(name(c))
    println(name(d))
}
//= stdout
//= int
//= bool
//= str
//= double

// (d) removed by N7a: a `T?` at an optional `T` is a nested optional, refused at code
// generation until the backends spell it (emit/unions/nested_option_refused.sv).

//--- f_an_open_literal_union_is_a_plain_string
// (f) `"A" | "B" | Other Str` is one `Str` at run time, `Other s` builds
// the open arm, and the literals are plain strings in `==` and calls.
type Letter = "A" | "B" | Other Str

fn code(l: Letter) -> Int => l {
    when l {
        is "A" { return 1 }
        is "B" { return 2 }
        is Other { return 3 }
    }
}

fn shout(s: Str) -> Str => s {
    return "${s}!"
}

fn main() [use] {
    use StdConsole()
    let a: Letter = "A"
    let z = Other "zzz"
    println(code(a))
    println(code("B"))
    println(code(z))
    println(shout(a))
    println(shout(z))
    println(a == "A")
}
//= stdout
//= 1
//= 2
//= 3
//= A!
//= zzz!
//= true

//--- g_the_wire_is_the_arm_name
// (g) A union on the wire is its arm's name (a `Str`: the tag of a named union,
// the member's name of a union of members such as `Number`), then the payload.
import std.codec

type Pet = Cat | Dog | Fish
struct Cat { lives: Int }
struct Dog { name: Str }
struct Fish { fins: Int }

struct Holder { v: Int | Str }
struct Named { p: Pet }
struct Num { n: Number }

fn main() [use] {
    use StdConsole()
    let a = Holder { v: 1 }
    let b = Holder { v: "x" }
    println("int ${to_hex(encode(a))}")
    println("str ${to_hex(encode(b))}")
    println("cat ${to_hex(encode(Named { p: Cat { lives: 9 } }))}")
    println("fish ${to_hex(encode(Named { p: Fish { fins: 2 } }))}")
    println("int ${to_hex(encode(Num { n: 5 }))}")
    println("long ${to_hex(encode(Num { n: 5L }))}")
    println("double ${to_hex(encode(Num { n: 1.5 }))}")
}

type IntOrStr = Int | Str
//= stdout
//= int 00000003496e7400000001
//= str 000000035374720000000178
//= cat 0000000343617400000009
//= fish 000000044669736800000002
//= int 00000003496e7400000005
//= long 000000044c6f6e670000000000000005
//= double 00000006446f75626c653ff8000000000000

//--- h_for_over_emitted_and_finished
// (h) `for` drives a `next` or an `iter fn` that returns `Emitted T | Finished`,
// and a direct call's result is tested with `is Emitted` / `is Finished`.
struct Countdown canbe Mut {
    left: Int
}

fn next(c: Mut Countdown) -> Emitted Int | Finished => c: Mut {
    if c.left == 0 {
        return finished()
    }
    c.left = c.left - 1
    return emitted(c.left)
}

struct Fib {
    limit: Int
}

iter fn iter(f: Fib) -> Emitted Int | Finished {
    state FibIter {
        a = 0
        b = 1
    }
    if a > f.limit {
        return finished()
    }
    let v = copy(a)
    (a, b) = (b, a + b)
    return emitted(v)
}

fn main() [use] {
    use StdConsole()
    let c = Mut Countdown { left: 3 }
    for x in next(c) {
        println("down ${x}")
    }
    let total = 0
    let fib = Fib { limit: 10 }
    for n in fib {
        total = total + n
    }
    println("total ${total}")
    let d = Mut Countdown { left: 1 }
    let first = next(d)
    println(first is Emitted)
    let second = next(d)
    println(second is Finished)
}
//= stdout
//= down 2
//= down 1
//= down 0
//= total 20
//= true
//= true

//--- i2_a_literal_union_decodes_unchecked
// (i2) A literal union on the wire is its base type: a string the union does
// not list decodes, closed or open (the check at decode belongs to the
// named-unions build, which must not touch this until it lands).
import std.codec

type Closed = "A" | "B"
type Open = "A" | "B" | Other Str

struct Loose { code: Str }
struct Strict { code: Closed }
struct Wide { code: Open }

actor effect Sink {
    send fn code(c: Closed) => !c
}

fn main() [use] {
    use StdConsole()
    let bytes = encode(Loose { code: "Z" })
    println(to_hex(bytes))
    let strict = decode<Strict>(bytes)
    if strict is None {
        println("strict refused")
    } else {
        println("strict accepted ${strict.code}")
    }
    let wide = decode<Wide>(bytes)
    if wide is None {
        println("wide refused")
    } else {
        println("wide accepted ${wide.code}")
    }
}
//= stdout
//= 000000015a
//= strict accepted Z
//= wide accepted Z
