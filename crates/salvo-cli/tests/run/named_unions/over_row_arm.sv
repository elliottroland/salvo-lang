// [free-union] [call-over] A value holding a free union in a row arm is tested and split by
// member through the value itself, on both backends: `over *` calls once per member beside the
// other arms, a check on a member's tag reaches through the member, and a `when` mixes member
// and member-tag heads. The same rule for a `Result`-shaped union and a user's `Bag<...E>`.

//--- over_splits_the_row_arm_by_member
type ParseError = UnexpectedEnd | InvalidValue Str
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn ParseError.show(e: ParseError) -> Str => e { return "parse" }
fn HttpError.show(e: HttpError) -> Str => e { return "http ${e.code}" }
fn Timeout.show(e: Timeout) -> Str => e { return "timeout ${e.ms}" }
fn Int.show(n: Int) -> Str { return "done ${n}" }

fn all(r: Outcome<Int, ParseError | HttpError | Timeout>) -> Str => r {
    return show(r) over *
}

fn errs(r: Outcome<Int, ParseError | HttpError | Timeout>) -> Str => r {
    if r is Fail {
        return show(r) over *
    }
    return "ok"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError | Timeout> = Fail(Timeout { ms: 4 })
    let b: Outcome<Int, ParseError | HttpError | Timeout> = Fail(HttpError { code: 5 })
    let c: Outcome<Int, ParseError | HttpError | Timeout> = Done 2
    let d: Outcome<Int, ParseError | HttpError | Timeout> = Fail(UnexpectedEnd)
    println(all(a))
    println(all(b))
    println(all(c))
    println(all(d))
    println(errs(a))
    println(errs(c))
}
//= stdout
//= timeout 4
//= http 5
//= done 2
//= parse
//= timeout 4
//= ok

//--- over_splits_a_user_unions_row_arm
struct Apple { a: Int }
struct Pear { p: Int }
type Bag<...E> = Item ...E | Empty

fn Apple.bag_name(a: Apple) -> Str => a { return "apple ${a.a}" }
fn Pear.bag_name(p: Pear) -> Str => p { return "pear ${p.p}" }
fn Bag.Empty.bag_name(e: Bag.Empty) -> Str { return "empty" }

fn name(b: Bag<Apple | Pear>) -> Str => b {
    return bag_name(b) over *
}

fn main() [use] -> None {
    use StdConsole()
    let x: Bag<Apple | Pear> = Item(Pear { p: 1 })
    let y: Bag<Apple | Pear> = Item(Apple { a: 2 })
    let z: Bag<Apple | Pear> = Empty
    println(name(x))
    println(name(y))
    println(name(z))
}
//= stdout
//= pear 1
//= apple 2
//= empty

//--- a_members_tags_reach_through_the_member
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn describe(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    if r is UnexpectedEnd {
        return "end"
    }
    if r is InvalidValue v {
        return "invalid ${v}"
    }
    if r is Slow r_slow {
        return "slow ${r_slow}"
    }
    if r !is Gone {
        return "done"
    }
    return "gone"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Fail(UnexpectedEnd)
    let b: Outcome<Int, ParseError | HttpError> = Fail(InvalidValue "x")
    let c: Outcome<Int, ParseError | HttpError> = Fail(Slow 3)
    let d: Outcome<Int, ParseError | HttpError> = Fail(Gone)
    let e: Outcome<Int, ParseError | HttpError> = Done 1
    println(describe(a))
    println(describe(b))
    println(describe(c))
    println(describe(d))
    println(describe(e))
}
//= stdout
//= end
//= invalid x
//= slow 3
//= gone
//= done

//--- a_when_mixes_member_and_member_tag_heads
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn by_member(r: Outcome<Int, ParseError | HttpError | Timeout>) -> Str => r {
    return when r {
        is Done r_done { "done ${r_done}" }
        is ParseError { "parse" }
        is HttpError { "http" }
        is Timeout { "timeout ${r.ms}" }
    }
}

fn by_tag(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    return when r {
        is Done { "done" }
        is UnexpectedEnd { "end" }
        is InvalidValue v { "invalid ${v}" }
        is Gone { "gone" }
        is Slow v { "slow ${v}" }
    }
}

