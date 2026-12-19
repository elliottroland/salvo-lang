// The result of a function that can fail: [Result], whose `Ok` arm holds the
// success and whose `Err` arm the failure. A function that can fail returns
// `Result<T, E>`, and its caller tells the arms apart with `is` or `when`, as
// on any union.
//
// `Result<T, ...E>` is a named union with a row: `Result<Int, Str>` holds an
// `Ok Int` or an `Err Str`, `Result<Int, ParseError | HttpError>` has one
// `Err` arm per member, and `Result<Int>` (no error type) is its `Ok` arm
// alone. `Err` is marked with `?`, so `?:`, `?.` and `?>` take it out: `r ?: 0`
// is the success or `0`, and `r ?: return _` hands the failure to the caller.
// A result composes like any union: `Result<Int, Str>?` adds `None`.
//
// ```
// fn parse_port(s: Str) [] -> Result<Int, Str> => s {
//     let n = parse_int(s)
//     if n is Some i {
//         return Ok(i)
//     }
//     return Err "not a number: ${s}"
// }
//
// fn main() [use] -> None {
//     use StdConsole()
//     let r = parse_port("8080")
//     when r {
//         is Ok r_ok { println("port ${r_ok}") }                // port 8080
//         is Err r_err { println("bad port: ${r_err}") }
//     }
// }
// ```
//
// **Narrowing reads the payload.** After `is Ok` the value is the one-arm
// subset `Result.Ok Int`, which passes where an `Int` is wanted; the tag is
// what keeps the arms of `Result<Str, Str>` apart even though both hold a
// string. At run time a result is one value of its union, its arm recorded
// beside the payload.
//
// **Passing a failure on.** `?:` keeps every arm but `Err` and runs its right
// side otherwise, with `_` standing for the `Err` arm, so a function can
// unwrap the success and hand the failure to its own caller in one line:
//
// ```
// fn parse_port(s: Str) [] -> Result<Int, Str> => s {
//     let n = parse_int(s)
//     if n is Some i {
//         return Ok(i)
//     }
//     return Err "not a number: ${s}"
// }
//
// fn next_port(s: Str) [] -> Result<Int, Str> => s {
//     let p = parse_port(s) ?: return _
//     return Ok(p + 1)
// }
// ```
//
// **The constructors.** `Ok x` and `Err e` apply the tags where the type is
// known (a return, an annotated `let`, a branch of one); `Ok(x)` and
// `Err(e)` are the same application.
//
// **Every error, not the first.** A result stops at its first failure, and so
// does `throw`. When a user should see every problem at once (each bad flag,
// each invalid row), use the accumulating outcome
// `Result<T, NonEmpty List<E>>`: its `Err` holds every error found, and
// [both] and [map2] combine two outcomes, collecting the errors of both
// sides when both failed.
//
// ```
// fn port(s: Str) [] -> Result<Int, NonEmpty List<Str>> => s {
//     let n = parse_int(s)
//     if n is Some i {
//         return Ok(i)
//     }
//     return Err(List("not a port: ${s}"))
// }
//
// fn name(s: Str) [] -> Result<Str, NonEmpty List<Str>> => !s {
//     if size(s) == 0 {
//         return Err(List("empty name"))
//     }
//     return Ok(s)
// }
//
// fn address(p: Str, n: Str) [] -> Result<Str, NonEmpty List<Str>> => p, !n {
//     return map2(port(p), name(n), (pt: Int, nm: Str) -> "${nm}:${pt}")
//     // for ("x", ""): Err ["not a port: x", "empty name"]
// }
// ```
//
// For a failure that should leave several frames at once instead of being
// returned from each, see [std/throw/].
// @compilerrules [result-type, qual-result-tags, mod-used-only]

// The result of a function that can fail: `Ok T` on success, or `Err E` for
// each type `E` of the row on failure.
//
// `Result<Int, Str>` holds an `Ok Int` or an `Err Str`, and a set written
// `Ok Int | Err Str` names it. `Err` is the `?` arm, so a `?:` takes it
// out. With two or more error types the row is a free union, one `Err` arm
// per member (`Result<Int, ParseError | HttpError>`); with none,
// `Result<Int>` is the `Ok` arm alone. The result holds a linear value when
// its `T` or an error type is linear.
//
// ```
// fn half(n: Int) [] -> Result<Int, Str> {
//     if n % 2 != 0 {
//         return Err "odd: ${n}"
//     }
//     return Ok(n / 2)
// }
//
// fn quarter(n: Int) [] -> Result<Int, Str> {
//     let h = half(n) ?: return _                   // the Err goes back as it is
//     return half(h)
// }
// ```
// @compilerrules [result-type]
export type Result<T canbe linear, ...E> = Ok T ?| Err ...E

