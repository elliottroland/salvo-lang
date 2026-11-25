// A writable view (a struct holding a `proj(d) Mut` field) is its
// positions, with the root passed alongside [rs-view].

//--- a_view_is_positions_with_its_root_alongside
// [rs-view] `Window`'s `deque` is the whole of its root, an empty path; a fn
// taking the window takes the deque too, after its declared parameters
// (`&` for a locator, `&mut` where it writes through the view), and the
// caller passes the root of its own view. The window itself is read: writing
// through it changes the root, not its positions.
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
fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    //~ emits: (i32::wrapping_add(i32::wrapping_add(__vr0_.head, w.from), i), (__vr0_.items.len() as i32))
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

//~ emits: pub fn bump(w: &crate::Window<crate::Cell>, __vr0_: &mut crate::Deque<crate::Cell>) {
fn bump(w: Window<Mut Cell>(?d)) -> None {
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
    //~ emits: crate::bump(&w, &mut q);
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

//--- two_run_views_anchored_in_one_root_take_the_root_once
// [rs-view] [proj-independent] [proj-anchor] Two views of one root meet in
// one call only through parameters anchored in that root (two unanchored
// ones are the checker's `proj-independent:two-views`): the root is passed
// once, `&mut`, and each view resolves its positions there.
struct Run<T>(a) { items: proj(a) Mut Array<T>, tag: Int }

fn run_of<T>(xs: Mut Array<T>, from: Int, to: Int, tag: Int) -> Run<T>(xs) {
    return Run { items: xs[from..to], tag: tag }
}

//~ emits: pub fn swap_in(xs: &mut [i32], a: &crate::Run<i32>, b: &crate::Run<i32>) {
fn swap_in(xs: Mut Array<Int>, a: Run<Int>(xs), b: Run<Int>(xs)) -> None {
    let t = a.items[0]
    a.items[0] = b.items[0]
    b.items[0] = t
}

fn main() -> None {
    let xs = array_of(1, 2, 3, 4)
    let a = run_of(xs, 0, 2, 0)
    let b = run_of(xs, 1, 3, 1)
    //~ emits: crate::swap_in(&mut xs, &a, &b);
    swap_in(xs, a, b)
}

//--- two_windows_anchored_in_one_root_take_the_root_once
// [rs-view] [proj-independent] [proj-anchor] Two windows of one deque, both
// anchored in it: one `&mut` root, no split.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn both(q: Mut Deque<Mut Cell>, a: Window<Mut Cell>(q), b: Window<Mut Cell>(q)) -> None {
    let c = get(a, 0)
    c.v = 1
    let d = get(b, 0)
    d.v = 2
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let a = window(q, 0)
    let b = window(q, 1)
    //~ emits: crate::both(&mut q, &a, &b);
    both(q, a, b)
}

//--- a_view_with_writable_fields_of_two_types_is_refused
// [rs-view] A view's root has its writable fields' type, per root slot;
// fields of two types over one root would need that root seen two ways.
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

//--- a_view_over_a_field_of_its_root_passes_that_field
// [rs-view] [proj-root-slot] A view's root has its writable fields' type, so
// a view over `o.inner` looks into `o.inner`: the fn answering it says so by
// the path its returns take, and the caller passes that field alongside.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { inner: Mut Deque<T> }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn inner_window<T>(o: Mut Outer<T>) -> Window<T>(o) {
    //~ emits: return crate::Window { deque: (), __of_: std::marker::PhantomData, __root0_: crate::seq::Root::NONE };
    return Window { deque: o.inner }
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[0] += 1
}

fn main() -> None {
    let o = Mut Outer { inner: Mut Deque { items: array_of(1, 2), head: 0 } }
    let w = inner_window(o)
    //~ emits: crate::bump(&w, &mut o.inner);
    bump(w)
    let v = Window { deque: o.inner }
    //~ emits: crate::bump(&v, &mut o.inner);
    bump(v)
}

