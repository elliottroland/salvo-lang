use crate::std_core_checked::Checked;
use crate::std_core_iterator::Finished;
use crate::std_core_index::Idx__Int_qualifies_;
use crate::std_core_index::IndicesIter;
use crate::std_core_string::Mut_Str;
use crate::std_core_checked::checked;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;
use crate::std_core_checked::ignore;
use crate::std_core_index::indices;
use crate::std_core_index::next;
use crate::std_core_index::rev_indices;


/// [platform-type] The host's `List`.
pub use crate::platform_std_core_list::List;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<List<i32>>(); };
const _: fn() = || { fn __each_(x: &List<i32>) -> impl Iterator<Item = i32> + '_ { crate::platform_std_core_list::each(x).map(|e| e.clone()) } let _ = __each_; };
const _: fn() = || { fn __each_ref_(x: &List<i32>) -> impl Iterator<Item = &i32> + '_ { crate::platform_std_core_list::each(x) } fn __each_mut_(x: &mut List<i32>) -> impl Iterator<Item = &mut i32> + '_ { crate::platform_std_core_list::each_mut(x) } fn __into_each_(x: List<i32>) -> impl Iterator<Item = i32> { crate::platform_std_core_list::into_each(x) } let _ = (__each_ref_, __each_mut_, __into_each_); };

pub fn List<T: crate::lent::Lent>() -> Vec<T> {
    return vec![];
}

pub fn List__T_TArray_<T: crate::lent::Lent>(mut first: T, mut rest: crate::lent::SalvoArray<T>) -> Vec<T> {
    return crate::std_core_list::Mut_List::<T>(first, rest);
}

pub fn Mut_List<T: crate::lent::Lent>(mut first: T, mut rest: crate::lent::SalvoArray<T>) -> Vec<T> {
    let mut list: Vec<T> = vec![];
    crate::std_core_list::add_platform_::<T>(&mut list, first);
    crate::std_core_list::append_platform_::<T>(&mut list, rest);
    return list;
}

pub fn append_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut items: crate::lent::SalvoArray<T>) {
    crate::platform_std_core_list::append(list, items)
}

pub fn list_by<T: crate::lent::Own, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T) -> Vec<T> {
    return crate::std_core_list::mut_list_by::<T, E>(e_, size, &mut *init);
}

pub fn mut_list_by<T: crate::lent::Own, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    let mut i: i32 = 0i32;
    loop {
        if !((i < size)) {
            break;
        };
        crate::std_core_list::add_platform_::<T>(&mut out, init(e_, i));
        i = i32::wrapping_add(i, 1i32);
    }
    return out;
}

pub fn get_platform_<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(list: &Vec<T>, mut index: i32) -> Option<T::Place<usize>> {
    crate::platform_std_core_list::get(list, index)
}

pub fn get<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(list: &Vec<T>, mut index: i32) -> T::Place<usize> {
    return crate::std_core_list::get_at_platform_::<_, __M_>(list, i32::wrapping_add(index, 0i32));
}

pub fn get_at_platform_<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(list: &Vec<T>, mut index: i32) -> T::Place<usize> {
    crate::platform_std_core_list::get_at(list, index)
}

pub fn swap__MutList_IdxInt_IdxInt_<T: crate::lent::Own>(list: &mut Vec<T>, mut i: i32, mut j: i32) {
    { let __arg1__ = crate::std_core_list::swap__MutList_Int_Int_::<T>(&mut *list, i32::wrapping_add(i, 0i32), i32::wrapping_add(j, 0i32)); crate::std_core_checked::ignore::<bool>(__arg1__) };
    return;
}

pub fn replace_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut index: i32, mut value: T) -> T {
    crate::platform_std_core_list::replace(list, index, value)
}

pub fn update<'i_, T: crate::lent::Own + crate::lent::LentMut + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &mut Vec<T>, mut index: i32, f: &'i_ mut dyn FnMut(&E, crate::lent::Mut<'_, T>)) {
    f(e_, crate::lent::LentMutAt::lend_mut(&mut *{ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(&*list, index); &mut list[__l1__] }));
    return;
}

