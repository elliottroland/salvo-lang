// [mod-import] `import m/peek as look` aliases every function named `peek`
// that `m` exports, the flat one and the namespaced ones together; a call of
// `look` ranks them as a call of `peek` would.

//--- the whole set under one alias
// FILE: m.sv
struct Heap {
    n: Int
}

export fn peek(n: Int) -> Int {
    return n
}

export fn Heap.peek(s: Str) -> Str => !s {
    return s
}
// FILE: main.sv
import m/peek as look

fn run() [] -> Int {
    let n = look(1)
    let s = look("x")
    type!(n: Int)
    type!(s: Str)
    return n + size(s)
}

//--- the same through the module path of the new spelling
// FILE: m.sv
struct Heap {
    n: Int
}

export fn peek(n: Int) -> Int {
    return n
}

export fn Heap.peek(s: Str) -> Str => !s {
    return s
}
// FILE: main.sv
import m/peek as look

fn run() [] -> Int {
    let n = look(1)
    let s = look("x")
    type!(n: Int)
    type!(s: Str)
    return n + size(s)
}
