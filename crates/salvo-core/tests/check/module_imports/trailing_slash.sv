// [path-slash] A module named on its own ends with `/`; an unmarked last
// segment is a member of the module before it. So a module may hold a
// function `list` beside a sub-module `shop/list`, and the two are told apart by
// how the import is written. The unmarked whole-module import of a module no
// member of the same name stands beside is still accepted.

//--- an unmarked import is the function
// FILE: shop.sv
export fn list(n: Int) -> Int {
    return n
}
// FILE: shop/list.sv
export fn inner(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/list

fn run() -> Int {
    return list(1)
}

//--- a trailing slash is the module
// FILE: shop.sv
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

//--- both, one line each
// FILE: shop.sv
export fn list(n: Int) -> Int {
    return n
}
// FILE: shop/list.sv
export fn inner(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/list
import shop/list/

fn run() -> Int {
    return list(1) + inner(2)
}

//--- the module alone through its member names the function, never the module
// FILE: shop.sv
export fn list(n: Int) -> Int {
    return n
}
// FILE: shop/list.sv
export fn inner(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/list

fn run() -> Int {
    //~ error[call-resolve:unknown-fn]
    return inner(1)
}

//--- the unmarked whole-module import is still accepted
// FILE: shop/util.sv
export fn weigh(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/util/

fn run() -> Int {
    return weigh(1)
}

//--- a one-segment module on its own
// FILE: util.sv
export fn weigh(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import util/

fn run() -> Int {
    return weigh(1)
}

//--- a trailing slash on a path with no module is unknown
// FILE: shop.sv
export fn list(n: Int) -> Int {
    return n
}
// FILE: main.sv
//~ error[mod-import-module:unknown-module]
import shop/list/

fn run() -> Int {
    return 1
}
