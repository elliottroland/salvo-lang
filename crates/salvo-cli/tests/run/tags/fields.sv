// [tag-erasure] [union-tag-type] Tags in a struct field's type and in an actor's
// messages: the field and the message are written types the IR approximates,
// so they erase as the checker's types do.

//--- a_struct_field_holds_two_nested_tag_arms
type Verdict<T> = Good T | Bad T
type Nested = Good (Bad Int) | Bad (Good Int)

struct Holder {
    r: Nested
}

fn which(r: Nested) -> Str {
    return when r {
        is Good { "good" }
        is Bad { "bad" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a = Holder { r: Nested.Good Verdict.Bad 1 }
    let b = Holder { r: Nested.Bad Verdict.Good 2 }
    println(which(a.r))
    println(which(b.r))
}
//= stdout
//= good
//= bad

//--- a_message_holds_two_tags_over_one_payload
type Verdict<T> = Good T | Bad T

actor effect Sink {
    send fn put(r: Good Int | Bad Int) => !r
    send fn total(out: Reply<Int>) => !out
}

handler Summing() for Ordered Sink {
    mailbox { capacity: 8 }

    state {
        sum: Int = 0
    }

    send fn put(r: Good Int | Bad Int) {
        when r {
            is Good n { sum = sum + n }
            is Bad n { sum = sum + n * 100 }
        }
    }

    send fn total(out: Reply<Int>) {
        out.send(sum)
    }
}

fn main() [spawn, use] {
    use StdConsole()
    let sink = spawn Summing() on pool(1)
    sink.put(Good 5)
    sink.put(Bad 2)
    sink.put(Good 7)
    let sum = waitfor out: Reply<Int> {
        sink.total(out)
    }
    println("sum ${sum}")
}
//= stdout
//= sum 212

//--- a_payload_less_tag_in_a_field

struct Outcome {
    r: Timeout | Int
}

fn name(r: Timeout | Int) -> Str {
    return when r {
        is Timeout { "timeout" }
        is Int { "int" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a = Outcome { r: Timeout }
    let b = Outcome { r: 4 }
    println(name(a.r))
    println(name(b.r))
}

type TimeoutOrInt = Timeout | Int
//= stdout
//= timeout
//= int