//--- a_view_over_a_field_the_returns_disagree_on_carries_its_path
// [rs-view] Returns over two fields name no one path, so the view carries
// the path from the parameter to its root (`__root0_`, the erased enum
// path) and the caller resolves it there.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { a: Mut Deque<T>, b: Mut Deque<T> }

//~ emits: pub __root0_: crate::seq::Root,
struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn pick<T>(o: Mut Outer<T>, first: Bool) -> Window<T>(o) {
    if first {
        //~ emits: return { let mut __r = crate::Window { deque: (), __of_: std::marker::PhantomData, __root0_: crate::seq::Root::NONE }; __r.__root0_ = (crate::__Proj_Outer_T___Deque_T__::A).__root(); __r };
        return Window { deque: o.a }
    }
    return Window { deque: o.b }
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[0] += 1
}

fn main() -> None {
    let o = Mut Outer { a: Mut Deque { items: array_of(1), head: 0 }, b: Mut Deque { items: array_of(2), head: 0 } }
    let w = pick(o, false)
    //~ emits: crate::bump(&w, &mut (*match crate::__Proj_Outer_T___Deque_T__::__from_root(w.__root0_) { crate::__Proj_Outer_T___Deque_T__::A => &mut o.a, crate::__Proj_Outer_T___Deque_T__::B => &mut o.b }));
    bump(w)
}

//--- a_view_carrying_its_path_given_where_it_is_answered_is_refused
// [rs-view] The path is read off the value, which a call given straight to
// another has no name for yet.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { a: Mut Deque<T>, b: Mut Deque<T> }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn pick<T>(o: Mut Outer<T>, first: Bool) -> Window<T>(o) {
    if first {
        return Window { deque: o.a }
    }
    return Window { deque: o.b }
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[0] += 1
}

fn main() -> None {
    let o = Mut Outer { a: Mut Deque { items: array_of(1), head: 0 }, b: Mut Deque { items: array_of(2), head: 0 } }
    //~ refused[rs-view:unsupported]
    bump(pick(o, false))
}

//--- a_view_over_a_field_given_to_an_anchored_parameter_passes_its_path
// [rs-view] [proj-anchor] An anchored view parameter resolves at the very
// argument it names; a view over a field of it comes with the path from the
// anchor to its root as data, here an enum of `Outer`'s two deques.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { a: Mut Deque<T>, b: Mut Deque<T>, tag: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

//~ emits: pub fn bump_at(o: &mut crate::Outer<i32>, w: &crate::Window<i32>, __vp1_0_: crate::__Proj_Outer_Int___Deque_Int__) {
fn bump_at(o: Mut Outer<Int>, w: Window<Int>(o)) -> None {
    w.deque.items[0] += 10
    o.tag += 1
}

fn main() -> None {
    let o = Mut Outer { a: Mut Deque { items: array_of(1, 2), head: 0 }, b: Mut Deque { items: array_of(5), head: 0 }, tag: 3 }
    let w = Window { deque: o.b }
    //~ emits: crate::bump_at(&mut o, &w, crate::__Proj_Outer_Int___Deque_Int__::B);
    bump_at(o, w)
}

//--- a_view_over_two_roots_takes_a_root_for_each
// [rs-view] [proj-root-slot] One hidden root per root slot, each of its own
// type: `__vr0_` for the first, `__vr0_1_` for the second.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

//~ emits: pub struct Mixed<T> {
//~|     pub deque: (),
//~|     pub extra: (usize, usize),
struct Mixed<T>(d, a) {
    deque: proj(d) Mut Deque<T>,
    extra: proj(a) Mut Array<T>
}

fn mixed<T>(d: Mut Deque<T>, a: Mut Array<T>) -> Mixed<T>(d, a) {
    return Mixed { deque: d, extra: a }
}

