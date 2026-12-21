// [name-dot] A name declared under `Shapes` in two blocks of one namespace is
// one flat name, `Shapes.Pool`, and the second declaration is the duplicate. Two namespaces of different names
// do not collide.

//--- a struct declared in two blocks of one namespace
namespace Shapes {
    struct Pool {
        n: Int
    }
}

namespace Shapes {
    //~ error[mod-collision:duplicate]
    struct Pool {
        n: Int
    }
}

//--- an effect
namespace Shapes {
    effect Pool {
        fn go() -> Int
    }
}

namespace Shapes {
    //~ error[mod-collision:duplicate]
    effect Pool {
        fn go() -> Int
    }
}

//--- a qualifier
namespace Shapes {
    qualifier Pool for Int
}

namespace Shapes {
    //~ error[mod-collision:duplicate]
    qualifier Pool for Int
}

//--- a type alias
namespace Shapes {
    type Pool = Int
}

namespace Shapes {
    //~ error[mod-collision:duplicate]
    type Pool = Str
}

//--- namespaces of different names do not collide
namespace Shapes {
    struct Pool {
        n: Int
    }
}

namespace Solids {
    struct Pool {
        n: Int
    }
}
