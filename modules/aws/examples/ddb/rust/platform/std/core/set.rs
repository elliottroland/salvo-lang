// [platform-value-type] [platform-slots] std's set, for `std.core.set`'s `platform
// type Set<T>(?hash, ?eq) canbe Mut`: one insertion-ordered slab for every
// identity (ROADMAP §0j step 7, user decision 2026-10-06). Every operation is
// handed the `hash` and `eq` its call resolved, lent for the call
// [platform-fn-value]; the set keeps the elements and the digest each was
// filed under, nothing else. `Mut Set` is the same type, passed as `&mut`.

use std::fmt;

use crate::lent::{Lent, LentAt, Ref};

// [rs-lent] The identity's fns take each element in its lent form.
type HashFn<'a, T> = &'a mut dyn FnMut(Ref<'_, T>) -> i64;
type EqFn<'a, T> = &'a mut dyn FnMut(Ref<'_, T>, Ref<'_, T>) -> bool;

/// Elements in first-insertion order (`None` where one was removed), the
/// digest each was filed under, and an open-addressing index over a
/// power-of-two table holding `slot + 1` (0 is empty). A removed element's
/// index entry stays until the next rebuild, which compacts the slots too.
/// The cached digests let compaction and equality run without an identity.
#[derive(Clone)]
pub struct Set<T> {
    slots: Vec<Option<T>>,
    digests: Vec<i64>,
    index: Vec<u32>,
    live: usize,
}

pub type MutSet<T> = Set<T>;

// [rs-lent] Lent as a borrow of the whole, owned by `clone`.
crate::lent::lent_by_clone!([T] Set<T>);

impl<T> Set<T> {
    fn new() -> Self {
        Set { slots: Vec::new(), digests: Vec::new(), index: vec![0; 16], live: 0 }
    }

    fn home(&self, digest: i64) -> usize {
        let d = digest as u64;
        let h = d ^ (d >> 29) ^ (d >> 47);
        (h as usize) & (self.index.len() - 1)
    }

    fn find_by(&self, digest: i64, mut same: impl FnMut(&T) -> bool) -> Option<usize> {
        let mask = self.index.len() - 1;
        let mut i = self.home(digest);
        loop {
            let at = self.index[i];
            if at == 0 {
                return None;
            }
            let s = (at - 1) as usize;
            if self.digests[s] == digest {
                if let Some(e) = &self.slots[s] {
                    if same(e) {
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

    /// Compacts the slots and re-files every element in a table sized for them.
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

    fn append(&mut self, digest: i64, elem: T) {
        if (self.slots.len() + 1) * 4 > self.index.len() * 3 {
            self.rebuild();
        }
        self.slots.push(Some(elem));
        self.digests.push(digest);
        self.live += 1;
        self.place(self.slots.len() - 1);
    }

    /// Adds `elem` filed under `digest`, or overwrites an equal one
    /// (`same`) in place: the last wins [col-duplicate-keys].
    fn put_by(&mut self, elem: T, digest: i64, mut same: impl FnMut(&T, &T) -> bool) {
        match self.find_by(digest, |e| same(e, &elem)) {
            Some(i) => self.slots[i] = Some(elem),
            None => self.append(digest, elem),
        }
    }

    fn remove_at(&mut self, i: usize) {
        if self.slots[i].take().is_some() {
            self.live -= 1;
        }
        if self.slots.len() > 2 * self.live + 8 {
            self.rebuild();
        }
    }

    /// The elements, in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        self.slots.iter().flatten()
    }
}

/// Order-blind, as a set is: the same elements, each found under the digest
/// the other filed it by. Host equality on the elements — what a struct
/// holding a set compares by (ROADMAP §0j step 8 owns replacing it).
impl<T: PartialEq> PartialEq for Set<T> {
    fn eq(&self, other: &Self) -> bool {
        self.live == other.live
            && self
                .slots
                .iter()
                .zip(&self.digests)
                .all(|(e, d)| e.as_ref().is_none_or(|e| other.find_by(*d, |o| o == e).is_some()))
    }
}

impl<T: PartialEq> Eq for Set<T> {}

impl<T: fmt::Debug> fmt::Debug for Set<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

/// `{1, 2, 3}`: the set literal that would build it.
impl<T: fmt::Display> fmt::Display for Set<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, e) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{e}")?;
        }
        write!(f, "}}")
    }
}

/// [platform-value-type] For host code: a set kept **canonically** (the
/// identity Salvo resolves for an intrinsic element type: the standard
/// library's `DefaultHasher` over the value, and `==`). A repeated element:
/// the last wins.
pub fn canonical_set<T: std::hash::Hash + PartialEq>(elems: Vec<T>) -> Set<T> {
    let mut s = Set::new();
    for e in elems {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        e.hash(&mut h);
        let digest = std::hash::Hasher::finish(&h) as i64;
        s.put_by(e, digest, |a, b| a == b);
    }
    s
}

impl<T: Lent> Set<T> {
    fn find<'i>(&self, elem: Ref<'_, T>, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> Option<usize>
    where
        T: 'i,
    {
        let digest = hash(elem);
        self.find_by(digest, |e| eq(e.lend(), elem))
    }

    /// Adds `elem`, or overwrites an equal one in place: the last wins
    /// [col-duplicate-keys].
    fn put<'i>(&mut self, elem: T, hash: HashFn<'i, T>, eq: EqFn<'i, T>)
    where
        T: 'i,
    {
        let digest = hash(elem.lend());
        self.put_by(elem, digest, |a, b| eq(a.lend(), b.lend()))
    }
}

// [platform-iterable] The host's loop over a set, in insertion order.
pub fn each<T>(set: &Set<T>) -> impl Iterator<Item = &T> + '_ {
    set.iter()
}

