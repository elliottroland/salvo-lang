// [ctor-fn] A constructor is printed with its modifier after `export` and `platform`, and its dotted head as written.
struct Pool canbe Mut {
    size: Int
}

export constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

constructor fn Pool.Mut.new_empty() [] -> Mut Pool {
    return Mut Pool { size: 0 }
}

namespace Shapes {
    export constructor fn Circle.new(r: Int) [] -> Int {
        return r
    }
}

export platform constructor fn Pool.Mut.sized(n: Int) [] -> Mut Pool

fn plain() [] -> Int {
    let constructor = 1
    return constructor
}
