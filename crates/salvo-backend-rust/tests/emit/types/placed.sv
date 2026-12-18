// [rs-place] A locator answering a place of its own `T` held as a list's
// or a deque's element (`T in xs`) takes `Placed<__M_>` on `T`, answers
// `T::Place<usize>` and wraps each path it computes `T::place_in`. Every
// call spells the marker: `Stored` for a Copy scalar (the call answers the
// value, with no locator step), the caller's own `__M_` where a `Placed`
// locator forwards a place of its own `T`, `Owned` otherwise (the path, used
// as any locator's). Run data `types/placed.sv`.

//--- a_locator_over_its_own_element_is_generic_over_how_it_is_held
struct Player canbe Mut { hp: Int }

//~ emits: pub fn second<T: crate::lent::Own + crate::seq::Placed<__M_>, __M_>(xs: &Vec<T>) -> Option<T::Place<usize>> {
//~|     return crate::std_core_list::get_platform_::<_, __M_>(xs, 1i32);
fn second<T>(xs: List<T>) -> (T in xs)? => xs {
    return get(xs, 1)
}

// A search answers the place it found.
//~ emits: return Some(T::place_in(&*xs, __li1__));
fn first_where<T>(xs: List<T>, keep: (x: T) -> Bool) -> (T in xs)? => xs {
    for x in xs {
        if keep(x) {
            return x
        }
    }
    return None
}

fn main() [use] {
    use StdConsole()
    let ints = List(4, 5, 6)
    // A Copy scalar: the place is the value, answered as it is.
    //~ emits: let mut __pick1_: Option<i32> = crate::second::<_, crate::seq::Stored>(&ints);
    println(second(ints) ?: 0)
    // An owned element: the path into `squad`, a handle.
    //~ emits: let __h1__: usize = crate::second::<_, crate::seq::Owned>(&squad).expect(
    let squad = Mut List(Mut Player { hp: 1 }, Mut Player { hp: 9 })
    let p = second(squad) ?: unreachable!()
    p.hp = 7
    //~ emits: crate::first_where::<_, crate::seq::Owned>(&squad, &mut |
    let q = first_where(squad, (x) -> x.hp < 5) ?: unreachable!()
    q.hp = 3
}

//--- a_caller_passes_owned_unless_it_forwards_a_place_of_its_own_type
// A caller generic over its own `T` with no `Placed` bound passes `Owned` and
// reads through the path; a locator answering the callee's place of its own
// `T` takes the bound and passes its own marker.
//~ emits: pub fn second_then<'i_, T: crate::lent::Own + 'i_>(xs: &Vec<T>, f: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i32) -> i32 {
//~|     let __h1__: usize = crate::second::<_, crate::seq::Owned>(xs).expect("salvo: value is absent at main:8:27");
//~|     return f(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(&xs[__h1__])));
fn second_then<T>(xs: List<T>, f: (x: T) -> Int) -> Int {
    let p = second(xs) ?: unreachable!()
    return f(p)
}

//~ emits: pub fn second_on<T: crate::lent::Own + crate::seq::Placed<__M_>, __M_>(xs: &Vec<T>) -> Option<T::Place<usize>> {
//~|     return crate::second::<_, __M_>(xs);
fn second_on<T>(xs: List<T>) -> (T in xs)? => xs {
    return second(xs)
}

// A place of its own `T` used as a handle in a `Placed` body: the path,
// passed `Owned` under the body's own bound, then wrapped.
//~ emits: let __h1__: usize = crate::second::<_, crate::seq::Owned>(xs).expect("salvo: value is absent at main:23:27");
//~|     return Some(T::place_in(&*xs, __h1__));
fn second_kept<T>(xs: List<T>) -> (T in xs)? => xs {
    let p = second(xs) ?: unreachable!()
    return p
}

fn second<T>(xs: List<T>) -> (T in xs)? => xs {
    return get(xs, 1)
}

fn main() [use] {
    use StdConsole()
    let ints = List(4, 5, 6)
    println(second_kept(ints) ?: 0)
    println(second_then(ints, (x) -> x * 10))
    //~ emits: crate::second_on::<_, crate::seq::Stored>(&ints)
    println(second_on(ints) ?: 0)
}

//--- std_s_heap_and_deque_locators_spell_their_marker
import std.heap.heap_of
import std.heap.peek
import std.heap.push

struct Player canbe Mut { hp: Int }

//~ emits(std/heap.rs): pub fn peek__HeapList_<T: crate::lent::Own + crate::seq::Placed<__M_>, __M_>(heap: &Vec<T>) -> Option<T::Place<usize>> {
//~ emits(std/core/deque.rs): pub fn first<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(d: &std::collections::VecDeque<T>) -> Option<T::Place<usize>> {
fn main() [use] {
    use StdConsole()
    // `peek` over owned elements: the path into the heap.
    //~ emits: crate::std_heap::peek__HeapList_::<_, crate::seq::Owned>(&hs)
    let hs = heap_of<Str>()
    println(peek(hs) ?: "empty")
    push(hs, "b")
    // Over a Copy scalar: the value.
    //~ emits: crate::std_heap::peek__NonEmptyHeapList_::<_, crate::seq::Stored>(&h)
    let h = heap_of<Int>()
    push(h, 4)
    println(peek(h))
    // A deque's `first` over owned elements, and over a Copy scalar.
    //~ emits: let __h2__: usize = crate::std_core_deque::first::<_, crate::seq::Owned>(&d).expect(
    let d = mut_deque_of<Mut Player>()
    add_last(d, Mut Player { hp: 2 })
    let f = first(d) ?: unreachable!()
    f.hp = 20
    //~ emits: crate::std_core_deque::first::<_, crate::seq::Stored>(&di)
    let di = mut_deque_of<Int>()
    add_last(di, 8)
    println(first(di) ?: 0)
}
