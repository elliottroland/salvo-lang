// [kt-free-union] A free union is no wrapper on Kotlin: its value is its member's own object, typed
// `Any`, tested with `is Member`. Widening a row rebuilds nothing.

//--- a_free_union_is_its_members_object
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn fetch(n: Int) [] -> Outcome<Int, ParseError | HttpError | Timeout> {
    if n == 1 {
        //~ emits: return Outcome.Fail<Int, Any>((ParseError(at = n)))
        return Fail(ParseError { at: n })
    }
    return Done n
}

fn describe(r: Outcome<Int, ParseError | HttpError | Timeout>) [] -> Str => r {
    //~ emits: (__reach__1_ is ParseError)
    //~ emits: val r__3_: ParseError = ((r__2_ as ParseError) as ParseError)
    //~ !emits: salvo.Union3
    if r is ParseError {
        return "parse at ${r.at}"
    }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    println(describe(fetch(1)))
}

//--- widening_a_row_is_no_rebuild
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn wide(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, ParseError | HttpError | Timeout> => !r {
    //~ emits: fun wide(r: Outcome<Int, Any>): Outcome<Int, Any>
    //~ emits:     return r
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError | HttpError> = Done 1
    let _w = wide(a)
}

//--- a_function_may_add_a_member_to_a_row
struct ParseError { at: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ emits: fun<T, E> timed(r: Outcome<T, E>): Outcome<T, Any>
fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, ParseError> = Done 1
    let _t = timed(a)
}

//--- a_growing_row_may_not_be_bound_to_a_member_without_a_class
// A one-arm named union is its payload in the IR, which `is` cannot tell from another.
struct Timeout { ms: Int }
type Count = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Count> = Done 1
    //~ refused[kt-free-union:row]
    let _t = timed(a)
}

//--- a_member_that_is_a_one_arm_union_keeps_the_positional_wrapper
type Count = Num Int
struct Plain { n: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn kind(r: Outcome<Int, Count | Plain>) [] -> Int => r {
    //~ emits: fun kind(r: Outcome<Int, salvo.Union2<Int, Plain>>): Int
    if r is Plain {
        return 1
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Count | Plain> = Done 1
    println("${kind(a)}")
}

//--- a_free_union_in_a_platform_signature_is_refused
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ refused[kt-free-union:host]
//~ refused[platform-tree:missing-host-file]
platform fn fetch(n: Int) [] -> Outcome<Int, ParseError | HttpError>

fn main() [use] -> None {
    use StdConsole()
    let _r = fetch(1)
}

//--- a_generic_that_passes_a_row_on_takes_a_positional_set
// Passing a row on is generated whatever the members; only a row that grows needs them to be classes.
type Count = Num Int
struct Plain { n: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn same<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Count | Plain> = Done 1
    //~ emits: salvo.main.same(a)
    let _s = same(a)
}
