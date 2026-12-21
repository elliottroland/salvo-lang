// The wire format [net-wire-format] [kt-wire]: codecs and protocol hashes.

//--- a_protocol_with_a_wire_form_gets_a_codec_and_a_hash
// The Rust backend's `WIRE_DEMO`, verbatim, with the same expected hex — the
// byte-for-byte parity assertion for the wire [net-wire-format] [kt-wire].
import std/net/
import std/codec/

struct Point { x: Int, y: Long }
struct Tag { name: Str }
//~ emits: object __Codec_Pin_ : salvo.WireCodec<Pin> {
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
    //~ emits: salvo.salvoEncode(
    let bytes = encode(p)
    println("${size(bytes)} bytes: ${to_hex(bytes)}")
    //~ emits: salvo.salvoDecode(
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

//~ emits: object __Codec___Msg_Ledger__ : salvo.WireCodec<__Msg_Ledger_> {
//~ emits: const val __PROTO_Ledger_: String = "
actor effect Ledger {
    send fn record(entry: Str, amount: Long) => !entry, !amount
    send fn close()
}

type CircleOrSquare = Circle | Square

//--- a_subset_no_decoder_can_check_fails_closed
// [union-wire] A struct that holds a subset the checker did not place a check on still gets a
// codec, and that codec never admits a value for the field.
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

//~ emits: salvo.RefusedCodec(
struct Holder { r: Result<Ping | Pong, Str> }

fn pack(h: Holder) -> Bytes => !h {
    return encode(h)
}

fn main() [use] {
    use StdConsole()
    println("never decoded")
}
//= stdout
//= never decoded
