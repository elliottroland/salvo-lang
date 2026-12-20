// [ctor-sugar] A type-call's callee is a structure, not a joined string:
// `Foo_Bar(1)` calls the type `Foo_Bar`, and `Foo Bar(1)` calls the type `Bar`
// with the path `{Foo}`. A type, a qualifier and a type whose names would join
// to one string are three callees.

//--- the two spellings call different constructors
struct Bar {
    size: Int
}

struct Foo_Bar {
    size: Int
}

qualifier Foo for Bar

constructor fn Bar.Foo.new(n: Int) [] -> +Foo Bar {
    return Bar { size: n }
}

constructor fn Foo_Bar.new(n: Int) [] -> Foo_Bar {
    return Foo_Bar { size: n }
}

fn calls() [] -> Int {
    let a = Foo_Bar(1)
    let b = Foo Bar(2)
    type!(a: Foo_Bar)
    type!(b: Foo Bar)
    return a.size + b.size
}

//--- an old head is called by its own spelling only
struct Bar {
    size: Int
}

struct Foo_Bar {
    size: Int
}

qualifier Foo for Bar

constructor fn Foo_Bar.new(n: Int) [] -> Foo_Bar {
    return Foo_Bar { size: n }
}

fn calls() [] -> Int {
    let a = Foo_Bar(1)
    type!(a: Foo_Bar)
    return a.size
}

//--- a head of one spelling is not a candidate of the other
struct Bar {
    size: Int
}

struct Foo_Bar {
    size: Int
}

qualifier Foo for Bar

constructor fn Foo_Bar.new(n: Int) [] -> Foo_Bar {
    return Foo_Bar { size: n }
}

fn calls() [] -> Int {
    //~ error[call-resolve:unknown-fn]
    let a = Foo Bar(1)
    return a.size
}

//--- a head of a namespaced type is called with its qualifiers and dotted owner
namespace Shapes {
    struct Pool canbe Mut {
        n: Int
    }
}

fn Mut Shapes.Pool(n: Int) [] -> Mut Shapes.Pool {
    return Mut Shapes.Pool { n: n }
}

fn calls() [] -> Int {
    let a = Mut Shapes.Pool(1)
    type!(a: Mut Shapes.Pool)
    return a.n
}