// Whether two results hold the same arm and equal payloads.
//
// @param eq  found at the call site: compares two successes, then two errors
export fn eq<T, E>(a: Result<T, E>, b: Result<T, E>, ?eq: (T, T) -> Bool, ?eq: (E, E) -> Bool) -> Bool => a, b {
    return when {
        a is Ok a_ok3 && b is Ok b_ok3 {
            eq(a_ok3, b_ok3)
        }
        a is Err a_err3 && b is Err b_err5 {
            eq(a_err3, b_err5)
        }
        else {
            false
        }
    }
}

// The text of a result: its success's text, or its error's, without the tag.
//
// A union's derived text prints the arm it holds the same way. A result whose
// error row holds several types has no `to_str`; print it per arm with `over`
// (`"${to_str(r) over *}"`).
//
// ```
// fn shown(r: Result<Int, Str>) [] -> Str => r {
//     return "${r}"                                // "3" for Ok(3), "odd" for Err "odd"
// }
// ```
//
// @param to_str  found at the call site: the text of a success, then of an error
export fn to_str<T, E>(r: Result<T, E>, ?to_str: (x: T) -> Str, ?to_str: (x: E) -> Str) [] -> Str => r {
    return when r {
        is Ok r_ok {
            to_str(r_ok)
        }
        is Err r_err {
            to_str(r_err)
        }
    }
}

// Both outcomes' values as a pair, or every error either one holds.
//
// When both sides failed, the result holds `a`'s errors and then `b`'s,
// copied into one new list.
//
// ```
// fn checked_pair(a: Result<Int, NonEmpty List<Str>>, b: Result<Int, NonEmpty List<Str>>) [] -> Result<(Int, Int), NonEmpty List<Str>>
// => !a, !b {
//     return both(a, b)
// }
// ```
//
// @param copy  found at the call site: copies one error
// @returns     `Ok((a, b))` when both succeeded; otherwise the errors
// @compilerrules [type-result-errs]
export fn both<A, B, E>(
    a: Result<A, NonEmpty List<E>>,
    b: Result<B, NonEmpty List<E>>,
    ?copy: (v: E) -> E
) [] -> Result<(A, B), NonEmpty List<E>>
=> !a, !b {
    when a {
        is Ok a_ok {
            when b {
                is Ok b_ok {
                    let x: A = a_ok
                    let y: B = b_ok
                    return Ok((x, y))
                }
                is Err b_err {
                    return Err(b_err)
                }
            }
        }
        is Err a_err {
            when b {
                is Ok {
                    return Err(a_err)
                }
                is Err b_err2 {
                    return Err(joined(a_err, b_err2))
                }
            }
        }
    }
}

// Combines two outcomes' values with a function, or answers every error
// either one holds.
//
// `f` runs only when both sides succeeded. When both failed, the result
// holds `a`'s errors and then `b`'s. The module overview has an example.
//
// @param f     combines the two values; its effects are the call's
// @param copy  found at the call site: copies one error
// @returns     `Ok(f(a, b))` when both succeeded; otherwise the errors
// @compilerrules [type-result-errs]
export fn map2<A, B, C, E, [Fx]>(
    a: Result<A, NonEmpty List<E>>,
    b: Result<B, NonEmpty List<E>>,
    f: (x: A, y: B) [Fx] -> C,
    ?copy: (v: E) -> E
) -> Result<C, NonEmpty List<E>>
=> !a, !b, f =>[f] !x, !y {
    when a {
        is Ok a_ok2 {
            when b {
                is Ok b_ok2 {
                    let x: A = a_ok2
                    let y: B = b_ok2
                    return Ok(f(x, y))
                }
                is Err b_err3 {
                    return Err(b_err3)
                }
            }
        }
        is Err a_err2 {
            when b {
                is Ok {
                    return Err(a_err2)
                }
                is Err b_err4 {
                    return Err(joined(a_err2, b_err4))
                }
            }
        }
    }
}

// Two error lists as one, `a`'s first.
fn joined<X>(a: NonEmpty List<X>, b: NonEmpty List<X>, ?copy: (v: X) -> X) [] -> NonEmpty List<X> => !a, !b {
    // Its type parameter is not `E`: a generic caller passing its own
    // `?copy` down to a callee whose parameter has the caller's name
    // misinfers it (ROADMAP §2d item 7).
    let errors: Mut List<X> = Mut List<X>()
    for e in a {
        add(errors, copy(e))
    }
    for e in b {
        add(errors, copy(e))
    }
    if errors is NonEmpty {
        return errors
    }
    unreachable!("two non-empty lists joined are not empty")
}
