// A container written in Salvo answers positions into its own fields, and
// a name bound to an array element is that element's position
// [place] [col-locate] [rs-path] [rs-loc] [rs-elem-mut].

//--- a_user_containers_locator_answers_its_path
// [rs-path] The path type of `(ArrayList<T>, T)` is read off the struct:
// a field step and an index step, so one `usize`, checked at the
// locator's line; the `Proj` impl a generic algorithm resolves through
// walks the same steps.
struct Counter canbe Mut { n: Int }

struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn size<T>(list: ArrayList<T>) -> Int {
    return list.len
}

//~ emits: pub fn get<T: crate::lent::Own>(list: &crate::ArrayList<T>, mut i: i32) -> Option<usize> {
fn get<T>(list: ArrayList<T>, i: Int) -> (T in list)? {
    //~ emits: return Some({ let __i_ = crate::index::SalvoIx(((i) as usize), "main:19:43"); let _ = &list.items[__i_]; __i_.0 });
    if i is Idx(list) { return list.items[i] }
    return None
}

fn bump_at<C, L>(c: C, l: L, ?Get<C, L, Mut Counter>) -> None {
    let counter = get(c, l) ?: return
    counter.n = counter.n + 1
}

//~ emits: impl crate::seq::Path<crate::ArrayList<crate::Counter>, crate::Counter> for usize {
//~|     fn resolve<'a>(&self, c: &'a mut crate::ArrayList<crate::Counter>) -> &'a mut crate::Counter { &mut c.items[(*self)] }
fn main() -> None {
    let cs: Mut ArrayList<Mut Counter> = Mut ArrayList { items: array_of(Mut Counter { n: 0 }), len: 1 }
    bump_at(cs, 0)
}

//--- a_search_through_a_user_containers_walk_answers_positions
// [rs-loc] A `for` over a bound handle of a container of the program's own
// goes through the walk its `iter` makes and std's `next` steps; each place
// a step hands out is recovered as its index in the array the path type
// gives (`(bucket, entry)`), and that is the position answered.
struct Entry canbe Mut { key: Str, value: Mut Counter }
struct Counter canbe Mut { n: Int }

struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn size<T>(list: ArrayList<T>) -> Int {
    return list.len
}

fn get<T>(list: ArrayList<T>, i: Int) -> (T in list)? {
    if i is Idx(list) { return list.items[i] }
    return None
}

fn iter<T>(list: ArrayList<T>) -> Mut ArrayIter<T>(list) => list {
    return iter(list.items)
}

struct Table canbe Mut { buckets: Mut ArrayList<Mut ArrayList<Mut Entry>> }

//~ emits: pub fn find(t: &crate::main::Table, key: &str) -> Option<(usize, usize)> {
fn find(t: Table, key: Str) -> (Mut Counter in t)? {
    let bucket = get(t.buckets, 0) ?: unreachable!()
    //~ emits: let mut __pass__2_: crate::std_core_array::ArrayIter<'_, crate::main::Entry> = crate::main::iter(&t.buckets.items[__h1__]);
    //~|     loop {
    //~|         let mut __step__3_: crate::unions::Union2<&crate::main::Entry, crate::std_core_iterator::Finished> = crate::std_core_array::next(&mut __pass__2_);
    //~ emits: let __li2__ = crate::seq::index_in(&t.buckets.items[__h1__].items, __emitted__4_);
    //~ !emits: for __li
    for e in bucket {
        //~ emits: return Some((__h1__, __li2__));
        if e.key == key { return e.value }
    }
    return None
}

//--- a_search_over_a_locators_call_finds_the_place_once
// [rs-loc] A `for` over a locator's call: the place is found once, before
// the walk, as `let bucket = …` would bind it, and the walk is made over
// that handle.
struct Entry canbe Mut { key: Str, value: Mut Counter }
struct Counter canbe Mut { n: Int }

struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn size<T>(list: ArrayList<T>) -> Int {
    return list.len
}

fn get<T>(list: ArrayList<T>, i: Int) -> (T in list)? {
    if i is Idx(list) { return list.items[i] }
    return None
}

