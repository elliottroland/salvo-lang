// [mod-import] [fn-reach] An import of a base name brings every fn of the
// module that has it, the flat ones and the namespaced ones alike, each a bare
// candidate: `import m.peek` reaches `Heap.peek` and `Deque.peek`, and a call
// ranks them by its arguments.

// FILE: m.sv
export struct Heap {
    n: Int
}

export struct Deque {
    n: Int
}

export namespace Heap {
    fn peek(h: Heap) -> Int {
        return h.n
    }
}

export namespace Deque {
    fn peek(d: Deque) -> Int {
        return d.n
    }
}

export fn show<T>(v: T) -> Str {
    return "any"
}

export namespace Int {
    fn show(v: Int) -> Str {
        return "int"
    }
}

fn hidden() -> Int {
    return 0
}

// FILE: main.sv
import m.Heap
import m.Deque
import m.peek
import m.show

// [fn-reach] Both namespaced fns are candidates for the bare name; the
// argument chooses.
fn calls(h: Heap, d: Deque) [] -> Int {
    return peek(h) + peek(d)
}

// [fn-reach] …and for a dot call.
fn dot_calls(h: Heap) [] -> Int {
    return h.peek()
}

// [fn-reach] …and for a by-name value at a fn type.
fn as_value() [] -> Int {
    let f: (Heap) -> Int = peek
    return f(Heap { n: 1 })
}

// [fn-reach] The set is mixed: the flat generic `show` and `Int.show`, ranked
// together, the specific one wins at an `Int`.
fn mixed(n: Int) [] -> Str {
    return show(n)
}

fn mixed_generic(s: Str) [] -> Str {
    return show(s)
}

// [mod-import] The qualified spelling is brought too.
fn qualified(h: Heap) [] -> Int {
    return Heap.peek(h)
}

//--- a base name no fn of the module has is still an error
// FILE: m.sv
export fn there() -> Int {
    return 1
}

// FILE: main.sv
//~ error[mod-import:unresolved]
import m.nothing

//--- an unexported base name is not imported
// FILE: m.sv
export struct Heap {
    n: Int
}

namespace Heap {
    fn quiet(h: Heap) -> Int {
        return h.n
    }
}

// FILE: main.sv
//~ error[mod-export:not-exported]
import m.quiet

//--- an aliased import of a base name names the whole set by the alias
// FILE: m.sv
export struct Heap {
    n: Int
}

export struct Deque {
    n: Int
}

export namespace Heap {
    fn peek(h: Heap) -> Int {
        return h.n
    }
}

export namespace Deque {
    fn peek(d: Deque) -> Int {
        return d.n
    }
}

// FILE: main.sv
import m.Heap
import m.Deque
import m.peek as look

fn aliased(h: Heap, d: Deque) [] -> Int {
    return look(h) + look(d)
}

//--- a private fn of the base name is not imported beside an exported one
// FILE: m.sv
export struct Heap {
    n: Int
}

export struct Deque {
    n: Int
}

export namespace Heap {
    fn peek(h: Heap) -> Int {
        return h.n
    }
}

namespace Deque {
    fn peek(d: Deque) -> Int {
        return d.n
    }
}

// FILE: main.sv
import m.Heap
import m.Deque
import m.peek

fn only_the_exported(h: Heap, d: Deque) [] -> Int {
    //~ error[call-resolve:no-overload]
    return peek(h) + peek(d)
}
