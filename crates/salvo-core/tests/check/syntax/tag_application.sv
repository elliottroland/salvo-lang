// [union-tag-apply] `Good x` applies a tag to the next postfix expression:
// `Good f(x)` tags the call, `Good x.y` the field read, and `Good x + 1` is
// `(Good x) + 1` (the trees are `tags.sv`'s parser snapshot). The checker
// types each application [union-tag-type].

//--- applications_are_typed
type GoodOf<T> = Good T
type BadOf<E> = Bad E
type Stops = Timeout | Expired

struct P {
    y: Int
}

fn f(x: Int) -> Int { return x }

fn g(a: Int, b: Int) -> Int { return a + b }

fn main() -> None {
    let x = 1
    let p = P { y: 2 }
    let _a = Good f(x)
    let _b = Good p.y
    // The tag drops at `+`: `(Good x) + 1` is an `Int`.
    let c: Int = Good x + 1
    // The call form is the same application.
    let _d = Good(x)
    // A payload-less tag is a value of its own.
    let _e = Timeout
    // Nested tags are nested types.
    let _f: Good (Bad Int) = Good Bad x
    // An argument.
    let _g = g(Good x, c)
    // A statement that begins with a tag.
    Good x
}

//--- a_call_or_struct_literal_is_one_payload
// [union-tag-payload-primary] A type-named call and a struct literal after a tag are its payload, as
// the bracketed spelling is.
type Verdict<T> = Good T

struct P {
    y: Int
}

fn main() -> None {
    let _h = Good List(1, 2)
    //~ type[Good NonEmpty List<Int>]
    type?(_h)
    let _i = Good P { y: 3 }
    //~ type[Good P]
    type?(_i)
    let _j = Good(List(1, 2))
    let _k = Good(P { y: 3 })
}

//--- a_name_that_is_no_tag
fn main() -> None {
    let x = 1
    //~ error[union-tag-apply:not-a-tag]
    let _m = Mut x
}

//--- juxtaposition_is_no_call
// `f Good x` is not `f(Good x)`: a name, then an application on its line.
type Verdict<T> = Good T

fn f(x: Int) -> Int { return x }

fn main() -> None {
    let x = 1
    //~ error[stmt-line:same-line]
    f Good x
}