fn iter<T>(list: ArrayList<T>) -> Mut ArrayIter<T>(list) => list {
    return iter(list.items)
}

struct Table canbe Mut { buckets: Mut ArrayList<Mut ArrayList<Mut Entry>> }

fn find(t: Table, key: Str) -> (Mut Counter in t)? {
    //~ emits 1: crate::main::get(&t.buckets, 0i32)
    //~ emits: = crate::main::iter(&t.buckets.items[__q1__]);
    for e in get(t.buckets, 0) ?: unreachable!() {
        //~ emits: return Some((__q1__, __li3__));
        if e.key == key { return e.value }
    }
    return None
}

//--- a_search_through_a_reversed_walk_goes_back_to_front
// [rs-loc] The container's `iter` answers std's `reversed`: the search
// steps that walk, so it finds the last match, as on Kotlin.
struct Entry canbe Mut { key: Str, n: Int }

struct Stack<T> canbe Mut {
    items: Mut List<T>
}

fn iter<T>(s: Stack<T>) -> Mut ListReversedIter<T>(s) => s {
    return reversed(s.items)
}

//~ emits: pub fn find(s: &crate::main::Stack<crate::main::Entry>, key: &str) -> Option<usize> {
fn find(s: Stack<Mut Entry>, key: Str) -> (Mut Entry in s)? {
    //~ emits: = crate::std_core_list::next__ListReversedIter_(&mut __pass__1_);
    //~ emits: let __li1__ = crate::seq::index_in(&s.items, __emitted__3_);
    for e in s {
        //~ emits: return Some(__li1__);
        if e.key == key { return e }
    }
    return None
}

//--- a_search_through_a_walk_of_ones_own_answers_its_positions
// [rs-loc] A walk struct of the program's own, of `ListIter`'s shape, with
// its own `next`: the search steps it, and the places it hands out are the
// positions answered.
struct Entry canbe Mut { key: Str, n: Int }

struct Bag<T> canbe Mut {
    items: Mut List<T>
}

struct Skip<T>(l) : Next<self, T in l> canbe Mut {
    items: List<T> in l,
    at: Int
}

fn next<T>(p: Mut Skip<T>(?l)) -> Emitted (T in ?l) | Finished => p: Mut {
    let elem = get(p.items, p.at)
    if elem is None {
        return finished()
    }
    p.at = p.at + 2
    return emitted(elem)
}

fn iter<T>(b: Bag<T>) -> Mut Skip<T>(b) => b {
    return Mut Skip<T> { items: b.items, at: 0 }
}

fn find(b: Bag<Mut Entry>, key: Str) -> (Mut Entry in b)? {
    //~ emits: let mut __pass__1_: crate::main::Skip<'_, crate::main::Entry> = crate::main::iter(b);
    //~ emits: = crate::main::next(&mut __pass__1_);
    //~ emits: let __li1__ = crate::seq::index_in(&b.items, __emitted__3_);
    for e in b {
        //~ emits: return Some(__li1__);
        if e.key == key { return e }
    }
    return None
}

//--- a_walk_handing_out_a_place_with_two_paths_is_refused
// [rs-loc] [backend-never-wrong] A container with two lists of its element
// type: the place a step hands out has no one path in it to recover, so
// answering it is refused rather than guessed.
struct Entry canbe Mut { key: Str, n: Int }

struct Two<T> canbe Mut {
    a: Mut List<T>,
    b: Mut List<T>
}

fn iter<T>(t: Two<T>) -> Mut ListIter<T>(t) => t {
    return iter(t.b)
}

fn find(t: Two<Mut Entry>, key: Str) -> (Mut Entry in t)? {
    for e in t {
        //~ refused[rs-loc:returns-non-anchor-handle]
        if e.key == key { return e }
    }
    return None
}

//--- a_name_of_a_searched_element_assigned_again_is_refused
// [rs-loc] [backend-never-wrong] `b` starts as the walk's element and is
// assigned another one: it would answer the place it was bound to, so it is
// no position, and answering it is refused.
struct Entry canbe Mut { key: Str, n: Int }

