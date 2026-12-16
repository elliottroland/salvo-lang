// union coercion inside arrays/tuples/lambda returns
//
// Compile-and-run data ([test-run-data]), moved from the codegen tests.

//--- nested_coercion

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
    let second: Outcome = tag_err("a")
    let arr: List<Outcome> = List<Outcome>(tag_ok(1), second)
    for x in arr {
        println(describe(copy(x)))
    }
    let tup: (Str, Outcome) = ("t", tag_ok(2))
    let (label, r) = tup
    println(describe(r))
    let make: (flag: Bool) -> Outcome = (flag: Bool) -> {
        return if flag { tag_ok(3) } else { tag_err("b") }
    }
    println(describe(make(true)))
    println(describe(make(false)))
}
//= stdout
//= ok 1
//= err a
//= ok 2
//= ok 3
//= err b
