// [union-tag-payload] A tag whose payload is `Mut`, a borrow or a linear value is
// refused until the claim readers see through tags.

//--- a_mut_payload
type Verdict<T> = Good T

//~ error[union-tag-payload:not-yet]
fn inside(x: Good Mut List<Int>) [] -> Int { return 1 }

//~ error[union-tag-payload:not-yet]
fn outside(x: Mut Good List<Int>) [] -> Int { return 1 }

fn applied() [] -> Int {
    let m = Mut List(1, 2)
    //~ error[union-tag-payload:not-yet]
    let _g = Good m
    return 1
}

//--- a_borrowed_payload
type Verdict<T> = Good T

fn view(xs: List<Str>) [] -> Int {
    //~ error[union-tag-payload:not-yet]
    let _g = Good first(xs)
    return 1
}

//--- a_linear_payload
type Verdict<T> = Good T

linear struct Handle {
    id: Int
}

fn close(h: Handle) [] -> None => !h {
}

//~ error[union-tag-payload:not-yet]
fn takes(x: Good Handle) [] -> None => !x { }

fn applied(h: Handle) [] -> None => !h {
    //~ error[union-tag-payload:not-yet]
    let _g = Good h
}

//--- a_plain_payload_is_accepted
type Verdict<T> = Good T

struct P {
    n: Int
}

fn ok_payloads(p: P, xs: List<Int>, s: Str) [] -> Int => !p, !xs, !s {
    let _a = Good p
    let _b = Good xs
    let _c = Good s
    return 1
}

//--- a_payload_made_by_instantiation
// A generic result puts a borrow inside the tag where no written type could.
type Verdict<T> = Good T

fn from_a_list(xs: List<Good Str>) [] -> Int {
    //~ error[union-tag-payload:not-yet]
    let _g = first(xs)
    return 1
}

//--- a_payload_in_a_union_or_a_tuple
type Verdict<T> = Good T

//~ error[union-tag-payload:not-yet]
fn union_arm(x: Good (Mut List<Int> | Str)) [] -> Int { return 1 }

//~ error[union-tag-payload:not-yet]
fn tuple_element(x: Good (Int, Mut List<Int>)) [] -> Int { return 1 }

//--- a_once_payload
type Verdict<T> = Good T

//~ error[union-tag-payload:not-yet]
fn once_fn(f: Good (once () -> Int)) [] -> Int { return 1 }

//--- a_payload_deeper_in_the_type
type Verdict<T> = Good T | Bad T

struct P canbe Mut {
    n: Int
}

//~ error[union-tag-payload:not-yet]
fn element(x: Good List<Mut P>) [] -> Int { return 1 }

// Reported once, at the tag over the problem.
//~ error[union-tag-payload:not-yet]
fn nested(x: Bad (Good Mut List<Int>)) [] -> Int { return 1 }

//--- a_claim_about_a_place
type Verdict<T> = Good T

//~ error[union-tag-payload:not-yet]
fn at(xs: List<Int>, i: Good (Idx(xs) Int)) [] -> Int { return 1 }
