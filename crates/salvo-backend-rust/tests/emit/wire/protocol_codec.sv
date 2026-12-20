// The wire format: a struct's and a protocol's codecs, and the protocol hash
// [net-wire-format] [rs-wire].

//--- a_protocol_with_a_wire_form_gets_a_codec_and_a_hash
// [net-wire-format] [rs-wire] Every scalar, `Str`, `Bytes`, an optional, a list of
// structs, a three-armed union with a `None` arm — encoded and decoded, and
// the bytes printed as hex. **The hex is the parity assertion**: the Kotlin
// backend runs the same program and must print the same bytes, since a
// Kotlin node and a Rust node share a group. A malformed input decodes to
// `None`. The trailing `Ledger` protocol has a wire form, so its message
// codec and `__PROTO_Ledger` are generated.
import std/net/
import std/codec/

struct Point { x: Int, y: Long }
struct Tag { name: Str }
//~ emits(main.rs): impl crate::wire::__Wire_ for Pin {
// The union codec.
//~ emits(main.rs): impl crate::wire::__Wire_ for CircleOrSquare {
struct Pin { at: Point, label: Str?, tags: List<Tag>, kind: Circle | Square | None, raw: Bytes, ok: Bool }
struct Circle { r: Double }
struct Square { side: Float }

fn main() [use] {
    use StdConsole()
    let p = Pin {
        at: Point { x: -2, y: 5000000000 },
        label: "home",
        tags: List(Tag { name: "a" }, Tag { name: "bé" }),
        kind: Square { side: 1.5 },
        raw: to_bytes("hi"),
        ok: true
    }
    //~ emits(main.rs): crate::wire::salvo_encode(&
    let bytes = encode(p)
    println("${size(bytes)} bytes: ${to_hex(bytes)}")
    //~ emits(main.rs): crate::wire::salvo_decode::<crate::Pin>(&
    let back = decode<Pin>(bytes)
    if back is None {
        println("decode failed")
        return
    }
    let Some back_some = back
    println("${back_some.at.x} ${back_some.at.y} ${back_some.label ?: "-"} ${size(back_some.tags)} ${back_some.ok}")
    let kind = back_some.kind
    when kind {
        is Circle { println("circle") }
        is Square kind_square { println("square ${kind_square.side}") }
        is None { println("no kind") }
    }
    let bad = decode<Point>(to_bytes("x"))
    println("bad is none: ${bad is None}")
    println("int: ${to_hex(encode(258))}  str: ${to_hex(encode("é"))}  opt: ${to_hex(encode(none_int()))}")
}

fn none_int() -> Int? { return None }

//~ emits(main.rs): impl crate::wire::__Wire_ for __Msg_Ledger_ {
//~ emits(main.rs): pub const __PROTO_Ledger_: &str = "
actor effect Ledger {
    send fn record(entry: Str, amount: Long) => !entry, !amount
    send fn close()
}

type CircleOrSquare = Circle | Square

//--- a_subset_is_checked_where_it_is_decoded
// [union-wire] A message parameter, a struct field and a literal subset are checked after the decode, by arm
// name (`__arm_`) or by value, and a decode that falls outside returns `None`.
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

//~ emits(main.rs): matches!(__n0_.as_str(), "Ping" | "Pong")
struct Envelope { body: Ping | Pong, mode: "fast" | "slow" }

//~ emits(main.rs): matches!((&__v_).as_str(), "fast" | "slow")
actor effect Sink {
    //~ emits(main.rs): crate::wire::__Wire_::__arm_(&__v_).is_some_and(|__n0_| matches!(__n0_.as_str(), "Ping" | "Pong"))
    send fn put(e: Ping | Pong) => !e
}

fn main() [use] {
    use StdConsole()
    println(decode<Envelope>(encode(Envelope { body: Ping { n: 1 }, mode: "fast" })) is None)
}

//--- a_subset_no_decoder_can_check_fails_closed
// [union-wire] A struct that holds a subset the checker did not place a check on (a subset as an
// argument of a union) still gets a codec, and that codec never admits a value for the field: the
// decode fails instead of reading the ceiling unchecked.
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

struct Holder { r: Result<Ping | Pong, Str> }

//~ emits(main.rs): if !(false) { return None; }
fn pack(h: Holder) -> Bytes => !h {
    return encode(h)
}

fn main() [use] {
    use StdConsole()
    println("never decoded")
}
//= stdout
//= never decoded
