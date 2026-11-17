// [op-optional-operand] An operator is its call, optional operands
// included (user decision 2026-11-14): with an `eq`, `cmp` or `plus` that
// takes a `Str?`, `w == maybe`, `w < maybe` and `w + maybe` are those
// calls, emitted as calls on both backends.
//
// Compile-and-run data ([test-run-data]).

//--- an_operator_calls_a_function_taking_an_optional
struct Word {
    text: Str
}

fn eq(a: Word, b: Str?) [] -> Bool => a, b {
    if b is Str s {
        return a.text == s
    }
    return false
}

fn cmp(a: Word, b: Str?) [] -> Int => a, b {
    if b is Str s {
        return cmp(a.text, s)
    }
    return 1
}

fn plus(a: Word, b: Str?) [] -> Word => a, b {
    if b is Str s {
        return Word { text: "${a.text}${s}" }
    }
    return Word { text: a.text }
}

fn word(s: Str, at: Int, n: Int) -> proj(s) Str? {
    return s.substr(at, at + n)
}

fn main() [use] -> None {
    use StdConsole()
    let text = "false"
    let w = Word { text: "false" }
    println("${w == word(text, 0, 5)} ${w == word(text, 0, 4)} ${w == word(text, 2, 9)}")
    println("${w != word(text, 0, 5)} ${w != word(text, 2, 9)}")
    println("${w < word(text, 1, 4)} ${w > word(text, 2, 9)} ${w <= word(text, 0, 5)}")
    let more = w + word("-ish", 0, 4)
    let same = w + word("", 3, 1)
    println("${more.text} ${same.text}")
}
//= stdout
//= true false false
//= false true
//= false true true
//= false-ish false
