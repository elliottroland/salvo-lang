// [qual-retype] [ir-retype] `place ::= L` is `place = place :: L`: a drop or
// keep list re-types the place and writes nothing; a written type or the
// bare form converts the place's value and writes it back.

//--- retyping_statements
fn shout(s: Str) [Console] -> None {
    println("${s}!")
}

type Text = Proved NonEmpty Str | Unproved Str

fn texts(n: Int) -> Text {
    if n > 0 {
        return Proved("abc" as! NonEmpty)
    }
    return Unproved ""
}

fn pick(b: Bool) -> Int | Str {
    if b {
        return 7
    }
    return "s"
}

fn main() [use] {
    use StdConsole()
    // A `Mut Str` with `Mut` dropped, then passed where a `Str` goes: a
    // `StringBuilder` read as a `String` on Kotlin, nothing on Rust.
    let m = Mut Str("ab")
    append(m, "c")
    m ::= -Mut
    shout(m)
    let n = Mut Str("x")
    n = n :: -Mut
    shout(n)
    // A collapse written back: the place holds the `Str` arm from here on.
    let s: Text | Str = texts(1)
    s ::= Str
    shout(s)
    let t: Text | Str = texts(0)
    t = t :: Str
    shout("[${t}]")
    // The bare form forgets a narrowing.
    let u = pick(true)
    if u is Int {
        u ::=
        when u {
            is Int { println("int ${u}") }
            is Str { println("str ${u}") }
        }
    }
}

type IntOrStr = Int | Str
//= stdout
//= abc!
//= x!
//= abc!
//= []!
//= int 7
