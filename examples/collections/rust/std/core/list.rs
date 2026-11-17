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
const _: fn() = || { fn __contract_<T: Send + 'static + Clone + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<List<i32>>(); };
const _: fn() = || { fn __each_(x: &List<i32>) -> impl Iterator<Item = i32> + '_ { crate::platform_std_core_list::each(x).map(|e| e.clone()) } let _ = __each_; };
const _: fn() = || { fn __each_ref_(x: &List<i32>) -> impl Iterator<Item = &i32> + '_ { crate::platform_std_core_list::each(x) } fn __each_mut_(x: &mut List<i32>) -> impl Iterator<Item = &mut i32> + '_ { crate::platform_std_core_list::each_mut(x) } fn __into_each_(x: List<i32>) -> impl Iterator<Item = i32> { crate::platform_std_core_list::into_each(x) } let _ = (__each_ref_, __each_mut_, __into_each_); };

pub fn List<T>() -> Vec<T> {
    return vec![];
}

pub fn List__T_TArray_<T>(mut first: T, mut rest: Vec<T>) -> Vec<T> {
    return crate::std_core_list::Mut_List::<T>(first, rest);
}

pub fn Mut_List<T>(mut first: T, mut rest: Vec<T>) -> Vec<T> {
    let mut list: Vec<T> = vec![];
    crate::std_core_list::add_platform_::<T>(&mut list, first);
    crate::std_core_list::append_platform_::<T>(&mut list, rest);
    return list;
}

pub fn append_platform_<T>(list: &mut Vec<T>, mut items: Vec<T>) {
    crate::platform_std_core_list::append(list, items)
}

pub fn list_by<T: Clone, E: Clone>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T) -> Vec<T> {
    return crate::std_core_list::mut_list_by::<T, E>(e_, size, &mut *init);
}

pub fn mut_list_by<T: Clone, E: Clone>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T) -> Vec<T> {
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

pub fn get_platform_<T>(list: &Vec<T>, mut index: i32) -> Option<usize> {
    if index >= 0 && (index as usize) < list.len() { Some(index as usize) } else { None }
}

pub fn get__List_IdxInt_<T>(list: &Vec<T>, mut index: i32) -> usize {
    return crate::std_core_list::get_at_platform_(list, i32::wrapping_add(index, 0i32));
}

pub fn get_at_platform_<T>(list: &Vec<T>, mut index: i32) -> usize {
    index as usize
}

pub fn swap__MutList_IdxInt_IdxInt_<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &mut Vec<T>, mut i: i32, mut j: i32, __r0_: &__R0_) {
    { let __arg1__ = crate::std_core_list::swap__MutList_Int_Int_::<T, (), _>(&mut *list, i32::wrapping_add(i, 0i32), i32::wrapping_add(j, 0i32), &()); crate::std_core_checked::ignore::<bool>(__arg1__) };
    return;
}

pub fn replace_platform_<T>(list: &mut Vec<T>, mut index: i32, mut value: T) -> T {
    crate::platform_std_core_list::replace(list, index, value)
}

pub fn update<T: Clone, E: Clone>(e_: &E, list: &mut Vec<T>, mut index: i32, f: &mut dyn FnMut(&E, &mut T)) {
    f(e_, { let __l1__ = crate::std_core_list::get__List_IdxInt_(&*list, index); &mut list[__l1__] });
    return;
}

pub fn add_platform_<T>(list: &mut Vec<T>, mut elem: T) {
    crate::platform_std_core_list::add(list, elem)
}

pub fn remove_first_platform_<T>(list: &mut Vec<T>) -> Option<T> {
    crate::platform_std_core_list::remove_first(list)
}

pub fn remove_at_platform_<T>(list: &mut Vec<T>, mut index: i32) -> Option<T> {
    crate::platform_std_core_list::remove_at(list, index)
}

pub fn insert_at_platform_<T>(list: &mut Vec<T>, mut index: i32, mut elem: T) -> Option<T> {
    crate::platform_std_core_list::insert_at(list, index, elem)
}

