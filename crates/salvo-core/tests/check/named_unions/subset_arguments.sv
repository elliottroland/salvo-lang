// [union-subset-arguments] Where a subset of a generic union is written, every type argument and
// root of the union is known: written before the arms (`Result<Int, Str>.Ok`), fixed by the
// payloads written after the tags, or a generic the declaration declares. A parameter, result
// or field that leaves one open is refused; a `let` infers it from its initializer.

//--- arguments_on_the_union
fn one_arm(x: Result<Int, Str>.Ok) [] -> None {}
fn one_arm_with_payload(x: Result<Int, Str>.Ok Int) [] -> None {}
fn several_arms(x: Result<Int, Str>.(Ok | Err)) [] -> None {}
fn several_arms_with_payloads(x: Result<Int, Str>.(Ok Int | Err Str)) [] -> None {}
fn the_whole_union(x: Result<Int, Str>.*) [] -> None {}
fn in_a_container(xs: List<Result<Int, Str>.Ok>) [] -> None {}
fn optional(x: Result<Int, Str>.Ok?) [] -> None {}

struct Holder { held: Result<Int, Str>.Err }

fn a_result() [] -> Result<Int, Str>.Ok {
    return Ok(1)
}

//--- a_union_of_three_arguments
type R<T, E, C> = Ok T | Err E | Other C

fn two_arms(x: R<Int, Str, Bool>.(Ok | Err)) [] -> None {}
fn one_arm(x: R<Int, Str, Bool>.Other) [] -> None {}
fn whole(x: R<Int, Str, Bool>.*) [] -> None {}

//--- a_generic_the_function_declares
type R<T, E, C> = Ok T | Err E | Other C

fn declared<C>(x: R<Int, Str, C>.(Ok | Err)) [] -> None {}
fn declared_for_one_arm<E>(x: Result<Int, E>.Ok) [] -> None {}
fn every_argument<T, E>(x: Result<T, E>.Err) [] -> None {}

struct Wrapper<E> { held: Result<Int, E>.Ok }

//--- a_row_the_function_declares
fn declared_row<...E>(x: Result<Int, ...E>.Ok) [] -> None {}

//--- an_open_argument_is_refused
type R<T, E, C> = Ok T | Err E | Other C

//~ error[union-subset:open-argument]
fn a_parameter(x: Result.Ok Int) [] -> None {}

//~ error[union-subset:open-argument]
fn the_other_argument(x: Result.Err Str) [] -> None {}

//~ error[union-subset:open-argument]
fn several_arms(x: R.(Ok Int | Err Str)) [] -> None {}

//~ error[union-subset:open-argument]
fn no_payload(x: Result.Ok) [] -> None {}

//~ error[union-subset:open-argument]
fn a_result() [] -> Result.Ok Int {
    return Ok(1)
}

struct Holder {
    //~ error[union-subset:open-argument]
    held: Result.Err Str
}

//~ error[union-subset:open-argument]
fn in_a_container(xs: List<Result.Ok Int>) [] -> None {}