fn mixed(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    return when r {
        is UnexpectedEnd { "end" }
        is Fail ParseError { "other parse" }
        is Fail { "other fail" }
        is Done { "done" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError | Timeout> = Fail(Timeout { ms: 4 })
    let b: Outcome<Int, ParseError | HttpError | Timeout> = Fail(Gone)
    let c: Outcome<Int, ParseError | HttpError | Timeout> = Done 2
    println(by_member(a))
    println(by_member(b))
    println(by_member(c))
    let d: Outcome<Int, ParseError | HttpError> = Fail(InvalidValue "q")
    let e: Outcome<Int, ParseError | HttpError> = Fail(Slow 9)
    let f: Outcome<Int, ParseError | HttpError> = Fail(UnexpectedEnd)
    println(by_tag(d))
    println(by_tag(e))
    println(mixed(d))
    println(mixed(e))
    println(mixed(f))
}
//= stdout
//= timeout 4
//= http
//= done 2
//= invalid q
//= slow 9
//= other parse
//= other fail
//= end

//--- a_when_over_a_member_union_narrowed_out_of_the_row
type Mid = Mx Int | My Str
struct Gamma { g: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn describe(r: Outcome<Int, Gamma | Mid>) -> Str => r {
    if r is Mid {
        return when r {
            is Mx r_mx { "mx ${r_mx}" }
            is My r_my { "my ${r_my}" }
        }
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Gamma | Mid> = Fail(Mx 3)
    let b: Outcome<Int, Gamma | Mid> = Fail(My "s")
    let c: Outcome<Int, Gamma | Mid> = Done 1
    println(describe(a))
    println(describe(b))
    println(describe(c))
}
//= stdout
//= mx 3
//= my s
//= other

//--- a_row_generic_function_and_a_row_of_no_types
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn map_ok<T, U, ...E>(r: Outcome<T, ...E>, f: (T) -> U) -> Outcome<U, ...E> => !r, f {
    if r is Done r_done {
        return Done f(r_done)
    }
    return r
}

fn show(r: Outcome<Str, ParseError | HttpError>) -> Str => r {
    return when r {
        is Done r_done2 { copy(r_done2) }
        is ParseError { "parse ${r.at}" }
        is HttpError { "http ${r.code}" }
    }
}

fn zero(r: Outcome<Int>) -> Int => r {
    return when r {
        is Done { r + 1 }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Done 4
    let b: Outcome<Int, ParseError | HttpError> = Fail(HttpError { code: 7 })
    println(show(map_ok(a, (n: Int) -> "n=${n}")))
    println(show(map_ok(b, (n: Int) -> "n=${n}")))
    let z: Outcome<Int> = Done 9
    println(zero(z))
}
//= stdout
//= n=4
//= http 7
//= 10

//--- a_binding_on_a_members_tag_with_no_payload_and_one_with_a_payload
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Slow Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn describe(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    return when r {
        is Done d { "done ${d}" }
        is UnexpectedEnd { "end" }
        is InvalidValue v { "invalid ${v}" }
        is Slow s { "slow ${s + 1}" }
        is Gone { "gone" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Fail(Slow 3)
    let b: Outcome<Int, ParseError | HttpError> = Done 1
    let c: Outcome<Int, ParseError | HttpError> = Fail(InvalidValue "q")
    let d: Outcome<Int, ParseError | HttpError> = Fail(Gone)
    println(describe(a))
    println(describe(b))
    println(describe(c))
    println(describe(d))
}
//= stdout
//= slow 4
//= done 1
//= invalid q
//= gone

//--- over_splits_a_binder_of_the_row_arm
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn ParseError.show(e: ParseError) -> Str => e { return "parse ${e.at}" }
fn HttpError.show(e: HttpError) -> Str => e { return "http ${e.code}" }

fn errs(r: Outcome<Int, ParseError | HttpError>) -> Str => r {
    if r is Fail r_fail {
        return show(r_fail) over *
    }
    return "ok"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Fail(HttpError { code: 5 })
    let b: Outcome<Int, ParseError | HttpError> = Fail(ParseError { at: 3 })
    let c: Outcome<Int, ParseError | HttpError> = Done 2
    println(errs(a))
    println(errs(b))
    println(errs(c))
}
//= stdout
//= http 5
//= parse 3
//= ok
