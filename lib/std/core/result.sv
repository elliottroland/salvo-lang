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
//     if n is None {
//         return Err "not a number: ${s}"
//     }
//     return Ok(n)
// }
//
// fn main() [use] -> None {
//     use StdConsole()
//     let r = parse_port("8080")
//     when r {
//         is Ok { println("port ${r}") }                // port 8080
//         is Err { println("bad port: ${r}") }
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
//     if n is None {
//         return Err "not a number: ${s}"
//     }
//     return Ok(n)
// }
//
// fn next_port(s: Str) [] -> Result<Int, Str> => s {
//     let p = parse_port(s) ?: return _
//     return Ok(p + 1)
// }
// ```
//
// **The constructors.** `Ok x` and `Err e` apply the tags where the type is
// known (a return, an annotated `let`, a branch of one); [ok], [Ok], [err]
// and [Err] make a value claimed `Ok` or `Err`, which enters the arm of the
// same tag wherever a `Result` is expected.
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
//     if n is None {
//         return Err(List("not a port: ${s}"))
//     }
//     return Ok(n)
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
// returned from each, see [std.throw].
// @compilerrules [result-type, qual-result-tags, mod-used-only]

// The success claim: `Ok T` is a `T` that a function answered as its
// successful result, made by [ok] or [Ok]. A value carrying it enters the
// `Ok` arm of a [Result]; on a set of claims that is no `Result` it tells
// the arm apart.
// @compilerrules [qual-constructive, qual-ctor-same-file, qual-erasure]
// @compilerknown
export provenance qualifier Ok<T> for T
// The failure claim: `Err E` is an `E` that a function answered as its
// failure, made by [err] or [Err]. A value carrying it enters the `Err` arm
// of a [Result].
export provenance qualifier Err<T> for T

// Tags a value as the success arm of a result union.
//
// The value is moved into the result. It may be linear (a value that must be
// used exactly once): its obligation travels with it.
//
// ```
// fn half(n: Int) [] -> Result<Int, Str> => n {
//     if n % 2 != 0 {
//         return Err("odd: ${n}")
//     }
//     return Ok(n / 2)
// }
// ```
// @compilerrules [qual-ctor-fn, linear-generics]
export fn ok<T canbe linear>(value: T) [] -> +Ok T => !value {
    return value
}

// Tags a value as the failure arm of a result union. The value is moved
// into the result, as for [ok].
// @compilerrules [qual-ctor-fn]
export fn err<T canbe linear>(value: T) [] -> +Err T => !value {
    return value
}

// [ok] under the tag's own name: `Ok(value)` reads as "the `Ok` arm of this
// value". The two are the same function; use whichever reads better.
// @compilerrules [fn-type-named, qual-ctor-same-file]
export fn Ok<T canbe linear>(value: T) [] -> +Ok T => !value {
    // A type-named function whose name is a provenance qualifier (no base
    // type) carries only the tag, and is a constructor like the lowercase
    // `ok`, subject to the same same-file rule.
    return value
}

// [err] under the tag's own name: `Err(value)`.
export fn Err<T canbe linear>(value: T) [] -> +Err T => !value {
    return value
}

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
// @compilerrules [result-type, result-bridge]
export type Result<T canbe linear, ...E> = Ok T | ?Err ...E

// Whether two results hold the same arm and equal payloads.
//
// @param eq  found at the call site: compares two successes, then two errors
export fn eq<T, E>(a: Result<T, E>, b: Result<T, E>, ?eq: (T, T) -> Bool, ?eq: (E, E) -> Bool) -> Bool => a, b {
    return when {
        a is Ok && b is Ok { eq(a, b) }
        a is Err && b is Err { eq(a, b) }
        else { false }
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
        is Ok {
            when b {
                is Ok {
                    let x: A = a
                    let y: B = b
                    return Ok((x, y))
                }
                is Err {
                    return Err(b)
                }
            }
        }
        is Err {
            when b {
                is Ok {
                    return Err(a)
                }
                is Err {
                    return Err(joined(a, b))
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
        is Ok {
            when b {
                is Ok {
                    let x: A = a
                    let y: B = b
                    return Ok(f(x, y))
                }
                is Err {
                    return Err(b)
                }
            }
        }
        is Err {
            when b {
                is Ok {
                    return Err(a)
                }
                is Err {
                    return Err(joined(a, b))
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