pub fn each_mut<T>(_set: &mut Set<T>) -> std::iter::Empty<&mut T> {
    // An element is a key: writing through one would move it in the set.
    unreachable!("salvo: a set's elements are not written in place")
}

pub fn into_each<T>(set: Set<T>) -> std::vec::IntoIter<T> {
    set.slots.into_iter().flatten().collect::<Vec<T>>().into_iter()
}

pub fn Set_new<'i, T: Lent + 'i>(elems: crate::lent::SalvoArray<T>, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> Set<T> {
    let mut s = Set::new();
    for e in elems {
        s.put(e, &mut *hash, &mut *eq);
    }
    s
}

pub fn Set_Mut_new<'i, T: Lent + 'i>(elems: crate::lent::SalvoArray<T>, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> Set<T> {
    Set_new(elems, hash, eq)
}

pub fn set_by<'i, T: Lent + 'i>(size: i32, init: &mut dyn FnMut(i32) -> T, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> Set<T> {
    let mut s = Set::new();
    for i in 0..size.max(0) {
        s.put(init(i), &mut *hash, &mut *eq);
    }
    s
}

pub fn mut_set_by<'i, T: Lent + 'i>(size: i32, init: &mut dyn FnMut(i32) -> T, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> Set<T> {
    set_by(size, init, hash, eq)
}

pub fn to_set<'i, T: Clone + Lent + 'i>(list: &Vec<T>, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> Set<T> {
    Set_new(crate::lent::SalvoArray(list.clone()), hash, eq)
}

pub fn add<'i, T: Lent + 'i>(set: &mut Set<T>, elem: T, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> bool {
    let digest = hash(elem.lend());
    if set.find_by(digest, |e| eq(e.lend(), elem.lend())).is_some() {
        return false;
    }
    set.append(digest, elem);
    true
}

pub fn remove<'i, T: Lent + 'i>(set: &mut Set<T>, elem: Ref<'_, T>, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> bool {
    match set.find(elem, hash, eq) {
        Some(i) => {
            set.remove_at(i);
            true
        }
        None => false,
    }
}

pub fn contains<'i, T: Lent + 'i>(set: &Set<T>, elem: Ref<'_, T>, hash: HashFn<'i, T>, eq: EqFn<'i, T>) -> bool {
    set.find(elem, hash, eq).is_some()
}

pub fn size<T>(set: &Set<T>) -> i32 {
    set.live as i32
}

// In insertion order [col-insertion-order].
pub fn to_list<T: Clone>(set: &Set<T>) -> Vec<T> {
    set.iter().cloned().collect()
}
