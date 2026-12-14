// [union-arm-reading] [fn-once] [qual-depend] A value written as one arm of a declared union
// keeps what its payload's type says: a `once` fn held as the arm is called once, and a
// dependent claim on the payload is the claim the value carries at a call.

//--- a_once_arm_is_called_once
type Verdict<T> = Good T | Bad T

fn twice(f: Verdict<once () -> Int>.Good) -> Int
=> !f {
    //~ error[flow-use-after-move:consumed]
    return f() + f()
}

fn once_only(f: Verdict<once () -> Int>.Good) -> Int
=> !f {
    return f()
}

//--- a_payload_claim_is_about_its_own_value
type Verdict<T> = Good T | Bad T

fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int { return get(xs, i) }

fn at(xs: List<Int>, g: Verdict<Idx(xs) Int>.Good) -> Int { return pick(xs, g) }

fn elsewhere(xs: List<Int>, ys: List<Int>, g: Verdict<Idx(xs) Int>.Good) -> Int {
    //~ error[call-resolve:no-overload]
    return pick(ys, g)
}

fn plain(xs: List<Int>, g: Verdict<Int>.Good) -> Int {
    //~ error[call-resolve:no-overload]
    return pick(xs, g)
}
