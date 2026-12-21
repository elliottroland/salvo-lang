// [name-dot] Rust joins the segments of a dotted name with `_`, as Kotlin does: `A.bc` and `Ab.c`
// are two functions and stay two on both backends.
//
// Compile-and-run data ([test-run-data]).

//--- two_names_that_concatenate_alike

struct A { n: Int }

struct Ab { n: Int }

fn A.bc(a: A) [] -> Int {
    return a.n + 1
}

fn Ab.c(a: Ab) [] -> Int {
    return a.n + 100
}

fn main() [use] -> None {
    use StdConsole()
    println(A.bc(A { n: 1 }))
    println(Ab.c(Ab { n: 1 }))
}
//= stdout
//= 2
//= 101
