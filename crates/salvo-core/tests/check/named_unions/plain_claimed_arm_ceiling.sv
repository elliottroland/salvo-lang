// [union-ceiling] [union-claim-arm] An arm claimed by a plain qualifier (`Okay Int`) is a
// normal payload, kept by the ceiling as a provenance claim is.

//--- a_plain_claimed_union_is_its_ceiling
qualifier Okay<T> for T
qualifier Error<T> for T

type Outcome = Okay Int | Error Str

fn take(v: Okay Int | Error Str) [] -> Int {
    //~ type[Outcome]
    type?(v)
    return 1
}

fn pass(v: Outcome) [] -> Int {
    return take(v)
}

fn by_claim(v: Outcome) [] -> Int {
    if v is Okay {
        //~ type[Outcome.Int]
        type?(v)
        return 1
    }
    return 0
}

//--- a_label_set_no_union_holds_stays_structural
qualifier Okay<T> for T
qualifier Error<T> for T

// Q52's refusal is for provenance claims: an unheld set of label arms is accepted as it was.
fn loose(v: Okay Int | Error Str) [] -> Int { return 0 }

//--- a_refinement_claim_keeps_the_structural_union
type Words = NonEmpty Str | Int

fn words(v: Words) [] -> Int {
    //~ type[NonEmpty Str | Int]
    type?(v)
    return 1
}

//--- a_bodyless_std_qualifier_is_a_label
type Uniq = Distinct List<Int> | Str

fn uniq(v: Uniq) [] -> Int {
    //~ type[Uniq]
    type?(v)
    return 1
}
