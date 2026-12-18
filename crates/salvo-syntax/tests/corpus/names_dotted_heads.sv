// [fn-dotted-head] A function declared in a namespace by a dotted head, and a
// refinement aimed at one.
struct IntBuffer {
    size: Int
}

fn List.get(list: List<Int>, i: Int) [] -> Int? {
    return None
}

fn Idx.get(list: List<Int>, i: Idx(list) Int) [] -> Int {
    return i
}

export fn NonEmpty.first(list: NonEmpty List<Int>) [] -> Int {
    return 0
}

fn IntBuffer.Idx.replace(buf: Mut IntBuffer, index: Idx(buf) Int, value: Int) [] -> Int {
    return value
}

fn Idx.IntBuffer.fill(buf: Mut IntBuffer, fill: Int) [] -> None {
}

platform fn Str.length(text: Str) [] -> Int

fn Person.cmp<T>(a: T, b: T) [] -> Int {
    return 0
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

    refn replace(buf: Mut IntBuffer, index: Int, value: Int) => buf: preserve Marked
    refn IntBuffer.Idx.replace(buf: Mut IntBuffer, index: Int, value: Int) => buf: preserve Marked
    refn Idx.replace(buf: Mut IntBuffer, index: Int, value: Int) => buf: preserve Marked
    refn buffer/IntBuffer.Idx.replace(buf: Mut IntBuffer, index: Int, value: Int) => buf: preserve Marked
}

struct Ring {
    size: Int

    refn Deque.replace(d: Mut Deque<Int>, index: Int, value: Int) => d: +NonEmpty
}
