// [when-own-arm] [when-chain] A `when` over a name narrowed to one arm of a named union names the arms of
// the name's own union, as an `is` test does: the arm's tag is the arm, its payload's arms are the chain
// (`is Good Bad`) or a type the payload holds, and a head that names a chain reaches the arm it names.

//--- a_when_over_a_narrowed_arm_names_the_arm
type BadOrInt = Bad | Int
type R = Good BadOrInt | Fail Str

fn the_arm(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    return when r {
        is Good g {
            //~ type[BadOrInt]
            type?(g)
            when g {
                is Bad { 1 }
                is Int _ { 2 }
            }
        }
    }
}

fn a_chain_covers_the_payload(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    return when r {
        is Good Bad { 1 }
        is Good Int i {
            //~ type[Int]
            type?(i)
            i
        }
    }
}

fn a_missing_chain(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    //~ error[when-exhaustive:missing-arms]
    return when r {
        is Good Bad { 1 }
    }
}

fn the_payloads_tag_is_not_an_arm(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    //~ error[is-union:no-arm-matches]
    if r is Bad {
        return 1
    }
    //~ error[when-exhaustive:missing-arms]
    return when r {
        //~ error[when-exhaustive:dead-branch]
        is Bad { 1 }
        is Int { 2 }
    }
}

fn the_other_arm_is_gone(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    return when r {
        is Good g {
            //~ type[BadOrInt]
            type?(g)
            when g {
                is Bad { 1 }
                is Int _ { 3 }
            }
        }
        //~ error[when-exhaustive:dead-branch]
        is Fail _ { 2 }
    }
}

fn a_type_head_reaches(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    return when r {
        is Good Bad { 1 }
        is Int { 2 }
    }
}

fn a_type_test_reaches(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    if r is Int {
        return 1
    }
    return 2
}

fn the_name_stays_its_arm(r: R) [] -> Int => r {
    if r is Fail {
        return 0
    }
    return when r {
        is Good Bad {
            //~ type[R.Good]
            type?(r)
            1
        }
        is Good Int _ { 2 }
    }
}

fn the_binding_stays_its_arm(o: Int??, r: R) [] -> Int => o, r {
    if o is None || r is Fail {
        return 0
    }
    let a = when x = o {
        is Some Some _ {
            //~ type[Option.Some (Int?)]
            type?(x)
            1
        }
        is Some None { 2 }
    }
    let b = when y = r {
        is Good Bad {
            //~ type[R.Good]
            type?(y)
            1
        }
        is Good Int _ { 2 }
    }
    return a + b
}

//--- a_when_over_a_union_of_arms_reaches_into_a_payload
type BadOrInt = Bad | Int
type R = Good BadOrInt | Fail Str

fn exhaustive(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        is Good Int i { "int ${i}" }
        is Fail f { "fail ${f}" }
    }
}

fn missing_the_chain(r: R) [] -> Str => r {
    //~ error[when-exhaustive:missing-arms]
    return when r {
        is Good Bad { "bad" }
        is Fail f { "fail ${f}" }
    }
}

fn the_whole_arm_after_a_chain(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        is Good _ { "good" }
        is Fail f { "fail ${f}" }
    }
}

fn the_whole_arm_first(r: R) [] -> Str => r {
    return when r {
        is Good _ { "good" }
        //~ error[when-exhaustive:dead-branch]
        is Good Bad { "bad" }
        is Fail f { "fail ${f}" }
    }
}

fn a_chain_twice(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        //~ error[when-exhaustive:dead-branch]
        is Good Bad { "again" }
        is Good Int i { "int ${i}" }
        is Fail f { "fail ${f}" }
    }
}

fn a_type_head(r: R) [] -> Str => r {
    return when r {
        is Good Bad { "bad" }
        is Int i { "int ${i}" }
        is Fail f { "fail ${f}" }
    }
}

//--- a_when_chain_goes_as_deep_as_it_is_written
type Inner = Bad | Int
type Mid = Wrapped Inner | Other Str
type Top = Outer Mid | Plain Str

fn three_levels(t: Top) [] -> Str => t {
    return when t {
        is Outer Wrapped Bad { "ob" }
        is Outer Wrapped Int i { "oi ${i}" }
        is Outer Other s { "oo ${s}" }
        is Plain p { "p ${p}" }
    }
}

fn a_missing_leaf(t: Top) [] -> Str => t {
    //~ error[when-exhaustive:missing-arms]
    return when t {
        is Outer Wrapped Bad { "ob" }
        is Outer Other s { "oo ${s}" }
        is Plain p { "p ${p}" }
    }
}

fn the_middle_arm_whole(t: Top) [] -> Str => t {
    return when t {
        is Outer Wrapped Bad { "ob" }
        is Outer Wrapped _ { "ow" }
        is Outer Other s { "oo ${s}" }
        is Plain p { "p ${p}" }
    }
}

fn narrowed_to_one_arm(t: Top) [] -> Str => t {
    if t is Plain {
        return "p"
    }
    return when t {
        is Outer Wrapped Bad { "ob" }
        is Outer Wrapped Int i { "oi ${i}" }
        is Outer Other s { "oo ${s}" }
    }
}
