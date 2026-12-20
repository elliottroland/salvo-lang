// [union-row] A function generic over a row may take a parameter of the bare row type (`x: ...E`):
// the argument is one member's value, lifted in at the call; the body only hands it on, as a tag's
// payload (`Err x`), to `throw(x)` or to another `...E` parameter, and any other read is
// `union-row:value-use`. A `...E` anywhere else is `union-row:spread-position`.

//--- a_row_value_is_handed_on
import std/throw/

struct A { x: Int }
struct B { y: Int }

fn wrap<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    return Err x
}

fn wrap_call<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    return Err(x)
}

fn pass<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    return wrap(x)
}

fn pass_dotted<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    return x.wrap()
}

fn rethrow<...E>(x: ...E) [Throw<...E>] -> Int => !x {
    throw(x)
}

fn kept<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    let r: Result<Int, ...E> = Err x
    return r
}

fn uses() [] -> Int {
    let r: Result<Int, A | B> = wrap(A { x: 1 })
    let _a = wrap(A { x: 1 })
    //~ type[Result<Int, A>]
    type?(_a)
    let _s = wrap<Str>("one")
    //~ type[Result<Int, Str>]
    type?(_s)
    let _t = pass(B { y: 2 })
    let _k = kept(3)
    let _c = wrap_call(4)
    return r ?: 0
}

//--- a_row_value_is_no_value_of_its_own
struct A { x: Int }

fn generic<T>(t: T) [] -> Int => t { return 1 }

fn probe<...E>(x: ...E) [] -> Int => x {
    //~ error[union-row:value-use]
    if x is A {
        return 1
    }
    return 0
}

fn copied<...E>(x: ...E) [] -> Result<Int, ...E> => !x {
    //~ error[union-row:value-use]
    let y = x
    return Err y
}

fn passed<...E>(x: ...E) [] -> Int => x {
    //~ error[union-row:value-use]
    return generic(x)
}

fn dotted<...E>(x: ...E) [] -> Int => x {
    //~ error[union-row:value-use]
    return x.generic()
}

fn listed<...E>(x: ...E) [] -> Int => !x {
    //~ error[union-row:value-use]
    let _l = List(x)
    return 0
}

//--- a_spread_goes_only_where_a_row_goes
//~ error[union-row:spread-position]
fn answer<...E>(r: Result<Int, ...E>) [] -> ...E => !r {
    //~ warning[assert-fn:todo]
    return todo!()
}

//~ error[union-row:spread-position]
fn plain<T>(x: ...T) [] -> Int => x { return 1 }
