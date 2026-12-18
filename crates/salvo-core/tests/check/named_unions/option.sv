// [option-arms] `T?` is std's `Option<T> = Some T ?| None`: a written `X | None` and
// `A | B | None` are `Option`s too, an optional of a named union is an `Option` of
// it, a join with `None` is an `Option` of the join of the rest, a value of the
// payload lifts into `Some`, and a check reaches through `Some`.

//--- t_question_is_option
fn f(a: Int?, b: Option<Int>, c: Int | None) [] -> Int => a, b, c {
    //~ type[Int?]
    type?(a)
    //~ type[Int?]
    type?(b)
    //~ type[Int?]
    type?(c)
    type!(b: Int?)
    return 0
}

//--- an_optional_of_a_named_union_is_an_option_of_it
fn f(n: Number?) [] -> Int => n {
    //~ type[Number?]
    type?(n)
    return 0
}

//--- a_set_with_none_is_an_option_of_its_union
type IntOrStr = Int | Str

fn f(x: Int | Str | None) [] -> Int => x {
    //~ type[IntOrStr?]
    type?(x)
    if x !is None {
        //~ type[Option.Some IntOrStr]
        type?(x)
    }
    return 0
}

//--- a_check_reaches_through_some
fn f(x: Number?) [] -> Int => x {
    if x is Int x_int {
        //~ type[Option.Some Number.Int]
        type?(x)
        return x_int + 1
    }
    //~ type[Number.(Long | Double | Float)?]
    type?(x)
    if x is None {
        return 0
    }
    //~ type[Option.Some Number.(Long | Double | Float)]
    type?(x)
    return 2
}

//--- is_none_and_is_some
fn f(x: Int?) [] -> Int => x {
    if x is None {
        //~ type[None]
        type?(x)
        return 0
    }
    //~ type[Option.Some Int]
    type?(x)
    let Some x_some = x
    return x_some
}

fn g(x: Str?) [] -> Int => x {
    if x is Some {
        //~ type[Option.Some Str]
        type?(x)
        return 1
    }
    //~ type[None]
    type?(x)
    return 0
}

fn h(x: Int?) [] -> Int => x {
    return when x {
        is Some { 1 }
        is None { 0 }
    }
}

//--- a_when_over_an_optional_of_a_named_union_lists_its_arms
fn f(x: Number?) [] -> Int => x {
    return when x {
        is Int {
            //~ type[Option.Some Number.Int]
            type?(x)
            1
        }
        is Long | Double {
            //~ type[Option.Some Number.(Long | Double)]
            type?(x)
            2
        }
        is Float { 3 }
        is None { 0 }
    }
}

//--- a_when_missing_none_is_not_exhaustive
fn f(x: Number?) [] -> Int => x {
    //~ error[when-exhaustive:missing-arms]
    return when x {
        is Int | Long | Double | Float { 1 }
    }
}

//--- joins_with_none
fn f(c: Bool, d: Bool, a: Int?, x: Double?) [] -> Int => a, x {
    let _j = if c { 1 } else { None }
    //~ type[Int?]
    type?(_j)
    let _n = if c { 1 } else { if d { 1L } else { None } }
    //~ type[Number.(Int | Long)?]
    type?(_n)
    let _k = if c { a } else { None }
    //~ type[Int?]
    type?(_k)
    let _m = if c { x } else { a }
    //~ type[Number.(Int | Double)?]
    type?(_m)
    return 0
}

//--- lifting_through_option
fn show(n: Number?) [] -> Int => n {
    return 0
}

fn f(m: Number, i: Int) [] -> Int => m {
    let a: Int? = 3
    let b: Int? = Some 3
    let _c: Number? = 1
    //~ type[Number?]
    type?(_c)
    let d: Int? = Some(4)
    let _r = (a ?: 0) + (b ?: 0) + (d ?: 0)
    // A value of the payload, a union included, lifts into `Some` at a call.
    return show(m) + show(i) + show(None)
}

//--- an_optional_of_json_is_not_its_null
struct Num { value: Int }
struct Null {}
type Json = Num | Null

fn f(j: Json?) [] -> Int => j {
    if j is None {
        return 0
    }
    //~ type[Option.Some Json]
    type?(j)
    if j is Null {
        return 1
    }
    return 2
}

fn g() [] -> Int {
    let none: Json? = None
    let null: Json? = Null {}
    return f(none) + f(null)
}

