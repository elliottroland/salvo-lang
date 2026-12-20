// [mod-suffix] [fn-reach] A selector's module is a trailing part of a module's
// path, and what it selects is a fn whose full name ends in the written name:
// `m/size` finds the `size` inside `namespace Box` of module `m`. A module
// whose last segment only ends in the same letters (`mm`) is not `m`.

// FILE: a/m.sv
export struct Box {
    n: Int
}

export fn Box.size(b: Box) -> Int {
    return b.n
}

export fn Box.weight(n: Int) -> Int {
    return n
}

// FILE: b/m.sv
export struct Crate {
    n: Int
}

export fn Crate.weight(n: Int) -> Int {
    return n + 1
}

// FILE: mm.sv
export fn weight(n: Int) -> Int {
    return n + 2
}

// FILE: main.sv
import a/m/Box
import b/m/Crate
import mm/weight

// [mod-suffix] The module suffix reaches the namespaced fn, then the base name.
fn through_module(b: Box) [] -> Int {
    //~ warning[fn-overload-at:not-needed]
    return a/m/size(b)
}

// [fn-overload-at] The module's path in full selects one of two same-named
// fns.
fn full_path() [] -> Int {
    return b/m/weight(1) + mm/weight(1)
}

// [mod-suffix] A suffix that fits two modules holding a candidate each is
// refused, naming both.
fn two_modules() [] -> Int {
    //~ error[fn-overload-at:ambiguous-suffix]
    return m/weight(1)
}

// [mod-suffix] `m` is the module `a.m` or `b.m`, never `mm`; one selecting
// `a.m` alone keeps the call to `Box.weight`.
fn one_module() [] -> Int {
    return a/m/weight(1)
}

// [fn-reach] As a value too.
fn as_value() [] -> Int {
    let f: (Box) -> Int = a/m/size
    return f(Box { n: 1 })
}
