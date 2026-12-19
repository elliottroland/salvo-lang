// [mod-import] [fn-dotted-head] A function of a namespace is imported by its
// full name (`import shop/Person.rank`), a namespace as a whole
// (`import shop/Person`), and a nested one through the capitalized run
// (`import shop/Outer.Inner.make`). A dotted head and a namespace block
// declare the same names.

//--- a member by its full name, as a qualified and a bare call
// FILE: shop.sv
export struct Person {
    n: Int
}

export fn Person.rank(a: Int, b: Int) -> Int {
    return a - b
}

export fn Person.other(a: Int) -> Int {
    return a
}
// FILE: main.sv
import shop/Person.rank

fn run() [] -> Int {
    return Person.rank(3, 1) + rank(2, 1)
}

fn only_that_member() [] -> Int {
    //~ error[fn-uniform:unknown-fn]
    //~ error[name-ident-resolve:unknown]
    return Person.other(1)
}

//--- a namespace as a whole
// FILE: shop.sv
export struct Person {
    n: Int
}

export fn Person.rank(a: Int, b: Int) -> Int {
    return a - b
}

export fn Person.other(a: Int) -> Int {
    return a
}
// FILE: main.sv
import shop/Person

fn run() [] -> Int {
    return Person.rank(3, 1) + Person.other(1) + other(2)
}

//--- a nested namespace member, and the nested namespace
// FILE: shop.sv
export struct Outer {
    n: Int
}

export fn Outer.Inner.make(n: Int) -> Int {
    return n
}

export fn Outer.Inner.Deep.dig(n: Int) -> Int {
    return n
}
// FILE: main.sv
import shop/Outer.Inner.make
import shop/Outer.Inner.Deep

fn run() [] -> Int {
    return Outer.Inner.make(1) + Outer.Inner.Deep.dig(2)
}

//--- a block member is imported the same way
// FILE: shop.sv
export namespace Person {
    fn rank(a: Int, b: Int) -> Int {
        return a - b
    }
}
// FILE: main.sv
import shop/Person.rank

fn run() [] -> Int {
    return Person.rank(3, 1)
}

//--- a member the namespace does not hold is not found
// FILE: shop.sv
export struct Person {
    n: Int
}

export fn Person.rank(a: Int, b: Int) -> Int {
    return a - b
}
// FILE: main.sv
//~ error[mod-import:unresolved]
import shop/Person.nothing

fn run() [] -> Int {
    return 0
}

//--- a private member is not exported
// FILE: shop.sv
export struct Person {
    n: Int
}

fn Person.rank(a: Int, b: Int) -> Int {
    return a - b
}
// FILE: main.sv
//~ error[mod-export:not-exported]
import shop/Person.rank

fn run() [] -> Int {
    return 0
}

//--- a suffix of a member's full name is not an import
// FILE: shop.sv
export struct IntBuffer {
    n: Int
}

export fn IntBuffer.Idx.get(a: Int) -> Int {
    return a
}
// FILE: main.sv
//~ error[mod-import:unresolved]
import shop/Idx.get

fn run() [] -> Int {
    return 0
}

//--- a struct and a namespace of one name arrive together
// FILE: shop.sv
export struct Person {
    age: Int
}

export fn Person.rank(p: Person) -> Int {
    return p.age
}
// FILE: main.sv
import shop/Person

fn run() [] -> Int {
    let p = Person { age: 3 }
    return Person.rank(p) + rank(p)
}
