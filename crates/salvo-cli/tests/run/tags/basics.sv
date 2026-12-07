// [tag-ir] [union-tag-test] [tag-unit] Declared tags run on both backends: a tagged
// value is its payload at run time, a payload-less tag is an empty struct of
// its name, and `is Tag` and a `when` arm select an arm by its tag.

//--- a_tag_is_its_payload
type Verdict<T> = Good T | Bad T

fn double(n: Int) -> Int { return n * 2 }

fn main() [use] -> None {
    use StdConsole()
    let g = Good 3
    println("${double(g)}")
    println("${double(Good(4))}")
    println("${Good 5 + 1}")
    println("${double(Good(Bad 6))}")
}
//= stdout
//= 6
//= 8
//= 6
//= 12

//--- two_tags_over_one_payload_are_told_apart
type Verdict<T> = Good T | Bad T

fn show(r: Good Int | Bad Int) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Good Int | Bad Int = Good 3
    let b: Good Int | Bad Int = Bad(4)
    println(show(a))
    println(show(b))
    if a is Good { println("a is Good") }
    if b is Good { println("b is Good") } else { println("b is not Good") }
}
//= stdout
//= good
//= bad
//= a is Good
//= b is not Good

//--- a_tagged_arm_binds_its_payload
type Verdict<T> = Good T | Bad T

fn total(rs: Good Int | Bad Int) -> Int {
    return when rs {
        is Good n { n + 1 }
        is Bad n { n + 100 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Good Int | Bad Int = Good 3
    let b: Good Int | Bad Int = Bad 3
    println("${total(a)}")
    println("${total(b)}")
}
//= stdout
//= 4
//= 103

//--- payload_less_tags_are_values

fn pick(n: Int) -> Timeout | Cancelled | Int {
    if n == 0 { return Timeout }
    if n == 1 { return Cancelled }
    return n
}

fn name(p: Timeout | Cancelled | Int) -> Str {
    return when p {
        is Timeout { "timeout" }
        is Cancelled { "cancelled" }
        is Int { "int" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(name(pick(0)))
    println(name(pick(1)))
    println(name(pick(2)))
    let t = Timeout
    let u: Timeout | Int = t
    if u is Timeout { println("t") }
}

type AnyTimeoutCancelledInt = Timeout | Cancelled | Int
//= stdout
//= timeout
//= cancelled
//= int
//= t

//--- a_tagged_value_converts_into_its_union_and_back_out
type Verdict<T> = Good T | Bad T

fn widen(r: Good Int) -> Good Int | Bad Int
=> !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let w = widen(Good 9)
    when w {
        is Good n { println("good ${n}") }
        is Bad n { println("bad ${n}") }
    }
}
//= stdout
//= good 9

//--- a_tagged_value_reads_its_payload_and_leaves_it
// A tag application is its payload's value: the payload stays readable.
type Verdict<T> = Good T | Int

fn count(xs: List<Int>) -> Int { return xs.size() }

fn main() [use] -> None {
    use StdConsole()
    let xs = List(1, 2, 3)
    let g = Good xs
    println("${count(g)}")
    println("${count(xs)}")
    let h: Good (List<Int>) | Int = Good xs
    println("${count(xs)}")
    if h is Good { println("good") }
}
//= stdout
//= 3
//= 3
//= 3
//= good

//--- a_union_of_types_and_a_unit_tag_runs
type Count = Int | Long | Gone

fn size(c: Count) -> Int {
    return when c {
        is Int n { n }
        is Long { 2 }
        is Gone { 0 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println("${size(3 ::)}")
    println("${size(Gone)}")
}
//= stdout
//= 3
//= 0
