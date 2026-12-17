// [union-subset] [union-unwrap] A written subset of a named union, and the one-arm subset:
// `Number.Int` is a subset of one arm, written or reached by narrowing. It is its payload
// where a payload is wanted, and a `when` over a subset lists only the subset's arms.

//--- a_one_arm_subset_is_written_with_its_ceiling
type Number = Int | Long | Double

fn bump(n: Number.Int) -> Int {
    //~ type[Number.Int]
    type?(n)
    //~ error[union-arm-reading:payload-read]
    return n + 1
}

fn lifted() -> Int {
    return bump(3)
}

fn from_a_narrowing(n: Number) -> Int {
    if n is Int {
        return bump(n)
    }
    return 0
}

//--- a_one_arm_subset_is_a_field_a_local_and_a_result
type Number = Int | Long | Double

struct Holder {
    n: Number.Long
}

fn make() -> Number.Long {
    return 4L
}

fn read(h: Holder) -> Long {
    let local: Number.Long = make()
    //~ error[union-arm-reading:payload-read]
    //~ error[union-arm-reading:payload-read]
    return h.n + local
}

//--- a_one_arm_subset_is_not_a_whole_ceiling
type Number = Int | Long | Double

fn takes_number(n: Number) -> Int {
    return 1
}

fn takes_double(d: Double) -> Int {
    return 2
}

fn wide(n: Number.Int) -> Int {
    return takes_number(n)
}

fn narrow(n: Number.Int) -> Int {
    //~ error[call-resolve:no-overload]
    return takes_double(n)
}

//--- a_lone_arm_of_a_generic_union_is_a_subset_of_it
type Either<A, B> = Left A | Right B

fn to_number(e: Either<Int, Str>) -> Int {
    if e is Left {
        let x: Either.Left Int = e
        //~ error[union-arm-reading:payload-read]
        return x + 1
    }
    return 0
}

//--- a_when_over_a_declared_subset_needs_only_its_arms
type Number = Int | Long | Double

fn read(x: Int | Long) -> Str {
    return when x {
        is Int { "int" }
        is Long { "long" }
    }
}

fn missing(x: Int | Long) -> Str {
    //~ error[when-exhaustive:missing-arms]
    return when x {
        is Int { "int" }
    }
}

fn passes(x: Int | Long) -> Str {
    return read(x)
}

fn whole_is_refused(n: Number) -> Str {
    //~ error[call-resolve:no-overload]
    return read(n)
}

//--- a_subset_with_a_tagged_arm_keeps_the_ceiling_in_its_name
type Verdict = Good Int | Bad Str | Unsure Bool

fn names(v: Good Int | Bad Str) -> Str {
    //~ type[Verdict.(Good Int | Bad Str)]
    type?(v)
    return when v {
        is Good n { "good ${n}" }
        is Bad s { "bad ${s}" }
    }
}

fn one(v: Verdict.Unsure Bool) -> None {
    //~ type[Verdict.Unsure Bool]
    type?(v)
}

//--- a_tagged_arm_named_through_its_union_is_an_arm_of_a_set
// `Shape.Square` names the arm `Square Int` the union declares, in a written set as alone; a set
// naming it holds that arm (it once lowered to an unknown arm without a diagnostic).
struct Circle { r: Int }
type Shape = Circle | Square Int | Dot

fn pair(s: Shape.Circle | Shape.Square) [] -> Int => s {
    //~ type[Shape.(Circle | Square Int)]
    type?(s)
    return 1
}

fn with_unit(s: Shape.Square | Shape.Dot) [] -> Int => s {
    //~ type[Shape.(Square Int | Dot)]
    type?(s)
    return 1
}

fn widen(s: Shape) [] -> Int => s {
    //~ error[call-resolve:no-overload]
    return pair(s)
}

fn from_a_part(s: Shape.Circle | Shape.Square) [] -> Shape => !s {
    return s
}

//--- a_set_beside_the_union_that_holds_its_part_is_no_union
// [union-set] `Big` holds `Shape`, so `Shape.Circle` is already inside it: no union has these
// arms.
struct Circle { r: Int }
struct Square { s: Int }
type Shape = Circle | Square
type Big = Shape | Words Str

//~ error[union-set:none]
fn bare(x: Big | Circle) [] -> Int => x { return 1 }

fn the_union_alone(x: Big) [] -> Int => x { return 1 }
