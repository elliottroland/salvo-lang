// [platform-value-type] [platform-slots] std's sorted pair, for `std.core.sorted`'s
// `platform type SortedSet<T>(?cmp)` and `SortedMap<K, V>(?cmp)`: a sorted
// `Vec` searched by bisection (ROADMAP §0j step 7, user decision 2026-10-06).
// Every operation is handed the `cmp` its call resolved, lent for the call
// [platform-fn-value]; the value keeps only its members, in order. Two
// members are one when `cmp` answers 0 [col-membership]. A `Mut` one is the
// same type, passed as `&mut`.

use std::fmt;

type CmpFn<'a, T> = &'a mut dyn FnMut(&T, &T) -> i32;

/// Where `x` is in `items`: `Ok(i)`, or `Err(insertion point)`.
///
/// [col-sorted] [backend-parity] Probes exactly as the Kotlin `bisect` does,
/// so an ordering that is no total order (the floats' `cmp`, where a `NaN`
/// ties with everything) meets the same element on both backends;
/// `binary_search_by` may answer any of several ties.
fn bisect<T>(items: &[T], x: &T, cmp: CmpFn<T>) -> Result<usize, usize> {
    let (mut lo, mut hi) = (0usize, items.len());
    while lo < hi {
        let mid = (lo + hi - 1) / 2;
        let c = cmp(&items[mid], x);
        if c < 0 {
            lo = mid + 1;
        } else if c > 0 {
            hi = mid;
        } else {
            return Ok(mid);
        }
    }
    Err(lo)
}

#[derive(Clone, PartialEq, Eq)]
pub struct SortedSet<T> {
    items: Vec<T>,
}

pub type MutSortedSet<T> = SortedSet<T>;

#[derive(Clone, PartialEq, Eq)]
pub struct SortedMap<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

pub type MutSortedMap<K, V> = SortedMap<K, V>;

// [rs-lent] Lent as a borrow of the whole, owned by `clone`.
crate::lent::lent_by_clone!([T] SortedSet<T>, [K, V] SortedMap<K, V>);

impl<T> SortedSet<T> {
    /// The members, in order.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        self.items.iter()
    }
}

impl<K, V> SortedMap<K, V> {
    /// The entries, in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        self.keys.iter().zip(self.values.iter())
    }

    /// Stores under `key`; an equal key is replaced, key and value. Answers
    /// the displaced value.
    fn store(&mut self, key: K, value: V, cmp: CmpFn<K>) -> Option<V> {
        match bisect(&self.keys, &key, cmp) {
            Ok(i) => {
                self.keys[i] = key;
                Some(std::mem::replace(&mut self.values[i], value))
            }
            Err(i) => {
                self.keys.insert(i, key);
                self.values.insert(i, value);
                None
            }
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for SortedSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.items.iter()).finish()
    }
}

impl<T: fmt::Display> fmt::Display for SortedSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, e) in self.items.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{e}")?;
        }
        write!(f, "}}")
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for SortedMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.keys.iter().zip(self.values.iter())).finish()
    }
}

/// `{a: 1, b: 2}`, in key order [col-to-str].
impl<K: fmt::Display, V: fmt::Display> fmt::Display for SortedMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, (k, v)) in self.keys.iter().zip(self.values.iter()).enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{k}: {v}")?;
        }
        write!(f, "}}")
    }
}

/// [platform-value-type] For host code: a sorted set under the canonical
/// ordering of an intrinsic type, which is `Ord` (a `String` compares by
/// bytes, which is code-point order).
pub fn canonical_sorted_set<T: Ord>(elems: Vec<T>) -> SortedSet<T> {
    SortedSet(elems, &mut |a: &T, b: &T| a.cmp(b) as i32)
}

/// [platform-value-type] For host code: a sorted map under the canonical
/// ordering of an intrinsic key type.
pub fn canonical_sorted_map<K: Ord, V>(entries: Vec<(K, V)>) -> SortedMap<K, V> {
    SortedMap(entries, &mut |a: &K, b: &K| a.cmp(b) as i32)
}

// [platform-iterable] The host's loop over a set's elements, in order. An
// element is not written in place.
pub fn each<T>(set: &SortedSet<T>) -> impl Iterator<Item = &T> + '_ {
    set.items.iter()
}

pub fn each_mut<T>(_set: &mut SortedSet<T>) -> std::iter::Empty<&mut T> {
    unreachable!("salvo: a sorted set's elements are not written in place")
}

pub fn into_each<T>(set: SortedSet<T>) -> std::vec::IntoIter<T> {
    set.items.into_iter()
}

// A repeated member: the last wins, in the place they share.
pub fn SortedSet<T>(elems: Vec<T>, cmp: CmpFn<T>) -> SortedSet<T> {
    let mut s = SortedSet { items: Vec::with_capacity(elems.len()) };
    for e in elems {
        match bisect(&s.items, &e, &mut *cmp) {
            Ok(i) => s.items[i] = e,
            Err(i) => s.items.insert(i, e),
        }
    }
    s
}

pub fn Mut_SortedSet<T>(elems: Vec<T>, cmp: CmpFn<T>) -> SortedSet<T> {
    SortedSet(elems, cmp)
}

