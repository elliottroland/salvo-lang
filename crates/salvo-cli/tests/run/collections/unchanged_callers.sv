// [fn-reach] [mod-suffix] Functions that moved into a namespace keep answering their old spellings:
// a bare call, a dot call, a module selector, and an import of the base name.
//
// Compile-and-run data ([test-run-data]).

//--- a_bare_name_still_reaches_the_namespaced_function

fn main() [use] -> None {
    use StdConsole()
    println(to_str(12))
    println(to_str(true))
    println("12".size())
    println(cmp(1, 2))
    println(bit_and(6, 3))
}
//= stdout
//= 12
//= true
//= 2
//= -1
//= 2

//--- a_module_selector_finds_the_namespaced_function

fn main() [use] -> None {
    use StdConsole()
    let xs = List(1, 2, 3)
    println(core/list/size(xs))
    println(xs.(core/list/size)())
}
//= stdout
//= 3
//= 3
