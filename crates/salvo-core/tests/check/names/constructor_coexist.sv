// [ctor-fn] [ctor-sugar] A type-named head and a constructor of one path are
// candidates of one call, ranked together: the same parameters are a duplicate
// named where the second is declared, different parameters rank, and a call
// that fits both with neither more specific is the ordinary ambiguity.

//--- different parameters rank together
struct Pool canbe Mut {
    size: Int
}

fn Pool(a: Int, b: Int) [] -> Pool {
    return Pool { size: a + b }
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

fn both() [] -> Int {
    let a = Pool(1, 2)
    let b = Pool(3)
    return a.size + b.size
}

//--- the same parameters are one declaration twice
struct Pool {
    size: Int
}

fn Pool(n: Int) [] -> Pool {
    return Pool { size: n }
}

//~ error[ctor-fn:head-duplicate]
constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

//--- a call that fits both equally
struct Pool {
    size: Int
}

fn Pool<T>(a: Int, b: T) [] -> Pool {
    return Pool { size: a }
}

constructor fn Pool.new<T>(a: T, b: Str) [] -> Pool {
    return Pool { size: 0 }
}

fn ambiguous() [] -> Int {
    //~ error[fn-overload-ambiguous:call]
    let a = Pool(1, "x")
    return a.size
}

//--- a head of a type another module declares is accepted
fn Mut List<T>(first: T, second: T, third: T) [] -> Mut List<T> => !first, !second, !third {
    let list = Mut List(first)
    list.add(second)
    list.add(third)
    return list
}

fn list_of_three() [] -> Int {
    let xs = Mut List(1, 2, 3)
    return size(xs)
}