//~ emits: pub fn shift(m: &crate::Mixed<i32>, __vr0_: &mut crate::Deque<i32>, __vr0_1_: &mut [i32]) {
fn shift(m: Mixed<Int>(?d, ?a)) -> None {
    //~ emits: __vr0_1_[m.extra.0..m.extra.1][crate::index::SalvoIx(((0i32) as usize), "main:20:13")] = 0i32;
    m.extra[0] = 0
    m.deque.head += 1
}

//~ emits: pub fn each(ms: &Vec<crate::Mixed<i32>>, f: &mut dyn FnMut(&crate::Mixed<i32>, &mut crate::Deque<i32>, &mut [i32]), __vr0_: &mut crate::Deque<i32>, __vr0_1_: &mut [i32]) {
fn each(ms: List<Mixed<Int>(?d, ?a)>, f: (m: Mixed<Int>(?d, ?a)) -> None) -> None {
    for m in ms {
        f(m)
    }
}

fn main() -> None {
    let q = Mut Deque { items: array_of(1, 2), head: 0 }
    let a = array_of(5, 6)
    let m = mixed(q, a)
    //~ emits: crate::shift(&m, &mut q, &mut a);
    shift(m)
    each(List(mixed(q, a)), shift)
}

//--- a_view_over_two_roots_answered_by_a_fn_value_looks_into_each_argument
// [rs-view] [fn-type-roots] A fn value answering a view over two roots: each
// root slot looks into the argument at the parameter it names.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn pair_up(xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys) {
    return Pair { first: xs, second: ys }
}

fn bump(p: Pair<Int, Int>(?a, ?b)) -> None {
    p.first[0] += 10
}

//~ emits: pub fn make(xs: &mut [i32], ys: &mut [i32], mk: &mut dyn FnMut(&mut [i32], &mut [i32]) -> crate::Pair<i32, i32>) {
fn make(xs: Mut Array<Int>, ys: Mut Array<Int>, mk: (xs: Mut Array<Int>, ys: Mut Array<Int>) -> Pair<Int, Int>(xs, ys)) -> None {
    let p = mk(ys, xs)
    //~ emits: crate::bump(&p, &mut *ys, &mut *xs);
    bump(p)
}

fn main() -> None {
    //~ emits: crate::make(&mut vec![1i32], &mut vec![2i32], &mut |__a0_: &mut [i32], __a1_: &mut [i32]| crate::pair_up(&mut *__a0_, &mut *__a1_));
    make(array_of(1), array_of(2), pair_up)
}

//--- a_view_over_two_roots_answered_by_a_fn_value_over_a_view_is_refused
// [rs-view] A fn value's root slot naming a parameter that is itself a view
// is refused: which of that view's roots the slot looks into is not known.
struct Run<T>(a) {
    items: proj(a) Mut Array<T>
}

struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn rerun(r: Run<Int>(?x), ys: Mut Array<Int>) -> Pair<Int, Int>(r, ys) {
    return Pair { first: r.items, second: ys }
}

fn bump(p: Pair<Int, Int>(?a, ?b)) -> None {
    p.first[0] += 10
}

//~ refused[rs-view:unsupported]
fn make(r: Run<Int>(?x), ys: Mut Array<Int>, mk: (r: Run<Int>(?x), ys: Mut Array<Int>) -> Pair<Int, Int>(r, ys)) -> None {
    //~ refused[rs-view:unsupported]
    let p = mk(r, ys)
    //~ refused[rs-view:unsupported]
    bump(p)
}

fn main() -> None {
    let xs = array_of(1)
    make(Run { items: xs }, array_of(2), rerun)
}

//--- a_view_over_two_roots_answered_by_a_fn_value_carries_a_path_per_root
// [rs-view] A fn value's view over two roots, each over a field the returns
// disagree on, carries a path per root slot (`__root0_`, `__root1_`), read
// off the value where the fn value is called.
struct Deque canbe Mut { items: Mut Array<Int>, head: Int }