pub fn remove_range_platform_<T>(list: &mut Vec<T>, mut from: i32, mut to: i32) -> Vec<T> {
    crate::platform_std_core_list::remove_range(list, from, to)
}

pub fn swap__MutList_Int_Int_<T: crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &mut Vec<T>, mut i: i32, mut j: i32, __r0_: &__R0_) -> crate::std_core_checked::Checked<bool> {
    return { let __arg1__ = crate::std_core_list::swap_at_platform_::<T>(&mut *list, i, j); crate::std_core_checked::checked::<bool>(__arg1__) };
}

pub fn swap_at_platform_<T>(list: &mut Vec<T>, mut i: i32, mut j: i32) -> bool {
    crate::platform_std_core_list::swap_at(list, i, j)
}

pub fn drain<T, E: Clone>(e_: &E, mut list: Vec<T>, each: &mut dyn FnMut(&E, T)) {
    let mut m: Vec<T> = crate::std_core_list::into_mut_platform_::<T>(list);
    crate::std_core_list::reverse::<T, (), _>(&mut m, &());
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
                panic!("salvo: unreachable at std.core.list:617:32")
            }
        }; each(e_, __arg1__) };
    }
    crate::std_core_list::end_empty_platform_::<T>(m);
}

pub fn into_mut_platform_<T>(mut list: Vec<T>) -> Vec<T> {
    crate::platform_std_core_list::into_mut(list)
}

pub fn end_empty_platform_<T>(mut list: Vec<T>) {
    crate::platform_std_core_list::end_empty(list)
}

pub fn remove_last_platform_<T>(list: &mut Vec<T>) -> Option<T> {
    crate::platform_std_core_list::remove_last(list)
}

pub fn first__List_<T>(list: &Vec<T>) -> Option<usize> {
    return crate::std_core_list::get_platform_(list, 0i32);
}

pub fn first__NonEmptyList_<T>(list: &Vec<T>) -> usize {
    return crate::std_core_list::get_platform_(list, 0i32).expect("salvo: value is absent at std.core.list:662:28");
}

pub fn size_platform_<T>(list: &Vec<T>) -> i32 {
    crate::platform_std_core_list::size(list)
}

pub fn last<T>(list: &Vec<T>) -> Option<usize> {
    return crate::std_core_list::get_platform_(list, i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32));
}

pub fn is_empty<T: crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, __r0_: &__R0_) -> bool {
    return (crate::std_core_list::size_platform_::<T>(list) == 0i32);
}

pub fn remove_front<T>(list: &mut Vec<T>, mut n: i32) -> Vec<T> {
    return crate::std_core_list::remove_range_platform_::<T>(&mut *list, 0i32, n);
}

pub fn remove_back<T>(list: &mut Vec<T>, mut n: i32) -> Vec<T> {
    let mut at: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(&*list), n);
    if (at < 0i32) {
        at = 0i32;
    };
    return { let __arg1__ = crate::std_core_list::size_platform_::<T>(&*list); crate::std_core_list::remove_range_platform_::<T>(&mut *list, at, __arg1__) };
}

pub fn remove_front_while<T, E: Clone>(e_: &E, list: &mut Vec<T>, keep: &mut dyn FnMut(&E, &T) -> bool) -> Vec<T> {
    let mut n: i32 = 0i32;
    loop {
        if !(((n < crate::std_core_list::size_platform_::<T>(&*list)) && keep(e_, {
            let __h1__: Option<usize> = crate::std_core_list::get_platform_(&*list, n);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:744:50")
            }
        }))) {
            break;
        };
        n = i32::wrapping_add(n, 1i32);
    }
    return crate::std_core_list::remove_range_platform_::<T>(&mut *list, 0i32, n);
}

