// [option-arms] An optional of a proper subset (`(Int | Long)?`) is held in its ceiling's runtime
// form, so a value read from a list of the subset, defaulted and passed on, is the same value on
// both backends.

//--- a_list_element_of_a_subset_is_read_and_defaulted
fn show(n: Int | Long) -> Str {
    if n is Int { return "int" }
    return "long"
}

fn main() [use] -> None {
    use StdConsole()
    let s: List<Int | Long> = List<Int | Long>(1 ::, 2L ::)
    let w = s.get(0)
    println(show(copy(w) ?: 9))
    let v = s.get(1)
    println(show(copy(v) ?: 9))
}
//= stdout
//= int
//= long
