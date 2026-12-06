// [tag-unit] [union-decl] A payload-less tag is a value written as its name,
// and at run time an empty struct of that name.

//--- a_unit_tag_has_no_braces
type Stop = Timeout | Expired

fn main() -> None {
    //~ error[tag-unit:not-a-struct]
    let _t = Timeout { }
}

//--- a_tag_with_a_payload_is_no_struct_either
type Verdict<T> = Good T

fn main() -> None {
    //~ error[tag-unit:not-a-struct]
    let _t = Good { }
}

//--- a_unit_tag_is_a_value_and_a_type

fn pick(n: Int) -> Timeout | Cancelled | Int {
    if n == 0 { return Timeout }
    if n == 1 { return Cancelled }
    return n
}

fn main() -> None {
    let t = Timeout
    let _u: Timeout | Int = t
    let _p = pick(1)
}

type AnyTimeoutCancelledInt = Timeout | Cancelled | Int

//--- a_unit_tag_has_no_equality_yet
// [tag-unit] A unit tag is an empty struct with no `eq` of its own:
// equality for tags comes with the comptime templates (a later package).
type Stop = Timeout | Expired

fn main() -> None {
    let t = Timeout
    //~ error[call-resolve:no-overload]
    let _b = t == Timeout
}