struct Outer canbe Mut { a: Mut Deque, b: Mut Deque }

struct Two(d, e) {
    left: proj(d) Mut Deque,
    right: proj(e) Mut Deque
}

fn pick(o: Mut Outer, p: Mut Outer, first: Bool) -> Two(o, p) {
    if first {
        return Two { left: o.a, right: p.b }
    }
    return Two { left: o.b, right: p.a }
}

fn bump(t: Two(?d, ?e)) -> None {
    t.left.items[0] += 10
    t.right.items[0] += 1
}

fn via(o: Mut Outer, p: Mut Outer, mk: (o: Mut Outer, p: Mut Outer, first: Bool) -> Two(o, p)) -> None {
    let t = mk(p, o, false)
    //~ emits: crate::bump(&t, &mut (*match crate::__Proj_Outer__Deque_::__from_root(t.__root0_) { crate::__Proj_Outer__Deque_::A => &mut p.a, crate::__Proj_Outer__Deque_::B => &mut p.b }), &mut (*match crate::__Proj_Outer__Deque_::__from_root(t.__root1_) { crate::__Proj_Outer__Deque_::A => &mut o.a, crate::__Proj_Outer__Deque_::B => &mut o.b }));
    bump(t)
}

fn main() -> None {
    let o = Mut Outer { a: Mut Deque { items: array_of(1), head: 0 }, b: Mut Deque { items: array_of(2), head: 0 } }
    let p = Mut Outer { a: Mut Deque { items: array_of(3), head: 0 }, b: Mut Deque { items: array_of(4), head: 0 } }
    via(o, p, pick)
}

//--- a_fn_answering_a_view_over_a_field_taken_as_a_fn_value_carries_its_path
// [rs-view] A fn value's view result carries the path from its parameter,
// read off the value where the fn value is called.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Outer<T> canbe Mut { inner: Mut Deque<T>, tag: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn inner_window(o: Mut Outer<Int>) -> Window<Int>(o) {
    return Window { deque: o.inner }
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[0] += 10
}

fn via(o: Mut Outer<Int>, mk: (o: Mut Outer<Int>) -> Window<Int>(o)) -> None {
    let w = mk(o)
    //~ emits: crate::bump(&w, &mut o.inner);
    bump(w)
}

fn main() -> None {
    let o = Mut Outer { inner: Mut Deque { items: array_of(1, 2), head: 0 }, tag: 3 }
    via(o, inner_window)
}

//--- a_generic_fn_carrying_its_path_taken_as_a_fn_value_of_another_shape_is_refused
// [rs-view] `pick`'s path type is over `P<T>`, whose `x: T` is no way to
// a deque; the fn value's is over `P<Mut Deque<Int>>`, where it is one, so the
// two number their ways differently and the path cannot pass between them.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct P<T> canbe Mut { x: T, a: Mut Deque<Int>, b: Mut Deque<Int> }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn pick<T>(p: Mut P<T>, left: Bool) -> Window<Int>(p) {
    if left {
        return Window { deque: p.a }
    }
    return Window { deque: p.b }
}

fn bump(w: Window<Int>(?d)) -> None {
    w.deque.items[0] += 1
}

fn via(p: Mut P<Mut Deque<Int>>, f: (p: Mut P<Mut Deque<Int>>, left: Bool) -> Window<Int>(p)) -> None {
    let w = f(p, true)
    bump(w)
}

fn main() -> None {
    let p = Mut P { x: Mut Deque { items: array_of(0), head: 0 }, a: Mut Deque { items: array_of(1), head: 0 }, b: Mut Deque { items: array_of(2), head: 0 } }
    //~ refused[rs-view:unsupported]
    via(p, pick)
}

//--- a_view_whose_two_roots_are_one_written_is_refused
// [rs-view] Two root slots given one root would lend it `&mut` twice.
struct Pair<T, U>(a, b) {
    first: proj(a) Mut Array<T>,
    second: proj(b) Mut Array<U>
}

