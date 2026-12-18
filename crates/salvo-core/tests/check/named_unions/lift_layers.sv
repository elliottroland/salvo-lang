// [union-lift-nested] A value of a named union, or a subset of one, enters the one tagged arm
// whose payload is that union; two such arms are the ambiguity the tag resolves. A join of tag
// applications is rebuilt with the bare tag lifted into the union its arm holds.

//--- a_named_union_value_enters_the_arm_that_holds_it
type Json = Num Int | Text Str | Null
type JsonError = Empty | UnexpectedEnd

fn whole(j: Json) -> Ok Json | Err JsonError
=> !j {
    return j
}

fn narrowed(j: Json) -> Ok Json | Err JsonError
=> !j {
    if j is Null j_null {
        return j_null
    }
    return Ok j
}

fn bound(j: Json) -> Int
=> !j {
    let r: Ok Json | Err JsonError = j
    return when r {
        is Ok { 1 }
        is Err { 2 }
    }
}

//--- two_arms_holding_the_union_are_ambiguous
type Json = Num Int | Text Str | Null

fn both(j: Json) -> Ok Json | Err Json
=> !j {
    //~ error[type-union:ambiguous-arm]
    return j
}

//--- a_join_of_tag_applications_lifts_the_bare_tag
type JsonError = Empty | UnexpectedEnd

fn pick(c: Bool) -> Ok Int | Err JsonError {
    return if c { Ok 1 } else { Err Empty }
}

//--- a_tuple_of_narrowed_arms_reads_their_payloads
fn both(a: Result<Int, Str>, b: Result<Int, Str>) -> Result<(Int, Int), Str>
=> !a, !b {
    if a is Ok a_ok {
        if b is Ok b_ok {
            return Ok((a_ok, b_ok))
        }
    }
    return Err "no"
}
