// [union-join] A join with no expected type that no union holds is refused (N17b-3 S4c, Q55).

//--- values_told_apart_by_a_claim_join_in_no_union
fn a(c: Bool, x: NonEmpty List<Int>, y: List<Int>) [] -> None {
    //~ error[union-join:none]
    let _z = if c { x } else { y }
}

//--- a_declared_union_holds_the_join
type Number = Int | Long

fn b(c: Bool) [] -> Int {
    let _n = if c { 1 } else { 2L }
    //~ type[Number.(Int | Long)]
    type?(_n)
    return 0
}
