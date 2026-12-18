// [name-reserved] Every name the compiler makes ends in `_`, which no source
// name may, so a program's own local is never captured by one. Each program
// declares locals spelled as the compiler's names were before the rule (a
// narrowing `v~2` was `v_2`, the `do` loop's flag `__first~1` was
// `__first_1`, a pick's temporary `__pick1`, an effect parameter `console`).

//--- a_narrowing_does_not_capture_a_local_named_like_it

fn shadowing(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    let v_2 = n
    let k = 0
    while k < 1 {
        let Int v_int = v
        println("${v_int + v_2}")
        k++
    }
}

fn shadowing_do(x: Int | Str, n: Int) [Console] -> None {
    let v = x
    if v !is Int {
        return
    }
    let v_2 = n
    let v_3 = n + 1
    let k = 0
    do {
        let Int v_int2 = v
        println("${v_int2 + v_2 + v_3}")
        k++
    } while k < 1 && v_2 > 0
}

fn main() [use] -> None {
    use StdConsole()
    shadowing(10, 2)
    shadowing_do(10, 2)
}

type IntOrStr = Int | Str
//= stdout
//= 12
//= 15

//--- locals_spelled_like_the_old_generated_names_are_the_programs

fn maybe(n: Int) -> Int | None {
    if n > 0 {
        return n
    }
    return None
}

fn kind(x: Int | Str) -> Str {
    when x {
        is Int {
            return "int"
        }
        is Str {
            return "str"
        }
    }
}

fn spelled(x: Int | Str, n: Int) [Console] -> None {
    let __first_1 = 1
    let __a0 = 2
    let __v = 3
    let __pick1 = 4
    let __subject_1 = 5
    let console = 6
    let y = x
    let k = 0
    do {
        k++
    } while k < n
    let m = maybe(n) ?: 0
    println("${kind(y)} ${k} ${m}")
    println("${__first_1} ${__a0} ${__v} ${__pick1} ${__subject_1} ${console}")
}

fn main() [use] -> None {
    use StdConsole()
    spelled(7, 2)
    spelled("s", 0)
}

type IntOrStr = Int | Str
//= stdout
//= int 2 2
//= 1 2 3 4 5 6
//= str 1 0
//= 1 2 3 4 5 6

//--- a_parameter_named_like_a_rust_keyword_meets_no_effect_parameter
// Rust cannot write `super` even raw, so a parameter named `super` is renamed
// `__super_`, away from the effect `Super`'s parameter `super_`.

effect Super {
    fn level() -> Int
}

handler Fixed for Super {
    fn level() -> Int {
        return 3
    }
}

fn lift(super: Int) [Super] -> Int {
    return super + level()
}

fn main() [use] -> None {
    use StdConsole()
    use Fixed()
    println("${lift(4)}")
}
//= stdout
//= 7