//--- option_written_by_name
fn f(o: Option<Str>) [] -> Str => o {
    return o ?: "none"
}

fn g() [] -> Str {
    return "${f("a")}${f(None)}"
}

//--- an_option_converts_across_ceilings_by_its_payload
type IntOrBool = Int | Bool
type IntOrStr = Int | Str
type Any3 = Int | Str | Bool

fn s(v: Any3?) [] -> Int {
    return 1
}

fn f(x: IntOrBool?, z: IntOrStr?) [] -> Int {
    return s(x ::) + s(z ::)
}

//--- some_without_an_expected_type_is_its_value
fn f() [] -> Int {
    let a = Some 3
    //~ type[Int]
    type?(a)
    return a
}

//--- a_check_reaches_through_some_one_named_union_deep
// `Option` counts as one level: on a `Key?`, `is Json` reaches through `Some`,
// and a tag of `Json`'s arms (`is Num`) would be a second named level.
struct Num { value: Int }
struct Txt { value: Str }
type Json = Num | Txt
type Key = Json | Str

fn f(k: Key?) [] -> Int => k {
    if k is Json {
        //~ type[Option.Some (Key.Json)]
        type?(k)
        return 1
    }
    //~ error[is-union:no-arm-matches]
    if k is Num {
        return 2
    }
    return 0
}

//--- an_option_of_another_union_is_another_type
// [option-arms] [union-nominal] `P1?` and `P2?` erase to one flat optional, but two unions
// with the same arms are two types, so one is no argument for the other.
type P1 = A Int | B Str
type P2 = C Int | D Str

fn take(o: P2?) [] -> Int => o { return 0 }

fn f(o: P1?, p: P2?) [] -> Int => o, p {
    //~ error[call-resolve:no-overload]
    let _a = take(o)
    return take(p)
}

//--- a_narrowed_optional_into_a_fn_value_parameter_is_read_as_its_arm
// [option-arms] [union-arm-reading] A call through a fn value takes the payload only through a binder.
fn through(o: Str?, p: (s: Str) -> Int) [] -> Int => o, p {
    if o is None {
        return 0
    }
    //~ error[union-arm-reading:payload-read]
    return p(o)
}

fn through_implicit(o: Str?, ?p: (s: Str) -> Int) [] -> Int => o {
    if o is Some s {
        return p(s)
    }
    return 0
}

fn through_implicit_bare(o: Str?, ?p: (s: Str) -> Int) [] -> Int => o {
    if o is None {
        return 0
    }
    //~ error[union-arm-reading:payload-read]
    return p(o)
}

fn value_of2(f: Str, field: Str) [] -> Str? => f, field { return None }

fn read_optional2<E>(found: Str, field: Str, ?from_str: (s: Str) -> E?) [] -> E? => found, field {
    let s = value_of2(found, field)
    if s is None {
        return None
    }
    //~ error[union-arm-reading:payload-read]
    return from_str(s)
}

fn variant_a(found: Str, ?from_str: (s: Str) -> Int?) [] -> Int? => found {
    let s = value_of2(found, found)
    if s is None {
        return None
    }
    //~ error[union-arm-reading:payload-read]
    return from_str(s)
}

fn variant_b(found: Str, ?from_str: (s: Str) -> Int?) [] -> Int? => found {
    let s = value_of2(found, found)
    if s is None {
        return None
    }
    //~ error[union-arm-reading:payload-read]
    let r = from_str(s)
    return r
}

fn variant_c<E>(found: Str, ?from_str: (s: Str) -> E?) [] -> E? => found {
    let s = value_of2(found, found)
    if s is None {
        return None
    }
    //~ error[union-arm-reading:payload-read]
    let r = from_str(s)
    return r
}

fn plain_take(s: Str) [] -> Int => s { return 1 }

fn variant_d(found: Str) [] -> Int => found {
    let s = value_of2(found, found)
    if s is None {
        return 0
    }
    //~ error[union-arm-reading:payload-read]
    return plain_take(s)
}

fn variant_e(found: Str, p: (s: Str) -> Int) [] -> Int => found {
    let s = value_of2(found, found)
    if s is None {
        return 0
    }
    //~ error[union-arm-reading:payload-read]
    return p(s)
}

fn variant_f(found: Str, o: Str?, p: (s: Str) -> Int) [] -> Int => found, o {
    let s = o
    if s is None {
        return 0
    }
    //~ error[union-arm-reading:payload-read]
    return p(s)
}
