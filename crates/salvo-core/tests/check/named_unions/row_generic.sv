// [union-row] A function generic over a row passes the row arm on unchanged and cannot
// inspect it: a check, or a `when` head, that names a member is refused inside it, since
// only the caller knows the members (NAMED_UNIONS.md 6.6). `...E | X` in its signature holds
// only named types, and a non-member at the call is an error naming the signature (U1). A
// `when` over a row of no types takes the arms it has left.

//--- a_row_generic_function_passes_the_arm_on
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn map_ok<T, U, ...E>(r: Outcome<T, ...E>, f: (T) -> U) [] -> Outcome<U, ...E> => !r, f {
    if r is Done r_done {
        return Done f(r_done)
    }
    return r
}

fn map_pick<T, U, ...E>(r: Outcome<T, ...E>, f: (T) -> U) [] -> Outcome<U, ...E> => !r, f {
    let n = r ?: return _
    return Done f(n)
}

fn tells_the_arm<T, ...E>(r: Outcome<T, ...E>) [] -> Bool => r {
    return r is Fail
}

fn caller(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Str, ParseError | HttpError> => !r {
    let s = map_ok(r, (n: Int) -> "${n}")
    //~ type[Outcome<Str, HttpError | ParseError>]
    type?(s)
    return s
}

//--- a_row_generic_function_cannot_inspect_the_row
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn a_member<T, ...E>(r: Outcome<T, ...E>) [] -> Int => r {
    //~ error[union-row:inspect]
    if r is ParseError {
        return 1
    }
    return 0
}

fn a_when_head<T, ...E>(r: Outcome<T, ...E>) [] -> Int => r {
    return when r {
        is Done { 1 }
        //~ error[union-row:inspect]
        is ParseError { 2 }
        is Fail { 3 }
    }
}

//--- an_over_inside_a_row_generic_function_has_no_members_to_split
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn show(e: ParseError) [] -> Int => e { return 1 }

fn carve<T, ...E>(r: Outcome<T, ...E>) [] -> Int => r {
    if r is Fail {
        //~ error[call-over:no-subjects]
        return show(r) over *
    }
    return 0
}

//--- a_set_union_with_a_row_holds_named_types
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r { return r }

fn not_a_member() [] -> Int {
    let c: Outcome<Int, Str> = Done 1
    //~ error[free-union:member]
    let _k = timed(c)
    return 1
}

//--- a_when_over_a_row_of_no_types_takes_the_arms_left
type Outcome<T, ...E> = Done T ?| Fail ...E

fn zero(r: Outcome<Int>) [] -> Int => r {
    return when r {
        is Done { r }
    }
}

//--- a_one_arm_subset_whose_other_arm_is_no_row_is_its_payload
type Pair2<A, B> = Left2 A | Right2 B

fn one<B>(r: Pair2<Int, B>.Left2) [] -> Int => r {
    //~ error[when-union-subject:not-a-union]
    return when r {
        is Left2 { 1 }
    }
}