fn bump(p: Pair<Int, Int>(?a, ?b)) -> None {
    p.first[0] += 10
    p.second[0] += 100
}

fn main() -> None {
    let xs = array_of(1, 2, 3, 4)
    let p = Pair { first: xs[0..2], second: xs[2..4] }
    //~ refused[rs-view:unsupported]
    bump(p)
}

//--- a_fn_type_answering_a_struct_over_two_borrowed_parameters_is_higher_ranked
// [rs-view] [proj-root-slot] A fn type's result struct names its lends; over
// two borrowed parameters one higher-ranked lifetime ties them all, where
// `dyn FnMut(&A, &B) -> S<'_>` names none (rustc's E0106).
struct Num { n: Int }

struct Pair<T, U>(a, b) {
    first: proj(a) T,
    second: proj(b) U
}

fn both_heads(xs: List<Num>, ys: List<Num>) -> Pair<Num, Num>(xs, ys) {
    return Pair { first: get(xs, 0) ?: unreachable!(), second: get(ys, 0) ?: unreachable!() }
}

//~ emits: pick: &mut dyn for<'__l> FnMut(&'__l Vec<crate::Num>, &'__l Vec<crate::Num>) -> crate::Pair<'__l, crate::Num, crate::Num>) -> i32 {
fn use_pick(xs: List<Num>, ys: List<Num>, pick: (xs: List<Num>, ys: List<Num>) -> Pair<Num, Num>(xs, ys)) -> Int {
    let p = pick(xs, ys)
    return p.first.n
}

fn main() -> None {
    let n = use_pick(List(Num { n: 1 }), List(Num { n: 2 }), both_heads)
}

//--- a_fn_value_taking_a_view_takes_its_root_alongside
// [rs-view] A fn type taking a view takes the view's root after its declared
// parameters, `&mut` (a fn value may write through it); a lambda binds it
// and a named fn is forwarded with it, and the call passes the root of the
// view it is given.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn fill(w: Window<Mut Cell>(?d), n: Int) -> None {
    let k = w.from % size(w.deque.items)
    w.deque.items[k].v = n
}

fn fill3(v: Window<Mut Cell>(?d)) -> None {
    fill(v, 3)
}

//~ emits: pub fn apply(w: &crate::Window<crate::Cell>, f: &mut dyn FnMut(&crate::Window<crate::Cell>, &mut crate::Deque<crate::Cell>), __vr0_: &mut crate::Deque<crate::Cell>) {
//~|     f(w, &mut *__vr0_);
fn apply(w: Window<Mut Cell>(?d), f: (v: Window<Mut Cell>(?d)) -> None) -> None {
    f(w)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let w = window(q, 0)
    //~ emits: crate::apply(&w, &mut |mut v, __lvr1__| {
    //~|         crate::fill(v, 7i32, &mut *__lvr1__)
    apply(w, (v) -> fill(v, 7))
    //~ emits: crate::apply(&w, &mut |__a0_: &crate::Window<crate::Cell>, __vr0_: &mut crate::Deque<crate::Cell>| crate::fill3(__a0_, &mut *__vr0_), &mut q);
    apply(w, fill3)
}

//--- a_fn_value_answering_a_view_answers_positions_in_its_argument
// [rs-view] A fn type answering a view over its one parameter: the view the
// call answers looks into the argument at that parameter.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn bump(w: Window<Mut Cell>(?d)) -> None {
    let k = w.from % size(w.deque.items)
    w.deque.items[k].v += 10
}

fn make_and_bump(d: Mut Deque<Mut Cell>, mk: (d: Mut Deque<Mut Cell>) -> Window<Mut Cell>(d)) -> None {
    let w = mk(d)
    //~ emits: crate::bump(&w, &mut *d);
    bump(w)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    make_and_bump(q, (d) -> window(d, 0))
}

