// [kt-none-unit] [kt-option-box] `None` as a return type is Kotlin's `Unit`, a separate case from
// `None` as an arm (`null`): a `-> None` fn, its result kept and passed to a generic fn, a
// `Result<None, E>`, and a `None?`, whose `Some None` is a box.

//--- none_as_a_result_and_a_payload
fn log(xs: Mut List<Str>, s: Str) [] -> None => xs: Mut, !s {
    add(xs, s)
}

fn check(ok: Bool) [] -> Result<None, Str> => ok {
    if ok {
        return Ok None
    }
    return Err "bad"
}

fn ident<T>(x: T) [] -> T => !x {
    return x
}

fn show(r: Result<None, Str>) [] -> Str => r {
    return when r {
        is Ok { "ok" }
        is Err { "err ${r}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let xs: Mut List<Str> = Mut List<Str>()
    log(xs, "a")
    let v: None = ident(log(xs, "b"))
    let held = List<None>(v)
    println("${size(xs)} ${size(held)} ${show(check(true))} ${show(check(false))}")
}
//= stdout
//= 2 1 ok err bad

//--- an_optional_of_none
// BACKENDS: kotlin
fn maybe_unit(b: Bool) [] -> None? => b {
    if b {
        return Some None
    }
    return None
}

fn ident<T>(x: T) [] -> T => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let a = maybe_unit(true)
    let b = maybe_unit(false)
    println("${a is None} ${b is None}")
    let w: None? = ident(a)
    println("${w is None}")
}
//= stdout
//= false true
//= false

//--- a_type_variable_bound_to_none
// BACKENDS: kotlin
// `T = None`: the `None` value boxes as the inner `None`, and a `T` read back out of the `T?` is the
// `None` value again.
fn unwrap_or<T>(x: T?, d: T) [] -> T => !x, !d {
    return x ?: d
}

fn first_of<T>(xs: List<T>) [] -> (T in xs)? => xs {
    return xs.get(0)
}

fn ret_none() [] -> None {
}

fn main() [use] -> None {
    use StdConsole()
    let a: None? = Some None
    let u: None = unwrap_or(a, None)
    let held = List<None>(u, ret_none())
    println("${size(held)}")
    let f: None? = copy(first_of(held))
    let empty = List<None>()
    let e: None? = copy(first_of(empty))
    println("${f is None} ${e is None}")
}
//= stdout
//= 2
//= false true
