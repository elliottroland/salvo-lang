// [free-union] [call-over] `f(v) over *` on a value that holds a free union in a row arm
// splits that arm by member, beside the union's other arms, each call taking the member
// unwrapped; narrowed to the row arm (`r is Fail`), the value keeps its union's subset and
// splits the same way. One rule for any named union with a row arm (the named-unions design record 6.1).

//--- over_splits_a_result_like_row_arm_by_member
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn ParseError.show(e: ParseError) [] -> Str => e { return "parse" }
fn HttpError.show(e: HttpError) [] -> Str => e { return "http" }
fn Int.show(n: Int) [] -> Str { return "done" }

fn all(r: Outcome<Int, ParseError | HttpError>) [] -> Str => r {
    return show(r) over *
}

fn the_row_arm(r: Outcome<Int, ParseError | HttpError>) [] -> Str => r {
    if r is Fail {
        //~ type[Outcome.Fail (HttpError | ParseError)]
        type?(r)
        return show(r) over *
    }
    return "ok"
}

//--- over_splits_a_binder_of_the_row_arm_by_member
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn ParseError.show(e: ParseError) [] -> Str => e { return "parse" }
fn HttpError.show(e: HttpError) [] -> Str => e { return "http" }

fn the_binder(r: Outcome<Int, ParseError | HttpError>) [] -> Str => r {
    if r is Fail r_fail {
        return show(r_fail) over *
    }
    return "ok"
}

//--- a_binder_of_the_row_arm_needs_a_function_per_member
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn show(e: ParseError) [] -> Str => e { return "parse" }

fn the_binder(r: Outcome<Int, ParseError | HttpError>) [] -> Str => r {
    if r is Fail r_fail {
        //~ error[call-over:no-call]
        return show(r_fail) over *
    }
    return "ok"
}

//--- over_splits_a_user_unions_row_arm_by_member
struct Apple { a: Int }
struct Pear { p: Int }
type Bag<...E> = Item ...E | Empty

fn Apple.bag_name(a: Apple) [] -> Str => a { return "apple" }
fn Pear.bag_name(p: Pear) [] -> Str => p { return "pear" }
fn Bag.Empty.bag_name(e: Bag.Empty) [] -> Str { return "empty" }

fn name(b: Bag<Apple | Pear>) [] -> Str => b {
    return bag_name(b) over *
}

//--- a_member_with_no_function_is_named
struct Apple { a: Int }
struct Pear { p: Int }
type Bag<...E> = Item ...E | Empty

fn Apple.bag_name(a: Apple) [] -> Str => a { return "apple" }
fn Bag.Empty.bag_name(e: Bag.Empty) [] -> Str { return "empty" }

fn name(b: Bag<Apple | Pear>) [] -> Str => b {
    //~ error[call-over:no-call]
    return bag_name(b) over *
}

//--- no_function_takes_a_free_union
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn ParseError.show(e: ParseError) [] -> Str => e { return "parse" }
fn HttpError.show(e: HttpError) [] -> Str => e { return "http" }

fn without_over(r: Outcome<Int, ParseError | HttpError>) [] -> Str => r {
    if r is Fail {
        //~ error[call-resolve:no-overload]
        return show(r)
    }
    return "ok"
}
