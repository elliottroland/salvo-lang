// [tag-application] `Good x` applies a tag to the next postfix expression:
// `Good f(x)` tags the call, `Good x.y` the field read, and `Good x + 1` is
// `(Good x) + 1` (the trees are `tags.sv`'s parser snapshot). The checker
// refuses every application, once, until tags mean something.

//--- applications_are_refused
tag Good<T>
tag Bad<E>
tag Timeout

struct P {
    y: Int
}

fn f(x: Int) -> Int { return x }

fn g(a: Int, b: Int) -> Int { return a + b }

fn main() -> None {
    let x = 1
    let p = P { y: 2 }
    //~ error[tag-application:not-yet]
    let _a = Good f(x)
    //~ error[tag-application:not-yet]
    let _b = Good p.y
    //~ error[tag-application:not-yet]
    let _c = Good x + 1
    // The call form is the same application.
    //~ error[tag-application:not-yet]
    let _d = Good(x)
    // A payload-less tag is a value of its own.
    //~ error[tag-application:not-yet]
    let _e = Timeout
    // Nested tags: one refusal.
    //~ error[tag-application:not-yet]
    let _f = Good Bad x
    // An argument.
    //~ error[tag-application:not-yet]
    let _g = g(Good x, 1)
    // A statement that begins with a tag.
    //~ error[tag-application:not-yet]
    Good x
    // Over a type-named call and a struct literal, and in a type.
    //~ error[tag-application:not-yet]
    let _h = Good List(1, 2)
    //~ error[tag-application:not-yet]
    let _i = Good P { y: 3 }
    //~ error[tag-application:not-yet]
    let _j: Good Int = 3
}

//--- a_name_that_is_no_tag
fn main() -> None {
    let x = 1
    //~ error[tag-application:not-a-tag]
    let _m = Mut x
}

//--- juxtaposition_is_no_call
// `f Good x` is not `f(Good x)`: a name, then an application on its line.
tag Good<T>

fn f(x: Int) -> Int { return x }

fn main() -> None {
    let x = 1
    //~ error[stmt-line:same-line]
    //~ error[tag-application:not-yet]
    f Good x
}
