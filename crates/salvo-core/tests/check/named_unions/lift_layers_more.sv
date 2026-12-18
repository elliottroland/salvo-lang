// [union-lift-nested] A narrowed arm with a payload lifts whole where the payload has no arm of its
// own; a union the target takes arm by arm is not lifted; a generic tuple of narrowed arms reads
// their payloads.

//--- a_narrowed_payload_arm_lifts_whole
type Json = Num Int | Text Str | Null

fn f(j: Json) -> Ok Json | Err Str
=> !j {
    if j is Num {
        return j
    }
    return Err "no"
}

//--- a_union_the_target_takes_arm_by_arm_is_not_lifted
struct A { x: Int }
struct B { y: Int }
type J = A | B
type K = A | B | Ok J

fn f(j: J) -> Bool
=> !j {
    let k: K = j
    return k is A
}

//--- a_generic_tuple_of_narrowed_arms
fn both<T, L>(a: Result<T, L>, b: Result<T, L>) -> Result<(T, T), L>
=> !a, !b {
    if a is Ok a_ok {
        if b is Ok b_ok {
            return Ok((a_ok, b_ok))
        }
        return b
    }
    return a
}

//--- a_narrowed_tag_into_a_union_with_its_tag_takes_that_arm
// The `Err` arm carries the value's tag, so the value enters it, and its payload does not fit.
fn nested(r: Result<Int, Str>) -> Result<Result<Int, Str>, Int>
=> !r {
    if r is Err {
        //~ error[fn-syntax:return-mismatch]
        //~ error[type-union:no-arm]
        return r
    }
    return Err 0
}
