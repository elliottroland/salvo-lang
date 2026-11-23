// [rs-place] A locator answering a place of its own `T` in a list or a
// deque (`proj(xs) T`) is emitted once over `Placed`, and each call picks how
// the place is held: the path into the container for an owned element, the
// value itself for a Copy scalar, the caller's own marker where a locator
// forwards a place of its own `T`. Rust emit data `types/placed.sv`.

//--- places_of_a_type_variable_collapse_where_the_call_binds_it
import std.heap.heap_of
import std.heap.peek
import std.heap.push

struct Player canbe Mut { name: Str, hp: Int }

fn second<T>(xs: List<T>) -> proj(xs) T? => xs {
    return get(xs, 1)
}

fn second_on<T>(xs: List<T>) -> proj(xs) T? => xs {
    return second(xs)
}

// A place of its own `T` taken as a handle in its body, then answered.
fn second_kept<T>(xs: List<T>) -> proj(xs) T? => xs {
    let p = second(xs) ?: unreachable!()
    return p
}

fn second_then<T>(xs: List<T>, f: (x: T) -> Int) -> Int {
    let p = second(xs) ?: unreachable!()
    return f(p)
}

fn first_where<T>(xs: List<T>, keep: (x: T) -> Bool) -> proj(xs) T? => xs {
    for x in xs {
        if keep(x) {
            return x
        }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let ints = List(4, 5, 6)
    println(second(ints) ?: 0)
    println(second_on(ints) ?: 0)
    println(second_kept(ints) ?: 0)
    println(second_then(ints, (x) -> x * 10))
    println(first_where(ints, (x) -> x > 4) ?: 0)
    let squad = Mut List(Mut Player { name: "ann", hp: 1 }, Mut Player { name: "bo", hp: 9 })
    let p = second_on(squad) ?: unreachable!()
    p.hp = 7
    let k = second_kept(squad) ?: unreachable!()
    k.hp = k.hp + 1
    let q = first_where(squad, (x) -> x.hp < 5) ?: unreachable!()
    q.hp = 3
    for x in squad {
        println("${x.name} ${x.hp}")
    }
    let names = List("a", "bb", "ccc")
    let long = filter(names, (n) -> size(n) > 1)
    println(second(long) ?: "none")
    let h = heap_of<Int>()
    push(h, 4)
    push(h, 2)
    println(peek(h))
    let hs = heap_of<Str>()
    println(peek(hs) ?: "empty")
    push(hs, "b")
    println(peek(hs))
    let d = mut_deque_of<Mut Player>()
    add_last(d, Mut Player { name: "cy", hp: 2 })
    let f = first(d) ?: unreachable!()
    f.hp = 20
    println((last(d) ?: unreachable!()).hp)
    let di = mut_deque_of<Int>()
    add_last(di, 8)
    add_first(di, 7)
    println(first(di) ?: 0)
    println(last(di) ?: 0)
    let i = 1
    if i is Idx(di) {
        println(get(di, i))
    }
}
//= stdout
//= 5
//= 5
//= 5
//= 50
//= 5
//= ann 3
//= bo 8
//= ccc
//= 2
//= empty
//= b
//= 20
//= 7
//= 8
//= 8
