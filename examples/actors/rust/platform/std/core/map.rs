// [platform-value-type] [platform-slots] std's map, for `std.core.map`'s `platform
// type Map<K, V>(?hash, ?eq) canbe Mut`: one insertion-ordered slab for every
// identity (ROADMAP §0j step 7, user decision 2026-10-06). Every operation is
// handed the `hash` and `eq` its call resolved, lent for the call
// [platform-fn-value]; the map keeps the entries and the digest each key was
// filed under, nothing else. `Mut Map` is the same type, passed as `&mut`.

use std::fmt;

use crate::lent::{Lent, LentAt, Ref};

// [rs-lent] The identity's fns take each key in its lent form.
type HashFn<'a, K> = &'a mut dyn FnMut(Ref<'_, K>) -> i64;
type EqFn<'a, K> = &'a mut dyn FnMut(Ref<'_, K>, Ref<'_, K>) -> bool;

/// Entries in first-insertion order (`None` where one was removed), each
/// key's digest, and an open-addressing index over a power-of-two table
/// holding `slot + 1` (0 is empty). An overwrite keeps the key's position
/// [col-insertion-order].
#[derive(Clone)]
pub struct Map<K, V> {
    slots: Vec<Option<(K, V)>>,
    digests: Vec<i64>,
    index: Vec<u32>,
    live: usize,
}

pub type MutMap<K, V> = Map<K, V>;

// [rs-lent] Lent as a borrow of the whole, owned by `clone`.
crate::lent::lent_by_clone!([K, V] Map<K, V>);

impl<K, V> Map<K, V> {
    fn new() -> Self {
        Map { slots: Vec::new(), digests: Vec::new(), index: vec![0; 16], live: 0 }
    }

    fn home(&self, digest: i64) -> usize {
        let d = digest as u64;
        let h = d ^ (d >> 29) ^ (d >> 47);
        (h as usize) & (self.index.len() - 1)
    }

    fn find_by(&self, digest: i64, mut same: impl FnMut(&K) -> bool) -> Option<usize> {
        let mask = self.index.len() - 1;
        let mut i = self.home(digest);
        loop {
            let at = self.index[i];
            if at == 0 {
                return None;
            }
            let s = (at - 1) as usize;
            if self.digests[s] == digest {
                if let Some((k, _)) = &self.slots[s] {
                    if same(k) {
                        return Some(s);
                    }
                }
            }
            i = (i + 1) & mask;
        }
    }

    fn place(&mut self, s: usize) {
        let mask = self.index.len() - 1;
        let mut i = self.home(self.digests[s]);
        while self.index[i] != 0 {
            i = (i + 1) & mask;
        }
        self.index[i] = (s + 1) as u32;
    }

    fn rebuild(&mut self) {
        let slots = std::mem::take(&mut self.slots);
        let digests = std::mem::take(&mut self.digests);
        for (e, d) in slots.into_iter().zip(digests) {
            if let Some(e) = e {
                self.slots.push(Some(e));
                self.digests.push(d);
            }
        }
        let mut cap = 16;
        while cap * 3 < (self.slots.len() + 1) * 8 {
            cap *= 2;
        }
        self.index = vec![0; cap];
        for s in 0..self.slots.len() {
            self.place(s);
        }
    }

    fn append(&mut self, digest: i64, key: K, value: V) {
        if (self.slots.len() + 1) * 4 > self.index.len() * 3 {
            self.rebuild();
        }
        self.slots.push(Some((key, value)));
        self.digests.push(digest);
        self.live += 1;
        self.place(self.slots.len() - 1);
    }

    /// Stores `value` under `key`, filed under `digest`: an existing key
    /// (`same`) keeps its place and takes the new key and value. Answers the
    /// displaced value.
    fn store_by(&mut self, key: K, value: V, digest: i64, mut same: impl FnMut(&K, &K) -> bool) -> Option<V> {
        match self.find_by(digest, |k| same(k, &key)) {
            Some(i) => self.slots[i].replace((key, value)).map(|(_, old)| old),
            None => {
                self.append(digest, key, value);
                None
            }
        }
    }

    fn remove_at(&mut self, i: usize) -> Option<V> {
        let (_, value) = self.slots[i].take()?;
        self.live -= 1;
        if self.slots.len() > 2 * self.live + 8 {
            self.rebuild();
        }
        Some(value)
    }

    /// The entries, in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        self.slots.iter().flatten().map(|(k, v)| (k, v))
    }
}

