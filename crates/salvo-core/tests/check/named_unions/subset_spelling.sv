// [union-subset-spelling] A set of arms of one union is written through the union, in one group:
// `Number.(Int | Long)`. Qualifying only some arms is retired.

//--- a_group_names_the_subset_of_its_union
type Number = Int | Long | Double

fn wide(n: Number.(Int | Long)) -> Int {
    //~ type[Number.(Int | Long)]
    type?(n)
    return 1
}

fn lifted() -> Int {
    let n: Number.(Int | Long) = 3
    return wide(n)
}

fn kept(n: Number.(Int | Long)?) -> Int {
    //~ type[Number.(Int | Long)?]
    type?(n)
    return 1
}

//--- a_group_of_one_arm_is_the_arm
type Number = Int | Long | Double

fn one(n: Number.(Int)) -> Int {
    //~ type[Number.Int]
    type?(n)
    //~ error[union-arm-reading:payload-read]
    return n + 1
}

//--- an_is_test_takes_a_group
type Number = Int | Long | Double

fn tested(n: Number) -> Int {
    if n is Number.(Int | Long) {
        //~ type[Number.(Int | Long)]
        type?(n)
        return 1
    }
    //~ type[Number.Double]
    type?(n)
    return 0
}

//--- a_group_holds_tagged_arms_with_payloads
type Verdict = Good Int | Bad Str | Neither

fn judged(v: Verdict.(Good Int | Bad Str)) -> Int {
    //~ type[Verdict.(Good Int | Bad Str)]
    type?(v)
    return 0
}

//--- qualifying_only_some_arms_is_retired
type Number = Int | Long | Double

//~ error[union-set:partly-qualified]
fn partly(n: Number.Int | Long) -> Int {
    return 1
}

//--- an_arm_of_a_group_is_a_tag
type Number = Int | Long | Double

//~ error[name-resolve:unknown-type]
fn nothing(n: Number.(Int | Bool)) -> Int {
    return 1
}

//--- a_claim_before_a_tag_stays_in_front_of_it
struct Circle canbe Mut { r: Int }
struct Square canbe Mut { side: Int }
struct Tri canbe Mut { base: Int }
type Shapes = Mut Circle | Mut Square | Mut Tri

fn round(s: Shapes.(Mut Circle | Mut Square)) [] -> None {
    //~ type[Shapes.(Mut Circle | Mut Square)]
    type?(s)
}

//--- a_payload_naming_the_same_union_keeps_it
type Number = Int | Long | Double
type Wrap = Inner Number.Int | Plain Str | Other Bool

fn inner(w: Wrap.(Inner Number.Int | Plain Str)) -> Int {
    //~ type[Wrap.(Inner Number.Int | Plain Str)]
    type?(w)
    return 0
}
