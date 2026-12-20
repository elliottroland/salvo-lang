// [fn-dotted-head] A comptime fn may be declared in a namespace, `comptime fn
// Struct.count<T is Struct>`; a `by` and a comptime call name it by its base
// name, `count`, as they name one with a flat head.

//--- a struct template and a union template under their kinds
// FILE: auto2.sv
export comptime fn Struct.count<T is Struct>(value: T) [] -> Int => value {
    let n = 0
    [for field in T.fields] {
        n += 1
    }
    return n
}

export comptime fn Union.count<T is Union>(value: T) [] -> Int => value {
    return 0
}
// FILE: main.sv
import auto2/

struct Pt {
    x: Int,
    y: Int
}

fn count(value: Pt) [] -> Int by auto2/

fn run(p: Pt) [] -> Int {
    return count(p)
}

//--- a comptime fn is not a constructor
// FILE: main.sv
//~ error[ctor-fn:comptime]
constructor comptime fn Pt.make<T is Struct>(value: T) [] -> Int => value {
    return 0
}

struct Pt {
    x: Int
}
