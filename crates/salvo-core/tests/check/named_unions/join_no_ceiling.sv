// [union-join] A join with no expected type that no union holds is refused (N17b-3 S4c, Q55).

//--- values_told_apart_by_a_claim_join_without_it
fn a(c: Bool, x: NonEmpty List<Int>, y: List<Int>) [] -> None {
    let _z = if c { x } else { y }
    //~ type[List<Int>]
    type?(_z)
}

//--- a_declared_union_holds_the_join
type Number = Int | Long

fn b(c: Bool) [] -> Int {
    let _n = if c { 1 } else { 2L }
    //~ type[Number.(Int | Long)]
    type?(_n)
    return 0
}
