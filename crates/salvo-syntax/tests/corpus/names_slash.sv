// [path-slash] Module paths with `/`, in every position a name stands.
import std/json
import std/core/list/
import shop/Person.cmp as person_cmp

struct Point : Ordered<self> by auto/, Hashed<self> by derive/auto, ToStr<self> by auto {
    x: Int
    y: Int
}

fn calls(xs: List<Int>, a: Int, b: Int, h: Handle) -> Int {
    let mapped = seq/map(xs, double)
    let size = core/list/size(xs)
    let nested = std/core/list/List.new_empty<Int>()
    let value = shop/Person.cmp
    let tag = errors/Cancelled
    let literal = errors/Cancelled { why: "stopped" }
    let division = a / b
    let spaced = a / b / 2
    let digit = a/2
    let group = (a)/b
    return size
}

fn receivers(xs: List<Int>, h: Handle) -> Int {
    let a = xs.(core/list/size)()
    let b = xs.(List.get)(0)
    let c = h.(Net.close)()
    let d = xs.(std/core/list/size)()
    let e = xs.(Idx.get)(0)
    let pair = (xs.size, xs.count)
    xs.(size, count) = (1, 2)
    return a
}

fn own(xs: List<Person>) -> Int {
    let f = /cmp
    let g = /Person.cmp
    let h = /cmp(1, 2)
    sort(xs, cmp = /Person.cmp)
    return f
}

fn typed(c: errors/Cancelled, s: SortedSet<Str>(core/str/by_len)) -> errors/Cancelled {
    let r: errors/Cancelled = c
    return r
}

qualifier Sized for List<Int> {
    refn core/list/size(xs: List<Int>) => xs: +Sized
}

fn notify() -> None {
    let k = replyto net/finish("row")
}

comptime fn show<T is Struct>(value: T) [] -> Str => value {
    return [json/to_json(value)]
}

fn qualified(a: Mut shop/Cart, b: lent shop/Cart, c: Positive errors/Count Int, d: shop/Cart?) -> Mut shop/Cart {
    return a
}