pub fn remove_back_while<T, E: Clone>(e_: &E, list: &mut Vec<T>, keep: &mut dyn FnMut(&E, &T) -> bool) -> Vec<T> {
    let mut at: i32 = crate::std_core_list::size_platform_::<T>(&*list);
    loop {
        if !(((at > 0i32) && keep(e_, {
            let __h1__: Option<usize> = crate::std_core_list::get_platform_(&*list, i32::wrapping_sub(at, 1i32));
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:763:47")
            }
        }))) {
            break;
        };
        at = i32::wrapping_sub(at, 1i32);
    }
    return { let __arg3__ = crate::std_core_list::size_platform_::<T>(&*list); crate::std_core_list::remove_range_platform_::<T>(&mut *list, at, __arg3__) };
}

pub fn slice__List_<'a_, T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &'a_ Vec<T>, __r0_: &__R0_) -> &'a_ [T] {
    return { let __r_ = crate::index::salvo_range(0i32, crate::std_core_list::size_platform_::<T>(list), (list).len(), "std.core.list:806:12"); &(list)[__r_.0..__r_.1] };
}

pub fn slice__MutList_<T: Clone>(list: &Vec<T>) -> (usize, usize) {
    return crate::index::salvo_range(0i32, crate::std_core_list::size_platform_::<T>(list), (list).len(), "std.core.list:811:12");
}

