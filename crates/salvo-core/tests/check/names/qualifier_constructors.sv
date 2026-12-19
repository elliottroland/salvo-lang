// [ctor-fn] [ctor-sugar] A qualifier is the base of a construction: its
// constructors are in the namespace of its name and return a type carrying it.
// `Good(t)` calls `Good.new`, `Heap(3, 1)` calls `Heap.new`.

//--- a provenance qualifier
provenance qualifier Good<T> for T

constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

fn good() [] -> Int {
    let g = Good(3)
    type!(g: Good Int)
    return g
}

//--- a qualifier whose constructor returns a list that carries it
qualifier Heap<T>(?cmp: (T, T) -> Int) for List<T>

constructor fn Heap.new<T>(first: T, ...rest: Array<T>, ?Ordered<T>) [] -> +Heap<T>(?cmp) NonEmpty Mut List<T> => !first, !rest {
    return Mut List(first, ...rest)
}

constructor fn Heap.new_empty<T>(?Ordered<T>) [] -> +Heap<T>(?cmp) Mut List<T> {
    return Mut List<T>()
}

fn heaps() [] -> Int {
    let h = Heap(3, 1, 2)
    let e = Heap<Int>()
    return size(h) + size(e)
}

//--- a qualifier has no Mut namespace
qualifier Heap<T>(?cmp: (T, T) -> Int) for List<T>

constructor fn Heap.new_empty<T>(?Ordered<T>) [] -> +Heap<T>(?cmp) Mut List<T> {
    return Mut List<T>()
}

fn mutated() [] -> Int {
    //~ error[ctor-sugar:no-path]
    let _h = Mut Heap<Int>()
    return 0
}

//--- a qualifier's constructor from another module is refused
// FILE: quals.sv
export provenance qualifier Good<T> for T
// FILE: main.sv
import quals/Good

//~ error[ctor-fn:foreign-type]
//~ error[qual-ctor-same-file:other-file]
constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

//--- a constructor that does not carry its qualifier
provenance qualifier Good<T> for T

//~ error[ctor-fn:return]
constructor fn Good.new<T>(t: T) [] -> T => !t {
    return t
}
