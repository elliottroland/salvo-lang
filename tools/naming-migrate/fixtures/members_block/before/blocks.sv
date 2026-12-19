struct Pool { n: Int }

// The functions of `Pool`.
namespace Pool {
    // How many it holds.
    fn count(p: Pool) -> Int {
        return p.n
    }

    constructor fn new(n: Int) -> Pool {
        return Pool { n }
    }
}

export struct Gauge { v: Int }

export namespace Gauge {
    fn read(g: Gauge) -> Int {
        return g.v
    }

    export fn peek(g: Gauge) -> Int {
        return g.v
    }

    iter fn each(g: Gauge) -> Int {
        state GaugeIter {
            done: Bool = false
        }
        if done {
            return None
        }
        done = true
        return g.v
    }
}

struct Holder { n: Int }

namespace Holder {
    struct Id { raw: Int }

    fn get(h: Holder) -> Int {
        return h.n
    }
}

namespace Shapes {
    struct Tile { n: Int }

    namespace Tile {
        fn area(t: Tile) -> Int {
            return t.n
        }
    }
}
