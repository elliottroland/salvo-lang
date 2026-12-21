// A named union lowers to an enum of its own, a variant per tag
// [rs-union-enum]; a union that must stay positional lowers to a positional
// enum, one file per arity under `unions/`.

//--- unions_emit_enums
// [rs-union-enum] [rs-union-enums] [type-union-arm-identity]
// A declared union is its own enum, its variants named by its tags.
//~ emits: pub enum Precise {
//~|     Yes(String),
//~|     NoStr(String),
//~|     NoBool(bool),
//~|}
//~ !emits: crate::unions::Union3
type Precise = Yes Str | NoStr Str | NoBool Bool

fn parse_age(input: Int) -> Result<Int, Str> {
    if input >= 0 {
        // Wrap at return boundaries, positional arm identity.
        //~ emits: return crate::std_core_result::Result::Ok(input);
        return Ok(input)
    }
    //~ emits: return crate::std_core_result::Result::Err(String::from("negative age"), crate::trace::Trace::none());
    return Err("negative age")
}

// `when` lowers to an arm test per branch, each with its narrowed read
// borrowed out of the enum the kept parameter borrows [rs-union-enum].
//~ emits: pub fn describe(result: &crate::std_core_result::Result<i32, String>) -> String
fn describe(result: Result<Int, Str>) -> Str {
    //~ emits: if matches!(result, crate::std_core_result::Result::Ok(_))
    //~ emits: match &result { crate::std_core_result::Result::Ok(__v_) => *__v_, _ => unreachable!() }
    let msg = when result {
        is Ok result_ok {
            "age ${result_ok}"
        }
        is Err result_err {
            "error: ${result_err}"
        }
    }
    return msg
}

fn main() [use] -> None {
    use StdConsole
    let good = parse_age(36)
    println(describe(good))
    let bad = parse_age(-1)
    println(describe(bad))

    let precise: Precise = Yes "yes"
    // Precise `is NoStr` tests a single arm.
    //~ emits: matches!(precise, crate::Precise::NoStr(_))
    if precise is NoStr precise_nostr {
        println("err str: ${precise_nostr}")
    //~ emits: matches!(precise, crate::Precise::Yes(_))
    } elif precise is Yes precise_yes {
        println("ok: ${precise_yes}")
    } elif precise is NoBool precise_nobool {
        println("err bool: ${precise_nobool}")
    }

    let value = when good {
        is Ok g {
            g
        }
        is Err {
            return
        }
    }
    println("value plus one is ${value + 1}")
}

//--- union_coercion_in_array_tuple_lambda
// [type-union] Constructor arguments, tuple elements and lambda tail returns
// receive expected types, so union wrapping is recorded and emitted.
// Also covers: a fn-type `let` annotation is dropped in Rust
// (`impl Trait` is invalid on bindings [fn-contract]).
qualifier Okay<T> for T
qualifier Error<T> for T

type Outcome = Okay Int | Error Str

fn tag_ok<T>(value: T) -> +Okay T
=> !value {
    return value
}

fn tag_err<T>(value: T) -> +Error T
=> !value {
    return value
}

fn describe(r: Outcome) -> Str {
    when r {
        is Okay r_okay {
            return "ok ${r_okay}"
        }
        is Error r_error {
            return "err ${r_error}"
        }
    }
}

fn main() [use] -> None {
    use StdConsole
    // [col-no-literal] A variadic constructor does not yet coerce
    // differently-armed arguments into an explicit union `T`, so the second
    // arm is coerced at its own binding.
    //~ emits: crate::Outcome::Str(crate::tag_err::<String>(String::from("a")))
    let second: Outcome = tag_err("a")
    //~ emits: crate::Outcome::Int(crate::tag_ok::<i32>(1i32))
    let arr: List<Outcome> = List<Outcome>(tag_ok(1), second)
    for x in arr {
        println(describe(copy(x)))
    }
    //~ emits: crate::Outcome::Int(crate::tag_ok::<i32>(2i32))
    let tup: (Str, Outcome) = ("t", tag_ok(2))
    let (label, r) = tup
    println(describe(r))
    // The fn-type let annotation is dropped.
    //~ emits: let mut make = 
    let make: (flag: Bool) -> Outcome = (flag: Bool) -> {
        //~ emits: crate::Outcome::Int(crate::tag_ok::<i32>(3i32))
        return if flag { tag_ok(3) } else { tag_err("b") }
    }
    println(describe(make(true)))
    println(describe(make(false)))
}

//--- field_subject_is_lowers_to_union_test
// [is-narrowing] [is-binding] Field subjects get the same union-test
// lowering as identifier subjects, and narrow like them [flow-place];
// both backends must agree with the checker's arm-test lowering.
struct Holder {
    result: Result<Int, Str>
}

fn main() [use] -> None {
    use StdConsole
    let h = Holder {result: Ok(1)}
    //~ emits: matches!(h.result, crate::std_core_result::Result::Ok(_))
    if h.result is Ok r {
        println("ok ${r}")
    }
    if h.result is Ok plain {
        println("plain ${plain}")
    }
    let h2 = Holder {result: Err("bad")}
    if h2.result is Err e {
        println("err ${e}")
    }
}
