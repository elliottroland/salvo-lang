// [union-narrow] [union-unwrap] `is` narrows a set to the subset of its ceiling the check
// matches, and the other side holds the rest; a `when` over a set lists only the set's arms.
// A one-arm subset passes where its payload is wanted, by value and through a write.

//--- is_narrows_a_ceiling_to_the_arm_it_tests
type Number = Int | Long | Double

fn one(n: Number) -> Int {
    if n is Int {
        //~ type[Number.Int]
        type?(n)
        //~ error[union-arm-reading:payload-read]
        return n + 1
    }
    //~ type[Number.(Long | Double)]
    type?(n)
    return 0
}

//--- is_takes_a_set_and_its_negation_takes_the_rest
type Number = Int | Long | Double

fn several(n: Number) -> None {
    if n is Int | Long {
        //~ type[Number.(Int | Long)]
        type?(n)
    } else {
        //~ type[Number.Double]
        type?(n)
    }
    if n !is Int | Long {
        //~ type[Number.Double]
        type?(n)
    }
    if n is Number.Int | Double {
        //~ type[Number.(Int | Double)]
        type?(n)
    }
}

//--- a_narrowed_subset_is_narrowed_again
type Number = Int | Long | Double

fn again(n: Number) -> None {
    if n is Int | Long {
        if n is Int {
            //~ type[Number.Int]
            type?(n)
        } else {
            //~ type[Number.Long]
            type?(n)
        }
    }
}

//--- a_guard_that_leaves_narrows_what_follows
type Number = Int | Long | Double

fn guard(n: Number) -> Int {
    if n is Double {
        return 0
    }
    //~ type[Number.(Int | Long)]
    type?(n)
    return 1
}

//--- paths_that_narrow_to_subsets_of_one_ceiling_join_as_one_subset
type Number = Int | Long | Double

fn join(n: Number, c: Bool) -> None {
    if c {
        if n !is Int {
            return
        }
    } else {
        if n !is Long {
            return
        }
    }
    //~ type[Number.(Int | Long)]
    type?(n)
}

//--- a_check_the_set_cannot_pass_is_refused
type Number = Int | Long | Double

fn never(n: Number) -> None {
    //~ error[is-union:no-arm-matches]
    if n is Str { }
}

fn never_again(n: Number) -> None {
    if n is Int {
        //~ error[is-union:no-arm-matches]
        if n is Long { }
    }
}

//--- a_narrowed_subset_fits_what_holds_its_arms_and_nothing_else
type Number = Int | Long | Double

fn takes_double(d: Double) -> Double {
    return d
}

fn takes_il(x: Int | Long) -> Int {
    return 1
}

fn fits(n: Number) -> Int {
    if n is Int | Long {
        return takes_il(n)
    }
    //~ error[call-resolve:no-overload]
    return takes_il(n)
}

fn payload_only(n: Number) -> Double {
    if n is Int {
        //~ error[call-resolve:no-overload]
        return takes_double(n)
    }
    return 0.0
}

//--- a_when_over_a_narrowed_set_lists_the_arms_it_holds
type Number = Int | Long | Double

fn listed(n: Number) -> Int {
    if n is Int | Long {
        return when n {
            is Int { 1 }
            is Long { 2 }
        }
    }
    return 0
}

fn missing(n: Number) -> Int {
    if n is Int | Long {
        //~ error[when-exhaustive:missing-arms]
        return when n {
            is Int { 1 }
        }
    }
    return 0
}

fn no_else(n: Number) -> Int {
    if n is Int | Long {
        return when n {
            is Int { 1 }
            is Long { 2 }
            //~ error[when-union-subject:else]
            else { 3 }
        }
    }
    return 0
}

fn the_arms_narrow_too(n: Number) -> Int {
    return when n {
        is Int {
            //~ type[Number.Int]
            type?(n)
            1
        }
        is Long | Double {
            //~ type[Number.(Long | Double)]
            type?(n)
            2
        }
    }
}

//--- a_one_arm_subset_reads_as_its_payload
struct Pt {
    x: Int,
    y: Int
}
type Shape = Pt | Str | List<Int>

fn as_payload(s: Shape) -> Int {
    if s is Pt {
        let moved = s
        //~ type[Shape.Pt]
        type?(moved)
        //~ error[union-arm-reading:payload-read]
        //~ error[union-arm-reading:payload-read]
        //~ error[union-arm-reading:payload-read]
        return s.x + s.y + moved.x
    }
    if s is Str {
        //~ error[union-arm-reading:payload-read]
        //~ error[union-arm-reading:payload-read]
        return size(s) + (if s == "ab" { 1 } else { 0 })
    }
    if s is List<Int> {
        let total = 0
        //~ error[union-arm-reading:payload-read]
        for e in s {
            total += e
        }
        //~ error[union-arm-reading:payload-read]
        return total + size(s)
    }
    return 0
}

fn by_value(n: Int) -> Int {
    return n
}

fn as_argument(n: Number) -> Int {
    if n is Int {
        //~ error[union-arm-reading:payload-read]
        //~ error[union-arm-reading:payload-read]
        return by_value(n) + n
    }
    return 0
}

type Number = Int | Long | Double

//--- a_one_arm_subset_is_written_through_where_it_is_narrowed
type Number = Int | Long | Double

fn writes(n: Number) -> None {
    let x: Number = n
    if x is Int {
        //~ error[union-arm-reading:payload-read]
        x += 1
        x++
        --x
        //~ type[Number.Int]
        type?(x)
    }
    if x is Long {
        x = 5L
    }
    if x is Int | Long {
        x = 7L
    }
}

//--- a_subset_passes_where_its_whole_is_wanted_and_back_is_refused
type Number = Int | Long | Double

fn whole(n: Number) -> Int {
    return 1
}

fn passes(n: Number) -> Int {
    if n is Int {
        return whole(n)
    }
    return 0
}

fn narrows(n: Number) -> Int | Long
=> !n {
    //~ error[fn-syntax:return-mismatch]
    return n
}

//--- the_tags_of_a_set_test_the_arm_they_name
type Verdict = Good Int | Bad Str | Unsure Bool

fn tags(v: Verdict) -> Int {
    if v is Good {
        //~ type[Verdict.Good Int]
        type?(v)
        //~ error[union-arm-reading:payload-read]
        return v + 1
    }
    if v is Verdict.Bad {
        //~ type[Verdict.Bad Str]
        type?(v)
        //~ error[union-arm-reading:payload-read]
        return size(v)
    }
    //~ type[Verdict.Unsure Bool]
    type?(v)
    return 0
}

fn tag_sets(v: Verdict) -> None {
    if v is Good | Bad {
        //~ type[Verdict.(Good Int | Bad Str)]
        type?(v)
    }
}

//--- a_partial_set_takes_its_other_arguments_from_the_subset_it_narrows
type Either<A, B> = Left A | Right B

fn pick(e: Either<Int, Str>) -> Int {
    if e is Left {
        let x: Either.Left Int = e
        //~ type[Either.Left Int]
        type?(x)
        //~ error[union-arm-reading:payload-read]
        return x + 1
    }
    let r: Either.Right Str = e
    //~ error[union-arm-reading:payload-read]
    return size(r)
}
