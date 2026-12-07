// [option] A nested optional is refused at code generation, loudly, until the
// backend spells one: a value whose type holds one, and a call that makes its
// callee's `T?` one.

//--- a_written_nested_optional_is_refused
fn depth(x: Int??) [] -> Int => x {
    //~ refused[option:nested-not-yet]
    if x is None {
        return 0
    }
    return 1
}

fn main() [use] -> None {
    use StdConsole()
    println("${depth(None)}")
}

//--- a_generic_optional_at_an_optional_is_refused
fn some<T>(x: T) [] -> T? => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let v: Int? = 3
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let w = some(v)
    println("${w is None}")
}

//--- an_optional_written_as_a_union_with_none_at_an_optional_is_refused
fn maybe<T>(x: T) [] -> T | None => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let v: Int? = 3
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let w = maybe(v)
    println("${w is None}")
}

//--- an_option_at_an_optional_is_refused
fn wrap<T>(x: T) [] -> Option<T> => !x {
    return x
}

fn main() [use] -> None {
    use StdConsole()
    let v: Int? = None
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let w = wrap(v)
    println("${w is None}")
}

//--- a_std_lookup_at_an_optional_element_is_refused
fn main() [use] -> None {
    use StdConsole()
    let m: Map<Str, Int?> = Map()
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    let g = m.get("a")
    println("${g is None}")
}

//--- a_generic_struct_field_at_an_optional_is_refused
struct Slot<T> {
    v: T?
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    let s = Slot<Int?> { v: n }
    //~ refused[option:nested-not-yet]
    println("${s.v is None}")
}

//--- a_generic_body_that_holds_its_type_variable_under_an_optional_is_refused
// The `T?` is in the body only: the call at an optional `T` makes it a nested optional.
fn absent<T>(x: T) [] -> Bool => x {
    let y: T? = x
    return y is None
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    println("${absent(n)}")
}

//--- a_generic_struct_read_in_a_generic_body_is_refused
struct Slot<T> {
    v: T?
}

fn empty<T>(s: Slot<T>) [] -> Bool => s {
    return s.v is None
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    //~ refused[option:nested-not-yet]
    println("${empty(Slot<Int?> { v: n })}")
}

//--- a_generic_callee_that_holds_its_type_variable_under_an_optional_is_refused
fn absent<T>(x: T) [] -> Bool => x {
    let y: T? = x
    return y is None
}

fn through<U>(u: U) [] -> Bool => u {
    return absent(u)
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    println("${through(n)}")
}

//--- a_tag_over_an_optional_payload_through_a_generic_body_is_refused
type Verdict<T> = Good T

fn absent<T>(x: T) [] -> Bool => x {
    let y: T? = x
    return y is None
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    println("${absent(Good n)}")
}

//--- some_over_a_value_that_may_be_none_is_refused
fn main() [use] -> None {
    use StdConsole()
    let v: Int? = None
    //~ refused[option:nested-not-yet]
    let w = Some v
    //~ refused[option:nested-not-yet]
    let s = Some None
    println("${w is None} ${s is None}")
}

//--- flat_is_refused_until_a_backend_spells_its_signature
fn main() [use] -> None {
    use StdConsole()
    let v: Int? = 3
    //~ refused[option:nested-not-yet]
    let f = flat(v)
    println("${f ?: 0}")
}

//--- a_tag_over_an_optional_payload_beside_none_is_refused
type Verdict<T> = Good T

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    let g: Good (Int?) | None = Good n
    println("${g is None}")
}

//--- a_field_of_a_nested_optional_is_refused
struct S {
    //~ refused[option:nested-not-yet]
    v: Int??
}

fn main() [use] -> None {
    use StdConsole()
    let s = S { v: None }
    //~ refused[option:nested-not-yet]
    println("${s.v is None}")
}

//--- a_tag_over_an_optional_payload_is_no_optional
// `Held Int?` is the tag over `Int?`: one level of `None`, emitted as today.
type Slot = Held Int? | Empty

fn show(s: Slot) [] -> Str => s {
    return when s {
        is Held {
            let v: Int? = s
            "held ${v ?: -1}"
        }
        is Empty { "empty" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    println(show(Held n))
    println(show(Held 3))
    println(show(Empty))
}

//--- a_generic_fn_value_that_holds_its_type_variable_under_an_optional_is_refused
fn absent<T>(x: T) [] -> Bool => x {
    let y: T? = x
    return y is None
}

fn apply(f: (x: Int?) -> Bool, v: Int?) [] -> Bool => f, v {
    return f(v)
}

fn main() [use] -> None {
    use StdConsole()
    let n: Int? = None
    //~ refused[option:nested-not-yet]
    println("${apply(absent, n)}")
}

//--- a_named_union_whose_arm_nests_at_its_argument_is_refused
type Boxed<T> = Held T? | Bare

//~ refused[option:nested-not-yet]
fn g(b: Boxed<Int?>) [] -> Int => b {
    return 0
}

fn main() [use] -> None {
    use StdConsole()
    println("${g(Bare)}")
}
