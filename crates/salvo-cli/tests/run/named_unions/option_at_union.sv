// [option] [generic-union-span] A generic `T?` instantiated at a union `T = Int | Str`, through
// a generic fn and back to the concrete optional: both backends spell it as one optional of the
// union, not as a nested one.

//--- a_generic_optional_at_a_union
type Num = Int | Str

fn id<T>(x: T?) [] -> T? => !x {
    return x
}

fn absent<T>(x: T?) [] -> Bool => x {
    return x is None
}

fn show(x: Num?) [] -> Str => x {
    if x is None {
        return "none"
    }
    return "some"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Num? = 3
    let b: Num? = None
    println(show(id(copy(a))))
    println(show(id(copy(b))))
    println("${absent(a)} ${absent(b)}")
}
//= stdout
//= some
//= none
//= false true
//--- a_lent_optional_at_a_union
type Num = Int | Str

fn first_of<T>(xs: List<T>) [] -> (T in xs)? => xs {
    return xs.get(0)
}

fn show(x: Num?) [] -> Str => x {
    if x is None {
        return "none"
    }
    if x is Str x_str {
        return "str ${x_str}"
    }
    return "int"
}

fn main() [use] -> None {
    use StdConsole()
    let a = List<Num>("x", 2)
    let b = List<Num>()
    let f: Num? = copy(first_of(a))
    let g: Num? = copy(first_of(b))
    println(show(f))
    println(show(g))
}
//= stdout
//= str x
//= none
