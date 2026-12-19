// [fn-attached] A function is declared on a type by a dotted head in its
// namespace (`fn Person.cmp`), or by fulfilling one of its obligations in
// the same file. It travels with the type: importing the type imports it. A
// function written in the type's body is declared on it all the same until
// bodies hold none, and the two spellings are overload candidates side by
// side.

//--- a body function and a dotted head are candidates of one call
struct Person {
    age: Int

    fn older(a: Person, b: Person) [] -> Bool => a, b {
        return a.age > b.age
    }
}

fn Person.younger(a: Person, b: Person) [] -> Bool {
    return a.age < b.age
}

fn calls(a: Person, b: Person) [] -> Bool {
    return older(a, b) && younger(a, b) && a.older(b) && a.younger(b)
}

//--- two with one signature are ambiguous at the call, never a silent pick
struct Person {
    age: Int

    fn same(a: Person) [] -> Int => a {
        return a.age
    }
}

fn Person.same(a: Person) [] -> Int {
    return a.age + 1
}

fn calls(a: Person) [] -> Int {
    //~ error[fn-overload-return:ambiguous]
    return same(a)
}

//--- the full name picks the dotted one
struct Person {
    age: Int

    fn same(a: Person) [] -> Int => a {
        return a.age
    }
}

fn Person.same(a: Person) [] -> Int {
    return a.age + 1
}

fn full(a: Person) [] -> Int {
    return Person.same(a)
}

//--- importing the type imports both
// FILE: shop.sv
export struct Person {
    age: Int

    fn rank(a: Person) [] -> Int => a {
        return a.age
    }
}

export fn Person.other(a: Person) [] -> Int {
    return a.age + 1
}
// FILE: main.sv
import shop/Person

fn calls(p: Person) [] -> Int {
    return p.rank() + p.other() + Person.other(p)
}

//--- a dotted head fulfils the type's obligation
struct Fulfilled : Ordered<self> {
    name: Str
    age: Int
}

fn Fulfilled.cmp(a: Fulfilled, b: Fulfilled) [] -> Int => a, b {
    return cmp(a.age, b.age)
}

fn older(a: Fulfilled, b: Fulfilled) [] -> Bool => a, b {
    return a.cmp(b) > 0
}

// And an implicit finds it where the type is, as it finds a bare one.
fn min_of<T>(a: T, b: T, ?Ordered<T>) [] -> T
=> !a, !b {
    if cmp(a, b) <= 0 {
        return a
    }
    return b
}

fn pick(a: Fulfilled, b: Fulfilled) [] -> Fulfilled => !a, !b {
    return min_of(a, b)
}

//--- a detached fulfilment of an exported type is exported, either way
export struct Hidden : Ordered<self> {
    x: Int
}

//~ error[fn-attached:private-fulfilment]
fn Hidden.cmp(a: Hidden, b: Hidden) [] -> Int => a, b {
    return cmp(a.x, b.x)
}

export struct Shown : Ordered<self> {
    x: Int
}

export fn Shown.cmp(a: Shown, b: Shown) [] -> Int => a, b {
    return cmp(a.x, b.x)
}
