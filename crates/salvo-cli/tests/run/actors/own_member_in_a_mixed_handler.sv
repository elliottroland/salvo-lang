// [handler-own-call] In a mixed handler a sync member calls its sync siblings inline, on the
// façade, while the servant's `send fn` members stay messages.
//
// Compile-and-run data ([test-run-data]).

//--- a_sync_member_calls_a_sync_sibling
effect Random {
    fn next() -> Int
    fn next_two() -> Int
}

handler CyclicRandom(seed: Int) for Random {
    mailbox { capacity: 8 }
    state {
        cursor: Int = 0
    }

    send fn advance(out: Reply<Int>) => !out {
        cursor = (cursor * 31 + seed) % 100000
        send(out, cursor)
    }

    fn next() -> Int {
        return waitfor got: Reply<Int> {
            advance(got)
        }
    }

    fn next_two() -> Int {
        return self.next() + self.next()
    }
}

fn main() [use, spawn] -> None {
    use StdConsole()
    let rng = spawn CyclicRandom(1)
    use rng
    println("${next_two()}")
}
//= stdout
//= 33
