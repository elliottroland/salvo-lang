// [platform-value-type] std's double-ended queue, for `std.core.deque`'s
// `platform type Deque<T> canbe Mut` (ROADMAP 0.7): a `VecDeque`, both ends
// O(1). `Mut Deque` is the same type, passed as `&mut`.

use std::collections::VecDeque;

pub type Deque<T> = VecDeque<T>;
pub type MutDeque<T> = VecDeque<T>;

// [platform-iterable] The host's loop over a deque, front to back.
pub fn each<T>(d: &Deque<T>) -> std::collections::vec_deque::Iter<'_, T> {
    d.iter()
}

pub fn each_mut<T>(d: &mut Deque<T>) -> std::collections::vec_deque::IterMut<'_, T> {
    d.iter_mut()
}

pub fn into_each<T>(d: Deque<T>) -> std::collections::vec_deque::IntoIter<T> {
    d.into_iter()
}

pub fn empty_deque<T>() -> Deque<T> {
    VecDeque::new()
}

pub fn deque_from<T>(first: T, rest: crate::lent::SalvoArray<T>) -> Deque<T> {
    let mut d = VecDeque::with_capacity(rest.len() + 1);
    d.push_back(first);
    d.extend(rest);
    d
}

pub fn into_mut<T>(d: Deque<T>) -> Deque<T> {
    d
}

// [linear-container] Ending one that still holds elements would drop them.
pub fn end_empty<T>(d: Deque<T>) {
    assert!(d.is_empty(), "salvo: a deque was ended with elements in it");
}

pub fn add_last<T>(d: &mut Deque<T>, elem: T) {
    d.push_back(elem);
}

pub fn add_first<T>(d: &mut Deque<T>, elem: T) {
    d.push_front(elem);
}

pub fn remove_first<T>(d: &mut Deque<T>) -> Option<T> {
    d.pop_front()
}

pub fn remove_last<T>(d: &mut Deque<T>) -> Option<T> {
    d.pop_back()
}

pub fn remove_at<T>(d: &mut Deque<T>, index: i32) -> Option<T> {
    if index < 0 { None } else { d.remove(index as usize) }
}

// [rs-host-abi] [rs-place] `get`'s locator answers the element's place, as
// a Salvo locator over `Deque<T>` does: the index, through `Placed`.
pub fn Deque_get<T: crate::seq::Placed<M>, M>(d: &Deque<T>, index: i32) -> Option<T::Place<usize>> {
    if index >= 0 && (index as usize) < d.len() { Some(T::place_in(d, index as usize)) } else { None }
}

// [col-idx] The total read and write: the index was proven in range.
pub fn get_at<T: crate::seq::Placed<M>, M>(d: &Deque<T>, index: i32) -> T::Place<usize> {
    T::place_in(d, index as usize)
}

pub fn replace<T>(d: &mut Deque<T>, index: i32, value: T) -> T {
    std::mem::replace(&mut d[index as usize], value)
}

pub fn size<T>(d: &Deque<T>) -> i32 {
    d.len() as i32
}
