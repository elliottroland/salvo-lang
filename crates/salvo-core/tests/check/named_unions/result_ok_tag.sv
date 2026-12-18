// [result-type] [union-tag-apply] `Ok` is a tag of `Result` only (no qualifier answers to it):
// `Ok(x)` applies it at a return, an annotated `let`, a field, an argument and inside a `Result`
// of `Result`s; a claim operation naming it is refused, as one naming `Err` is.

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
