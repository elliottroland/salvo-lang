// [net-noremote] [comptime-fields] [decl-env] A message parameter that names a `noremote` or
// compile-time alias has no wire form, whether the alias is named directly, through another alias,
// inside a tuple or a list, or as the alias of a `noremote` struct. The checker's lowering expands
// the alias, so the block is read off the written names; the refusal names the type as written.
import std/net/

noremote type Local = Int
type Again = Local
noremote struct Canvas { n: Int }
type Painting = Canvas

actor effect A { send fn put(x: Local) => !x }
actor effect B { send fn put(x: Again) => !x }
actor effect C {
    //~ error[comptime-fields:data-position]
    send fn put(x: Type) => !x
}
actor effect D { send fn put(x: (Int, Local)) => !x }
actor effect F { send fn put(x: Painting) => !x }
actor effect G { send fn put(x: List<Again>) => !x }
actor effect Fine { send fn put(x: Int) }

fn named() -> None {
    //~ error[net-noremote:group-across-nodes]
    let _a = protocol<A>()
    //~ error[net-noremote:group-across-nodes]
    let _b = protocol<B>()
    //~ error[net-noremote:group-across-nodes]
    let _c = protocol<C>()
    //~ error[net-noremote:group-across-nodes]
    let _d = protocol<D>()
    //~ error[net-noremote:group-across-nodes]
    let _f = protocol<F>()
    //~ error[net-noremote:group-across-nodes]
    let _g = protocol<G>()
    let _fine = protocol<Fine>()
}
