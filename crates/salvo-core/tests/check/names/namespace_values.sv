// [fn-reach] A function of a namespace, written in full, is a value like any
// other fn: `Idx.pick`, `Person.make`, `Person.rank`. A name that reaches
// exactly one fn needs no expected type.

struct Person {
    age: Int
}

namespace Person {
    fn make(age: Int) -> Person {
        return Person { age: age }
    }

    fn rank(a: Person, b: Person) -> Int {
        return a.age - b.age
    }
}

namespace Idx {
    fn pick(xs: List<Int>, i: Idx(xs) Int) -> Int {
        return i + 1
    }
}

namespace List {
    fn pick(xs: List<Int>, i: Int) -> Int? {
        return None
    }
}

fn apply<A, B>(f: (A) -> B, a: A) [] -> B {
    return f(a)
}

fn sorted_with(a: Person, f: (Person, Person) -> Int) [] -> Int {
    return f(a, a)
}

// [fn-reach] A full name of one fn is a value with no expected type.
fn unique_full_name() [] -> Int {
    let make = Person.make
    let p = make(3)
    return p.age
}

// [fn-reach] …and where a fn type is expected, as a call argument.
fn as_argument() [] -> Int {
    let p = apply(Person.make, 4)
    return sorted_with(p, Person.rank)
}

// [fn-reach] [implicit-override] …and as a named argument of an implicit
// parameter.
fn order<T>(a: T, b: T, ?rank: (a: T, b: T) -> Int) [] -> Int {
    return rank(a, b)
}

fn overridden(a: Person) [] -> Int {
    return order(a, a, rank = Person.rank)
}

// [fn-reach] Two fns of one full name's tail: the expected type picks.
fn claim_pair(xs: List<Int>, i: Idx(xs) Int) [] -> Int {
    let f: (List<Int>, Idx(xs) Int) -> Int = Idx.pick
    return f(xs, i)
}

// [fn-reach] A full name that is no fn is the old error, not a guess.
fn nothing() [] -> Int {
    //~ error[name-ident-resolve:not-a-value]
    let _f = Person
    return 1
}