impl<K: Lent, V> Map<K, V> {
    fn find<'i>(&self, key: Ref<'_, K>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Option<usize>
    where
        K: 'i,
    {
        let digest = hash(key);
        self.find_by(digest, |k| eq(k.lend(), key))
    }

    /// Stores `value` under `key`: an existing key keeps its place and takes
    /// the new key and value. Answers the displaced value.
    fn store<'i>(&mut self, key: K, value: V, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Option<V>
    where
        K: 'i,
    {
        let digest = hash(key.lend());
        self.store_by(key, value, digest, |a, b| eq(a.lend(), b.lend()))
    }
}

/// Order-blind, on host equality (what a struct holding a map compares by;
/// ROADMAP §0j step 8 owns replacing it).
impl<K: PartialEq, V: PartialEq> PartialEq for Map<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.live == other.live
            && self.slots.iter().zip(&self.digests).all(|(e, d)| {
                e.as_ref().is_none_or(|(k, v)| {
                    other
                        .find_by(*d, |o| o == k)
                        .is_some_and(|j| other.slots[j].as_ref().is_some_and(|(_, ov)| ov == v))
                })
            })
    }
}

impl<K: PartialEq, V: PartialEq> Eq for Map<K, V> {}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for Map<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// `{a: 1, b: 2}`, in insertion order — the map literal that would build it
/// [col-to-str].
impl<K: fmt::Display, V: fmt::Display> fmt::Display for Map<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, (k, v)) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{k}: {v}")?;
        }
        write!(f, "}}")
    }
}

/// [platform-value-type] For host code: the digest Salvo's canonical `hash`
/// answers for an intrinsic key type (`Str`, `Int`, `Long`, `Char`, `Bool`,
/// `Byte`) — the standard library's `DefaultHasher` over the value, which is
/// what the `hash` intrinsics lower to.
pub fn canonical_hash<K: std::hash::Hash + ?Sized>(k: &K) -> i64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    k.hash(&mut h);
    std::hash::Hasher::finish(&h) as i64
}

/// [platform-value-type] For host code: a map keyed **canonically** (the
/// identity Salvo resolves for an intrinsic key type), in the order given; a
/// repeated key keeps its first place and takes its last value
/// [col-duplicate-keys].
pub fn canonical_map<K: std::hash::Hash + PartialEq, V>(entries: Vec<(K, V)>) -> Map<K, V> {
    let mut m = Map::new();
    for (k, v) in entries {
        let digest = canonical_hash(&k);
        m.store_by(k, v, digest, |a, b| a == b);
    }
    m
}

