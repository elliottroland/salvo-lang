// [rs-fn-field] A fn parameter kept past the call: stored by a closure in a
// writable argument, handed to a callee that keeps it, or returned through
// a local. The Rust backend takes such a fn's callbacks owned, as it does
// for a fn returning one.

//--- a_closure_over_a_fn_parameter_is_stored_in_an_argument
struct P { name: Str }

fn to_str(p: P) -> Str => p {
    return p.name
}

fn stash<T>(x: T, out: Mut List<() -> Str>, ?to_str: (x: T) -> Str) -> None => !x, out: Mut {
    add(out, () -> to_str(x))
}

fn main() [use] -> None {
    use StdConsole()
    let thunks = Mut List<() -> Str>()
    stash(P { name: "a" }, thunks)
    stash("b", thunks)
    for t in thunks {
        println(t())
    }
}
//= stdout
//= a
//= b

//--- a_consumed_fn_parameter_is_handed_to_a_keeping_callee
fn keeper(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    return f
}

fn caller(g: (x: Int) -> Int) -> Int => !g {
    let k = keeper(g)
    return k(2)
}

fn main() [use] -> None {
    use StdConsole()
    println(caller((x) -> x + 1))
}
//= stdout
//= 3

//--- a_fn_parameter_is_returned_through_a_local
fn ret(f: (x: Int) -> Int) -> (x: Int) -> Int => !f {
    let g = f
    return g
}

fn main() [use] -> None {
    use StdConsole()
    let a = ret((x) -> x + 1)
    println(a(1))
}
//= stdout
//= 2

//--- a_returned_closure_over_a_kept_implicit
fn later<T>(x: T, ?to_str: (v: T) -> Str) -> () -> Str => x {
    return () -> to_str(x)
}

fn main() [use] -> None {
    use StdConsole()
    let f = later("b")
    println(f())
}
//= stdout
//= b
