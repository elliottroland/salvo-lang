// destructuring a generic struct [var-let-destructure]
//
// A generic struct's fields bind at its type arguments, in a `let` and in a
// `for` head alike: the IR types each binding as the checker did, where it
// once read the declaration's unsubstituted `K` and `V` and neither backend
// could build the result. Map entries, a user `Pair<A, B>`, a struct inside
// a tuple, `_` slots and renamed fields.

//--- generic_struct_patterns

struct Pair<A, B> { first: A, second: B }

fn main() [use] -> None {
    use StdConsole
    let ages: Map<Str, Int> = Map("ada": 36, "grace": 45)
    for { key, value: age } in entries(ages) {
        println("${key} ${age}")
    }
    for e in entries(ages) {
        let { key: who, value: _ } = e
        println(who)
    }
    let pairs: List<Pair<Str, (Int, Bool)>> = List(
        Pair<Str, (Int, Bool)> { first: "x", second: (1, true) },
        Pair<Str, (Int, Bool)> { first: "y", second: (2, false) }
    )
    for { first: name, second } in iter(pairs) {
        let (n, _) = second
        println("${name} ${n} ${second.1}")
    }
    for { second: _, first } in iter(pairs) {
        println(first)
    }
    // A list walked directly is a native loop: its own lowering.
    for { first: name, second } in pairs {
        let (n, flag) = second
        println("${name} ${n} ${flag}")
    }
    let p = Pair<Int, Str> { first: 7, second: "seven" }
    let { first: n, second: word } = p
    println("${n} ${word}")
    let indexed: List<(Int, Pair<Str, Int>)> = List((0, Pair<Str, Int> { first: "a", second: 10 }), (1, Pair<Str, Int> { first: "b", second: 20 }))
    for (i, { first: label, second: _ }) in iter(indexed) {
        println("${i} ${label}")
    }
    for (i, { first: _, second: amount }) in indexed {
        println("${i} ${amount}")
    }
    let (j, { first, second: total }) = (2, Pair<Str, Int> { first: "c", second: 30 })
    println("${j} ${first} ${total}")
}
//= stdout
//= ada 36
//= grace 45
//= ada
//= grace
//= x 1 true
//= y 2 false
//= x
//= y
//= x 1 true
//= y 2 false
//= 7 seven
//= 0 a
//= 1 b
//= 0 10
//= 1 20
//= 2 c 30
