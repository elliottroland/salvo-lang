// [union-generic] A payload that is no union lifts into the union payload of the same tag
// when a value is rebuilt across ceilings (`Good Int` into `Good (Int | Str)`), and a `when`
// over a one-arm subset whose payload is a union matches the payload's arms.

//--- a_plain_payload_lifts_into_the_union_payload_of_its_tag
type IntOrStr = Int | Str
type Wide = Good IntOrStr | Bad Str
type Narrow = Good Int | Bad Str

fn widen(n: Narrow) [] -> Wide => !n {
    return n
}

//--- a_payload_that_fits_no_arm_of_the_union_payload_is_refused
type IntOrStr = Int | Str
type Wide = Good IntOrStr | Bad Str
type Narrow = Good Bool | Bad Str

fn widen(n: Narrow) [] -> Wide => !n {
    //~ error[union-convert:payload]
    return n
}

//--- a_when_over_a_one_arm_subset_holding_a_union
type IntOrStr = Int | Str
type Wide = Good IntOrStr | Bad Str

fn name(w: Wide) [] -> Int => !w {
    if w is Good w_good {
        return when w_good {
            is Int i { i }
            is Str _ { 0 }
        }
    }
    return 1
}

//--- a_when_over_a_one_arm_subset_needs_every_arm_of_its_payload
type IntOrStr = Int | Str
type Wide = Good IntOrStr | Bad Str

fn name(w: Wide) [] -> Int => !w {
    if w is Good w_good {
        //~ error[when-exhaustive:missing-arms]
        return when w_good {
            is Int i { i }
        }
    }
    return 1
}

//--- a_plain_payload_does_not_lift_into_a_union_payload_of_tagged_arms
type R = Result<Int, Str>
type W2 = Good R | Bad Str
type N = Good Int | Bad Str

fn widen(n: N) [] -> W2 => !n {
    //~ error[union-convert:payload]
    return n
}
