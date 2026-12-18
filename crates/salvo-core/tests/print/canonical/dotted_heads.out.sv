// [fn-dotted-head] A dotted head is printed as written, at the top level and inside a namespace.
struct IntBuffer {
    size: Int
}

export fn Idx.get(list: List<Int>, i: Idx(list) Int) [] -> Int {
    return i
}

fn IntBuffer.Idx.replace(buf: Mut IntBuffer, index: Idx(buf) Int, value: Int) [] -> Int {
    return value
}

namespace Shapes {
    export fn Circle.area(r: Int) [] -> Int {
        return r
    }
}

qualifier Marked for IntBuffer {
    fn qualifies(buf: IntBuffer) -> Bool {
        return true
    }
    refn IntBuffer.Idx.replace(buf: Mut IntBuffer, index: Int, value: Int) => buf: preserve Marked
}
