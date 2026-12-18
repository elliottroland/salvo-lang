// [fn-overload-same-union] One overload per union instance: a parameter that is the same named
// union instance, or a subset of its arms, is the same parameter for overloading (a subset is its
// union at run time). A payload is not its arm (`f(Int)` beside `f(Number.Int)`), a literal union
// and its base are two types (Q86), and different instances of one generic union are two (Q87).

//--- the_same_instance_twice_is_a_duplicate
type Number = Int | Long | Double

fn f(n: Number) [] -> Int { return 1 }
//~ error[fn-overload:same-union]
fn f(m: Number.(Int | Long)) [] -> Int { return 2 }

//--- an_alias_is_the_same_instance
type Number = Int | Long | Double
type Num = Number

fn f(n: Number) [] -> Int { return 1 }
//~ error[fn-overload:same-union]
fn f(n: Num) [] -> Int { return 2 }

//--- two_subsets_are_a_duplicate
type Number = Int | Long | Double

fn f(n: Number.Int) [] -> Int { return 1 }
//~ error[fn-overload:same-union]
fn f(n: Number.(Long | Double)) [] -> Int { return 2 }

//--- a_single_arm_beside_the_whole_union_is_a_duplicate
type Number = Int | Long | Double

fn f(n: Number.Int) [] -> Int { return 1 }
//~ error[fn-overload:same-union]
fn f(n: Number) [] -> Int { return 2 }

//--- the_return_type_does_not_separate_them
type Number = Int | Long | Double

fn f(n: Number) [] -> Int { return 1 }
//~ error[fn-overload:same-union]
fn f(n: Number.Int) [] -> Str { return "" }

//--- an_option_subset_is_a_duplicate
fn f(n: Int?) [] -> Int { return 1 }
//~ error[fn-overload:same-union]
fn f(n: Option.Some Int) [] -> Int { return 2 }

//--- every_position_must_agree
type Number = Int | Long | Double

fn f(n: Number, s: Str) [] -> Int { return 1 }
fn f(n: Number.Int, s: Int) [] -> Int { return 2 }
//~ error[fn-overload:same-union]
fn f(n: Number.Long, s: Str) [] -> Int { return 3 }
fn f(n: Number) [] -> Int { return 4 }

//--- a_payload_is_not_its_arm
// The kept pairs resolve as ranking says: a plain `Int` takes the payload's overload, a written arm
// or the whole union takes the union's, and a name narrowed to the arm is that arm, so it takes the union's overload too.
type Number = Int | Long | Double

fn f(n: Number.Int) [] -> Int { return 1 }
fn f(n: Int) [] -> Str { return "payload" }
fn g(n: Number) [] -> Int { return 2 }
fn g(n: Int) [] -> Str { return "payload" }

fn calls(n: Number, i: Int) [] -> Int {
    let _a = f(i)
    type!(_a: Str)
    let _b = g(i)
    type!(_b: Str)
    let c = g(n)
    type!(c: Int)
    if n is Int {
        let _d = f(n)
        type!(_d: Int)
        let _e = g(n)
        type!(_e: Int)
    }
    return c
}

//--- a_literal_union_and_its_base_are_two_overloads
type Code = "A" | "B" | Other Str

fn f(s: Str) [] -> Int { return 1 }
fn f(c: Code) [] -> Int { return 2 }
fn g(s: "a" | "b") [] -> Int { return 3 }
fn g(s: Str) [] -> Int { return 4 }

fn calls(c: Code) [] -> Int {
    return f(c) + f("x") + g("a") + g("zzz")
}

//--- different_instances_of_a_generic_union_are_two_overloads
type Box<T> = Full T | Empty

fn f(b: Box<Int>) [] -> Int { return 1 }
fn f(b: Box<Str>) [] -> Int { return 2 }
fn g(a: Int?) [] -> Int { return 3 }
fn g(a: Str?) [] -> Int { return 4 }

fn calls(a: Box<Int>, b: Box<Str>, c: Int?, d: Str?) [] -> Int {
    return f(a) + f(b) + g(c) + g(d) + g(1) + g("s")
}

//--- another_arity_is_another_overload
type Number = Int | Long | Double

fn f(n: Number) [] -> Int { return 1 }
fn f(n: Number.Int, m: Int) [] -> Int { return 2 }
