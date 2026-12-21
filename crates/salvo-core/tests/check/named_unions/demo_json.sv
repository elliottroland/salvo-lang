// The shapes of a JSON module: a tag's payload is one primary expression [union-tag-payload-primary],
// a subset group under a tag in a type [union-subset-spelling], tuple elements lifting into a union
// at a call [union-lift-tuple], a qualified auto-tagged arm applied to a value
// [union-tag-auto-apply], a tagged value lifting through a nested union [union-lift-nested], the
// arm a conversion has no home for [union-arm-entry], one home for an arm however it is spelled
// [union-arm-home], and unit arms answering `over` leaves [call-over-unit] and belonging to their
// own union [union-nominal].

//--- a_tag_takes_one_primary_expression_as_its_payload
struct Diagnostic {
    pos: Int,
    message: Str
}

type ParseError = Empty | Invalid Diagnostic

type Verdict = Good Int

fn a(p: Int) -> Ok Int | Err ParseError {
    return Err Invalid Diagnostic { pos: p, message: "a" }
}

fn b(p: Int) -> Ok Int | Err ParseError {
    return Err(Invalid Diagnostic { pos: p, message: "b" })
}

fn c(p: Int) -> Ok Int | Err ParseError {
    return Err Invalid(Diagnostic { pos: p, message: "c" })
}

fn d(n: Int) -> Ok (List<Int>) | Err ParseError {
    return Ok List(n, n)
}

fn e(n: Int) -> Int {
    // An operator ends the payload: `(Good n) + 1`.
    return Good n + 1
}

//--- a_subset_group_under_a_tag
type Json = Str | Bool | Null

type JsonError = Empty | UnexpectedEnd

fn bool_or_null(b: Bool) -> Ok Json.(Bool | Null) | Err JsonError {
    if b {
        return Ok Json.Bool true
    }
    return Err UnexpectedEnd
}

fn main() -> None {
    let _r = bool_or_null(true)
    //~ type[Result<Json.(Bool | Null), JsonError>]
    type?(_r)
}

//--- tuple_elements_lift_at_a_call
type Json = Str | Bool | Null

fn f(x: (Str, Json)) -> None {}

fn main() -> None {
    f(("a", true))
    f(("b", Null))
    let _pairs = List<(Str, Json)>(("true", Json.Bool true), ("false", false), ("null", Null))
    //~ type[NonEmpty List<(Str, Json)>]
    type?(_pairs)
}

//--- a_qualified_auto_tagged_arm_applies
type Json = Str | Bool | Null

type Count = Int | Long | Gone

fn main() -> None {
    let _b = Json.Bool true
    //~ type[Json.Bool]
    type?(_b)
    let _n = Count.Int 3
    //~ error[qual-retype:no-conversion]
    let _s = Json.Bool "x"
}

//--- a_tagged_value_lifts_through_a_nested_union
type Json = Str | Bool | Null

type JsonError = Empty | UnexpectedEnd | Invalid Str

fn unexpected() -> Ok Json | Err JsonError {
    return UnexpectedEnd
}

fn invalid() -> Ok Json | Err JsonError {
    return Invalid "x"
}

fn held() -> Ok Json | Err JsonError {
    let e: Ok Json | Err JsonError = Empty
    return e
}

fn take(r: Ok Json | Err JsonError) -> None {}

fn main() -> None {
    take(UnexpectedEnd)
    take(Invalid "y")
}

//--- a_conversion_names_the_arm_with_nowhere_to_go
type Json = Str | Number | Null

type JsonError = Empty | UnexpectedEnd

fn number() -> Ok Json.Number | Err JsonError {
    return 1
}

fn main() -> None {
    //~ error[union-arm-entry:no-arm]
    let _j = number() :: Json
    let _r = number() :: Result<Json, JsonError>
}

//--- the_payload_of_a_kept_arm_reads_as_its_payload
type Json = Str | Bool | Null

type JsonError = Empty | UnexpectedEnd

fn key() -> Ok Json.Str | Err JsonError {
    //~ error[union-arm-reading:payload-read]
    return Ok Json.Str "k"
}

fn value() -> Ok Json | Err JsonError {
    return Ok Json.Bool true
}

fn put_one() -> Ok Json | Err JsonError {
    let m = Mut Map<Str, Json>()
    let k = key() ?: return _
    let v = value() ?: return _
    m.put(k, v)
    return Ok Null
}

