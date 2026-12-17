// [union-row] [free-union] A union with a row parameter, built and tested on both backends:
// the row's payload is lifted into the free union by the member it is, a check on the value
// reaches the members, two members that share an arm stay two, and a value moves between
// instances whose rows widen. Tags are `Done` and `Fail` until std's `Result` lands.

//--- building_and_matching_a_row_union
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn fetch(n: Int) -> Outcome<Int, ParseError | HttpError | Timeout> {
    if n == 1 {
        return Fail(ParseError { at: n })
    }
    if n == 2 {
        return Fail(HttpError { code: 404 })
    }
    if n == 3 {
        return Fail(Timeout { ms: 30 })
    }
    return Done n
}

fn describe(r: Outcome<Int, ParseError | HttpError | Timeout>) -> Str => r {
    if r is ParseError {
        return "parse at ${r.at}"
    }
    if r is HttpError {
        return "http ${r.code}"
    }
    if r is Timeout {
        return "timeout ${r.ms}"
    }
    return when r {
        is Done r_done { "done ${r_done}" }
        is Fail { "other" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(fetch(1)))
    println(describe(fetch(2)))
    println(describe(fetch(3)))
    println(describe(fetch(4)))
}
//= stdout
//= parse at 1
//= http 404
//= timeout 30
//= done 4

//--- a_row_of_no_types_and_a_row_of_one
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn nothing() -> Outcome<Int> {
    return Done 5
}

fn one(n: Int) -> Outcome<Int, ParseError> {
    if n < 0 {
        return Fail(ParseError { at: n })
    }
    return Done n
}

fn text(n: Int) -> Outcome<Int, Str> {
    if n < 0 {
        return Fail("negative")
    }
    return Done n
}

fn show_one(r: Outcome<Int, ParseError>) -> Str => r {
    if r is ParseError r_parseerror {
        return "bad at ${r_parseerror.at}"
    }
    return "fine"
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int = nothing() ?: 0
    println(n)
    println(show_one(one(-2)))
    println(show_one(one(2)))
    let t: Int = text(3) ?: 0
    println(t)
    let u: Int = text(-3) ?: 0
    println(u)
}
//= stdout
//= 5
//= bad at -2
//= fine
//= 3
//= 0

//--- members_that_are_named_unions_stay_apart
type Alpha = Ax Int | Ay Int
type Beta = Bx Int | By Int
type Uno = Uno1 Int
type Dos = Dos1 Int
struct Plain { n: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn describe(r: Outcome<Int, Alpha | Beta | Uno | Dos | Plain>) -> Str => r {
    if r is Alpha { return "alpha" }
    if r is Beta { return "beta" }
    if r is Uno { return "uno" }
    if r is Dos { return "dos" }
    if r is Plain { return "plain ${r.n}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Alpha = Ay 1
    let b: Beta = By 2
    let u: Uno = Uno1 3
    let d: Dos = Dos1 4
    let r1: Outcome<Int, Alpha | Beta | Uno | Dos | Plain> = Fail(a)
    let r2: Outcome<Int, Alpha | Beta | Uno | Dos | Plain> = Fail(b)
    let r3: Outcome<Int, Alpha | Beta | Uno | Dos | Plain> = Fail(u)
    let r4: Outcome<Int, Alpha | Beta | Uno | Dos | Plain> = Fail(d)
    let r5: Outcome<Int, Alpha | Beta | Uno | Dos | Plain> = Fail(Plain { n: 5 })
    let r6: Outcome<Int, Alpha | Beta | Uno | Dos | Plain> = Done 6
    println(describe(r1))
    println(describe(r2))
    println(describe(r3))
    println(describe(r4))
    println(describe(r5))
    println(describe(r6))
}
//= stdout
//= alpha
//= beta
//= uno
//= dos
//= plain 5
//= done

//--- two_members_that_share_an_arm_stay_two
struct Dot { x: Int }
type Apple = Dot | Xa Int
type Pear = Dot | Yb Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn describe(r: Outcome<Int, Apple | Pear>) -> Str => r {
    if r is Apple { return "apple" }
    if r is Pear { return "pear" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Apple = Dot { x: 1 }
    let p: Pear = Dot { x: 1 }
    let x: Outcome<Int, Apple | Pear> = Fail(a)
    let y: Outcome<Int, Apple | Pear> = Fail(p)
    println(describe(x))
    println(describe(y))
}
//= stdout
//= apple
//= pear

//--- a_value_of_a_members_arm_lifts_through_the_member
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn gone() -> Outcome<Int, ParseError | HttpError> {
    return Fail(Gone)
}

fn invalid() -> Outcome<Int, ParseError | HttpError> {
    return Fail(InvalidValue "x")
}

fn describe(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    if r is ParseError { return "parse" }
    if r is HttpError { return "http" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(gone()))
    println(describe(invalid()))
}
//= stdout
//= http
//= parse

//--- the_order_of_the_members_is_one_type
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn make(first: Bool) -> Outcome<Int, ParseError | HttpError> {
    if first {
        return Fail(ParseError { at: 1 })
    }
    return Fail(HttpError { code: 2 })
}

fn describe(r: Outcome<Int, HttpError | ParseError>) -> Str => r {
    if r is ParseError { return "parse" }
    if r is HttpError { return "http" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(make(true)))
    println(describe(make(false)))
}
//= stdout
//= parse
//= http

//--- a_value_widens_between_rows
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn none_to_one(r: Outcome<Int>) -> Outcome<Int, ParseError> => !r {
    return r
}

fn one_to_two(r: Outcome<Int, ParseError>) -> Outcome<Int, ParseError | HttpError> => !r {
    return r
}

fn two_to_three(r: Outcome<Int, HttpError | ParseError>) -> Outcome<Int, ParseError | HttpError | Timeout> => !r {
    return r
}

fn describe(r: Outcome<Int, ParseError | HttpError | Timeout>) -> Str => r {
    if r is ParseError { return "parse ${r.at}" }
    if r is HttpError { return "http ${r.code}" }
    if r is Timeout { return "timeout ${r.ms}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let fail: Outcome<Int, ParseError> = Fail(ParseError { at: 7 })
    let wide: Outcome<Int, ParseError | HttpError> = Fail(HttpError { code: 8 })
    let none: Outcome<Int> = Done 9
    println(describe(two_to_three(one_to_two(fail))))
    println(describe(two_to_three(wide)))
    println(describe(two_to_three(one_to_two(none_to_one(none)))))
}
//= stdout
//= parse 7
//= http 8
//= done

//--- a_negated_check_narrows_through_the_member
// [union-nominal] After `r !is HttpError` leaves, `r` is the member two levels down: the
// narrowing goes through the row arm first.
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn describe(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    if r is ParseError p {
        return "parse ${p.at}"
    }
    if r !is HttpError {
        return "done"
    }
    return "http ${r.code}"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Fail(HttpError { code: 4 })
    let b: Outcome<Int, ParseError | HttpError> = Fail(ParseError { at: 5 })
    let c: Outcome<Int, ParseError | HttpError> = Done 6
    println(describe(a))
    println(describe(b))
    println(describe(c))
}
//= stdout
//= http 4
//= parse 5
//= done

//--- a_negated_check_narrows_through_a_named_union_arm
struct Timeout { after: Int }
struct Late { at: Int }
struct Other { s: Str }
type Inner = Timeout | Late
type Code = Inner | Other

fn describe(c: Code) -> Int => c {
    if c !is Timeout {
        return 0
    }
    let Timeout t = c
    return t.after
}

fn main() [use] -> None {
    use StdConsole()
    let a: Code = Timeout { after: 5 }
    let b: Code = Other { s: "x" }
    println(describe(a))
    println(describe(b))
}
//= stdout
//= 5
//= 0

//--- a_function_generic_over_a_row_passes_it_on
// One member and many: the row's argument is what the caller wrote. (Adding a member,
// `...E | Timeout`, is refused at code generation until row-generic functions are built.)
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn same<T, ...E>(r: Outcome<T, ...E>) -> Outcome<T, ...E> => !r {
    return r
}

fn one(r: Outcome<Int, ParseError>) -> Str => r {
    return when r {
        is Done r_done { "done ${r_done}" }
        is Fail r_fail { "fail ${r_fail.at}" }
    }
}

fn many(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    if r is ParseError { return "parse ${r.at}" }
    if r is HttpError { return "http ${r.code}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Fail(ParseError { at: 1 })
    println(one(same(a)))
    let a2: Outcome<Int, ParseError> = Done 2
    println(one(same(a2)))
    let b: Outcome<Int, ParseError | HttpError> = Fail(HttpError { code: 3 })
    println(many(same(b)))
    let b2: Outcome<Int, ParseError | HttpError> = Done 4
    println(many(same(b2)))
}
//= stdout
//= fail 1
//= done 2
//= http 3
//= done

//--- a_row_of_no_types_in_a_field_and_widened
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

struct Holder {
    r: Outcome<Int>
}

fn read(h: Holder) -> Int => h {
    if h.r is Done {
        return h.r + 1
    }
    return 0
}

fn widen(r: Outcome<Int>) -> Outcome<Int, ParseError> => !r {
    return r
}

fn show(r: Outcome<Int, ParseError>) -> Str => r {
    return when r {
        is Done r_done { "done ${r_done}" }
        is Fail r_fail { "fail ${r_fail.at}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let h = Holder { r: Done 4 }
    println(read(h))
    let r: Outcome<Int> = Done 7
    println(show(widen(r)))
}
//= stdout
//= 5
//= done 7
