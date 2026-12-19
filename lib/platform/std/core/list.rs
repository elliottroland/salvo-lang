// [platform-value-type] std's list, for `std.core.list`'s
// `platform type List<T> canbe Mut` (ROADMAP 0.7): a `Vec`. `Mut List` is the
// same type, passed as `&mut`.

pub type List<T> = Vec<T>;
pub type MutList<T> = Vec<T>;

// [platform-iterable] The host's loop over a list, by reference.
pub fn each<T>(list: &List<T>) -> std::slice::Iter<'_, T> {
    list.iter()
}

pub fn each_mut<T>(list: &mut List<T>) -> std::slice::IterMut<'_, T> {
    list.iter_mut()
}

pub fn into_each<T>(list: List<T>) -> std::vec::IntoIter<T> {
    list.into_iter()
}

// [rs-host-abi] [rs-place] `get`'s locator answers the element's place, as
// a Salvo locator over `List<T>` does: the index, through `Placed` (the
// stored position itself when the list holds places).
pub fn List_get<T: crate::seq::Placed<M>, M>(list: &List<T>, index: i32) -> Option<T::Place<usize>> {
    if index >= 0 && (index as usize) < list.len() { Some(T::place_in(list, index as usize)) } else { None }
}

// [col-idx] The total read: the index was proven in range.
pub fn get_at<T: crate::seq::Placed<M>, M>(list: &List<T>, index: i32) -> T::Place<usize> {
    T::place_in(list, index as usize)
}

pub fn size<T>(list: &List<T>) -> i32 {
    list.len() as i32
}

pub fn add<T>(list: &mut List<T>, elem: T) {
    list.push(elem);
}

// [linear-container] An array's elements moved onto the end, in order: the
// array is spent.
pub fn append<T>(list: &mut List<T>, items: crate::lent::SalvoArray<T>) {
    list.extend(items);
}

pub fn remove_first<T>(list: &mut List<T>) -> Option<T> {
    if list.is_empty() { None } else { Some(list.remove(0)) }
}

pub fn remove_last<T>(list: &mut List<T>) -> Option<T> {
    list.pop()
}

pub fn remove_at<T>(list: &mut List<T>, index: i32) -> Option<T> {
    if index < 0 || index as usize >= list.len() { None } else { Some(list.remove(index as usize)) }
}

// [col-insert] The element back when the index is outside `0..=len`.
pub fn insert_at<T>(list: &mut List<T>, index: i32, elem: T) -> Option<T> {
    if index < 0 || index as usize > list.len() {
        return Some(elem);
    }
    list.insert(index as usize, elem);
    None
}

// [col-remove-range] Clamped to the list.
pub fn remove_range<T>(list: &mut List<T>, from: i32, to: i32) -> List<T> {
    let len = list.len() as i64;
    let from = (from as i64).clamp(0, len) as usize;
    let to = (to as i64).clamp(from as i64, len) as usize;
    list.drain(from..to).collect()
}

// [col-bounds] Out of range moves nothing and answers `false`.
pub fn swap_at<T>(list: &mut List<T>, i: i32, j: i32) -> bool {
    let n = list.len() as i32;
    if i < 0 || j < 0 || i >= n || j >= n {
        return false;
    }
    list.swap(i as usize, j as usize);
    true
}

// [col-replace] The index was proven in range by the caller's `Idx` claim.
pub fn replace<T>(list: &mut List<T>, index: i32, value: T) -> T {
    std::mem::replace(&mut list[index as usize], value)
}

pub fn into_mut<T>(list: List<T>) -> List<T> {
    list
}

// [linear-container] Ending one that still holds elements would drop them.
pub fn end_empty<T>(list: List<T>) {
    assert!(list.is_empty(), "salvo: a list was ended with elements in it");
}

// A stable sort, in the language's ordering, of a copy.
//
// [backend-parity] A merge sort written out, the same as the Kotlin one, so
// an ordering that is no total order (a `NaN` ties with everything) sorts the
// same on both backends; the host's own sort may order such a list its own
// way, or panic.
//
// [rs-lent] The ordering takes each element in its lent form.
pub fn sort_by<'i, T: Clone + crate::lent::Lent + 'i>(list: &List<T>, cmp: &'i mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> List<T> {
    let mut out = list.clone();
    merge_sort(&mut out, &mut |a: &T, b: &T| cmp(crate::lent::LentAt::lend(a), crate::lent::LentAt::lend(b)));
    out
}

fn merge_sort<T: Clone>(items: &mut [T], cmp: &mut dyn FnMut(&T, &T) -> i32) {
    let n = items.len();
    if n < 2 {
        return;
    }
    let mid = n / 2;
    merge_sort(&mut items[..mid], cmp);
    merge_sort(&mut items[mid..], cmp);
    let left: Vec<T> = items[..mid].to_vec();
    let right: Vec<T> = items[mid..].to_vec();
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        if cmp(&right[j], &left[i]) < 0 {
            items[k] = right[j].clone();
            j += 1;
        } else {
            items[k] = left[i].clone();
            i += 1;
        }
        k += 1;
    }
    while i < left.len() {
        items[k] = left[i].clone();
        i += 1;
        k += 1;
    }
    while j < right.len() {
        items[k] = right[j].clone();
        j += 1;
        k += 1;
    }
}

// A **lower bound**: an equal run is entered from the front, and the probes
// are the Kotlin `lowerBound`'s, so both backends land on the same index
// under any ordering.
// `against` compares an element with the one sought.
fn lower_bound<T>(list: &List<T>, against: &mut dyn FnMut(&T) -> i32) -> usize {
    let (mut lo, mut hi) = (0usize, list.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if against(&list[mid]) < 0 {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

pub fn insert_sorted_by<'i, T: crate::lent::Lent + 'i>(list: &mut List<T>, elem: T, cmp: &'i mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) {
    let at = lower_bound(list, &mut |x: &T| cmp(crate::lent::LentAt::lend(x), crate::lent::LentAt::lend(&elem)));
    list.insert(at, elem);
}

// Lower bound, then a tie in the same ordering [col-membership].
pub fn search_sorted_by<'i, T: crate::lent::Lent + 'i>(list: &List<T>, elem: crate::lent::Ref<'_, T>, cmp: &'i mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> Option<i32> {
    let at = lower_bound(list, &mut |x: &T| cmp(crate::lent::LentAt::lend(x), elem));
    if at < list.len() && cmp(crate::lent::LentAt::lend(&list[at]), elem) == 0 { Some(at as i32) } else { None }
}
