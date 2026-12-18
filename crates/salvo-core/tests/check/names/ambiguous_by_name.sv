// [fn-overload-ambiguous] A name passed where a type variable is still free,
// with two fns that fit and none more specific, is an error that names both
// candidates in full; the full name or an annotation settles it.

namespace Int {
    fn tag(v: Int) -> Str {
        return "int"
    }
}

namespace Str {
    fn tag(v: Str) -> Str {
        return "str"
    }
}

fn apply_any<T>(f: (T) -> Str) -> Int {
    return 1
}

fn apply_to<T>(f: (T) -> Str, x: T) -> Str {
    return f(x)
}

fn free_variable() [] -> Int {
    //~ error[fn-value-select:ambiguous]
    return apply_any(tag)
}

// [fn-overload-ambiguous] The full name chooses.
fn full_name() [] -> Int {
    return apply_any(Int.tag)
}

// [fn-overload-ambiguous] So does an argument that fixes the variable.
fn decided_by_an_argument() [] -> Str {
    return apply_to(tag, "x")
}

// [fn-overload-ambiguous] So does a written type.
fn decided_by_an_annotation() [] -> Int {
    let f: (Str) -> Str = tag
    return apply_any(f)
}

// [fn-overload-ambiguous] The same holds for two flat overloads of one
// module: the pick was silent before the rule was enforced.
fn kind(v: Int) -> Str {
    return "i"
}

fn kind(v: Str) -> Str {
    return "s"
}

fn flat_free_variable() [] -> Int {
    //~ error[fn-value-select:ambiguous]
    return apply_any(kind)
}

// [fn-overload-ambiguous] An implicit with no type to decide it is the same
// ambiguity, named in full.
struct Pair {
    a: Int
}

namespace Pair {
    fn weigh(p: Pair) -> Int {
        return p.a
    }
}

namespace Other {
    fn weigh(p: Pair) -> Int {
        return 0
    }
}

fn weighed<T>(v: T, ?weigh: (T) -> Int) [] -> Int {
    return weigh(v)
}

fn undecided_implicit(p: Pair) [] -> Int {
    //~ error[fn-overload-ambiguous:implicit]
    return weighed(p)
}

// [fn-overload-ambiguous] A flat fn and a namespaced one of one signature in
// one module: the namespaced one is named by its full name, the flat one only
// by the arguments or the module.
fn rate(n: Int) -> Int {
    return n
}

namespace Rated {
    fn rate(n: Int) -> Int {
        return n + 1
    }
}

fn flat_and_namespaced() [] -> Int {
    //~ error[fn-overload-return:ambiguous]
    return rate(1)
}

fn written_in_full() [] -> Int {
    return Rated.rate(1)
}
