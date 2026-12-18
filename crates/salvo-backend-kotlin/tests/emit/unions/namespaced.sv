// [kt-union-class] A union declared in a namespace is a `sealed interface` nested in the
// namespace's `object`, to any depth, its arm classes nested in it and distinct from the
// namespace's structs of the same names. (A union named like a namespace is the checker's
// `union-decl:namespace-name`.)

//--- a_union_declared_in_a_namespace
namespace Shapes {
    struct Sq { side: Int }
    struct Ci { r: Int }
    //~ emits: object Shapes {
    //~ emits:     sealed interface Shape {
    //~ emits:         data class Sq(override val value: salvo.main.Shapes.Sq) : Shape
    //~ emits:         data class Ci(override val value: salvo.main.Shapes.Ci) : Shape
    type Shape = Shapes.Sq | Shapes.Ci
}

fn area(s: Shapes.Shape) -> Int {
    //~ emits: (s is Shapes.Shape.Sq) -> {
    return when s {
        is .Sq s_sq { s_sq.side * s_sq.side }
        is .Ci s_ci { 3 * s_ci.r * s_ci.r }
    }
}

fn main() [use] -> None {
    use StdConsole()
    //~ emits: val s: Shapes.Shape = Shapes.Shape.Sq(Shapes.Sq(side = 2))
    let s: Shapes.Shape = Shapes.Sq { side: 2 }
    println(area(s))
}

//--- a_union_declared_two_namespaces_deep
namespace Outer {
    namespace Inner {
        struct Low { n: Int }
        struct High { n: Int }
        //~ emits: object Outer {
        //~ emits:     object Inner {
        //~ emits:         sealed interface Level {
        //~ emits:             data class Low(override val value: salvo.main.Outer.Inner.Low) : Level
        type Level = Outer.Inner.Low | Outer.Inner.High
    }
}

//~ emits: fun rank(l: Outer.Inner.Level): Int {
fn rank(l: Outer.Inner.Level) -> Int {
    //~ emits: (l is Outer.Inner.Level.High) -> {
    return when l {
        is .Low { 1 }
        is .High l_high { l_high.n }
    }
}

fn main() [use] -> None {
    use StdConsole()
    let l: Outer.Inner.Level = Outer.Inner.High { n: 2 }
    println(rank(l))
}

//--- a_namespaced_union_on_the_wire_has_a_codec_beside_the_unions
namespace Shapes {
    struct Sq { side: Int }
    struct Ci { r: Int }
    type Shape = Shapes.Sq | Shapes.Ci
}

import std.codec

fn main() [use] -> None {
    use StdConsole()
    let s: Shapes.Shape = Shapes.Ci { r: 1 }
    //~ emits(unions/salvo_main_Shapes_ShapeCodec.kt): class salvo_main_Shapes_ShapeCodec(
    //~ emits(unions/salvo_main_Shapes_ShapeCodec.kt): is salvo.main.Shapes.Shape.Ci ->
    println(to_hex(encode(s)))
}

//--- a_union_two_namespaces_below_an_effects_namespace_is_refused
//~ refused[kt-ir:unrenderable-type]
actor effect Inv {
    send fn put(n: Int)
}

namespace Inv {
    namespace Sub {
        struct A { n: Int }
        struct B { n: Int }
        type U = Inv.Sub.A | Inv.Sub.B
    }
}

fn main() [use] -> None {
    use StdConsole()
    let u: Inv.Sub.U = Inv.Sub.A { n: 1 }
    println(when u { is .A { "a" } is .B { "b" } })
}
