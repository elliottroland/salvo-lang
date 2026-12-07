// [result-bridge] [arm-marked] Rule 4: `?:` and `?.` on a `Result` take its marked `Err`
// arm, the arm the old rule took as the last; `_` is the `Err` subset.

//--- the_pick_takes_err
struct Inner { nanos: Long }

fn half(n: Int) [] -> Ok Int | Err Str {
    return ok(n)
}

fn found() [] -> Ok Inner | Err Str {
    return ok(Inner { nanos: 1L })
}

fn picks(n: Int) [] -> Ok Int | Err Str {
    let v = half(n) ?: return _
    //~ type[Result.Ok Int]
    type?(v)
    let w: Int = half(n) ?: 0
    let _nav: Result<Long, Str> = found()?.nanos
    //~ type[Result<Long, Str>]
    type?(_nav)
    return ok(v + w)
}

//--- the_err_arm_written_first_is_still_the_one_taken
fn first(n: Int) [] -> Err Str | Ok Int {
    return ok(n)
}

fn picks(n: Int) [] -> Int {
    let v = first(n) ?: 0
    //~ type[Int]
    type?(v)
    return v
}
