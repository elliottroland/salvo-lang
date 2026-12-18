// [rs-row-grow] A function generic over a row that adds members to it (`...E | Timeout`) is
// one Rust fn over the nested row; the call, whose members are known, rebuilds its result as the
// flat set. Where the call's own result still holds the row variable it is refused.

//--- a_growing_row_is_rebuilt_at_the_call
struct ParseError { at: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Done 1
    //~ emits: crate::timed::<i32, crate::ParseError>(
    let _t = timed(a)
}

//--- a_grown_row_inside_a_generic_body_is_refused
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

//~ refused[rs-row-grow:open]
fn relay<...E>(r: Outcome<Int, ...E>) [] -> Int => !r {
    let w = timed(r)
    if w is Timeout { return 1 }
    return 0
}

//--- a_row_passed_on_unchanged_is_emitted
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn same<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Done 1
    let _t = same(a)
}

//--- a_grown_row_below_the_result_is_refused
struct Timeout { ms: Int }
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

//~ refused[rs-row-grow:nested]
fn wrapped<T, ...E>(r: Outcome<T, ...E>) [] -> List<Outcome<T, ...E | Timeout>> => !r {
    return List<Outcome<T, ...E | Timeout>>()
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Done 1
    let _t = wrapped(a)
}
