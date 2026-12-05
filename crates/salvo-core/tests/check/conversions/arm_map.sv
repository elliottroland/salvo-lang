// [ir-coerce] [union-arm-entry] Which arm a value enters: its most specific
// accepting arm. A re-wrap across tags and a narrowed claim check clean (the
// run data and the IR goldens show the arms they enter); several accepting
// arms with none the most specific, and no accepting arm, are refused.

//--- a_rewrap_across_tags
fn y_of(b: Bool) [] -> Ok Int | Str {
    if b { return ok(1) }
    return "s"
}

fn take(x: Err Int | Ok Int) [] -> Int { return 1 }

fn read() [] -> Ok Int | Err Int { return ok(1) }

fn rewrap() [] -> None {
    let _x: Err Int | Ok Int | Str = y_of(true)
    //~ type[Err Int | Ok Int | Str]
    type?(_x)
    let _y = take(read())
}

//--- the_most_specific_arm
fn claim(s: Str) [] -> None {
    if s is NonEmpty {
        let _u: NonEmpty Str | Str = s
        let _w: Int | NonEmpty Str | Str = _u
    }
}

//--- no_arm_is_the_most_specific
qualifier P for Str
qualifier Q for Str

fn both(s: P Q Str) [] -> None {
    //~ error[union-arm-entry:several]
    let _u: P Str | Q Str = s
}

fn both_in_a_union(s: P Q Str | Int) [] -> None {
    //~ error[union-arm-entry:several]
    let _u: P Str | Q Str | Int = s
}

fn one_is(s: P Q Str) [] -> None {
    let _u: P Str | P Q Str | Q Str = s
}

//--- no_arm_accepts
fn bare(n: Int) [] -> None {
    //~ error[type-union:no-arm]
    //~ error[var-let-infer:annotation-mismatch]
    let _u: Str | Bool = n
}

fn an_arm(n: Int | Str) [] -> None {
    //~ error[var-let-infer:annotation-mismatch]
    let _u: Str | Bool = n
}

type StrOrBool = Str | Bool
type IntOrStr = Int | Str

//--- an_unknown_arm_takes_the_rest
// [type-unknown-lenient] An arm nothing could type: one mistake, one
// diagnostic.
fn unknown(s: Str | Int) [] -> None {
    //~ error[name-resolve:unknown-type]
    let _u: Int | Bogus = s
}

type StrOrInt = Str | Int

//--- one_runtime_arm_into_two
// [type-literal] `Other Str` shares the literals' runtime arm in `"a" |
// Other Str` but has one of its own in `"a" | Other Str | Ok Str`: a value
// does not say which arm it enters.
fn src(b: Bool) [] -> "a" | Other Str {
    if b { return "a" }
    return other("zzz")
}

fn split() [] -> None {
    //~ error[union-arm-entry:split]
    let _u: "a" | Other Str | Ok Str = src(true)
}
