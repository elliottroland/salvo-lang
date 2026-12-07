// [union-row] A function generic over a row that adds members to it (`...E |
// Timeout`) is refused at code generation, loudly, until row-generic functions
// are built: its members are known only per call.

//--- a_growing_row_in_a_signature_is_refused
struct ParseError { at: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ refused[union-row:grow-not-yet]
fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Done 1
    let _t = timed(a)
}

//--- a_row_passed_on_unchanged_is_emitted
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn same<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Done 1
    let _t = same(a)
}
