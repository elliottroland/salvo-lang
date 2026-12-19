// A std module with the shapes the std table moves.

export fn Int.tag(v: Int) [] -> Str => v {
    return "int"
}

export fn Str.tag(v: Str) [] -> Str => v {
    return "str"
}

export fn List.slice(list: List<Int>, from: Int, to: Int) [] -> Int => list, from, to {
    return from + to
}

// The whole list.
export fn List.slice_all(list: List<Int>) [] -> Int => list {
    return slice(list, 0, 1)
}

export effect Chan {
    fn in_shut(c: Int) -> Int => c
    fn out_shut(c: Str) -> Str => c
}

export fn ring_of<T canbe linear>() [] -> Mut List<T> {
    return Mut List()
}

export fn solo_one(v: Int) [] -> Int => v {
    return v
}

export fn use_them(xs: List<Int>) [Chan] -> Int => xs {
    let a = slice_all(xs)
    let b = mini/slice(xs, 0, 1)
    let c = slice(xs, 0, 2)
    let d = tag("x")
    let e = Int.tag(1)
    let f = in_shut(1)
    let g = Chan.out_shut("s")
    let h = Ring<Int>()
    let f2 = mini/solo_one
    let n = 1
    let e2 = n.tag_int()
    let ys = range(0, 4)
    let zs = range(1, 9)
    let ws = range(5, 0)
    return a + b + c
}

export fn mut_pile_of<T canbe linear>() [] -> Mut List<T> {
    return Mut List()
}

export fn pile_of<T canbe linear>(first: T, ...rest: Array<T>) [] -> NonEmpty List<T> => !first, !rest {
    return List(first, ...rest)
}

export comptime fn Struct.width<T is Struct>(value: T) [] -> Int => value {
    return 0
}

export fn use_piles() [] -> Int {
    let a: Mut List<Int> = Mut Deque<Int>()
    let b = Deque(1, 2, 3)
    let c = List(4, 5)
    let d = Mut List<Int>()
    let e = Deque(7)
    return size(b) + size(c)
}
