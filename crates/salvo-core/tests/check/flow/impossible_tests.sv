// [is-impossible] [is-union] An `is` test whose subject was narrowed until no remaining arm can
// match is `is-union:no-arm-matches`, not a test that is accepted and keeps the type. A test
// that is still possible stays accepted.

type AV = S Str | Bool Bool | Null Bool

// `Bool` is a tag of `AV` and a type: tested on an `AV` the bare name is the tag
// [union-tag-type-or-tag], so the type is written with its module.

// A type test narrowed the name to its one remaining arm; a tag test of another arm cannot pass.
fn a_tag_test_after_an_if_return(v: AV) [] -> Int {
    if v is std/core/basic/Bool {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    if v is AV.Bool {
        return 2
    }
    return 0
}

// A tag test narrowed it; the same tag again, and the other arms' tags, are decided.
fn tag_tests_after_tag_tests(v: AV) [] -> Int {
    if v is AV.Bool {
        return 1
    }
    if v is AV.Null {
        return 2
    }
    //~ error[is-union:no-arm-matches]
    if v is AV.Null {
        return 3
    }
    //~ error[is-union:no-arm-matches]
    if v is AV.Bool {
        return 4
    }
    return 0
}

// A type test on a name already narrowed to one arm.
fn a_type_test_after_narrowing(v: AV) [] -> Int {
    if v is std/core/basic/Bool {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    if v is std/core/basic/Bool {
        return 2
    }
    //~ error[is-union:no-arm-matches]
    if v is Int {
        return 3
    }
    return 0
}

// `&&`, `||` and `!is` are tests too.
fn in_conditions(v: AV) [] -> Int {
    if v is std/core/basic/Bool {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    //~ error[is-union:no-arm-matches]
    if v is AV.Bool && v is AV.Null {
        return 2
    }
    //~ error[is-union:no-arm-matches]
    if v !is AV.Bool {
        return 3
    }
    return 0
}

// Inside a `when` arm the subject is narrowed to that arm.
fn in_a_when_arm(v: AV) [] -> Int {
    return when v {
        is AV.S {
            //~ error[is-union:no-arm-matches]
            if v is AV.Bool {
                return 1
            }
            if v is AV.S {
                return 2
            }
            return 3
        }
        is AV.Bool { 4 }
        is AV.Null { 5 }
    }
}

// A `while` head is a test.
fn in_a_while_head(v: AV) [] -> Int {
    if v is std/core/basic/Bool {
        return 1
    }
    //~ error[is-union:no-arm-matches]
    while v is AV.Bool {
        return 2
    }
    return 0
}

// A condition chain's test is one too.
fn in_a_condition_chain(v: AV) [] -> Int {
    if v is std/core/basic/Bool {
        return 1
    }
    return when {
        //~ error[is-union:no-arm-matches]
        v is AV.Bool { 2 }
        else { 3 }
    }
}

// Still possible: the test names an arm the name may still hold.
fn a_possible_test_stays_accepted(v: AV) [] -> Int {
    if v is AV.Bool {
        return 1
    }
    if v is std/core/basic/Bool {
        return 2
    }
    if v is AV.S {
        return 3
    }
    return 0
}

// A loop's back edge widens the subject again, so the test is possible on a later turn.
fn a_loop_back_edge_widens(v: AV, other: AV) [] -> Int {
    let x = v
    if x is std/core/basic/Bool {
        return 1
    }
    let n = 0
    while n < 3 {
        if x is AV.Bool {
            n = n + 1
        }
        x = other
        n = n + 1
    }
    return 0
}

// [option-arms] A narrowed name is tested by its own union's arms: on an `Int??` narrowed to
// `Some`, the payload's `Some` is the chain `is Some Some`. What is left is the arm `Some` holding
// `None`, which no `is None` of the name passes: the name is the arm, and its payload is reached
// by the chain or a binder.
fn a_payload_test_stays(o: Int??) [] -> Int {
    if o is Some {
        if o is Some Some {
            return 1
        }
        //~ type[Option.Some None]
        type?(o)
        //~ error[is-union:no-arm-matches]
        if o is None {
            return 2
        }
    }
    return 0
}

// Narrowed to the `Null` arm, which holds the same payload type as `Bool`: tags decide, not payloads.
fn tags_decide_not_payload_types(v: AV) [] -> Int {
    if v is AV.Null {
        if v is AV.Null {
            return 1
        }
        //~ error[is-union:no-arm-matches]
        if v is AV.Bool {
            return 2
        }
    }
    return 0
}

type Verdict<T> = Good T | Bad T

// A nested tag test on a name narrowed to the outer tag reaches the payload's arms.
fn a_nested_tag_test_stays(r: Verdict<Verdict<Int>>) [] -> Int {
    if r is Bad {
        return 0
    }
    if r is Good Bad {
        return 1
    }
    if r is Good Good {
        return 2
    }
    return 3
}

fn an_outer_tag_ruled_out(r: Verdict<Verdict<Int>>) [] -> Int {
    if r is Bad {
        return 0
    }
    //~ error[is-union:no-arm-matches]
    if r is Bad {
        return 1
    }
    return 3
}
