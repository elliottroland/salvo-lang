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

//--- a_grown_row_bound_to_a_one_arm_member_keeps_it
// [kt-free-union] On Kotlin a one-arm member of a free union is the box of its declaration, so a
// generic body that grows the row holds it as the object the caller tests.
type Count = Num Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn count(n: Int) -> Count {
    return Count.Num n
}

fn g<T, ...E>(r: Outcome<T, ...E>, late: Bool) [] -> Outcome<T, ...E | Timeout> => !r {
    if late { return Fail(Timeout { ms: 7 }) }
    return r
}

fn describe(r: Outcome<Int, Count | Timeout>) -> Str => r {
    if r is Count { return "count ${r}" }
    if r is Timeout { return "timeout ${r.ms}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Count | Timeout> = Fail(count(3))
    println(describe(g(a, false)))
    let b: Outcome<Int, Count | Timeout> = Fail(count(4))
    println(describe(g(b, true)))
    let c: Outcome<Int, Count | Timeout> = Done 1
    println(describe(g(c, false)))
}
//= stdout
//= count 3
//= timeout 7
//= done

//--- widening_between_free_unions_keeps_a_one_arm_member
type Count = Num Int
type Other = Num Int
struct Plain { n: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn count(n: Int) -> Count {
    return Count.Num n
}
fn other(n: Int) -> Other {
    return Other.Num n
}

fn narrow(n: Int) -> Outcome<Int, Count | Plain> {
    if n == 1 { return Fail(count(5)) }
    if n == 2 { return Fail(Plain { n: 6 }) }
    return Done n
}

fn wide(n: Int) -> Outcome<Int, Count | Other | Plain> {
    if n == 4 { return Fail(other(9)) }
    return narrow(n)
}

fn describe(r: Outcome<Int, Count | Other | Plain>) -> Str => r {
    return when r {
        is Count { "count ${r}" }
        is Other { "other ${r}" }
        is Plain { "plain ${r.n}" }
        is Done { "done" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(wide(1)))
    println(describe(wide(2)))
    println(describe(wide(3)))
    println(describe(wide(4)))
}
//= stdout
//= count 5
//= plain 6
//= done
//= other 9

//--- a_one_arm_member_on_the_wire
// The bytes are the member's wire name then its payload, as before the member had a box on Kotlin.
import std.codec

type Count = Num Int
type Code = Code Str
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E
struct Row { r: Outcome<Int, Code | Count | Timeout> }

fn count() -> Count {
    return Count.Num 7
}
fn code() -> Code {
    return Code "k"
}

fn show(r: Row) -> Str => r {
    let x = r.r
    if x is Count { return "count ${x}" }
    if x is Code { return "code ${x}" }
    if x is Timeout { return "timeout ${x.ms}" }
    return "done"
}

fn main() [use] {
    use StdConsole()
    println(to_hex(encode(Row { r: Fail(count()) })))
    println(show(decode<Row>(encode(Row { r: Fail(count()) })) ?: Row { r: Done 0 }))
    println(to_hex(encode(Row { r: Fail(code()) })))
    println(show(decode<Row>(encode(Row { r: Fail(code()) })) ?: Row { r: Done 0 }))
    println(to_hex(encode(Row { r: Fail(Timeout { ms: 9 }) })))
    println(show(decode<Row>(encode(Row { r: Fail(Timeout { ms: 9 }) })) ?: Row { r: Done 0 }))
}
//= stdout
//= 000000044661696c00000003496e7400000007
//= count 7
//= 000000044661696c00000003537472000000016b
//= code k
//= 000000044661696c0000000d54696d656f7574c2a76d61696e00000009
//= timeout 9

//--- a_thrown_one_arm_member_is_caught_as_itself
// Thrown as its payload under its signal tag, caught into the row's box on Kotlin.
import std.throw

type Count = Num Int
struct Timeout { ms: Int }

fn count(n: Int) -> Count {
    return Count.Num n
}

fn narrow(n: Int) [Throw<Count | Timeout>] -> Int {
    if n == 1 { throw(count(5)) }
    if n == 2 { throw(Timeout { ms: 6 }) }
    return n
}

fn show(n: Int) [Console] -> None {
    let r = try { narrow(n) }
    when r {
        is Ok { println("ok ${r :: -Ok}") }
        is Count { println("count ${r}") }
        is Timeout { println("timeout ${r.ms}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(1)
    show(2)
    show(3)
}
//= stdout
//= count 5
//= timeout 6
//= ok 3
