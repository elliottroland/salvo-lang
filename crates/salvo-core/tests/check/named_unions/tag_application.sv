// [union-tag-apply] A tag a union declares is applied to a payload as a value:
// bare when one union in scope declares it, qualified with the union, or picked
// by the expected type. A generic union's other arguments come from the expected
// type; with none, there is nothing to take them from.

//--- a_bare_tag_of_a_generic_union_is_its_one_arm_over_never
// [type-union-open-never] The arguments the payload does not fix are `Never`.
type Outcome<T, E> = Fine T | Broke E

fn main() -> None {
    let _r = Fine 3
    type!(_r: Outcome<Int, Never>.Fine)
}

//--- an_expected_type_fixes_a_generic_union
type Outcome<T, E> = Fine T | Broke E

fn make() -> Outcome<Int, Str> {
    return Fine 3
}

fn main() -> None {
    let _r: Outcome<Int, Str> = Broke "no"
    let _s = make()
}

//--- a_tag_of_a_union_without_parameters_needs_no_type
type Verdict = Good Int | Bad Str

fn main() -> None {
    let _g = Good 3
    let _b: Verdict = Bad "no"
}

//--- the_leading_dot_is_the_tag_read_against_the_expected_type
type Outcome<T, E> = Fine T | Broke E

fn make() -> Outcome<Int, Str> {
    return .Fine 3
}

fn main() -> None {
    let _a: Outcome<Int, Str> = .Broke "no"
    let _s = make()
    let _r = .Fine 3
    type!(_r: Outcome<Int, Never>.Fine)
}

//--- a_qualified_tag_names_its_union
type First = Slow Int | Fast Int
type Second = Slow Str | Quick Str

fn main() -> None {
    let _a = First.Slow 3
    let _b = Second.Slow "x"
    //~ error[union-tag-scope:ambiguous]
    let _c = Slow 3
}

//--- the_expected_type_picks_among_unions_that_declare_a_tag
type First = Slow Int | Fast Int
type Second = Slow Str | Quick Str

fn pick() -> First {
    return Slow 3
}

fn other() -> Second {
    return Slow "x"
}

fn main() -> None {
    let _a = pick()
    let _b = other()
}

//--- a_payload_less_tag_takes_no_payload
type Stops = Timeout | Cancelled

fn main() -> None {
    //~ error[union-tag-apply:no-payload]
    let _t = Timeout 3
}

//--- a_tag_with_a_payload_needs_one
type Verdict = Good Int | Bad Str

fn main() -> None {
    //~ error[union-tag-apply:payload-missing]
    let _g = Good
}

//--- a_tag_named_through_an_auto_tagged_arm_applies
// [union-tag-auto-apply]
type Count = Int | Long | Gone

fn main() -> None {
    let _n = Count.Int 3
    //~ type[Count.Int]
    type?(_n)
}

//--- a_name_that_is_no_tag_is_refused
fn main() -> None {
    //~ error[union-tag-apply:not-a-tag]
    let _n = Nothing 3
}

//--- a_wrong_payload_is_refused
type Outcome<T, E> = Fine T | Broke E
type Verdict = Good Int | Bad Str

fn main() -> None {
    //~ error[type-union:no-arm]
    //~ error[var-let-infer:annotation-mismatch]
    let _r: Outcome<Int, Str> = Broke 3
    //~ error[type-union:no-arm]
    //~ error[var-let-infer:annotation-mismatch]
    let _v: Verdict = Bad 3
}

//--- the_expected_payload_picks_among_unions_with_the_same_tags
type ByInt = Slow Int | Fast Int
type ByStr = Slow Str | Fast Str

fn pick() -> ByInt {
    return Slow 3
}

fn other() -> ByStr {
    return Fast "x"
}

fn main() -> None {
    let _a = pick()
    let _b = other()
}

//--- a_union_of_auto_tagged_arms_and_a_unit_tag_is_a_type
type Count = Int | Long | Gone

fn size(c: Count) -> Int {
    return when c {
        is Int n { n }
        is Long { 2 }
        is Gone { 0 }
    }
}

fn main() -> None {
    let _a = size(3)
    let _b = size(Gone)
}

//--- a_tag_named_like_a_type_of_another_module_is_refused
//~ error[union-decl:tag-taken]
type Stops = Shiny | Dull

fn main() -> None {
}
// FILE: other.sv
struct Shiny {
    n: Int
}

//--- a_taken_unit_tag_stays_taken_beside_a_payload_tag_of_its_name
//~ error[union-decl:tag-taken]
type Stops = Shiny | Dull
type Marks = Shiny Int | Plain Str

fn main() -> None {
}
// FILE: other.sv
struct Shiny {
    n: Int
}
