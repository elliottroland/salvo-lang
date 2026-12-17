// [option-arms] `Option` as std's named union `Option<T>(s)`: a narrowed optional is its `Some`
// arm, whose scalar binder is a copy, so a step is assigned back (`if o is Int n { n++; o = n }`)
// and the arm is copied by `let`; nested optionals keep
// their levels; an optional of a projection (`Option<Str>(xs)`, `(Str in xs)?`) reads the element
// where it is.

//--- a_narrowed_optional_is_assigned_its_stepped_binder
fn main() [use] -> None {
    use StdConsole()
    let o: Int? = 3
    if o is Int o_int {
        o_int++
        o = o_int
        let n = o
        o_int++
        o = o_int
        println("${n} ${o_int}")
    }
    println("${o ?: 0}")
    let none: Int? = None
    println("${none ?: 0}")
}
//= stdout
//= 4 5
//= 5
//= 0

//--- nested_optionals_keep_their_levels
fn level(x: Int??) -> Str {
    if x is Some None {
        return "some none"
    }
    if x is None {
        return "none"
    }
    if x is Int x_int {
        return "some ${x_int}"
    }
    return "unreachable"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int?? = None
    let b: Int?? = Some None
    let c: Int?? = Some(Some 3)
    let d: Int?? = 4
    println(level(a))
    println(level(b))
    println(level(c))
    println(level(d))
    println("${flat(c) ?: 0} ${flat(b) ?: 7}")
}
//= stdout
//= none
//= some none
//= some 3
//= some 4
//= 3 7

//--- an_optional_of_a_projection_reads_in_place
fn head_of(xs: List<Str>) -> Option<Str>(xs) {
    return get(xs, 0)
}

fn second(xs: List<Str>) -> (Str in xs)? {
    return get(xs, 1)
}

fn main() [use] -> None {
    use StdConsole()
    let xs = List("alpha", "beta")
    let a: (Str in xs)? = head_of(xs)
    let b: Option<Str>(xs) = second(xs)
    if a is Some a_some {
        println("${a_some} ${size(a_some)}")
    }
    println(b ?: "-")
    let ys = List<Str>()
    println(head_of(ys) ?: "empty")
}
//= stdout
//= alpha 5
//= beta
//= empty

//--- a_narrowed_optional_is_assigned_the_other_arm
fn main() [use] -> None {
    use StdConsole()
    let o: Int? = None
    if o is None {
        o = 3
    }
    let m: Int? = 4
    if m is Int {
        m = None
    }
    let n: Int?? = Some None
    if n is Some None {
        n = Some 5
    }
    println("${o ?: 0} ${m ?: 10} ${flat(n) ?: 0}")
}
//= stdout
//= 3 10 5
