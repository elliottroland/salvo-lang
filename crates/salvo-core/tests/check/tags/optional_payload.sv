// [tag-optional-payload] A tag over an optional payload: `Held Int?` is the tag over
// `Int?`, never an optional of the tag. Beside `None` it is an `Option` whose payload may
// be `None` (a nested optional, [option]), which the checker types and the IR refuses.

//--- a_tag_over_an_optional_payload_keeps_it
type Slot = Held Int? | Empty

fn f(s: Slot) [] -> Int => s {
    //~ type[Slot]
    type?(s)
    return when s {
        is Held s_held {
            //~ type[Slot.Held (Int?)]
            type?(s)
            let v: Int? = s_held
            v ?: 0
        }
        is Empty { 1 }
    }
}

fn g(v: Held Int?) [] -> Int => v {
    //~ type[Held (Int?)]
    type?(v)
    return 0
}

fn h() [] -> Int {
    let n: Int? = None
    return f(Held n) + f(Empty)
}

// Every `?` after an unbracketed payload is the payload's, so `Held Int??` is the tag over `Int??`,
// which no arm of `Slot` holds; brackets make an optional of the tag application.
//~ error[union-set:none]
fn k(v: Held Int??, w: (Held Int?)?) [] -> Int => v, w {
    //~ type[(Held (Int?))?]
    type?(w)
    return 0
}

type Deep = Wrap Int?? | Bare

fn d(x: Deep) [] -> Int => x {
    //~ type[Deep]
    type?(x)
    return when x {
        is Wrap {
            //~ type[Deep.Wrap (Int??)]
            type?(x)
            0
        }
        is Bare { 1 }
    }
}

//--- an_optional_payload_beside_none_is_a_nested_optional
type Verdict<T> = Good T

fn f(r: Good (Int?) | None) [] -> Int => r {
    //~ type[(Good (Int?))?]
    type?(r)
    if r is None {
        return 0
    }
    //~ type[Option.Some (Good (Int?))]
    type?(r)
    return 1
}

fn g(r: Good Int | None) [] -> Int => r {
    //~ type[(Good Int)?]
    type?(r)
    return 0
}

//--- an_optional_payload_among_several_arms_is_fine
type Verdict<T> = Good T
type GoodOrStr = Good (Int?) | Str

fn f(r: Good (Int?) | Str | None) [] -> Str {
    return "x"
}

// Held by both unions, a lone arm names the one it is.
fn g(r: GoodOrStr.Good (Int?)) [] -> Str {
    return "x"
}

fn h(r: Good (Int | Str)?) [] -> Str {
    return "x"
}

type IntOrStr = Int | Str

//--- a_none_payload_beside_none_is_fine
// `Good None` holds the unit, not an absent value.
type Verdict<T> = Good T

fn f(r: Good None | None) [] -> Str {
    return "x"
}

//--- a_type_variable_may_be_bound_to_a_tag_over_an_optional_payload
// Generic code over a `T?` keeps the two `None`s apart at every `T`.
type Verdict<T> = Good T

struct Box<T> { v: T? }

fn absent<T>(x: T?) [] -> Bool => x { return x is None }

fn main() [] -> None {
    let n: Int? = None
    let g = Good n
    let _a = absent(g)
    let _b = Box { v: g }
    let _c = List(Good n)
}
