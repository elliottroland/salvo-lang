// A std module with the shapes the std table moves.

export fn tag(v: Int) [] -> Str => v {
    return "int"
}

export fn tag(v: Str) [] -> Str => v {
    return "str"
}

rename fn tag_int = tag(v: Int)

export fn slice(list: List<Int>, from: Int, to: Int) [] -> Int => list, from, to {
    return from + to
}

// The whole list.
export fn slice(list: List<Int>) [] -> Int => list {
    return slice(list, 0, 1)
}

export effect Chan {
    fn shut(c: Int) -> Int => c
    fn shut(c: Str) -> Str => c
}

export fn ring_of<T canbe linear>() [] -> Mut List<T> {
    return Mut List()
}

export fn solo(v: Int) [] -> Int => v {
    return v
}

export fn use_them(xs: List<Int>) [Chan] -> Int => xs {
    let a = slice(xs)
    let b = slice@mini(xs, 0, 1)
    let c = slice(xs, 0, 2)
    let d = tag("x")
    let e = tag_int(1)
    let f = shut(1)
    let g = shut@Chan("s")
    let h = ring_of<Int>()
    let f2 = solo@mini
    let n = 1
    let e2 = n.tag_int()
    let ys = range(4)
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

export comptime fn width<T is Struct>(value: T) [] -> Int => value {
    return 0
}

export fn use_piles() [] -> Int {
    let a: Mut List<Int> = mut_pile_of<Int>()
    let b = pile_of(1, 2, 3)
    let c = List(4, 5)
    let d = Mut List<Int>()
    let e = pile_of@mini(7)
    return size(b) + size(c)
}
