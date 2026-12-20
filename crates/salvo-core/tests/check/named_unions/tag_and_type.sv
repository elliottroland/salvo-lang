// [union-decl-self-qualified] A tag and a type of one name. In a declaration
// a bare arm name is the type when a type of that name is in scope, and a tag otherwise; the
// declaration's own name before a dot (`Stops.Cancelled`) always writes the tag; `errors/Cancelled`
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

//--- a_payload_less_self_qualified_tag_beside_a_type_of_its_name
// [tag-unit-name]
struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled

fn main() -> None {
    let _a: Stops = Stops.Cancelled
    let _c = Cancelled { n: 1 }
}

//--- a_payload_less_self_qualified_tag_beside_a_type_of_another_module
type Stops = Timeout | Stops.Shiny

fn main() -> None {
    let _a: Stops = Stops.Shiny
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
import errors/Cancelled

struct Holder {
    c: errors/Cancelled
}

type Stops = Timeout | Stops.Cancelled Int

type Either = errors/Cancelled | Int

fn fresh(why: Str) -> errors/Cancelled => !why {
    return errors/Cancelled { why: why }
}

fn all(cs: List<errors/Cancelled>) -> Int {
    return cs.size()
}

fn test(v: Either) -> Int {
    return when v {
        is errors/Cancelled { 1 }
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

//--- a_bare_name_that_is_a_tag_and_a_type_is_decided_by_the_expected_union
struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled Int

fn stop() -> Stops {
    return Cancelled 3
}

fn pass(s: Stops) -> Int {
    return when s {
        is Timeout { 0 }
        is Stops.Cancelled n { n }
    }
}

fn main() -> None {
    let _a: Stops = Cancelled 4
    let _b = pass(Cancelled 5)
    let _c = stop()
    let _d = Cancelled { n: 1 }
}

//--- a_bare_name_that_is_a_tag_and_a_type_is_ambiguous_where_nothing_decides
struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled Int

fn main() -> None {
    //~ error[union-tag-scope:type-or-tag]
    let _a = Cancelled 3
    //~ error[union-tag-scope:type-or-tag]
    let _b: Int = Cancelled 3
    let _c = Stops.Cancelled 3
}

//--- an_is_head_is_decided_by_the_subject
struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled Int
type Either = Cancelled | Int

fn code(s: Stops) -> Int {
    return when s {
        is Timeout { 0 }
        is Stops.Cancelled n { n }
    }
}

fn bare(s: Stops) -> Int {
    return when s {
        is Timeout { 0 }
        is Cancelled n { n }
    }
}

fn kind(v: Either) -> Int {
    return when v {
        is Cancelled { 1 }
        is Int { 2 }
    }
}

fn any(a: Any) -> Bool {
    return a is Cancelled
}

fn other(i: Int) -> Bool {
    //~ error[union-tag-scope:type-or-tag]
    return i is Cancelled
}

fn main() -> None {
    let _a = code(Stops.Cancelled 3)
    let _b = kind(Cancelled { n: 1 })
}

//--- a_type_named_with_its_module_in_an_is_head_is_the_type
type AV = S Str | Bool Bool | Null Bool

fn f(v: AV) -> Int {
    if v is std/core/basic/Bool {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    if v is AV.Null {
        return 2
    }
    return 0
}

fn main() -> None {
    let _a = f(AV.S "x")
}

//--- a_type_parameter_named_like_a_tag_is_the_parameter
type Stops = Timeout | Cancelled

fn same<Cancelled>(s: Stops, c: Cancelled) -> Bool {
    let _c = c
    return s is Timeout
}

fn main() -> None {
    let _a = same(Timeout, 1)
}

//--- a_struct_literal_names_the_type_beside_a_tag_of_its_name
struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled Int

fn main() -> None {
    let c = Cancelled { n: 1 }
    let _n = c.n
}

//--- a_bare_payload_less_tag_beside_a_type_is_decided_by_the_expected_union
struct Cancelled {
    n: Int
}

type Stops = Timeout | Stops.Cancelled

fn main() -> None {
    let _a: Stops = Cancelled
    let _c: Stops? = Cancelled
    //~ error[union-tag-scope:type-or-tag]
    let _b = Cancelled
}
