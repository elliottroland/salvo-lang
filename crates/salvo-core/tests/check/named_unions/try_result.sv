// [throw-try] `try { … }` has type `Result<T, M>`: `M` is the set of the types its body throws, one
// type bare, several a free union of named types, which is no set when a member is a plain type
// (`throw-try:no-free-union`, asking for a named union).

//--- one_type_is_the_error
import std/throw/

fn f(n: Int) [Throw<Str>] -> Int {
    if n > 1 {
        throw("big")
    }
    return n
}

fn main() [] -> Int {
    let _r = try { f(2) }
    //~ type[Result<Int, Str>]
    type?(_r)
    let s: Result<Int, Str> = try { f(1) }
    return s ?: return 0
}

//--- several_structs_collect_into_a_free_union
import std/throw/

struct A { x: Int }
struct B { y: Int }

fn a(n: Int) [Throw<A>] -> Int {
    if n > 1 {
        throw(A { x: n })
    }
    return n
}

fn b(n: Int) [Throw<B>] -> Int {
    if n > 1 {
        throw(B { y: n })
    }
    return n
}

fn main() [] -> Int {
    let r = try { a(1) + b(2) }
    //~ type[Result<Int, A | B>]
    type?(r)
    let t: Result<Int, B | A> = r
    return t ?: return 0
}

//--- a_named_union_row_is_the_error
import std/throw/

type Failure = Text Str | Num Int

fn g(n: Int) [Throw<Failure>] -> Int {
    if n > 1 {
        throw(Num n)
    }
    throw(Text "none")
}

fn main() [] -> Int {
    let _r = try { g(2) }
    //~ type[Result<Int, Failure>]
    type?(_r)
    return 0
}

//--- plain_types_form_no_free_union
import std/throw/

fn s(n: Int) [Throw<Str>] -> Int {
    if n > 1 {
        throw("big")
    }
    return n
}

fn i(n: Int) [Throw<Int>] -> Int {
    if n > 1 {
        throw(n)
    }
    return n
}

fn main() [] -> Int {
    //~ error[throw-try:no-free-union]
    let _r = try { s(1) + i(2) }
    return 0
}

//--- return_try_against_a_declared_result
import std/throw/

fn f(n: Int) [Throw<Str>] -> Int {
    if n > 1 {
        throw("big")
    }
    return n
}

fn run(n: Int) [] -> Result<Int, Str> {
    return try { f(n) }
}

//--- a_body_that_always_throws_has_an_ok_none
import std/throw/

fn f() [Throw<Str>] -> Int {
    throw("always")
}

fn main() [] -> Int {
    let _r = try {
        f()
        return 1
    }
    //~ type[Result<None, Str>]
    type?(_r)
    return 0
}
