// [fn-reach] A function of a namespace is a candidate for its base name: a
// bare call, a dot call, an implicit and a name passed as a value all reach
// `Person.rank` through `rank`, and the arguments choose among the fns that
// share the name. Writing the full name (`Person.rank`) picks the one.

struct Person {
    age: Int
}

namespace Person {
    fn rank(a: Person, b: Person) -> Int {
        return a.age - b.age
    }
}

fn rank_ints(a: Int, b: Int) -> Int {
    return a - b
}

// [fn-reach] A bare call: the namespace is not written.
fn bare_call(a: Person, b: Person) [] -> Int {
    return rank(a, b)
}

// [fn-reach] A dot call reaches it too ([fn-uniform]).
fn dot_call(a: Person, b: Person) [] -> Int {
    return a.rank(b)
}

// [fn-reach] The full name picks the one fn.
fn full_name(a: Person, b: Person) [] -> Int {
    return Person.rank(a, b)
}

// [fn-reach] An implicit named `rank` is filled from the namespaced fn.
fn order<T>(a: T, b: T, ?rank: (a: T, b: T) -> Int) [] -> Int {
    return rank(a, b)
}

fn by_implicit(a: Person, b: Person) [] -> Int {
    return order(a, b)
}

// [fn-reach] A function passed by name takes the namespaced one at a type
// that only it fits.
fn apply(f: (a: Person, b: Person) -> Int, a: Person) [] -> Int {
    return f(a, a)
}

fn by_name(a: Person) [] -> Int {
    return apply(rank, a)
}

// [fn-reach] A name that reaches two fns of one type and no expected type to
// choose is ambiguous: both are named in full.
namespace Other {
    fn shade(n: Int) -> Int {
        return n
    }
}

fn shade(n: Int) -> Int {
    return n + 1
}

fn unchosen() [] -> Int {
    //~ error[fn-value-select:overloaded]
    let _f = shade
    return 1
}

// [fn-reach] [fn-overload-return] Two fns of one parameter list reached by one
// name at a call differ only in what they return, whatever their namespaces.
fn undecided() [] -> Int {
    //~ error[fn-overload-return:ambiguous]
    return shade(1)
}
