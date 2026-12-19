// [ctor-fn] [ctor-sugar] Constructors and the type-call that reaches them
//
// Compile-and-run data ([test-run-data]).

//--- a_user_type_and_its_constructors

struct Pool canbe Mut {
    size: Int,
    note: Str
}

constructor fn Pool.new(n: Int) [] -> Pool {
    return Pool { size: n, note: "new" }
}

constructor fn Pool.empty() [] -> Pool {
    return Pool { size: 0, note: "empty" }
}

constructor fn Pool.from_pair(a: Int, b: Int) [] -> Pool {
    return Pool { size: a + b, note: "pair" }
}

constructor fn Pool.labelled(label: Str) [] -> Pool => !label {
    return Pool { size: 1, note: label }
}

constructor fn Pool.Mut.new(n: Int) [] -> Mut Pool {
    return Mut Pool { size: n, note: "mut new" }
}

constructor fn Pool.Mut.empty() [] -> Mut Pool {
    return Mut Pool { size: 0, note: "mut empty" }
}

fn show(p: Pool) [] -> Str {
    return "${p.size} ${p.note}"
}

fn main() [use] -> None {
    use StdConsole()
    println(show(Pool(3)))
    println(show(Pool()))
    println(show(Pool(2, 5)))
    println(show(Pool("tag")))
    let a = Mut Pool(4)
    a.size = a.size + 1
    println(show(a))
    println(show(Mut Pool()))
    println(show(Pool.new(8)))
    println(show(Pool.Mut.empty()))
}
//= stdout
//= 3 new
//= 0 empty
//= 7 pair
//= 1 tag
//= 5 mut new
//= 0 mut empty
//= 8 new
//= 0 mut empty

//--- a_provenance_qualifier_and_the_collections_of_std

provenance qualifier Good<T> for T

constructor fn Good.new<T>(t: T) [] -> +Good T => !t {
    return t
}

fn main() [use] -> None {
    use StdConsole()
    let g = Good(41)
    println(g + 1)
    let xs = List(1, 2, 3)
    let ys: Mut List<Int> = Mut List<Int>()
    add(ys, 9)
    let zs = Mut List(5, 6)
    println("${to_str(xs)} ${to_str(ys)} ${to_str(zs)}")
}
//= stdout
//= 42
//= [1, 2, 3] [9] [5, 6]
