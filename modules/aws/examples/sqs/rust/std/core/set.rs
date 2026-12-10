use crate::std_core_iterator::Finished;
use crate::std_core_string::Mut_Str;
use crate::std_core_string::append_platform_;
use crate::std_core_iterator::emitted;
use crate::std_core_iterator::finished;


/// [platform-type] The host's `Set`.
pub use crate::platform_std_core_set::Set;
const _: fn() = || { fn __contract_<T: Send + 'static + crate::lent::LentMut + Clone + crate::lent::Own + std::fmt::Debug + PartialEq + Eq>() {} __contract_::<Set<i32>>(); };
const _: fn() = || { fn __each_(x: &Set<i32>) -> impl Iterator<Item = i32> + '_ { crate::platform_std_core_set::each(x).map(|e| e.clone()) } let _ = __each_; };
const _: fn() = || { fn __each_ref_(x: &Set<i32>) -> impl Iterator<Item = &i32> + '_ { crate::platform_std_core_set::each(x) } fn __each_mut_(x: &mut Set<i32>) -> impl Iterator<Item = &mut i32> + '_ { crate::platform_std_core_set::each_mut(x) } fn __into_each_(x: Set<i32>) -> impl Iterator<Item = i32> { crate::platform_std_core_set::into_each(x) } let _ = (__each_ref_, __each_mut_, __into_each_); };

pub fn Set_platform_<'i_, T: crate::lent::Own + 'i_>(mut elems: crate::lent::SalvoArray<T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> crate::std_core_set::Set<T> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::Set(elems, &mut hash, &mut eq)
}

pub fn Mut_Set_platform_<'i_, T: crate::lent::Own + 'i_>(mut elems: crate::lent::SalvoArray<T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> crate::std_core_set::Set<T> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::Mut_Set(elems, &mut hash, &mut eq)
}

pub fn set_by_platform_<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> crate::std_core_set::Set<T> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::set_by(size, &mut |__x0_| init(e_, __x0_), &mut hash, &mut eq)
}

pub fn mut_set_by_platform_<'i_, T: crate::lent::Own + 'i_, E: crate::lent::Own>(e_: &E, mut size: i32, init: &mut dyn FnMut(&E, i32) -> T, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> crate::std_core_set::Set<T> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::mut_set_by(size, &mut |__x0_| init(e_, __x0_), &mut hash, &mut eq)
}

pub fn to_set_platform_<'i_, T: crate::lent::Own + 'i_>(list: &Vec<T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> crate::std_core_set::Set<T> {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::to_set(list, &mut hash, &mut eq)
}

pub fn add_platform_<'i_, T: crate::lent::Own + 'i_>(set: &mut crate::std_core_set::Set<T>, mut elem: T, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::add(set, elem, &mut hash, &mut eq)
}

pub fn remove_platform_<'i_, T: crate::lent::Own + 'i_>(set: &mut crate::std_core_set::Set<T>, mut elem: crate::lent::Ref<'_, T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::remove(set, elem, &mut hash, &mut eq)
}

pub fn contains_platform_<'i_, T: crate::lent::Own + 'i_>(set: &crate::std_core_set::Set<T>, mut elem: crate::lent::Ref<'_, T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    let mut hash = hash;
    let mut eq = eq;
    crate::platform_std_core_set::contains(set, elem, &mut hash, &mut eq)
}

pub fn size_platform_<T: crate::lent::Own>(set: &crate::std_core_set::Set<T>) -> i32 {
    crate::platform_std_core_set::size(set)
}

pub fn to_str<'i_, T: crate::lent::Own + 'i_>(set: &crate::std_core_set::Set<T>, to_str: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> String) -> String {
    let mut out: String = crate::std_core_string::Mut_Str(crate::lent::SalvoArray(vec![String::from("{")]));
    let mut i: i32 = 0i32;
    for mut x in crate::platform_std_core_set::each(set).map(|__x_| __x_.clone()) {
        if (i > 0i32) {
            crate::std_core_string::append_platform_(&mut out, &String::from(", "));
        };
        crate::std_core_string::append_platform_(&mut out, &to_str(crate::lent::LentAt::lend(&*&x)));
        i = i32::wrapping_add(i, 1i32);
    }
    crate::std_core_string::append_platform_(&mut out, &String::from("}"));
    return out;
}

pub fn eq<'i_, T: crate::lent::Own + 'i_>(a: &crate::std_core_set::Set<T>, b: &crate::std_core_set::Set<T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> bool {
    if (crate::std_core_set::size_platform_::<T>(a) != crate::std_core_set::size_platform_::<T>(b)) {
        return false;
    };
    for mut x in crate::platform_std_core_set::each(a).map(|__x_| __x_.clone()) {
        if !(crate::std_core_set::contains_platform_::<T>(b, crate::lent::LentAt::lend(&*&x), &mut *hash, &mut *eq)) {
            return false;
        };
    }
    return true;
}

pub fn hash<'i_, T: crate::lent::Own + 'i_>(value: &crate::std_core_set::Set<T>, hash: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>) -> i64, eq: &'i_ mut dyn FnMut(crate::lent::Ref<'_, T>, crate::lent::Ref<'_, T>) -> bool) -> i64 {
    let mut h: i64 = 0i64;
    for mut x in crate::platform_std_core_set::each(value).map(|__x_| __x_.clone()) {
        h = i64::wrapping_add(h, hash(crate::lent::LentAt::lend(&*&x)));
    }
    return h;
}

pub fn to_list_platform_<T: crate::lent::Own>(set: &crate::std_core_set::Set<T>) -> Vec<T> {
    crate::platform_std_core_set::to_list(set)
}

pub fn iter<T: crate::lent::Own>(set: &crate::std_core_set::Set<T>) -> crate::std_core_set::SetIter<T> {
    return crate::std_core_set::SetIter { items: crate::std_core_set::to_list_platform_::<T>(set), at: 0i32 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetIter<T> {
    pub items: Vec<T>,
    pub at: i32,
}
crate::lent::lent_by_clone!([T] SetIter<T>);

impl<T: Clone + 'static + crate::wire::__Wire_> crate::wire::__Wire_ for SetIter<T> {
    fn __name_() -> String {
        format!("SetIter<{}>", [<T as crate::wire::__Wire_>::__name_()].join(","))
    }
    fn __enc_(&self, out: &mut Vec<u8>) {
        crate::wire::__Wire_::__enc_(&self.items, out);
        crate::wire::__Wire_::__enc_(&self.at, out);
    }
    fn __dec_(r: &mut crate::wire::__Reader_<'_>) -> Option<Self> {
        Some(Self {
            items: crate::wire::__Wire_::__dec_(r)?,
            at: crate::wire::__Wire_::__dec_(r)?,
        })
    }
}

pub fn next<T: crate::lent::Own>(p: &mut crate::std_core_set::SetIter<T>) -> crate::unions::Union2<T, crate::std_core_iterator::Finished> {
    let mut elem: Option<T> = p.items.get((p.at) as i64 as usize).cloned();
    if elem.is_none() {
        return crate::unions::Union2::U2(crate::std_core_iterator::finished());
    };
    p.at = i32::wrapping_add(p.at, 1i32);
    let mut elem__1_ = elem.unwrap();
    return crate::unions::Union2::U1(crate::std_core_iterator::emitted::<T>(elem__1_));
}