pub fn add_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut elem: T) {
    crate::platform_std_core_list::add(list, elem)
}

pub fn remove_first_platform_<T: crate::lent::Lent>(list: &mut Vec<T>) -> Option<T> {
    crate::platform_std_core_list::remove_first(list)
}

pub fn remove_at_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut index: i32) -> Option<T> {
    crate::platform_std_core_list::remove_at(list, index)
}

pub fn insert_at_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut index: i32, mut elem: T) -> Option<T> {
    crate::platform_std_core_list::insert_at(list, index, elem)
}

pub fn remove_range_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut from: i32, mut to: i32) -> Vec<T> {
    crate::platform_std_core_list::remove_range(list, from, to)
}

pub fn swap__MutList_Int_Int_<T: crate::lent::Lent>(list: &mut Vec<T>, mut i: i32, mut j: i32) -> crate::std_core_checked::Checked<bool> {
    return { let __arg1__ = crate::std_core_list::swap_at_platform_::<T>(&mut *list, i, j); crate::std_core_checked::checked::<bool>(__arg1__) };
}

pub fn swap_at_platform_<T: crate::lent::Lent>(list: &mut Vec<T>, mut i: i32, mut j: i32) -> bool {
    crate::platform_std_core_list::swap_at(list, i, j)
}

pub fn drain<T: crate::lent::Lent, E: crate::lent::Own>(e_: &E, mut list: Vec<T>, each: &mut dyn FnMut(&E, T)) {
    let mut m: Vec<T> = crate::std_core_list::into_mut_platform_::<T>(list);
    crate::std_core_list::reverse::<T>(&mut m);
    loop {
        if !((crate::std_core_list::size_platform_::<T>(&m) > 0i32)) {
            break;
        };
        { let __arg1__ = {
            let mut __pick1_: Option<T> = crate::std_core_list::remove_last_platform_::<T>(&mut m);
            if __pick1_.is_some() {
                let mut __pick1__1_ = __pick1_.unwrap();
                __pick1__1_
            } else {
                panic!("salvo: unreachable at std.core.list:599:32")
            }
        }; each(e_, __arg1__) };
    }
    crate::std_core_list::end_empty_platform_::<T>(m);
}

pub fn into_mut_platform_<T: crate::lent::Lent>(mut list: Vec<T>) -> Vec<T> {
    crate::platform_std_core_list::into_mut(list)
}

pub fn end_empty_platform_<T: crate::lent::Lent>(mut list: Vec<T>) {
    crate::platform_std_core_list::end_empty(list)
}

pub fn remove_last_platform_<T: crate::lent::Lent>(list: &mut Vec<T>) -> Option<T> {
    crate::platform_std_core_list::remove_last(list)
}

pub fn first__List_<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(list: &Vec<T>) -> Option<T::Place<usize>> {
    return crate::std_core_list::get_platform_::<_, __M_>(list, 0i32);
}

pub fn first__NonEmptyList_<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(list: &Vec<T>) -> T::Place<usize> {
    return crate::std_core_list::get_platform_::<_, __M_>(list, 0i32).expect("salvo: value is absent at std.core.list:644:28");
}

pub fn size_platform_<T: crate::lent::Lent>(list: &Vec<T>) -> i32 {
    crate::platform_std_core_list::size(list)
}

pub fn last<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(list: &Vec<T>) -> Option<T::Place<usize>> {
    return crate::std_core_list::get_platform_::<_, __M_>(list, i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32));
}

pub fn is_empty<T: crate::lent::Lent>(list: &Vec<T>) -> bool {
    return (crate::std_core_list::size_platform_::<T>(list) == 0i32);
}

pub fn remove_front<T: crate::lent::Lent>(list: &mut Vec<T>, mut n: i32) -> Vec<T> {
    return crate::std_core_list::remove_range_platform_::<T>(&mut *list, 0i32, n);
}

