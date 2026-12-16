// [union-decl-self-qualified] A tag and a type of one name. In a declaration
// a bare arm name is the type when a type of that name is in scope, and a tag otherwise; the
// declaration's own name before a dot (`Stops.Cancelled`) always writes the tag; `Cancelled@errors`
// always names the type, in every type position.

//--- a_bare_arm_is_the_type_when_a_type_of_its_name_is_in_scope
struct Cancelled {
    n: Int
}

type Stops = Timeout | Cancelled

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 1 }
        is Cancelled { 2 }
    }
}

fn main() -> None {
    let _a: Stops = Timeout
    let _b: Stops = Cancelled { n: 1 }
    let _c = code(Timeout)
}

//--- the_declarations_own_name_before_a_dot_writes_the_tag_beside_a_type
struct Failed {
    n: Int
}

type Stops = Timeout | Stops.Failed Int

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 1 }
        is Stops.Failed n { n }
    }
}

fn main() -> None {
    let _a: Stops = Stops.Failed 7
    let _b: Stops = Timeout
    let _f = Failed { n: 1 }
    let _c = code(_a)
}

//--- a_self_qualified_arm_with_no_type_of_its_name_is_the_tag_too
type Stops = Timeout | Stops.Cancelled | Stops.Failed Int

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 1 }
        is Stops.Cancelled { 2 }
        is Stops.Failed n { n }
    }
}

fn main() -> None {
    let _a: Stops = Stops.Cancelled
    let _b: Stops = Stops.Failed 7
    let _c = code(_a)
}

//--- a_payload_less_self_qualified_tag_beside_a_type_of_its_name_is_not_built_yet
struct Cancelled {
    n: Int
}

//~ error[union-decl:not-yet]
type Stops = Timeout | Stops.Cancelled

fn main() -> None {
}

//--- a_payload_less_self_qualified_tag_beside_a_type_of_another_module_is_not_built_yet
//~ error[union-decl:not-yet]
type Stops = Timeout | Stops.Shiny

fn main() -> None {
}
// FILE: other.sv
struct Shiny {
    n: Int
}

//--- two_unions_may_declare_one_payload_less_tag_when_no_type_has_its_name
type Stops = Timeout | Stops.Cancelled
type Jobs = Jobs.Cancelled | Done

fn main() -> None {
    let _a: Stops = Stops.Cancelled
    let _b: Jobs = Jobs.Cancelled
}

//--- a_type_is_named_through_its_module_in_every_type_position
import errors.Cancelled

struct Holder {
    c: Cancelled@errors
}

type Stops = Timeout | Stops.Cancelled Int

type Either = Cancelled@errors | Int

fn fresh(why: Str) -> Cancelled@errors => !why {
    return Cancelled@errors { why: why }
}

fn all(cs: List<Cancelled@errors>) -> Int {
    return cs.size()
}

fn test(v: Either) -> Int {
    return when v {
        is Cancelled@errors { 1 }
        is Int { 2 }
    }
}

fn main() -> None {
    let h = Holder { c: fresh("x") }
    let k: Stops = Stops.Cancelled 4
    let e: Either = h.c
    let _c = test(e)
    let _d = k
}
// FILE: errors.sv
export struct Cancelled {
    why: Str
}
