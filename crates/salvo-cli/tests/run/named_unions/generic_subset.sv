// [union-generic] A generic binds the subset its arguments hold, on both backends: the value
// comes back as the same arm it went in as, two uses of `T` join into the smallest subset
// holding both, a partial set in a parameter is generic over its open arguments, and a
// function taking the arm itself outranks one taking its payload.

//--- a_generic_returns_the_same_arm
fn same<T>(x: T) -> T => !x {
    return x
}

fn describe(n: Int | Long) -> Str => n {
    return when n {
        is Int n_int { "int ${n_int}" }
        is Long n_long { "long ${n_long}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int | Long = 3
    let b: Int | Long = 4L
    println(describe(same(a)))
    println(describe(same(b)))
}
//= stdout
//= int 3
//= long 4

//--- two_uses_join_into_the_smallest_subset
fn pick<T>(x: T, y: T, first: Bool) -> T => !x, !y {
    return if first { x } else { y }
}

fn describe(n: Int | Long | Double) -> Str => n {
    return when n {
        is Int n_int { "int ${n_int}" }
        is Long n_long { "long ${n_long}" }
        is Double n_double { "double ${n_double}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int | Long = 3
    println(describe(pick(a, 2.5, true)))
    let b: Int | Long = 5
    println(describe(pick(b, 2.5, false)))
}
//= stdout
//= int 3
//= double 2.5

//--- a_one_arm_subset_in_a_parameter_is_generic_over_the_arguments_the_function_declares
type Either<A, B> = Left A | Right B

fn Either.spend<B>(l: Either<Int, B>.Left) -> Str => l {
    let Left l_left = l
    return "left ${l_left}"
}

fn Int.spend<A>(r: Either<A, Int>.Right) -> Str => r {
    let Right r_right = r
    return "right ${r_right}"
}

fn left(e: Either<Int, Str>) -> Str => !e {
    if e is Left {
        return spend(e)
    }
    return "other"
}

fn right(e: Either<Str, Int>) -> Str => !e {
    if e is Right {
        return spend(e)
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Either<Int, Str> = Either.Left 1
    let b: Either<Str, Int> = Either.Right 2
    println(left(a))
    println(right(b))
}
//= stdout
//= left 1
//= right 2

//--- the_arm_outranks_its_payload
type Verdict = Good Int | Bad Str

fn Verdict.Good.rank(g: Verdict.Good) -> Str => g {
    let Good g_good = g
    return "arm ${g_good}"
}

fn Int.rank(n: Int) -> Str {
    return "payload ${n}"
}

fn Str.rank(s: Str) -> Str {
    return "bad ${s}"
}

fn main() [use] -> None {
    use StdConsole()
    let v: Verdict = Verdict.Good 7
    println(rank(v) over *)
    println(rank(5))
}
//= stdout
//= arm 7
//= payload 5

//--- a_payload_lifts_into_the_union_payload_of_its_tag
type IntOrStr = Int | Str : ToStr<self> by auto/
type Wide = Good IntOrStr | Bad Str
type Narrow = Good Int | Bad Str

fn name(w: Wide) -> Str => w {
    return when w {
        is Good w_good { "good ${w_good}" }
        is Bad w_bad { "bad ${w_bad}" }
    }
}

fn widen(n: Narrow) -> Wide => !n {
    return n
}

fn main() [use] -> None {
    use StdConsole()
    let a: Narrow = Narrow.Good 1
    let b: Narrow = Narrow.Bad "no"
    println(name(widen(a)))
    println(name(widen(b)))
}
//= stdout
//= good 1
//= bad no

//--- a_when_over_a_one_arm_subset_matches_the_payload_union
type IntOrStr = Int | Str
type Wide = Good IntOrStr | Bad Str

fn name(w: Wide) -> Str => !w {
    if w is Good w_good {
        return when w_good {
            is Int i { "int ${i}" }
            is Str s { "str ${s}" }
        }
    }
    return "bad"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Wide = Wide.Good 5
    let b: Wide = Wide.Good "x"
    let c: Wide = Wide.Bad "no"
    println(name(a))
    println(name(b))
    println(name(c))
}
//= stdout
//= int 5
//= str x
//= bad

//--- a_subset_written_with_its_unions_arguments
// [union-subset-arguments] `Tri<Int, Str, Bool>.(X | Y)` names the union's arguments before the arms,
// `Tri<Int, Str, C>.(X | Y)` declares the third as a generic of the function.
type Tri<A, B, C> = X A | Y B | Z C

fn two(t: Tri<Int, Str, Bool>.(X | Y)) -> Str => t {
    return when t {
        is X t_x { "x ${t_x}" }
        is Y t_y { "y ${t_y}" }
    }
}

fn declared<C>(t: Tri<Int, Str, C>.(X | Y)) -> Int => t {
    return when t {
        is X { 1 }
        is Y { 2 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Tri<Int, Str, Bool> = X 3
    let b: Tri<Int, Str, Bool> = Y "two"
    if a is X {
        println(two(a))
        println(declared(a))
    }
    if b is Y {
        println(two(b))
        println(declared(b))
    }
}
//= stdout
//= x 3
//= 1
//= y two
//= 2
