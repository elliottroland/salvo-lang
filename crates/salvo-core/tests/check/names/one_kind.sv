// [name-kind] One name, one declaration kind: a struct, a named union or type
// alias, an opaque type, an effect and a qualifier each own the namespace of
// their name, so two of them with one name in a module (or in one `namespace`
// block) are refused.

//--- a struct and an effect of one name
struct Pool {
    n: Int
}

//~ error[name-kind:collision]
effect Pool {
    fn go() -> Int
}

//--- a struct and a qualifier of one name
struct Level {
    n: Int
}

//~ error[name-kind:collision]
qualifier Level for Int

//--- an effect and a type alias of one name
effect Shape {
    fn area() -> Int
}

//~ error[name-kind:collision]
type Shape = Int | Str

//--- a struct and a union of one name
struct Pick {
    n: Int
}

//~ error[name-kind:collision]
type Pick = Int | Str

//--- the rule holds in a namespace block
namespace Shapes {
    struct Pool {
        n: Int
    }

    //~ error[name-kind:collision]
    effect Pool {
        fn go() -> Int
    }
}

//--- and between two blocks of one name
namespace Shapes {
    struct Pool {
        n: Int
    }
}

namespace Shapes {
    //~ error[name-kind:collision]
    effect Pool {
        fn go() -> Int
    }
}

//--- one name in two blocks is two names
namespace Shapes {
    struct Pool {
        n: Int
    }
}

namespace Shops {
    effect Pool {
        fn go() -> Int
    }
}

//--- a type, a qualifier and an effect each define a namespace, so a block of the name is a second
//~ error[name-kind:block]
struct Pool {
    n: Int
}

namespace Pool {
    fn make(n: Int) -> Int {
        return n
    }
}

//--- also for an effect and a qualifier
//~ error[name-kind:block]
effect Net {
    fn send(n: Int) -> Int
}

namespace Net {
    fn make(n: Int) -> Int {
        return n
    }
}

//--- a type alias and an opaque struct are namespaces too
//~ error[name-kind:block]
type Handle = Int

namespace Handle {
    fn make(n: Int) -> Int {
        return n
    }
}

//~ error[name-kind:block]
opaque struct Bag {
    n: Int
}

namespace Bag {
    fn make(n: Int) -> Int {
        return n
    }
}

//--- and inside a block
namespace Shapes {
    //~ error[name-kind:block]
    struct Ring {
        n: Int
    }

    namespace Ring {
        fn make(n: Int) -> Int {
            return n
        }
    }
}

//--- a block and a type of one name at different levels are two names
struct Ring {
    n: Int
}

namespace Shapes {
    fn make(n: Int) -> Int {
        return n
    }
}

//--- a qualifier over several subjects is one kind
qualifier Small for Int

qualifier Small for Str

//--- two of one kind keep their own error
struct Pool {
    n: Int
}

//~ error[mod-collision:duplicate]
struct Pool {
    m: Int
}
