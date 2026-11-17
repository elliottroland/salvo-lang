// A writable view (a struct holding a `proj(d) Mut` field) is its
// positions, with the root passed alongside [rs-view].

//--- a_view_is_positions_with_its_root_alongside
// [rs-view] `Window`'s `deque` is the whole of its root, an empty path; a fn
// taking the window takes the deque too, after its declared parameters
// (`&` for a locator, `&mut` where it writes through the view), and the
// caller passes the root of its own view.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

//~ emits: pub struct Window<T> {
//~|     pub deque: (),
//~|     pub from: i32,
//~|     pub __of_: std::marker::PhantomData<fn() -> (T,)>,
//~| }
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    //~ emits: { deque: (), from: from, __of_: std::marker::PhantomData };
    return Window { deque: d, from: from }
}

//~ emits: >(w: &crate::Window<T>, mut i: i32, __vr0_: &crate::Deque<T>) -> usize {
fn get<T>(w: Window<T>, i: Int) -> proj(w) T {
    //~ emits: (i32::wrapping_add(i32::wrapping_add(__vr0_.head, w.from), i), (__vr0_.items.len() as i32))
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

//~ emits: pub fn bump(w: &mut crate::Window<crate::Cell>, __vr0_: &mut crate::Deque<crate::Cell>) {
fn bump(w: Window<Mut Cell>) -> None {
    let c = get(w, 0)
    //~ emits: __vr0_.items[__h1__].v = i32::wrapping_add(__vr0_.items[__h1__].v, 1i32);
    c.v += 1
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 1, len: 2 }
    let w = window(q, 0)
    //~ emits: let __h1__: usize = crate::get(&w, 0i32, &q);
    let c = get(w, 0)
    //~ emits: q.items[__h1__].v = 5i32;
    c.v = 5
    //~ emits: crate::bump(&mut w, &mut q);
    bump(w)
}

//--- a_split_is_two_runs_of_its_root
// [rs-view] A `Split`'s halves are runs of the array it splits, `(usize,
// usize)` each; destructured, each half is a handle into that array.
//~ emits: pub left: (usize, usize),
struct Pair<T>(a) {
    left: proj(a) Mut Array<T>,
    right: Disjoint(left) proj(a) Mut Array<T>
}

fn halves<T>(xs: Mut Array<T>) -> Pair<T>(xs) {
    let left = xs[0..1]
    let right = xs[1..size(xs)]
    assert!(right is Disjoint(left))
    //~ emits: return crate::Pair { left: __h1__, right: __h2__, __of_: std::marker::PhantomData };
    return Pair { left: left, right: right }
}

fn main() -> None {
    let xs = array_of(3, 1, 2)
    let { left, right } = halves(xs)
    //~ emits: crate::std_core_array::sort::<i32>(&mut xs[__destructured__1_.right.0..__destructured__1_.right.1]
    sort(right)
    left[0] = 0
}

//--- two_views_of_one_root_written_at_one_call_are_refused
// [rs-view] A fn writing through two views takes two roots, which Rust cannot
// lend at once when they are one; refused rather than left to rustc.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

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

fn disjoint<T>(a: Window<T>, b: Window<T>) -> Bool { return a.from != b.from }

fn both(a: Window<Mut Cell>, b: Window<Mut Cell>) -> None {
    let c = get(a, 0)
    c.v = 1
    let d = get(b, 0)
    d.v = 2
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let a = window(q, 0)
    let b = window(q, 1)
    if b is Disjoint(a) {
        //~ refused[rs-view:unsupported]
        both(a, b)
    }
}

//--- a_view_with_writable_fields_of_two_types_is_refused
// [rs-view] A view's root is taken to be its writable fields' type; fields
// of two types would need two.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

//~ refused[rs-view:unsupported]
struct Both<T>(d) {
    deque: proj(d) Mut Deque<T>,
    items: proj(d) Mut Array<T>
}

fn both<T>(d: Mut Deque<T>) -> Both<T>(d) {
    return Both { deque: d, items: d.items }
}

fn main() -> None {
    let q = Mut Deque { items: array_of(1, 2), head: 0 }
    let b = both(q)
}

//--- a_view_returned_over_a_field_of_its_root_is_refused
// [rs-view] The caller resolves a returned view against the argument its
// result's root names, whole; a view of a field of it is refused.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { inner: Mut Deque<T> }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn inner_window<T>(o: Mut Outer<T>) -> Window<T>(o) {
    //~ refused[rs-view:unsupported]
    return Window { deque: o.inner }
}

fn main() -> None {
    let o = Mut Outer { inner: Mut Deque { items: array_of(1, 2), head: 0 } }
    let w = inner_window(o)
}

//--- a_fn_type_answering_a_view_over_two_borrowed_parameters_is_refused
// [rs-view] [proj-root-slot] A fn type's result struct names its lends, but
// `dyn FnMut(&A, &B) -> S<'_>` names no lifetime: refused, where rustc
// would say E0106.
struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn both_heads(xs: List<Int>, ys: List<Int>) -> Pair<Int, Int>(xs, xs) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(xs, 1) ?: unreachable!() }
}

//~ refused[rs-view:unsupported]
fn use_pick(xs: List<Int>, ys: List<Int>, pick: (xs: List<Int>, ys: List<Int>) -> Pair<Int, Int>(xs, xs)) -> Int {
    let p = pick(xs, ys)
    return p.first
}

fn main() -> None {
    let n = use_pick(List(1, 2), List(3), both_heads)
}

//--- a_view_parameter_anchored_by_its_struct_root_is_refused
// [rs-view] [proj-anchor] `w: Window<T>(d)`: the view's root alongside would
// be `d` itself, which the backend passes apart.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn window<T>(d: Mut Deque<T>) -> Window<T>(d) {
    return Window { deque: d }
}

//~ refused[rs-view:unsupported]
fn bump(d: Mut Deque<Int>, w: Window<Int>(d)) -> None => d: Mut, w {
    d.head = 1
}

fn main() -> None {
    let q = Mut Deque { items: array_of(1, 2), head: 0 }
    bump(q, window(q))
}
