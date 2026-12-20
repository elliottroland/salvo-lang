// [col-key-eligible] [type-slot-resolve] A type is a key exactly when its
// container's slots resolve at it, so the keys this file builds are made
// keys by the functions std and the program declare, with no list of key
// types anywhere. Each runs the same on both backends, which key by the
// identity every operation is handed.

//--- a_sorted_set_of_doubles
// `cmp(Double)` exists, so a `SortedSet<Double>` is a set, in IEEE order.
fn main() [use] -> None {
    use StdConsole()
    let s: Mut SortedSet<Double> = Mut SortedSet(2.5, -1.0, 0.5)
    add(s, 2.5)
    add(s, 10.0)
    println("${size(s)}")
    for d in s {
        println("${d}")
    }
    let m: Mut SortedMap<Float, Str> = Mut SortedMap()
    put(m, to_float(1.5), "b")
    put(m, to_float(0.5), "a")
    for { value } in m {
        println(value)
    }
}
//= stdout
//= 4
//= -1.0
//= 0.5
//= 2.5
//= 10.0
//= a
//= b

//--- a_named_union_key
// A named union with the structural pair is a `Set` element, a `Map` key and
// a sorted key. Its arms are this file's own structs: an operator on a union
// is declared where every arm is [union-arm-home].
struct Circle : Hashed<self> by auto/, Ordered<self> by auto/ {
    r: Int
}

struct Count : Hashed<self> by auto/, Ordered<self> by auto/ {
    n: Int
}

type Shape = Circle | Count : Hashed<self> by auto/, Ordered<self> by auto/

fn label(s: Shape) [] -> Str => s {
    return when s {
        is Circle s_circle { "circle ${s_circle.r}" }
        is Count s_count { "count ${s_count.n}" }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let seen: Mut Set<Shape> = Mut Set()
    add(seen, Circle { r: 1 })
    add(seen, Count { n: 3 })
    add(seen, Circle { r: 1 })
    add(seen, Count { n: 3 })
    println("${size(seen)}")
    println("${contains(seen, Circle { r: 1 })} ${contains(seen, Count { n: 4 })}")
    let names: Mut Map<Shape, Str> = Mut Map()
    put(names, Count { n: 7 }, "seven")
    put(names, Circle { r: 2 }, "two")
    put(names, Count { n: 7 }, "SEVEN")
    let seven = get(names, Count { n: 7 })
    if seven is Str seven_str {
        println("${size(names)} ${seven_str}")
    }
    let ranked: Mut SortedSet<Shape> = Mut SortedSet()
    add(ranked, Count { n: 5 })
    add(ranked, Circle { r: 9 })
    add(ranked, Circle { r: 1 })
    for s in ranked {
        println(label(s))
    }
}
//= stdout
//= 2
//= true false
//= 2 SEVEN
//= circle 1
//= circle 9
//= count 5

//--- composite_keys
// Sets, maps and six-part tuples are keys through std's `hash` and `eq` over
// their parts: a set and a map are keyed by their contents, in any order.
fn main() [use] -> None {
    use StdConsole()
    let groups: Mut Set<Set<Int>> = Mut Set()
    add(groups, Set(1, 2))
    add(groups, Set(2, 1))
    add(groups, Set(3))
    println("${size(groups)} ${contains(groups, Set(2, 1))}")
    let tables: Mut Map<Map<Str, Int>, Str> = Mut Map()
    put(tables, Map("a": 1, "b": 2), "first")
    put(tables, Map("b": 2, "a": 1), "again")
    let found = get(tables, Map("a": 1, "b": 2))
    if found is Str found_str {
        println("${size(tables)} ${found_str}")
    }
    let rows: Mut Set<(Int, Str, Bool, Char, Long, Int)> = Mut Set()
    add(rows, (1, "a", true, 'x', 2L, 3))
    add(rows, (1, "a", true, 'x', 2L, 3))
    add(rows, (1, "a", true, 'x', 2L, 4))
    println("${size(rows)}")
    let ordered: Mut SortedSet<(Int, Int, Int, Int, Int)> = Mut SortedSet((1, 1, 1, 1, 2), (1, 1, 1, 1, 1))
    add(ordered, (0, 9, 9, 9, 9))
    for t in ordered {
        println("${t.0}${t.1}${t.2}${t.3}${t.4}")
    }
}
//= stdout
//= 2 true
//= 1 again
//= 2
//= 09999
//= 11111
//= 11112

//--- a_nan_among_sorted_floats
// [backend-parity] A `NaN` ties with every float under std's IEEE `cmp`, so
// it is no total order, and both backends search and sort by algorithms
// written out alike: `add` finds it already there, a constructor replaces
// the first element its search meets, and a sort leaves it where the merge
// does.
fn main() [use] -> None {
    use StdConsole()
    let nan = 0.0 / 0.0
    let s: Mut SortedSet<Double> = Mut SortedSet(1.0, 3.0, 5.0, 7.0)
    add(s, nan)
    add(s, 2.0)
    println("${size(s)} ${contains(s, 7.0)} ${contains(s, 3.0)}")
    for d in s {
        println("${d}")
    }
    let sorted = sort(List(4.0, nan, 1.0, 3.0, 2.0))
    println("${sorted}")
    println("${binary_search(sorted, 3.0) ?: -1}")
    let built = SortedSet(1.0, 3.0, 5.0, nan)
    println("${size(built)} ${built}")
}
//= stdout
//= 5 true true
//= 1.0
//= 2.0
//= 3.0
//= 5.0
//= 7.0
//= [1.0, 2.0, 3.0, 4.0, NaN]
//= 2
//= 3 {1.0, NaN, 5.0}

//--- optional_keys
// std's `hash` and `eq` over `T?` make an optional a key: `None` is one key
// of its own, beside every present value.
fn main() [use] -> None {
    use StdConsole()
    let seen: Mut Set<Int?> = Mut Set()
    add(seen, None)
    add(seen, 0)
    add(seen, 3)
    add(seen, None)
    add(seen, 3)
    println("${size(seen)} ${contains(seen, None)} ${contains(seen, 0)} ${contains(seen, 4)}")
    let names: Mut Map<Str?, Int> = Mut Map()
    put(names, "ada", 1)
    put(names, None, 2)
    put(names, "ada", 3)
    let missing: Str? = None
    let ada = get(names, "ada")
    let anon = get(names, missing)
    if ada is Int ada_int && anon is Int anon_int {
        println("${size(names)} ${ada_int} ${anon_int}")
    }
    let built = Set<Str?>("x", None, "x")
    println("${size(built)} ${contains(built, None)}")
}
//= stdout
//= 3 true true false
//= 2 3 2
//= 2 true
