// [fn-reach] The five `from_str` functions of std each live in their result type's
// namespace; the full name picks one, a bare call picks by the expected type.
//
// Compile-and-run data ([test-run-data]).

//--- the_full_names

fn main() [use] -> None {
    use StdConsole()
    println("${Int.from_str("12") ?: -1} ${Long.from_str("9000000000") ?: -1L}")
    println("${Double.from_str("1.5") ?: 0.0} ${Bool.from_str("true") ?: false}")
    println("${Str.from_str("x") ?: "none"} ${Int.from_str("no") ?: -1}")
}
//= stdout
//= 12 9000000000
//= 1.5 true
//= x -1

//--- a_bare_call_by_the_expected_type

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = from_str("34")
    let b: Bool? = from_str("false")
    println("${n ?: 0} ${b ?: true}")
}
//= stdout
//= 34 false
