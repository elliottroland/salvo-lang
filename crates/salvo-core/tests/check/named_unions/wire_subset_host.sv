// [union-wire] [platform-check] What the host hands back at a subset's type is checked by arm name. A
// subset the check cannot be placed on is refused.

//--- a_subset_result_is_checked
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

struct Holder { body: Ping | Pong }

//~ warning[platform-check:element-cost]
platform fn many() [] -> List<Ping | Pong>
platform fn one() [] -> Ping | Pong
platform fn maybe() [] -> (Ping | Pong)?
platform fn held() [] -> Holder
platform fn whole() [] -> Event

effect Source {
    fn next() [] -> Ping | Pong
    fn later(out: Reply<Ping | Pong>) [] -> None => !out
}

platform handler HostSource() for Source

//--- a_subset_inside_another_unions_payload_is_refused
struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

//~ error[union-wire:subset-not-yet]
platform fn wrapped() [] -> Result<Ping | Pong, Str>

//--- decode_as_a_value_at_a_subset_is_refused
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

fn read(b: Bytes) -> None => !b {
    //~ error[union-wire:subset-not-yet]
    let _f: (Bytes) -> (Ping | Pong)? = decode
    let whole: (Bytes) -> Event? = decode
    let _x = whole(b)
}

//--- decode_filling_an_implicit_at_a_subset_is_refused
import std/codec/

struct Ping { n: Int }
struct Pong { n: Int }
struct Done { n: Int }
type Event = Ping | Pong | Done

fn read<T>(b: Bytes, ?decode: (b: Bytes) -> T?) -> T? => b {
    return decode(b)
}

fn apply<T>(w: T, f: (b: Bytes) -> T?, b: Bytes) -> T? => b, !w {
    return f(b)
}

fn use_them(b: Bytes, w: Ping | Pong) -> None => !w {
    //~ error[union-wire:subset-not-yet]
    let _r = read<Ping | Pong>(b)
    let _whole = read<Event>(b)
    //~ error[union-wire:subset-not-yet]
    let _s = apply(w, decode, b)
}
