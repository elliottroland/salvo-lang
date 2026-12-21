// [ctor-fn] [fn-dotted-head] A `namespace` block defines its members inside
// the block only. A constructor of a type declared in a block is written in
// the block, where its head is read relative to it (`Pool.new` in `namespace
// Shapes` constructs `Shapes.Pool`); the call dots in from outside.

//--- the in-block form declares, and the type-call sugar reaches it
namespace Shapes {
    struct Pool canbe Mut {
        n: Int
    }

    constructor fn Pool.new(n: Int) [] -> Shapes.Pool {
        return Shapes.Pool { n: n }
    }

    constructor fn Pool.Mut.new(n: Int) [] -> Mut Shapes.Pool {
        return Mut Shapes.Pool { n: n }
    }

    constructor fn Pool.new_empty() [] -> Shapes.Pool {
        return Shapes.Pool { n: 0 }
    }
}

fn calls() [] -> Int {
    let a = Shapes.Pool(1)
    let b = Mut Shapes.Pool(2)
    let c = Shapes.Pool<Int>()
    type!(a: Shapes.Pool)
    type!(b: Mut Shapes.Pool)
    type!(c: Shapes.Pool)
    return a.n + b.n + c.n
}

fn by_full_name() [] -> Int {
    let a = Shapes.Pool.new(1)
    return a.n
}

//--- written outside the block it is refused, naming the block form
namespace Shapes {
    struct Pool {
        n: Int
    }
}

//~ error[ctor-fn:namespace-head]
constructor fn Shapes.Pool.new(n: Int) [] -> Shapes.Pool {
    return Shapes.Pool { n: n }
}

//--- a type of the block is the owner, so a type the block does not declare is not
namespace Shapes {
    //~ error[ctor-fn:foreign-type]
    constructor fn Ring.new(n: Int) [] -> Int {
        return n
    }
}

//--- a block named for its type is not the type's namespace
// [name-kind] The type defines its namespace, so the block of its name is
// refused and a constructor in it has no type in its head.
//~ error[name-kind:block]
struct Ring {
    n: Int
}

namespace Ring {
    //~ error[ctor-fn:head]
    constructor fn new(n: Int) [] -> Ring {
        return Ring { n: n }
    }
}

//--- a type at the top of the module keeps its constructor at the top
struct Plain {
    n: Int
}

constructor fn Plain.new(n: Int) [] -> Plain {
    return Plain { n: n }
}

namespace Shapes {
    //~ error[ctor-fn:foreign-type]
    constructor fn Plain.make(n: Int) [] -> Plain {
        return Plain { n: n }
    }
}

fn calls() [] -> Int {
    let a = Plain(1)
    return a.n
}

//--- another module imports the type and its constructors together
// FILE: geo.sv
export namespace Shapes {
    struct Pool canbe Mut {
        n: Int
    }

    constructor fn Pool.new(n: Int) [] -> Shapes.Pool {
        return Shapes.Pool { n: n }
    }

    constructor fn Pool.Mut.new(n: Int) [] -> Mut Shapes.Pool {
        return Mut Shapes.Pool { n: n }
    }
}
// FILE: main.sv
import geo/Shapes.Pool

fn calls() [] -> Int {
    let a = Shapes.Pool(1)
    let b = Mut Shapes.Pool(2)
    type!(b: Mut Shapes.Pool)
    return a.n + b.n
}

//--- a type with constructors in a block takes no second declaration outside it
namespace Shapes {
    struct Pool {
        n: Int
    }

    constructor fn Pool.new(n: Int) [] -> Shapes.Pool {
        return Shapes.Pool { n: n }
    }
}

//~ error[ctor-fn:namespace-head]
constructor fn Shapes.Pool.new(n: Int, extra: Int) [] -> Shapes.Pool {
    return Shapes.Pool { n: n }
}
