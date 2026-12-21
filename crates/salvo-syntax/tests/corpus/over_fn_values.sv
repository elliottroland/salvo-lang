// [over-fn-value] A function's name before an `over` clause, as a call's
// argument: positional, named, an implicit's override, with an `else`, a
// named part list, `module/f`, `Effect.m` and a namespaced fn.

fn implicit(t1: Json | Str, t2: Json | Str) -> Bool {
    return same(t1, t2, eq = eq over Json | Str else { false })
}

fn positional(u: Json | Str) -> Str {
    return apply(u, show over Json | Str)
}

fn callees(u: Int | Str) -> Int {
    let a = apply(u, main/text over Int | Str)
    let b = apply(u, Pipe.shut over Int | Str)
    return apply(u, Geo.area over Key)
}

type JsonOrStr = Json | Str
type IntOrStr = Int | Str
