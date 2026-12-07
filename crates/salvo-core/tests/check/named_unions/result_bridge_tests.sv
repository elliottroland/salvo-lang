// [result-bridge] Rule 2: `is Ok`, `is Err` and `when` heads on a `Result` are tag tests,
// narrowing to its one-arm subset; on a legacy provenance set they stay claim tests.

//--- tag_tests_on_a_result
fn half(n: Int) [] -> Ok Int | Err Str {
    return ok(n)
}

fn tests() [] -> Int {
    let r = half(4)
    if r is Ok {
        //~ type[Result.Ok Int]
        type?(r)
        return r
    }
    //~ type[Result.Err Str]
    type?(r)
    let t = half(3)
    return when t {
        is Ok { t }
        is Err { 0 }
    }
}

//--- claim_tests_on_a_legacy_set
import std.stream.End

fn legacy() [] -> Ok Int | End | Err Str {
    return ok(1)
}

fn tests() [] -> Int {
    let l = legacy()
    when l {
        is Ok {
            //~ type[Ok Int]
            type?(l)
            return l
        }
        is End { return 0 }
        is Err {
            //~ type[Err Str]
            type?(l)
            return 1
        }
    }
}
