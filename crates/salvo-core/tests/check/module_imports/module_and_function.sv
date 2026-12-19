// [mod-fn-clash] A module `m` that has a sub-module `m/k` declares no
// top-level function `k`: `import m/k` could mean both, so the function is the
// error, reported where it is declared. A trailing `/` still names a module.

//--- the function and the sub-module of one name
// FILE: shop.sv
//~ error[mod-fn-clash:module-name]
export fn list(n: Int) -> Int {
    return n
}
// FILE: shop/list.sv
export fn inner(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/list/

fn run() -> Int {
    return inner(1)
}

//--- renamed, the module is named by the import
// FILE: shop.sv
export fn count(n: Int) -> Int {
    return n
}
// FILE: shop/list.sv
export fn inner(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/list

fn run() -> Int {
    return inner(1)
}

//--- a module without the sub-module declares the function freely
// FILE: shop.sv
export fn list(n: Int) -> Int {
    return n
}
// FILE: main.sv
import shop/list

fn run() -> Int {
    return list(1)
}

//--- two modules of one last segment, and a function in one of them
// FILE: a/k.sv
export fn k(n: Int) -> Int {
    return n
}
// FILE: b/k.sv
export fn other(n: Int) -> Int {
    return n
}
// FILE: main.sv
import a/k
import b/k/

fn run() -> Int {
    return k(1) + other(2)
}
