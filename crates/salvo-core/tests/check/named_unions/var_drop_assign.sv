// [var-drop-assign] A variable of a union takes a value of the declaration once the droppable
// claims on its arms' payloads are dropped, whichever arm the value is in; it reads as the
// declaration without them.

//--- an_optional_takes_a_plain_payload
fn step(s: Str, j: (Idx(s) Int)?) [] -> Int => s, j {
    let i = j
    if i is Some n {
        i = n + 1
        //~ type[Int?]
        type?(i)
    }
    i = None
    return 0
}

//--- a_value_in_the_none_arm_is_a_value_of_the_declaration
fn none(s: Str, j: (Idx(s) Int)?) [] -> Int => s, j {
    let i = j
    if i is Some _ {
        i = None
    }
    // The path that assigned `None` has no claim to keep.
    //~ type[Int?]
    type?(i)
    return 0
}

//--- a_join_keeps_what_every_path_has
fn join(c: Bool, s: Str, j: (Idx(s) Int)?) [] -> Int => s, j {
    let i = j
    if c {
        i = 3
    }
    //~ type[Int?]
    type?(i)
    if i is None {
        return 1
    }
    return 0
}

//--- a_tagged_arm_drops_its_payload_claim
type Verdict = Good (NonEmpty Str) | Bad Int

fn tagged(s: Str, n: NonEmpty Str) [] -> Int => s, n {
    let v: Verdict = Good copy(n)
    v = Good copy(s)
    //~ type[Good Str | Bad Int]
    type?(v)
    v = Bad 3
    if v is Bad _ {
        return 1
    }
    return 0
}

//--- an_untagged_arms_claim_is_its_identity
type Text = NonEmpty Str | Int

fn untagged() [] -> Int {
    let t: Text = "x" as! NonEmpty
    //~ error[type-union:no-arm]
    //~ error[var-no-widen:assign-mismatch]
    t = ""
    if t is Int {
        return 1
    }
    return 0
}

//--- an_optional_of_a_union_keeps_its_untagged_arms_claims
type Text = NonEmpty Str | Int

fn optional_text() [] -> Int {
    let t: Text? = None
    //~ error[type-union:no-arm]
    //~ error[var-no-widen:assign-mismatch]
    t = ""
    if t is None {
        return 1
    }
    return 0
}

//--- a_subset_variable_takes_only_its_arms
type Verdict = Good (NonEmpty Str) | Bad (NonEmpty Str) | Other Int

fn subset(s: Str, n: NonEmpty Str) [] -> Int => s, n {
    let v: Verdict.(Good | Bad) = Good copy(n)
    v = Bad copy(s)
    //~ type[Verdict.(Good Str | Bad Str)]
    type?(v)
    //~ error[type-union:no-arm]
    //~ error[var-no-widen:assign-mismatch]
    v = Other 3
    if v is Good _ {
        return 1
    }
    return 0
}

//--- an_assignment_that_already_fits_keeps_its_narrowing
type Verdict = Good (NonEmpty Str) | Bad Int

fn fits(n: NonEmpty Str) [] -> Int => n {
    let v: Verdict = Good copy(n)
    v = Good copy(n)
    //~ type[Good (NonEmpty Str)]
    type?(v)
    if v is Good _ {
        return 1
    }
    return 0
}

//--- an_inline_optional_of_untagged_arms_is_no_type
//~ error[union-set:none]
fn inline(t: (NonEmpty Str | Int)?) [] -> Int {
    return 0
}
