use crate::std_core_iterator::Finished;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;
use crate::std_core_list::size_platform_;


pub fn Idx__Int_qualifies_<'i_, C: crate::lent::Lent + 'i_>(mut index: i32, mut c: crate::lent::Ref<'_, C>, size: &'i_ mut dyn FnMut(crate::lent::Ref<'_, C>) -> i32) -> bool {
    return ((index >= 0i32) && (index < size(c)));
}

pub fn indices<T: crate::lent::Own>(list: &Vec<T>) -> crate::std_core_index::IndicesIter<'_, T> {
    return crate::std_core_index::IndicesIter { list: list, at: 0i32, step: 1i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct IndicesIter<'s_, T> {
    pub list: &'s_ Vec<T>,
    pub at: i32,
    pub step: i32,
}
crate::lent::lent_by_clone!(['s_, T] IndicesIter<'s_, T>);

pub fn next<T: crate::lent::Own>(p: &mut crate::std_core_index::IndicesIter<'_, T>) -> crate::unions::Union2<i32, crate::std_core_iterator::Finished> {
    if ((p.at < 0i32) || (p.at >= crate::std_core_list::size_platform_::<T>(p.list))) {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    let mut index: i32 = p.at;
    p.at = i32::wrapping_add(p.at, p.step);
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<i32>(index));
}

pub fn rev_indices<T: crate::lent::Own>(list: &Vec<T>) -> crate::std_core_index::IndicesIter<'_, T> {
    return crate::std_core_index::IndicesIter { list: list, at: i32::wrapping_sub(crate::std_core_list::size_platform_::<T>(list), 1i32), step: i32::wrapping_neg(1i32) };
}
