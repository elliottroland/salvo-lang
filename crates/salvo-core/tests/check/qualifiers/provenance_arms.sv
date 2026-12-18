// [union-lift] A bare value is never wrapped into a provenance-tagged arm: its constructor
// builds one (`good(n)`). Where a declared tag's payload takes the value as well, the lift
// into the tag is refused as ambiguous rather than chosen over the provenance arm.

//--- a_bare_value_enters_no_provenance_arm
provenance qualifier Good<T> for T
provenance qualifier Bad<T> for T

fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }

// A set of claimed arms is held by a declaration of those arms.
type Classified = Good Int | Bad Str

fn classify(n: Int) [] -> Good Int | Bad Str {
    //~ error[type-union:no-arm]
    //~ error[fn-syntax:return-mismatch]
    return n
}

fn built(n: Int) [] -> Good Int | Bad Str {
    return good(n)
}

//--- a_tag_beside_a_provenance_arm_is_ambiguous
provenance qualifier Good<T> for T

type Flat = Good Int | Lost Int | Str

fn flat(n: Int) [] -> Flat {
    //~ error[type-union:ambiguous-arm]
    return n
}

//--- a_tag_inside_a_named_arm_beside_a_provenance_arm_is_ambiguous
provenance qualifier Good<T> for T

fn good<T canbe linear>(value: T) [] -> +Good T => !value { return value }

type Picked = Lost Int | Str
type Mixed = Good Int | Picked

fn mixed(n: Int) [] -> Good Int | Picked {
    //~ error[type-union:ambiguous-arm]
    return n
}

fn by_tag(n: Int) [] -> Good Int | Picked {
    return Lost(n)
}

fn by_qualifier(n: Int) [] -> Good Int | Picked {
    return good(n)
}