//--- a_let_takes_the_arguments_from_its_initializer
fn read(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn inferred_from_a_narrowing(n: Int) [] -> Int {
    let r = read(n)
    let v: Result<Int, Str>.Ok Int = r ?: return 0
    return v
}

// [pick-kept-binder] A pick keeps the arm's payload, which holds no other argument: the subset
// written over it must say them.
fn not_inferred_from_a_pick(n: Int) [] -> None {
    let r = read(n)
    //~ error[union-set:cannot-infer]
    let _v: Result.Ok Int = r ?: return
}

fn inferred_from_a_narrowed_name(r: Result<Int, Str>) [] -> None {
    if r is Ok {
        let _v: Result.Ok = r
    }
}

fn written_in_full(r: Result<Int, Str>) [] -> None {
    if r is Ok {
        let _v: Result<Int, Str>.Ok = r
    }
}

//--- a_let_with_nothing_to_infer_from_is_refused
fn nothing() [] -> None {
    //~ error[union-set:cannot-infer]
    let _v: Result.Ok Int = Ok(1)
}

//--- roots_on_the_union
type Text(l) = Plain (Str in l) | Full Str

fn one_arm(xs: List<Str>, t: Text(xs).Plain) [] -> None {}
fn the_whole_union(xs: List<Str>, t: Text(xs).*) [] -> None {}

//--- an_arm_the_union_does_not_declare
//~ error[union-subset:no-tag]
fn no_such_arm(x: Result<Int, Str>.Nope) [] -> None {}

//--- a_payload_that_is_not_the_declared_one
//~ error[union-subset:payload]
fn wrong_payload(x: Result<Int, Str>.Ok Str) [] -> None {}

//--- a_type_that_is_no_union
struct S { n: Int }

//~ error[union-subset:not-a-union]
fn no_union(x: S<Int>.Ok) [] -> None {}

//--- a_wrong_number_of_arguments
type R<T, E, C> = Ok T | Err E | Other C

//~ error[qual-value-arg:type-arg-count]
fn too_few(x: R<Int, Str>.Ok) [] -> None {}

//--- a_claim_before_a_tag_stays_in_front_of_it
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type Pair<T> = Mut A | Mut B | Other T

fn claims(x: Pair<Int>.(Mut A | Mut B)) [] -> None {}

//--- a_union_over_a_root_in_a_field
type Text(l) = Plain (Str in l) | Full Str

struct Holder(r) { held: Text(r).Plain }

fn make(xs: List<Str>) [] -> Int { return 1 }

//--- literals_take_no_arguments
type Method = "GET" | "POST"

//~ error[union-set:group-literal-head]
fn bad(x: Method<Int>.("GET" | "POST")) [] -> None {}

//--- a_declared_row_is_inferred_at_the_call
fn takes<...E>(x: Result<Int, ...E>.Ok) [] -> None {}

fn calls(r: Result<Int, Str>) [] -> None {
    if r is Ok {
        takes(r)
    }
}

//--- a_declared_generic_is_inferred_at_the_call
type Tri<A, B, C> = X A | Y B | Z C

fn declared<C>(t: Tri<Int, Str, C>.(X | Y)) [] -> None {}

fn calls(t: Tri<Int, Str, Bool>) [] -> None {
    if t is X {
        declared(t)
    }
}

//--- an_argument_with_no_error_type_binds_the_generic_to_nothing
fn takes<E>(x: Result<Int, E>.Ok) [] -> None {}
fn whole<E>(x: Result<Int, E>) [] -> None {}

fn calls() [] -> None {
    let o: Result<Int> = Ok(1)
    takes(o)
    whole(o)
}

//--- a_claim_the_union_does_not_declare_is_refused
struct A canbe Mut { n: Int }
struct B canbe Mut { m: Int }
type Pair<T> = Mut A | Mut B | Other T

//~ error[union-set:arm-claims]
fn puts_one(x: Pair<Int>.(Mut A | Mut Other)) [] -> None {}

// An arm written by its type alone takes the declared claims.
fn declared(x: Pair<Int>.(Mut A | B)) [] -> None {}

//--- a_linear_value_in_a_container_of_subsets
linear struct Lines { name: Str }

fn close(l: Lines) [] -> None => !l {}

// A list holds linear elements, so its obligation is the list's, as for `List<Result<Lines, E>>`.
fn held<E>(xs: List<Result<Lines, E>.Ok>) [] -> List<Result<Lines, E>.Ok> => !xs {
    return xs
}

//--- a_union_imported_from_another_module
// FILE: shapes.sv
export type Either<A, B> = Left A | Right B
// FILE: main.sv
import shapes.Either

fn takes<B>(x: Either<Int, B>.Left) [] -> None {}
fn takes_two(x: Either<Int, Str>.(Left | Right)) [] -> None {}

//--- a_union_naming_its_own_arm
type Tree<T> = Leaf T | Node List<Tree.Leaf T>

//--- arms_of_one_set_name_one_union
type Either<A, B> = Left A | Right B

//~ error[union-set:mixed-qualifiers]
fn mixed(x: Result<Int, Str>.Ok | Result<Bool, Str>.Err) [] -> None {}

//~ error[union-set:mixed-qualifiers]
fn other(x: Result<Int, Str>.Ok | Either<Int, Str>.Right) [] -> None {}

fn same(x: Result<Int, Str>.Ok | Result<Int, Str>.Err) [] -> None {}

//--- a_stamp_reads_the_union_where_the_template_is_written
// The site imports the module, not the union: a stamp reads `Either<Int, Str>.Left` where the
// template is written.
// FILE: deriv.sv
export fns Counted<T> {
    fn counted(value: T) -> Int
}

export type Either<A, B> = Left A | Right B

fn one(l: Either<Int, Str>.Left) [] -> Int { return 1 }

export comptime fn counted<T is Struct>(value: T) [] -> Int => value {
    let e: Either<Int, Str> = Either.Left 1
    if e is Either.Left {
        let l: Either<Int, Str>.Left = e
        return one@deriv(l)
    }
    return 0
}
// FILE: main.sv
import deriv

struct Point : Counted<self> by deriv {
    n: Int
}
