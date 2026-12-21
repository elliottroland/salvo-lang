// [fn-dotted-head] A dotted head's first segment names a type, a qualifier or
// an effect, resolved where the head is written: never a `namespace` block,
// and never nothing. A head inside a block is relative to it.

//--- a local struct, a named union and a type of another module
struct Person {
    age: Int
}

fn Person.cmp(a: Person, b: Person) [] -> Int {
    return a.age - b.age
}

type Pick = Int | Str

fn Pick.show(p: Pick) [] -> Str {
    return "pick"
}

fn List.get_or(xs: List<Int>, i: Int, d: Int) [] -> Int {
    return d
}

fn calls(a: Person, b: Person, p: Pick, xs: List<Int>) [] -> Int {
    let _s = p.show()
    return Person.cmp(a, b) + a.cmp(b) + xs.get_or(0, 1) + List.get_or(xs, 0, 2)
}

//--- a qualifier and an effect
qualifier Small for Int {
    fn qualifies(n: Int) -> Bool {
        return n < 10
    }
}

fn Small.twice(n: Small Int) [] -> Int {
    return n + n
}

effect Net {
    fn send(n: Int) -> Int
}

fn Net.twice(n: Int) [Net] -> Int {
    return n + n
}

fn small(n: Int) [] -> Int {
    if n is Small {
        return Small.twice(n)
    }
    return 0
}

//--- a namespace block is not a first segment
namespace Shapes {
    fn area(n: Int) -> Int {
        return n
    }
}

//~ error[fn-dotted-head:namespace-block]
fn Shapes.perimeter(n: Int) -> Int {
    return n
}

//--- nor is a name that is nothing
//~ error[fn-dotted-head:unresolved]
fn Nothing.f(n: Int) -> Int {
    return n
}

//--- a block's own type is read first, in the block
namespace Shapes {
    struct Pool {
        n: Int
    }

    fn Pool.area(p: Shapes.Pool) -> Int {
        return p.n
    }
}

fn pool_area(p: Shapes.Pool) [] -> Int {
    return Shapes.Pool.area(p)
}

//--- a type outside the block is the top-level form's, so the block refuses it
struct Person {
    age: Int
}

namespace Shapes {
    //~ error[fn-dotted-head:outer]
    fn Person.height(p: Person) -> Int {
        return p.age
    }
}

//--- the top-level form of the same head declares it
struct Person {
    age: Int
}

fn Person.height(p: Person) -> Int {
    return p.age
}

//--- a builtin, a foreign type and an effect outside the block are outside too
effect Net {
    fn send(n: Int) -> Int
}

namespace Shapes {
    //~ error[fn-dotted-head:outer]
    fn List.first_or(xs: List<Int>) -> Int {
        return 0
    }

    //~ error[fn-dotted-head:outer]
    fn Net.twice(n: Int) [Net] -> Int {
        return n
    }

    //~ error[fn-dotted-head:outer]
    fn Int.twice(n: Int) -> Int {
        return n + n
    }
}

//--- a type declared in an enclosing block is outside a nested one
namespace Outer {
    struct Pool {
        n: Int
    }

    namespace Inner {
        //~ error[fn-dotted-head:outer]
        fn Pool.area(p: Outer.Pool) -> Int {
            return p.n
        }
    }

    fn Pool.size(p: Outer.Pool) -> Int {
        return p.n
    }
}

//--- a head in a block names the block's nested block no more than the top does
namespace Outer {
    namespace Inner {
        fn one(n: Int) -> Int {
            return n
        }
    }

    //~ error[fn-dotted-head:namespace-block]
    fn Inner.two(n: Int) -> Int {
        return n
    }
}
