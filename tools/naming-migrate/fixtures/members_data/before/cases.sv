// Test data: each program is read on its own; one that does not check is left.

//--- moves_a_member
struct Counter {
    n: Int

    fn bump(c: Counter) -> Int {
        return c.n + 1
    }
}

fn main() {
}

//--- an_error_stays_unrewritten
//~ error[x]
struct Broken {
    n: Int

    fn size(b: Broken) -> Int {
        return nope
    }
}

fn main() {
}

//--- a_block_the_program_expects_refused_stays
struct Pool { n: Int }

//~ error[name-kind:block]
namespace Pool {
    fn count(p: Pool) -> Int {
        return p.n
    }
}
