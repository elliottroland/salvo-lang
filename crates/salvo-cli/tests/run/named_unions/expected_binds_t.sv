// [union-generic] [inference-written-wins] Arguments that bind a type variable two ways take it
// from the type written for the result, each argument wrapped into it.
//
// Compile-and-run data ([test-run-data]).

//--- the_expected_union_binds_a_type_variable_the_arguments_disagree_on
type IntOrStr = Int | Str

fn pick<T>(a: T, b: T, first: Bool) -> T => !a, !b {
    if first {
        return a
    }
    return b
}

fn show(v: IntOrStr) -> Str {
    return when v {
        is Int v_int { "int ${v_int}" }
        is Str v_str { "str ${v_str}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let m: IntOrStr = pick(1, "x", true)
    let n: IntOrStr = pick(1, "x", false)
    let k = pick(2, 3, true)
    println(show(m))
    println(show(n))
    println("${k}")
}
//= stdout
//= int 1
//= str x
//= 2
