// [union-nominal] [free-union] Two one-arm named unions over the same payload type are two members of a
// free union: a test names the member, never the payload they share.

//--- is_names_the_declaration
type Count = Num Int
type Other = Num Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn count(n: Int) -> Count {
    return Count.Num n
}
fn other(n: Int) -> Other {
    return Other.Num n
}

fn make(n: Int) -> Outcome<Int, Count | Other | Timeout> {
    if n == 1 {
        return Fail(count(7))
    }
    if n == 2 {
        return Fail(other(8))
    }
    if n == 3 {
        return Fail(Timeout { ms: 9 })
    }
    return Done n
}

fn describe(r: Outcome<Int, Count | Other | Timeout>) -> Str => r {
    if r is Count {
        return "count"
    }
    if r is Other {
        return "other"
    }
    if r is Timeout {
        return "timeout"
    }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(make(1)))
    println(describe(make(2)))
    println(describe(make(3)))
    println(describe(make(4)))
}
//= stdout
//= count
//= other
//= timeout
//= done


//--- a_widened_row_keeps_the_member
type Count = Num Int
type Other = Num Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn other(n: Int) -> Other {
    return Other.Num n
}

fn narrow() -> Outcome<Int, Other> {
    return Fail(other(4))
}

fn widen(r: Outcome<Int, Other>) -> Outcome<Int, Count | Other | Timeout> => !r {
    return r
}

fn describe(r: Outcome<Int, Count | Other | Timeout>) -> Str => r {
    return when r {
        is Count { "count" }
        is Other { "other" }
        is Timeout { "timeout" }
        is Done { "done" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(widen(narrow())))
}
//= stdout
//= other

//--- a_generic_and_an_optional_one_arm_union
type Verdict<T> = Good T
type Count = Num Int
type Other = Num Int

fn good(n: Int) -> Verdict<Int> {
    return Good n
}

fn maybe(n: Int) -> Count? {
    if n > 0 {
        return Count.Num n
    }
    return None
}

fn which(r: Result<Int, Count | Other>) -> Str => r {
    return when r {
        is Count { "count" }
        is Other { "other" }
        is Ok { "ok" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println("${good(2)}")
    println("${maybe(1) is None}")
    println("${maybe(0) is None}")
    let c = maybe(5) ?: Count.Num 0
    println(which(Err c))
    println(which(Ok 1))
}
//= stdout
//= 2
//= false
//= true
//= count
//= ok
