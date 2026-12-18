// [union-ceiling] [union-set] A written set resolves to the declared union that
// holds it: unique gives a subset of that union; none, several and a mix of
// unions are errors that say what to write. A lone type never names a ceiling,
// a set of tagged arms finds its ceiling the same way (inferring a generic
// union's arguments from the payloads), and a partial tagged set leaves the
// arguments its payloads do not fix to a `let`'s initializer.

//--- a_unique_ceiling
type Number = Int | Long | Double

fn take(n: Int | Long) -> Int {
    return 1
}

fn a_subset_takes_its_arms(x: Int) -> Int {
    return take(x)
}

//--- no_union_holds_the_set
struct P {
    n: Int
}
struct Q {
    n: Int
}
type Shape = P | Q | Str

//~ error[union-set:none]
fn nobody(x: P | Bool) -> Int {
    return 1
}

//--- several_unions_hold_the_set
struct Circle {
    r: Int
}
struct Square {
    side: Int
}
struct Tri {
    base: Int
}
type Round = Circle | Square | Tri
type Flat = Circle | Square

//~ error[union-set:ambiguous]
fn which(s: Circle | Square) -> Int {
    return 1
}

//--- qualifying_one_arm_names_the_ceiling
struct Circle {
    r: Int
}
struct Square {
    side: Int
}
struct Tri {
    base: Int
}
type Round = Circle | Square | Tri
type Flat = Circle | Square

fn round_one(s: Round.(Circle | Square)) -> Int {
    return 1
}

fn flat_one(s: Flat.(Circle | Square)) -> Int {
    return 2
}

fn qualifying_both_arms_of_one_union(s: Round.Circle | Round.Square) -> Int {
    return 3
}

//--- arms_qualified_with_different_unions
struct Circle {
    r: Int
}
struct Square {
    side: Int
}
struct Tri {
    base: Int
}
type Round = Circle | Square | Tri
type Flat = Circle | Square

//~ error[union-set:mixed-qualifiers]
fn mixed(s: Round.Circle | Flat.Square) -> Int {
    return 1
}

//--- a_lone_type_names_no_ceiling
type Number = Int | Long | Double

fn plain(x: Int) -> Int {
    return x
}

fn main() [use] {
    use StdConsole()
    println(plain(3))
}

//--- a_set_of_tagged_arms_finds_its_ceiling
type Verdict = Good Int | Bad Str | Unsure Bool

fn two(v: Good Int | Bad Str) -> Int {
    return 1
}

//--- a_generic_union_is_inferred_from_the_payloads
type Either<A, B> = Left A | Right B

fn whole(e: Left Int | Right Str) -> Int {
    return 1
}

fn written_with_its_arguments(e: Either<Int, Str>) -> Int {
    return whole(e)
}

//--- a_payload_pair_that_fixes_one_argument_two_ways
type Either<A, B> = Left A | Right B
type Pair<T> = First T | Second T | Third Str

//~ error[union-set:none]
fn nobody(e: Left Int | First Int) -> Int {
    return 1
}

fn one_argument_inferred_twice_over(p: First Int | Second Int) -> Int {
    return 1
}

//--- arguments_the_payloads_do_not_fix_are_errors_where_nothing_can_infer_them
type Tri<A, B, C> = X A | Y B | Z C

// Where a subset is written, every argument of its union is written or declared (`subset_arguments.sv`).
//~ error[union-subset:open-argument]
fn a_parameter(t: X Int | Y Str) -> Int {
    return 1
}

//~ error[union-subset:open-argument]
fn a_return() -> X Int | Y Str {
    return X 3
}

struct Holder {
    //~ error[union-subset:open-argument]
    t: X Int | Y Str
}

fn a_let_with_nothing_to_infer_from() -> None {
    //~ error[union-set:cannot-infer]
    let _t: X Int | Y Str = X 3
}

//--- a_lone_qualified_tag_of_a_generic_union_is_a_partial_set
type Either<A, B> = Left A | Right B

//~ error[union-subset:open-argument]
fn a_parameter(e: Either.Left Int) -> Int {
    return 1
}

//~ error[union-subset:open-argument]
fn a_return() -> Either.Left Int {
    return Either.Left 3
}

struct Holder {
    //~ error[union-subset:open-argument]
    e: Either.Left Int
}

//~ error[union-subset:open-argument]
type Alias = Either.Left Int

// In a `let` the other argument is the initializer's to give: a subset of the same union (a
// narrowing, here) fills it, and a constructor has no other argument to give.
fn a_let_takes_the_other_argument_from_a_subset(e: Either<Int, Str>) -> None {
    if e is Left {
        let _x: Either.Left Int = e
    }
}

fn a_let_with_a_constructor_has_nothing_to_infer_from() -> None {
    //~ error[union-set:cannot-infer]
    let _e: Either.Left Int = Either.Left 3
}

//--- a_set_of_tags_of_two_unions_is_held_by_neither
// [union-set] A tag exists only as an arm of a declared union: payload-less tags of two unions are no set.
type Code = Gone | Slow Int
type Fault = Bad2 | Worse Int

//~ error[union-set:none]
fn mixed_unit_and_payload(r: Gone | Worse Int) [] -> Int => r { return 1 }

//~ error[union-set:none]
fn mixed_units(r: Gone | Bad2) [] -> Int => r { return 1 }

fn one_union(r: Gone | Slow Int) [] -> Int => r { return 1 }