pub fn find_first<T: Clone + crate::seq::Proj<__R0_, __E0_>, E: Clone, __R0_: ?Sized, __E0_: ?Sized>(e_: &E, list: &Vec<T>, pick: &mut dyn FnMut(&E, &__E0_) -> bool, __r0_: &__R0_) -> Option<i32> {
    let pick: &mut dyn FnMut(&E, &T) -> bool = &mut |__f0_, __x0_| pick(__f0_, __x0_.elem(&*__r0_));
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::indices::<T, (), _>(list, &());
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if pick(e_, { let __l1__ = crate::std_core_list::get__List_IdxInt_(list, i); &list[__l1__] }) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn find_last<T: Clone + crate::seq::Proj<__R0_, __E0_>, E: Clone, __R0_: ?Sized, __E0_: ?Sized>(e_: &E, list: &Vec<T>, pick: &mut dyn FnMut(&E, &__E0_) -> bool, __r0_: &__R0_) -> Option<i32> {
    let pick: &mut dyn FnMut(&E, &T) -> bool = &mut |__f0_, __x0_| pick(__f0_, __x0_.elem(&*__r0_));
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::rev_indices::<T, (), _>(list, &());
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if pick(e_, { let __l1__ = crate::std_core_list::get__List_IdxInt_(list, i); &list[__l1__] }) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn index_of<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, elem: &T, eq: &mut dyn FnMut(&__E0_, &__E0_) -> bool, __r0_: &__R0_) -> Option<i32> {
    let eq: &mut dyn FnMut(&T, &T) -> bool = &mut |__x0_, __x1_| eq(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::indices::<T, (), _>(list, &());
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if eq({ let __l1__ = crate::std_core_list::get__List_IdxInt_(list, i); &list[__l1__] }, elem) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn last_index_of<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, elem: &T, eq: &mut dyn FnMut(&__E0_, &__E0_) -> bool, __r0_: &__R0_) -> Option<i32> {
    let eq: &mut dyn FnMut(&T, &T) -> bool = &mut |__x0_, __x1_| eq(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    let mut __pass__1_: crate::std_core_index::IndicesIter<'_, T> = crate::std_core_index::rev_indices::<T, (), _>(list, &());
    loop {
        let mut __step__2_: crate::unions::Union2<i32, crate::std_core_iterator::Finished> = crate::std_core_index::next(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match &__step__2_ { crate::unions::Union2::U1(__v_) => *__v_, _ => unreachable!() };
            let mut i: i32 = __emitted__3_;
            if eq({ let __l1__ = crate::std_core_list::get__List_IdxInt_(list, i); &list[__l1__] }, elem) {
                return Some(i);
            };
        } else {
            break;
        };
    }
    return None;
}

pub fn contains<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, elem: &T, eq: &mut dyn FnMut(&__E0_, &__E0_) -> bool, __r0_: &__R0_) -> bool {
    let eq: &mut dyn FnMut(&T, &T) -> bool = &mut |__x0_, __x1_| eq(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        if eq({
            let __h1__: Option<usize> = crate::std_core_list::get_platform_(list, i);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:893:31")
            }
        }, elem) {
            return true;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return false;
}

pub fn any<T: Clone + crate::seq::Proj<__R0_, __E0_>, E: Clone, __R0_: ?Sized, __E0_: ?Sized>(e_: &E, list: &Vec<T>, pick: &mut dyn FnMut(&E, &__E0_) -> bool, __r0_: &__R0_) -> bool {
    let pick: &mut dyn FnMut(&E, &T) -> bool = &mut |__f0_, __x0_| pick(__f0_, __x0_.elem(&*__r0_));
    return !((crate::std_core_list::find_first::<T, E, (), _>(e_, list, &mut *pick, &())).is_none());
}

pub fn all<T: Clone + crate::seq::Proj<__R0_, __E0_>, E: Clone, __R0_: ?Sized, __E0_: ?Sized>(e_: &E, list: &Vec<T>, pick: &mut dyn FnMut(&E, &__E0_) -> bool, __r0_: &__R0_) -> bool {
    let pick: &mut dyn FnMut(&E, &T) -> bool = &mut |__f0_, __x0_| pick(__f0_, __x0_.elem(&*__r0_));
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        if !(pick(e_, {
            let __h1__: Option<usize> = crate::std_core_list::get_platform_(list, i);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:921:34")
            }
        })) {
            return false;
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return true;
}

pub fn count<T: Clone + crate::seq::Proj<__R0_, __E0_>, E: Clone, __R0_: ?Sized, __E0_: ?Sized>(e_: &E, list: &Vec<T>, pick: &mut dyn FnMut(&E, &__E0_) -> bool, __r0_: &__R0_) -> i32 {
    let pick: &mut dyn FnMut(&E, &T) -> bool = &mut |__f0_, __x0_| pick(__f0_, __x0_.elem(&*__r0_));
    let mut n: i32 = 0i32;
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        if pick(e_, {
            let __h1__: Option<usize> = crate::std_core_list::get_platform_(list, i);
            if __h1__.map(|__x_| &list[__x_]).is_some() {
                let __h2__ = __h1__.expect("salvo: value is absent");
                &list[__h2__]
            } else {
                panic!("salvo: unreachable at std.core.list:940:33")
            }
        }) {
            n = i32::wrapping_add(n, 1i32);
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return n;
}

pub fn partition<T: Clone, E: Clone>(e_: &E, list: &Vec<T>, pick: &mut dyn FnMut(&E, &T) -> bool, copy: &mut dyn FnMut(&T) -> T) -> (Vec<T>, Vec<T>) {
    let mut yes: Vec<T> = vec![];
    let mut no: Vec<T> = vec![];
    let mut i: i32 = 0i32;
    loop {
        if !((i < crate::std_core_list::size_platform_::<T>(list))) {
            break;
        };
        let __h1__: usize = crate::std_core_list::get_platform_(list, i).expect("salvo: value is absent at std.core.list:965:33");
        if pick(e_, &list[__h1__]) {
            crate::std_core_list::add_platform_::<T>(&mut yes, copy(&list[__h1__]));
        } else {
            crate::std_core_list::add_platform_::<T>(&mut no, copy(&list[__h1__]));
        };
        i = i32::wrapping_add(i, 1i32);
    }
    return (yes, no);
}

pub fn reverse<T: crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &mut Vec<T>, __r0_: &__R0_) {
    let mut i: i32 = 0i32;
    let mut j: i32 = i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(&*list), 1i32);
    loop {
        if !((i < j)) {
            break;
        };
        { let __arg1__ = crate::std_core_list::swap__MutList_Int_Int_::<T, (), _>(&mut *list, i, j, &()); crate::std_core_checked::ignore::<bool>(__arg1__) };
        i = i32::wrapping_add(i, 1i32);
        j = i32::wrapping_sub(j, 1i32);
    }
}

pub fn iter<'a_, T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &'a_ Vec<T>, __r0_: &__R0_) -> crate::std_core_list::ListIter<'a_, T> {
    return crate::std_core_list::ListIter { items: list, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListIter<'s_, T> {
    pub items: &'s_ Vec<T>,
    pub at: i32,
}

pub fn next__ListIter_<'a_, T: Clone>(p: &mut crate::std_core_list::ListIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_list::get_platform_(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&T>(&p.items[__h2__]));
}

