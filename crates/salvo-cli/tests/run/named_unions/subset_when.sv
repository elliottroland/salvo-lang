// [union-narrow] A `when` over a subset lists only the subset's arms, and the other arms of
// its ceiling have a branch that traps. No program here reaches it: a value of a subset holds
// one of its arms, whatever the ceiling's other arms are.

//--- a_when_over_a_declared_subset_has_no_else
type Number = Int | Long | Double

fn read(x: Int | Long) -> Str {
    return when x {
        is Int x_int { "int ${x_int}" }
        is Long x_long { "long ${x_long}" }
    }
}

fn pass_on(x: Int | Long) -> Str {
    return read(x)
}

fn main() [use] -> None {
    use StdConsole()
    let a: Int | Long = 5
    let b: Int | Long = 7L
    println(read(a))
    println(read(b))
    println(pass_on(a))
    println(pass_on(b))
}
//= stdout
//= int 5
//= long 7
//= int 5
//= long 7

//--- a_when_over_a_narrowed_ceiling_lists_the_arms_it_was_narrowed_to
type Number = Int | Long | Double

fn describe(n: Number) -> Str {
    if n is Int | Long {
        return when n {
            is Int n_int { "int ${n_int}" }
            is Long n_long { "long ${n_long}" }
        }
    }
    let Double n_double = n
    return "double ${n_double}"
}

fn by_arm(n: Number) -> Long {
    return when n {
        is Int k { to_long(k) + 1L }
        is Long k { k }
        is Double { 0L }
    }
}

fn guarded(n: Number) -> Str {
    if n is Double {
        return "double"
    }
    return when n {
        is Int { "int" }
        is Long { "long" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(3))
    println(describe(4L))
    println(describe(2.5))
    println(by_arm(3))
    println(by_arm(4L))
    println(by_arm(2.5))
    println(guarded(3))
    println(guarded(4L))
    println(guarded(2.5))
}
//= stdout
//= int 3
//= long 4
//= double 2.5
//= 4
//= 4
//= 0
//= int
//= long
//= double

//--- a_when_over_a_subset_of_tagged_arms
type Verdict = Good Int | Bad Str | Unsure Bool

fn names(v: Good Int | Bad Str) -> Str {
    return when v {
        is Good n { "good ${n}" }
        is Bad s { "bad ${s}" }
    }
}

fn two(v: Verdict) -> Str {
    if v is Good | Bad {
        return names(v)
    }
    return "unsure"
}

fn main() [use] -> None {
    use StdConsole()
    println(two(Verdict.Good 1))
    println(two(Verdict.Bad "x"))
    println(two(Verdict.Unsure true))
}
//= stdout
//= good 1
//= bad x
//= unsure

//--- a_subset_of_struct_arms_is_matched_by_arm
struct Circle { r: Int }
struct Square { side: Int }
struct Tri { base: Int }
type Shape = Circle | Square | Tri

fn area(s: Circle | Square) -> Int {
    return when s {
        is Circle s_circle { s_circle.r * s_circle.r * 3 }
        is Square s_square { s_square.side * s_square.side }
    }
}

fn describe(s: Shape) -> Int {
    return when s {
        is Circle | Square { area(s) }
        is Tri s_tri { s_tri.base }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(Circle { r: 2 }))
    println(describe(Square { side: 3 }))
    println(describe(Tri { base: 4 }))
}
//= stdout
//= 12
//= 9
//= 4
