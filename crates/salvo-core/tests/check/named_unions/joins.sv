// [union-join] A join (`if`, `when`, `?:`, a loop's exits) of values that no
// declared union holds yet is the subset of the one declared union that holds
// their types; the type written for the value decides among several; none
// holding them, or several with nothing to decide, is an error asking for a
// type.

//--- values_over_one_ceiling_join_to_its_subset
fn pick(c: Bool, n: Number) -> Int {
    let _x = if c { 1 } else { 1L }
    //~ type[Int | Long]
    type?(_x)
    let _y = when n {
        is Int { 1 }
        is Long { 2L }
        is Float { 3 }
        is Double { 4 }
    }
    //~ type[Int | Long]
    type?(_y)
    return 1
}

//--- a_declared_union_of_the_program_is_the_ceiling
struct Circle { r: Int }
struct Square { s: Int }
struct Tri { b: Int }
type Shape = Circle | Square | Tri

fn pick(c: Bool) -> Int {
    let s = if c { Circle { r: 1 } } else { Tri { b: 2 } }
    //~ type[Circle | Tri]
    type?(s)
    return when s {
        is Circle { s.r }
        is Tri { s.b }
    }
}

//--- tagged_values_join_to_their_union
type Outcome = Done Int | Failed Str

fn pick(c: Bool) -> Outcome {
    let o = if c { Done 1 } else { Failed "no" }
    //~ type[Outcome]
    type?(o)
    return o
}

//--- no_union_holds_the_types
struct P {}
struct Q {}
type PorQ = P | Q

fn pick(c: Bool) -> Int {
    //~ error[union-join:none]
    let _a = if c { P {} } else { 3 }
    //~ error[union-join:none]
    let _b = if c { 1 } else { "one" }
    return 1
}

//--- several_unions_hold_the_types
type IntOrLongOrStr = Int | Long | Str

fn pick(c: Bool) -> Int {
    // `Number` and `IntOrLongOrStr` both hold `Int | Long`.
    //~ error[union-join:ambiguous]
    let _a = if c { 1 } else { 1L }
    return 1
}

//--- the_type_written_for_the_value_decides
type IntOrLongOrStr = Int | Long | Str

fn pick(c: Bool) -> Int {
    let _a: Number = if c { 1 } else { 1L }
    let _b: IntOrLongOrStr = if c { 1 } else { 1L }
    return 1
}

fn make(c: Bool) -> IntOrLongOrStr {
    return if c { 1 } else { 1L }
}

//--- joins_with_a_type_written_as_a_set_with_none_stay_structural
fn pick(c: Bool, n: Int?) -> Int {
    let _a: Int | Str | None = if c { 1 } else { "one" }
    let _b: Int | Str | None = if c { 1 } else { None }
    return n ?: 0
}

//--- a_join_with_an_expected_union_lifts_each_branch
// [union-join] Each branch enters the most specific arm of the expected union,
// by its type or its tag's payload, a borrow into the borrowed arm.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, i: Int) -> Text(xs) {
    return get(xs, i) ?: label(i)
}

fn kept(xs: List<Str>, c: Bool) -> Int {
    let _t: Text(xs) = if c { get(xs, 0) ?: unreachable!() } else { label(1) }
    return 1
}

struct Done { n: Int }
struct Failed { why: Str }
type Outcome = Win Done | Loss Failed

fn run(c: Bool) -> Outcome {
    return if c { Done { n: 1 } } else { Failed { why: "no" } }
}

//--- a_branch_two_arms_take_is_not_lifted
// `1` fits `Win` and `Loss` alike: nothing picks one, so the join is not lifted
// and the `Int | Str` join no union holds is refused.
type Outcome = Win Int | Loss Int | Note Str

fn run(c: Bool) -> Outcome {
    //~ error[fn-syntax:return-mismatch]
    //~ error[union-join:none]
    return if c { 1 } else { "x" }
}

fn tagged(c: Bool) -> Outcome {
    return if c { Win 1 } else { "x" }
}

//--- a_loop_value_inside_a_lifted_branch_is_its_own_join
// The loop's value is a `Str`: the union the enclosing `let` expects is not its own.
type Text(l) = View (Str in l) | Owned Str

fn label(n: Int) -> Str {
    return "#${n}"
}

fn pick(xs: List<Str>, c: Bool) -> Int {
    let _t: Text(xs) = if c {
        let k = while c {
            break "a"
        } else {
            "b"
        }
        //~ type[Str]
        type?(k)
        Owned k
    } else {
        label(1)
    }
    return 1
}
