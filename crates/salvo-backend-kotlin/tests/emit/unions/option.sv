// [kt-option-box] How Kotlin spells an optional: a plain `X?` with nothing added where the payload
// is known not to be optional; `Any?` for a nested optional, built with `salvo.some` and read
// with `salvo.unsome`; a type variable's `T?` built and read the same way.

//--- a_flat_optional_is_a_nullable
fn pick(x: Int?) [] -> Int => x {
    //~ emits: fun pick(x: Int?): Int
    //~ !emits: salvo.unsome
    return x ?: 0
}

fn main() [use] -> None {
    use StdConsole()
    //~ emits: val y: Int? = 3
    let y: Int? = 3
    println("${pick(y)}")
}

//--- a_nested_optional_is_any_with_a_box
fn depth(x: Int??) [] -> Int => x {
    //~ emits: fun depth(x: Any?): Int
    //~ emits: (salvo.unsome((x as Any?)!!) as Int?)
    if x is Some None {
        return 1
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    //~ emits: val b: Any? = salvo.some(null)
    let b: Int?? = Some None
    println("${depth(b)}")
}

//--- a_type_variable_optional_boxes
fn wrap<T>(x: T) [] -> T? => !x {
    //~ emits: return (salvo.some(x) as T?)
    return x
}

fn get_or<T>(x: T?, d: T) [] -> T => !x, !d {
    //~ emits: (salvo.unsome((x as Any?)!!) as T)
    return x ?: d
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ emits: val w: Any? = (salvo.main.wrap(n) as Any?)
    let w: Int?? = wrap(n)
    println("${get_or(wrap(3), 0)} ${w is None}")
}

//--- a_host_signature_with_a_nested_optional_is_refused
// [kt-host-abi] Hand-written host code does not know the box. (No host file is written here.)
//~ refused[kt-option-box:unsupported]
//~ refused[platform-tree:missing-host-file]
platform fn lookup(xs: List<Int?>) [] -> Int?? => xs

fn main() [use] -> None {
    use StdConsole()
    println("${lookup(List<Int?>(1)) is None}")
}

//--- a_generic_host_at_an_optional_type_is_refused
// A generic host's raw `T?` is right at an `Int`, and refused at an `Int?`.
//~ refused[platform-tree:missing-host-file]
platform fn lookup<T>(xs: List<T>) [] -> T? => xs

fn main() [use] -> None {
    use StdConsole()
    println("${lookup(List<Int>(1)) ?: 0}")
    let ys = List<Int?>(None)
    //~ refused[kt-option-box:unsupported]
    println("${lookup(ys) is None}")
}

//--- a_generic_host_through_a_type_variable_is_refused
// The caller's own type variable may be bound to an optional in turn.
//~ refused[platform-tree:missing-host-file]
platform fn lookup<T>(xs: List<T>) [] -> T? => xs

fn through<U>(xs: List<U>) [] -> Bool => xs {
    //~ refused[kt-option-box:unsupported]
    return lookup(xs) is None
}

fn main() [use] -> None {
    use StdConsole()
    println("${through(List<Int>(1))}")
}
