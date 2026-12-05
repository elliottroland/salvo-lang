// [tag-unit] [tag-decl] A payload-less tag is a value written as its name,
// and at run time an empty struct of that name.

//--- a_unit_tag_has_no_braces
tag Timeout

fn main() -> None {
    //~ error[tag-unit:not-a-struct]
    let _t = Timeout { }
}

//--- a_tag_with_a_payload_is_no_struct_either
tag Good<T>

fn main() -> None {
    //~ error[tag-unit:not-a-struct]
    let _t = Good { }
}

//--- a_unit_tag_is_a_value_and_a_type
tag Timeout
tag Cancelled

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

//--- a_unit_tag_named_like_a_type_of_std_is_refused
// A payload-less tag is a type of its own name at run time, so it cannot
// share the name of one std declares outside `std.core` (`std.core`'s are
// `tag-decl:clash`).
//~ error[tag-decl:taken]
tag Duration

fn main() -> None {
}

//--- a_unit_tag_has_no_equality_yet
// [tag-unit] A unit tag is an empty struct with no `eq` of its own:
// equality for tags comes with the comptime templates (a later package).
tag Timeout

fn main() -> None {
    let t = Timeout
    //~ error[call-resolve:no-overload]
    let _b = t == Timeout
}

//--- a_tag_named_like_a_qualifier_of_another_module_is_refused
// [tag-decl] A written type's approximation reads a tag by its name, so a
// qualifier of another module may not share it.
import other

//~ error[tag-decl:taken]
tag Shiny<T>

fn main() -> None {
}
// FILE: other.sv
export qualifier Shiny for Int
