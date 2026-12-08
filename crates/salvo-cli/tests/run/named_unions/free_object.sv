// [kt-free-union] A free union is its member's own object on Kotlin. A row that grows in a generic
// function is not generated on Rust yet, so those programs run on Kotlin only; the others run on both.

//--- a_function_adds_a_member_to_a_row
// BACKENDS: kotlin
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn make(n: Int) -> Outcome<Int, ParseError | HttpError> {
    if n == 1 { return Fail(ParseError { at: 1 }) }
    if n == 2 { return Fail(HttpError { code: 5 }) }
    return Done n
}

fn describe(r: Outcome<Int, ParseError | HttpError | Timeout>) -> Str => r {
    if r is Timeout { return "timeout ${r.ms}" }
    if r is ParseError { return "parse ${r.at}" }
    if r is HttpError { return "http ${r.code}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(timed(make(1))))
    println(describe(timed(make(2))))
    println(describe(timed(make(3))))
    let one: Outcome<Int, ParseError> = Fail(ParseError { at: 9 })
    println(describe(timed(one) ::))
}
//= stdout
//= parse 1
//= http 5
//= done
//= parse 9

//--- a_row_grows_twice_and_a_member_is_not_added_twice
// BACKENDS: kotlin
struct ParseError { at: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn show(r: Outcome<Int, ParseError | Timeout>) -> Str => r {
    if r is Timeout { return "timeout" }
    if r is ParseError { return "parse ${r.at}" }
    return "done"
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | Timeout> = Fail(ParseError { at: 4 })
    println(show(timed(timed(a))))
    let b: Outcome<Int, ParseError | Timeout> = Fail(Timeout { ms: 1 })
    println(show(timed(b)))
}
//= stdout
//= parse 4
//= timeout

//--- a_free_union_crosses_an_actors_wire
actor effect Sink {
    send fn put(r: Outcome<Int, ParseError | HttpError>) => !r
    send fn count(out: Reply<Int>) => !out
}

struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

handler Counting() for Ordered Sink {
    mailbox { capacity: 8 }

    state {
        parse: Int = 0
        http: Int = 0
        done: Int = 0
    }

    send fn put(r: Outcome<Int, ParseError | HttpError>) => !r {
        if r is ParseError {
            parse = parse + r.at
        } elif r is HttpError {
            http = http + r.code
        } else {
            done = done + 1
        }
    }

    send fn count(out: Reply<Int>) {
        out.send(parse * 10000 + http * 100 + done)
    }
}

fn main() [use, spawn] {
    use StdConsole()
    let sink = spawn Counting() on pool(1)
    sink.put(Fail(ParseError { at: 3 }))
    sink.put(Fail(HttpError { code: 4 }))
    sink.put(Done 1)
    let n = waitfor out: Reply<Int> {
        sink.count(out)
    }
    println("count ${n}")
}
//= stdout
//= count 30401
