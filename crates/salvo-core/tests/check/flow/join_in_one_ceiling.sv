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
