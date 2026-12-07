// [option] A nested optional is refused at code generation, loudly, until the
// backend spells one: a value whose type holds one, and a call that makes its
// callee's `T?` one.

//--- a_written_nested_optional_is_refused
fn depth(x: Int??) [] -> Int => x {
    //~ refused[option:nested-not-yet]
    if x is None {
        return 0
    }
    return 1
}

fn main() [use] -> None {
    use StdConsole()
    println("${depth(None)}")
}

//--- a_generic_optional_at_an_optional_is_refused
fn some<T>(x: T) [] -> T? => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let v: Int? = 3
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let w = some(v)
    println("${w is None}")
}

//--- an_optional_written_as_a_union_with_none_at_an_optional_is_refused
fn maybe<T>(x: T) [] -> T | None => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let v: Int? = 3
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let w = maybe(v)
    println("${w is None}")
}

//--- an_option_at_an_optional_is_refused
fn wrap<T>(x: T) [] -> Option<T> => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let v: Int? = None
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let w = wrap(v)
    println("${w is None}")
}

//--- a_std_lookup_at_an_optional_element_is_refused
fn main() [use] -> None {
    use StdConsole()
    let m: Map<Str, Int?> = Map()
    //~ refused[option:nested-not-yet]
    let g = m.get("a")
    println("${g is None}")
}

//--- a_generic_struct_field_at_an_optional_is_refused
struct Slot<T> {
    v: T?
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    let s = Slot<Int?> { v: n }
    //~ refused[option:nested-not-yet]
    println("${s.v is None}")
}
