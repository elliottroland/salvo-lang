// Union wrappers: the sealed interfaces, one file per arity, and the wraps,
// arm tests and `when`s a program's unions lower to.

//--- unions_emit_sealed_wrappers
// [kt-union-set] [type-union-arm-identity]
// The M3 demo (`UNIONS_DEMO` in codegen_tests.rs): Result-style unions with
// qualifiers, `when` exhaustiveness, precise `is NoStr` checks, and flow
// narrowing.
// [kt-union-class] A named union is its own sealed interface, an arm a nested class by its tag.
//~ emits: sealed interface Precise {
//~|     val value: Any?
//~|     data class Yes(override val value: kotlin.String) : Precise
type Precise = Yes Str | NoStr Str | NoBool Bool

fn parse_age(input: Int) -> Result<Int, Str> {
    if input >= 0 {
        // Wrap at return boundaries, positional arm identity.
        //~ emits: return salvo.std.core.result.Result.Ok<Int, String>(input)
        return Ok(input)
    }
    //~ emits: return salvo.std.core.result.Result.Err<Int, String>("negative age")
    return Err("negative age")
}

fn describe(result: Result<Int, Str>) -> Str {
    // `when` lowers to a `when` over the arm tests, each arm reading the
    // payload through its narrowing binding [ir-narrow].
    //~ emits: (result is salvo.std.core.result.Result.Ok<*, *>) ->
    //~ emits: ((result as salvo.std.core.result.Result.Ok<*, *>).value as Int)
    // [when-exhaustive] An exhaustive `when` with no written `else` carries
    // an explicit unreachable fallthrough from the IR, so the emitter prints
    // it rather than synthesizing one: `else -> { throw AssertionError(...) }`
    // naming the unhandled-arm trap.
    //~ emits: else -> {
    //~ emits: unhandled union arm
    //~ !emits: IllegalStateException("salvo: unreachable arm")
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

    // Qualifier-tagged wrap picks the right arm of the 3-union.
    //~ emits: Precise.Yes("yes")
    let precise: Precise = Yes "yes"
    // Precise `is NoStr` tests a single arm; `is Yes` another.
    //~ emits: precise is Precise.NoStr
    //~ emits: precise is Precise.Yes
    if precise is NoStr precise_nostr {
        println("err str: ${precise_nostr}")
    } elif precise is Yes precise_yes {
        println("ok: ${precise_yes}")
    } elif precise is NoBool precise_nobool {
        println("err bool: ${precise_nobool}")
    }

    let value = when good {
        is Ok {
            good
        }
        is Err {
            return
        }
    }
    println("value plus one is ${value + 1}")
}

//--- union_arm_arguments_wrap_at_call_sites
// [type-union] A union-arm argument (`Ok("x")` where `Ok Str | Err Str`
// is expected) resolves and wraps into the declared union's arm at the
// call site — checker overload resolution and emitter wrapping agree.
export fn describe(v: Result<Str, Str>) -> Str {
    when v {
        is Ok {
            return "ok"
        }
        is Err {
            return "err"
        }
    }
}

export fn main() [use] -> None {
    use StdConsole
    // Positional arm identity: Ok -> first arm, Err -> second arm.
    //~ emits: describe(salvo.std.core.result.Result.Ok<String, String>("x"))
    println(describe(Ok("x")))
    //~ emits: describe(salvo.std.core.result.Result.Err<String, String>("y"))
    println(describe(Err("y")))
}

//--- union_coercion_in_array_tuple_lambda
// [kt-union-set] No positional union is emitted: a union no declaration names is a set's interface.
//~ !emits: salvo.Union
// [type-union] Constructor arguments, tuple elements and lambda tail returns
// receive expected types, so union wrapping is recorded and emitted.
// (`NESTED_COERCION_DEMO` in codegen_tests.rs.)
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
    //~ emits: Outcome.Str(salvo.main.tagErr("a"))
    let second: Outcome = tag_err("a")
    // [col-no-literal] `List<Outcome>(…)` is a call to the constructor, with the
    // coercion wrapper on the argument; the second arm is wrapped at its
    // own binding.
    //~ emits: salvo.std.core.list.List__T_TArray_(Outcome.Int(salvo.main.tagOk(1)), mutableListOf<Outcome>(second))
    let arr: List<Outcome> = List<Outcome>(tag_ok(1), second)
    for x in arr {
        println(describe(copy(x)))
    }
    //~ emits: kotlin.Pair("t", Outcome.Int(salvo.main.tagOk(2)))
    let tup: (Str, Outcome) = ("t", tag_ok(2))
    let (label, r) = tup
    println(describe(r))
    let make: (flag: Bool) -> Outcome = (flag: Bool) -> {
        //~ emits: Outcome.Int(salvo.main.tagOk(3))
        return if flag { tag_ok(3) } else { tag_err("b") }
    }
    println(describe(make(true)))
    println(describe(make(false)))
}
