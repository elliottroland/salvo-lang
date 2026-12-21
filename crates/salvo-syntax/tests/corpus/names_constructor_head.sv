// [ctor-fn] A constructor is a function in the namespace of the type it
// constructs; `constructor` is a contextual word before `fn`, and an
// identifier everywhere else.
struct Pool canbe Mut {
    size: Int
}

export constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

constructor fn Pool.Mut.new_empty() [] -> Mut Pool {
    return Mut Pool { size: 0 }
}

export platform constructor fn Pool.Mut.sized(n: Int) [] -> Mut Pool

namespace Shapes {
    export constructor fn Circle.new(r: Int) [] -> Int {
        return r
    }
}

provenance qualifier Good<T> for T

constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

fn calls() [] -> Int {
    let constructor = 1
    let a = Pool(3)
    let b = Mut Pool()
    let c = Good(constructor)
    return constructor
}