pub fn add<T>(set: &mut SortedSet<T>, elem: T, cmp: CmpFn<T>) -> bool {
    match bisect(&set.items, &elem, cmp) {
        Ok(_) => false,
        Err(i) => {
            set.items.insert(i, elem);
            true
        }
    }
}

pub fn remove_elem<T>(set: &mut SortedSet<T>, elem: &T, cmp: CmpFn<T>) -> bool {
    match bisect(&set.items, elem, cmp) {
        Ok(i) => {
            set.items.remove(i);
            true
        }
        Err(_) => false,
    }
}

pub fn contains<T>(set: &SortedSet<T>, elem: &T, cmp: CmpFn<T>) -> bool {
    bisect(&set.items, elem, cmp).is_ok()
}

pub fn set_size<T>(set: &SortedSet<T>) -> i32 {
    set.items.len() as i32
}

pub fn min<T: Clone>(set: &SortedSet<T>) -> Option<T> {
    set.items.first().cloned()
}

pub fn max<T: Clone>(set: &SortedSet<T>) -> Option<T> {
    set.items.last().cloned()
}

pub fn to_list<T: Clone>(set: &SortedSet<T>) -> Vec<T> {
    set.items.clone()
}

pub fn SortedMap<K, V>(entries: Vec<(K, V)>, cmp: CmpFn<K>) -> SortedMap<K, V> {
    let mut m = SortedMap { keys: Vec::with_capacity(entries.len()), values: Vec::with_capacity(entries.len()) };
    for (k, v) in entries {
        m.store(k, v, &mut *cmp);
    }
    m
}

pub fn Mut_SortedMap<K, V>(entries: Vec<(K, V)>, cmp: CmpFn<K>) -> SortedMap<K, V> {
    SortedMap(entries, cmp)
}

// [rs-host-abi] [rs-loc] [proj-handle] `get`'s locator: a place in a sorted
// map is its entry's slot, its index in key order, the value read through
// `Index<usize>` and the key through `slot_key`. Slots are stable until an
// entry is added or removed, which ends every handle [fate-poison].
pub fn get<K, V>(map: &SortedMap<K, V>, key: &K, cmp: CmpFn<K>) -> Option<usize> {
    bisect(&map.keys, key, cmp).ok()
}

impl<K, V> SortedMap<K, V> {
    // [rs-path] The key at a slot: a key's place.
    pub fn slot_key(&self, slot: usize) -> &K {
        &self.keys[slot]
    }

    // [rs-path] Two handles into two different entries, live at once.
    // `None` when the slots coincide or are out of range.
    pub fn pair_mut(&mut self, i: usize, j: usize) -> Option<(&mut V, &mut V)> {
        if i == j || i >= self.values.len() || j >= self.values.len() {
            return None;
        }
        let (lo, hi) = if i < j { (i, j) } else { (j, i) };
        let (a, b) = self.values.split_at_mut(hi);
        let (x, y) = (&mut a[lo], &mut b[0]);
        Some(if i < j { (x, y) } else { (y, x) })
    }
}

impl<K, V> std::ops::Index<usize> for SortedMap<K, V> {
    type Output = V;
    fn index(&self, slot: usize) -> &V {
        &self.values[slot]
    }
}

impl<K, V> std::ops::IndexMut<usize> for SortedMap<K, V> {
    fn index_mut(&mut self, slot: usize) -> &mut V {
        &mut self.values[slot]
    }
}

pub fn put<K, V>(map: &mut SortedMap<K, V>, key: K, value: V, cmp: CmpFn<K>) {
    map.store(key, value, cmp);
}

pub fn remove_key<K, V>(map: &mut SortedMap<K, V>, key: &K, cmp: CmpFn<K>) -> Option<V> {
    let i = bisect(&map.keys, key, cmp).ok()?;
    map.keys.remove(i);
    Some(map.values.remove(i))
}

pub fn contains_key<K, V>(map: &SortedMap<K, V>, key: &K, cmp: CmpFn<K>) -> bool {
    bisect(&map.keys, key, cmp).is_ok()
}

pub fn map_size<K, V>(map: &SortedMap<K, V>) -> i32 {
    map.keys.len() as i32
}

pub fn first_key<K: Clone, V>(map: &SortedMap<K, V>) -> Option<K> {
    map.keys.first().cloned()
}

pub fn last_key<K: Clone, V>(map: &SortedMap<K, V>) -> Option<K> {
    map.keys.last().cloned()
}

pub fn key_list<K: Clone, V>(map: &SortedMap<K, V>) -> Vec<K> {
    map.keys.clone()
}

// [col-map-iter] [rs-host-abi] The places of the entry at a position, `0 <=
// at < map_size(map)`: what `iter` walks. Both are the slot.
pub fn key_at<K, V>(map: &SortedMap<K, V>, at: i32) -> usize {
    assert!((at as usize) < map.keys.len(), "salvo: a sorted map position out of range");
    at as usize
}

pub fn value_at<K, V>(map: &SortedMap<K, V>, at: i32) -> usize {
    assert!((at as usize) < map.values.len(), "salvo: a sorted map position out of range");
    at as usize
}
