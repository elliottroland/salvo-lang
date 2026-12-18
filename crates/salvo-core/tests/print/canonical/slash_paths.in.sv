// [path-slash] The selectors and imports as they were written, and a division
// with and without its spaces.
import std.json
import std.core.list
import shop.Person.cmp
import shop/list/

struct Point : Ordered<self> by auto/, Hashed<self> by hash@auto, ToStr<self> by @auto {
    x: Int
}

fn calls(xs: List<Int>, a: Int, b: Int, c: Cancelled@errors) -> Int {
    let n = map@seq(xs, double)
    let m = size@core.list(xs)
    let o = xs.size@core.list()
    let p = xs.(core/list/size)()
    let q = h.(Net.close)()
    let r = xs.(List.get)(0)
    let e: Cancelled@errors = c
    let d = a/2
    let f = a / b
    return a*b+a/(b)-a%b
}

fn own(xs: List<Person>) -> Int {
    sort(xs, cmp = /Person.cmp)
    return /cmp(1, 2)
}

fn slot(s: SortedSet<Str>(by_len@main), t: Heap<Person>(cmp@Person), u: Heap<Person>(/cmp)) -> Int {
    return 0
}

fn notify() -> None {
    let k = replyto finish@net("row")
}

fn comments(xs: List<Int>) -> Int {
    // before
    let a = size@core.list(xs) // after the call
    let b = seq/map(
        xs, // the list
        double, // the function
    )
    let c = xs.size@core.list() // trailing
    return a
}
