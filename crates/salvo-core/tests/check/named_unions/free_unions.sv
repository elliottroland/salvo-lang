// [free-union] A free union is the set of members a row argument holds: its identity is
// that set, whatever order it was written in; it is never a type a program writes where a
// value is wanted, and a check on a value that holds one reaches its members
// (the named-unions design record 6.1 to 6.3). Tags are `Done` and `Fail` until std's `Result` lands.

//--- the_order_of_the_members_is_irrelevant
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn takes(r: Outcome<Int, HttpError | ParseError>) [] -> Int => !r { return 1 }

fn passes(r: Outcome<Int, ParseError | HttpError>) [] -> Int => !r {
    // The members are sorted by name, so the two spellings are one type.
    //~ type[Outcome<Int, HttpError | ParseError>]
    type?(r)
    return takes(r)
}

fn returns(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, HttpError | ParseError> => !r {
    return r
}

//--- a_free_union_is_never_a_value_a_program_writes
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

//~ error[union-set:none]
fn parameter(e: ParseError | HttpError) [] -> Int => e { return 1 }

//~ error[union-set:none]
fn result() [] -> ParseError | HttpError {
    return ParseError { at: 1 }
}

struct Holder {
    //~ error[union-set:none]
    e: ParseError | HttpError
}

fn local() [] -> Int {
    //~ error[union-set:none]
    let _e: ParseError | HttpError = ParseError { at: 1 }
    return 1
}

//~ error[union-set:none]
fn element(xs: List<ParseError | HttpError>) [] -> Int => xs {
    return 1
}

//--- a_row_argument_that_is_not_a_member_is_refused
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

//~ error[free-union:member]
fn bad(r: Outcome<Int, Int | Timeout>) [] -> Int => r { return 1 }

// An `Int` is in a free union by wrapping it in a struct or a one-arm named union.
type Count = Num Int
struct Seconds { n: Int }
fn good(r: Outcome<Int, Count | Seconds | Timeout>) [] -> Int => r { return 1 }

//--- a_value_lifts_into_the_member_it_is
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn by_member() [] -> Outcome<Int, ParseError | HttpError | Timeout> {
    return Fail(Timeout { ms: 1 })
}

fn by_a_value() [] -> Outcome<Int, ParseError | HttpError | Timeout> {
    let e = HttpError { code: 4 }
    return Fail(e)
}

fn not_a_member() [] -> Outcome<Int, ParseError | HttpError> {
    //~ error[fn-syntax:return-mismatch]
    //~ error[type-union:no-arm]
    return Fail(Timeout { ms: 1 })
}

//--- a_value_of_a_members_arm_type_lifts_through_the_member_that_has_it
type ParseError = UnexpectedEnd | InvalidValue Str
type HttpError = Gone | Late
type NetError = Late | Reset
type Outcome<T, ...E> = Done T ?| Fail ...E

fn by_a_tag() [] -> Outcome<Int, ParseError | HttpError> {
    return Fail(Gone)
}

fn by_a_tag_with_a_payload() [] -> Outcome<Int, ParseError | HttpError> {
    return Fail(InvalidValue "x")
}

fn two_members_have_it() [] -> Outcome<Int, ParseError | HttpError | NetError> {
    //~ error[union-tag-scope:ambiguous]
    return Fail(Late)
}

//--- two_members_that_share_an_arm_are_an_ambiguity_for_the_arm
struct Dot { x: Int }
type Apple = Dot | Xa Int
type Pear = Dot | Yb Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn lifted_whole() [] -> Outcome<Int, Apple | Pear> {
    let a: Apple = Dot { x: 1 }
    return Fail(a)
}

fn lifted_by_the_arm() [] -> Outcome<Int, Apple | Pear> {
    //~ error[union-arm-entry:several]
    return Fail(Dot { x: 1 })
}

//--- two_one_arm_unions_of_one_tag_and_payload_are_two_members
// [union-nominal] `Count` and `Other` are both `Num Int`, and two members all the same: a value
// lifts into the member it is, and a payload either would take is an ambiguity.
type Count = Num Int
type Other = Num Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn count(n: Int) [] -> Count {
    return Count.Num n
}

fn lifted_whole() [] -> Outcome<Int, Count | Other> {
    return Fail(count(1))
}

fn lifted_by_the_payload() [] -> Outcome<Int, Count | Other> {
    //~ error[union-arm-entry:several]
    return Fail(5)
}

fn tested(r: Outcome<Int, Count | Other>) [] -> Int => r {
    if r is Other {
        return 2
    }
    return 1
}

fn takes(c: Count) [] -> Int { return 1 }

fn other(n: Int) [] -> Other {
    return Other.Num n
}

fn an_other_is_no_count() [] -> Int {
    //~ error[call-resolve:no-overload]
    return takes(other(3))
}

fn bound_as_a_count() [] -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let _c: Count = other(3)
    return 1
}

