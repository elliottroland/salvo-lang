// [ctor-import] [mod-import] Importing a type brings everything in its dotted
// namespaces, the nested ones included: `List.Mut.new` with `List`,
// `IntBuffer.Idx.get` with `IntBuffer`. The other nesting, `Idx.IntBuffer.at`,
// is in `Idx`'s namespace and comes with `Idx`; the language does not fix the
// order of the two.

//--- the type's namespaces, nested ones included, arrive with the type
// FILE: buf.sv
export struct IntBuffer canbe Mut {
    n: Int
}

export fn IntBuffer.Idx.get(b: IntBuffer, i: Idx(b) Int) [] -> Int {
    return i + b.n
}

export fn IntBuffer.size(b: IntBuffer) [] -> Int {
    return b.n
}

export constructor fn IntBuffer.Mut.new(n: Int) [] -> Mut IntBuffer {
    return Mut IntBuffer { n: n }
}
// FILE: main.sv
import buf/IntBuffer

fn run(b: IntBuffer, i: Idx(b) Int) [] -> Int {
    return IntBuffer.Idx.get(b, i) + IntBuffer.size(b)
}

fn make() [] -> Int {
    let b = Mut IntBuffer(3)
    return b.n
}

//--- the other nesting is in the claim's namespace
// FILE: buf.sv
export struct IntBuffer canbe Mut {
    n: Int
}

export fn Idx.IntBuffer.at(b: IntBuffer, i: Idx(b) Int) [] -> Int {
    return i + b.n
}
// FILE: main.sv
import buf/IntBuffer

fn run(b: IntBuffer, i: Idx(b) Int) [] -> Int {
    //~ error[fn-uniform:unknown-fn]
    //~ error[name-ident-resolve:not-a-value]
    return Idx.IntBuffer.at(b, i)
}
