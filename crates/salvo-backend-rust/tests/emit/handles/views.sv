// A writable view (a struct holding a `proj(d) Mut` field) [rs-view].

//--- a_writable_view_is_refused
// [rs-view] Its rendering, positions with the root passed alongside, is
// not built; refused rather than emitted as a `&` borrow rustc will not
// write through.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

//~ refused[rs-view:unsupported]
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 1, len: 2 }
    let w = window(q, 0)
    let c = get(w, 0)
    c.v = 5
}
