// [throw-row] `effect Throw<...M>`: `M` is one type or a free union of members. A callee's
// `[Throw<A>]` is covered by a caller's `[Throw<B>]` when `A`'s members are a subset of `B`'s;
// an effect list declares one `Throw`; a propagated throw is rebuilt into the caller's row; a
// payload is passed straight on (`?: throw(_)`); thrown types that form no free union ask for a
// named union.

//--- a_row_covers_the_members_it_lists
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }

fn parse(n: Int) [Throw<ParseError>] -> Int {
    if n < 0 { throw(ParseError { at: n }) }
    return n
}

fn fetch(n: Int) [Throw<HttpError>] -> Int {
    if n < 0 { throw(HttpError { code: n }) }
    return n
}

fn both(n: Int) [Throw<ParseError | HttpError>] -> Int {
    return parse(n) + fetch(n)
}

fn wider(n: Int) [Throw<Timeout | HttpError | ParseError>] -> Int {
    return both(n) + parse(n)
}

fn lifts_a_member(n: Int) [Throw<ParseError | HttpError>] -> Int {
    throw(HttpError { code: n })
}

//--- a_callee_throwing_a_member_the_row_lacks_is_refused
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }

fn parse(n: Int) [Throw<ParseError>] -> Int {
    return n
}

fn both(n: Int) [Throw<ParseError | HttpError>] -> Int {
    return n
}

fn narrow(n: Int) [Throw<ParseError>] -> Int {
    //~ error[throw-try:message-mismatch]
    return both(n)
}

fn not_listed(n: Int) [Throw<ParseError | HttpError>] -> Int {
    //~ error[throw-try:message-mismatch]
    throw(Timeout { ms: n })
}

fn other_type(n: Int) [Throw<HttpError>] -> Int {
    //~ error[throw-try:message-mismatch]
    return parse(n)
}

//--- a_named_union_row_is_one_type
import std/throw/

type Code = Bad Int | Worse Str
struct Timeout { ms: Int }

fn fail(n: Int) [Throw<Code>] -> Int {
    if n == 0 { throw(Bad 1) }
    throw(Worse "w")
}

fn with_timeout(n: Int) [Throw<Code | Timeout>] -> Int {
    return fail(n)
}

fn subset_row(n: Int) [Throw<Code.Bad>] -> Int {
    throw(Bad n)
}

fn subset_into_the_union(n: Int) [Throw<Code>] -> Int {
    return subset_row(n)
}

fn the_wider_union_into_the_subset(n: Int) [Throw<Code.Bad>] -> Int {
    //~ error[throw-try:message-mismatch]
    return fail(n)
}

//--- an_effect_list_declares_one_throw
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }

//~ error[throw-row:two-entries]
fn two(n: Int) [Throw<ParseError>, Throw<HttpError>] -> Int {
    return n
}

//~ error[throw-row:two-entries]
fn a_fn_type_too(f: (n: Int) [Throw<ParseError>, Throw<HttpError>] -> Int) [] -> Int {
    return 1
}

fn one(n: Int) [Throw<ParseError | HttpError>] -> Int {
    return n
}

//--- a_throw_of_no_types_is_an_error
import std/throw/

//~ error[throw-row:empty]
fn quiet(n: Int) [Throw<>] -> Int {
    return n
}

//--- thrown_types_that_form_no_free_union_ask_for_a_named_union
import std/throw/

type Failure = Str | Int

fn strict(text: Str) [Throw<Failure>] -> Int {
    if size(text) == 0 {
        throw("empty")
    }
    throw(size(text))
}

//~ error[throw-row:no-free-union]
fn mixed(text: Str) [Throw<Str | Int>] -> Int {
    return 1
}

//--- a_payload_passed_straight_on_is_the_row_it_came_with
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }

fn pass(r: Result<Int, ParseError | HttpError>) [Throw<ParseError | HttpError | Timeout>] -> Int {
    return r ?: throw(_)
}

fn pass_exact(r: Result<Int, ParseError | HttpError>) [Throw<ParseError | HttpError>] -> Int {
    return r ?: throw(_)
}

fn pass_one(r: Result<Int, Str>) [Throw<Str>] -> Int {
    return r ?: throw(_)
}

fn pass_narrow(r: Result<Int, ParseError | HttpError>) [Throw<ParseError>] -> Int {
    //~ error[throw-try:message-mismatch]
    return r ?: throw(_)
}

fn generic<...E>(r: Result<Int, ...E>) [Throw<...E>] -> Int {
    return r ?: throw(_)
}

fn into_a_generic(r: Result<Int, ParseError | HttpError>) [Throw<ParseError | HttpError>] -> Int {
    return generic(r)
}

fn into_a_wider_row(r: Result<Int, ParseError | HttpError>) [Throw<Timeout | ParseError | HttpError>] -> Int {
    return generic(r)
}

fn into_a_narrower_row(r: Result<Int, ParseError | HttpError>) [Throw<ParseError | Timeout>] -> Int {
    //~ error[throw-try:message-mismatch]
    return generic(r)
}

//--- a_try_collects_the_members_of_the_rows_it_catches
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }

fn parse(n: Int) [Throw<ParseError>] -> Int => n {
    return n
}

fn both(n: Int) [Throw<ParseError | HttpError>] -> Int => n {
    return n
}

fn catches(n: Int) [] -> Int => n {
    let outcome = try {
        parse(n) + both(n)
    }
    when outcome {
        is Ok { return 1 }
        is Err { return 2 }
    }
}

//--- a_fn_value_that_throws_a_row_is_called_under_a_covering_row
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }

fn run(f: (n: Int) [Throw<ParseError | HttpError>] -> Int) [Throw<ParseError | HttpError>] -> Int {
    return f(1)
}

fn run_narrow(f: (n: Int) [Throw<ParseError>] -> Int) [Throw<ParseError | HttpError>] -> Int {
    return f(1)
}

fn run_bad(f: (n: Int) [Throw<ParseError | HttpError>] -> Int) [Throw<ParseError>] -> Int {
    //~ error[throw-try:message-mismatch]
    return f(1)
}

//--- a_throw_row_is_no_handler_target_and_main_declares_none
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }

//~ error[throw-not-main:declared]
fn main() [Throw<ParseError | HttpError>] -> None {
}

//--- an_alias_member_throw_counts_as_an_entry
import std/throw/

struct ParseError { at: Int }
struct HttpError { code: Int }

effects Fails = [Throw<ParseError>]

//~ error[throw-row:two-entries]
fn two(n: Int) [Fails, Throw<HttpError>] -> Int {
    return n
}

//--- a_lambda_with_a_declared_row_throws_into_it_not_into_an_enclosing_try
import std/throw/

struct A { x: Int }
struct B { y: Int }
struct C { z: Int }

fn run(f: (n: Int) [Throw<A | B>] -> Int) [Throw<A | B>] -> Int => f {
    return f(1)
}

fn outside(n: Int) [] -> Int {
    let o = try {
        //~ error[throw-try:message-mismatch]
        run((k: Int) -> { throw(C { z: k }) })
    }
    when o {
        is Ok { return 1 }
        is Err { return 2 }
    }
}

fn inside(n: Int) [] -> Int {
    let o = try {
        run((k: Int) -> { throw(B { y: k }) })
    }
    when o {
        is Ok { return 1 }
        is Err { return 2 }
    }
}
