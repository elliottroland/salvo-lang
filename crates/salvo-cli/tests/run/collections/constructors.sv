// [ctor-names] [ctor-sugar] [ctor-fn] std's collections are built by `constructor fn`s in
// their type's namespace (`List.new`, `List.Mut.new_empty`, ...), and the type-call sugar
// reaches them unedited.
//
// Compile-and-run data ([test-run-data]).

//--- the_sugar_over_stds_constructors

import std/heap/

fn main() [use] -> None {
    use StdConsole()
    let xs = List(1, 2, 3)
    let none = List<Int>()
    let mixed = Mut List(4, 5)
    let fresh = Mut List<Int>()
    add(fresh, 8)
    println("${to_str(xs)} ${to_str(none)} ${to_str(mixed)} ${to_str(fresh)}")

    let ages = Map("ada": 36, "grace": 45)
    let nobody = Map<Str, Int>()
    let seen: Mut Map<Str, Int> = Mut Map()
    put(seen, "a", 1)
    println("${size(ages)} ${size(nobody)} ${size(seen)}")

    let names = Set("ada", "grace", "ada")
    let loose: Mut Set<Str> = Mut Set()
    add(loose, "x")
    println("${size(names)} ${size(loose)}")

    let ranks = SortedSet(30, 10, 20, 10)
    let prices = SortedMap("pear": 3, "apple": 2)
    let tidy: Mut SortedSet<Int> = Mut SortedSet()
    println("${to_str(ranks)} ${to_str(prices)} ${size(tidy)}")

    let out = Mut Str("Hello", ", ", "world")
    append(out, "!")
    println(out)

    let d = Deque(1, 2, 3)
    let jobs: Mut Deque<Str> = Mut Deque()
    add_last(jobs, "a")
    let idle = Deque<Int>()
    println("${size(d)} ${size(jobs)} ${size(idle)}")

    let h = Heap(5, 1, 9)
    let empty = Heap<Int>()
    println("${peek(h)} ${size(empty)}")
}
//= stdout
//= [1, 2, 3] [] [4, 5] [8]
//= 2 0 1
//= 2 1
//= {10, 20, 30} {apple: 2, pear: 3} 0
//= Hello, world!
//= 3 1 0
//= 1 0

//--- the_constructors_by_their_full_names

import std/heap/

fn main() [use] -> None {
    use StdConsole()
    let a = List.new(1, 2)
    let b = List.new_empty<Int>()
    let c = List.Mut.new(3, 4)
    let d = List.Mut.new_empty<Int>()
    add(d, 7)
    println("${to_str(a)} ${to_str(b)} ${to_str(c)} ${to_str(d)}")
    let m = Map.new("k": 1)
    let s = Set.Mut.new(1, 2)
    let q = Deque.Mut.new(1)
    add_last(q, 2)
    println("${size(m)} ${size(s)} ${size(q)}")
    let e = Str.Mut.new("a", "b")
    println(e)
    let h = Heap.new(3, 1, 2)
    println(peek(h))
}
//= stdout
//= [1, 2] [] [3, 4] [7]
//= 1 2 2
//= ab
//= 1

//--- a_mutable_constructor_keeps_the_nonempty_claim

fn main() [use] -> None {
    use StdConsole()
    let xs = Mut List(1, 2)
    type!(xs: NonEmpty Mut List<Int>)
    println(first(xs))
    let ys = List(3)
    type!(ys: NonEmpty List<Int>)
    println(first(ys))
}
//= stdout
//= 1
//= 3

//--- a_user_constructor_beside_stds

struct Pool canbe Mut {
    size: Int
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n }
}

fn main() [use] -> None {
    use StdConsole()
    let p = Pool(3)
    let xs = List(p.size, 4)
    println(to_str(xs))
}
//= stdout
//= [3, 4]