pub fn reversed<'a_, T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &'a_ Vec<T>, __r0_: &__R0_) -> crate::std_core_list::ListReversedIter<'a_, T> {
    return crate::std_core_list::ListReversedIter { items: list, at: i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32) };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListReversedIter<'s_, T> {
    pub items: &'s_ Vec<T>,
    pub at: i32,
}

pub fn next__ListReversedIter_<'a_, T: Clone>(p: &mut crate::std_core_list::ListReversedIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_list::get_platform_(p.items, p.at);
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

pub fn enumerate<'a_, T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &'a_ Vec<T>, __r0_: &__R0_) -> crate::std_core_list::ListEnumerateIter<'a_, T> {
    return crate::std_core_list::ListEnumerateIter { items: list, at: 0i32, step: 1i32 };
}

pub fn enumerate_rev<'a_, T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &'a_ Vec<T>, __r0_: &__R0_) -> crate::std_core_list::ListEnumerateIter<'a_, T> {
    return crate::std_core_list::ListEnumerateIter { items: list, at: i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32), step: i32::wrapping_neg(1i32) };
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListEnumerateIter<'s_, T> {
    pub items: &'s_ Vec<T>,
    pub at: i32,
    pub step: i32,
}

pub fn next__ListEnumerateIter_<'a_, T: Clone>(p: &mut crate::std_core_list::ListEnumerateIter<'a_, T>) -> crate::unions::Union2<crate::std_core_list::Enumerated<'a_, T>, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_list::get_platform_(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut index: i32 = p.at;
    p.at = i32::wrapping_add(p.at, p.step);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<crate::std_core_list::Enumerated<'_, T>>(crate::std_core_list::Enumerated { index: index, elem: &p.items[__h2__] }));
}

pub fn to_str<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, to_str: &mut dyn FnMut(&__E0_) -> String, __r0_: &__R0_) -> String {
    let to_str: &mut dyn FnMut(&T) -> String = &mut |__x0_| to_str(__x0_.elem(&*__r0_));
    let mut out: String = crate::std_core_string::Mut_Str(vec![String::from("[")]);
    let mut i: i32 = 0i32;
    for mut x in list.iter() {
        if (i > 0i32) {
            crate::std_core_string::append_platform_(&mut out, &String::from(", "));
        };
        crate::std_core_string::append_platform_(&mut out, &to_str(x));
        i = i32::wrapping_add(i, 1i32);
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("]"));
    return out;
}

pub fn sort_by_platform_<T: Clone>(list: &Vec<T>, cmp: &mut dyn FnMut(&T, &T) -> i32) -> Vec<T> {
    let mut cmp = cmp;
    crate::platform_std_core_list::sort_by(list, &mut cmp)
}

pub fn insert_sorted_by_platform_<T: Clone>(list: &mut Vec<T>, mut elem: T, cmp: &mut dyn FnMut(&T, &T) -> i32) {
    let mut cmp = cmp;
    crate::platform_std_core_list::insert_sorted_by(list, elem, &mut cmp)
}

pub fn search_sorted_by_platform_<T: Clone>(list: &Vec<T>, elem: &T, cmp: &mut dyn FnMut(&T, &T) -> i32) -> Option<i32> {
    let mut cmp = cmp;
    crate::platform_std_core_list::search_sorted_by(list, elem, &mut cmp)
}

