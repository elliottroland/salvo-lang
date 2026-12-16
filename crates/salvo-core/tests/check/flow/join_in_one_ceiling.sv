// [flow-join] The arms a flow join takes from one declared union are that union's part, not a
// structural union of their own types.

//--- a_join_of_a_sets_arms_is_a_subset_of_that_set
struct Run {}
struct Task {}
struct Stop {}
type Step = Run | Task | Stop

fn go(s: Step) [] -> Int => s {
    if s is Stop {
        return 0
    }
    //~ type[Step.(Run | Task)]
    type?(s)
    return 1
}

//--- an_elvis_join_of_a_declared_sets_arms_is_that_set
type StrOrInt = Str | Int

fn pick(n: Int) -> Str | Int | None {
    return n
}

fn elvis() [] -> None {
    let _v = pick(2) ?: "none"
    //~ type[StrOrInt]
    type?(_v)
}

//--- a_test_inside_an_arms_payload_set_splits_that_set
struct Null {}
type Number = Int | Long | Double
type Json = Str | Num Number | Null

fn num(j: Json) [] -> Int {
    when j {
        is Num j_num {
            if j_num is Int {
                //~ type[Int in j_num]
                type?(j_num)
                return 1
            }
            //~ type[Number.(Long | Double)]
            type?(j_num)
            return 2
        }
        is Str | Null { return 0 }
    }
}
