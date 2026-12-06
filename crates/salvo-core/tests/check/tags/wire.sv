// [union-tag-type] [net-noremote] A tag travels as its payload, so a message with a
// tag over a `noremote` payload keeps the payload's blocker at the crossing
// site.
import std.net

type Verdict<T, E> = Good T | Bad E

noremote struct Canvas { n: Int }

actor effect Painter { send fn paint(c: Good Canvas) => !c }

actor effect Mixed { send fn paint(c: Good Canvas | Bad Int) => !c }

// A struct field is a written type the wire reads without the checker's
// lowering (`wire::approx_ty`).
struct Holder { c: Good (Bad Canvas) | Bad Int }

actor effect Fielded { send fn paint(h: Holder) => !h }

actor effect Counter { send fn bump(n: Good Int | Bad Int) => !n }

fn named() -> None {
    let _ok = protocol<Counter>()
    //~ error[net-noremote:group-across-nodes]
    let _bad = protocol<Painter>()
    //~ error[net-noremote:group-across-nodes]
    let _also = protocol<Mixed>()
    //~ error[net-noremote:group-across-nodes]
    let _field = protocol<Fielded>()
}
