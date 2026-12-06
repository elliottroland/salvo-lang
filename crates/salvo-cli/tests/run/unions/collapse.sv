// [union-collapse] [ir-coerce] A union stored where a non-union type is
// written for it collapses: whichever arm the value is in, its payload is the
// value of the written type. Each backend spells the core's arm map.

//--- two_tags_over_one_host_type
// `Ok Int | Err Int` into `Int` at an annotated `let`, a typed local, a
// local whose type was inferred from its first value, a declared return
// type, a struct field, a field assignment and a default; a branch under a
// written type collapses its join.
fn read(n: Int) -> Ok Int | Err Int {
    if n > 0 { return ok(n) }
    return err(n)
}

struct Pair canbe Mut {
    left: Int
    right: Int = read(-7)
}

fn first(n: Int) -> Int {
    return read(n)
}

fn main() [use] -> None {
    use StdConsole
    let a: Int = read(1)
    let b: Int = read(-2)
    println("${a} ${b}")
    let c: Int = 0
    c = read(3)
    println(c)
    let d = 0
    d = read(-12)
    println(d)
    println(first(4) + first(-5))
    let p = Mut Pair { left: read(6) }
    println("${p.left} ${p.right}")
    p.left = read(-8)
    println(p.left)
    let j: Int = if a > 0 { read(9) } else { 0 }
    println(j)
    let g = (n: Int) -> Int { return read(n) }
    let h: (x: Int) -> Int = (x) -> read(x)
    println(g(10) + h(-11))
}
//= stdout
//= 1 -2
//= 3
//= -12
//= -1
//= 6 -7
//= -8
//= 9
//= -1

//--- a_claim_and_its_base
// `Text` into `Str`: its two arms share one host type.
type Text = Proved NonEmpty Str | Unproved Str

fn label(s: Str) -> Text
=> !s {
    if s is NonEmpty { return Proved s }
    return Unproved "-"
}

fn main() [use] -> None {
    use StdConsole
    let x: Str = label("ab")
    let y: Str = label("")
    println("${x} ${y}")
}
//= stdout
//= ab -

//--- into_an_optional
// A union with `None` collapses into the optional of the written type; one
// without `None` into it too.
fn maybe(n: Int) -> Ok Int | Err Int | None {
    if n > 0 { return ok(n) }
    if n < 0 { return err(n) }
    return None
}

fn read(n: Int) -> Ok Int | Err Int {
    if n > 0 { return ok(n) }
    return err(n)
}

fn main() [use] -> None {
    use StdConsole
    let a: Int? = maybe(1)
    let b: Int? = maybe(-1)
    let c: Int? = maybe(0)
    let d: Int? = read(2)
    println("${a ?: 100} ${b ?: 100} ${c ?: 100} ${d ?: 100}")
}
//= stdout
//= 1 -1 100 2

//--- a_default_and_a_kept_parameter
// A parameter's default and a handler state's default collapse; so does a
// kept union parameter returned as its written result type.
fn read(n: Int) -> Ok Int | Err Int {
    if n > 0 { return ok(n) }
    return err(n)
}

fn shift(by: Int = read(-1)) -> Int {
    return by * 10
}

type Text = Proved NonEmpty Str | Unproved Str
type TextOrInt = Text | Int

fn plain(s: Text) -> Str {
    return copy(s)
}

fn width(s: Text) -> Int {
    let t: Str = s
    return t.size()
}

fn narrowed(s: Text | Int) -> Int {
    if s !is Int {
        let t: Str = copy(s)
        return t.size()
    }
    return 10
}

effect Tally {
    fn next() -> Int
}

handler Counting() for Tally {
    state {
        n: Int = read(-3)
    }

    fn next() -> Int {
        n = n + 1
        return n
    }
}

fn main() [use] -> None {
    use StdConsole
    use Counting()
    println("${shift()} ${shift(2)}")
    let e = "x"
    if e is NonEmpty {
        println(plain(Proved e))
    }
    println(plain(Unproved ""))
    println(width(Unproved "abc"))
    println(narrowed(Unproved "abcd") + narrowed(10))
    println(next())
}
//= stdout
//= -10 20
//= x
//=
//= 3
//= 14
//= -2
