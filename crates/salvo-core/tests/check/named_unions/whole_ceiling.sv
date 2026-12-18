// [union-ceiling] [union-bridge] A declared union written by its name is its
// whole ceiling: a type of its own, beside the structural union an arm list
// writes. A value enters it as an arm, and a structural union enters it by arm
// type, explicitly; a subset widens into its ceiling by itself [union-widen],
// and the ceiling never narrows into fewer arms without a test and a `::`.

fn take(n: Number) -> Int {
    return 1
}

fn an_arm_enters_the_ceiling(x: Int) -> Int {
    return take(x)
}

fn the_ceiling_is_itself(n: Number) -> Int {
    return take(n)
}

fn a_legacy_union_converts_by_type(x: Int | Long) -> Int {
    return take(x ::)
}

fn a_subset_widens_into_its_ceiling(x: Int | Long) -> Int {
    return take(x)
}

fn the_ceiling_does_not_narrow(n: Number) -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let _x: Int | Long = n
    return 1
}

fn the_ceiling_does_not_convert_into_fewer_arms(n: Number) -> Int {
    //~ error[qual-retype:missing-arms]
    let _x: (Int | Long)? = n :: Int | Long
    return 1
}

fn the_same_arms_in_another_order(n: Number) -> Int {
    let _x: Long | Int | Float | Double = n
    return 1
}

fn a_tested_ceiling_converts(n: Number) -> (Int | Long)? {
    if n is Int | Long {
        return n ::
    }
    return None
}

//--- a_declared_union_reads_as_itself
type Shape = Circle | Square
struct Circle { r: Int }
struct Square { s: Int }
type Verdict<T> = Good T | Bad T

fn keep(s: Shape) -> Shape => !s {
    //~ type[Shape]
    type?(s)
    return s
}

fn judge(v: Verdict<Int>) -> Int {
    //~ type[Verdict<Int>]
    type?(v)
    return when v {
        is Good v_good { v_good }
        is Bad v_bad { 0 - v_bad }
    }
}

fn main() -> None {
    let _a = keep(Circle { r: 1 })
    let _b = judge(Good 3)
}

//--- an_optional_named_union_is_an_option_of_it
// [option-arms] `Number?` is `Option<Number>`, never its arms spread.
fn maybe(n: Number?) -> Int {
    //~ type[Number?]
    type?(n)
    return 1
}

fn main() -> None {
    let _a = maybe(None)
}
