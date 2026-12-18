// [qual-retype] [ir-retype] `place ::= L` is `place = place :: L`: a drop or
// keep list re-types the place and writes nothing; the bare form converts the
// place's value to its declared type and writes it back.

//--- retyping_statements
fn shout(s: Str) [Console] -> None {
    println("${s}!")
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
    // The bare form forgets a narrowing.
    let u = pick(true)
    if u is Int {
        u ::=
        when u {
            is Int u_int { println("int ${u_int}") }
            is Str u_str { println("str ${u_str}") }
        }
    }
}

type IntOrStr = Int | Str
//= stdout
//= abc!
//= x!
//= int 7
