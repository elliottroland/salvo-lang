// The subject-less `when` [when-condition] [kt-when-cond].

//--- a_subjectless_when_emits_a_subjectless_kotlin_when
// [kt-when-cond] Kotlin has the same construct, so the source shape
// survives: `cond -> { … }` arms closed by `else -> { … }`. Being total it
// is an expression without the `else null` filler an `if` chain needs
// [expr-if-else-none]. (`WHEN_COND_DEMO` in codegen_tests.rs, which keeps the
// assertions scoped to `classify`.)
// [when-condition] A condition chain with a mandatory `else`, in value and
// statement position, with `is` heads that narrow, a chain that returns from
// every branch, and one nested inside a subject `when`'s arm.
fn classify(n: Int) -> Str {
    return when {
        n < 0 { "negative" }
        n == 0 { "zero" }
        else { "positive" }
    }
}

fn sign(n: Int) -> Int {
    when {
        n < 0 { return -1 }
        n > 0 { return 1 }
        else { return 0 }
    }
}

fn describe(value: Str | Int) [Console] -> None => !value {
    when {
        // An `is` head still declares its binding at the top of the arm.
        //~ emits: val s: String = ((value as StrOrInt.Str).value as String)
        value is Str s { println("str ${s}") }
        else {
            let Int value_int = value
            println("int ${value_int}")
        }
    }
}

fn label(n: Int) [Console] -> Str {
    let tag = when {
        n < 10 { "small" }
        n < 100 {
            println("  medium branch")
            "medium"
        }
        else { "large" }
    }
    return tag
}

fn nested(o: Result<Int, Str>) [Console] -> None => !o {
    when o {
        is Ok o_ok {
            when {
                o_ok > 0 { println("positive ok ${o_ok}") }
                else { println("nonpositive ok ${o_ok}") }
            }
        }
        is Err o_err {
            println("err ${o_err}")
        }
    }
}

fn main() [use] -> None {
    use StdConsole
    println(classify(-5))
    println(classify(0))
    println(classify(7))
    println("sign ${sign(-3)} ${sign(0)} ${sign(9)}")
    describe("hi")
    describe(42)
    println(label(5))
    println(label(50))
    println(label(500))
    nested(Ok(3))
    nested(Err("bad"))
}

type StrOrInt = Str | Int
