// [option] How Rust spells a nested optional: `Option<Option<T>>`, built level by level. A `Some`
// fills the slot's own payload (`Some None` into an `Int??` is `Some(None)`), and the payload of a
// `None?` is the unit.

//--- a_nested_optional_is_an_option_of_an_option
fn depth(x: Int??) [] -> Int => x {
    //~ emits: pub fn depth(x: &Option<Option<i32>>) -> i32 {
    if x is None {
        return 0
    }
    return 1
}

fn main() [use] -> None {
    use StdConsole()
    //~ emits: let mut b: Option<Option<i32>> = Some(None);
    let b: Int?? = Some None
    //~ emits: let mut c: Option<Option<i32>> = Some(Some(3i32));
    let c: Int?? = 3
    println("${depth(b)} ${depth(c)}")
}

//--- some_none_of_an_optional_none_holds_the_unit
fn maybe_unit(b: Bool) [] -> None? => b {
    //~ emits: return Some(());
    if b {
        return Some None
    }
    return None
}

fn main() [use] -> None {
    use StdConsole()
    println("${maybe_unit(true) is None}")
}
