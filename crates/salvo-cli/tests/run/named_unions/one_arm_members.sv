// [union-nominal] [free-union] Two one-arm named unions over the same payload type are two members of a
// free union: a test names the member, never the payload they share.

//--- is_names_the_declaration
type Count = Num Int
type Other = Num Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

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
type Outcome<T, ...E> = Done T ?| Fail ...E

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
type Outcome<T, ...E> = Done T ?| Fail ...E

fn count(n: Int) -> Count {
    return Count.Num n
}

fn g<T, ...E>(r: Outcome<T, ...E>, late: Bool) [] -> Outcome<T, ...E | Timeout> => !r {
    if late { return Fail(Timeout { ms: 7 }) }
    return r
}

fn describe(r: Outcome<Int, Count | Timeout>) -> Str => r {
    if r is Count r_count { return "count ${r_count}" }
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
type Outcome<T, ...E> = Done T ?| Fail ...E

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
        is Count r_count { "count ${r_count}" }
        is Other r_other { "other ${r_other}" }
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
// [union-wire] The bytes are the member's wire name, its declaration's qualified name (`Count§main`, not its
// payload's `Int`), then its payload; alike on both backends, the box on Kotlin adding nothing.
import std/codec/

type Count = Num Int
type Code = Code Str
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Row { r: Outcome<Int, Code | Count | Timeout> }

fn count() -> Count {
    return Count.Num 7
}
fn code() -> Code {
    return Code "k"
}

fn show(r: Row) -> Str => r {
    let x = r.r
    if x is Count x_count { return "count ${x_count}" }
    if x is Code x_code { return "code ${x_code}" }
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
//= 000000044661696c0000000b436f756e74c2a76d61696e00000007
//= count 7
//= 000000044661696c0000000a436f6465c2a76d61696e000000016b
//= code k
//= 000000044661696c0000000d54696d656f7574c2a76d61696e00000009
//= timeout 9

//--- a_thrown_one_arm_member_is_caught_as_itself
// Thrown as its payload under its signal tag, caught into the row's box on Kotlin.
import std/throw/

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
        is Ok r_ok { println("ok ${r_ok}") }
        is Count r_count { println("count ${r_count}") }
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

//--- two_one_arm_members_cross_the_wire_as_themselves
// [union-wire] [free-union] A member that is a whole union of one arm is written by its declaration's
// qualified name, never by its payload's: `Count` and `Other` share `Int` and come back as themselves.
// The bytes are the same on both backends.
import std/codec/

type Count = Num Int
type Other = Num Int
type B1<T> = Bx T
type Outcome<T, ...E> = Done T ?| Fail ...E
struct Row { r: Outcome<Int, Count | Other> }
struct Gen { r: Outcome<Int, B1<Int> | Count> }
struct Maybe { r: Outcome<Int, Count | Other>? }

fn count(n: Int) -> Count {
    return Count.Num n
}
fn other(n: Int) -> Other {
    return Other.Num n
}
fn bx(n: Int) -> B1<Int> {
    return Bx n
}

fn name(r: Outcome<Int, Count | Other>) -> Str => r {
    return when r {
        is Count r_count { "count ${r_count}" }
        is Other r_other { "other ${r_other}" }
        is Done { "done" }
    }
}

fn gen(r: Outcome<Int, B1<Int> | Count>) -> Str => r {
    return when r {
        is B1<Int> r_b1 { "b1 ${r_b1}" }
        is Count r_count2 { "count ${r_count2}" }
        is Done { "done" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let c = encode(Row { r: Fail(count(1)) })
    println(to_hex(c))
    let cb = decode<Row>(c)
    println(if cb is Some cb_some { name(cb_some.r) } else { "refused" })
    let o = encode(Row { r: Fail(other(2)) })
    println(to_hex(o))
    let ob = decode<Row>(o)
    println(if ob is Some ob_some { name(ob_some.r) } else { "refused" })
    let g: Outcome<Int, B1<Int> | Count> = Fail(bx(3))
    let bytes = encode(Gen { r: g })
    println(to_hex(bytes))
    let back = decode<Gen>(bytes)
    println(if back is Some back_some { gen(back_some.r) } else { "refused" })
    let m = encode(Maybe { r: Fail(other(4)) })
    println(to_hex(m))
    let mb = decode<Maybe>(m)
    println(if mb is Some mb_some { if mb_some.r is Some mb_r { name(mb_r) } else { "absent" } } else { "refused" })
}
//= stdout
//= 000000044661696c0000000b436f756e74c2a76d61696e00000001
//= count 1
//= 000000044661696c0000000b4f74686572c2a76d61696e00000002
//= other 2
//= 000000044661696c0000000d4231c2a76d61696e3c496e743e00000003
//= b1 3
//= 01000000044661696c0000000b4f74686572c2a76d61696e00000004
//= other 4

//--- two_one_arm_members_are_thrown_and_caught_as_themselves
// [throw-row] [free-union] Thrown into a row, caught by `try`, and passed on from a narrower row (of two
// members, or of the one member alone) into a wider one, a member that is a whole union of one arm stays
// itself: `Count` and `Other` share `Int`.
import std/throw/

type Count = Num Int
type Other = Num Int
struct Timeout { ms: Int }

fn count(n: Int) -> Count {
    return Count.Num n
}
fn other(n: Int) -> Other {
    return Other.Num n
}

fn wide(n: Int) [Throw<Count | Other | Timeout>] -> Int {
    if n == 1 { throw(count(1)) }
    if n == 2 { throw(other(2)) }
    if n == 3 { throw(Timeout { ms: 3 }) }
    return n
}

fn narrow(n: Int) [Throw<Other | Timeout>] -> Int {
    if n == 2 { throw(other(2)) }
    if n == 3 { throw(Timeout { ms: 3 }) }
    return n
}

fn through(n: Int) [Throw<Count | Other | Timeout>] -> Int {
    if n == 1 { throw(count(1)) }
    return narrow(n)
}

// A row of the one member alone, passed on into the wide row.
fn only(n: Int) [Throw<Other>] -> Int {
    if n == 2 { throw(other(2)) }
    return n
}

fn alone(n: Int) [Throw<Count | Other | Timeout>] -> Int {
    if n == 1 { throw(count(1)) }
    if n == 3 { throw(Timeout { ms: 3 }) }
    return only(n)
}

fn show(r: Result<Int, Count | Other | Timeout>) -> Str => r {
    return when r {
        is Count r_count { "count ${r_count}" }
        is Other r_other { "other ${r_other}" }
        is Timeout { "timeout ${r.ms}" }
        is Int r_int { "ok ${r_int}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    for n in List(1, 2, 3, 4) {
        println(show(try { wide(n) }))
        println(show(try { through(n) }))
        println(show(try { alone(n) }))
    }
}
//= stdout
//= count 1
//= count 1
//= count 1
//= other 2
//= other 2
//= other 2
//= timeout 3
//= timeout 3
//= timeout 3
//= ok 4
//= ok 4
//= ok 4

//--- a_generic_throw_bound_to_a_one_arm_member_arrives_as_itself
// [throw-row] A generic fn's throw is passed on as what the call binds its parameter to: bound to
// `Other` (`Num Int`, as `Count` is), it arrives in `Count | Other` as `Other`.
import std/throw/
type Count = Num Int
type Other = Num Int

fn other(n: Int) -> Other {
    return Other.Num n
}
fn count(n: Int) -> Count {
    return Count.Num n
}

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn fc(n: Int) [Throw<Count>] -> Int {
    if n == 0 { throw(count(1)) }
    return n
}

fn caller(r: Result<Int, Other>, n: Int) [Throw<Count | Other>] -> Int => !r {
    return generic(r) + fc(n)
}

fn show(r: Result<Int, Other>, n: Int) [Console] -> None => !r {
    let o = try { caller(r, n) }
    when o {
        is Ok o_ok { println("ok ${o_ok}") }
        is Count o_count { println("count ${o_count}") }
        is Other o_other { println("other ${o_other}") }
    }
}

fn main() [use] -> None {
    use StdConsole()
    show(Err(other(8)), 1)
    show(Ok(2), 0)
    show(Ok(2), 3)
}
//= stdout
//= other 8
//= count 1
//= ok 5

//--- a_one_arm_member_keeps_itself_through_every_kind_of_throw
// [throw-row] A lone `Throw<Other>` reached through a `-> None` fn, a fn value and a lambda, a generic
// throw bound to the whole `Count | Other`, and a `try` inside a generic fn: each `Other` lands as `Other`.
import std/throw/
type Count = Num Int
type Other = Num Int
struct Timeout { ms: Int }

fn other(n: Int) -> Other {
    return Other.Num n
}
fn count(n: Int) -> Count {
    return Count.Num n
}

fn noval(n: Int) [Throw<Other>] -> None {
    if n == 2 { throw(other(2)) }
}

fn via_none(n: Int) [Throw<Count | Other>] -> Int {
    if n == 1 { throw(count(1)) }
    noval(n)
    return n
}

fn call_f(f: (n: Int) [Throw<Other>] -> Int, n: Int) [Throw<Count | Other>] -> Int {
    if n == 1 { throw(count(1)) }
    return f(n)
}

fn thrower(n: Int) [Throw<Other>] -> Int {
    if n == 2 { throw(other(2)) }
    return n
}

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int => !r {
    return r ?: throw(_)
}

fn both(r: Result<Int, Count | Other>) [Throw<Count | Other | Timeout>] -> Int => !r {
    return generic(r)
}

fn caught<...E>(r: Result<Int, ...E>) -> Int => !r {
    let o = try { generic(r) }
    return if o is Int o_int { o_int } else { -1 }
}

fn show(r: Result<Int, Count | Other | Timeout>) -> Str => r {
    return when r {
        is Count r_count { "count ${r_count}" }
        is Other r_other { "other ${r_other}" }
        is Timeout { "timeout" }
        is Int r_int { "ok ${r_int}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    for n in List(1, 2, 3) {
        println(show(try { via_none(n) }))
        println(show(try { call_f(thrower, n) }))
        println(show(try { call_f((k: Int) [Throw<Other>] -> Int { if k == 2 { throw(other(2)) }
            return k }, n) }))
    }
    println(show(try { both(Err(other(5))) }))
    println(show(try { both(Err(count(6))) }))
    let ro: Result<Int, Other> = Err(other(7))
    println("${caught(ro)}")
}
//= stdout
//= count 1
//= count 1
//= count 1
//= other 2
//= other 2
//= other 2
//= ok 3
//= ok 3
//= ok 3
//= other 5
//= count 6
//= -1
