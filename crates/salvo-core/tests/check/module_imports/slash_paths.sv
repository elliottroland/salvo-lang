// [path-slash] Module paths written with `/`: the spellings resolve as the
// `@module` selector and the `.` import do, a suffix is accepted, an
// ambiguous suffix is an error, and `total/count` names a module that is not
// there.

//--- a function through its module, in a call, as a value and after a receiver
// FILE: a.sv
export fn tally(xs: List<Int>) -> Int {
    return size(xs)
}
export fn double(n: Int) -> Int {
    return n + n
}
// FILE: b.sv
export fn tally(xs: List<Int>) -> Int {
    return size(xs) + 1
}
export fn double(n: Int) -> Int {
    return n * 2
}
// FILE: main.sv
import a
import b/

fn twice(f: (Int) -> Int) -> Int {
    return f(2)
}

fn calls(xs: List<Int>) -> Int {
    return a/tally(xs) + b/tally(xs)
}

fn spelled_both_ways(xs: List<Int>) -> Int {
    return a/tally(xs) + tally@a(xs) + xs.(a/tally)() + xs.tally@a()
}

fn values() -> Int {
    return twice(a/double) + twice(b/double)
}

//--- a suffix of the module path
// FILE: shop/util.sv
export fn weigh(n: Int) -> Int {
    return n + 1
}
// FILE: main.sv
import shop/util

fn run() -> Int {
    //~ warning[fn-overload-at:not-needed]
    //~ warning[fn-overload-at:not-needed]
    return util/weigh(1) + shop/util/weigh(2)
}

//--- a suffix that fits two modules is refused
// FILE: p/util.sv
export fn weigh(n: Int) -> Int {
    return n + 1
}
// FILE: q/util.sv
export fn weigh(n: Int) -> Int {
    return n + 2
}
// FILE: main.sv
import p/util
import q/util

fn run() -> Int {
    //~ error[fn-overload-at:ambiguous-suffix]
    return util/weigh(1)
}

fn run_settled() -> Int {
    return p/util/weigh(1) + q/util/weigh(1)
}

//--- a division is written with spaces, and total/count is no module
fn average(total: Int, count: Int) -> Int {
    return total / count
}

fn tight(total: Int, count: Int) -> Int {
    //~ error[path-slash:no-module]
    return total/count
}

fn operands(a: Int, b: Int) -> Int {
    return a/2 + (a)/b + a / b / 2
}

//--- a module path after a dot is not a division
fn after_dot(p: Pt, n: Int) -> Int {
    //~ error[path-slash:after-dot]
    return p.x/n
}

struct Pt {
    x: Int
}

//--- a space before the slash only
fn lopsided(a: Int, b: Int) -> Int {
    //~ error[path-slash:space-before-only]
    return a /b
}

//--- a trailing slash names a module, not a value
fn trailing(a: Int) -> Int {
    //~ error[path-slash:trailing-not-a-name]
    return core/list/
}

//--- an import of a name is the member when its module declares one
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

//--- a trailing slash on an import names the module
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
