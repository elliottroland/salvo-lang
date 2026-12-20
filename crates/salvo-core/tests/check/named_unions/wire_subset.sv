// [union-wire] A subset of a named union is checked where it is decoded: at a message parameter
// and at a struct field, by arm name, so both are accepted. A position nothing checks is refused
// (`union-wire:subset-not-yet`): a `Reply` payload, a host result, a type argument of a struct or
// a union, an array element, and `decode<T>` of a subset itself.
//--- a_subset_in_a_message_is_accepted
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

actor effect Sink {
    send fn put(e: Ping | Pong) => !e
    send fn all(e: Event) => !e
}

//--- a_one_arm_subset_in_a_message_is_accepted
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

actor effect Sink {
    send fn put(r: Result<Int, Str>.Ok) => !r
}

//--- a_subset_inside_a_struct_a_message_carries_is_accepted
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

actor effect Sink {
    send fn put(e: Envelope) => !e
    send fn many(es: List<Envelope>) => !es
}

//--- a_subset_in_a_list_or_an_option_is_accepted
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

actor effect Sink {
    send fn put(es: List<Ping | Pong>) => !es
    send fn maybe(e: (Ping | Pong)?) => !e
}

//--- a_literal_subset_in_a_message_is_accepted
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

type Mode = "fast" | "slow" | "off"

actor effect Sink {
    send fn put(m: "fast" | "slow") => !m
    send fn mode(m: Mode) => !m
}

//--- a_subset_in_a_reply_is_refused
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

actor effect Source {
    //~ error[union-wire:subset-not-yet]
    send fn next(out: Reply<Ping | Pong>) => !out
}

//--- a_subset_as_a_struct_argument_in_a_message_is_placed
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

actor effect Sink {
    send fn put(e: Boxed<Ping | Pong>) => !e
}

//--- decode_of_a_subset_is_placed
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

fn read(b: Bytes) -> None {
    let _e = decode<Ping | Pong>(b)
}

//--- a_struct_a_message_carries_with_a_subset_argument_is_placed
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

struct HoldsBoxed {
    b: Boxed<Ping | Pong>
}
actor effect Sink {
    send fn put(e: HoldsBoxed) => !e
}

//--- a_subset_of_a_union_whose_payload_is_a_subset_is_refused
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

struct HoldsResult {
    r: Result<Ping | Pong, Str>
}
actor effect Sink {
    //~ error[union-wire:subset-not-yet]
    send fn put(e: HoldsResult) => !e
}

//--- a_struct_with_a_subset_argument_is_placed_at_decode
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

struct HoldsBoxed {
    b: Boxed<Ping | Pong>
}
fn read(b: Bytes) -> None {
    let _e = decode<HoldsBoxed>(b)
}

//--- a_union_that_mixes_a_literal_with_another_arm_is_refused
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

struct Envelope {
    body: Ping | Pong
}

struct Boxed<T> {
    inner: T
}

type Mixed = "a" | Int
actor effect Sink {
    //~ error[union-wire:subset-not-yet]
    send fn put(m: Mixed) => !m
}

//--- a_subset_as_the_argument_of_a_named_union_is_refused
import std/codec/

struct Ping {
    n: Int
}
struct Pong {
    n: Int
}
struct Done {
    n: Int
}
type Event = Ping | Pong | Done

actor effect Sink {
    //~ error[union-wire:subset-not-yet]
    send fn put(r: Result<Ping | Pong, Str>) => !r
}

fn read(b: Bytes) -> None {
    //~ error[union-wire:subset-not-yet]
    let _e = decode<Result<Ping | Pong, Str>>(b)
}
