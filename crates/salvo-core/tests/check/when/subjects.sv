// A `when` over a union subject: it must be exhaustive over the arms, and
// its subject must be a union.

//--- when_must_be_exhaustive
// [when-exhaustive]
export qualifier Ok<T> for T
export qualifier Err<T> for T

export type OkOrErr = Ok Int | Err Str

export fn f(x: OkOrErr) -> Int {
    //~ error[when-exhaustive:missing-arms]
    let v = when x {
        is Ok {
            1
        }
    }
    return v
}

//--- when_requires_union_subject
// [when-union-subject]
export fn f(x: Int) -> None {
    //~ error[when-union-subject:not-a-union]
    when x {
        is Int {
            x
        }
    }
}

//--- a_refused_subject_still_binds_its_arms_names
// [when-union-subject] [type-unknown-lenient] A refused subject is one
// mistake: each arm's name is bound, at a type nothing could infer, so its
// reads report nothing more.
fn step(n: Int) [] -> Int | Str {
    if n > 0 {
        return "s"
    }
    return n
}

export fn f(x: Int) -> Int {
    //~ error[when-union-subject:not-a-union]
    when x {
        is Int i {
            return i
        }
    }
    //~ error[when-union-subject:not-a-variable]
    when step(x) {
        is Str s {
            return size(s)
        }
        is Int n {
            return n
        }
    }
    return 0
}

type IntOrStr = Int | Str

//--- when_field_subject_is_rejected
// [when-union-subject] `when` still requires a plain variable subject.
export qualifier Okay<T> for T

//~ error[deduce-default:kept-by-default-moved]
export fn ok<T>(value: T) -> +Okay T {
    return value
}

export type OkayOrStr = Okay Int | Str

export struct Holder {
    result: OkayOrStr
}

export fn main() [use] -> None {
    use StdConsole
    let h = Holder {result: ok(1)}
    //~ error[when-union-subject:not-a-variable]
    when h.result {
        is Okay {
            println("ok")
        }
        is Str {
            println("str")
        }
    }
}
