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

//~ emits: pub fn get<T: Clone>(list: &crate::ArrayList<T>, mut i: i32) -> Option<usize> {
fn get<T>(list: ArrayList<T>, i: Int) -> proj(list) T? {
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

//--- a_search_loop_over_a_user_container_answers_positions
// [rs-loc] A `for` over a bound handle of a container whose `iter`
// iterates its array field loops by position: the element is the path
// `(bucket, entry)`.
struct Entry canbe Mut { key: Str, value: Mut Counter }
struct Counter canbe Mut { n: Int }

struct ArrayList<T> canbe Mut {
    items: Mut Array<T>,
    len: Int
}

fn size<T>(list: ArrayList<T>) -> Int {
    return list.len
}

fn get<T>(list: ArrayList<T>, i: Int) -> proj(list) T? {
    if i is Idx(list) { return list.items[i] }
    return None
}

fn iter<T>(list: ArrayList<T>) -> Mut ArrayIter<T>(list) => list {
    return iter(list.items)
}

struct Table canbe Mut { buckets: Mut ArrayList<Mut ArrayList<Mut Entry>> }

//~ emits: pub fn find(t: &crate::main::Table, key: &str) -> Option<(usize, usize)> {
fn find(t: Table, key: Str) -> proj(t) Mut Counter? {
    let bucket = get(t.buckets, 0) ?: unreachable!()
    //~ emits: for __li2__ in 0..t.buckets.items[__h1__].items.len() {
    //~|             let e = &t.buckets.items[__h1__].items[__li2__];
    for e in bucket {
        //~ emits: return Some((__h1__, __li2__));
        if e.key == key { return e.value }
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