//--- a_pick_with_a_default_out_of_a_list_of_views_looks_into_its_root
// [rs-view] [proj-root-slot] `get(ws, 1) ?: unreachable!()` is a view of the
// list's root (the path that never answers adds none); so is an element of a
// list of views held in a struct's field.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

//~ emits: pub ws: Vec<crate::Window<T>>,
struct Bag<T>(d) {
    ws: List<Window<T>(d)>,
    n: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn bump(w: Window<Mut Cell>(?d)) -> None {
    let k = w.from % size(w.deque.items)
    w.deque.items[k].v += 10
}

//~ emits: pub fn bump_all(b: &crate::Bag<crate::Cell>, __vr0_: &mut crate::Deque<crate::Cell>) {
fn bump_all(b: Bag<Mut Cell>(?d)) -> None {
    for w in b.ws {
        //~ emits: crate::bump(w, &mut *__vr0_);
        bump(w)
    }
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }, Mut Cell { v: 2 }), head: 0, len: 2 }
    let ws = List(window(q, 0), window(q, 1))
    let w = get(ws, 1) ?: unreachable!()
    //~ emits: crate::bump(w, &mut q);
    bump(w)
    let b = Bag { ws: List(window(q, 0), window(q, 1)), n: 2 }
    //~ emits: crate::bump_all(&b, &mut q);
    bump_all(b)
}

//--- a_view_parameter_anchored_by_its_struct_root_takes_no_root_alongside
// [rs-view] [proj-anchor] `w: Window<T>(d)`: the view looks into the very `d`
// passed, so `d` is its root and nothing comes alongside; a view computed in
// the call is computed first, so `d`'s `&mut` is the call's only borrow.
struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>
}

fn window<T>(d: Mut Deque<T>) -> Window<T>(d) {
    return Window { deque: d }
}

//~ emits: pub fn bump(d: &mut crate::Deque<i32>, w: &crate::Window<i32>) {
fn bump(d: Mut Deque<Int>, w: Window<Int>(d)) -> None => d: Mut, w {
    //~ emits: d.items[crate::index::SalvoIx(((0i32) as usize), "main:17:19")] = 5i32;
    w.deque.items[0] = 5
    d.head = 1
}

fn main() -> None {
    let q = Mut Deque { items: array_of(1, 2), head: 0 }
    //~ emits: { let __arg1__ = crate::window::<i32>(&mut q); let __va2__ = &__arg1__; crate::bump(&mut q, __va2__) };
    bump(q, window(q))
}

//--- a_struct_holding_views_is_a_view_of_their_root
// [rs-view] [proj-root-slot] A struct holding views is a view of their root:
// plain data (the views' positions), with the root alongside where it is
// taken; a field read of it is a view of the same root.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let c = get(w, 0)
    c.v = v
}

//~ emits: pub struct Halves<T> {
//~|     pub a: crate::Window<T>,
//~|     pub b: crate::Window<T>,
struct Halves<T>(d) {
    a: Window<T>(d),
    b: Window<T>(d)
}

fn halves<T>(d: Mut Deque<T>) -> Halves<T>(d) {
    return Halves { a: window(d, 0, 1), b: window(d, 1, 1) }
}

//~ emits: pub fn fill_both(h: &crate::Halves<crate::Cell>, mut x: i32, __vr0_: &mut crate::Deque<crate::Cell>) {
fn fill_both(h: Halves<Mut Cell>(?d), x: Int) -> None {
    //~ emits: crate::fill(&h.a, x, &mut *__vr0_);
    fill(h.a, x)
    fill(h.b, x + 1)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 2 }
    let h = halves(q)
    //~ emits: crate::fill(&h.b, 5i32, &mut q);
    fill(h.b, 5)
    //~ emits: crate::fill_both(&h, 1i32, &mut q);
    fill_both(h, 1)
}

