struct Pool { n: Int }

// The functions of `Pool`.
// How many it holds.
fn Pool.count(p: Pool) -> Int {
    return p.n
}

constructor fn Pool.new(n: Int) -> Pool {
    return Pool { n }
}

export struct Gauge { v: Int }

export fn Gauge.read(g: Gauge) -> Int {
    return g.v
}

export fn Gauge.peek(g: Gauge) -> Int {
    return g.v
}

export iter fn Gauge.each(g: Gauge) -> Int {
    state GaugeIter {
        done: Bool = false
    }
    if done {
        return None
    }
    done = true
    return g.v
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

    fn Tile.area(t: Tile) -> Int {
        return t.n
    }
}
