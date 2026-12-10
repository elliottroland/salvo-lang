// [union-wire] A proper subset of a named union where a value crosses a wire or
// the host boundary is refused until decoding checks it; the whole ceiling is
// accepted, and a literal subset keeps today's unchecked decode.

//--- a_subset_in_a_message_is_refused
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
    send fn put(e: Ping | Pong) => !e
    send fn all(e: Event) => !e
}

//--- a_one_arm_subset_in_a_message_is_refused
// One arm is held as its union at run time, and decoding does not check its tag yet.
actor effect Sink {
    //~ error[union-wire:subset-not-yet]
    send fn put(r: Result<Int, Str>.Ok) => !r
}

//--- a_subset_in_a_reply_is_refused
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

actor effect Source {
    //~ error[union-wire:subset-not-yet]
    send fn next(out: Reply<Ping | Pong>) => !out
}

//--- a_subset_inside_a_struct_a_message_carries_is_refused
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

actor effect Sink {
    //~ error[union-wire:subset-not-yet]
    send fn put(e: Envelope) => !e
}

//--- a_literal_subset_in_a_message_is_accepted
type Mode = "fast" | "slow" | "off"

actor effect Sink {
    send fn put(m: "fast" | "slow") => !m
    send fn mode(m: Mode) => !m
}
