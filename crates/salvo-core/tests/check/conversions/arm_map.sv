// [ir-coerce] [union-arm-entry] Which arm a value enters: its most specific
// accepting arm. A re-wrap across tags and a narrowed claim check clean (the
// run data and the IR goldens show the arms they enter); several accepting
// arms with none the most specific, and no accepting arm, are refused.

//--- a_rewrap_across_tags
type Answer = Yes Int | Other Str
type Swapped = Other Str | Yes Int

fn y_of(b: Bool) [] -> Answer {
    if b { return 1 }
    return "s"
}

fn take(x: Result<Int, Int>) [] -> Int { return 1 }

fn read() [] -> Result<Int, Int> { return Ok(1) }

fn rewrap() [] -> None {
    let _x: Swapped = y_of(true)
    //~ type[Swapped]
    type?(_x)
    let _y = take(read())
}

//--- a_rewrap_across_ceilings_pairs_the_arms_by_tag
// [union-convert] Two named unions of the same arms in another order: each arm enters the arm of
// its tag, whatever the arms' types and positions.
type Fst2 = Fst Int | Snd Int
type Snd2 = Snd Int | Fst Int

fn conv(a: Fst2) [] -> Snd2 => !a {
    let b: Snd2 = a
    //~ type[Snd2]
    type?(b)
    return b
}

//--- a_claim_pair_is_told_apart_by_its_tags
// [union-decl] Arms that differ only by a claim are tagged: the tag says which arm a value is in.
type Text = Full NonEmpty Str | Plain Str
type Either = Left Str | Right Str
type IntOrText = Int | Text

fn claim(s: Str) [] -> None => !s {
    if s is NonEmpty {
        let _u: Text = Full s
        let _w: Int | Text = _u
    }
    let _v: Text = Plain s
    let _e: Either = Right s
}

//--- a_value_with_both_claims_asks_for_the_tag
qualifier P for Str
qualifier Q for Str
type Which = Pp P Str | Qq Q Str

fn both(s: P Q Str) [] -> None {
    //~ error[type-union:ambiguous-arm]
    let _u: Which = s
}

fn tagged(s: P Str, t: Q Str) [] -> None => !s, !t {
    let _u: Which = Pp s
    let _v: Which = Qq t
}

//--- no_arm_accepts
fn bare(n: Int) [] -> None {
    //~ error[type-union:no-arm]
    //~ error[var-let-infer:annotation-mismatch]
    let _u: Str | Bool = n
}

fn an_arm(n: Int | Str) [] -> None {
    //~ error[union-arm-entry:no-arm]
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

//--- the_open_arm_shares_the_literals_runtime_arm
// [type-literal] [literal-other] The open arm `Other Str` shares the literals'
// runtime arm in `"a" | Other Str` and in `"a" | Other Str | Valid Str`, where
// the tagged `Valid Str` has one of its own: a value of the first enters the
// second's literal arm, classified there by value.
type Open = "a" | Other Str
type Wider = "a" | Other Str | Valid Str

fn src(b: Bool) [] -> Open {
    if b { return "a" }
    return Other "zzz"
}

fn widen() [] -> None {
    let _u: Wider = src(true)
}
