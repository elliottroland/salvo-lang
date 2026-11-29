// [op-optional-operand] [interp-no-none] Optionals at operators and in
// interpolation.

// [op-optional-operand] An operator is its call: with no function taking a
// possibly-`None` operand (or `None` itself), the call has no overload, and
// the refusal says to narrow it (or test it with `is None`). std's `eq` over
// two optionals makes `==` legal when both sides are one type's optionals.
fn optional_operands() -> None {
    let maybe: Int? = None
    //~ error[call-resolve:no-overload]
    let _a = maybe + 1
    //~ error[call-resolve:no-overload]
    let _b = maybe < 2
    //~ error[call-resolve:no-overload]
    let _c = maybe == "x"
    //~ error[call-resolve:no-overload]
    let _d = 1 - maybe
    //~ error[call-resolve:no-overload]
    let _e = None * 2
    //~ error[call-resolve:no-overload]
    let _f = -maybe
    let _g = maybe == None
    let s: Str? = None
    let _h = "x" == s
    let _i = s != None
}

// [op-optional-operand] [op-unique-shape] A type of your own takes optional
// operands by declaring the functions in its own file.
struct Word {
    text: Str
}

fn eq(a: Word, b: Str?) [] -> Bool => a, b {
    if b is Str s {
        return a.text == s
    }
    return false
}

fn plus(a: Word, b: Int?) [] -> Word => a {
    return Word { text: a.text }
}

fn optional_operands_with_a_function() -> None {
    let w = Word { text: "x" }
    let s: Str? = None
    let _a = w == s
    let _b = w != s
    let _c = w + None
    let n: Int? = 2
    let _d = w + n
}

// Narrowing or asserting makes the operand legal.
fn narrowed_operands() -> None {
    let maybe: Int? = None
    if maybe is Int m {
        let _a = m + 1
        let _b = m < 2
    }
    let _c = (maybe ?: unreachable!()) + 1
}

// [op-arm-eq] Equality against a value matching one arm is legal without
// narrowing: the checker reduces it to an arm test plus a comparison.
fn equality_against_a_matching_arm() -> None {
    let maybe: Int? = None
    let _a = maybe == 3
    let _b = maybe != 3
}

struct Person {
    name: Str,
    surname: Str? = None
}

// [interp-no-none] Interpolating a possibly-`None` value is an error —
// including a struct field, which does not flow-narrow [is-narrowing].
fn interpolating_an_optional() -> None {
    let maybe: Int? = None
    let p = Person {name: "Ada"}
    //~ error[interp-no-none:optional-value]
    let _a = "${maybe}"
    //~ error[interp-no-none:optional-value]
    let _b = "${p.surname}"
    //~ error[interp-no-none:none-value]
    let _c = "${None}"
}

// [interp-no-none] The `is`-binding and `!` forms interpolate fine — and this
// is exactly the docs/language/ nullability idiom.
fn interpolating_a_narrowed_optional() -> None {
    let p = Person {name: "Ada", surname: "L"}
    if p.surname is Str surname {
        let _a = "${p.name} ${surname}"
    }
    let _b = "${p.surname ?: unreachable!()}"
}
