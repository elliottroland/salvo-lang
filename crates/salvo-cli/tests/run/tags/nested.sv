// [tag-erasure] [union-tag-test] Nested tags are different types: `Good (Bad Int)`
// and `Bad (Good Int)` are two arms that erase to the same `Int`, so the
// outermost tag is kept as the wrapper and the arms run and test apart.

//--- two_nested_arms_run_as_two_arms
type Verdict<T> = Good T | Bad T
type Nested = Good (Bad Int) | Bad (Good Int)

fn which(r: Nested) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Nested = Nested.Good Verdict.Bad 1
    let b: Nested = Nested.Bad Verdict.Good 2
    println(which(a))
    println(which(b))
    if a is Good { println("a is Good") }
    if b is Good { println("b is Good") } else { println("b is Bad") }
}
//= stdout
//= good
//= bad
//= a is Good
//= b is Bad

//--- a_nested_test_names_both_tags
type Verdict<T> = Good T | Bad T
type Nested = Good (Bad Int) | Bad (Good Int)

fn which(r: Nested) -> Str {
    return when r {
        is Good Bad { "good bad" }
        is Bad Good { "bad good" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(which(Nested.Good Verdict.Bad 1))
    println(which(Nested.Bad Verdict.Good 2))
}
//= stdout
//= good bad
//= bad good

//--- a_plain_arm_beside_two_tagged_arms_of_its_type
type Verdict<T> = Good T | Bad T | Int

fn name(r: Good Int | Bad Int | Int) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
        is Int { "int" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(name(Good 1))
    println(name(Bad 2))
    println(name(3 ::))
}
//= stdout
//= good
//= bad
//= int