//--- an_optional_call_over_an_implicit_owns_its_result
type Json = Str | Bool | Null

fn Str.to_json(str: Str) -> Json {
    return str.copy()
}

fn Bool.to_json(bool: Bool) -> Json {
    return bool
}

fn to_json<T>(value: T?, ?to_json: (T) -> Json) -> Json {
    let json = value?.to_json()
    //~ type[Json?]
    type?(json)
    return json ?: Null
}

//--- an_arm_has_one_home_however_it_is_written
// FILE: json.sv
export type Json = Object Map<Str, Json> | Array List<Json> | Str | Null

fn to_str(json: Object Map<Str, Json>) -> Str {
    return "object"
}

// FILE: other.sv
import json/

//~ error[op-unique-shape:outside-home]
fn to_str(json: Json.Object) -> Str {
    return "object"
}

//--- an_arm_written_through_its_union_has_the_same_home
// FILE: json.sv
export type Json = Object Map<Str, Json> | Array List<Json> | Str | Null

// The arm written through its union is as much this file's as the arm written bare.
fn to_str(json: Json.Array) -> Str {
    return "array"
}

// FILE: other.sv
import json/

//~ error[op-unique-shape:outside-home]
fn to_str(json: Array List<Json>) -> Str {
    return "array"
}

//--- an_over_leaf_of_a_unit_arm_is_answered_by_its_tag
type Json = Array List<Json> | Str | Bool | Null : Eq<self>, ToStr<self>

fn Json.eq(a: Json, b: Json) -> Bool {
    return eq(a, b) over * else { false }
}

fn Json.to_str(json: Json) -> Str {
    return to_str(json) over *
}

type K = Str | Null

fn h(k: K) -> Long {
    return hash(k) over *
}

fn c(a: K, b: K) -> Int {
    return cmp(a, b) over * else { 1 }
}

//--- a_unit_arm_is_its_own_unions
type Json = Str | Bool | Null : Eq<self>

fn Json.eq(a: Json, b: Json) -> Bool {
    return eq(a, b) over * else { false }
}

type J2 = Int | Null : Eq<self> by auto/

fn Json.show(j: Json) -> Str { return "json" }
fn J2.show(j: J2) -> Str { return "j2" }
fn Str.show(s: Str) -> Str { return "str" }
fn Bool.show(b: Bool) -> Str { return "bool" }

// [call-over-leaf] No `show` is declared for `Json.Null`, so its leaf would take the whole
// `Json` back: refused (`show(J2)` is no candidate, the tag being `Json`'s).
fn all(j: Json) -> Str {
    //~ error[call-over:whole-union]
    return show(j) over *
}

fn one(j: Json) -> Str {
    if j is Null {
        return show(j)
    }
    return ""
}

//--- a_function_declared_for_the_unit_tag_is_called
type Json = Str | Null : ToStr<self>

fn Json.to_str(json: Json) -> Str {
    return to_str(json) over *
}

fn to_str(n: Json.Null) -> Str {
    return "null"
}

//--- a_unit_arm_enters_a_union_that_holds_its_own
type Json = Str | Null

type Other = Json | Int

fn keep(o: Other) -> None {}

fn main() -> None {
    let n: Json = Null
    if n is Null n_null {
        keep(n)
        let _o: Other = n_null
    }
}

//--- the_exact_overload_wins_over_a_nested_lift
type JsonError = Empty | UnexpectedEnd

fn f(r: Ok Int | Err JsonError) -> Int { return 1 }
fn JsonError.f(e: JsonError) -> Int { return 2 }

fn main() -> None {
    let _n = f(UnexpectedEnd)
    //~ type[Int]
    type?(_n)
}

//--- a_wrong_tuple_element_is_reported_once
type Json = Str | Bool | Null

fn f(x: (Str, Json)) -> None {}

fn main() -> None {
    //~ error[type-union:no-arm]
    f(("a", 3))
}

//--- what_is_not_led_by_a_tag_is_left_as_written
type Verdict = Good Int

fn double(n: Int) -> Int { return n * 2 }

fn main() -> None {
    let x = 2
    // An operator ends the payload, a call is one.
    let _a = Good x + 1
    //~ type[Int]
    type?(_a)
    let _b = Good double(x)
    //~ type[Good Int]
    type?(_b)
    let _c = Mut List(1, 2)
    //~ type[Mut NonEmpty List<Int>]
    type?(_c)
}