fn returned_as_a_count() [] -> Count {
    //~ error[fn-syntax:return-mismatch]
    return other(3)
}

fn its_payload_is_a_count() [] -> Int {
    return takes(3)
}

struct Box { n: Int }

fn boxed(o: Other) [] -> Box {
    return Box { n: 1 }
}

fn a_tag_over_a_payload_that_applies_another() [] -> Int {
    return takes(Count.Num boxed(Other.Num 3).n)
}

fn takes_other(o: Other) [] -> Int { return 1 }

fn the_outer_tag_names_the_union() [] -> Int {
    //~ error[call-resolve:no-overload]
    return takes_other(Count.Num boxed(Other.Num 3).n)
}

//--- a_check_reaches_the_members_of_the_row_arm
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn which(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    if r is ParseError {
        //~ type[ParseError]
        type?(r)
        return r.at
    }
    // The other side keeps every arm: the row arm still holds the rest.
    //~ type[Outcome<Int, HttpError | ParseError>]
    type?(r)
    if r is HttpError {
        return r.code
    }
    return 0
}

fn not_a_member(r: Outcome<Int, ParseError | HttpError>) [] -> Bool => r {
    //~ error[is-union:no-arm-matches]
    return r is Timeout
}

//--- the_row_arm_itself_keeps_the_union
struct ParseError { at: Int }
struct HttpError { code: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn arm(r: Outcome<Int, ParseError | HttpError>) [] -> Int => r {
    //~ warning[var-unused:never-used]
    if r is Fail e {
        // The payload is no value of its own: the check keeps the union's subset, a projection of `r`'s arm.
        //~ type[(Outcome<Int, ParseError | HttpError>.Fail) in r]
        type?(e)
        return 1
    }
    return 0
}

//--- a_set_union_adds_to_a_row
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E
type Wrapped<...E> = Wrap Outcome<Int, ...E | Timeout> | Plain

fn timed<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Timeout> => !r {
    return r
}

fn grows(r: Outcome<Int, ParseError | HttpError>) [] -> Int => !r {
    let _t = timed(r)
    //~ type[Outcome<Int, HttpError | ParseError | Timeout>]
    type?(_t)
    return 1
}

fn already_there(r: Outcome<Int, ParseError | Timeout>) [] -> Int => !r {
    let _t = timed(r)
    //~ type[Outcome<Int, ParseError | Timeout>]
    type?(_t)
    return 1
}

fn wrapped(w: Wrapped<ParseError | HttpError>) [] -> Int => w {
    //~ type[Wrapped<HttpError | ParseError>]
    type?(w)
    return 1
}

//--- a_row_widens_between_instances
struct ParseError { at: Int }
struct HttpError { code: Int }
struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn none_to_one(r: Outcome<Int>) [] -> Outcome<Int, ParseError> => !r {
    return r
}

fn one_to_many(r: Outcome<Int, ParseError>) [] -> Outcome<Int, ParseError | HttpError> => !r {
    return r
}

fn many_to_more(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, ParseError | HttpError | Timeout> => !r {
    return r
}

fn not_a_subset(r: Outcome<Int, ParseError | HttpError>) [] -> Outcome<Int, ParseError> => !r {
    //~ error[fn-syntax:return-mismatch]
    return r
}

//--- a_set_a_row_fills_in_is_judged_where_it_is_made
struct Box<T> { v: T }
struct Circle { r: Int }
type Shape = Circle | Square Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn grow<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Box<Str>> => !r { return r }
fn grow2<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Shape> => !r { return r }
fn grow3<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Circle> => !r { return r }

fn erased() [] -> Int {
    let a: Outcome<Int, Box<Int>> = Fail(Box { v: 1 })
    //~ error[free-union:erasure]
    let _g = grow(a)
    return 1
}

fn overlap() [] -> Int {
    let b: Outcome<Int, Circle> = Done 1
    //~ error[free-union:overlap]
    let _h = grow2(b)
    return 1
}

fn not_a_member() [] -> Int {
    let c: Outcome<Int, Str> = Done 1
    //~ error[free-union:member]
    let _k = grow3(c)
    return 1
}

//--- an_arm_is_what_the_declaration_says
struct Circle { r: Int }
// `Circle` is the payload of the tag `Held`, no arm of `Boxed`: the two are disjoint.
type Boxed = Held Circle | Rest Int
type Code = Num Int
// `Code` (a one-arm union) is an arm of `Big`.
type Big = Code | Words Str
type Outcome<T, ...E> = Done T ?| Fail ...E

fn tagged(r: Outcome<Int, Circle | Boxed>) [] -> Int => r { return 1 }

//~ error[free-union:overlap]
fn nested(r: Outcome<Int, Code | Big>) [] -> Int => r { return 1 }

//--- a_union_with_a_claim_below_an_arm_is_a_member
struct Circle { r: Int }
// A claim below an arm's payload (`List<NonEmpty Str>`) is the payload's: the union is a named type.
type Legacy = Held Circle | Words List<NonEmpty Str>
type Outcome<T, ...E> = Done T ?| Fail ...E

fn legacy(r: Outcome<Int, Circle | Legacy>) [] -> Int => r { return 1 }

fn one(r: Outcome<Int, Legacy>) [] -> Int => r { return 1 }

//--- a_subset_beside_the_union_that_holds_its_union_overlaps
struct Circle { r: Int }
struct Square { s: Int }
struct Dot { d: Int }
type Shape = Circle | Square | Dot
type Big = Shape | Words Str
type Outcome<T, ...E> = Done T ?| Fail ...E

fn grow<T, ...E>(r: Outcome<T, ...E>) [] -> Outcome<T, ...E | Big> => !r { return r }

fn subset() [] -> Int {
    let a: Outcome<Int, Shape.Circle | Shape.Square> = Done 1
    //~ error[free-union:overlap]
    let _g = grow(a)
    return 1
}

//--- a_one_arm_union_whose_tag_is_its_own_name_is_a_member
// `type Code = Code Int` is the type `Code` and the tag `Code` at once: the way to put an `Int`
// in a free union (the named-unions design record 6.1).
struct Seconds { n: Int }
type Code = Code Int
type Outcome<T, ...E> = Done T ?| Fail ...E

fn make(n: Int) [] -> Code {
    return Code n
}

fn show(c: Code) [] -> Int => c {
    //~ type[Code Int]
    type?(c)
    return 1
}

fn fails(n: Int) [] -> Outcome<Int, Code | Seconds> {
    return Fail(make(n))
}

fn tells(r: Outcome<Int, Code | Seconds>) [] -> Int => r {
    if r is Code {
        return 1
    }
    if r is Seconds {
        return r.n
    }
    return 0
}

fn not_the_tag_alone(c: Code) [] -> Int {
    return 1
}

//--- a_union_of_several_arms_does_not_take_its_tag_as_its_name
// [union-tag-own-name] The self-named spelling is the one-arm union's (`type Code = Code Int`).
//~ error[union-decl:own-name-tag]
type Wide = Wide Int | Other2 Str

fn make(n: Int) [] -> Wide {
    return Wide n
}

//--- the_refused_own_name_tag_is_one_diagnostic_at_a_type_use_too
//~ error[union-decl:own-name-tag]
type Wide<T> = Wide T | Other2 Str

fn show(w: Wide<Int>) [] -> Int => w {
    return 1
}

//--- a_none_arm_beside_one_other_arm_is_an_optional_not_a_second_arm
type Maybe = Maybe Int | None

fn pass(m: Maybe) [] -> Int => m {
    return 1
}

//--- a_generic_one_arm_union_may_name_its_tag_as_itself
type Wrap<T> = Wrap T

fn show(b: Wrap<Int>) [] -> Int => b { return 1 }

fn make() [] -> Wrap<Int> {
    return Wrap 3
}

//--- a_message_list_is_one_free_set
// [actor-message] [union-set] `message[A, B]` is one free set of the messages, never a
// structural union.
actor effect Inventory {
    send fn restock(qty: Int)
}

actor effect Payments {
    send fn charge(cents: Long)
}

fn both(n: message[Inventory, Payments]) [] -> Int => n {
    //~ type[Inventory.Restock | Payments.Charge]
    type?(n)
    return 0
}
