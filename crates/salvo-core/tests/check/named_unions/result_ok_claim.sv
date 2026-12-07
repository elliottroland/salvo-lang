// [result-bridge] The `Ok` claim beside `Result` until `try` answers with a union of its own:
// a value claimed `Ok` (`Ok(x)`) enters the `Ok` arm of a `Result` as its payload, at a
// return, an annotated `let`, a field, an argument and inside a `Result` of `Result`s; a
// `Result` value is no lone `Ok Int` claim; and a claim operation naming `Ok` is refused on a
// `Result`, whose `Ok` is a tag.

//--- a_value_claimed_ok_lifts_into_result
struct Box { r: Result<Int, Str> }

fn take(r: Result<Int, Str>) [] -> Int { return 1 }

fn half(n: Int) [] -> Result<Int, Str> {
    if n % 2 == 0 {
        return Ok(n / 2)
    }
    return Err("odd")
}

fn lifts(n: Int) [] -> Int {
    let a: Result<Int, Str> = Ok(n)
    let _c = Box { r: Ok(n) }
    let _d: Result<Result<Int, Str>, Str> = Ok(a)
    return take(Ok(n)) + take(Err("y")) + (half(n) ?: 0)
}

//--- a_result_is_no_ok_claim
fn half(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn ops(n: Int) [] -> Int {
    let r = half(n)
    if r is Ok {
        //~ error[result-bridge:claim-op]
        let _a = r :: -Ok
        //~ error[result-bridge:into-legacy]
        let _c: Ok Int = r
        return r
    }
    return 0
}
