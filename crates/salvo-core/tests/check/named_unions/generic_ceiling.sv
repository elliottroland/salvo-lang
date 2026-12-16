// [result-type] [union-generic] Generic code over std's `Result`: a parameter written
// `Result<T, E>` or as the set `Ok T | Err E` binds `T` and `E` from the argument's ceiling.

//--- generic_functions_over_result
fn or_else<T, E>(r: Result<T, E>, d: T) [] -> T => !r, !d {
    if r is Ok r_ok {
        return r_ok
    }
    return d
}

fn written<T, E>(r: Result<T, E>, d: T) [] -> T => !r, !d {
    return r ?: d
}

fn half(n: Int) [] -> Result<Int, Str> {
    return Ok(n)
}

fn uses() [] -> Int {
    let a = or_else(half(2), 0)
    //~ type[Int]
    type?(a)
    let b = written(half(3), 1)
    //~ type[Int]
    type?(b)
    let x: Result<Str, Int> = Ok("x")
    let _c = or_else(x, "y")
    //~ type[Str]
    type?(_c)
    return a + b
}

//--- a_row_takes_a_linear_member_without_canbe
// [result-type] A row parameter holds its members whatever they are: a user union with a row
// takes a linear member at the row with no `canbe linear` written, and the value owes it.
linear struct Lines { name: Str }

type Out<T, ...E> = Done T ?| Fail ...E

fn close(l: Lines) [] -> None => !l {}

fn fail() [] -> Out<Int, Lines> {
    return Fail(Lines { name: "a" })
}

fn settles() [] -> Int {
    let o = fail()
    when o {
        is Fail o_fail {
            close(o_fail)
            return 0
        }
        is Done o_done {
            return o_done
        }
    }
}

fn leaks() [] -> None {
    //~ error[ir-linear-check:leak-at-exit]
    let _o = fail()
}
