// [union-arm-reading] [qual-depend] A tagged value is its payload where a plain value is wanted,
// so the dependent claim its payload carries reaches the callee: `get(xs, i)` for a
// `Good (Idx(xs) Int)` is the `Idx` overload.

//--- a_tagged_index_reaches_the_idx_overload
type Verdict<T> = Good T | Bad T

fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return get(xs, i)
}

fn through_a_tag(xs: List<Int>, i: Good (Idx(xs) Int)) -> Int {
    //~ error[union-arm-reading:payload-read]
    return get(xs, i)
}

fn through_a_call(xs: List<Int>, i: Good (Idx(xs) Int)) -> Int {
    //~ error[union-arm-reading:payload-read]
    return pick(xs, i)
}

//--- a_tagged_index_of_another_list_is_refused
type Verdict<T> = Good T | Bad T

fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
    return get(xs, i)
}

fn other(xs: List<Int>, ys: List<Int>, i: Good (Idx(ys) Int)) -> Int {
    //~ error[call-resolve:no-overload]
    return pick(xs, i)
}
