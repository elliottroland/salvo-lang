// [free-widen] `?: return _` propagates the arm a pick removes (NAMED_UNIONS.md 6.4, Q17): `_` is the
// `Fail` arm of an `Outcome<T, E1>`, returned from a function whose type is an `Outcome<U, E2>`.
// `T` and `U` need not agree, since the `Done` arm is absent; `E1` is rebuilt as `E2`, as at any
// widening. The payload may be passed straight on (`Fail(_)`, Q24). Tags are `Done` and `Fail`
// until std's `Result` lands.

//--- the_removed_arm_is_returned_as_another_instance
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn parse(n: Int) [] -> Outcome<Int, ParseError> {
    return Done n
}

fn fetch(n: Int) [] -> Outcome<Int, HttpError | ParseError> {
    return Done n
}

fn load(n: Int) [] -> Outcome<Str, ParseError | HttpError | Timeout> {
    let a = parse(n) ?: return _
    let b = fetch(a) ?: return _
    return Done "got ${b}"
}

fn same_value_type(n: Int) [] -> Outcome<Int, ParseError | HttpError> {
    let a = parse(n) ?: return _
    return Done a
}

fn the_arm_is_typed(n: Int) [] -> Outcome<Str, ParseError | HttpError> {
    let _a = parse(n) ?: {
        //~ type[Outcome.Fail ParseError]
        type?(_)
        return _
    }
    return Done "x"
}

//--- a_removed_arm_with_no_home_is_refused
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn fetch(n: Int) [] -> Outcome<Int, HttpError | ParseError> {
    return Done n
}

fn missing_member(n: Int) [] -> Outcome<Str, ParseError | Timeout> {
    let a = fetch(n) ?: {
        //~ error[fn-syntax:return-mismatch]
        //~ error[type-union:no-arm]
        return _
    }
    return Done "x${a}"
}

fn a_single_type_that_is_no_member(n: Int) [] -> Outcome<Str, Timeout> {
    let a = fetch(n) ?: {
        //~ error[fn-syntax:return-mismatch]
        //~ error[type-union:no-arm]
        return _
    }
    return Done "x${a}"
}

//--- the_kept_arm_value_must_still_agree_when_it_is_returned
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn parse(n: Int) [] -> Outcome<Int, ParseError> {
    return Done n
}

fn returns_the_whole(n: Int) [] -> Outcome<Str, ParseError | HttpError> {
    let r = parse(n)
    //~ error[fn-syntax:return-mismatch]
    return r
}

//--- a_payload_is_passed_straight_on
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn parse(n: Int) [] -> Outcome<Int, ParseError> {
    return Done n
}

fn fetch(n: Int) [] -> Outcome<Int, HttpError | ParseError> {
    return Done n
}

fn tagged_again(n: Int) [] -> Outcome<Str, ParseError | HttpError | Timeout> {
    let a = parse(n) ?: return Fail(_)
    let b = fetch(a) ?: return Fail(_)
    return Done "got ${b}"
}

fn same_instance(n: Int) [] -> Outcome<Str, ParseError> {
    let a = parse(n) ?: return Fail(_)
    return Done "got ${a}"
}

fn not_a_member(n: Int) [] -> Outcome<Str, ParseError | Timeout> {
    let a = fetch(n) ?: {
        //~ error[fn-syntax:return-mismatch]
        return Fail(_)
    }
    return Done "got ${a}"
}

//--- only_the_removed_arm_of_the_union_expected_is_passed_on
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E
type Alt = ?Fail ParseError | Gone

fn alt(a: Alt) [] -> Outcome<Int, ParseError | HttpError> => !a {
    let _v = a ?: {
        //~ error[fn-syntax:return-mismatch]
        //~ error[type-union:no-arm]
        return Outcome.Fail _
    }
    return Done 1
}

//--- several_elided_arms_widen_with_the_row
struct ParseError { at: Int }
struct HttpError { code: Int }
type Triple<T, ...E> = Done T | ?Fail ...E | ?Late Int

fn parse(n: Int) [] -> Triple<Int, ParseError> {
    return Done n
}

fn one(n: Int) [] -> Triple<Str, ParseError | HttpError> {
    let a = parse(n) ?: return _
    return Done "x${a}"
}

//--- a_removed_arm_with_more_members_than_the_row_is_refused
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn fetch(n: Int) [] -> Outcome<Int, HttpError | ParseError> {
    return Done n
}

fn narrower(n: Int) [] -> Outcome<Str, ParseError> {
    let a = fetch(n) ?: {
        //~ error[fn-syntax:return-mismatch]
        //~ error[type-union:no-arm]
        return _
    }
    return Done "x${a}"
}

fn wrapped_arm(n: Int) [] -> Outcome<Str, ParseError | HttpError> {
    let a = fetch(n) ?: return Fail(_)
    return Done "x${a}"
}
