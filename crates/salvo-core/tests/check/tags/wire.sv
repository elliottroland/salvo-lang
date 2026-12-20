// [union-tag-type] [net-noremote] A tag travels as its payload, so a message with a
// tag over a `noremote` payload keeps the payload's blocker at the crossing
// site.
import std/net/

type Verdict<T, E> = Good T | Bad E

noremote struct Canvas { n: Int }

actor effect Painter { send fn paint(c: Verdict<Canvas, Int>.Good Canvas) => !c }

actor effect Mixed { send fn paint(c: Verdict<Canvas, Int>) => !c }

// A struct field is a written type the wire reads without the checker's
// lowering (`wire::approx_ty`).
struct Holder { c: Verdict<Verdict<Int, Canvas>, Int> }

// A bare tag in a struct field is its union's arm, read by the wire as the checker lowers it.
type Painted = Fine Canvas | Smudged Int

struct BareHolder { c: Fine Canvas }

actor effect BareFielded { send fn paint(h: BareHolder) => !h }

actor effect Fielded { send fn paint(h: Holder) => !h }

actor effect Counter { send fn bump(n: Verdict<Int, Int>) => !n }

fn named() -> None {
    let _ok = protocol<Counter>()
    //~ error[net-noremote:group-across-nodes]
    let _bad = protocol<Painter>()
    //~ error[net-noremote:group-across-nodes]
    let _also = protocol<Mixed>()
    //~ error[net-noremote:group-across-nodes]
    let _field = protocol<Fielded>()
    //~ error[net-noremote:group-across-nodes]
    let _bare = protocol<BareFielded>()
}
