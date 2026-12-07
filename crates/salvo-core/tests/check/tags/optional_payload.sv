// [union-tag-payload] A tag over an optional payload, beside `None`: the union is an
// optional whose value arm is optional too, which no run-time form keeps
// apart (`Good None` and `None` would both be `null` on the JVM).

//--- an_optional_payload_beside_none_is_refused
type Verdict<T> = Good T

//~ error[union-tag-payload:nested-optional]
fn f(r: Good (Int?) | None) -> Str {
    return "x"
}

//--- an_optional_payload_inside_an_optional_is_refused
type Verdict<T> = Good T

//~ error[union-tag-payload:nested-optional]
fn f(r: (Good (Int?))?) -> Str {
    return "x"
}

//--- an_optional_payload_among_several_arms_is_fine
type Verdict<T> = Good T
type GoodOrStr = Good (Int?) | Str

fn f(r: Good (Int?) | Str | None) -> Str {
    return "x"
}

fn g(r: Good (Int?)) -> Str {
    return "x"
}

fn h(r: Good (Int | Str)?) -> Str {
    return "x"
}

type IntOrStr = Int | Str

//--- a_none_payload_beside_none_is_fine
// `Good None` holds the unit, not an absent value.
type Verdict<T> = Good T

fn f(r: Good None | None) -> Str {
    return "x"
}

//--- a_type_variable_bound_to_an_optional_payload_is_refused
// Generic code may hold a `T` as a `T?` anywhere (a signature, a body, a
// struct it builds), so a type variable is never a tag over an optional
// payload yet.
type Verdict<T> = Good T

struct Box<T> { v: T? }
struct Inner<T> { x: T? }
struct Outer<T> { v: Inner<T> }

fn absent<T>(x: T?) -> Bool { return x is None }

fn whole<T>(x: T) -> Bool {
    let y: T? = x
    return y is None
}

//~ error[union-tag-payload:nested-optional-generic]
fn takes(xs: List<Good (Int?)>) -> Int { return 1 }

fn main() -> None {
    let n: Int? = None
    let g = Good n
    //~ error[union-tag-payload:nested-optional-generic]
    let _a = absent(g)
    //~ error[union-tag-payload:nested-optional-generic]
    let _b = Box { v: g }
    //~ error[union-tag-payload:nested-optional-generic]
    let _c = whole(g)
    //~ error[union-tag-payload:nested-optional-generic]
    let _d = Outer { v: Inner { x: g } }
}

//--- a_type_variable_bound_to_a_plain_payload_is_fine
type Verdict<T> = Good T | Str

struct Box<T> { v: T? }

fn absent<T>(x: T?) -> Bool { return x is None }

fn main() -> None {
    let _a = absent(Good 3)
    let _b = Box { v: Good 3 }
    let n: Int? = None
    let _c: Good (Int?) | Str = Good n
    let _d = List(Good 3)
}
