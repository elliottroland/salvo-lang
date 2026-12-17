// [kt-union-class] [rs-union-enum] A union declared in a namespace, to any depth: built, matched,
// held by a free union, carried by an actor message and written on the wire.

//--- a_union_in_a_namespace
import std.codec

namespace Shapes {
    struct Sq { side: Int }
    struct Ci { r: Int }
    type Shape = Shapes.Sq | Shapes.Ci
}

fn area(s: Shapes.Shape) -> Int {
    return when s {
        is .Sq s_sq { s_sq.side * s_sq.side }
        is .Ci s_ci { 3 * s_ci.r * s_ci.r }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let a: Shapes.Shape = Shapes.Sq { side: 2 }
    let b: Shapes.Shape = Shapes.Ci { r: 2 }
    println("${area(a)} ${area(b)}")
    if b is Shapes.Ci {
        println("circle")
    }
    println(to_hex(encode(a)))
    let back = decode<Shapes.Shape>(encode(b))
    if back is Shapes.Shape back_shape {
        println(area(back_shape))
    }
}
//= stdout
//= 4 12
//= circle
//= 00000002537100000002
//= 12

//--- a_two_level_namespace_with_a_free_union_and_an_actor_message
namespace Outer {
    namespace Inner {
        struct Low { n: Int }
        struct High { n: Int }
        type Level = Outer.Inner.Low | Outer.Inner.High
    }
}

fn show(l: Outer.Inner.Level) -> Str {
    return when l {
        is .Low l_low { "low ${l_low.n}" }
        is .High l_high { "high ${l_high.n}" }
    }
}

struct Timeout { ms: Int }
type Outcome<T, ...E> = Done T ?| Fail ...E

fn either(r: Outcome<Int, Outer.Inner.Level | Timeout>) -> Str => r {
    if r is Timeout { return "timeout ${r.ms}" }
    if r is Outer.Inner.Level { return show(r) }
    return "done"
}

actor effect Sink {
    send fn put(l: Outer.Inner.Level, out: Reply<Str>) => !l, !out
}

handler Echo() for Ordered Sink {
    mailbox { capacity: 4 }
    send fn put(l: Outer.Inner.Level, out: Reply<Str>) => !l, !out {
        send(out, show(l))
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let a: Outer.Inner.Level = Outer.Inner.High { n: 7 }
    let f: Outcome<Int, Outer.Inner.Level | Timeout> = Fail(a)
    let g: Outcome<Int, Outer.Inner.Level | Timeout> = Fail(Timeout { ms: 5 })
    println("${either(f)} ${either(g)}")
    let p = pool(1)
    let sink = spawn Echo() on p
    println(waitfor out: Reply<Str> { sink.put(Outer.Inner.Low { n: 3 }, out) })
}
//= stdout
//= high 7 timeout 5
//= low 3

//--- a_generic_union_a_subset_and_an_optional_in_a_namespace
namespace Net {
    struct Ok { n: Int }
    struct Err { code: Int }
    struct Skip { }
    type Reply<T> = Good T | Bad Net.Err
    type Pick = Net.Ok | Net.Err | Net.Skip
}

fn code(p: Net.Pick) -> Int {
    return when p {
        is .Ok p_ok { p_ok.n }
        is .Err p_err { p_err.code }
        is .Skip { 0 }
    }
}

fn both(p: Net.Ok | Net.Err) -> Net.Pick => !p {
    return p
}

fn first_err(a: Net.Pick, b: Net.Pick) -> Net.Pick? => !a, !b {
    if a is Net.Err a_err { return a_err }
    if b is Net.Err b_err { return b_err }
    return None
}

fn main() [use] -> None {
    use StdConsole()
    let p: Net.Pick = both(Net.Err { code: 4 })
    println(code(copy(p)))
    let one: Net.Pick = Net.Ok { n: 1 }
    let q: Net.Pick? = first_err(one, p)
    if q is Net.Pick q_pick { println(code(q_pick)) }
    let r: Net.Reply<Str> = Good("text")
    println(when r {
        is Good { "good" }
        is Bad { "err" }
    })
}
//= stdout
//= 4
//= 4
//= good

//--- a_namespaced_union_crosses_a_platform_fn
// BACKENDS: kotlin
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*
fun pick(n: Int): Shapes.Shape {
    return when (n) { 1 -> Shapes.Shape.Sq(Shapes.Sq(3)); else -> Shapes.Shape.Ci(Shapes.Ci(n)) }
}
// FILE: main.sv
namespace Shapes {
    struct Sq { side: Int }
    struct Ci { r: Int }
    type Shape = Shapes.Sq | Shapes.Ci
}

platform fn pick(n: Int) [] -> Shapes.Shape

fn describe(s: Shapes.Shape) -> Str {
    return when s {
        is .Sq s_sq { "sq ${s_sq.side}" }
        is .Ci s_ci { "ci ${s_ci.r}" }
    }
}

fn main() [use] {
    use StdConsole()
    println("${describe(pick(1))} ${describe(pick(5))}")
}
//= stdout
//= sq 3 ci 5

//--- a_namespaced_union_a_host_builds_by_its_factories
// BACKENDS: kotlin
// A host builds a namespaced union with the factory object named by the path joined with `_`.
// FILE: salvo.toml
[project]
name = "case"

[build]
platform = "platform"
// FILE: platform/main.kt
package salvo.platform.main

import salvo.*
import salvo.main.*
fun widen(n: Int): Ns.Wider {
    return when (n) { 1 -> Ns_Widers.str("a"); 2 -> Ns_Widers.str("zz"); else -> Ns_Widers.valid("v") }
}
// FILE: main.sv
namespace Ns {
    type Wider = "a" | Other Str | Valid Str
}

platform fn widen(n: Int) [] -> Ns.Wider

fn wide(w: Ns.Wider) -> Str {
    return when w {
        is "a" { "A" }
        is Other w_other { "other ${w_other}" }
        is Valid w_valid { "valid ${w_valid}" }
    }
}

fn main() [use] {
    use StdConsole()
    println("${wide(widen(1))} ${wide(widen(2))} ${wide(widen(3))}")
}
//= stdout
//= A other zz valid v

//--- a_union_in_the_namespace_beside_an_effect
actor effect Inv {
    send fn put(n: Int, out: Reply<Str>) => !out
}

namespace Inv {
    struct A { n: Int }
    struct B { n: Int }
    type U = Inv.A | Inv.B
}

handler Store() for Ordered Inv {
    mailbox { capacity: 4 }
    send fn put(n: Int, out: Reply<Str>) => !out {
        send(out, "put ${n}")
    }
}

fn pick(u: Inv.U) -> Str {
    return when u {
        is .A u_a { "a ${u_a.n}" }
        is .B u_b { "b ${u_b.n}" }
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let u: Inv.U = Inv.B { n: 2 }
    println(pick(u))
    let p = pool(1)
    let s = spawn Store() on p
    println(waitfor out: Reply<Str> { s.put(1, out) })
}
//= stdout
//= b 2
//= put 1
