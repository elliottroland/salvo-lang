// [union-ceiling] A written set is a subset of its union and runs as that
// union: the arms sit at the ceiling's positions, so a subset value passes
// where the whole union is wanted, and a test over the whole tells the
// arms apart, on both backends.

//--- a_subset_behaves_as_its_ceiling
type Number = Int | Long | Double

fn describe(n: Number) -> Str {
    return when n {
        is Int n_int { "int ${n_int}" }
        is Long n_long { "long ${n_long}" }
        is Double n_double { "double ${n_double}" }
    }
}

fn whole_of_a_subset(x: Int | Long) -> Number {
    return x ::
}

fn read(x: Int | Long) -> Str {
    return when x {
        is Int { "int" }
        is Long { "long" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int | Long = 5
    let b: Int | Long = 7L
    println(read(a))
    println(read(b))
    println(describe(whole_of_a_subset(a)))
    println(describe(whole_of_a_subset(b)))
    println(describe(2.5))
}
//= stdout
//= int
//= long
//= int 5
//= long 7
//= double 2.5

//--- a_tagged_subset_runs_as_its_ceiling
type Verdict = Good Int | Bad Str | Unsure Bool

fn name(v: Good Int | Bad Str) -> Str {
    return when v {
        is Good n { "good ${n}" }
        is Bad s { "bad ${s}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Good Int | Bad Str = Verdict.Good 3
    let b: Good Int | Bad Str = Verdict.Bad "no"
    println(name(a))
    println(name(b))
}
//= stdout
//= good 3
//= bad no

//--- a_mut_set_keeps_its_mut_at_run_time
struct A canbe Mut { xs: Mut List<Int> }
struct B canbe Mut { name: Str }
struct C canbe Mut { n: Int }
type AnyABC = A | B | C
type MAbc = Mut A | Mut B | Mut C

fn grow(v: MAbc.(A | B)) -> None {
    when v {
        is A v_a { add(v_a.xs, 9) }
        is B { }
    }
}

fn wide_mut(u: MAbc) -> None {
    if u is A | B {
        grow(u)
    }
}

fn main() [use] -> None {
    use StdConsole()
    let u: MAbc = Mut A { xs: Mut List(1) }
    wide_mut(u)
    if u is A u_a {
        println(size(u_a.xs))
    }
}
//= stdout
//= 2

//--- a_subset_that_is_not_a_prefix_keeps_the_ceilings_positions
// `Long | Double` sits at positions 1 and 2 of `Number`: into the ceiling and
// back, through a join, a tuple, a list, the `else` of a test, and text.
type Number = Int | Long | Double : ToStr<self> by auto/

fn describe(n: Number) -> Str {
    return when n {
        is Int n_int { "int ${n_int}" }
        is Long n_long { "long ${n_long}" }
        is Double n_double { "double ${n_double}" }
    }
}

fn read(x: Long | Double) -> Str {
    return when x {
        is Long { "long" }
        is Double { "double" }
    }
}

fn pick(c: Bool, a: Long | Double, b: Long | Double) -> Long | Double {
    let z = if c { copy(a) } else { copy(b) }
    return z
}

fn back(n: Number) -> Str {
    if n is Long | Double {
        return read(n ::)
    }
    return "int"
}

fn rest(n: Number) -> Str {
    if n is Int {
        return "int"
    }
    return when n {
        is Long { "long" }
        is Double { "double" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Long | Double = 7L
    let b: Long | Double = 2.5
    println(describe(copy(a)))
    println(describe(copy(b)))
    println(back(copy(a)))
    println(back(3))
    println(read(pick(false, copy(a), copy(b))))
    let t: (Long | Double, Int) = (copy(b), 1)
    println(read(t.0))
    let xs: List<Long | Double> = List<Long | Double>(copy(a), copy(b))
    for x in xs {
        println(read(copy(x)))
    }
    println(rest(copy(b)))
    println("${a} ${b}")
}
//= stdout
//= long 7
//= double 2.5
//= long
//= int
//= double
//= double
//= long
//= double
//= double
//= 7 2.5

//--- a_tagged_subset_that_is_not_a_prefix
type Verdict = Good Int | Bad Str | Unsure Bool

fn name(v: Bad Str | Unsure Bool) -> Str {
    return when v {
        is Bad s { "bad ${s}" }
        is Unsure u { "unsure ${u}" }
    }
}

fn whole(v: Verdict) -> Str {
    return when v {
        is Good n { "good ${n}" }
        is Bad s { "bad ${s}" }
        is Unsure u { "unsure ${u}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Bad Str | Unsure Bool = Verdict.Unsure true
    let b: Bad Str | Unsure Bool = Verdict.Bad "no"
    println(name(a))
    println(name(b))
    println(whole(a ::))
    println(whole(b ::))
}
//= stdout
//= unsure true
//= bad no
//= unsure true
//= bad no
