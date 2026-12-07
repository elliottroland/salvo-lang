// [union-row] [free-union] A union's row parameter binds zero, one, or two or more
// types (NAMED_UNIONS.md 6.1, Q9). The tags are `Done` and `Fail` here: `Ok` and `Err`
// are still the provenance qualifiers until std's `Result` lands.

//--- a_row_binds_zero_one_or_many_types
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn none() [] -> Outcome<Int> {
    return Done 1
}

fn one() [] -> Outcome<Int, ParseError> {
    return Fail(ParseError { at: 1 })
}

fn many(n: Int) [] -> Outcome<Int, ParseError | HttpError> {
    if n > 1 {
        return Fail(HttpError { code: n })
    }
    return Done n
}

//--- zero_types_leave_the_row_arm_out
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn none() [] -> Outcome<Int> {
    let r: Outcome<Int> = Done 1
    //~ type[Outcome.Done Int]
    type?(r)
    return r
}

fn no_fail() [] -> Outcome<Int> {
    //~ error[fn-syntax:return-mismatch]
    return Fail(ParseError { at: 1 })
}

fn no_test(r: Outcome<Int>) [] -> Bool => r {
    //~ error[is-union:no-arm-matches]
    return r is Fail
}

//--- a_pick_on_zero_types_removes_nothing
type Outcome<T, ...E> = Done T | ?Fail ...E

fn pick(r: Outcome<Int>) [] -> Int => r {
    //~ warning[arm-marked:dead]
    return r ?: 0
}

fn other_side(r: Outcome<Int>) [] -> Int => r {
    //~ warning[arm-marked:dead]
    //~ error[arm-marked:dead-join]
    return r ?: "none"
}

fn live(r: Outcome<Int, Str>) [] -> Int => r {
    return r ?: 0
}

// With two arms left the value is no one arm's payload: nothing to remove is the error.
type Two<T, ...E> = First T | Second Str | ?Fail ...E

fn two_left(r: Two<Int>) [] -> Int => r {
    //~ error[arm-marked:none]
    return r ?: 0
}

//--- a_row_may_be_left_out_but_not_a_plain_argument
type Outcome<T, ...E> = Done T | ?Fail ...E
type Pair<A, B> = Left A | Right B

//~ error[qual-value-arg:type-arg-count]
fn bad(p: Pair<Int>) [] -> Int => p { return 1 }

fn fine(r: Outcome<Int>) [] -> Int => r { return 1 }

//~ error[qual-value-arg:type-arg-count]
fn too_many(r: Outcome<Int, Str, Str>) [] -> Int => r { return 1 }

