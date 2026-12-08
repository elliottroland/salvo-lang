// [kt-option-box] A generic `T?` instantiated at an optional `T`: `first` over a `List<Int?>`
// answers an `Int??`, whose `Some None` (the first element is `None`) is not the empty list's `None`.

//--- first_of_a_list_of_optionals
// BACKENDS: kotlin
fn first_of<T>(xs: List<T>) [] -> (T in xs)? => xs {
    return xs.get(0)
}

fn show(x: Int??) [] -> Str => x {
    if x is Some None {
        return "first is None"
    }
    if x is None {
        return "empty"
    }
    if x is Int {
        return "first is ${x}"
    }
    return "?"
}

fn main() [use] -> None {
    use StdConsole()
    let a = List<Int?>(None, 2)
    let b = List<Int?>(3)
    let c = List<Int?>()
    let d = List<Int>(4, 5)
    println(show(copy(first_of(a))))
    println(show(copy(first_of(b))))
    println(show(copy(first_of(c))))
    let plain: Int? = copy(first_of(d))
    println("${plain ?: -1}")
}
//= stdout
//= first is None
//= first is 3
//= empty
//= 4