//--- a_list_of_views_takes_their_root_alongside
// [rs-view] [proj-root-slot] A list of views is a `Vec` of positions; a fn
// taking it takes the views' root, and each element resolves there.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let c = get(w, 0)
    c.v = v
}

//~ emits: pub fn fill_all(ws: &Vec<crate::Window<crate::Cell>>, mut v: i32, __vr0_: &mut crate::Deque<crate::Cell>) {
fn fill_all(ws: List<Window<Mut Cell>(?d)>, v: Int) -> None {
    for w in ws {
        //~ emits: crate::fill(w, v, &mut *__vr0_);
        fill(w, v)
    }
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 2 }
    let ws = List(window(q, 0, 1), window(q, 1, 1))
    //~ emits: crate::fill_all(&ws, 3i32, &mut q);
    fill_all(ws, 3)
}

//--- a_view_of_a_view_resolves_at_the_first_views_root
// [rs-view] [proj-root-slot] A fn answering a view of its view parameter
// answers positions in that view's root, which comes alongside.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let c = get(w, 0)
    c.v = v
}

//~ emits: pub fn window_of<T: Clone>(w: &crate::Window<T>, mut from: i32, mut len: i32, __vr0_: &crate::Deque<T>) -> crate::Window<T> {
fn window_of<T>(w: Window<T>(?d), from: Int, len: Int) -> Window<T>(w) {
    return Window { deque: w.deque, from: w.from + from, len: len }
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }, Mut Cell { v: 0 }), head: 0, len: 2 }
    let w = window(q, 0, 2)
    //~ emits: crate::fill(&crate::window_of::<crate::Cell>(&w, 1i32, 1i32, &q), 3i32, &mut q);
    fill(window_of(w, 1, 1), 3)
}

//--- a_list_of_views_into_two_roots_is_refused
// [rs-view] One root comes alongside a list of views; views into two would
// need one each.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int,
    len: Int
}

fn window<T>(d: Mut Deque<T>, from: Int, len: Int) -> Window<T>(d) {
    return Window { deque: d, from: from, len: len }
}

fn get<T>(w: Window<T>(?d), i: Int) -> proj(w) T {
    return w.deque.items[(w.deque.head + w.from + i) % size(w.deque.items)]
}

fn fill(w: Window<Mut Cell>(?d), v: Int) -> None {
    let c = get(w, 0)
    c.v = v
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 0 }), head: 0, len: 1 }
    let r = Mut Deque { items: array_of(Mut Cell { v: 0 }), head: 0, len: 1 }
    //~ refused[rs-view:unsupported]
    let ws = List(window(q, 0, 1), window(r, 0, 1))
}

//--- a_generic_fn_value_over_a_view_takes_the_instantiated_root
// [rs-view] A generic callee's fn-typed slot is read at the call's
// instantiation: the forwarding closure's root is the concrete deque.
struct Cell canbe Mut { v: Int }

struct Deque<T> canbe Mut { items: Mut Array<T>, head: Int, len: Int }

struct Window<T>(d) {
    deque: proj(d) Mut Deque<T>,
    from: Int
}

fn window<T>(d: Mut Deque<T>, from: Int) -> Window<T>(d) {
    return Window { deque: d, from: from }
}

fn fill3(v: Window<Mut Cell>(?d)) -> None {
    let k = v.from % size(v.deque.items)
    v.deque.items[k].v = 3
}

fn apply<T>(w: Window<T>(?d), f: (v: Window<T>(?d)) -> None) -> None {
    f(w)
}

fn main() -> None {
    let q = Mut Deque { items: array_of(Mut Cell { v: 1 }), head: 0, len: 1 }
    let w = window(q, 0)
    //~ emits: __vr0_: &mut crate::Deque<crate::Cell>| crate::fill3(__a0_, &mut *__vr0_), &mut q);
    apply(w, fill3)
}
