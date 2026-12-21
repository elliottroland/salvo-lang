// [ctor-fn] Two constructors of one path that a call could fit with neither
// more specific are refused where they are declared, naming a call that fits
// both. A pair a call tells apart, or ranks, is accepted: the rule is the one
// functions are overloaded by.

//--- a more specific form, different types, different arities
struct Pool {
    size: Int
}

constructor fn Pool.new<T>(first: T, ...rest: Array<T>) [] -> Pool {
    return Pool { size: 1 }
}

constructor fn Pool.from_array<T>(xs: Array<T>) [] -> Pool {
    return Pool { size: 2 }
}

constructor fn Pool.new_empty() [] -> Pool {
    return Pool { size: 0 }
}

constructor fn Pool.of_int(n: Int) [] -> Pool {
    return Pool { size: n }
}

constructor fn Pool.of_str(s: Str) [] -> Pool {
    return Pool { size: 3 }
}

fn the_more_specific_one_is_called(xs: Array<Int>) [] -> Pool {
    return Pool(xs)
}

//--- a pair no call can tell apart
struct Pool {
    size: Int
}

constructor fn Pool.of_int(n: Int) [] -> Pool {
    return Pool { size: n }
}

//~ error[ctor-fn:ambiguous]
constructor fn Pool.of_size(n: Int) [] -> Pool {
    return Pool { size: n }
}

//--- two forms one of which is generic, neither more specific in every slot
struct Pool {
    size: Int
}

constructor fn Pool.left<T>(a: T, b: Int) [] -> Pool {
    return Pool { size: b }
}

//~ error[ctor-fn:ambiguous]
constructor fn Pool.right<T>(a: Int, b: T) [] -> Pool {
    return Pool { size: a }
}

//--- refused, then fixed by renaming a parameter's type
struct Pool {
    size: Int
}

constructor fn Pool.left<T>(a: T, b: Int) [] -> Pool {
    return Pool { size: b }
}

constructor fn Pool.right(a: Int, b: Int) [] -> Pool {
    return Pool { size: a }
}

//--- a generic repeated in two parameters binds one type
struct Pool {
    size: Int
}

constructor fn Pool.same<T>(a: T, b: T, c: Int) [] -> Pool {
    return Pool { size: c }
}

constructor fn Pool.mixed<U>(a: Int, b: Str, c: U) [] -> Pool {
    return Pool { size: a }
}