// A repeated key keeps the position of its first appearance and takes the
// value of its last [col-duplicate-keys].
pub fn Map_new<'i, K: Lent + 'i, V>(entries: crate::lent::SalvoArray<(K, V)>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Map<K, V> {
    let mut m = Map::new();
    for (k, v) in entries {
        m.store(k, v, &mut *hash, &mut *eq);
    }
    m
}

pub fn Map_Mut_new<'i, K: Lent + 'i, V>(entries: crate::lent::SalvoArray<(K, V)>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Map<K, V> {
    Map_new(entries, hash, eq)
}

pub fn map_by<'i, K: Lent + 'i, V>(size: i32, init: &mut dyn FnMut(i32) -> (K, V), hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Map<K, V> {
    let mut m = Map::new();
    for i in 0..size.max(0) {
        let (k, v) = init(i);
        m.store(k, v, &mut *hash, &mut *eq);
    }
    m
}

pub fn mut_map_by<'i, K: Lent + 'i, V>(size: i32, init: &mut dyn FnMut(i32) -> (K, V), hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Map<K, V> {
    map_by(size, init, hash, eq)
}

pub fn List_to_map<'i, K: Clone + Lent + 'i, V: Clone>(pairs: &Vec<(K, V)>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Map<K, V> {
    Map_new(crate::lent::SalvoArray(pairs.clone()), hash, eq)
}

// [rs-host-abi] [rs-loc] [proj-handle] `get`'s locator: a place in a map is
// its entry's slot, the value read through `Index<usize>` and the key
// through `slot_key`. Slots are stable until an entry is added or removed,
// which ends every handle [fate-poison].
pub fn Map_get<'i, K: Lent + 'i, V>(map: &Map<K, V>, key: Ref<'_, K>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Option<usize> {
    map.find(key, hash, eq)
}

impl<K, V> Map<K, V> {
    // [rs-path] Two handles into two different entries, live at once: the
    // slab's `split_at_mut`. `None` when the slots coincide or are empty.
    pub fn pair_mut(&mut self, i: usize, j: usize) -> Option<(&mut V, &mut V)> {
        if i == j || i >= self.slots.len() || j >= self.slots.len() {
            return None;
        }
        let (lo, hi) = if i < j { (i, j) } else { (j, i) };
        let (a, b) = self.slots.split_at_mut(hi);
        let x = &mut a[lo].as_mut()?.1;
        let y = &mut b[0].as_mut()?.1;
        Some(if i < j { (x, y) } else { (y, x) })
    }
}

impl<K, V> Map<K, V> {
    // [rs-path] The key at a live slot: a key's place.
    pub fn slot_key(&self, slot: usize) -> &K {
        &self.slots[slot].as_ref().expect("salvo: a handle to a removed entry").0
    }
}

impl<K, V> std::ops::Index<usize> for Map<K, V> {
    type Output = V;
    fn index(&self, slot: usize) -> &V {
        &self.slots[slot].as_ref().expect("salvo: a handle to a removed entry").1
    }
}

impl<K, V> std::ops::IndexMut<usize> for Map<K, V> {
    fn index_mut(&mut self, slot: usize) -> &mut V {
        &mut self.slots[slot].as_mut().expect("salvo: a handle to a removed entry").1
    }
}

// The claim proved the key present [qual-depend].
pub fn get_present<'i, K: Lent + 'i, V>(map: &Map<K, V>, key: Ref<'_, K>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> usize {
    Map_get(map, key, hash, eq).expect("salvo: a `KeyOf` key is absent")
}

pub fn put<'i, K: Lent + 'i, V>(map: &mut Map<K, V>, key: K, value: V, hash: HashFn<'i, K>, eq: EqFn<'i, K>) {
    map.store(key, value, hash, eq);
}

pub fn replace<'i, K: Lent + 'i, V>(map: &mut Map<K, V>, key: K, value: V, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Option<V> {
    map.store(key, value, hash, eq)
}

pub fn remove<'i, K: Lent + 'i, V>(map: &mut Map<K, V>, key: Ref<'_, K>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> Option<V> {
    let i = map.find(key, hash, eq)?;
    map.remove_at(i)
}

pub fn contains_key<'i, K: Lent + 'i, V>(map: &Map<K, V>, key: Ref<'_, K>, hash: HashFn<'i, K>, eq: EqFn<'i, K>) -> bool {
    map.find(key, hash, eq).is_some()
}

pub fn size<K, V>(map: &Map<K, V>) -> i32 {
    map.live as i32
}

// The keys, copied, in insertion order: what `keys` walks.
pub fn key_list<K: Clone, V>(map: &Map<K, V>) -> Vec<K> {
    map.iter().map(|(k, _)| k.clone()).collect()
}

// [linear-container] The values, owned, in insertion order.
pub fn into_values<K, V>(map: Map<K, V>) -> Vec<V> {
    map.slots.into_iter().flatten().map(|(_, v)| v).collect()
}

// [col-map-entries] The slots, live or removed: what `iter` and `values` walk.
pub fn slot_count<K, V>(map: &Map<K, V>) -> i32 {
    map.slots.len() as i32
}

// [rs-host-abi] The key's place at a slot, `None` where the entry was removed.
pub fn key_at<K, V>(map: &Map<K, V>, at: i32) -> Option<usize> {
    let s = at as usize;
    if map.slots.get(s)?.is_some() { Some(s) } else { None }
}

// [rs-host-abi] The value's place at a live slot.
pub fn value_at<K, V>(map: &Map<K, V>, at: i32) -> usize {
    let s = at as usize;
    assert!(map.slots[s].is_some(), "salvo: a removed map slot");
    s
}
