// [ctor-import] Importing a type or a qualifier brings every exported
// function of its namespace, constructors included, qualified and as
// candidates for their base names (a constructor is a function like any
// other in a namespace: `new_empty()` ranks against every `new_empty` in scope).

//--- a type import brings its namespace
// FILE: shop.sv
export struct Person {
    age: Int
}

export constructor fn Person.new(age: Int) [] -> Person {
    return Person { age: age }
}

export fn Person.rank(p: Person) [] -> Int {
    return p.age
}

constructor fn Person.hidden(a: Int, b: Int) [] -> Person {
    return Person { age: a + b }
}
// FILE: main.sv
import shop/Person

fn run() [] -> Int {
    let p = Person(3)
    let q = Person.new(4)
    return Person.rank(p) + rank(q)
}

fn unexported() [] -> Int {
    //~ error[ctor-sugar:no-fit]
    let p = Person(1, 2)
    //~ error[fn-uniform:unknown-fn]
    //~ error[name-ident-resolve:not-a-value]
    let q = Person.hidden(1, 2)
    return p.age + q.age
}

//--- a qualifier import brings its namespace
// FILE: quals.sv
export provenance qualifier Good<T> for T

export constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

export fn Good.unwrap<T>(g: Good T) [] -> T => !g {
    return g
}
// FILE: main.sv
import quals/Good

fn run() [] -> Int {
    let g = Good(3)
    return Good.unwrap(g)
}

//--- a constructor is a candidate for its base name, like any namespaced function
// FILE: shop.sv
export struct Person {
    age: Int
}

export constructor fn Person.new_empty() [] -> Person {
    return Person { age: 0 }
}
// FILE: main.sv
import shop/Person

fn new_empty() [] -> Bool {
    return true
}

fn ambiguous() [] -> Int {
    //~ error[fn-overload-ambiguous:call]
    let _a = new_empty()
    return 0
}

fn by_full_name() [] -> Int {
    let a = Person.new_empty()
    let _b: Bool = new_empty()
    return a.age
}
