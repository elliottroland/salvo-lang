use crate::std_core_iterator::Finished;
use crate::std_core_string::Mut_Str;
use crate::std_core_list::add_platform_;
use crate::std_core_string::append_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;


/// [platform-type] The host's `Deque`.
pub use crate::platform_std_core_deque::Deque;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq + std::hash::Hash>() {} __contract_::<Deque<i32>>(); };
const _: fn() = || { fn __each_(x: &Deque<i32>) -> impl Iterator<Item = i32> + '_ { crate::platform_std_core_deque::each(x).map(|e| e.clone()) } let _ = __each_; };
const _: fn() = || { fn __each_ref_(x: &Deque<i32>) -> impl Iterator<Item = &i32> + '_ { crate::platform_std_core_deque::each(x) } fn __each_mut_(x: &mut Deque<i32>) -> impl Iterator<Item = &mut i32> + '_ { crate::platform_std_core_deque::each_mut(x) } fn __into_each_(x: Deque<i32>) -> impl Iterator<Item = i32> { crate::platform_std_core_deque::into_each(x) } let _ = (__each_ref_, __each_mut_, __into_each_); };

pub fn empty_deque_platform_<T: crate::lent::Lent>() -> std::collections::VecDeque<T> {
    crate::platform_std_core_deque::empty_deque()
}

pub fn deque_from_platform_<T: crate::lent::Lent>(mut first: T, mut rest: crate::lent::SalvoArray<T>) -> std::collections::VecDeque<T> {
    crate::platform_std_core_deque::deque_from(first, rest)
}

pub fn into_mut_platform_<T: crate::lent::Lent>(mut d: std::collections::VecDeque<T>) -> std::collections::VecDeque<T> {
    crate::platform_std_core_deque::into_mut(d)
}

pub fn end_empty_platform_<T: crate::lent::Lent>(mut d: std::collections::VecDeque<T>) {
    crate::platform_std_core_deque::end_empty(d)
}

pub fn deque_of<T: crate::lent::Lent>() -> std::collections::VecDeque<T> {
    return crate::std_core_deque::empty_deque_platform_::<T>();
}

pub fn deque_of__T_TArray_<T: crate::lent::Lent>(mut first: T, mut rest: crate::lent::SalvoArray<T>) -> std::collections::VecDeque<T> {
    return crate::std_core_deque::deque_from_platform_::<T>(first, rest);
}

pub fn mut_deque_of<T: crate::lent::Lent>() -> std::collections::VecDeque<T> {
    return crate::std_core_deque::empty_deque_platform_::<T>();
}

pub fn mut_deque_of__T_TArray_<T: crate::lent::Lent>(mut first: T, mut rest: crate::lent::SalvoArray<T>) -> std::collections::VecDeque<T> {
    return crate::std_core_deque::deque_from_platform_::<T>(first, rest);
}

pub fn deque_by<T: crate::lent::Own, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T) -> std::collections::VecDeque<T> {
    return crate::std_core_deque::mut_deque_by::<T, E>(e_, size, &mut *init);
}

pub fn mut_deque_by<T: crate::lent::Own, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T) -> std::collections::VecDeque<T> {
    let mut d: std::collections::VecDeque<T> = crate::std_core_deque::empty_deque_platform_::<T>();
    let mut i: i32 = 0i32;
    loop {
        if !((i < size)) {
            break;
        };
        crate::std_core_deque::add_last_platform_::<T>(&mut d, init(e_, i));
        i = i32::wrapping_add(i, 1i32);
    }
    return d;
}

pub fn add_last_platform_<T: crate::lent::Lent>(d: &mut std::collections::VecDeque<T>, mut elem: T) {
    crate::platform_std_core_deque::add_last(d, elem)
}

pub fn add_first_platform_<T: crate::lent::Lent>(d: &mut std::collections::VecDeque<T>, mut elem: T) {
    crate::platform_std_core_deque::add_first(d, elem)
}

pub fn remove_first_platform_<T: crate::lent::Lent>(d: &mut std::collections::VecDeque<T>) -> Option<T> {
    crate::platform_std_core_deque::remove_first(d)
}

pub fn remove_last_platform_<T: crate::lent::Lent>(d: &mut std::collections::VecDeque<T>) -> Option<T> {
    crate::platform_std_core_deque::remove_last(d)
}

pub fn remove_at_platform_<T: crate::lent::Lent>(d: &mut std::collections::VecDeque<T>, mut index: i32) -> Option<T> {
    crate::platform_std_core_deque::remove_at(d, index)
}

pub fn get_platform_<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(d: &std::collections::VecDeque<T>, mut index: i32) -> Option<T::Place<usize>> {
    crate::platform_std_core_deque::get(d, index)
}

pub fn get<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(d: &std::collections::VecDeque<T>, mut index: i32) -> T::Place<usize> {
    return crate::std_core_deque::get_at_platform_::<_, __M_>(d, i32::wrapping_add(index, 0i32));
}

