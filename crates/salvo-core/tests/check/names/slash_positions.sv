// [path-slash] A module path in each position a selector stood: a type, a
// struct literal, an `is` test, a `by` clause, a refinement, a mint and a
// comptime call.

//--- a type is named through its module
import errors/Cancelled

struct Holder {
    c: errors/Cancelled
}

type Either = errors/Cancelled | Int

fn fresh(why: Str) -> errors/Cancelled => !why {
    return errors/Cancelled { why: why }
}

fn all(cs: List<errors/Cancelled>) -> Int {
    return cs.size()
}

fn test(v: Either) -> Int {
    return when v {
        is errors/Cancelled { 1 }
        is Int { 2 }
    }
}

fn main() -> None {
    let h = Holder { c: fresh("x") }
    let e: Either = h.c
    let _c = test(e)
}
// FILE: errors.sv
export struct Cancelled {
    why: Str
}

//--- a by clause names its module or its function
struct Pair {
    a: Int
    b: Int
}

fn eq(a: Pair, b: Pair) [] -> Bool => a, b by auto/eq

fn hash(value: Pair) [] -> Long => value by auto/hash

struct Point : Ordered<self> by auto/ {
    x: Int
    y: Int
}

//--- a mint names the module of its send fn
// FILE: lib.sv
export send fn formatted(label: Str, n: Int) => !label {}
// FILE: main.sv
import lib/formatted

actor effect Counter {
    send fn total(out: Reply<Int>) => !out
}

handler Counting() for Counter {
    mailbox { capacity: 4 }

    send fn total(out: Reply<Int>) {
        out.send(1)
    }
}

send fn formatted(label: Str, n: Int) => !label {}

fn go() [use, spawn] {
    let c = spawn Counting() on pool(1)
    //~ error[task-mint:ambiguous-send]
    c.total(replyto formatted("a"))
    c.total(replyto main/formatted("a"))
    c.total(replyto lib/formatted("a"))
}

//--- a comptime call names the module of its template
import one
import two

struct Holder {
    pair: (Int, Int)
}

comptime fn chosen<T is Struct>(t: T) [] -> Str {
    let out = Mut Str("")
    [for field in T.fields] {
        string/append(out, [two/show(t.[field])])
    }
    return out
}

fn chosen(t: Holder) [] -> Str by chosen

fn uses(h: Holder) [] -> Str {
    return chosen(h)
}
// FILE: one.sv
export comptime fn show<T is Tuple>(t: T) [] -> Str {
    return "one"
}
// FILE: two.sv
export comptime fn show<T is Tuple>(t: T) [] -> Str {
    return "two"
}

//--- a refinement names the module of its target
export qualifier Filled<T> for List<T> {
    refn core/list/add(list: Mut List<T>, elem: T) => list: +Filled
}

fn fill(xs: Mut List<Int>) [] -> None => !xs {
    add(xs, 1)
}

//--- a type after a qualifier, a deduction and an established claim
import shop/Cart

fn fill(c: Mut shop/Cart) [] -> None => !c {
    c.items = 1
}

fn read(c: shop/Cart) [] -> Int {
    return c.items
}

fn make(items: Int) [] -> Mut shop/Cart {
    return Mut shop/Cart { items: items }
}
// FILE: shop.sv
export struct Cart canbe Mut {
    items: Int
}
