// the re-typing `x ::= -Q` and `x :: -Q` after an arm test [qual-retype]
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- re_typing

import std.throw

fn wrapped(n: Int) [Throw<Str>] -> Result<Int, Str> {
    if n < 0 {
        throw("negative")
    }
    if n == 0 {
        return Err("zero")
    }
    return Ok(n)
}

fn limit(n: Int) [Throw<Int>] -> Int {
    if n > 4 {
        throw(n)
    }
    return n
}

fn describe(n: Int) [Console] -> None {
    let nested = try { wrapped(n) }
    when nested {
        is Ok {
            nested ::= -Ok
            when nested {
                is Ok {
                    println("value ${nested}")
                }
                is Err {
                    println("error ${nested}")
                }
            }
        }
        is Thrown {
            println("thrown ${nested}")
        }
    }
}

fn main() [use] -> None {
    use StdConsole
    describe(7)
    describe(0)
    describe(-1)
    let mixed = try {
        let a = wrapped(1)
        limit(9)
    }
    when mixed {
        is Ok {
            println("mixed ok ${mixed}")
        }
        is Thrown {
            mixed ::= -Thrown
            when mixed {
                is Str {
                    println("message text ${mixed}")
                }
                is Int {
                    println("message number ${mixed}")
                }
            }
        }
    }
}
//= stdout
//= value 7
//= error zero
//= thrown negative
//= message number 9

//--- dropping_mut_converts_the_builder
// [qual-retype] [str-drop-mut] Dropping `Mut` is the one re-typing that
// changes a representation: Kotlin's `Mut Str` is a `StringBuilder`. A read
// of the re-typed subject, or a binding of `m :: -Mut`, is the plain `Str` by a
// `Mut` drop (the pipeline record D2 `Test`, 2026-10-30, for the lift it
// replaced). Before, the `if` form cast the
// builder to `String` (a `ClassCastException`) and the `when` form passed
// the builder where a `String` was wanted (refused by kotlinc).

fn size_of(s: Str) [] -> Int {
    return size(s)
}

fn main() [use] -> None {
    use StdConsole()
    let m: Mut Str | Int = Mut Str("hi")
    if m is Str {
        m ::= -Mut
        println("if ${size_of(m)} ${m == "hi"}")
        let copied = m
        println(copied)
    }
    when m {
        is Str {
            m ::= -Mut
            println("when ${size_of(m)} ${m == "hi"}")
        }
        is Int { println("int") }
    }
    when m {
        is Str {
            let s = m :: -Mut
            println("bound ${size_of(s)} ${s == "hi"}")
        }
        is Int { println("int") }
    }
    if m is Str {
        let t = m :: -Mut
        println("if bound ${size_of(t)}")
    }
}

type StrOrInt = Mut Str | Int
//= stdout
//= if 2 true
//= hi
//= when 2 true
//= bound 2 true
//= if bound 2