pub fn get_at_platform_<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(d: &std::collections::VecDeque<T>, mut index: i32) -> T::Place<usize> {
    crate::platform_std_core_deque::get_at(d, index)
}

pub fn replace_platform_<T: crate::lent::Lent>(d: &mut std::collections::VecDeque<T>, mut index: i32, mut value: T) -> T {
    crate::platform_std_core_deque::replace(d, index, value)
}

pub fn first<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(d: &std::collections::VecDeque<T>) -> Option<T::Place<usize>> {
    return crate::std_core_deque::get_platform_::<_, __M_>(d, 0i32);
}

pub fn last<T: crate::lent::Lent + crate::seq::Placed<__M_>, __M_>(d: &std::collections::VecDeque<T>) -> Option<T::Place<usize>> {
    return crate::std_core_deque::get_platform_::<_, __M_>(d, i32::wrapping_sub(crate::std_core_deque::size_platform_::<T>(d), 1i32));
}

pub fn size_platform_<T: crate::lent::Lent>(d: &std::collections::VecDeque<T>) -> i32 {
    crate::platform_std_core_deque::size(d)
}

pub fn drain<T: crate::lent::Lent, E: crate::lent::Own>(e_: &E, mut d: std::collections::VecDeque<T>, each: &mut dyn FnMut(&E, T)) {
    let mut m: std::collections::VecDeque<T> = crate::std_core_deque::into_mut_platform_::<T>(d);
    loop {
        if !((crate::std_core_deque::size_platform_::<T>(&m) > 0i32)) {
            break;
        };
        { let __arg1__ = {
            let mut __pick1_: Option<T> = crate::std_core_deque::remove_first_platform_::<T>(&mut m);
            if __pick1_.is_some() {
                let mut __pick1__1_ = __pick1_.unwrap();
                __pick1__1_
            } else {
                panic!("salvo: unreachable at std.core.deque:275:33")
            }
        }; each(e_, __arg1__) };
    }
    crate::std_core_deque::end_empty_platform_::<T>(m);
}

pub fn to_str<'i_, T: crate::lent::Own + 'i_>(d: &std::collections::VecDeque<T>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("[")]));
    let mut i: i32 = 0i32;
    for mut x in d.iter() {
        if (i > 0i32) {
            crate::std_core_string::append_platform_(&mut out, &String::from(", "));
        };
        crate::std_core_string::append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))));
        i = i32::wrapping_add(i, 1i32);
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("]"));
    return out;
}

pub fn to_list<'i_, T: crate::lent::Own + 'i_>(d: &std::collections::VecDeque<T>, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    for mut x in d.iter() {
        crate::std_core_list::add_platform_::<T>(&mut out, copy(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))));
    }
    return out;
}

pub fn to_deque<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, copy: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> T) -> std::collections::VecDeque<T> {
    let mut out: std::collections::VecDeque<T> = crate::std_core_deque::empty_deque_platform_::<T>();
    for mut x in list.iter() {
        crate::std_core_deque::add_last_platform_::<T>(&mut out, copy(crate::lent::LentAt::lend(crate::lent::Peel::<'_, T>::peel(x))));
    }
    return out;
}

pub fn iter<T: crate::lent::Own>(d: &std::collections::VecDeque<T>) -> crate::std_core_deque::DequeIter<'_, T> {
    return crate::std_core_deque::DequeIter { items: d, at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct DequeIter<'s_, T> {
    pub items: &'s_ std::collections::VecDeque<T>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, T] DequeIter<'s_, T>);

pub fn next__DequeIter_<'a_, T: crate::lent::Own>(p: &mut crate::std_core_deque::DequeIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_deque::get_platform_::<_, crate::seq::Owned>(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&T>(&p.items[__h2__]));
}

pub fn reversed<T: crate::lent::Own>(d: &std::collections::VecDeque<T>) -> crate::std_core_deque::DequeReversedIter<'_, T> {
    return crate::std_core_deque::DequeReversedIter { items: d, at: i32::wrapping_sub(crate::std_core_deque::size_platform_::<T>(d), 1i32) };
}

#[derive(Clone, Debug, PartialEq)]
pub struct DequeReversedIter<'s_, T> {
    pub items: &'s_ std::collections::VecDeque<T>,
    pub at: i32,
}
crate::lent::lent_by_clone!(['s_, T] DequeReversedIter<'s_, T>);

pub fn next__DequeReversedIter_<'a_, T: crate::lent::Own>(p: &mut crate::std_core_deque::DequeReversedIter<'a_, T>) -> crate::unions::Union2<&'a_ T, crate::std_core_iterator::Finished> {
    let __h1__: Option<usize> = crate::std_core_deque::get_platform_::<_, crate::seq::Owned>(p.items, p.at);
    if __h1__.map(|__x_| &p.items[__x_]).is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_sub(p.at, 1i32);
    let __h2__ = __h1__.expect("salvo: value is absent");
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<&T>(&p.items[__h2__]));
}
