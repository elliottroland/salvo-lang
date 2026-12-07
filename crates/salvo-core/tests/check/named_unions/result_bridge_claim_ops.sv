// [result-bridge] Rule 5: a claim operation naming `Ok` or `Err` (`:: -Ok`, `::= -Err`) is a
// claim on a legacy value and refused on a `Result`, whose `Ok` and `Err` are tags; a written
// lone `Ok Int` annotation is a claim type, which a legacy value enters and a `Result` value
// does not (rule 3).

//--- claim_ops_on_a_result_and_on_a_legacy_set
import std.stream.End

fn half(n: Int) [] -> Ok Int | Err Str {
    return ok(n)
}

fn legacy() [] -> Ok Int | End | Err Str {
    return ok(1)
}

fn ops(n: Int) [] -> Int {
    let r = half(n)
    if r is Ok {
        //~ error[result-bridge:claim-op]
        let _a = r :: -Ok
        //~ error[result-bridge:into-legacy]
        let _c: Ok Int = r
    }
    let l = legacy()
    if l is Ok {
        let e = l :: -Ok
        //~ type[Int]
        type?(e)
        let _f: Ok Int = l
        return e
    }
    return 0
}
