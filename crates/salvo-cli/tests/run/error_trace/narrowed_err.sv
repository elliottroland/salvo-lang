// [error-trace] [error-trace-store] A narrowed `Err` used whole as its `Result` keeps its trace: returned
// from an `if`, from a nested narrow, stored, held by a lambda, as a `when` arm's value, and widened into a wider row;
// an `Err` written by hand has none.
//
// Compile-and-run data ([test-run-data]). Every case prints the full text of its traces,
// so the two backends are compared by their output.

//--- narrowed_err_kept
// Both backends run this case and print the same text.
// (The traces below name lines of this file; keep the header's length.)
import std/throw/

struct A {
    n: Int
}

struct B {
    s: Str
}

fn check(n: Int) [Throw<Str>] -> Int {
    if n < 0 {
        throw("negative")
    }
    return n
}

fn fail_a() [Throw<A>] -> Int {
    throw(A { n: 1 })
}

fn returned(r: Result<Int, Str>) [] -> Result<Int, Str> => !r {
    if r is Err {
        return r
    }
    return r
}

fn nested(r: Result<Int, Str>, s: Result<Int, Str>) [] -> Result<Int, Str> => !r, !s {
    if r is Err {
        if s is Err {
            return s
        }
        return r
    }
    return s
}

fn stored(r: Result<Int, Str>) [] -> Result<Int, Str> => !r {
    if r is Err {
        let x = r
        return x
    }
    return r
}

fn in_arm(r: Result<Int, Str>) [] -> Result<Int, Str> => !r {
    return when r {
        is Err e { r }
        is Ok n { Ok(n + 1) }
    }
}

fn widened_arm(r: Result<Int, A>) [] -> Result<Int, A | B> => !r {
    return when r {
        is Err e { r }
        is Ok n { Ok(n + 1) }
    }
}

fn widened_if(r: Result<Int, A>) [] -> Result<Int, A | B> => !r {
    if r is Err {
        return r
    }
    return Ok(1)
}

fn by_hand(r: Result<Int, Str>) [] -> Result<Int, Str> => !r {
    return when r {
        is Err e { Err(e) }
        is Ok n { Ok(n) }
    }
}

fn show(r: Result<Int, Str>) [Console] -> None => !r {
    println(ErrorTrace.from(r)?.to_str() ?: "none")
    println("--")
}

fn show_wide(r: Result<Int, A | B>) [Console] -> None => !r {
    println(ErrorTrace.from(r)?.to_str() ?: "none")
    println("--")
}

fn in_lambda(r: Result<Int, Str>) [] -> Result<Int, Str> => !r {
    if r is Err {
        let f = () -> r
        return f()
    }
    return r
}

fn main() [use] {
    use StdConsole()
    let a = try { check(-1) }
    show(returned(copy(a)))
    show(nested(copy(a), copy(a)))
    show(stored(copy(a)))
    show(in_arm(copy(a)))
    show(by_hand(copy(a)))
    show(in_lambda(copy(a)))
    let w = try { fail_a() }
    show_wide(widened_arm(copy(w)))
    show_wide(widened_if(copy(w)))
}
//= stdout
//= thrown    main:15:9   in main/check
//= called    main:97:19  in main/main
//= caught    main:97:13  in main/main
//= returned  main:26:9   in main/returned
//= --
//= thrown    main:15:9   in main/check
//= called    main:97:19  in main/main
//= caught    main:97:13  in main/main
//= returned  main:34:13  in main/nested
//= --
//= thrown    main:15:9   in main/check
//= called    main:97:19  in main/main
//= caught    main:97:13  in main/main
//= returned  main:44:9   in main/stored
//= --
//= thrown    main:15:9   in main/check
//= called    main:97:19  in main/main
//= caught    main:97:13  in main/main
//= returned  main:50:5   in main/in_arm
//= --
//= returned  main:71:5  in main/by_hand
//= --
//= thrown    main:15:9   in main/check
//= called    main:97:19  in main/main
//= caught    main:97:13  in main/main
//= returned  main:89:23  in main/in_lambda.<lambda>
//= returned  main:90:9   in main/in_lambda
//= --
//= thrown    main:21:5    in main/fail_a
//= called    main:104:19  in main/main
//= caught    main:104:13  in main/main
//= returned  main:57:5    in main/widened_arm
//= --
//= thrown    main:21:5    in main/fail_a
//= called    main:104:19  in main/main
//= caught    main:104:13  in main/main
//= returned  main:65:9    in main/widened_if
//= --
