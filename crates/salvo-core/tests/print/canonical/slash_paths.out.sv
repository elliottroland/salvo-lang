// [path-slash] The selectors and imports as they were written, and a division
// with and without its spaces.

import shop/Person.cmp
import shop/list/
import std/core/list/
import std/json

struct Point : Ordered<self> by auto/, Hashed<self> by auto/hash, ToStr<self> by auto/ {
    x: Int
}

fn calls(xs: List<Int>, a: Int, b: Int, c: errors/Cancelled) -> Int {
    let n = seq/map(xs, double)
    let m = core/list/size(xs)
    let o = xs.(core/list/size)()
    let p = xs.(core/list/size)()
    let q = h.(Net.close)()
    let r = xs.(List.get)(0)
    let e: errors/Cancelled = c
    let d = a / 2
    let f = a / b
    return a * b + a / (b) - a % b
}

fn own(xs: List<Person>) -> Int {
    sort(xs, cmp = /Person.cmp)
    return /cmp(1, 2)
}

fn slot(s: SortedSet<Str>(main/by_len), t: Heap<Person>(Person.cmp), u: Heap<Person>(/cmp)) -> Int {
    return 0
}

fn notify() -> None {
    let k = replyto net/finish("row")
}

fn comments(xs: List<Int>) -> Int {
    // before
    let a = core/list/size(xs) // after the call
    let b = seq/map(
        xs, // the list
        double // the function
    )
    let c = xs.(core/list/size)() // trailing
    return a
}
