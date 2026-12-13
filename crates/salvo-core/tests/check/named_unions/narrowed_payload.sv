// [union-narrow-payload] `Json.Number Int` is the arm `Number` of `Json` with its payload read as
// the payload union's arm `Number.Int`: a subtype of `Json.Number` and of `Json`, never the reverse.

//--- a_narrowed_payload_is_a_subtype_of_its_arm_and_its_union
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn whole(j: Json) [] -> Int { return 2 }
fn arm(j: Json.Number) [] -> Int { return 3 }
fn narrow(n: Json.Number Int) [] -> Int { return 1 }

fn up(n: Json.Number Int) [] -> Int {
    return whole(n) + arm(n) + narrow(n)
}

fn written(n: Json.Number Number.Int) [] -> Int {
    return narrow(n)
}

fn made() [] -> Int {
    let a: Json.Number Int = Number 3
    return narrow(a)
}

//--- a_wider_value_is_not_a_narrowed_one
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn narrow(n: Json.Number Int) [] -> Int { return 1 }

fn from_union(j: Json) [] -> Int {
    //~ error[call-resolve:no-overload]
    return narrow(j)
}

fn from_arm(j: Json.Number) [] -> Int {
    //~ error[call-resolve:no-overload]
    return narrow(j)
}

fn other_payload() [] -> Int {
    //~ error[var-let-infer:annotation-mismatch]
    let _a: Json.Number Int = Number 3.5
    return 1
}

//--- a_join_keeps_a_narrowing_only_where_both_sides_have_it
type Number = Int | Double
type Json = Number Number | Text Str | Nul

fn narrow(n: Json.Number Int) [] -> Int { return 1 }

fn both(c: Bool, a: Json.Number Int, b: Json.Number Int) [] -> Int {
    let x = if c { a } else { b }
    return narrow(x)
}

fn narrow_first(c: Bool, a: Json.Number Int, b: Json.Number) [] -> Int {
    let x = if c { a } else { b }
    //~ type[Json.Number]
    type?(x)
    //~ error[call-resolve:no-overload]
    return narrow(x)
}

fn wide_first(c: Bool, a: Json.Number Int, b: Json.Number) [] -> Int {
    let x = if c { b } else { a }
    //~ error[call-resolve:no-overload]
    return narrow(x)
}

//--- a_generic_unions_arm_is_narrowed_through_its_arguments
type Number = Int | Double
type R<T> = Good T | Bad Str

fn whole(r: R<Number>) [] -> Int { return 0 }
fn one(r: R<Number>.Good Int) [] -> Int { return whole(r) }
fn two(r: R<Number>.(Good Int | Bad)) [] -> Int { return whole(r) + one2(r) }
fn one2(r: R<Number>.(Good | Bad)) [] -> Int { return 2 }

//--- a_writable_payload_is_not_narrowed
struct A canbe Mut { n: Int }
struct B canbe Mut { s: Str }
type MAB = Mut A | Mut B
type Slot = Got MAB | Wait Str

//~ error[union-subset:payload]
fn f(s: Slot.Got Mut A) [] -> Int { return 1 }

//~ error[union-subset:payload]
fn g(s: Slot.Got A) [] -> Int { return 1 }

//--- a_payload_that_is_no_part_of_the_declared_one_is_refused
type Number = Int | Double
type Json = Number Number | Text Str | Nul

//~ error[union-subset:payload]
fn f(n: Json.Number Str) [] -> Int { return 1 }