pub fn remove_back<T: crate::lent::Lent>(list: &mut Vec<T>, mut n: i32) -> Vec<T> {
    let mut at: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(&*list), n);
    if (at < 0i32) {
        at = 0i32;
    };
    return { let __arg1__ = crate::std_core_list::size_platform_::<T>(&*list); crate::std_core_list::remove_range_platform_::<T>(&mut *list, at, __arg1__) };
}

pub fn remove_front_while<'i_, T: crate::lent::Lent + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &mut Vec<T>, keep: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> Vec<T> {
    let mut n: i32 = 0i32;
    loop {
        if !(((n < crate::std_core_list::size_platform_::<T>(&*list)) && keep(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({
            let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&*list, n);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:714:50")
            }
        }))))) {
            break;
        };
        n = i32::wrapping_add(n, 1i32);
    }
    return crate::std_core_list::remove_range_platform_::<T>(&mut *list, 0i32, n);
}

pub fn remove_back_while<'i_, T: crate::lent::Lent + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &mut Vec<T>, keep: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> Vec<T> {
    let mut at: i32 = crate::std_core_list::size_platform_::<T>(&*list);
    loop {
        if !(((at > 0i32) && keep(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({
            let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(&*list, i32::wrapping_sub(at, 1i32));
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:733:47")
            }
        }))))) {
            break;
        };
        at = i32::wrapping_sub(at, 1i32);
    }
    return { let __arg3__ = crate::std_core_list::size_platform_::<T>(&*list); crate::std_core_list::remove_range_platform_::<T>(&mut *list, at, __arg3__) };
}

pub fn slice__List_<T: crate::lent::Own>(list: &Vec<T>) -> &[T] {
    return { let __r_ = crate::index::salvo_range(0i32, crate::std_core_list::size_platform_::<T>(list), (list).len(), "std.core.list:776:12"); &(list)[__r_.0..__r_.1] };
}

pub fn slice__MutList_<T: crate::lent::Own>(list: &Vec<T>) -> (usize, usize) {
    return crate::index::salvo_range(0i32, crate::std_core_list::size_platform_::<T>(list), (list).len(), "std.core.list:781:12");
}

pub fn find_first<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, pick: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> Option<i32> {
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::indices::<T>(list);
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if pick(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(list, i); &list[__l1__] }))) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn find_last<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, pick: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> Option<i32> {
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::rev_indices::<T>(list);
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if pick(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(list, i); &list[__l1__] }))) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn index_of<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, mut elem: crate::lent::Ref<'_, T>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> Option<i32> {
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::indices::<T>(list);
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if eq(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(list, i); &list[__l1__] })), elem) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn last_index_of<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, mut elem: crate::lent::Ref<'_, T>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> Option<i32> {
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::rev_indices::<T>(list);
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if eq(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(list, i); &list[__l1__] })), elem) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn contains<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, mut elem: crate::lent::Ref<'_, T>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        if eq(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({
            let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(list, i);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:863:31")
            }
        })), elem) {
            return true;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return false;
}

pub fn any<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, pick: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> bool {
    return !((crate::std_core_list::find_first::<T, E>(e_, list, &mut *pick)).is_none());
}

pub fn all<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, pick: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> bool {
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        if !(pick(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({
            let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(list, i);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:891:34")
            }
        })))) {
            return false;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return true;
}

pub fn count<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, pick: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool) -> i32 {
    let mut n: i32 = 0i32;
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        if pick(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({
            let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(list, i);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:910:33")
            }
        }))) {
            n = i32::wrapping_add(n, 1i32);
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return n;
}

pub fn partition<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own + 'i_>(e_: &E, list: &Vec<T>, pick: &'i_ mut dyn FnMut(&E, crate::lent::Ref<'_, T>) -> bool, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> (Vec<T>, Vec<T>) {
    let mut yes: Vec<T> = vec![];
    let mut no: Vec<T> = vec![];
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        let __h1__: usize = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(list, i).expect("salvo: value is absent at std.core.list:935:33");
        if pick(e_, crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(&list[__h1__]))) {
            crate::std_core_list::add_platform_::<T>(&mut yes, copy(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(&list[__h1__]))));
        } else {
            crate::std_core_list::add_platform_::<T>(&mut no, copy(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(&list[__h1__]))));
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return (yes, no);
}

