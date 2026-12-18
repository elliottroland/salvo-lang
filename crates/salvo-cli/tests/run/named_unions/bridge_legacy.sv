// [union-bridge] [union-model] A named union written by its name is a type
// of its own beside the structural union written out arm by arm. They meet by
// arm type, never by position: the arms of `Number` sit at the ceiling's
// positions (`Int`, `Long`, `Double`, `Float`), and a written `Long | Int` or
// `(Int | Long)?` has others.

//--- a_legacy_union_enters_the_ceiling_by_arm_type
fn show(n: Number) [use] -> None {
    use StdConsole
    when n {
        is Int n_int { println("int ${n_int}") }
        is Long n_long { println("long ${n_long}") }
        is Double n_double { println("double ${n_double}") }
        is Float n_float { println("float ${n_float}") }
    }
}

fn widen(x: Int | Long) -> Number {
    return x ::
}

fn widen_reordered(x: Long | Int) -> Number {
    return x ::
}

fn widen_optional(x: (Long | Int)?) -> Number? {
    return x ::
}

fn main() [use] -> None {
    use StdConsole
    let a: Int | Long = 7
    show(widen(a))
    let b: Int | Long = 8L
    show(widen(b))
    let c: Long | Int = 9
    show(widen_reordered(c))
    let d: Long | Int = 10L
    show(widen_reordered(d))
    let e: (Long | Int)? = 11
    let f = widen_optional(e)
    if f is Some f_some {
        show(f_some)
    }
    let g: (Long | Int)? = None
    println("${widen_optional(g) is None}")
}
//= stdout
//= int 7
//= long 8
//= int 9
//= long 10
//= int 11
//= true

//--- the_ceiling_enters_a_legacy_union_by_arm_type
fn narrow(n: Number) -> (Int | Long)? {
    if n is Int | Long {
        return n ::
    }
    return None
}

fn narrow_reordered(n: Number) -> (Long | Int)? {
    if n is Int | Long {
        return n ::
    }
    return None
}

fn show(x: (Int | Long)?) [use] -> None {
    use StdConsole
    when x {
        is Int x_int { println("int ${x_int}") }
        is Long x_long { println("long ${x_long}") }
        is None { println("none") }
    }
}

fn show_reordered(x: (Long | Int)?) [use] -> None {
    use StdConsole
    when x {
        is Int x_int2 { println("int ${x_int2}") }
        is Long x_long2 { println("long ${x_long2}") }
        is None { println("none") }
    }
}

fn main() [use] -> None {
    use StdConsole
    show(narrow(3))
    show(narrow(4L))
    show(narrow(2.5))
    show_reordered(narrow_reordered(5))
    show_reordered(narrow_reordered(6L))
    show_reordered(narrow_reordered(2.5))
}
//= stdout
//= int 3
//= long 4
//= none
//= int 5
//= long 6
//= none

//--- a_named_union_inside_a_container_and_a_struct_keeps_its_arms
struct Holder {
    n: Number,
    xs: List<Number>,
}

fn weight(x: Number) -> Double {
    return when x {
        is Int x_int { x_int.to_double() }
        is Long x_long { x_long.to_double() }
        is Double x_double { x_double }
        is Float x_float { x_float.to_double() }
    }
}

fn show(h: Holder) [use] -> None {
    use StdConsole
    println("n ${weight(h.n)}")
    for x in h.xs {
        println("x ${weight(x)}")
    }
}

fn main() [use] -> None {
    use StdConsole
    let a: Number = 1
    let b: Number = 2L
    let c: Number = 3.5
    show(Holder { n: a, xs: List(b, c) })
    let w: Int | Long = 4
    let n: Number = w ::
    show(Holder { n: copy(n), xs: List(copy(n), n) })
}
//= stdout
//= n 1.0
//= x 2.0
//= x 3.5
//= n 4.0
//= x 4.0
//= x 4.0

//--- the_same_arms_in_another_order_meet_by_type
fn show(x: Long | Int | Float | Double) [use] -> None {
    use StdConsole
    when x {
        is Long x_long { println("long ${x_long}") }
        is Int x_int { println("int ${x_int}") }
        is Float { println("float") }
        is Double x_double { println("double ${x_double}") }
    }
}

fn back(x: Long | Int | Float | Double) -> Number {
    return x ::
}

fn main() [use] -> None {
    use StdConsole
    let a: Number = 1
    let b: Number = 2L
    let c: Number = 3.5
    show(a)
    show(b)
    show(c)
    let d: Long | Int | Float | Double = 4L
    when r = back(d) {
        is Int { println("int") }
        is Long { println("long") }
        is Double { println("double") }
        is Float { println("float") }
    }
}
//= stdout
//= int 1
//= long 2
//= double 3.5
//= long
