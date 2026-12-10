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
// A one-arm named union is its payload when it is the whole row, so a body that holds the grown row's
// members as objects would find no box (bound with another member, as `Count | Timeout`, it is one).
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

//--- a_member_that_is_a_one_arm_union_is_its_box
// [kt-free-union] A union of one arm is its payload, so as a member it is the box of its declaration:
// two such members over one payload type are two classes, and `is` tells them apart.
type Count = Num Int
type Other = Num Int
struct Plain { n: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn count() [] -> Count {
    return Count.Num 4
}

fn kind(r: Outcome<Int, Count | Other | Plain>) [] -> Int => r {
    //~ emits: fun kind(r: Outcome<Int, Any>): Int
    //~ emits: is salvo.main.__Member_Count_)
    //~ emits: is salvo.main.__Member_Other_)
    //~ emits: as salvo.main.__Member_Count_).value as Int)
    //~ !emits: salvo.Union
    if r is Count {
        return 1
    }
    if r is Other {
        return 2
    }
    if r is Plain {
        return 3
    }
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    //~ emits: Outcome.Fail<Int, Any>(salvo.main.__Member_Count_(salvo.main.count()))
    let a: Outcome<Int, Count | Other | Plain> = Fail(count())
    println("${kind(a)}")
}
//~ emits(unions/salvo.main.__Member_Count_.kt): data class __Member_Count_(val value: Any?)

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

//--- a_generic_that_hands_its_row_to_a_growing_one_is_checked_at_its_own_calls
// `f` grows no row in its signature, but `g` grows the row `f` hands it: a call of `f` binds the
// row `g` treats as objects.
struct Timeout { ms: Int }
type Count = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

fn g<T, ...E>(r: Outcome<T, ...E>, late: Bool) [] -> Outcome<T, ...E | Timeout> => !r {
    if late { return Fail(Timeout { ms: 7 }) }
    return r
}

fn f<...E>(r: Outcome<Int, ...E>, late: Bool) [] -> Str => !r {
    let w = g(r, late)
    if w is Timeout { return "timeout ${w.ms}" }
    return "other"
}

fn main() [use] -> None {
    use StdConsole()
    let d: Outcome<Int, Count> = Fail(Num 3)
    //~ refused[kt-free-union:row]
    println(f(d, false))
}

//--- a_dot_call_of_a_growing_function_is_checked
struct Timeout { ms: Int }
type Count = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

fn g<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn main() [use] -> None {
    use StdConsole()
    let a: Outcome<Int, Count> = Fail(Num 3)
    //~ refused[kt-free-union:row]
    let _t = a.g()
}

//--- an_effect_member_that_grows_a_row_is_checked
struct Timeout { ms: Int }
type Count = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

effect Timer {
    fn timed<T, ...E>(r: Outcome<T, ...E>) -> Outcome<T, ...E | Timeout> => !r
}

handler Late() for Timer {
    fn timed<T, ...E>(r: Outcome<T, ...E>) -> Outcome<T, ...E | Timeout> => !r {
        return Fail(Timeout { ms: 2 })
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Late()
    let a: Outcome<Int, Count> = Fail(Num 3)
    //~ refused[kt-free-union:row]
    let _t = timed(a)
}

//--- widening_into_a_named_union_member_rebuilds_the_value
// `A` lands in `N`'s arm: the object is wrapped as `N.A`, so `is N` holds of it.
struct A { a: Int }
struct B { b: Int }
struct C { c: Int }
type N = A | C
type Outcome<T, ...E> = Done T | ?Fail ...E

fn narrow(n: Int) [] -> Outcome<Int, A | B> {
    if n == 1 { return Fail(A { a: 1 }) }
    return Done n
}

fn wide(n: Int) [] -> Outcome<Int, N | B> {
    //~ emits: is A -> ((it as A).let { when (it) { else -> N.A(it as A) } }); is B -> (it as B)
    return narrow(n)
}

fn main() [use] -> None {
    use StdConsole()
    let _w = wide(1)
}

//--- a_handler_that_hands_its_row_on_under_other_names_is_checked
// The effect's member grows nothing, but the handler hands the row to `g`, which does; the handler
// names its type variables otherwise, so the row is matched by position.
struct Timeout { ms: Int }
type Count = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

fn g<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return Fail(Timeout { ms: 2 })
}

effect Probe {
    fn probe<T, ...E>(r: Outcome<T, ...E>) -> Bool => !r
}

handler Probing() for Probe {
    fn probe<U, ...F>(r: Outcome<U, ...F>) -> Bool => !r {
        let w = g(r)
        return w is Timeout
    }
}

fn main() [use] -> None {
    use StdConsole()
    use Probing()
    let a: Outcome<Int, Count> = Fail(Num 3)
    //~ refused[kt-free-union:row]
    println("${probe(a)}")
}