pub fn reverse<T: crate::lent::Lent>(list: &mut Vec<T>) {
    let mut i: i32 = 0i32;
    let mut j: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(&*list), 1i32);
    loop {
        if !((i < j)) {
            break;
        };
        { let __arg1__ = crate::std_core_list::swap__MutList_Int_Int_::<T>(&mut *list, i, j); crate::std_core_checked::ignore::<bool>(__arg1__) };
        i = i32::wrapping_add(i, 1i32);
        j = i32::wrapping_sub(j, 1i32);
    }
}

pub fn iter<T: crate::lent::Own>(list: &Vec<T>) -> crate::std_core_list::ListIter<'_, T> {
    return crate::std_core_list::ListIter { items: list, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListIter<'s_, T> {
    pub items: &'s_ Vec<T>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, T] ListIter<'s_, T>);

pub fn next__ListIter_<'a_, T: crate::lent::Own>(p: &mut crate::std_core_list::ListIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&T>(&p.items[__h2__]));
}

pub fn reversed<T: crate::lent::Own>(list: &Vec<T>) -> crate::std_core_list::ListReversedIter<'_, T> {
    return crate::std_core_list::ListReversedIter { items: list, at: i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32) };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListReversedIter<'s_, T> {
    pub items: &'s_ Vec<T>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, T] ListReversedIter<'s_, T>);

pub fn next__ListReversedIter_<'a_, T: crate::lent::Own>(p: &mut crate::std_core_list::ListReversedIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_sub(p.at, 1i32);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&T>(&p.items[__h2__]));
}

#[derive(Clone, Debug, PartialEq)]
pub struct Enumerated<'s_, T> {
    pub index: i32,
    pub elem: &'s_ T,
}
crate::lent::lent_by_clone!(['s_, T] Enumerated<'s_, T>);

pub fn enumerate<T: crate::lent::Own>(list: &Vec<T>) -> crate::std_core_list::ListEnumerateIter<'_, T> {
    return crate::std_core_list::ListEnumerateIter { items: list, at: 0i32, step: 1i32 };
}

pub fn enumerate_rev<T: crate::lent::Own>(list: &Vec<T>) -> crate::std_core_list::ListEnumerateIter<'_, T> {
    return crate::std_core_list::ListEnumerateIter { items: list, at: i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32), step: i32::wrapping_neg(1i32) };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListEnumerateIter<'s_, T> {
    pub items: &'s_ Vec<T>,
    pub at: i32,
    pub step: i32,
}
crate::lent::lent_by_clone!(['s_, T] ListEnumerateIter<'s_, T>);

pub fn next__ListEnumerateIter_<'a_, T: crate::lent::Own>(p: &mut crate::std_core_list::ListEnumerateIter<'a_, T>) -> crate::unions::Union2<crate::std_core_list::Enumerated<'a_, T>, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_list::get_platform_::<_, crate::seq::Owned>(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut index: i32 = p.at;
    p.at = i32::wrapping_add(p.at, p.step);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<crate::std_core_list::Enumerated<'_, T>>(crate::std_core_list::Enumerated { index: index, elem: &p.items[__h2__] }));
}

pub fn to_str<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("[")]));
    let mut i: i32 = 0i32;
    for mut x in list.iter() {
        if (i > 0i32) {
            crate::std_core_string::append_platform_(&mut out, &String::from(", "));
        };
        crate::std_core_string::append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))));
        i = i32::wrapping_add(i, 1i32);
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("]"));
    return out;
}

pub fn sort_by_platform_<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> Vec<T> {
    let mut cmp = cmp;
    crate::platform_std_core_list::sort_by(list, &mut cmp)
}

