// [union-row] A parameter of the bare row type (`x: ...E`) takes one member's value, lifted in at the
// call, and the body hands it on: into a `Result`'s `Err` arm, to `throw`, or to another such
// parameter. Both backends.

//--- a_row_value_is_handed_on
import std/throw/

struct A { x: Int }
struct B { y: Int }

fn wrap<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    return Err x
}

fn rethrow<...E>(x: ...E) [Throw<...E>] -> Int => !x {
    throw(x)
}

fn pass<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    return wrap(x)
}

fn main() [use] -> None {
    use StdConsole()
    let r: Result<Int, A | B> = wrap(A { x: 1 })
    when r {
        is Ok { println("ok") }
        is A { println("A ${r.x}") }
        is B { println("B ${r.y}") }
    }
    let s = wrap<Str>("hi")
    when s {
        is Ok { println("ok") }
        is Err s_err { println("err ${s_err}") }
    }
    let t = try { rethrow<Str>("t") }
    when t {
        is Ok { println("ok") }
        is Err t_err { println("thrown ${t_err}") }
    }
    let u: Result<Int, A | B> = pass(B { y: 2 })
    when u {
        is Ok { println("ok") }
        is A { println("A ${u.x}") }
        is B { println("B ${u.y}") }
    }
}
//= stdout
//= A 1
//= err hi
//= thrown t
//= B 2
