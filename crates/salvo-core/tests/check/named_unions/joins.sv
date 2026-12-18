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
        is Circle s_circle { s_circle.r }
        is Tri s_tri { s_tri.b }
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

//--- a_set_with_none_is_the_option_of_its_union
// [option-arms] `Int | Str | None` is `IntOrStr?`: the set without its `None` has the
// ceiling, and a join with `None` is `Option` of the join of the rest.
type IntOrStr = Int | Str

fn pick(c: Bool, n: Int?) -> Int {
    let _a: Int | Str | None = if c { 1 } else { "one" }
    //~ type[IntOrStr?]
    type?(_a)
    let _b: Int | Str | None = if c { 1 } else { None }
    let _c = if c { 1 } else { None }
    //~ type[Int?]
    type?(_c)
    return n ?: 0
}

//--- a_join_with_none_joins_the_rest_in_its_ceiling
// [option-arms] `1`, `1L` and `None` join to `(Number.Int | Long)?`; a join with an
// `Option` reuses it, and two optionals join their payloads.
fn pick(c: Bool, d: Bool, n: Int?, x: Double?) -> Int {
    let _a = if c { 1 } else { if d { 1L } else { None } }
    //~ type[Number.(Int | Long)?]
    type?(_a)
    let _b = if c { n } else { None }
    //~ type[Int?]
    type?(_b)
    let _e = if c { x } else { n }
    //~ type[Number.(Int | Double)?]
    type?(_e)
    return n ?: 0
}

//--- a_set_with_none_names_its_union
// [option-arms] Without its `None` a set must name a declared union, as any written set does.
fn pick(c: Bool) -> Int {
    //~ error[union-set:none]
    let _a: Int | Str | None = None
    return 0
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

//--- two_tags_over_one_payload_join_only_in_a_union_holding_both
// [union-join] Tags of two unions over the same payload type, with no type written for the
// value: no union holds both, and the join asks for one.
type Count = Num Int | Many Int
type Other = Num Int | Few Int

fn pick(c: Bool) [] -> Int {
    //~ error[union-join:none]
    let _x = if c { Many 1 } else { Few 1 }
    let w = if c { Count.Num 1 } else { Count.Many 2 }
    let _z: Count = w
    return 1
}

//--- values_of_two_unions_join_only_in_a_union_holding_both
// [union-join] Values of two declared unions, with no type written for the value: the join is
// an error naming them, not a merge of the arms that only look alike.
type Count = Num Int | Many Int
type Other = Num Int | Few Int

fn pick(c: Bool, a: Count, b: Other) [] -> Int {
    //~ error[union-join:none]
    let _y = if c { a } else { b }
    return 1
}

//--- tags_of_two_unions_over_one_payload_join_to_no_union
// [union-join] A tag application belongs to its union, as a one-arm subset of it:
// `Two.Num 1` and `Three.Num 1` are values of two unions, though both are typed
// `Num Int`, so with no type written the join is refused. Two tags of one union
// join to it.
type Two = Num Int | Txt Str
type Three = Num Int | Flag Bool
type Sign = Pos Int | Neg Int

fn joins(c: Bool) -> None {
    //~ error[union-join:none]
    let _j = if c { Two.Num 1 } else { Three.Num 1 }
    let _w: Two = if c { Two.Num 1 } else { Two.Num 2 }
    //~ warning[var-unused:never-used]
    let k = if c { Sign.Pos 1 } else { Sign.Neg 1 }
    //~ type[Sign]
    type?(k)
}

//--- tags_of_two_one_arm_unions_join_to_no_union
// [union-join] The same for one-arm unions, whose application is the union itself, and
// inside blocks with statements before the value.
type Count = Num Int
type Other = Num Int
type Two = Num2 Int | Txt Str
type Three = Num2 Int | Flag Bool

fn joins(c: Bool) -> None {
    //~ error[union-join:none]
    let _j = if c { Count.Num 1 } else { Other.Num 1 }
    let n = 2
    let _b = if c {
        let m = n + 1
        //~ error[union-join:none]
        Two.Num2 m
    } else {
        Three.Num2 n
    }
    let k = if c { Count.Num 1 } else { Count.Num 2 }
    //~ type[Count]
    type?(k)
    let _k2 = k
}

//--- a_join_drops_the_claims_not_every_branch_has
type Verdict = Good Str | Bad Int

fn pick(c: Bool, a: NonEmpty Str, b: Str) -> Int => !a, !b {
    let _tagged = if c { Good a } else { Good b }
    //~ type[Good Str]
    type?(_tagged)
    let _v: Verdict = if c { Good a } else { Good b }
    //~ type[Verdict]
    type?(_v)
    return 0
}

fn plain(c: Bool, a: NonEmpty Str, b: Str) -> Int => !a, !b {
    let _p = if c { a } else { b }
    //~ type[Str]
    type?(_p)
    return 0
}

fn kept_when_every_branch_has_it(c: Bool, a: NonEmpty Str, b: NonEmpty Str) -> Int => !a, !b {
    let _p = if c { a } else { b }
    //~ type[NonEmpty Str]
    type?(_p)
    return 0
}
