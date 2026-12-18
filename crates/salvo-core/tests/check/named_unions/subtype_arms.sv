// [union-subtype-arms] Subtyping into a named union goes through its arms only; a bare payload
// enters an arm by the implicit wrap, a conversion, wherever a value is written.

//--- a_bare_value_converts_at_every_site_that_writes_one
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null
struct Doc { body: Json = 1 }

fn takes(j: Json) [] -> Int { return 1 }
fn pick<T>(a: T, b: T) [] -> T => !a { return a }

fn f(m: Map<Str, Json>, j: Json) [] -> Json => !m, !j {
    let a: Json = 1
    let _d = Doc { body: "x" }
    let _n = takes(true) + takes(a)
    let _p = pick(j, 2.0)
    return m
}

//--- a_set_fits_every_wider_set_of_its_union
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn wide(j: Json.(Null | Str)) [] -> Json => !j { return j }
fn narrow(j: Json.Null) [] -> Json.(Null | Str) => !j { return j }

//--- no_wrap_inside_a_type_argument_or_a_tuple_type
type Text = Plain Str | Full NonEmpty Str

fn f(words: List<Str>, pair: (Str, Int)) [] -> Int => words, pair {
    //~ error[var-let-infer:annotation-mismatch]
    let _ts: List<Text.Plain> = words
    //~ error[var-let-infer:annotation-mismatch]
    let _p: (Text.Plain, Int) = pair
    return 0
}

//--- a_later_argument_of_the_union_widens_the_binding
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null

fn pick<T>(a: T, b: T) [] -> T => !a { return a }

fn f(j: Json) [] -> Json => j {
    let _a = pick(2.0, copy(j))
    return Null
}

//--- a_union_of_bare_arms_enters_a_union_with_a_named_arm
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null
type IntOrStr = Int | Str

fn f(c: Bool) [] -> Json {
    let v: IntOrStr = if c { 1 } else { "x" }
    return v
}

//--- return_overloads_over_a_payload_and_its_union_overlap
fn read() [] -> Int { return 1 }
//~ error[fn-overload-return:overlap]
fn read() [] -> Number { return 1 }

//--- the_most_specific_tagged_payload_still_takes_a_bare_value
type U = A Int | B Number

fn f() [] -> U {
    let u: U = 1
    return u
}

//--- an_arm_in_a_tuple_element_is_read_as_its_payload_into_a_union
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null
type Text = Plain Str | Full NonEmpty Str

fn f(plain: Text.Plain) [] -> Int => !plain {
    //~ error[union-arm-reading:payload-read]
    let _t: (Json, Int) = (plain, 1)
    return 0
}

//--- conversions_compose_and_a_written_tag_fixes_its_layer
// [union-lift-nested] A value lifts through several layers, each taking the one arm that holds it;
// an ambiguity at a layer asks for that layer's tag, and a written tag fixes it while the inner
// layers still lift.
type Json = Object Map<Str, Json> | Array List<Json> | Str | Number | Bool | Null
type N = A Number | B Number | Str

fn d() [] -> Double { return 1.5 }
fn into_json() [] -> Json { return d() }
fn tagged() [] -> N { return A d() }
fn ambiguous() [] -> N {
    //~ error[type-union:ambiguous-arm]
    return d()
}