pub fn sort<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, cmp: &mut dyn FnMut(&__E0_, &__E0_) -> i32, __r0_: &__R0_) -> Vec<T> {
    let cmp: &mut dyn FnMut(&T, &T) -> i32 = &mut |__x0_, __x1_| cmp(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    return crate::std_core_list::sort_by_platform_::<T>(list, &mut *cmp);
}

pub fn mut_sort<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, cmp: &mut dyn FnMut(&__E0_, &__E0_) -> i32, __r0_: &__R0_) -> Vec<T> {
    let cmp: &mut dyn FnMut(&T, &T) -> i32 = &mut |__x0_, __x1_| cmp(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    return crate::std_core_list::sort_by_platform_::<T>(list, &mut *cmp);
}

pub fn add_sorted<T: Clone>(list: &mut Vec<T>, mut elem: T, cmp: &mut dyn FnMut(&T, &T) -> i32) {
    crate::std_core_list::insert_sorted_by_platform_::<T>(&mut *list, elem, &mut *cmp);
}

pub fn binary_search<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(list: &Vec<T>, elem: &T, cmp: &mut dyn FnMut(&__E0_, &__E0_) -> i32, __r0_: &__R0_) -> Option<i32> {
    let cmp: &mut dyn FnMut(&T, &T) -> i32 = &mut |__x0_, __x1_| cmp(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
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

pub fn eq<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(a: &Vec<T>, b: &Vec<T>, eq: &mut dyn FnMut(&__E0_, &__E0_) -> bool, __r0_: &__R0_) -> bool {
    let eq: &mut dyn FnMut(&T, &T) -> bool = &mut |__x0_, __x1_| eq(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    if (crate::std_core_list::size_platform_::<T>(a) != crate::std_core_list::size_platform_::<T>(b)) {
        return false;
    };
    let mut __pass__1_: crate::std_core_list::ListEnumerateIter<'_, T> = crate::std_core_list::enumerate::<T, (), _>(a, &());
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_list::Enumerated<'_, T>, crate::std_core_iterator::Finished> = crate::std_core_list::next__ListEnumerateIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut p: crate::std_core_list::Enumerated<'_, T> = __emitted__3_;
            let mut j: i32 = p.index;
            if crate::std_core_index::Idx__Int_qualifies_::<Vec<T>>(j, b, &mut |__a0_: &Vec<T>| crate::std_core_list::size_platform_(__a0_)) {
                if !(eq(p.elem, { let __l1__ = crate::std_core_list::get__List_IdxInt_(b, j); &b[__l1__] })) {
                    return false;
                };
            };
        } else {
            break;
        };
    }
    return true;
}

pub fn cmp<T: Clone + crate::seq::Proj<__R0_, __E0_>, __R0_: ?Sized, __E0_: ?Sized>(a: &Vec<T>, b: &Vec<T>, cmp: &mut dyn FnMut(&__E0_, &__E0_) -> i32, __r0_: &__R0_) -> i32 {
    let cmp: &mut dyn FnMut(&T, &T) -> i32 = &mut |__x0_, __x1_| cmp(__x0_.elem(&*__r0_), __x1_.elem(&*__r0_));
    let mut __pass__1_: crate::std_core_list::ListEnumerateIter<'_, T> = crate::std_core_list::enumerate::<T, (), _>(a, &());
    loop {
        let mut __step__2_: crate::unions::Union2<crate::std_core_list::Enumerated<'_, T>, crate::std_core_iterator::Finished> = crate::std_core_list::next__ListEnumerateIter_(&mut __pass__1_);
        if matches!(__step__2_, crate::unions::Union2::U1(_)) {
            let mut __emitted__3_ = match __step__2_ { crate::unions::Union2::U1(__v_) => __v_, _ => unreachable!() };
            let mut p: crate::std_core_list::Enumerated<'_, T> = __emitted__3_;
            let mut j: i32 = p.index;
            if crate::std_core_index::Idx__Int_qualifies_::<Vec<T>>(j, b, &mut |__a0_: &Vec<T>| crate::std_core_list::size_platform_(__a0_)) {
                let mut c: i32 = cmp(p.elem, { let __l1__ = crate::std_core_list::get__List_IdxInt_(b, j); &b[__l1__] });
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