//--- a_one_member_set_is_the_member
struct ParseError { at: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn takes(r: Outcome<Int, ParseError>) [] -> Int => !r { return 1 }

fn passes(r: Outcome<Int, ParseError | ParseError>) [] -> Int => !r {
    return takes(r)
}

//--- one_type_of_any_kind_is_a_row_of_one
struct Timeout { ms: Int }
type Code = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

fn text() [] -> Outcome<Int, Str> {
    return Fail("late")
}

fn number() [] -> Outcome<Int, Int> {
    return Fail(7)
}

fn maybe() [] -> Outcome<Int, Timeout?> {
    return Fail(None)
}

fn wrapped() [] -> Outcome<Int, Code> {
    return Fail(Num 3)
}

//--- members_of_two_or_more_are_named_types
struct Circle { r: Int }
type Shape = Circle | Square Int
struct Timeout { ms: Int }
struct Box<T> { v: T }
type Id = Int
type Code = Num Int
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ error[free-union:member]
fn int_member(r: Outcome<Int, Int | Timeout>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn str_member(r: Outcome<Int, Str | Timeout>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn alias_member(r: Outcome<Int, Id | Timeout>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn option_member(r: Outcome<Int, Timeout? | Circle>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn literal_member(r: Outcome<Int, "a" | Timeout>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn none_member(r: Outcome<Int, Timeout | None>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn container_member(r: Outcome<Int, List<Int> | Timeout>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn tuple_member(r: Outcome<Int, (Int, Int) | Timeout>) [] -> Int => r { return 1 }
//~ error[free-union:member]
fn variable_member<T>(r: Outcome<Int, T | Timeout>) [] -> Int => r { return 1 }

// A struct, a named union, a one-arm named union and a generic instance are members.
fn good_members(r: Outcome<Int, Shape | Timeout | Code | Box<Int>>) [] -> Int => r { return 1 }

//--- two_members_the_backends_cannot_tell_apart
struct Box<T> { v: T }
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ error[free-union:erasure]
fn boxes(r: Outcome<Int, Box<Int> | Box<Str>>) [] -> Int => r { return 1 }

//--- a_member_that_is_an_arm_of_another_member
struct Circle { r: Int }
struct Dot { x: Int }
type Shape = Circle | Square Int
type Drawing = Shape | Line Int
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ error[free-union:overlap]
fn arm(r: Outcome<Int, Circle | Shape>) [] -> Int => r { return 1 }
// Through a member that is an arm of another member.
//~ error[free-union:overlap]
fn deep(r: Outcome<Int, Circle | Drawing>) [] -> Int => r { return 1 }
// Two unions that share an arm are disjoint: the arm is in both.
type Apple = Dot | Xa Int
type Pear = Dot | Yb Int
fn shared(r: Outcome<Int, Apple | Pear>) [] -> Int => r { return 1 }

//--- a_qualified_set_is_a_subset_and_one_type
type Number = Int | Long | Double
type Outcome<T, ...E> = Done T | ?Fail ...E

fn subset(r: Outcome<Int, Number.Int | Number.Long>) [] -> Int => r { return 1 }

//--- a_named_union_whose_arms_a_set_holds_is_still_a_free_union_unqualified
struct Circle { r: Int }
struct Square { s: Int }
type Shape = Circle | Square
type Outcome<T, ...E> = Done T | ?Fail ...E

fn free(r: Outcome<Int, Circle | Square>) [] -> Int => r {
    //~ type[Outcome<Int, Circle | Square>]
    type?(r)
    return 1
}

fn named(r: Outcome<Int, Shape>) [] -> Int => r {
    //~ type[Outcome<Int, Shape>]
    type?(r)
    return 1
}

//--- a_row_argument_belongs_to_a_row
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

//~ error[union-row:argument]
fn list_row(xs: List<...Timeout>) [] -> Int => xs { return 1 }

//~ error[union-row:argument]
fn plain_position<T, ...E>(r: Outcome<...E, Int>) [] -> Int => r { return 1 }

//~ error[union-row:tag-position]
fn tag_over_row<...E>(x: Fail ...E) [] -> Int => x { return 1 }

//~ error[union-row:not-a-union]
type Wrapper<T, ...E> = List<T>

//--- a_row_variable_is_a_row_argument
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E

fn same<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E> => !r {
    return r
}

//~ error[name-resolve:unknown-type]
fn undeclared(r: Outcome<Int, ...Z>) [] -> Int => r {
    return 1
}

//--- a_row_arm_is_written_with_a_tag
struct Timeout { ms: Int }
//~ error[union-decl:untagged-variable]
type Bare<...E> = ...E | Empty

type Bag<...E> = Item ...E | Empty

fn items(b: Bag<Timeout>) [] -> Int => b {
    //~ type[Bag<Timeout>]
    type?(b)
    return 1
}

//--- a_row_nests_in_another_declarations_payload
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E
type Box<...E> = Kept Outcome<Int, ...E> | Empty

fn nested(b: Box<ParseError | HttpError>) [] -> Int => b {
    //~ type[Box<HttpError | ParseError>]
    type?(b)
    return 1
}

fn zero(b: Box<>) [] -> Int => b {
    return 1
}

//--- an_empty_throw_is_an_error
// A function that throws nothing declares no `Throw`.
import std.throw.Throw

//~ error[name-resolve:effect-type-arg-count]
fn quiet() [Throw<>] -> Int {
    return 1
}

//--- a_row_is_no_type_of_a_value
struct A { n: Int }
type Outcome<T, ...E> = Done T | ?Fail ...E
//~ error[union-row:bare]
type Bag<...E> = Item E | Empty

//~ error[union-row:bare]
fn value<...E>(x: E) [] -> Int => x { return 1 }

//~ error[union-row:bare]
fn result<T, ...E>(r: Outcome<T, ...E>) [] -> E => !r {
    //~ warning[assert-fn:todo]
    return todo!()
}

effect Raise<...M> {
    //~ error[union-row:bare]
    fn raise(m: M) -> None => m
}

// Narrowing to the row arm keeps the union's subset: no value of the row is made.
fn arm<T, ...E>(r: Outcome<T, ...E>) [] -> Int => r {
    if r is Fail {
        return 2
    }
    return 1
}
