// std array functions.

//--- array_std_functions_lower
// [type-array] Arrays get the `std.core.list` function surface minus
// construction and mutation: `size`, `get`, `first`, `iter` (user
// decision 2026-09-02). `Array<T>` and `List<T>` share the `Vec<T>`
// rendering, so their lowerings mirror each other.
effect Random<T> {
    fn next_random() -> T
}

handler CyclicRandom<T>(values: Array<T>) for Random<T> {
    state {
        i: Int = 0
    }

    fn next_random() -> T {
        i = (i + 1) % values.size()
        return values[i]
    }
}

fn main() [use] -> None {
    use StdConsole
    use CyclicRandom(array_of(1, 2, 3, 4))
    let nums: Array<Int> = array_of(3, 4, 5)
    //~ emits: (nums.len() as i32)
    //~ emits: nums.get((2i32) as i64 as usize).copied()
    //~ emits: nums.first().copied()
    println("size ${nums.size()} get ${nums.get(2) ?: unreachable!()} first ${nums.first() ?: unreachable!()}")
    for n in nums.iter() {
        println("iter ${n}")
    }
    println("random ${next_random()} ${next_random()}")
}

//--- an_index_reading_its_container_is_hoisted
// [rs-index-hoist] An index assignment whose index reads the indexed
// container computes the index before the container is borrowed `&mut`
// (E0502 otherwise), after the value, as Rust's assignment orders them.
struct Cell canbe Mut { v: Int }
struct Deque canbe Mut { items: Mut Array<Mut Cell>, head: Int }

fn bump(d: Mut Deque) -> None {
    //~ emits: { let __asg2__ = 9i32; let __ix1__ = i32::wrapping_rem(i32::wrapping_add(d.head, 1i32), (d.items.len() as i32)); d.items[crate::index::SalvoIx(((__ix1__) as usize), "main:9:14")].v = __asg2__; }
    d.items[(d.head + 1) % size(d.items)].v = 9
}
