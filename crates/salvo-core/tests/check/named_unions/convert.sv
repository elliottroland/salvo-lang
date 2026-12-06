// [union-convert] A value of one named union rebuilt as another: each arm of the source enters the arm of
// the target with the same tag, or, for an auto-tagged arm, the one arm its value lifts into. Only the
// arms the source's type holds count, an arm that is itself a named union maps as one arm, and two
// arms of one tag over different payloads convert their payloads with the same rule, or are an error.
// It is implicit at a return, an annotated `let` and a field, written `::` at a call argument, and by
// value only: it consumes an owned source.

//--- arms_are_paired_by_tag_not_by_type
type Fst2 = Fst Int | Snd Int
type Snd2 = Snd Int | Fst Int
struct Holder { v: Snd2 }

fn returned(a: Fst2) [] -> Snd2 => !a {
    return a
}

fn annotated(a: Fst2) [] -> None => !a {
    let _b: Snd2 = a
}

fn stored(a: Fst2) [] -> Holder => !a {
    return Holder { v: a }
}

fn written(a: Fst2) [] -> Snd2 => !a {
    return a ::
}

fn takes(s: Snd2) [] -> Int { return 1 }

fn argument(a: Fst2) [] -> Int => !a {
    //~ error[call-resolve:no-overload]
    let _x = takes(a)
    return takes(a ::)
}

//--- an_arm_with_no_arm_of_its_tag_is_named
type Res1 = Ok1 Int | Bad Str
type Res2 = Bad Str | Ok1 Int | Extra Long

fn narrows(r: Res2) [] -> Res1 => !r {
    //~ error[union-arm-entry:no-arm]
    return r ::
}

fn widens(r: Res1) [] -> Res2 => !r {
    return r ::
}

fn implicit(r: Res2) [] -> Res1 => !r {
    //~ error[union-arm-entry:no-arm]
    return r
}

//--- only_the_arms_the_source_holds_count
type Res1 = Ok1 Int | Bad Str
type Res2 = Bad Str | Ok1 Int | Extra Long

fn tested(r: Res2) [] -> Res1 => !r {
    if r is Ok1 | Bad {
        return r ::
    }
    return Res1.Bad "none"
}

//--- an_auto_tagged_arm_enters_the_arm_its_value_lifts_into
type Plainish = Int | Str
type Wrapped = Num2 Int | Txt2 Str
type Pick = Left Int | Right Int

fn lifts(r: Plainish) [] -> Wrapped => !r {
    return r ::
}

fn two(r: Plainish) [] -> Pick => !r {
    //~ error[union-arm-entry:several]
    return r ::
}

//--- a_named_union_arm_maps_as_one_arm
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Plain = Json | Str
type Key = Json | Str
type Other = Str | Json

fn same(p: Plain) [] -> Key => !p {
    return p ::
}

fn reordered(p: Plain) [] -> Other => !p {
    return p ::
}

//--- equal_tags_over_different_payloads_convert_the_payloads
type PE = InvalidValue Str | Eof Int
type PH = Http Int | InvalidValue Str | Eof Int
type PX = InvalidValue Str
type R1 = Ok2 Int | Err2 PE
type R2 = Ok2 Int | Err2 PH
type R3 = Ok2 Int | Err2 PX
type L1 = Ok3 Int | Bad3 Str
type L2 = Ok3 Long | Bad3 Str

fn recursive(r: R1) [] -> R2 => !r {
    return r ::
}

fn too_narrow(r: R2) [] -> R1 => !r {
    //~ error[union-arm-entry:no-arm]
    return r ::
}

fn payload_has_no_conversion(r: L1) [] -> L2 => !r {
    //~ error[union-convert:payload]
    return r ::
}

//--- a_rebuild_is_by_value_only
type A1 = Fst Str | Snd Str
type A2 = Snd Str | Fst Str
struct Box1 { v: A1 }
struct Wide { v: A2 }

//~ error[deduce-default:kept-by-default-moved]
fn kept_param(a: A1) [] -> A2 {
    return a ::
}

fn field_of_a_param(b: Box1) [] -> A2 {
    //~ error[union-convert:borrowed]
    return b.v ::
}

fn a_copy(b: Box1) [] -> A2 {
    return copy(b.v) ::
}

fn an_owned_local(a: A1) [] -> A2 => !a {
    let c = a
    return c ::
}

fn a_container(xs: List<A1>) [] -> List<A2> => !xs {
    //~ error[qual-retype:container]
    return xs ::
}

fn implicit_field_of_a_param(b: Box1) [] -> A2 {
    //~ error[union-convert:borrowed]
    return b.v
}

//~ error[deduce-default:kept-by-default-moved]
fn implicit_let_of_a_kept_param(a: A1) [] -> None {
    let _b: A2 = a
}

fn a_container_implicit(xs: List<A1>) [] -> List<A2> => !xs {
    //~ error[fn-syntax:return-mismatch]
    return xs
}

//--- scalars_are_copied_for_free
type S1 = Fst Int | Snd Int
type S2 = Snd Int | Fst Int
struct Box1 { v: S1 }

fn field_of_a_param(b: Box1) [] -> S2 {
    return b.v ::
}

fn kept_param(a: S1) [] -> S2 {
    return a ::
}

//--- places_are_not_rebuilt
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
type MAB = Mut A | Mut B
type MBA = Mut B | Mut A

fn lends(v: MAB) [] -> None {
    //~ error[qual-retype:place-union]
    let _w: MBA = v ::
}

fn implicit(v: MAB) [] -> None {
    //~ error[qual-retype:place-union]
    let _w: MBA = v
}

//--- literal_arms_are_mapped_in_runtime_arms
type Lit1 = "x" | "y" | Fst Int | Snd Int
type Lit2 = Snd Int | "x" | "y" | Fst Int

fn conv(a: Lit1) [] -> Lit2 => !a {
    return a
}

//--- a_join_is_rebuilt_from_whichever_value_runs
type A1 = Fst Str | Snd Str
type A2 = Snd Str | Fst Str
struct Box1 { v: A1, w: A1 }

fn borrowed(b: Box1, c: Bool) [] -> A2 {
    //~ error[union-convert:borrowed]
    return if c { b.v } else { b.w }
}

//~ error[deduce-default:kept-by-default-moved]
//~ error[deduce-default:kept-by-default-moved]
fn kept(a: A1, d: A1, c: Bool) [] -> A2 {
    return if c { a } else { d }
}

fn owned(a: A1, d: A1, c: Bool) [] -> A2 => !a, !d {
    return if c { a } else { d }
}

//--- a_rebuilt_local_is_consumed
type A1 = Fst Str | Snd Str
type A2 = Snd Str | Fst Str

fn used_after(a: A1) [] -> Str => !a {
    let c = a
    let _d: A2 = c
    //~ error[flow-use-after-move:consumed]
    return "${c}"
}

//--- a_payload_that_would_lift_into_a_union_is_not_rebuilt
// A plain payload into a union payload of its tag (`Good Int` into `Good (Int | Str)`) is not built.
type Verdict<T, E> = Good T | Bad E
type AnyIntStr = Int | Str

fn lift_payload(g: Good Int | Bad Int) [] -> Good (Int | Str) | Bad Int => !g {
    //~ error[union-convert:payload]
    return g
}
