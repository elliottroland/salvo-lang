// [union-decl] [union-set] Arms are disjoint once their claims are erased: two arms of one type told
// apart only by a claim need written tags, in a declaration and in a written set.

//--- two_arms_of_one_type_beside_a_claim_are_refused
//~ error[union-decl:claim-only-arms]
type Text = NonEmpty Str | Str

//--- the_claim_may_lie_on_either_arm_and_on_a_third
//~ error[union-decl:claim-only-arms]
type Wide = Int | Str | NonEmpty Str

//--- written_tags_tell_the_arms_apart
type Text = Full NonEmpty Str | Plain Str

fn make(s: Str) [] -> Text => !s {
    if s is NonEmpty {
        return Full s
    }
    return Plain s
}

fn show(t: Text) [] -> Int {
    return when t {
        is Full { 1 }
        is Plain { 2 }
    }
}

//--- one_written_tag_leaves_the_other_arm_auto_tagged
type Mixed = Full NonEmpty Str | Str

//--- arms_of_different_types_need_no_tag
type Either = NonEmpty Str | Int

//--- a_written_set_of_a_claim_pair_is_refused
//~ error[union-set:claim-only]
fn pair(s: NonEmpty Str | Str) [] -> None {}

//--- a_written_set_of_a_claim_and_a_third_arm_is_refused
//~ error[union-set:claim-only]
fn pair(s: NonEmpty Str | Str | Int) [] -> None {}

//--- a_written_set_of_a_claim_and_another_type_is_fine
type Either = NonEmpty Str | Int

fn pair(s: NonEmpty Str | Int) [] -> None {}

//--- two_claims_over_one_type_are_refused
qualifier P for Str
qualifier Q for Str

//~ error[union-set:claim-only]
fn both(s: P Str | Q Str) [] -> None {}

//--- a_provenance_qualifier_leading_two_arms_of_one_payload_is_refused
// In a declaration with no tag of its own a provenance qualifier leading an arm is a claim on its
// payload: arms it leads over different payloads are told apart, over one payload they are not.
provenance qualifier Short<T> for T

type Fine = Short Int | Short Str
//~ error[union-decl:claim-only-arms]
type Twice = Short Int | Short Str | Short Str
