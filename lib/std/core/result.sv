// The result of a function that can fail: [Result], whose `Ok` arm holds the
// success and whose `Err` arm the failure. A function that can fail returns
// `Result<T, E>`, written out as the set `Ok T | Err E` just as well, and its
// caller tells the arms apart with `is` or `when`, as on any union.
//
// `Result<T, ...E>` is a named union with a row: `Result<Int, Str>` is
// `Ok Int | Err Str`, `Result<Int, ParseError | HttpError>` has one `Err` arm
// per member, and `Result<Int>` (no error type) is its `Ok` arm alone. `Err`
// is marked with `?`, so `?:`, `?.` and `?>` take it out: `r ?: 0` is the
// success or `0`, and `r ?: return _` hands the failure to the caller. A
// result composes like any union (`Ok Int | Err Str | None` is a
// `Result<Int, Str>?`).
//
// ```
// fn parse_port(s: Str) [] -> Ok Int | Err Str => s {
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
// what keeps the arms of `Ok Str | Err Str` apart even though both hold a
// string. At run time a result is one value of its union, its arm recorded
// beside the payload.
//
// **Passing a failure on.** `?:` keeps every arm but `Err` and runs its right
// side otherwise, with `_` standing for the `Err` arm, so a function can
// unwrap the success and hand the failure to its own caller in one line:
//
// ```
// fn parse_port(s: Str) [] -> Ok Int | Err Str => s {
//     let n = parse_int(s)
//     if n is None {
//         return Err "not a number: ${s}"
//     }
//     return Ok(n)
// }
//
// fn next_port(s: Str) [] -> Ok Int | Err Str => s {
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
// `Ok T | Errs NonEmpty List<E>`: [errs] makes a failure from one error, and
// [both] and [map2] combine two outcomes, collecting the errors of both
// sides when both failed.
//
// ```
// fn port(s: Str) [] -> Ok Int | Errs NonEmpty List<Str> => s {
//     let n = parse_int(s)
//     if n is None {
//         return errs("not a port: ${s}")
//     }
//     return Ok(n)
// }
//
// fn name(s: Str) [] -> Ok Str | Errs NonEmpty List<Str> => !s {
//     if size(s) == 0 {
//         return errs("empty name")
//     }
//     return Ok(s)
// }
//
// fn address(p: Str, n: Str) [] -> Ok Str | Errs NonEmpty List<Str> => p, !n {
//     return map2(port(p), name(n), (pt: Int, nm: Str) -> "${nm}:${pt}")
//     // for ("x", ""): Errs ["not a port: x", "empty name"]
// }
// ```
//
// For a failure that should leave several frames at once instead of being
// returned from each, see [std.throw].
// @compilerrules [result-type, qual-result-tags, mod-used-only]

// The success claim: `Ok T` is a `T` that a function answered as its
// successful result, made by [ok] or [Ok]. A value carrying it enters the
// `Ok` arm of a [Result]; on a union that is no `Result` (`Ok T | End |
// Err E`) it is the claim that tells the arm apart.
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
// fn half(n: Int) [] -> Ok Int | Err Str => n {
//     if n % 2 != 0 {
//         return err("odd: ${n}")
//     }
//     return ok(n / 2)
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
// `Result<Int, Str>` is the union `Ok Int | Err Str`, and that set written
// out names it. `Err` is the `?` arm, so a `?:` takes it out. With two or
// more error types the row is a free union, one `Err` arm per member
// (`Result<Int, ParseError | HttpError>`); with none, `Result<Int>` is the
// `Ok` arm alone. The result holds a linear value when its `T` or an error
// type is linear.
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

export fn eq<T, E>(a: Ok T | Err E, b: Ok T | Err E, ?eq: (T, T) -> Bool, ?eq: (E, E) -> Bool) -> Bool => a, b {
    return when {
        a is Ok && b is Ok { eq(a, b) }
        a is Err && b is Err { eq(a, b) }
        else { false }
    }
}

// The failure arm of an accumulating outcome: `Errs NonEmpty List<E>` holds
// every error found, at least one, in the order they were found. Made by
// [errs] or [Errs].
//
// Where a result's `Err E` stops at the first failure, the outcome
// `Ok T | Errs NonEmpty List<E>` lets a validation report everything wrong
// at once: [both] and [map2] keep collecting after one side has failed.
// @compilerrules [type-result-errs]
export provenance qualifier Errs<T> for T

// The failure arm of an accumulating outcome, holding one error.
//
// ```
// fn positive(n: Int) [] -> Ok Int | Errs NonEmpty List<Str> => n {
//     if n <= 0 {
//         return errs("not positive: ${n}")
//     }
//     return Ok(n)
// }
// ```
//
// @param first  the error, moved into a new one-element list
// @compilerrules [type-result-errs]
export fn errs<E>(first: E) [] -> +Errs NonEmpty List<E> => !first {
    return List(first)
}

// Tags a value as the failure arm of an accumulating outcome, for a
// non-empty list of errors already gathered: `Errs(List(a, b))`.
// @compilerrules [type-result-errs]
export fn Errs<T canbe linear>(value: T) [] -> +Errs T => !value {
    return value
}

// Both outcomes' values as a pair, or every error either one holds.
//
// When both sides failed, the result holds `a`'s errors and then `b`'s,
// copied into one new list.
//
// ```
// fn checked_pair(a: Ok Int | Errs NonEmpty List<Str>, b: Ok Int | Errs NonEmpty List<Str>) [] -> Ok (Int, Int) | Errs NonEmpty List<Str>
// => !a, !b {
//     return both(a, b)
// }
// ```
//
// @param copy  found at the call site: copies one error
// @returns     `Ok((a, b))` when both succeeded; otherwise the errors
// @compilerrules [type-result-errs]
export fn both<A, B, E>(
    a: Ok A | Errs NonEmpty List<E>,
    b: Ok B | Errs NonEmpty List<E>,
    ?copy: (v: E) -> E
) [] -> Ok (A, B) | Errs NonEmpty List<E>
=> !a, !b {
    when a {
        is Ok {
            when b {
                is Ok {
                    return Ok((a, b))
                }
                is Errs {
                    return Errs(b)
                }
            }
        }
        is Errs {
            when b {
                is Ok {
                    return Errs(a)
                }
                is Errs {
                    return Errs(joined(a, b))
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
    a: Ok A | Errs NonEmpty List<E>,
    b: Ok B | Errs NonEmpty List<E>,
    f: (x: A, y: B) [Fx] -> C,
    ?copy: (v: E) -> E
) -> Ok C | Errs NonEmpty List<E>
=> !a, !b, f =>[f] !x, !y {
    when a {
        is Ok {
            when b {
                is Ok {
                    return Ok(f(a, b))
                }
                is Errs {
                    return Errs(b)
                }
            }
        }
        is Errs {
            when b {
                is Ok {
                    return Errs(a)
                }
                is Errs {
                    return Errs(joined(a, b))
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
