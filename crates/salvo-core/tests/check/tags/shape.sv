// [union-unwrap] A reader of a value's shape sees through its tags: a
// field read, a dot call and a `for` over a tagged value are the payload's.

//--- a_field_of_a_tagged_value
type Verdict<T> = Good T | Bad T

struct P {
    name: Str,
    n: Int
}

//~ error[union-arm-reading:payload-read]
fn field(g: Good P) [] -> Str { return g.name }
//~ error[union-arm-reading:payload-read]
fn nested(g: Good (Bad P)) [] -> Int { return g.n }

fn applied() [] -> Str {
    let g = Good(P { name: "a", n: 1 })
    return g.name
}

//--- a_tagged_value_without_the_field
type Verdict<T> = Good T

struct P {
    name: Str
}

fn missing(g: Good P) [] -> Int {
    //~ error[struct-field-resolve:no-field]
    return g.nope
}

fn not_a_struct(g: Good Int) [] -> Int {
    //~ error[struct-field-resolve:not-a-struct]
    return g.name
}

//--- a_dot_call_on_a_tagged_value
type Verdict<T> = Good T

struct P {
    name: Str
}

struct Counter {
    step: (Int) -> Int
}

fn label(p: P) [] -> Str { return p.name }

fn uniform(g: Good P) [] -> Str { return g.label() }

fn through_a_field(g: Good Counter) [] -> Int { return g.step(1) }

//--- a_for_over_a_tagged_value
type Verdict<T> = Good T

fn each(g: Good List<Int>) [] -> Int {
    let total = 0
    for x in g {
        total = total + x
    }
    return total
}

//--- a_subscript_of_a_tagged_array
type Verdict<T> = Good T

fn first(g: Good Array<Int>) [] -> Int { return g[0] + g[1] }

fn window(g: Good Array<Int>) [] -> Int {
    let low = g[0..1]
    return low[0]
}

fn written(g: Good Array<Int>) [] -> Int {
    //~ error[type-array:immutable-write]
    g[0] = 1
    return 0
}

fn not_an_array(g: Good List<Int>) [] -> Int {
    //~ error[col-index-resolve:not-indexable]
    return g[0]
}

//--- a_tuple_index_and_destructure_of_a_tagged_tuple
type Verdict<T> = Good T | Bad T

struct P {
    name: Str,
    n: Int
}

//~ error[union-arm-reading:payload-read]
fn index(g: Good (Int, Str)) [] -> Int { return g.0 }

//~ error[union-arm-reading:payload-read]
fn through_two_tags(g: Good (Bad (Int, Str))) [] -> Str { return g.1 }

//~ error[union-arm-reading:payload-read]
//~ error[union-arm-reading:payload-read]
fn nested(g: Good (Good (Int, Str), Int)) [] -> Str { return g.0.1 }

fn destructure(g: Good (Int, Str)) [] -> Int {
    //~ error[union-arm-reading:payload-read]
    let (a, _) = g
    return a
}

fn destructure_a_struct(g: Good (P, Int)) [] -> Int {
    //~ error[union-arm-reading:payload-read]
    let ({ name: _, n }, k) = g
    return n + k
}

fn too_far(g: Good (Int, Str)) [] -> Int {
    //~ error[expr-tuple-index:out-of-range]
    //~ error[union-arm-reading:payload-read]
    return g.2
}

fn arity(g: Good (Int, Str)) [] -> Int {
    //~ error[var-let-destructure:arity]
    //~ error[union-arm-reading:payload-read]
    let (a, _, _) = g
    return a
}

//--- a_struct_pattern_of_a_tagged_struct
type Verdict<T> = Good T

struct P {
    name: Str,
    n: Int
}

fn pattern(g: Good P) [] -> Int {
    let { name: _, n } = g
    return n
}

fn missing(g: Good P) [] -> Int {
    //~ error[struct-field-resolve:no-field]
    let { nope: _ } = g
    return 0
}

fn not_a_struct(g: Good Int) [] -> Int {
    //~ error[struct-field-resolve:not-a-struct]
    let { n } = g
    return n
}

//--- a_call_through_a_tagged_fn_value
type Verdict<T> = Good T

struct Box<T> {
    v: T
}

fn call(f: Good (Int) -> Int) [] -> Int { return f(1) }

fn through_a_generic_field(b: Good Box<(Int) -> Int>) [] -> Int { return b.v(2) }

fn read_a_generic_field(b: Good Box<Int>) [] -> Int { return b.v }

fn not_callable(g: Good Int) [] -> Int {
    //~ error[call-resolve:not-callable-local]
    return g(1)
}

fn arity(f: Good (Int) -> Int) [] -> Int {
    //~ error[call-resolve:fn-value-arg-count]
    return f(1, 2)
}

fn argument(f: Good (Int) -> Int) [] -> Int {
    //~ error[call-resolve:fn-value-arg-mismatch]
    return f("x")
}

//--- two_tags_over_one_payload_stay_distinct
type Verdict<T> = Good T | Bad T

fn tag_to_tag(g: Good Int) [] -> Bad Int => !g {
    //~ error[fn-syntax:return-mismatch]
    return g
}

fn arm_to_arm(u: Good Int | Bad Int) [] -> Good Int => !u {
    //~ error[fn-syntax:return-mismatch]
    return u
}

fn narrowed_to_its_own_arm(u: Good Int | Bad Int) [] -> Bad Int => !u {
    if u is Good {
        return Bad(0)
    }
    return u
}

fn narrowed_to_the_other(u: Good Int | Bad Int) [] -> Bad Int => !u {
    if u is Good {
        //~ error[fn-syntax:return-mismatch]
        return u
    }
    return u
}

//--- an_operand_is_read_by_its_payloads_numeric_class
type Verdict<T> = Good T

fn widen_left(g: Good Int, l: Long) [] -> Long { return g + l }

fn compare_widened(g: Good Int, l: Long) [] -> Bool { return g < l }

fn mixed_classes(g: Good Int, d: Double) [] -> Double {
    //~ error[op-promote:mixed-classes]
    return g + d
}

//--- a_field_or_tuple_write_through_a_tagged_value
type Verdict<T> = Good T

struct P {
    name: Str,
    n: Int
}

struct Box<T> {
    v: T
}

fn write(g: Good P) [] -> Int {
    //~ error[struct-mut:immutable-field-assign]
    g.n = 1
    return 0
}

fn assign_tuple(g: Good (Int, Int)) [] -> Int {
    let a = 0
    let b = 0
    (a, b) = g
    return a + b
}

fn the_field_type(b: Good Box<Int>) [] -> Int {
    let { v } = b
    //~ type[Int]
    type?(v)
    return v
}

//--- an_optional_payload_is_still_not_interpolated
type Verdict<T> = Good T

fn through_an_optional_payload(g: Good (Int?)) [] -> Str {
    //~ error[interp-to-str:no-text]
    return "${g}"
}

fn through_a_none_arm(g: Good Int | None) [] -> Str {
    //~ error[interp-no-none:optional-value]
    return "${g}"
}
