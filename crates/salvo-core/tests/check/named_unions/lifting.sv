// [union-lift] [union-arm-entry] A value that is no union lifts into the most
// specific arm of the union that takes it where the position names the type
// (a `let`, a return, a field). Several equally specific arms need the tag.

//--- a_value_lifts_into_the_arm_that_takes_it
struct Circle { r: Int }
struct Square { s: Int }
type Shape = Circle | Square

fn area(s: Shape) -> Int {
    return when s {
        is Circle s_circle { s_circle.r * s_circle.r }
        is Square s_square { s_square.s * s_square.s }
    }
}

fn lifts() -> Int {
    let n: Number = 3
    //~ type[Number]
    type?(n)
    let d: Number = 2.5
    let c: Shape = Circle { r: 2 }
    return area(c) + area(Square { s: 1 }) + (if n is Int { 1 } else { 0 }) + (if d is Double { 1 } else { 0 })
}

//--- a_return_and_a_field_lift_too
struct Circle { r: Int }
struct Square { s: Int }
type Shape = Circle | Square

struct Holder { shape: Shape }

fn make(r: Int) -> Shape {
    return Circle { r: r }
}

fn hold(r: Int) -> Holder {
    return Holder { shape: Square { s: r } }
}

//--- an_arm_of_a_tagged_union_is_chosen_by_its_tag
type Outcome<T, E> = Done T | Failed E

fn fine() -> Outcome<Int, Str> {
    return Done 3
}

fn broken() -> Outcome<Int, Str> {
    return Failed "no"
}

//--- two_tagged_arms_taking_a_bare_value_ask_for_the_tag
// [union-lift] A bare `Int` fits both `Done Int` and `Failed Int`: the tag says which.
type Outcome<T, E> = Done T | Failed E

fn bare() -> Int {
    //~ error[type-union:ambiguous-arm]
    let _r: Outcome<Int, Int> = 3
    return 1
}

fn written() -> Int {
    let _r: Outcome<Int, Int> = Done 3
    let _s: Outcome<Int, Int> = Failed 3
    return 1
}

//--- a_value_no_arm_takes
type Verdict = Good Int | Bad Int

fn nothing() -> Int {
    //~ error[type-union:no-arm]
    //~ error[var-let-infer:annotation-mismatch]
    let _v: Verdict = "x"
    return 1
}