pub fn insert_sorted_by_platform_<'i_, T: crate::lent::Own + 'i_>(list: &mut Vec<T>, mut elem: T, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) {
    let mut cmp = cmp;
    crate::platform_std_core_list::insert_sorted_by(list, elem, &mut cmp)
}

pub fn search_sorted_by_platform_<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, mut elem: crate::lent::Ref<'_, T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> Option<i32> {
    let mut cmp = cmp;
    crate::platform_std_core_list::search_sorted_by(list, elem, &mut cmp)
}

pub fn sort<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> Vec<T> {
    return crate::std_core_list::sort_by_platform_::<T>(list, &mut *cmp);
}

pub fn mut_sort<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> Vec<T> {
    return crate::std_core_list::sort_by_platform_::<T>(list, &mut *cmp);
}

pub fn add_sorted<'i_, T: crate::lent::Own + 'i_>(list: &mut Vec<T>, mut elem: T, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) {
    crate::std_core_list::insert_sorted_by_platform_::<T>(&mut *list, elem, &mut *cmp);
}

pub fn binary_search<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, mut elem: crate::lent::Ref<'_, T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> Option<i32> {
    let mut found: i32 = {
        let mut __pick9_: Option<i32> = crate::std_core_list::search_sorted_by_platform_::<T>(list, elem, &mut *cmp);
        if __pick9_.is_some() {
            let mut __pick9__1_ = __pick9_.unwrap();
            __pick9__1_
        } else {
            return None;
        }
    };
    if crate::std_core_index::Idx__Int_qualifies_::<Vec<T>>(found, list, &mut |__a0_: &Vec<T>| crate::std_core_list::size_platform_(__a0_)) {
        return Some(found);
    };
    return None;
}

pub fn eq<'i_, T: crate::lent::Own + 'i_>(a: &Vec<T>, b: &Vec<T>, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    if (crate::std_core_list::size_platform_::<T>(a) != crate::std_core_list::size_platform_::<T>(b)) {
        return false;
    };
    let mut __pass__1_: crate::std_core_list::ListEnumerateIter<'_, T> = crate::std_core_list::enumerate::<T>(a);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_list::Enumerated<'_, T>, crate::std_core_iterator::Finished> = crate::std_core_list::next__ListEnumerateIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut p: crate::std_core_list::Enumerated<'_, T> = __emitted__3_;
            let mut j: i32 = p.index;
            if crate::std_core_index::Idx__Int_qualifies_::<Vec<T>>(j, b, &mut |__a0_: &Vec<T>| crate::std_core_list::size_platform_(__a0_)) {
                if !(eq(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(p.elem)), crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(b, j); &b[__l1__] })))) {
                    return false;
                };
            };
        } else {
            break;
        };
    }
    return true;
}

pub fn cmp<'i_, T: crate::lent::Own + 'i_>(a: &Vec<T>, b: &Vec<T>, cmp: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> i32) -> i32 {
    let mut __pass__1_: crate::std_core_list::ListEnumerateIter<'_, T> = crate::std_core_list::enumerate::<T>(a);
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_list::Enumerated<'_, T>, crate::std_core_iterator::Finished> = crate::std_core_list::next__ListEnumerateIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut p: crate::std_core_list::Enumerated<'_, T> = __emitted__3_;
            let mut j: i32 = p.index;
            if crate::std_core_index::Idx__Int_qualifies_::<Vec<T>>(j, b, &mut |__a0_: &Vec<T>| crate::std_core_list::size_platform_(__a0_)) {
                let mut c: i32 = cmp(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(p.elem)), crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel({ let __l1__ = crate::std_core_list::get::<_, crate::seq::Owned>(b, j); &b[__l1__] })));
                if (c != 0i32) {
                    return c;
                };
            } else {
                return 1i32;
            };
        } else {
            break;
        };
    }
    if (crate::std_core_list::size_platform_::<T>(a) < crate::std_core_list::size_platform_::<T>(b)) {
        return i32::wrapping_neg(1i32);
    };
    return 0i32;
}