struct Stack<T> canbe Mut {
    items: Mut List<T>
}

fn iter<T>(s: Stack<T>) -> Mut ListIter<T>(s) => s {
    return iter(s.items)
}

fn best(s: Stack<Mut Entry>) -> (Mut Entry in s)? {
    for e in s {
        let b = e
        for f in s {
            if f.n > b.n { b = f }
        }
        //~ refused[rs-loc:returns-non-anchor-handle]
        return b
    }
    return None
}

//--- a_local_holding_a_position_assigned_whole_is_re_pointed
// [rs-loc] `best` holds `get`'s position, and `best = x` rebinds it to the
// walk's element, another position in `list`: the local is re-pointed, its
// index taking the element's (before, it rendered as a write into the
// list, E0308, then was refused).
fn largest<T>(list: List<T>, ?cmp: (a: T, b: T) -> Int) -> (T in list)? => list {
    //~ emits:     let mut __h3__: usize = match __h1__ { Some(__l2__) => __l2__, None => { return None; } };
    let best = get(list, 0) ?: return None
    for x in list {
        //~ emits:             __h3__ = __li4__;
        if cmp(x, best) > 0 { best = x }
    }
    return best
}

fn main() -> None {
    let _b = largest(List(3, 9, 1)) ?: 0
}

//--- a_local_holding_a_position_assigned_a_call_s_answer_is_refused
// [rs-loc] [backend-never-wrong] A position assigned what is no known
// position in its sequence (here a locator's answer, picked) is refused:
// the local is the position, and only another position re-points it.
fn second<T>(list: List<T>) -> (T in list)? => list {
    let best = get(list, 0) ?: return None
    //~ refused[rs-loc:handle-rebound]
    best = get(list, 1) ?: return None
    return best
}

fn main() -> None {
    let _b = second(List(3, 9, 1)) ?: 0
}

//--- a_position_given_a_second_name_is_not_re_pointed
// [rs-loc] [backend-never-wrong] `first` is another name for `best`'s
// position, the same index: re-pointing either would move both, so
// assigning one is refused (before, rustc's E0384 on the shared index).
fn second_name<T>(list: List<T>, ?cmp: (a: T, b: T) -> Int) -> (T in list)? => list {
    let best = get(list, 0) ?: return None
    let first = best
    for x in list {
        //~ refused[rs-loc:handle-rebound]
        if cmp(x, first) > 0 { first = x }
    }
    return first
}

fn main() -> None {
    let _b = second_name(List(3, 9, 1)) ?: 0
}

//--- a_search_over_a_place_indexed_in_place_is_refused
// [rs-loc] A subject indexed where it is walked (`t.stacks[0]`) is not
// searched: each step would evaluate its index again. Answering its
// element is refused.
struct Entry canbe Mut { key: Str, n: Int }

struct Stack<T> canbe Mut {
    items: Mut List<T>
}

fn iter<T>(s: Stack<T>) -> Mut ListIter<T>(s) => s {
    return iter(s.items)
}

struct Table canbe Mut { stacks: Mut Array<Mut Stack<Mut Entry>> }

fn find(t: Table, key: Str) -> (Mut Entry in t)? {
    for e in t.stacks[0] {
        //~ refused[rs-loc:returns-non-anchor-handle]
        if e.key == key { return e }
    }
    return None
}

//--- a_name_bound_to_an_element_is_its_position
// [rs-elem-mut] Written through, `let h = a[1]` is the index, checked once
// at the binding; read only, it stays a copy of the element.
struct P canbe Mut { hp: Int }

fn main() -> None {
    let a: Array<Mut P> = array_of(Mut P { hp: 1 }, Mut P { hp: 2 })
    //~ emits: let __h1__: usize = { let __i_ = crate::index::SalvoIx(((1i32) as usize), "main:8:15"); let _ = &a[__i_]; __i_.0 };
    let h = a[1]
    //~ emits: a[__h1__].hp = 5i32;
    h.hp = 5
}
