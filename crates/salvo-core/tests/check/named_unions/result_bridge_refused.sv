// [result-bridge] Rule 3: a value of `Result` where a legacy provenance set or a lone
// provenance claim (`Ok Int`) is expected is refused, naming the `Result` type to write.

//--- a_result_into_a_legacy_set
import std.stream.End

fn half(n: Int) [] -> Ok Int | Err Str {
    return ok(n)
}

fn into_return(r: Ok Int | Err Str) [] -> Ok Int | End | Err Str => !r {
    //~ error[result-bridge:into-legacy]
    return r
}

fn into_let(n: Int) [] -> None {
    //~ error[result-bridge:into-legacy]
    let _l: Ok Int | End | Err Str = half(n)
}

fn into_a_lone_claim(n: Int) [] -> Int {
    let r = half(n)
    if r is Ok {
        //~ error[result-bridge:into-legacy]
        let c: Ok Int = r
        return c
    }
    return 0
}

//--- a_result_into_a_legacy_set_at_a_call_and_a_field
import std.stream.End

struct Legacy { r: Ok Int | End | Err Str }

fn take(r: Ok Int | End | Err Str) [] -> Int { return 1 }

fn half(n: Int) [] -> Ok Int | Err Str {
    return ok(n)
}

fn at_a_call(n: Int) [] -> Int {
    //~ error[call-resolve:no-overload]
    return take(half(n))
}

fn at_a_field(n: Int) [] -> Int {
    //~ error[struct-decl:field-mismatch]
    let l = Legacy { r: half(n) }
    return take(l.r)
}

fn into_a_lone_err(n: Int) [] -> Int {
    let r = half(n)
    if r is Err {
        //~ error[result-bridge:into-legacy]
        let _e: Err Str = r
        return 1
    }
    return 0
}
