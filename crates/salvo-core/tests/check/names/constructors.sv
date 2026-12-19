// [ctor-fn] [ctor-sugar] A constructor is a function in the namespace of the
// type it constructs, `constructor fn Pool.Mut.new`, and the type-call
// `Mut Pool(…)` calls the constructor of the namespace `Pool.Mut` that its
// arguments choose. The qualifiers written before the type are the path, read
// as a set.

//--- the forms, and the calls that reach them
struct Pool canbe Mut {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

constructor fn Pool.empty() [] -> Pool {
    return Pool { size: 0 }
}

constructor fn Pool.from_pair(a: Int, b: Int) [] -> Pool {
    return Pool { size: a + b }
}

constructor fn Pool.Mut.new(n: Int) [] -> Mut Pool {
    return Mut Pool { size: n }
}

constructor fn Pool.Mut.empty() [] -> Mut Pool {
    return Mut Pool { size: 0 }
}

fn calls() [] -> Int {
    let a = Pool(3)
    let b = Pool()
    let c = Pool(1, 2)
    let d = Mut Pool(4)
    let e = Mut Pool()
    let f = Pool.new(5)
    let g = Pool.Mut.empty()
    type!(a: Pool)
    type!(d: Mut Pool)
    type!(g: Mut Pool)
    return a.size + b.size + c.size + d.size + e.size + f.size + g.size
}

//--- a call no form fits names the forms
struct Pool canbe Mut {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

constructor fn Pool.empty() [] -> Pool {
    return Pool { size: 0 }
}

fn no_fit() [] -> Int {
    //~ error[ctor-sugar:no-fit]
    let _a = Pool("x")
    //~ error[ctor-sugar:no-fit]
    let _b = Pool(1, 2, 3)
    return 0
}

//--- a path the type has no namespace for
struct Pool canbe Mut {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

fn no_path() [] -> Int {
    //~ error[ctor-sugar:no-path]
    let _a = Mut Pool(3)
    //~ error[ctor-sugar:no-path]
    let _b = NonEmpty Pool(3)
    return 0
}

//--- a head that names no type
// A constructor is written `constructor fn T.new`.
//~ error[ctor-fn:head]
constructor fn make() [] -> Int {
    return 1
}

fn head() [] -> Int {
    return make()
}

//--- a type the module does not declare
//~ error[ctor-fn:foreign-type]
constructor fn List.single(n: Int) [] -> List<Int> {
    return List<Int>()
}

//--- a path segment that is no qualifier
struct Pool {
    size: Int
}

//~ error[ctor-fn:path]
constructor fn Pool.Nope.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

//--- a qualifier twice in a path
struct Pool canbe Mut {
    size: Int
}

//~ error[ctor-fn:repeated]
constructor fn Pool.Mut.Mut.new(n: Int) [] -> Mut Pool {
    return Mut Pool { size: n }
}

//--- a constructor with no return type
struct Pool {
    size: Int
}

//~ error[ctor-fn:no-return]
constructor fn Pool.new(n: Int) {
}

//--- a return type that is not the type
struct Pool canbe Mut {
    size: Int
}

struct Other {
    size: Int
}

//~ error[ctor-fn:return]
constructor fn Pool.new(n: Int) [] -> Other {
    return Other { size: n }
}

//~ error[ctor-fn:return]
constructor fn Pool.Mut.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

//--- two forms of one name in a path
struct Pool {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

//~ error[ctor-fn:same-name]
constructor fn Pool.new(a: Int, b: Int) [] -> Pool {
    return Pool { size: a + b }
}

//--- a path in two orders
struct Box canbe Mut {
    size: Int
}

qualifier Sealed for Box {
    fn qualifies(box: Box) -> Bool {
        return box.size > 0
    }
}

constructor fn Box.Mut.Sealed.new(n: Int) [] -> +Sealed Mut Box {
    return Mut Box { size: n }
}

//~ error[ctor-fn:permutation]
constructor fn Box.Sealed.Mut.other(n: Int) [] -> +Sealed Mut Box {
    return Mut Box { size: n }
}

//--- qualifiers of a call are a set, in any order
struct Box canbe Mut {
    size: Int
}

qualifier Sealed for Box {
    fn qualifies(box: Box) -> Bool {
        return box.size > 0
    }
}

constructor fn Box.Mut.Sealed.new(n: Int) [] -> +Sealed Mut Box {
    return Mut Box { size: n }
}

fn either_order() [] -> Int {
    let a = Mut Sealed Box(1)
    let b = Sealed Mut Box(2)
    return a.size + b.size
}

//--- a constructor written inside a namespace block
struct Pool {
    size: Int
}

namespace Pool {
    constructor fn new(n: Int) [] -> Pool {
        return Pool { size: n }
    }

    constructor fn empty() [] -> Pool {
        return Pool { size: 0 }
    }
}

fn from_block() [] -> Int {
    let a = Pool(3)
    let b = Pool()
    return a.size + b.size
}

//--- the same constructor twice is one duplicate
struct Pool {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

//~ error[fn-overload-return:duplicate-fn]
constructor fn Pool.new(m: Int) [] -> Pool {
    return Pool { size: m }
}

//--- an error inside an argument is the argument's
struct Pool {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

fn nested() [] -> Int {
    //~ error[call-resolve:no-overload]
    let a = Pool(size("x", 1))
    return a.size
}

//--- a name that reads as two constructor calls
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

fn ambiguous_name() [] -> Int {
    //~ error[ctor-sugar:ambiguous-name]
    let _a = Foo Bar(1)
    return 0
}
